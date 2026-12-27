//! Any kit plugin as a CLAP, on raw `clap-sys` bindings. Everything a
//! host asks about (ports, parameters, state, the editor) is answered
//! from the plugin's spec; only making the instance and running it
//! know the plugin's type. A plugin's crate says
//! `kit_clap::export!(Mine);`, or names several to ship them in one
//! library.

#[cfg(windows)]
mod gui;
pub mod held;
mod instance;
#[cfg_attr(not(windows), allow(dead_code))]
mod menu;
mod params;
mod place;
mod ports;
pub mod testing;
pub mod transport;

pub use clap_sys as sys;
pub use instance::create;

use clap_sys::host::clap_host;
use clap_sys::plugin::{clap_plugin, clap_plugin_descriptor};
use clap_sys::plugin_features::{
    CLAP_PLUGIN_FEATURE_AUDIO_EFFECT, CLAP_PLUGIN_FEATURE_INSTRUMENT, CLAP_PLUGIN_FEATURE_STEREO,
};
use clap_sys::version::CLAP_VERSION;
use kit::{Plugin, Role, Spec};
use std::ffi::{CString, c_char};

/// What a host reads about the plugin before making one: C strings
/// made once from the spec and kept for the life of the library.
pub struct Descriptor {
    raw: clap_plugin_descriptor,
    id: CString,
    // Kept alive: `raw` points into them.
    _strings: Vec<CString>,
    _features: Box<[*const c_char]>,
}

// Raw pointers to strings it owns and never changes.
unsafe impl Send for Descriptor {}
unsafe impl Sync for Descriptor {}

fn c(text: &str) -> CString {
    CString::new(text.replace('\0', "")).unwrap_or_default()
}

impl Descriptor {
    pub fn of<P: Plugin>() -> Self {
        let info = Spec::of::<P>().info;
        let id = c(info.clap_id);
        let strings: Vec<CString> = [
            info.name,
            info.vendor,
            info.url,
            info.version,
            info.description,
            "",
            // What kind it is, in CLAP's own word, if it has one.
            P::CATEGORY
                .clap()
                .filter(|kind| *kind != "stereo")
                .unwrap_or(""),
        ]
        .into_iter()
        .map(c)
        .collect();
        let kind = match info.role {
            Role::Effect => CLAP_PLUGIN_FEATURE_AUDIO_EFFECT,
            Role::Instrument => CLAP_PLUGIN_FEATURE_INSTRUMENT,
        };
        // The list ends at the first null, so a kind with no word of
        // its own simply ends it one sooner.
        let named = match strings[6].is_empty() {
            true => std::ptr::null(),
            false => strings[6].as_ptr(),
        };
        let features: Box<[*const c_char]> = Box::new([
            kind.as_ptr(),
            CLAP_PLUGIN_FEATURE_STEREO.as_ptr(),
            named,
            std::ptr::null(),
        ]);
        let raw = clap_plugin_descriptor {
            clap_version: CLAP_VERSION,
            id: id.as_ptr(),
            name: strings[0].as_ptr(),
            vendor: strings[1].as_ptr(),
            url: strings[2].as_ptr(),
            manual_url: strings[5].as_ptr(),
            support_url: strings[5].as_ptr(),
            version: strings[3].as_ptr(),
            description: strings[4].as_ptr(),
            features: features.as_ptr(),
        };
        Self {
            raw,
            id,
            _strings: strings,
            _features: features,
        }
    }

    pub fn raw(&self) -> *const clap_plugin_descriptor {
        &self.raw
    }

    pub fn id(&self) -> &std::ffi::CStr {
        &self.id
    }
}

/// Keeps every instance this library makes to the process it is in
/// (`kit::send::alone`).
pub fn alone() {
    kit::send::alone();
}

/// Call from the library's init.
pub fn load() {
    kit::leaving::came();
}

/// Call from the library's deinit: the last of these frees what the
/// editor registered.
pub fn unload() {
    if kit::leaving::went() {
        kit_webui::unregister();
    }
}

/// One plugin as a library lists it: what a host reads of it before
/// making one, and how one is made. Its type is known only here.
pub struct Listed {
    descriptor: Descriptor,
    create: fn(*const clap_plugin_descriptor, *const clap_host) -> *const clap_plugin,
}

/// Plugin `P`, to be listed in a library's factory.
pub fn listed<P: Plugin>() -> Listed {
    Listed {
        descriptor: Descriptor::of::<P>(),
        create: create::<P>,
    }
}

/// How many plugins a library lists, for its factory.
pub fn count(list: &[Listed]) -> u32 {
    list.len() as u32
}

/// The descriptor of the plugin at `index`, or null past the last.
pub fn descriptor_at(list: &[Listed], index: u32) -> *const clap_plugin_descriptor {
    list.get(index as usize)
        .map_or(std::ptr::null(), |listed| listed.descriptor.raw())
}

/// A new instance of the plugin a host names by `id`, or null for a
/// name that is none of the library's.
///
/// # Safety
/// `id`, if not null, must point at a C string, and `host` at a host
/// that outlives the instance.
pub unsafe fn create_named(
    list: &[Listed],
    host: *const clap_host,
    id: *const c_char,
) -> *const clap_plugin {
    if host.is_null() || id.is_null() {
        return std::ptr::null();
    }
    let id = unsafe { std::ffi::CStr::from_ptr(id) };
    list.iter()
        .find(|listed| listed.descriptor.id() == id)
        .map_or(std::ptr::null(), |listed| {
            (listed.create)(listed.descriptor.raw(), host)
        })
}

/// The `clap_entry` a CLAP host looks for, for plugin type `$plugin`,
/// or for several in one library: `export!(Instrument, Effect)`.
#[macro_export]
macro_rules! export {
    ($($plugin:ty),+ $(,)?) => {
        mod __kit_clap {
            use super::*;
            use ::std::ffi::{CStr, c_char, c_void};
            use ::std::sync::OnceLock;
            use $crate::sys::entry::clap_plugin_entry;
            use $crate::sys::factory::plugin_factory::{
                CLAP_PLUGIN_FACTORY_ID, clap_plugin_factory,
            };
            use $crate::sys::host::clap_host;
            use $crate::sys::plugin::{clap_plugin, clap_plugin_descriptor};
            use $crate::sys::version::CLAP_VERSION;

            // Made once and kept for the life of the library: a host
            // holds on to the descriptors it is given.
            fn list() -> &'static [$crate::Listed] {
                static LIST: OnceLock<Vec<$crate::Listed>> = OnceLock::new();
                LIST.get_or_init(|| vec![$($crate::listed::<$plugin>()),+])
            }

            unsafe extern "C" fn count(_: *const clap_plugin_factory) -> u32 {
                $crate::count(list())
            }

            unsafe extern "C" fn descriptor(
                _: *const clap_plugin_factory,
                index: u32,
            ) -> *const clap_plugin_descriptor {
                $crate::descriptor_at(list(), index)
            }

            unsafe extern "C" fn create(
                _: *const clap_plugin_factory,
                host: *const clap_host,
                id: *const c_char,
            ) -> *const clap_plugin {
                unsafe { $crate::create_named(list(), host, id) }
            }

            static FACTORY: clap_plugin_factory = clap_plugin_factory {
                get_plugin_count: Some(count),
                get_plugin_descriptor: Some(descriptor),
                create_plugin: Some(create),
            };

            unsafe extern "C" fn init(_: *const c_char) -> bool {
                $crate::load();
                true
            }

            unsafe extern "C" fn deinit() {
                $crate::unload();
            }

            unsafe extern "C" fn factory(id: *const c_char) -> *const c_void {
                if !id.is_null() && unsafe { CStr::from_ptr(id) } == CLAP_PLUGIN_FACTORY_ID {
                    return &FACTORY as *const _ as *const c_void;
                }
                ::std::ptr::null()
            }

            // A library has the kit to itself, so a test that opens one
            // has to tell it, as it tells its own process.
            #[unsafe(no_mangle)]
            pub extern "C" fn dap_alone() {
                $crate::alone();
            }

            #[allow(non_upper_case_globals)]
            #[unsafe(no_mangle)]
            pub static clap_entry: clap_plugin_entry = clap_plugin_entry {
                clap_version: CLAP_VERSION,
                init: Some(init),
                deinit: Some(deinit),
                get_factory: Some(factory),
            };
        }
    };
}
