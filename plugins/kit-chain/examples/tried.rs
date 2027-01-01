//! Puts installed plugins of any maker's in one chain, plays a voice
//! through it, and opens the same chain in another from what a preset
//! would carry: `cargo run --release -p kit-chain --example
//! kit-chain-tried -- FOLDER NAME...`. It opens no sound device and shows
//! no window. Each name is the plugin's whole name.

#[path = "../tests/common/mod.rs"]
mod common;

use common::Open;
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

fn picked(open: &mut Open, name: &str, key: usize) -> Option<Value> {
    open.say(json!({ "pick": name, "format": "VST3", "for": name }));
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
    let folder = PathBuf::from(args.next().expect("which folder"));
    let names: Vec<String> = args.collect();
    let mut open = Open::new(&folder);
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
    let mut other = Open::new(&folder);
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
    drop(open);
    turn();
    drop(other);
    turn();
    let told = kit_hold::Library::leave();
    println!("let go of, {told} files told so");
}
