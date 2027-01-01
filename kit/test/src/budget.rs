//! The realtime budget every plugin is held to: a counting allocator,
//! and the cost of processing a signal as a fraction of real time.

use std::alloc::{GlobalAlloc, Layout, System};
use std::cell::Cell;
use std::sync::{Condvar, Mutex, MutexGuard, RwLock};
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

// A timing pass holds this alone, and every allocation count holds it
// shared, so neither of two timings nor a count runs beside another.
static ALONE: RwLock<()> = RwLock::new(());

// ---- Turns
//
// The rest of a suite does run beside a timing, and on a machine of
// four processors made a plugin read up to 1.7 times what it costs
// (1 January 2027). That only ever adds, so one that is within is
// within. One that is over is measured again with nothing of ours
// beside it: every test of a suite says it is at work (`beside`), and
// `alone` waits until none is and has the rest wait.

struct Turns {
    beside: usize,
    // Timings that wait for their turn.
    waiting: usize,
    alone: bool,
}

static TURNS: Mutex<Turns> = Mutex::new(Turns {
    beside: 0,
    waiting: 0,
    alone: false,
});
static CHANGED: Condvar = Condvar::new();

thread_local! {
    // How many times this thread has said it is at work.
    static MINE: Cell<usize> = const { Cell::new(0) };
}

// A test that failed while it held this left it whole.
fn turns_when(ready: impl Fn(&Turns) -> bool) -> MutexGuard<'static, Turns> {
    let turns = TURNS.lock().unwrap_or_else(|e| e.into_inner());
    CHANGED
        .wait_while(turns, |t| !ready(t))
        .unwrap_or_else(|e| e.into_inner())
}

/// Says a test is at work for as long as this is held. It waits for a
/// timing that is running, and lets one that waits for its turn go
/// first, or tests that keep starting would keep it waiting for good.
/// One already at work does not wait for that, so it may say so twice; a
/// thread it starts and waits for must not say so for itself.
#[must_use]
pub struct Beside(());

pub fn beside() -> Beside {
    let begun = MINE.get() > 0;
    turns_when(|t| !t.alone && (begun || t.waiting == 0)).beside += 1;
    MINE.set(MINE.get() + 1);
    Beside(())
}

impl Drop for Beside {
    fn drop(&mut self) {
        turns_when(|_| true).beside -= 1;
        // A thread that is ending may have let go of its own count.
        let _ = MINE.try_with(|m| m.set(m.get() - 1));
        CHANGED.notify_all();
    }
}

/// Runs `f`, which keeps time, with no test of this binary at work. The
/// test that asks is not at work while it waits: two that both asked
/// would otherwise wait for each other for good.
pub fn alone<T>(f: impl FnOnce() -> T) -> T {
    struct Done(usize);
    impl Drop for Done {
        fn drop(&mut self) {
            let mut turns = turns_when(|_| true);
            turns.alone = false;
            turns.beside += self.0;
            drop(turns);
            CHANGED.notify_all();
        }
    }
    let mine = MINE.get();
    let mut turns = turns_when(|_| true);
    turns.beside -= mine;
    turns.waiting += 1;
    drop(turns);
    CHANGED.notify_all();
    let mut turns = turns_when(|t| !t.alone && t.beside == 0);
    turns.waiting -= 1;
    turns.alone = true;
    drop(turns);
    let _done = Done(mine);
    f()
}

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
/// measured again once the rest have been, against the same ceilings
/// and with no other test of its suite at work, and is over only if it
/// always is.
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
    if !over.is_empty() {
        over = alone(|| {
            (0..AGAIN).fold(over, |over, _| {
                over.into_iter()
                    .filter_map(|(at, _)| Some((at, measured(at, ", measured again")?)))
                    .collect()
            })
        });
    }
    over.into_iter().map(|(_, line)| line).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicUsize, Ordering::SeqCst};
    use std::sync::mpsc::channel;
    use std::thread;

    const SOON: Duration = Duration::from_millis(40);

    #[test]
    fn a_timing_waits_for_every_test_at_work_and_they_for_it() {
        let at_work = AtomicUsize::new(0);
        thread::scope(|s| {
            for n in 0..6 {
                let at_work = &at_work;
                s.spawn(move || {
                    for turn in 0..40 {
                        if (n + turn) % 3 == 0 {
                            alone(|| {
                                let others = at_work.load(SeqCst);
                                thread::yield_now();
                                let then = at_work.load(SeqCst);
                                assert_eq!((others, then), (0, 0), "at work beside a timing");
                            });
                            continue;
                        }
                        let _beside = beside();
                        at_work.fetch_add(1, SeqCst);
                        thread::yield_now();
                        at_work.fetch_sub(1, SeqCst);
                    }
                });
            }
        });
    }

    #[test]
    fn two_tests_at_work_may_both_keep_time_and_never_wait_for_good() {
        let (done, both) = channel();
        for _ in 0..2 {
            let done = done.clone();
            thread::spawn(move || {
                let _beside = beside();
                // Both are at work before either asks.
                thread::sleep(SOON);
                let count = allocations(|| {});
                let timed = alone(|| count);
                // And it is at work again after, as it was before.
                let again = MINE.get();
                done.send((timed, again)).unwrap();
            });
        }
        for _ in 0..2 {
            let said = both.recv_timeout(Duration::from_secs(60));
            assert_eq!(said, Ok((0, 1)));
        }
    }

    #[test]
    fn a_timing_gets_its_turn_however_many_tests_keep_starting() {
        // Three that overlap all the time, so that there is never a moment
        // with none at work unless the next one waits.
        let (timed, late) = (AtomicUsize::new(0), AtomicUsize::new(0));
        thread::scope(|s| {
            for n in 0..3 {
                let (timed, late) = (&timed, &late);
                s.spawn(move || {
                    thread::sleep(Duration::from_millis(3 * n));
                    let at = Instant::now();
                    while timed.load(SeqCst) == 0 && late.load(SeqCst) == 0 {
                        let _beside = beside();
                        // It may say so twice, with a timing waiting.
                        thread::sleep(Duration::from_millis(9));
                        let _again = beside();
                        late.fetch_add((at.elapsed() > Duration::from_secs(5)) as usize, SeqCst);
                    }
                });
            }
            thread::sleep(SOON);
            alone(|| timed.store(1, SeqCst));
        });
        assert_eq!(late.load(SeqCst), 0, "kept waiting for five seconds");
    }

    #[test]
    fn one_that_is_over_is_measured_again_with_nothing_at_work_beside_it() {
        let (at_work, done) = (AtomicUsize::new(0), AtomicUsize::new(0));
        thread::scope(|s| {
            for _ in 0..3 {
                s.spawn(|| {
                    while done.load(SeqCst) == 0 {
                        let _beside = beside();
                        at_work.fetch_add(1, SeqCst);
                        thread::sleep(Duration::from_millis(1));
                        at_work.fetch_sub(1, SeqCst);
                    }
                });
            }
            let (mut asked, mut beside_it) = (0, 0);
            let _beside = beside();
            over(|_, _| {
                asked += 1;
                let again = asked > RATES.len() * BLOCKS.len();
                if again {
                    beside_it += at_work.load(SeqCst);
                }
                Cost {
                    mean: 0.12,
                    worst: 0.2,
                }
            });
            // Let go before anything can fail, or they never end.
            done.store(1, SeqCst);
            assert_eq!(beside_it, 0, "a test was at work beside it");
        });
    }

    #[test]
    fn a_timing_that_fails_lets_the_rest_go_on() {
        let failed = thread::spawn(|| alone(|| panic!("as a timing over its limit"))).join();
        assert!(failed.is_err());
        drop(beside());
        alone(|| {});
    }

    // One that does not would run beside a timing and be counted in it.
    #[test]
    fn every_test_of_a_suite_says_it_is_at_work() {
        let suite = include_str!("lib.rs");
        let tests: Vec<_> = suite.split("#[test]").skip(1).collect();
        assert!(tests.len() > 40, "the suite is not where this looks");
        for test in tests {
            let (name, body) = test.split_once("() {").unwrap();
            assert!(
                body.trim_start()
                    .starts_with("let _beside = $crate::budget::beside();"),
                "{name}"
            );
        }
    }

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
