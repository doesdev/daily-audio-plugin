//! What a held plugin has asked of its host, whatever format it is in.
//! Asking only leaves a mark: it may be done from any thread, and is
//! seen to when the plugin is next tended.

use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};

pub const RESTART: u32 = 1;
pub const CALLBACK: u32 = 1 << 1;
pub const LATENCY: u32 = 1 << 2;
pub const DIRTY: u32 = 1 << 3;
pub const VALUES: u32 = 1 << 4;
pub const SETTINGS: u32 = 1 << 5;
pub const FLUSH: u32 = 1 << 6;

#[derive(Default)]
pub struct Marks {
    asked: AtomicU32,
    size: Mutex<Option<(u32, u32)>>,
    gone: AtomicBool,
}

impl Marks {
    pub fn ask(&self, what: u32) {
        self.asked.fetch_or(what, Ordering::AcqRel);
    }

    /// What has been asked since this was last called.
    pub fn take(&self) -> u32 {
        self.asked.swap(0, Ordering::AcqRel)
    }

    /// Lets go of having been asked for any of `what`: it is done.
    pub fn done(&self, what: u32) {
        self.asked.fetch_and(!what, Ordering::AcqRel);
    }

    /// Its editor would be another size.
    pub fn ask_size(&self, size: (u32, u32)) {
        *self.size.lock().unwrap_or_else(|e| e.into_inner()) = Some(size);
    }

    /// The size its editor has asked for since this was last called.
    pub fn wants(&self) -> Option<(u32, u32)> {
        self.size.lock().unwrap_or_else(|e| e.into_inner()).take()
    }

    /// Its editor has gone by itself.
    pub fn goes(&self) {
        self.gone.store(true, Ordering::Release);
    }

    pub fn is_gone(&self) -> bool {
        self.gone.load(Ordering::Acquire)
    }

    /// Lets go of what an editor before this one asked for.
    pub fn forget_editor(&self) {
        self.wants();
        self.gone.store(false, Ordering::Release);
    }
}
