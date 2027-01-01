//! Puts installed plugins of any maker's in one chain, plays a voice
//! through it, and opens the same chain in another from what a preset
//! would carry: `cargo run --release -p kit-chain --example
//! kit-chain-tried -- FOLDER[;FOLDER] NAME...`. It opens no sound device
//! and shows no window. Each name is the plugin's whole name, with
//! `CLAP:` before it for the CLAP. Then notes are played to the chain
//! with no other sound going in, for what an instrument in it gives.

#[path = "../tests/common/mod.rs"]
mod common;

use common::{BLOCK, Open};
use kit::Event;
use serde_json::{Value, json};
use std::path::PathBuf;
use std::time::Instant;

#[cfg(windows)]
fn turn() {
    use std::ffi::c_void;
    #[link(name = "user32")]
    unsafe extern "system" {
        fn PeekMessageW(m: *mut [u64; 6], w: *mut c_void, lo: u32, hi: u32, take: u32) -> i32;
        fn DispatchMessageW(m: *const [u64; 6]) -> isize;
    }
    let mut m = [0u64; 6];
    // SAFETY: a message fits in 48 bytes, and it outlives each call.
    unsafe {
        while PeekMessageW(&mut m, std::ptr::null_mut(), 0, 0, 1) != 0 {
            DispatchMessageW(&m);
        }
    }
}

#[cfg(not(windows))]
fn turn() {}

const KEYS: [u8; 4] = [48, 55, 60, 64];
const EACH: usize = 12_000;

fn let_go(_: usize) -> Vec<Event> {
    let up = |key| Event {
        offset: 0,
        data: [0x80, key, 0],
    };
    KEYS.map(up).to_vec()
}

// A note a quarter of a second, held for half of that.
fn notes(at: usize) -> Vec<Event> {
    let falls = |from: usize| (at + BLOCK - 1 - from) / EACH * EACH + from;
    let key = |on: usize| KEYS[on / EACH % 4];
    let down = falls(0);
    let up = (at + BLOCK > EACH / 2).then(|| falls(EACH / 2));
    let on = (down >= at).then(|| (down, [0x90, key(down), 100]));
    let off = up
        .filter(|up| *up >= at)
        .map(|up| (up, [0x80, key(up - EACH / 2), 0]));
    let all = [on, off].into_iter().flatten();
    all.map(|(when, data)| Event {
        offset: (when - at) as u32,
        data,
    })
    .collect()
}

fn picked(open: &mut Open, name: &str, key: usize) -> Option<Value> {
    let (format, name) = match name.strip_prefix("CLAP:") {
        Some(name) => ("CLAP", name),
        None => ("VST3", name),
    };
    open.say(json!({ "pick": name, "format": format, "for": name }));
    let all = open.until("picked", |_| true)["all"].clone();
    let mut one = all
        .as_array()?
        .iter()
        .find(|one| one["name"] == name)?
        .clone();
    one["key"] = json!(key);
    Some(one)
}

fn settles(open: &mut Open) {
    for _ in 0..15 {
        open.stay(0.1);
        turn();
    }
}

fn peak(sound: &[Vec<f32>]) -> f32 {
    assert!(sound.iter().flatten().all(|x| x.is_finite()), "not numbers");
    sound
        .iter()
        .flatten()
        .fold(0.0, |most, x| most.max(x.abs()))
}

fn main() {
    kit::send::alone();
    let mut args = std::env::args().skip(1);
    let folders = args.next().expect("which folder");
    let folders: Vec<PathBuf> = folders.split(';').map(PathBuf::from).collect();
    let names: Vec<String> = args.collect();
    let mut open = Open::among(folders.clone());
    open.say(json!({ "open": true, "list": true }));
    open.until("there", |_| true);
    let steps: Vec<Value> = names
        .iter()
        .zip(1..)
        .filter_map(|(name, key)| {
            let one = picked(&mut open, name, key);
            if one.is_none() {
                println!("!! no {name} there");
            }
            one
        })
        .collect();
    let count = steps.len();
    let plays = |said: &Value| {
        let joints = said["joints"].as_array();
        joints.is_some_and(|all| all.len() == count + 1)
    };
    open.say(json!({ "chain": {
        "form": 1, "last": count, "hands": [], "steps": steps,
    } }));
    open.until("river", plays);
    settles(&mut open);
    let began = Instant::now();
    let first = open.all();
    let took = began.elapsed().as_secs_f64() / (first[0].len() as f64 / 48_000.0);
    println!(
        "{count} in a chain: peak {:.3}, {:.1}% of a core",
        peak(&first),
        took * 100.0
    );

    let carried = open.carried();
    let mut other = Open::among(folders);
    other.say(json!({ "open": true }));
    other.give(&carried);
    let laid = other.until("laid", |_| true)["chain"].clone();
    other.say(json!({ "chain": laid }));
    other.until("river", plays);
    settles(&mut other);
    // Twice through each, since what wobbles or drifts is never the same
    // from one time to the next.
    let (a, b) = ([open.all(), open.all()], [other.all(), other.all()]);
    let level = |x: &[Vec<f32>]| {
        let sum: f64 = x.iter().flatten().map(|x| (*x as f64).powi(2)).sum();
        10.0 * (sum / (2 * x[0].len()) as f64).log10()
    };
    println!(
        "opened again in another: {:.2?} dB, and it was {:.2?}",
        b.each_ref().map(|x| level(x)),
        a.each_ref().map(|x| level(x))
    );
    for (which, chain) in [("played to", &mut open), ("the other", &mut other)] {
        chain.sound.iter_mut().for_each(|ch| ch.fill(0.0));
        chain.stay(1.0);
        chain.gave.clear();
        chain.notes = Some(notes);
        chain.stay(1.5);
        println!(
            "{which}: peak {:.3}",
            peak(std::slice::from_ref(&chain.gave))
        );
        let (had, long) = (chain.gave.len(), 48_000 * 4);
        // Whatever was down when they stopped is let go of.
        chain.notes = Some(let_go);
        chain.play();
        chain.notes = Some(|_| Vec::new());
        while chain.gave.len() < had + long {
            chain.stay(0.2);
        }
        let end = vec![chain.gave[chain.gave.len() - 4800..].to_vec()];
        println!("    and four seconds after the last: {:.5}", peak(&end));
    }
    drop(open);
    turn();
    drop(other);
    turn();
    let told = kit_hold::Library::leave();
    println!("let go of, {told} files told so");
}
