//! A held plugin's own editor, put in a window somebody else has made.

use crate::Refused;
use crate::held::{Held, Made};
use crate::host::Host;
use clap_sys::ext::gui::*;
use clap_sys::plugin::clap_plugin;
use std::cell::Cell;
use std::ffi::{CStr, c_void};
use std::rc::Rc;
use std::sync::atomic::Ordering;

// What a window is on this system, as a plugin is told of one.
#[cfg(windows)]
const KIND: &CStr = CLAP_WINDOW_API_WIN32;
#[cfg(target_os = "macos")]
const KIND: &CStr = CLAP_WINDOW_API_COCOA;
#[cfg(not(any(windows, target_os = "macos")))]
const KIND: &CStr = CLAP_WINDOW_API_X11;

/// An editor, open. It stays on the thread that made its plugin, and
/// goes with it: once the plugin is let go of there is nothing here to
/// show. There is one of a plugin at a time.
pub struct Editor(Rc<Shown>);

// What the plugin and whoever shows it both have of an open editor.
pub(crate) struct Shown {
    plugin: *const clap_plugin,
    host: *const Host,
    ext: *const clap_plugin_gui,
    open: Cell<bool>,
}

impl Shown {
    pub fn close(&self) {
        if !self.open.replace(false) {
            return;
        }
        let ext = unsafe { &*self.ext };
        unsafe {
            if let Some(hide) = ext.hide {
                hide(self.plugin);
            }
            if let Some(destroy) = ext.destroy {
                destroy(self.plugin);
            }
        }
    }
}

fn gui(made: &Made) -> Option<&clap_plugin_gui> {
    let ext = made.extension::<clap_plugin_gui>(CLAP_EXT_GUI)?;
    let can = unsafe { ext.is_api_supported?(made.plugin, KIND.as_ptr(), false) };
    can.then_some(ext)
}

impl Held {
    /// Whether it has an editor that can be put in a window.
    pub fn has_editor(&self) -> bool {
        gui(self.made()).is_some()
    }

    /// Its editor, made for a screen that shows things `scale` times
    /// their size, and in no window yet.
    pub fn editor(&self, scale: f64) -> Result<Editor, Refused> {
        let made = self.made();
        let ext = gui(made).ok_or(Refused::NoEditor)?;
        let create = ext.create.ok_or(Refused::NoEditor)?;
        if self.shown().is_some_and(|shown| shown.open.get()) {
            return Err(Refused::Showing);
        }
        made.host.forget_editor();
        if !unsafe { create(made.plugin, KIND.as_ptr(), false) } {
            return Err(Refused::WouldNotShow);
        }
        let shown = Rc::new(Shown {
            plugin: made.plugin,
            host: &*made.host,
            ext,
            open: Cell::new(true),
        });
        self.shows(shown.clone());
        let editor = Editor(shown);
        editor.scaled(scale);
        Ok(editor)
    }
}

impl Editor {
    // Neither is asked for once the plugin may have gone.
    fn ext(&self) -> Option<&clap_plugin_gui> {
        self.0.open.get().then(|| unsafe { &*self.0.ext })
    }

    fn host(&self) -> Option<&Host> {
        self.0.open.get().then(|| unsafe { &*self.0.host })
    }

    fn at(&self) -> *const clap_plugin {
        self.0.plugin
    }

    fn asked_size(&self) -> Option<(u32, u32)> {
        let get = self.ext()?.get_size?;
        let (mut w, mut h) = (0, 0);
        (unsafe { get(self.at(), &mut w, &mut h) } && w > 0 && h > 0).then_some((w, h))
    }

    /// How large it is, in the screen's own dots.
    pub fn size(&self) -> (u32, u32) {
        self.asked_size().unwrap_or((640, 400))
    }

    /// Whether a person may make it another size.
    pub fn is_sizable(&self) -> bool {
        let can = self.ext().and_then(|ext| ext.can_resize);
        can.is_some_and(|can| unsafe { can(self.at()) })
    }

    /// Tells it of a screen that shows things at another size.
    pub fn scaled(&self, scale: f64) {
        if let Some(set) = self.ext().and_then(|ext| ext.set_scale) {
            unsafe { set(self.at(), scale) };
        }
    }

    /// Puts it in `window`, which has to outlast it, and shows it.
    pub fn put_in(&self, window: *mut c_void) -> Result<(), Refused> {
        let ext = self.ext().ok_or(Refused::NoEditor)?;
        let set = ext.set_parent.ok_or(Refused::WouldNotShow)?;
        let window = clap_window {
            api: KIND.as_ptr(),
            specific: clap_window_handle { ptr: window },
        };
        if !unsafe { set(self.at(), &window) } {
            return Err(Refused::WouldNotShow);
        }
        // Some say no to this and are there to be seen all the same.
        if let Some(show) = ext.show {
            unsafe { show(self.at()) };
        }
        Ok(())
    }

    /// Makes it fill a window of this size, as near as it can. Gives
    /// the size it took.
    pub fn resize(&self, (mut w, mut h): (u32, u32)) -> (u32, u32) {
        let Some(ext) = self.ext().filter(|_| self.is_sizable()) else {
            return self.size();
        };
        if let Some(adjust) = ext.adjust_size {
            let (was_w, was_h) = (w, h);
            if !unsafe { adjust(self.at(), &mut w, &mut h) } {
                (w, h) = (was_w, was_h);
            }
        }
        match ext.set_size {
            Some(set) if unsafe { set(self.at(), w, h) } => (w, h),
            _ => self.size(),
        }
    }

    /// The size it has asked its window to be since this was last
    /// called, if it has.
    pub fn wants(&self) -> Option<(u32, u32)> {
        self.host()?.wants()
    }

    /// Whether it has gone from its window, by itself or with its
    /// plugin.
    pub fn is_gone(&self) -> bool {
        self.host()
            .is_none_or(|host| host.gone.load(Ordering::Acquire))
    }
}

impl Drop for Editor {
    fn drop(&mut self) {
        self.0.close();
    }
}
