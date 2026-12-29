//! Any kit plugin as a VST3: a factory with two classes, the audio
//! side and the host-facing side, both written once here against the
//! plugin's spec. A plugin's crate says `kit_vst3::export!(Mine);`,
//! or names several to ship them in one library.

// The SDK's enums are i32 on Windows and u32 elsewhere, so their casts
// are needed on one platform and not on the other.
#![allow(clippy::unnecessary_cast)]

mod connect;
mod context;
mod controller;
#[cfg(windows)]
mod editor;
mod events;
pub mod held;
#[cfg_attr(not(windows), allow(dead_code))]
mod menu;
mod processor;
mod strings;
pub mod testing;
mod transport;
mod units;

pub use controller::{CC_PARAMS, Controller, PLAYED_PARAMS, played, played_of};
pub use processor::Processor;

use kit::{Plugin, Spec};
use std::ffi::c_void;
use strings::copy_cstring;
use vst3::Steinberg::*;
use vst3::{Class, ComPtr, ComWrapper, uid};

const SDK_VERSION: &str = "VST 3.8.0";

pub(crate) fn class_id(id: [u32; 4]) -> TUID {
    uid(id[0], id[1], id[2], id[3])
}

/// One plugin as a library lists it: what a host is told of it, and
/// how its audio side is made. Its type is known only here.
pub struct Listed {
    spec: Spec,
    adopt: kit::state::Adopt,
    processor: fn() -> Option<ComPtr<FUnknown>>,
}

/// Plugin `P`, to be listed in a library's factory.
pub fn listed<P: Plugin>() -> Listed {
    Listed {
        spec: Spec::of::<P>(),
        adopt: P::adopt,
        processor: || ComWrapper::new(Processor::<P>::new()).to_com_ptr::<FUnknown>(),
    }
}

/// A library's factory: what a host asks it for first. Most libraries
/// list one plugin. One that lists more, an instrument and an effect
/// built on the same engine, gives each its own audio class, and may
/// give them one controller class between them by giving them the
/// same controller id: they must then have the same settings and
/// meters, which the conformance check holds them to.
pub struct Factory(Vec<Listed>);

impl Factory {
    pub fn of(list: Vec<Listed>) -> Self {
        Self(list)
    }

    // Every class, in the order a host is told of them: each plugin's
    // audio side, then each controller, once however many share it.
    fn classes(&self) -> Vec<(TUID, &'static str, &'static str, &Listed)> {
        let audio = self.0.iter().map(|listed| {
            let sub = listed.spec.category.vst3(listed.spec.info.role);
            let cid = class_id(listed.spec.info.vst3_processor);
            (cid, "Audio Module Class", sub, listed)
        });
        let mut seen: Vec<[u32; 4]> = Vec::new();
        let controllers = self.0.iter().filter_map(|listed| {
            let id = listed.spec.info.vst3_controller;
            if seen.contains(&id) {
                return None;
            }
            seen.push(id);
            Some((class_id(id), "Component Controller Class", "", listed))
        });
        // Collected in two goes: the second borrows `seen`.
        let mut all: Vec<_> = audio.collect();
        all.extend(controllers);
        all
    }
}

impl Class for Factory {
    type Interfaces = (IPluginFactory2,);
}

impl IPluginFactoryTrait for Factory {
    unsafe fn getFactoryInfo(&self, info: *mut PFactoryInfo) -> tresult {
        let (Some(info), Some(first)) = (unsafe { info.as_mut() }, self.0.first()) else {
            return kInvalidArgument;
        };

        copy_cstring(first.spec.info.vendor, &mut info.vendor);
        copy_cstring(first.spec.info.url, &mut info.url);
        copy_cstring("", &mut info.email);
        info.flags = PFactoryInfo_::FactoryFlags_::kUnicode as int32;
        kResultOk
    }

    unsafe fn countClasses(&self) -> i32 {
        self.classes().len() as i32
    }

    unsafe fn getClassInfo(&self, index: i32, info: *mut PClassInfo) -> tresult {
        let classes = self.classes();
        let at = usize::try_from(index).ok().and_then(|i| classes.get(i));
        let (Some(&(cid, category, _, listed)), Some(info)) = (at, unsafe { info.as_mut() }) else {
            return kInvalidArgument;
        };

        info.cid = cid;
        info.cardinality = PClassInfo_::ClassCardinality_::kManyInstances as int32;
        copy_cstring(category, &mut info.category);
        copy_cstring(listed.spec.info.name, &mut info.name);
        kResultOk
    }

    unsafe fn createInstance(
        &self,
        cid: FIDString,
        iid: FIDString,
        obj: *mut *mut c_void,
    ) -> tresult {
        if cid.is_null() || obj.is_null() {
            return kInvalidArgument;
        }

        let wanted = unsafe { *(cid as *const TUID) };
        let audio = self
            .0
            .iter()
            .find(|listed| wanted == class_id(listed.spec.info.vst3_processor));
        // A controller several plugins share is made from the first
        // of them: they are held to having the same settings.
        let controller = self
            .0
            .iter()
            .find(|listed| wanted == class_id(listed.spec.info.vst3_controller));
        let instance = match (audio, controller) {
            (Some(listed), _) => (listed.processor)(),
            (None, Some(listed)) => {
                ComWrapper::new(Controller::new(listed.spec, listed.adopt)).to_com_ptr::<FUnknown>()
            }
            (None, None) => None,
        };
        let Some(instance) = instance else {
            unsafe { *obj = std::ptr::null_mut() };
            return kNoInterface;
        };

        let ptr = instance.as_ptr();
        unsafe { ((*(*ptr).vtbl).queryInterface)(ptr, iid as *mut TUID, obj) }
    }
}

impl IPluginFactory2Trait for Factory {
    unsafe fn getClassInfo2(&self, index: i32, info: *mut PClassInfo2) -> tresult {
        let classes = self.classes();
        let at = usize::try_from(index).ok().and_then(|i| classes.get(i));
        let (Some(&(cid, category, sub, listed)), Some(info)) = (at, unsafe { info.as_mut() })
        else {
            return kInvalidArgument;
        };

        info.cid = cid;
        info.cardinality = PClassInfo_::ClassCardinality_::kManyInstances as int32;
        copy_cstring(category, &mut info.category);
        copy_cstring(listed.spec.info.name, &mut info.name);
        info.classFlags = 0;
        copy_cstring(sub, &mut info.subCategories);
        copy_cstring(listed.spec.info.vendor, &mut info.vendor);
        copy_cstring(listed.spec.info.version, &mut info.version);
        copy_cstring(SDK_VERSION, &mut info.sdkVersion);
        kResultOk
    }
}

/// The factory for these plugins as the pointer `GetPluginFactory`
/// returns.
pub fn factory_of(list: Vec<Listed>) -> *mut IPluginFactory {
    ComWrapper::new(Factory::of(list))
        .to_com_ptr::<IPluginFactory>()
        .map_or(std::ptr::null_mut(), |p| p.into_raw())
}

/// The same for one plugin.
pub fn factory<P: Plugin>() -> *mut IPluginFactory {
    factory_of(vec![listed::<P>()])
}

/// Call as the library is entered.
pub fn load() {
    kit::leaving::came();
}

/// Call from the library's exit: the last of these frees what the
/// editor registered.
pub fn unload() {
    if kit::leaving::went() {
        kit_webui::unregister();
    }
}

/// The entry points a VST3 host looks for, for plugin type `$plugin`,
/// or for several in one library: `export!(Instrument, Effect)`.
#[macro_export]
macro_rules! export {
    ($($plugin:ty),+ $(,)?) => {
        #[cfg(target_os = "windows")]
        #[unsafe(no_mangle)]
        extern "system" fn InitDll() -> bool {
            $crate::load();
            true
        }

        #[cfg(target_os = "windows")]
        #[unsafe(no_mangle)]
        extern "system" fn ExitDll() -> bool {
            $crate::unload();
            true
        }

        #[cfg(target_os = "linux")]
        #[unsafe(no_mangle)]
        extern "system" fn ModuleEntry(_: *mut ::std::ffi::c_void) -> bool {
            $crate::load();
            true
        }

        #[cfg(target_os = "linux")]
        #[unsafe(no_mangle)]
        extern "system" fn ModuleExit() -> bool {
            $crate::unload();
            true
        }

        #[cfg(target_os = "macos")]
        #[unsafe(no_mangle)]
        extern "system" fn BundleEntry(_: *mut ::std::ffi::c_void) -> bool {
            $crate::load();
            true
        }

        #[cfg(target_os = "macos")]
        #[unsafe(no_mangle)]
        extern "system" fn BundleExit() -> bool {
            $crate::unload();
            true
        }

        #[unsafe(no_mangle)]
        extern "system" fn GetPluginFactory() -> *mut ::std::ffi::c_void {
            $crate::factory_of(vec![$($crate::listed::<$plugin>()),+]).cast()
        }
    };
}
