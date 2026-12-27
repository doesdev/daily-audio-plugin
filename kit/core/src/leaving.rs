//! How often the library this is in has been opened, and what is to be
//! done as the last of whoever opened it is done with it.
//!
//! A host and a plugin that holds others may each have one file open,
//! and neither knows of the other: both formats have each of them say
//! when it comes and when it goes, and the library count.

use std::sync::Mutex;

#[derive(Default)]
struct Doors {
    inside: usize,
    leaving: Vec<fn()>,
}

static DOORS: Mutex<Doors> = Mutex::new(Doors {
    inside: 0,
    leaving: Vec::new(),
});

fn doors() -> std::sync::MutexGuard<'static, Doors> {
    DOORS.lock().unwrap_or_else(|e| e.into_inner())
}

/// Somebody has opened the library.
pub fn came() {
    doors().inside += 1;
}

/// How many have it open.
pub fn inside() -> usize {
    doors().inside
}

/// Has `does` done once, as the last one goes.
pub fn when_last_goes(does: fn()) {
    let mut doors = doors();
    if !doors
        .leaving
        .iter()
        .any(|one| std::ptr::fn_addr_eq(*one, does))
    {
        doors.leaving.push(does);
    }
}

/// Somebody is done with it. Whether that was the last, which is also
/// so where nobody said that they came.
pub fn went() -> bool {
    let mut now = doors();
    now.inside = now.inside.saturating_sub(1);
    if now.inside > 0 {
        return false;
    }
    let leaving = std::mem::take(&mut now.leaving);
    drop(now);
    leaving.into_iter().for_each(|does| does());
    true
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicUsize, Ordering};

    static DONE: AtomicUsize = AtomicUsize::new(0);

    fn does() {
        DONE.fetch_add(1, Ordering::Relaxed);
    }

    #[test]
    fn what_is_to_be_done_is_done_once_as_the_last_one_goes() {
        let done = || DONE.load(Ordering::Relaxed);
        (0..2).for_each(|_| came());
        (0..2).for_each(|_| when_last_goes(does));
        assert!(!went());
        assert_eq!((inside(), done()), (1, 0));
        assert!(went());
        assert_eq!((inside(), done()), (0, 1));
        assert!(went(), "one who never said it came");
        assert_eq!(done(), 1, "and there is nothing left to do");
    }
}
