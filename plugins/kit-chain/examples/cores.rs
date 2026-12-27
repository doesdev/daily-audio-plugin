//! What it would take to play the lanes of a chain on several cores at
//! once with no more latency: how long each block takes in line and
//! handed out, and how late the latest is. It opens no device and holds
//! no plugin: what is in each lane is a stand-in that only takes time.
//! `cargo run --release -p kit-chain --example kit-chain-cores`. The
//! numbers it gave are in `docs/decisions/0025-one-core-for-a-chain.md`.

use std::hint::{black_box, spin_loop};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::thread::{self, Thread};
use std::time::{Duration, Instant};

const RATE: f64 = 48_000.0;
const BLOCK: usize = 64;
const LANES: usize = 4;
const SECONDS: f64 = 20.0;

// Both the thread that plays and those who help it are what Windows
// calls Pro Audio, as those of a host are.
#[cfg(windows)]
fn hurried() {
    #[link(name = "avrt")]
    unsafe extern "system" {
        fn AvSetMmThreadCharacteristicsW(task: *const u16, index: *mut u32) -> isize;
    }
    let task: Vec<u16> = "Pro Audio\0".encode_utf16().collect();
    let mut index = 0;
    // SAFETY: the name ends in nought and both outlive the call.
    let got = unsafe { AvSetMmThreadCharacteristicsW(task.as_ptr(), &mut index) };
    assert_ne!(got, 0, "it would not hurry");
}
#[cfg(not(windows))]
fn hurried() {}

// So many turns of a filter over a block: something that takes time
// and cannot be left out.
fn works(turns: usize) {
    let (mut a, mut b) = (0.1f32, 0.2f32);
    for i in 0..turns * BLOCK {
        let x = (i & 63) as f32 * 0.01 + a * 0.4 - b * 0.2;
        (a, b) = (black_box(x), a);
    }
    black_box((a, b));
}

fn turns_for(micros: f64) -> usize {
    works(20_000);
    let began = Instant::now();
    works(20_000);
    let one = began.elapsed().as_secs_f64() * 1e6 / 20_000.0;
    (micros / one) as usize
}

struct Helper {
    asked: AtomicUsize,
    done: AtomicUsize,
    over: AtomicBool,
}

#[derive(Clone, Copy, PartialEq)]
enum Way {
    InLine,
    // Asleep between blocks.
    Woken,
    // Awake all the time, each on a core of its own.
    Awake,
}

fn helpers(way: Way, turns: usize) -> Vec<(Arc<Helper>, Thread, thread::JoinHandle<()>)> {
    let count = if way == Way::InLine { 0 } else { LANES - 1 };
    let start = |_| {
        let helper = Arc::new(Helper {
            asked: AtomicUsize::new(0),
            done: AtomicUsize::new(0),
            over: AtomicBool::new(false),
        });
        let mine = helper.clone();
        let handle = thread::spawn(move || {
            hurried();
            let mut done = 0;
            while !mine.over.load(Ordering::Acquire) {
                if mine.asked.load(Ordering::Acquire) == done {
                    match way {
                        Way::Woken => thread::park(),
                        _ => spin_loop(),
                    }
                    continue;
                }
                works(turns);
                done += 1;
                mine.done.store(done, Ordering::Release);
            }
        });
        (helper, handle.thread().clone(), handle)
    };
    (0..count).map(start).collect()
}

fn blocks(way: Way, turns: usize) -> Vec<f64> {
    let helpers = helpers(way, turns);
    let every = Duration::from_secs_f64(BLOCK as f64 / RATE);
    let count = (SECONDS / every.as_secs_f64()) as usize;
    let mut took = Vec::with_capacity(count);
    let mut next = Instant::now() + Duration::from_millis(100);
    for block in 1..=count {
        // Asleep until it is asked for, as a host's is: one that never
        // rests is soon made to by Windows.
        thread::sleep(next.saturating_duration_since(Instant::now()));
        next += every;
        let began = Instant::now();
        for (helper, thread, _) in &helpers {
            helper.asked.store(block, Ordering::Release);
            if way == Way::Woken {
                thread.unpark();
            }
        }
        (helpers.len()..LANES).for_each(|_| works(turns));
        for (helper, _, _) in &helpers {
            while helper.done.load(Ordering::Acquire) != block {
                spin_loop();
            }
        }
        took.push(began.elapsed().as_secs_f64() * 1e6);
    }
    for (helper, thread, handle) in helpers {
        helper.over.store(true, Ordering::Release);
        thread.unpark();
        drop(handle.join());
    }
    took.sort_by(f64::total_cmp);
    took
}

fn main() {
    hurried();
    let late = BLOCK as f64 / RATE * 1e6;
    println!("a block of {BLOCK} lasts {late:.0} us; {LANES} lanes, {SECONDS} s of each");
    println!("| each lane | way | middle | 1 in 1000 | latest | too late |");
    for micros in [4.0, 40.0, 200.0] {
        let turns = turns_for(micros);
        for (way, name) in [
            (Way::InLine, "one core"),
            (Way::Woken, "helpers woken"),
            (Way::Awake, "helpers awake"),
        ] {
            let took = blocks(way, turns);
            let at = |part: f64| took[((took.len() - 1) as f64 * part) as usize];
            let missed = took.iter().filter(|us| **us > late).count();
            println!(
                "| {micros} us | {name} | {:.1} us | {:.1} us | {:.1} us | {missed} of {} |",
                at(0.5),
                at(0.999),
                at(1.0),
                took.len()
            );
        }
    }
}
