//! What a plugin keeps with a project beyond its settings: a pattern,
//! an edit, a plan it learned. Named parts of bytes, saved after the
//! settings (`state`) and held here, on the host's side, where saving
//! never has to ask the audio thread for anything.
//!
//! The audio thread cannot read bytes behind a lock or build anything
//! from them. So whenever the parts change, the plugin's `build` makes
//! what `process` needs of them, off the audio thread, and that is
//! handed across whole: the next block reads the new one
//! (`Block::kept`). Nothing is allocated, freed or waited for on the
//! audio thread: it swaps one pointer, and this side holds on to
//! everything it has handed over until the audio thread has let go.

use crate::Plugin;
use std::any::Any;
use std::sync::atomic::{AtomicPtr, Ordering};
use std::sync::{Arc, Mutex, MutexGuard};

/// The longest name a part may have.
pub const LONGEST_NAME: usize = 32;

/// Whether `name` may name a part: a short plain word, so that it
/// means the same in every build and every file.
pub fn named(name: &str) -> bool {
    let plain = |c: char| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-' || c == '.';
    (1..=LONGEST_NAME).contains(&name.len()) && name.chars().all(plain)
}

/// Named parts of bytes, in the order they were first put.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Parts(Vec<(String, Vec<u8>)>);

impl Parts {
    pub fn new() -> Self {
        Self::default()
    }

    /// Keeps `bytes` as `name`, in place of what was there. `false`,
    /// and nothing kept, for a name that is not one.
    pub fn put(&mut self, name: &str, bytes: &[u8]) -> bool {
        if !named(name) {
            return false;
        }
        match self.0.iter_mut().find(|(has, _)| has == name) {
            Some((_, was)) => *was = bytes.to_vec(),
            None => self.0.push((name.to_string(), bytes.to_vec())),
        }
        true
    }

    pub fn get(&self, name: &str) -> Option<&[u8]> {
        let found = self.0.iter().find(|(has, _)| has == name);
        found.map(|(_, bytes)| bytes.as_slice())
    }

    pub fn remove(&mut self, name: &str) {
        self.0.retain(|(has, _)| has != name);
    }

    pub fn iter(&self) -> impl Iterator<Item = (&str, &[u8])> {
        self.0
            .iter()
            .map(|(name, bytes)| (name.as_str(), &bytes[..]))
    }

    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    pub fn len(&self) -> usize {
        self.0.len()
    }
}

/// What a plugin makes of its parts for `process` to read.
pub type Built = Box<dyn Any + Send + Sync>;

/// `Plugin::build`, without the plugin's type.
pub type Build = fn(&Parts) -> Option<Built>;

/// One thing built, as it is handed across. Its own type so that a
/// pointer to it is one word.
pub struct Made(Built);

impl Made {
    pub(crate) fn what(&self) -> &(dyn Any + Send + Sync) {
        &*self.0
    }
}

/// One instance's parts, and the road what is built from them takes
/// to the audio thread.
pub struct Keep {
    build: Build,
    parts: Mutex<Parts>,
    // The newest thing built that the audio thread has not taken yet.
    waiting: AtomicPtr<Made>,
    // Everything handed over that the audio thread may still hold. It
    // is let go here, never there: the audio thread's letting go only
    // counts down.
    handed: Mutex<Vec<Arc<Made>>>,
}

fn held<T>(lock: &Mutex<T>) -> MutexGuard<'_, T> {
    // Nothing here is left half done by a panic: each change is one
    // assignment.
    lock.lock().unwrap_or_else(|poisoned| poisoned.into_inner())
}

impl Keep {
    pub fn of<P: Plugin>() -> Self {
        Self::new(P::build)
    }

    pub fn new(build: Build) -> Self {
        Self {
            build,
            parts: Mutex::default(),
            waiting: AtomicPtr::default(),
            handed: Mutex::default(),
        }
    }

    /// Every part as it stands, for saving.
    pub fn parts(&self) -> Parts {
        held(&self.parts).clone()
    }

    pub fn get(&self, name: &str) -> Option<Vec<u8>> {
        held(&self.parts).get(name).map(<[u8]>::to_vec)
    }

    /// Keeps `bytes` as `name` and hands the audio thread what the
    /// plugin builds of the parts now. `false` for a name that is not
    /// one. Never on the audio thread.
    pub fn put(&self, name: &str, bytes: &[u8]) -> bool {
        let mut parts = held(&self.parts);
        let kept = parts.put(name, bytes);
        if kept {
            self.hand(&parts);
        }
        kept
    }

    pub fn remove(&self, name: &str) {
        let mut parts = held(&self.parts);
        parts.remove(name);
        self.hand(&parts);
    }

    /// Takes `loaded` in place of every part, as a project is opened.
    pub fn load(&self, loaded: Parts) {
        let mut parts = held(&self.parts);
        *parts = loaded;
        self.hand(&parts);
    }

    /// Hands over again what the parts build, for an audio side that
    /// has only now been made and has taken nothing.
    pub fn hand_again(&self) {
        self.hand(&held(&self.parts));
    }

    // Called with the parts held, so that what is handed over is
    // always the newest and never an older one arriving late.
    fn hand(&self, parts: &Parts) {
        let Some(built) = (self.build)(parts) else {
            return;
        };
        let made = Arc::new(Made(built));
        let raw = Arc::into_raw(made.clone()).cast_mut();
        self.let_go(self.waiting.swap(raw, Ordering::AcqRel));
        let mut handed = held(&self.handed);
        // One nobody else holds was never taken, or has been dropped
        // by the audio thread since: it goes now, on this thread.
        handed.retain(|was| Arc::strong_count(was) > 1);
        handed.push(made);
    }

    fn let_go(&self, raw: *mut Made) {
        if !raw.is_null() {
            // Safety: every pointer put in `waiting` came from
            // `Arc::into_raw`, and swapping it out makes it ours.
            drop(unsafe { Arc::from_raw(raw) });
        }
    }

    /// The newest thing built, if there is one not taken yet. For the
    /// audio thread: one swap, no lock, nothing allocated or freed.
    pub(crate) fn take(&self) -> Option<Arc<Made>> {
        let raw = self.waiting.swap(std::ptr::null_mut(), Ordering::AcqRel);
        // Safety: as in `let_go`.
        (!raw.is_null()).then(|| unsafe { Arc::from_raw(raw) })
    }
}

impl Drop for Keep {
    fn drop(&mut self) {
        let waiting = *self.waiting.get_mut();
        self.let_go(waiting);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_part_is_kept_by_a_plain_name_and_replaced_by_the_same_name() {
        let mut parts = Parts::new();
        assert!(parts.put("pattern", b"one"));
        assert!(parts.put("plan.final", b"two"));
        assert!(parts.put("pattern", b"three"));
        assert_eq!(parts.get("pattern"), Some(&b"three"[..]));
        assert_eq!(parts.len(), 2);
        let names: Vec<&str> = parts.iter().map(|(name, _)| name).collect();
        assert_eq!(names, ["pattern", "plan.final"]);
        parts.remove("pattern");
        assert_eq!(parts.get("pattern"), None);
        // A name that would not mean the same everywhere is refused.
        let long = "x".repeat(LONGEST_NAME + 1);
        for name in ["", "Pattern", "my pattern", "a/b", "é", long.as_str()] {
            assert!(!parts.put(name, b"x"), "{name:?}");
        }
        assert_eq!(parts.len(), 1);
    }

    fn count(parts: &Parts) -> Option<Built> {
        Some(Box::new(parts.len()))
    }

    fn taken(keep: &Keep) -> Option<usize> {
        let made = keep.take()?;
        made.what().downcast_ref::<usize>().copied()
    }

    #[test]
    fn what_is_built_of_the_parts_is_handed_over_newest_only_and_once() {
        let keep = Keep::new(count);
        assert_eq!(taken(&keep), None, "nothing built yet");
        keep.put("a", b"1");
        keep.put("b", b"2");
        // Two were built while nobody looked: the newer is what waits.
        assert_eq!(taken(&keep), Some(2));
        assert_eq!(taken(&keep), None, "taken once");
        keep.remove("a");
        assert_eq!(taken(&keep), Some(1));
        keep.load(Parts::new());
        assert_eq!(taken(&keep), Some(0));
        // An audio side made later is handed it again.
        keep.hand_again();
        assert_eq!(taken(&keep), Some(0));
        assert!(!keep.put("Not A Name", b"x"));
        assert_eq!(taken(&keep), None, "a refused part builds nothing");
    }

    #[test]
    fn a_plugin_that_builds_nothing_is_handed_nothing_and_keeps_its_parts() {
        let keep = Keep::new(|_| None);
        assert!(keep.put("a", b"1"));
        assert!(keep.take().is_none());
        assert_eq!(keep.get("a").as_deref(), Some(&b"1"[..]));
        assert_eq!(keep.parts().len(), 1);
    }

    // What the audio thread holds is freed on this side, after it has
    // let go, and what it never took is freed here too.
    #[test]
    fn nothing_handed_over_outlives_both_sides_or_dies_under_the_audio_thread() {
        use std::sync::atomic::AtomicUsize;
        static ALIVE: AtomicUsize = AtomicUsize::new(0);
        struct Counted;
        impl Counted {
            fn new() -> Self {
                ALIVE.fetch_add(1, Ordering::SeqCst);
                Self
            }
        }
        impl Drop for Counted {
            fn drop(&mut self) {
                ALIVE.fetch_sub(1, Ordering::SeqCst);
            }
        }
        let keep = Keep::new(|_| Some(Box::new(Counted::new())));
        keep.put("a", b"1");
        let playing = keep.take().expect("one waits");
        keep.put("a", b"2");
        keep.put("a", b"3");
        // The one playing, and the newest waiting: the middle one was
        // never taken and is gone.
        assert_eq!(ALIVE.load(Ordering::SeqCst), 2);
        let next = keep.take().expect("the newest waits");
        // The audio thread lets the old one go: only a count moves,
        // and this side still has it.
        drop(playing);
        assert_eq!(ALIVE.load(Ordering::SeqCst), 2);
        // The next time this side hands anything over, it goes.
        keep.put("a", b"4");
        assert_eq!(ALIVE.load(Ordering::SeqCst), 2, "next and the newest");
        drop(next);
        drop(keep);
        assert_eq!(ALIVE.load(Ordering::SeqCst), 0);
    }

    #[test]
    fn the_audio_side_takes_while_the_host_side_puts() {
        let keep = Arc::new(Keep::new(count));
        let putting = {
            let keep = keep.clone();
            std::thread::spawn(move || {
                for n in 0..2000 {
                    keep.put(&format!("k{}", n % 50), b"x");
                }
            })
        };
        let mut last = 0;
        let mut held = None;
        while !putting.is_finished() {
            if let Some(made) = keep.take() {
                let now = *made.what().downcast_ref::<usize>().unwrap();
                assert!(now >= last, "an older one arrived after a newer");
                last = now;
                held = Some(made);
            }
        }
        putting.join().unwrap();
        drop(held);
        assert_eq!(keep.parts().len(), 50);
    }
}
