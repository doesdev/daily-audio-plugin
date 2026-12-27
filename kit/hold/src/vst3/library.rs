//! What a file of VST3s has in it.

use super::{Held, wide};
use crate::{Format, Listed, Refused, words};
use ::vst3::Steinberg::*;
use ::vst3::{ComPtr, ComRef, uid};
#[cfg(target_os = "linux")]
use std::ffi::c_void;
use std::path::{Path, PathBuf};

/// The one factory of a library, which is there for as long as it is.
pub struct Inside {
    factory: ComPtr<IPluginFactory>,
    ours: bool,
    leave: Option<Leave>,
}

type Leave = unsafe extern "system" fn() -> bool;

const AUDIO: &str = "Audio Module Class";

// Where a bundle has the library for this kind of computer.
const PLACES: &[&str] = match (cfg!(windows), cfg!(target_arch = "aarch64")) {
    (true, false) => &["x86_64-win"],
    (true, true) => &["arm64-win", "arm64ec-win", "arm64x-win"],
    (false, false) => &["x86_64-linux"],
    (false, true) => &["aarch64-linux"],
};

/// The library of `file`: itself, or for one that is a folder the one
/// in it that this kind of computer runs.
pub fn inner(file: &Path) -> Result<PathBuf, Refused> {
    if !file.is_dir() {
        return Ok(file.to_path_buf());
    }
    let kind = if cfg!(windows) { "vst3" } else { "so" };
    let place = |name: &&str| {
        let folder = file.join("Contents").join(name);
        let named = folder.join(file.file_name()?).with_extension(kind);
        if named.is_file() {
            return Some(named);
        }
        // It may have been given another name since it was made.
        let inside = std::fs::read_dir(folder).ok()?;
        let mut all: Vec<_> = inside.flatten().map(|one| one.path()).collect();
        all.sort();
        all.into_iter().find(|one| {
            one.extension()
                .is_some_and(|x| x.eq_ignore_ascii_case(kind))
        })
    };
    let found = PLACES.iter().find_map(place);
    let why = "it has nothing in it for this kind of computer";
    found.ok_or_else(|| Refused::NotALibrary(why.into()))
}

type Get = unsafe extern "system" fn() -> *mut IPluginFactory;

fn get(library: &libloading::Library) -> Option<Get> {
    // One on a Mac is told of itself in that system's own words, which
    // nothing here has.
    if cfg!(target_os = "macos") {
        return None;
    }
    unsafe { library.get::<Get>(b"GetPluginFactory\0") }
        .ok()
        .map(|get| *get)
}

// What a library asks to have called once it is done with.
fn leaving(library: &libloading::Library) -> Option<Leave> {
    let name: &[u8] = match cfg!(target_os = "linux") {
        true => b"ModuleExit\0",
        false => b"ExitDll\0",
    };
    unsafe { library.get::<Leave>(name) }
        .ok()
        .map(|leave| *leave)
}

// And before anything else, if it has it.
#[cfg(not(target_os = "linux"))]
fn enter(library: &libloading::Library, _file: &Path) -> bool {
    type Enter = unsafe extern "system" fn() -> bool;
    let enter = unsafe { library.get::<Enter>(b"InitDll\0") };
    enter.map_or(true, |enter| unsafe { enter() })
}

#[cfg(target_os = "linux")]
fn enter(library: &libloading::Library, file: &Path) -> bool {
    type Enter = unsafe extern "system" fn(*mut c_void) -> bool;
    let Ok(enter) = (unsafe { library.get::<Enter>(b"ModuleEntry\0") }) else {
        return true;
    };
    // The same library again, for the name the system has for it.
    let same = unsafe { libloading::os::unix::Library::new(file) };
    let handle = same.map_or(std::ptr::null_mut(), |same| same.into_raw());
    unsafe { enter(handle) }
}

impl Inside {
    /// Whether `library` is one of these at all: nothing of its own has
    /// run when it is asked.
    pub fn is_in(library: &libloading::Library) -> bool {
        get(library).is_some()
    }

    /// `ours` says whether it is one of ours, and can be asked what
    /// only ours can.
    pub fn open(library: &libloading::Library, file: &Path, ours: bool) -> Result<Self, Refused> {
        let get = get(library).ok_or(Refused::NotAPlugin)?;
        if !enter(library, file) {
            return Err(Refused::WouldNotStart);
        }
        let leave = leaving(library);
        let Some(factory) = (unsafe { ComPtr::from_raw(get()) }) else {
            leave.map(|leave| unsafe { leave() });
            return Err(Refused::NotAPlugin);
        };
        if let Some(third) = factory.cast::<IPluginFactory3>() {
            // It may keep this for as long as it likes, which is as
            // long as the program runs.
            let host = super::context::Context::new(false);
            unsafe { third.setHostContext(super::context::at(&host)) };
            std::mem::forget(host);
        }
        Ok(Self {
            factory,
            ours,
            leave,
        })
    }

    /// Tells it that it is done with.
    pub fn leave(&self) {
        if let Some(leave) = self.leave {
            unsafe { leave() };
        }
    }

    pub fn listed(&self) -> Option<Vec<Listed>> {
        let maker = {
            let mut info: PFactoryInfo = unsafe { std::mem::zeroed() };
            unsafe { self.factory.getFactoryInfo(&mut info) };
            words(&info.vendor)
        };
        let count = unsafe { self.factory.countClasses() };
        let all = (0..count).filter_map(|k| listed(&self.factory, k, &maker));
        Some(all.collect::<Vec<_>>()).filter(|all| !all.is_empty())
    }

    pub fn make(&self, id: &str, copy: bool) -> Result<Held, Refused> {
        make(self.factory.as_com_ref(), id, copy, self.ours)
    }
}

pub fn make(
    factory: ComRef<IPluginFactory>,
    id: &str,
    copy: bool,
    ours: bool,
) -> Result<Held, Refused> {
    let class = class_of(id).ok_or(Refused::Unknown)?;
    Held::new(factory, &class, id, copy, ours)
}

fn listed(factory: &ComPtr<IPluginFactory>, k: i32, maker: &str) -> Option<Listed> {
    let mut first: PClassInfo = unsafe { std::mem::zeroed() };
    if unsafe { factory.getClassInfo(k, &mut first) } != kResultOk
        || words(&first.category) != AUDIO
    {
        return None;
    }
    let mut one = Listed {
        format: Format::Vst3,
        id: name_of(&first.cid),
        name: words(&first.name),
        maker: maker.to_string(),
        version: String::new(),
        features: Vec::new(),
    };
    let mut say = |sub: &[_], vendor: String, version: String| {
        one.features = words(sub).split('|').map(String::from).collect();
        one.features.retain(|word| !word.is_empty());
        one.version = version;
        if !vendor.is_empty() {
            one.maker = vendor;
        }
    };
    // Each kind of factory says more than the one before.
    let mut wider: PClassInfoW = unsafe { std::mem::zeroed() };
    let mut second: PClassInfo2 = unsafe { std::mem::zeroed() };
    let third = factory.cast::<IPluginFactory3>();
    let third = third.filter(|f| unsafe { f.getClassInfoUnicode(k, &mut wider) } == kResultOk);
    if third.is_some() {
        say(
            &wider.subCategories,
            wide(&wider.vendor),
            wide(&wider.version),
        );
        one.name = wide(&wider.name);
    } else if let Some(factory) = factory.cast::<IPluginFactory2>()
        && unsafe { factory.getClassInfo2(k, &mut second) } == kResultOk
    {
        say(
            &second.subCategories,
            words(&second.vendor),
            words(&second.version),
        );
    }
    Some(one)
}

// The four numbers a class id is written with. Which byte of it is
// where is not the same on every system, and what they say is.
fn numbers(class: &TUID) -> [u32; 4] {
    let byte = |k: usize| u32::from(class[k] as u8);
    let at = |ks: [usize; 4]| ks.iter().fold(0, |all, k| all << 8 | byte(*k));
    match cfg!(windows) {
        true => [
            at([3, 2, 1, 0]),
            at([5, 4, 7, 6]),
            at([8, 9, 10, 11]),
            at([12, 13, 14, 15]),
        ],
        false => [
            at([0, 1, 2, 3]),
            at([4, 5, 6, 7]),
            at([8, 9, 10, 11]),
            at([12, 13, 14, 15]),
        ],
    }
}

/// A class as a project names it: the same words on every system.
pub fn name_of(class: &TUID) -> String {
    let [a, b, c, d] = numbers(class);
    format!("{a:08X}{b:08X}{c:08X}{d:08X}")
}

pub fn class_of(name: &str) -> Option<TUID> {
    if name.len() != 32 || !name.is_ascii() {
        return None;
    }
    let at = |k: usize| u32::from_str_radix(&name[8 * k..8 * k + 8], 16).ok();
    Some(uid(at(0)?, at(1)?, at(2)?, at(3)?))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_class_is_named_the_same_on_every_system_and_found_by_it() {
        let class = uid(0x0123_4567, 0x89AB_CDEF, 0xFEDC_BA98, 0x7654_3210);
        let name = "0123456789ABCDEFFEDCBA9876543210";
        assert_eq!(name_of(&class), name);
        assert_eq!(class_of(name), Some(class));
        for wrong in ["", "dev.kit.gain", &name[1..], &"Z".repeat(32)] {
            assert_eq!(class_of(wrong), None, "{wrong}");
        }
    }
}
