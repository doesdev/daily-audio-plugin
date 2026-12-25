//! A file of plugins, opened.
//!
//! One that has been opened stays open for as long as the program
//! runs. A plugin may leave a thread behind, or a window's class, or
//! something to be run as another thread ends, and a library let go
//! from under any of them brings the host down. What it costs is a
//! file that cannot be replaced until the host is closed, which is so
//! in any host.

use crate::{Held, Refused, text};
use clap_sys::entry::clap_plugin_entry;
use clap_sys::factory::plugin_factory::{CLAP_PLUGIN_FACTORY_ID, clap_plugin_factory};
use clap_sys::plugin::clap_plugin_descriptor;
use clap_sys::version::clap_version_is_compatible;
use std::ffi::CString;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

/// What a plugin is, as its library lists it.
#[derive(Debug, Clone, PartialEq)]
pub struct Listed {
    /// What it goes by in a project: never changed by its maker.
    pub id: String,
    pub name: String,
    pub maker: String,
    pub version: String,
    /// What kind it is, in the format's own words.
    pub features: Vec<String>,
}

impl Listed {
    /// Whether it takes a sound in and gives one out.
    pub fn is_effect(&self) -> bool {
        self.features.iter().any(|word| word == "audio-effect")
    }
}

/// An open file of plugins.
pub struct Library {
    file: PathBuf,
    factory: *const clap_plugin_factory,
    plugins: Vec<Listed>,
    alone: Option<unsafe extern "C" fn()>,
}

// The factory may be asked from any thread, by the format's rules.
unsafe impl Send for Library {}
unsafe impl Sync for Library {}

static OPEN: Mutex<Vec<&'static Library>> = Mutex::new(Vec::new());

/// What a library called `name` is called as a file on this system.
pub fn file_of(name: &str) -> String {
    let name = name.replace('-', "_");
    format!(
        "{}{name}{}",
        std::env::consts::DLL_PREFIX,
        std::env::consts::DLL_SUFFIX
    )
}

// Opened so that a library its maker put beside it is found there, as
// a host opens it.
#[cfg(windows)]
unsafe fn load(file: &Path) -> Result<libloading::Library, libloading::Error> {
    use libloading::os::windows::{LOAD_WITH_ALTERED_SEARCH_PATH, Library};
    unsafe { Library::load_with_flags(file, LOAD_WITH_ALTERED_SEARCH_PATH) }.map(Into::into)
}

#[cfg(not(windows))]
unsafe fn load(file: &Path) -> Result<libloading::Library, libloading::Error> {
    unsafe { libloading::Library::new(file) }
}

impl Library {
    /// Opens a file, or gives the one that is open already. This runs
    /// what is in the file: only for one that was asked for by name.
    pub fn open(file: &Path) -> Result<&'static Self, Refused> {
        let file = std::path::absolute(file).map_err(|_| Refused::Missing)?;
        // Held while it opens, so two that ask at once open it once.
        let mut open = OPEN.lock().unwrap_or_else(|e| e.into_inner());
        if let Some(found) = open.iter().find(|one| one.file == file) {
            return Ok(found);
        }
        if !file.exists() {
            return Err(Refused::Missing);
        }

        let why = |e: libloading::Error| Refused::NotALibrary(e.to_string());
        let library = unsafe { load(&file) }.map_err(why)?;
        let entry = unsafe { library.get::<*const clap_plugin_entry>(b"clap_entry\0") }
            .ok()
            .and_then(|entry| unsafe { entry.as_ref() })
            .ok_or(Refused::NotAPlugin)?;
        if !clap_version_is_compatible(entry.clap_version) {
            return Err(Refused::NotAPlugin);
        }
        let alone = unsafe { library.get::<unsafe extern "C" fn()>(b"dap_alone\0") }
            .ok()
            .map(|f| *f);
        // From here its own code runs, and it stays.
        std::mem::forget(library);

        let path = CString::new(file.to_string_lossy().as_bytes()).unwrap_or_default();
        let init = entry.init.ok_or(Refused::NotAPlugin)?;
        if !unsafe { init(path.as_ptr()) } {
            return Err(Refused::WouldNotStart);
        }
        let get = entry.get_factory.ok_or(Refused::NotAPlugin)?;
        let factory = unsafe { get(CLAP_PLUGIN_FACTORY_ID.as_ptr()) } as *const clap_plugin_factory;
        let plugins = unsafe { listed(factory) }.ok_or(Refused::NotAPlugin)?;
        let made: &'static Self = Box::leak(Box::new(Self {
            file,
            factory,
            plugins,
            alone,
        }));
        open.push(made);
        Ok(made)
    }

    pub fn file(&self) -> &Path {
        &self.file
    }

    /// What is in it, in its own order.
    pub fn plugins(&self) -> &[Listed] {
        &self.plugins
    }

    /// Tells one of ours to keep to this process, so that nothing a
    /// test sends comes out of a host someone has open. Whether it
    /// could be told: another maker's cannot.
    pub fn alone(&self) -> bool {
        let Some(alone) = self.alone else {
            return false;
        };
        unsafe { alone() };
        true
    }

    /// A new one of the plugin that goes by `id`. It belongs to the
    /// thread that asks for it.
    pub fn make(&self, id: &str) -> Result<Held, Refused> {
        self.made(id, false)
    }

    /// The same as a copy of one there already is (`Held::copy_of`).
    pub fn copy(&self, id: &str) -> Result<Held, Refused> {
        self.made(id, true)
    }

    fn made(&self, id: &str, copy: bool) -> Result<Held, Refused> {
        if !self.plugins.iter().any(|one| one.id == id) {
            return Err(Refused::Unknown);
        }
        let id = CString::new(id).map_err(|_| Refused::Unknown)?;
        let create = unsafe { &*self.factory }
            .create_plugin
            .ok_or(Refused::NotAPlugin)?;
        let make = |host| unsafe { create(self.factory, host, id.as_ptr()) };
        match copy {
            true => Held::copy_of(make),
            false => Held::of(make),
        }
    }
}

unsafe fn listed(factory: *const clap_plugin_factory) -> Option<Vec<Listed>> {
    let functions = unsafe { factory.as_ref() }?;
    let (count, get) = (
        functions.get_plugin_count?,
        functions.get_plugin_descriptor?,
    );
    let all: Vec<Listed> = (0..unsafe { count(factory) })
        .filter_map(|k| unsafe { get(factory, k).as_ref() })
        .map(|one| unsafe { said(one) })
        .filter(|one| !one.id.is_empty())
        .collect();
    (!all.is_empty()).then_some(all)
}

unsafe fn said(one: &clap_plugin_descriptor) -> Listed {
    let mut features = Vec::new();
    let mut at = one.features;
    // A list that ends at the first null.
    while !at.is_null() && !unsafe { *at }.is_null() {
        features.push(unsafe { text(*at) });
        at = unsafe { at.add(1) };
    }
    unsafe {
        Listed {
            id: text(one.id),
            name: text(one.name),
            maker: text(one.vendor),
            version: text(one.version),
            features,
        }
    }
}
