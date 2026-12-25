//! The two ends of what is looked at, as one row of frames: what went
//! in, and what came out of that same moment.
//!
//! One of our plugins writes both side by side, already lined up by
//! what it tells the host. The two ends of a chain are written by two
//! instances that know nothing of each other: they are lined up by the
//! song, or by whichever is newest while it stands still, and then to
//! the frame by the sound itself (`settle`).

use kit::look::{HELD, Look};
use std::sync::Arc;

// How far behind the newest it may fall before it lets some go: well
// short of what is still there, which is being written over.
const BEHIND: u64 = HELD as u64 / 4 * 3;
// Where it starts from.
const START: u64 = HELD as u64 / 8;

/// One place in the sound: what comes into an instance, or what goes
/// out of it.
#[derive(Clone)]
pub struct Tap {
    pub look: Arc<Look>,
    pub out: bool,
}

impl Tap {
    fn read(&self, count: u64, frames: usize, mut to: impl FnMut(usize, [f32; 2])) -> bool {
        let k = if self.out { 2 } else { 0 };
        self.look
            .read(count, frames, |i, frame| to(i, [frame[k], frame[k + 1]]))
    }
}

pub struct Ends {
    before: Tap,
    after: Tap,
    // The next frame to take of what came out.
    at: Option<u64>,
    // How far on the count of what went in is, and how much further
    // back than that the same moment is.
    base: i64,
    late: i64,
}

impl Ends {
    /// Both ends of one instance.
    pub fn of(look: &Arc<Look>) -> Self {
        let tap = |out| Tap {
            look: look.clone(),
            out,
        };
        Self::between(tap(false), tap(true))
    }

    pub fn between(before: Tap, after: Tap) -> Self {
        Self {
            before,
            after,
            at: None,
            base: 0,
            late: 0,
        }
    }

    /// Whether one instance wrote both.
    pub fn one(&self) -> bool {
        Arc::ptr_eq(&self.before.look, &self.after.look)
    }

    /// Whether the two run at one rate: nothing can be held against
    /// anything where they do not.
    pub fn agree(&self) -> bool {
        self.before.look.rate() == self.after.look.rate()
    }

    /// The count, as the instance at the end has it, of the next frame.
    pub fn at(&self) -> u64 {
        self.at.unwrap_or(0)
    }

    /// By how many frames what came out has been found to be later than
    /// it was lined up to be, beyond what was found before.
    pub fn settle(&mut self, late: i64) {
        self.late += late;
    }

    /// That, all told.
    pub fn late(&self) -> i64 {
        self.late
    }

    fn based(&self, at: u64, fresh: bool) -> i64 {
        if self.one() {
            return 0;
        }
        let song = self
            .after
            .look
            .stood(at)
            .and_then(|stood| self.before.look.when(stood));
        match song {
            Some(there) => there as i64 - at as i64,
            None if fresh => self.before.look.written() as i64 - self.after.look.written() as i64,
            None => self.base,
        }
    }

    /// Puts what has come since the last time after what is in `into`:
    /// in left and right, then out. `false` where it does not go on
    /// from the last there: some was missed, or the song jumped at one
    /// end and not at the other.
    pub fn pull(&mut self, into: &mut Vec<[f32; 4]>) -> bool {
        let head = self.after.look.written();
        let held = self
            .at
            .filter(|at| *at <= head && head - at <= BEHIND && *at > 0);
        let at = held.unwrap_or(head.saturating_sub(START));
        let base = self.based(at, held.is_none());
        let goes_on = held.is_some() && base == self.base;
        self.base = base;
        // The count of what went in at a count of what came out.
        let by = self.base - self.late;
        let there = self.before.look.written() as i64;
        let first = (at as i64).max(there - BEHIND as i64 - by).max(-by).max(0);
        let until = (head as i64).min(there - by);
        if until <= first {
            self.at = Some(at);
            return goes_on;
        }
        let (n, from) = ((until - first) as usize, into.len());
        into.resize(from + n, [0.0; 4]);
        let new = &mut into[from..];
        let mut read = self
            .after
            .read(first as u64, n, |i, [l, r]| new[i] = [0.0, 0.0, l, r]);
        read &= self.before.read((first + by) as u64, n, |i, x| {
            new[i][..2].copy_from_slice(&x)
        });
        if !read {
            into.truncate(from);
            self.at = None;
            return false;
        }
        self.at = Some(until as u64);
        goes_on && first == at as i64
    }
}
