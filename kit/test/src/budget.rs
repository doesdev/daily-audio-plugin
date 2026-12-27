//! The realtime budget every plugin is held to: a counting allocator,
//! and the cost of processing a signal as a fraction of real time.

use std::alloc::{GlobalAlloc, Layout, System};
use std::cell::Cell;
use std::sync::RwLock;
use std::time::{Duration, Instant};

/// Mean share of real time one instance may spend, at any rate and
/// block: a tenth of a core.
pub const MEAN_CEILING: f64 = 0.10;
/// Share of its own length the slowest block may take.
pub const WORST_CEILING: f64 = 0.50;

pub const RATES: [f32; 3] = [44_100.0, 48_000.0, 96_000.0];
/// Down to the smallest buffers a person tracking through a session
/// runs: that is where a plugin's cost is felt first, as dropouts.
pub const BLOCKS: [usize; 4] = [16, 32, 64, 4096];

// How many more times one that is over is measured, after all the rest.
// Something else on the machine can take its time for a second or two,
// and only ever adds to it: what is over by itself is over every time.
const AGAIN: usize = 2;

// Timed passes after one warm-up; each block's time is the median.
const RUNS: usize = 5;

// ---- Allocations

/// Counts allocations made on a thread while it is counting.
pub struct Counting;

thread_local! {
    static COUNT: Cell<Option<usize>> = const { Cell::new(None) };
}

fn note() {
    let _ = COUNT.try_with(|c| c.set(c.get().map(|n| n + 1)));
}

unsafe impl GlobalAlloc for Counting {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        note();
        unsafe { System.alloc(layout) }
    }

    unsafe fn alloc_zeroed(&self, layout: Layout) -> *mut u8 {
        note();
        unsafe { System.alloc_zeroed(layout) }
    }

    unsafe fn realloc(&self, ptr: *mut u8, layout: Layout, size: usize) -> *mut u8 {
        note();
        unsafe { System.realloc(ptr, layout, size) }
    }

    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        note();
        unsafe { System.dealloc(ptr, layout) }
    }
}

/// Allocations and frees `f` made on this thread.
pub fn allocations(f: impl FnOnce()) -> usize {
    // Never beside a timing pass, which it would slow.
    let _shared = ALONE.read().unwrap_or_else(|e| e.into_inner());
    COUNT.set(Some(0));
    f();
    COUNT.replace(None).unwrap_or(0)
}

// ---- Cost

/// Processing cost as a fraction of real time.
#[derive(Debug, Clone, Copy)]
pub struct Cost {
    /// Over the whole signal: the share of a core one instance takes.
    pub mean: f64,
    /// The slowest block against its own length.
    pub worst: f64,
}

impl Cost {
    pub fn within(&self) -> bool {
        self.within_a_mean_of(MEAN_CEILING)
    }

    /// The same against a mean of the caller's, for the one plugin
    /// the owner has given more room (`docs/decisions/0013`).
    pub fn within_a_mean_of(&self, mean: f64) -> bool {
        self.mean < mean && self.worst < WORST_CEILING
    }
}

// Timing passes share the machine with nothing else from their binary:
// a timing pass holds this alone, and every allocation count holds it
// shared, so no test's processing runs beside a pass.
static ALONE: RwLock<()> = RwLock::new(());

/// Runs fresh instances from `make` over `audio` in `block`-sized
/// blocks, `process` doing one block.
pub fn cost<S>(
    rate: f32,
    block: usize,
    audio: &[f32],
    mut make: impl FnMut() -> S,
    mut process: impl FnMut(&mut S, &[f32]),
) -> Cost {
    let _alone = ALONE.write().unwrap_or_else(|e| e.into_inner());
    let chunks: Vec<&[f32]> = audio.chunks(block).collect();
    let mut times = vec![vec![Duration::ZERO; RUNS]; chunks.len()];

    for run in 0..=RUNS {
        let mut instance = make();
        for (i, chunk) in chunks.iter().enumerate() {
            let at = Instant::now();
            process(&mut instance, chunk);
            let took = at.elapsed();
            if run > 0 {
                times[i][run - 1] = took;
            }
        }
    }

    let medians: Vec<f64> = times
        .iter_mut()
        .map(|t| {
            t.sort();
            t[RUNS / 2].as_secs_f64()
        })
        .collect();
    let mean = medians.iter().sum::<f64>() / (audio.len() as f64 / rate as f64);
    let worst = medians
        .iter()
        .zip(&chunks)
        .map(|(t, c)| t / (c.len() as f64 / rate as f64))
        .fold(0.0, f64::max);
    Cost { mean, worst }
}

/// The cost at every rate and block, with any over the ceilings, as
/// lines a failing test prints.
pub fn over(at: impl FnMut(f32, usize) -> Cost) -> Vec<String> {
    over_a_mean_of(MEAN_CEILING, at)
}

/// The same against a mean of the caller's. One that is over is
/// measured again once the rest have been, against the same ceilings,
/// and is over only if it always is.
pub fn over_a_mean_of(mean: f64, mut at: impl FnMut(f32, usize) -> Cost) -> Vec<String> {
    let mut measured = |(rate, block): (f32, usize), said: &str| {
        let cost = at(rate, block);
        let line = format!(
            "{rate} Hz, {block} block: mean {:.2}%, worst block {:.1}%",
            cost.mean * 100.0,
            cost.worst * 100.0
        );
        eprintln!("{line}{said}");
        (!cost.within_a_mean_of(mean)).then_some(line)
    };
    let every = RATES
        .iter()
        .flat_map(|rate| BLOCKS.map(|block| (*rate, block)));
    let mut over: Vec<_> = every
        .filter_map(|at| Some((at, measured(at, "")?)))
        .collect();
    for _ in 0..AGAIN {
        over = over
            .into_iter()
            .filter_map(|(at, _)| Some((at, measured(at, ", measured again")?)))
            .collect();
    }
    over.into_iter().map(|(_, line)| line).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn one_that_is_over_is_over_only_if_it_is_when_measured_again() {
        let (cheap, dear) = (0.06, 0.12);
        // How many times 48 kHz in blocks of 16 comes out dear before it
        // comes out as it is, and how many are then over.
        for (times, want) in [(0, 0), (1, 0), (AGAIN, 0), (AGAIN + 1, 1), (99, 1)] {
            let (mut seen, mut asked) = (0, 0);
            let over = over(|rate, block| {
                asked += 1;
                let here = (rate, block) == (48_000.0, 16);
                seen += usize::from(here);
                let mean = if here && seen <= times { dear } else { cheap };
                Cost { mean, worst: 0.2 }
            });
            assert_eq!(over.len(), want, "dear {times} times");
            // Nothing that was within is asked again.
            let every = RATES.len() * BLOCKS.len();
            assert_eq!(asked, every + times.min(AGAIN), "dear {times} times");
        }
    }

    #[test]
    fn a_plugin_given_more_room_is_held_to_that_and_to_the_same_worst_block() {
        let cost = |mean, worst| Cost { mean, worst };
        // (the cost, within a tenth, within 15%)
        let cases = [
            (cost(0.07, 0.2), true, true),
            (cost(0.12, 0.2), false, true),
            (cost(0.16, 0.2), false, false),
            // More room on average is none for the slowest block.
            (cost(0.07, 0.6), false, false),
            (cost(0.12, 0.6), false, false),
        ];
        for (cost, a_tenth, more) in cases {
            assert_eq!(cost.within(), a_tenth, "{cost:?}");
            assert_eq!(cost.within_a_mean_of(0.15), more, "{cost:?}");
            let every = RATES.len() * BLOCKS.len();
            assert_eq!(over(|_, _| cost).len(), if a_tenth { 0 } else { every });
            let over_more = over_a_mean_of(0.15, |_, _| cost).len();
            assert_eq!(over_more, if more { 0 } else { every });
        }
    }
}
