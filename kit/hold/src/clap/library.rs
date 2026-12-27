//! What a file of CLAPs has in it.

use super::Held;
use crate::{Format, Listed, Refused, text};
use clap_sys::entry::clap_plugin_entry;
use clap_sys::factory::plugin_factory::{CLAP_PLUGIN_FACTORY_ID, clap_plugin_factory};
use clap_sys::plugin::clap_plugin_descriptor;
use clap_sys::version::clap_version_is_compatible;
use std::ffi::CString;
use std::path::Path;

pub struct Inside {
    factory: *const clap_plugin_factory,
    leave: Option<unsafe extern "C" fn()>,
}

impl Inside {
    /// Whether `library` is one of these at all: nothing of its own has
    /// run when it is asked.
    pub fn is_in(library: &libloading::Library) -> bool {
        entry(library).is_some()
    }

    pub fn open(library: &libloading::Library, file: &Path) -> Result<Self, Refused> {
        let entry = entry(library).ok_or(Refused::NotAPlugin)?;
        let path = CString::new(file.to_string_lossy().as_bytes()).unwrap_or_default();
        let init = entry.init.ok_or(Refused::NotAPlugin)?;
        if !unsafe { init(path.as_ptr()) } {
            return Err(Refused::WouldNotStart);
        }
        let get = entry.get_factory;
        let factory = get.map(|get| unsafe { get(CLAP_PLUGIN_FACTORY_ID.as_ptr()) });
        Ok(Self {
            factory: factory.unwrap_or(std::ptr::null()).cast(),
            leave: entry.deinit,
        })
    }

    /// Tells it that it is done with.
    pub fn leave(&self) {
        if let Some(leave) = self.leave {
            unsafe { leave() };
        }
    }

    pub fn listed(&self) -> Option<Vec<Listed>> {
        unsafe { listed(self.factory) }
    }

    pub fn make(&self, id: &str, copy: bool) -> Result<Held, Refused> {
        let id = CString::new(id).map_err(|_| Refused::Unknown)?;
        let create = unsafe { &*self.factory }
            .create_plugin
            .ok_or(Refused::NotAPlugin)?;
        Held::new(copy, |host| unsafe {
            create(self.factory, host, id.as_ptr())
        })
    }
}

fn entry(library: &libloading::Library) -> Option<&clap_plugin_entry> {
    let entry = unsafe { library.get::<*const clap_plugin_entry>(b"clap_entry\0") }.ok()?;
    let entry = unsafe { entry.as_ref() }?;
    clap_version_is_compatible(entry.clap_version).then_some(entry)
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

/// What a plugin says of itself.
pub unsafe fn said(one: &clap_plugin_descriptor) -> Listed {
    let mut features = Vec::new();
    let mut at = one.features;
    // A list that ends at the first null.
    while !at.is_null() && !unsafe { *at }.is_null() {
        features.push(unsafe { text(*at) });
        at = unsafe { at.add(1) };
    }
    unsafe {
        Listed {
            format: Format::Clap,
            id: text(one.id),
            name: text(one.name),
            maker: text(one.vendor),
            version: text(one.version),
            features,
        }
    }
}
