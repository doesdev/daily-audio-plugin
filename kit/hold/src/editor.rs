//! A held plugin's own editor, put in a window somebody else has made.

use crate::Refused;
use std::ffi::c_void;
use std::rc::Rc;

/// What a format does for an open editor. Once it is closed there is
/// nothing to ask, and nothing here asks.
pub(crate) trait Shows {
    fn is_open(&self) -> bool;
    /// Any number of times, and once by the plugin that goes.
    fn close(&self);
    fn size(&self) -> Option<(u32, u32)>;
    fn is_sizable(&self) -> bool;
    fn scaled(&self, scale: f64);
    fn put_in(&self, window: *mut c_void) -> Result<(), Refused>;
    /// Of one that is sizable: the size it took.
    fn resize(&self, size: (u32, u32)) -> Option<(u32, u32)>;
    fn wants(&self) -> Option<(u32, u32)>;
    fn is_gone(&self) -> bool;
}

/// An editor, open. It stays on the thread that made its plugin, and
/// goes with it: once the plugin is let go of there is nothing here to
/// show. There is one of a plugin at a time.
pub struct Editor(Rc<dyn Shows>);

impl Editor {
    pub(crate) fn new(shown: Rc<dyn Shows>) -> Self {
        Self(shown)
    }

    // It is not asked for once the plugin may have gone.
    fn shown(&self) -> Option<&dyn Shows> {
        self.0.is_open().then_some(&*self.0)
    }

    /// How large it is, in the screen's own dots.
    pub fn size(&self) -> (u32, u32) {
        let size = self.shown().and_then(|shown| shown.size());
        size.filter(|(w, h)| *w > 0 && *h > 0).unwrap_or((640, 400))
    }

    /// Whether a person may make it another size.
    pub fn is_sizable(&self) -> bool {
        self.shown().is_some_and(|shown| shown.is_sizable())
    }

    /// Tells it of a screen that shows things at another size.
    pub fn scaled(&self, scale: f64) {
        if let Some(shown) = self.shown() {
            shown.scaled(scale);
        }
    }

    /// Puts it in `window`, which has to outlast it, and shows it.
    pub fn put_in(&self, window: *mut c_void) -> Result<(), Refused> {
        self.shown().ok_or(Refused::NoEditor)?.put_in(window)
    }

    /// Makes it fill a window of this size, as near as it can. Gives
    /// the size it took.
    pub fn resize(&self, size: (u32, u32)) -> (u32, u32) {
        let sizable = self.shown().filter(|shown| shown.is_sizable());
        let took = sizable.and_then(|shown| shown.resize(size));
        took.unwrap_or_else(|| self.size())
    }

    /// The size it has asked its window to be since this was last
    /// called, if it has.
    pub fn wants(&self) -> Option<(u32, u32)> {
        self.shown()?.wants()
    }

    /// Whether it has gone from its window, by itself or with its
    /// plugin.
    pub fn is_gone(&self) -> bool {
        self.shown().is_none_or(|shown| shown.is_gone())
    }
}

impl Drop for Editor {
    fn drop(&mut self) {
        self.0.close();
    }
}
