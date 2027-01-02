//! The middle and the sides at one place inside a plugin, kept for an
//! editor to look at. The audio thread writes and never waits, and
//! whoever draws reads whenever it likes: a read may straddle a write
//! by a sample or two, which a picture does not show.

use std::sync::atomic::{AtomicU32, AtomicU64, Ordering};

pub struct Tap {
    ring: Box<[[AtomicU32; 2]]>,
    written: AtomicU64,
}

impl Tap {
    /// One that keeps the last `n` frames.
    pub fn new(n: usize) -> Self {
        Self {
            ring: (0..n.max(1)).map(|_| Default::default()).collect(),
            written: AtomicU64::new(0),
        }
    }

    /// From the audio thread, one frame. Never allocates, locks or
    /// waits.
    #[inline]
    pub fn write(&self, mid: f32, side: f32) {
        let at = self.written.load(Ordering::Relaxed);
        let [m, s] = &self.ring[(at % self.ring.len() as u64) as usize];
        m.store(mid.to_bits(), Ordering::Relaxed);
        s.store(side.to_bits(), Ordering::Relaxed);
        self.written.store(at + 1, Ordering::Release);
    }

    /// How many frames have ever been written: one that stands still is
    /// one nothing is written to now.
    pub fn written(&self) -> u64 {
        self.written.load(Ordering::Acquire)
    }

    /// What has been written since `from` frames had been, oldest first,
    /// with how many have been by now and whether that is all of it: not,
    /// where more was written than it keeps. Not for the audio thread.
    pub fn after(&self, from: u64, mid: &mut Vec<f32>, side: &mut Vec<f32>) -> (u64, bool) {
        let (end, len) = (self.written(), self.ring.len() as u64);
        mid.clear();
        side.clear();
        let start = from.min(end).max(end.saturating_sub(len));
        for at in start..end {
            let frame = &self.ring[(at % len) as usize];
            let [m, s] = [0, 1].map(|k| f32::from_bits(frame[k].load(Ordering::Relaxed)));
            mid.push(m);
            side.push(s);
        }
        // Written on meanwhile, and so far that the first of it was gone
        // over, it is not what it was.
        (end, start == from && self.written() - start <= len)
    }

    /// All it keeps, oldest first; fewer if fewer have been written.
    /// Not for the audio thread.
    pub fn read(&self, mid: &mut Vec<f32>, side: &mut Vec<f32>) {
        let (end, len) = (self.written(), self.ring.len() as u64);
        mid.clear();
        side.clear();
        for at in end.saturating_sub(len)..end {
            let frame = &self.ring[(at % len) as usize];
            let [m, s] = [0, 1].map(|k| f32::from_bits(frame[k].load(Ordering::Relaxed)));
            mid.push(m);
            side.push(s);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_last_of_what_was_written_is_read_in_the_order_it_came() {
        let tap = Tap::new(3);
        let (mut mid, mut side) = (vec![9.0], vec![9.0]);
        tap.read(&mut mid, &mut side);
        assert!(mid.is_empty() && side.is_empty() && tap.written() == 0);
        (1..=5).for_each(|k| tap.write(k as f32, -k as f32));
        tap.read(&mut mid, &mut side);
        assert_eq!((mid, side), (vec![3.0, 4.0, 5.0], vec![-3.0, -4.0, -5.0]));
        assert_eq!(tap.written(), 5);
    }

    #[test]
    fn what_came_since_is_read_once_and_what_was_lost_is_said() {
        let tap = Tap::new(4);
        let (mut mid, mut side) = (Vec::new(), Vec::new());
        // How many more are written, and what is then read from where the
        // last reading ended.
        let cases: [(u32, &[f32], bool); 4] = [
            (2, &[1.0, 2.0], true),
            (0, &[], true),
            (4, &[3.0, 4.0, 5.0, 6.0], true),
            (6, &[9.0, 10.0, 11.0, 12.0], false),
        ];
        let (mut from, mut next) = (0, 0.0);
        for (more, read, whole) in cases {
            for _ in 0..more {
                next += 1.0;
                tap.write(next, -next);
            }
            let got = tap.after(from, &mut mid, &mut side);
            assert_eq!((mid.as_slice(), got.1), (read, whole), "after {from}");
            from = got.0;
        }
    }
}
