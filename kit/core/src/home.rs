//! Something that belongs to one thread, held where any may hold it.

use std::cell::RefCell;
use std::mem::ManuallyDrop;
use std::thread::ThreadId;

/// A thing only the thread that made it may touch: a window, another
/// maker's plugin. A `Side` is called from two threads and what it
/// shares with the audio half goes to a third, so neither could hold
/// one as it is. Any thread may hold a `Home`; only its own gets in.
pub struct Home<T> {
    made: ThreadId,
    kept: ManuallyDrop<RefCell<T>>,
}

// Safety: what is inside is reached, and dropped, only on the thread
// it was made on, which each asks first.
unsafe impl<T> Send for Home<T> {}
unsafe impl<T> Sync for Home<T> {}

impl<T> Home<T> {
    /// `kept` at home on the thread this is called on.
    pub fn new(kept: T) -> Self {
        Self {
            made: std::thread::current().id(),
            kept: ManuallyDrop::new(RefCell::new(kept)),
        }
    }

    pub fn is_here(&self) -> bool {
        std::thread::current().id() == self.made
    }

    /// Does `with` to what is kept. `None` on any other thread, and
    /// when it is being used already: what is kept may run a message
    /// loop of its own, a box asking for a licence say, and the host
    /// goes on calling under it.
    pub fn with<R>(&self, with: impl FnOnce(&mut T) -> R) -> Option<R> {
        if !self.is_here() {
            return None;
        }
        self.kept
            .try_borrow_mut()
            .ok()
            .map(|mut kept| with(&mut kept))
    }
}

impl<T> Drop for Home<T> {
    // Let go of elsewhere, it is left alive: what it costs is its
    // memory, and to end it from the wrong thread could cost the host.
    fn drop(&mut self) {
        if self.is_here() {
            unsafe { ManuallyDrop::drop(&mut self.kept) };
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::rc::Rc;
    use std::sync::Arc;

    #[test]
    fn only_the_thread_that_made_it_gets_in_and_one_at_a_time() {
        let home = Arc::new(Home::new(Rc::new(5)));
        assert_eq!(home.with(|kept| **kept), Some(5));
        let inside = home.with(|_| home.with(|kept| **kept));
        assert_eq!(inside, Some(None), "it is in use");
        assert_eq!(home.with(|kept| **kept), Some(5), "and then it is not");
        let there = home.clone();
        let got = std::thread::spawn(move || (there.is_here(), there.with(|kept| **kept)));
        assert_eq!(got.join().unwrap(), (false, None));
    }

    #[test]
    fn let_go_of_elsewhere_it_is_left_alive() {
        let kept = Rc::new(());
        let home = Home::new(kept.clone());
        drop(home);
        assert_eq!(Rc::strong_count(&kept), 1);
        let home = Home::new(kept.clone());
        std::thread::spawn(move || drop(home)).join().unwrap();
        assert_eq!(Rc::strong_count(&kept), 2);
    }
}
