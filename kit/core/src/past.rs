//! What every meter was over the last two minutes, kept while no
//! editor is open, so that one that opens has a picture of the past
//! and does not start from nothing.
//!
//! The audio thread writes a slot thirty times a second of sound, the
//! meters as they then stood and when it was; whoever opens the editor
//! reads them all once. Nothing here waits: a slot being written over
//! as it is read is one of the oldest, and is left out. A render is not
//! kept: it goes by faster than it is heard, and would leave a picture
//! of nothing anyone was listening to.

use crate::Param;
use std::sync::OnceLock;
use std::sync::atomic::{AtomicU32, AtomicU64, Ordering};
use std::time::Instant;

/// How many slots a second of sound has.
pub const RATE: f32 = 30.0;
/// How many are kept: two minutes.
pub const SLOTS: usize = 3600;

#[derive(Default)]
pub struct Past {
    held: OnceLock<Held>,
}

struct Held {
    // A slot is when it was, in ms since this was made, and then every
    // meter as the bits of a single.
    cells: Box<[AtomicU32]>,
    wide: usize,
    born: Instant,
    written: AtomicU64,
    // How many samples have gone by since the last slot. The audio
    // thread's own.
    since: AtomicU32,
    // Each meter since the last slot: a level at its loudest, or least
    // where it is a gain, as an editor is told it, and any other as it
    // stands (`Param::kept`). As bits, and nought for nothing yet.
    now: Box<[AtomicU64]>,
}

/// The meters as they were, `ago` ms before they were asked for.
#[derive(Debug, Clone, PartialEq)]
pub struct Was {
    pub ago: u32,
    pub meters: Vec<f32>,
}

impl Past {
    /// Makes room for so many meters, once, before any sound. With
    /// none there is nothing to keep.
    pub fn know(&self, meters: usize) {
        if meters == 0 {
            return;
        }
        let wide = meters + 1;
        let _ = self.held.set(Held {
            cells: (0..wide * SLOTS).map(|_| AtomicU32::new(0)).collect(),
            wide,
            born: Instant::now(),
            written: AtomicU64::new(0),
            since: AtomicU32::new(0),
            now: (0..meters).map(|_| AtomicU64::new(0)).collect(),
        });
    }

    /// From the audio thread, after each block of `n` samples at
    /// `rate`: the meters `rows` as they stand. No allocation and no
    /// waiting.
    pub fn note(&self, n: usize, rate: f32, rows: &[Param], meters: &[f64]) {
        let Some(held) = self.held.get() else {
            return;
        };
        for ((now, row), told) in held.now.iter().zip(rows).zip(meters) {
            let was = now.load(Ordering::Relaxed);
            let told = match row.is_level() {
                true => row.kept(*told).max(was),
                false => told.to_bits(),
            };
            now.store(told, Ordering::Relaxed);
        }
        let since = held.since.load(Ordering::Relaxed) as f32 + n as f32;
        let each = rate / RATE;
        if since < each {
            held.since.store(since as u32, Ordering::Relaxed);
            return;
        }
        // A block longer than a slot is one slot: there is one reading.
        held.since.store((since % each) as u32, Ordering::Relaxed);
        let head = held.written.load(Ordering::Relaxed);
        let at = (head % SLOTS as u64) as usize * held.wide;
        let slot = &held.cells[at..at + held.wide];
        slot[0].store(held.born.elapsed().as_millis() as u32, Ordering::Relaxed);
        for ((cell, now), row) in slot[1..].iter().zip(&held.now).zip(rows) {
            let bits = now.swap(0, Ordering::Relaxed);
            let meter = match row.is_level() {
                true => row.from_kept(bits).unwrap_or(0.0),
                false => f64::from_bits(bits),
            };
            cell.store((meter as f32).to_bits(), Ordering::Relaxed);
        }
        held.written.store(head + 1, Ordering::Release);
    }

    /// Everything kept, oldest first. Allocates: not for the audio
    /// thread.
    pub fn all(&self) -> Vec<Was> {
        let Some(held) = self.held.get() else {
            return Vec::new();
        };
        let head = held.written.load(Ordering::Acquire);
        let first = head.saturating_sub(SLOTS as u64);
        let now = held.born.elapsed().as_millis() as u32;
        let read: Vec<Was> = (first..head)
            .map(|k| {
                let at = (k % SLOTS as u64) as usize * held.wide;
                let slot = &held.cells[at..at + held.wide];
                let of = |cell: &AtomicU32| cell.load(Ordering::Relaxed);
                Was {
                    ago: now.saturating_sub(of(&slot[0])),
                    meters: slot[1..].iter().map(|c| f32::from_bits(of(c))).collect(),
                }
            })
            .collect();
        // Those the audio thread has come round to since, and the one
        // it may be at.
        let head = held.written.load(Ordering::Acquire) + 1;
        let lost = head.saturating_sub(SLOTS as u64).saturating_sub(first);
        read.into_iter().skip(lost as usize).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::meter;

    const TWO: &[Param] = &[
        meter(1, "level", "Level"),
        meter(2, "share", "Share").fraction(),
    ];

    #[test]
    fn a_slot_is_kept_thirty_times_a_second_whatever_the_block() {
        for (rate, block) in [(48_000.0, 64), (44_100.0, 441), (96_000.0, 1024)] {
            let past = Past::default();
            past.know(1);
            let blocks = (rate * 2.0) as usize / block;
            for i in 0..blocks {
                past.note(block, rate, &TWO[1..], &[i as f64 / blocks as f64]);
            }
            let all = past.all();
            assert!((58..=61).contains(&all.len()), "{rate}: {}", all.len());
            let rises = all
                .windows(2)
                .all(|two| two[1].meters[0] > two[0].meters[0]);
            assert!(rises, "oldest first");
        }
        // A long block is one reading, not many of the same.
        let past = Past::default();
        past.know(1);
        (0..4).for_each(|i| past.note(8192, 48_000.0, &TWO[1..], &[f64::from(i)]));
        assert_eq!(past.all().len(), 4);
    }

    #[test]
    fn the_last_two_minutes_are_kept_and_no_more() {
        let past = Past::default();
        assert!(past.all().is_empty(), "nothing is known of it yet");
        past.know(2);
        assert!(past.all().is_empty());
        let written = SLOTS + 500;
        for i in 0..written {
            past.note(1600, 48_000.0, &[TWO[1], TWO[1]], &[i as f64, -1.0]);
        }
        let all = past.all();
        // One may be being written over as they are read.
        assert_eq!(all.len(), SLOTS - 1);
        assert_eq!(all.last().unwrap().meters, [(written - 1) as f32, -1.0]);
        assert_eq!(all[0].meters[0], 501.0);
    }

    #[test]
    fn a_level_is_at_its_loudest_since_the_last_and_anything_else_as_it_stands() {
        let past = Past::default();
        past.know(2);
        for (level, share) in [(0.2, 0.9), (0.8, 0.3), (0.1, 0.4)] {
            past.note(534, 48_000.0, TWO, &[level, share]);
        }
        past.note(1600, 48_000.0, TWO, &[0.05, 0.5]);
        let all: Vec<_> = past.all().into_iter().map(|was| was.meters).collect();
        assert_eq!(all, [[0.8, 0.4], [0.05, 0.5]]);
    }

    #[test]
    fn a_plugin_with_no_meters_keeps_nothing() {
        let past = Past::default();
        past.know(0);
        past.note(48_000, 48_000.0, &[], &[]);
        assert!(past.all().is_empty());
    }
}
