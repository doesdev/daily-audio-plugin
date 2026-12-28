//! A held plugin's own editor, put in a window somebody else has made.

use crate::Refused;
use std::any::Any;
use std::cell::{Cell, RefCell};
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

/// Whether a plugin is in the middle of something its editor was asked.
///
/// What a window does runs messages, a webview's most of all while it is
/// made, and from one of them whoever holds the plugin may let go of it:
/// a host does when the plugin that holds it is taken out. It cannot be
/// ended there, with its own call still to come back to it, so it is
/// left here and ended once that has.
#[derive(Default)]
pub(crate) struct Within {
    deep: Cell<u32>,
    left: RefCell<Option<Box<dyn Any>>>,
}

impl Within {
    fn during<T>(&self, does: impl FnOnce() -> T) -> T {
        self.deep.set(self.deep.get() + 1);
        let done = does();
        self.deep.set(self.deep.get() - 1);
        if self.deep.get() == 0 {
            // Not borrowed as it goes.
            let left = self.left.take();
            drop(left);
        }
        done
    }

    /// Lets go of `plugin` now, or as soon as it is out of its own call.
    pub fn let_go(&self, plugin: impl Any) {
        match self.deep.get() {
            0 => drop(plugin),
            _ => *self.left.borrow_mut() = Some(Box::new(plugin)),
        }
    }
}

/// An editor, open. It stays on the thread that made its plugin, and
/// goes with it: once the plugin is let go of there is nothing here to
/// show. There is one of a plugin at a time.
pub struct Editor {
    shows: Rc<dyn Shows>,
    within: Rc<Within>,
}

impl Editor {
    pub(crate) fn new(shows: Rc<dyn Shows>, within: Rc<Within>) -> Self {
        Self { shows, within }
    }

    // Asks it for something, which it is not once the plugin may have
    // gone.
    fn asked<T>(&self, does: impl FnOnce(&dyn Shows) -> T) -> Option<T> {
        let shows = self.shows.is_open().then_some(&*self.shows)?;
        Some(self.within.during(|| does(shows)))
    }

    /// How large it is, in the screen's own dots.
    pub fn size(&self) -> (u32, u32) {
        let size = self.asked(|shown| shown.size()).flatten();
        size.filter(|(w, h)| *w > 0 && *h > 0).unwrap_or((640, 400))
    }

    /// Whether a person may make it another size.
    pub fn is_sizable(&self) -> bool {
        self.asked(|shown| shown.is_sizable()) == Some(true)
    }

    /// Tells it of a screen that shows things at another size.
    pub fn scaled(&self, scale: f64) {
        self.asked(|shown| shown.scaled(scale));
    }

    /// Puts it in `window`, which has to outlast it, and shows it.
    pub fn put_in(&self, window: *mut c_void) -> Result<(), Refused> {
        self.asked(|shown| shown.put_in(window))
            .unwrap_or(Err(Refused::NoEditor))
    }

    /// Makes it fill a window of this size, as near as it can. Gives
    /// the size it took.
    pub fn resize(&self, size: (u32, u32)) -> (u32, u32) {
        let took = self.asked(|shown| shown.is_sizable().then(|| shown.resize(size)));
        took.flatten().flatten().unwrap_or_else(|| self.size())
    }

    /// The size it has asked its window to be since this was last
    /// called, if it has.
    pub fn wants(&self) -> Option<(u32, u32)> {
        self.asked(|shown| shown.wants()).flatten()
    }

    /// Whether it has gone from its window, by itself or with its
    /// plugin.
    pub fn is_gone(&self) -> bool {
        self.asked(|shown| shown.is_gone()) != Some(false)
    }
}

impl Drop for Editor {
    fn drop(&mut self) {
        self.within.during(|| self.shows.close());
    }
}
