//! A held CLAP's own editor.

use super::held::Made;
use super::host::Host;
use crate::Refused;
use crate::editor::Shows;
use clap_sys::ext::gui::*;
use clap_sys::plugin::clap_plugin;
use std::cell::Cell;
use std::ffi::{CStr, c_void};
use std::rc::Rc;

// What a window is on this system, as a plugin is told of one.
#[cfg(windows)]
const KIND: &CStr = CLAP_WINDOW_API_WIN32;
#[cfg(target_os = "macos")]
const KIND: &CStr = CLAP_WINDOW_API_COCOA;
#[cfg(not(any(windows, target_os = "macos")))]
const KIND: &CStr = CLAP_WINDOW_API_X11;

// What the plugin and whoever shows it both have of an open editor.
struct Shown {
    plugin: *const clap_plugin,
    host: *const Host,
    ext: *const clap_plugin_gui,
    open: Cell<bool>,
}

fn gui(made: &Made) -> Option<&clap_plugin_gui> {
    let ext = made.extension::<clap_plugin_gui>(CLAP_EXT_GUI)?;
    let can = unsafe { ext.is_api_supported?(made.plugin, KIND.as_ptr(), false) };
    can.then_some(ext)
}

pub fn has(made: &Made) -> bool {
    gui(made).is_some()
}

pub fn open(made: &Made) -> Result<Rc<dyn Shows>, Refused> {
    let ext = gui(made).ok_or(Refused::NoEditor)?;
    let create = ext.create.ok_or(Refused::NoEditor)?;
    made.host.marks.forget_editor();
    if !unsafe { create(made.plugin, KIND.as_ptr(), false) } {
        return Err(Refused::WouldNotShow);
    }
    Ok(Rc::new(Shown {
        plugin: made.plugin,
        host: &*made.host,
        ext,
        open: Cell::new(true),
    }))
}

impl Shown {
    // Neither is asked for once the plugin may have gone.
    fn ext(&self) -> &clap_plugin_gui {
        unsafe { &*self.ext }
    }

    fn host(&self) -> &Host {
        unsafe { &*self.host }
    }
}

impl Shows for Shown {
    fn is_open(&self) -> bool {
        self.open.get()
    }

    fn close(&self) {
        if !self.open.replace(false) {
            return;
        }
        unsafe {
            if let Some(hide) = self.ext().hide {
                hide(self.plugin);
            }
            if let Some(destroy) = self.ext().destroy {
                destroy(self.plugin);
            }
        }
    }

    fn size(&self) -> Option<(u32, u32)> {
        let get = self.ext().get_size?;
        let (mut w, mut h) = (0, 0);
        unsafe { get(self.plugin, &mut w, &mut h) }.then_some((w, h))
    }

    fn is_sizable(&self) -> bool {
        let can = self.ext().can_resize;
        can.is_some_and(|can| unsafe { can(self.plugin) })
    }

    fn scaled(&self, scale: f64) {
        if let Some(set) = self.ext().set_scale {
            unsafe { set(self.plugin, scale) };
        }
    }

    fn put_in(&self, window: *mut c_void) -> Result<(), Refused> {
        let set = self.ext().set_parent.ok_or(Refused::WouldNotShow)?;
        let window = clap_window {
            api: KIND.as_ptr(),
            specific: clap_window_handle { ptr: window },
        };
        if !unsafe { set(self.plugin, &window) } {
            return Err(Refused::WouldNotShow);
        }
        // It may have been let go of while it was put there.
        if !self.is_open() {
            return Err(Refused::NoEditor);
        }
        // Some say no to this and are there to be seen all the same.
        if let Some(show) = self.ext().show {
            unsafe { show(self.plugin) };
        }
        Ok(())
    }

    fn resize(&self, (mut w, mut h): (u32, u32)) -> Option<(u32, u32)> {
        if let Some(adjust) = self.ext().adjust_size {
            let (was_w, was_h) = (w, h);
            if !unsafe { adjust(self.plugin, &mut w, &mut h) } {
                (w, h) = (was_w, was_h);
            }
        }
        let set = self.ext().set_size?;
        unsafe { set(self.plugin, w, h) }.then_some((w, h))
    }

    fn wants(&self) -> Option<(u32, u32)> {
        self.host().marks.wants()
    }

    fn is_gone(&self) -> bool {
        self.host().marks.is_gone()
    }
}
