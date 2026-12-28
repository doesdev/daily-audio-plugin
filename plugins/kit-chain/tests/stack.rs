//! A chain with our own largest plugins put in it, on what a host's own
//! thread has to give. In a file of its own: what goes wrong here ends
//! the program it is run in.

mod common;

use common::Open;
use kit::look::{Answer, Look};
use kit_hold::{Library, file_of};
use serde_json::{Value, json};
use std::path::PathBuf;
use std::time::{Duration, Instant};

/// Half of what the thread a host makes plugins on has on Windows: the
/// host is on it too, and so is whatever window the page is in.
const HALF: usize = 512 * 1024;

const VALVE: [&str; 3] = ["Kit Valve", "kit-valve", "dev.doesdev.kit-valve"];
const ROOM: [&str; 3] = ["Kit Room", "kit-room", "dev.doesdev.kit-room"];

fn folder() -> PathBuf {
    kit::send::alone();
    let folder = kit::built::scratch("kit-chain-stack");
    for [name, package, _] in [VALVE, ROOM] {
        let to = folder.join(name).with_extension("clap");
        std::fs::copy(kit::built::library(package, &file_of(package)), &to).unwrap();
        assert!(Library::open(&to).expect("a plugin").alone());
    }
    folder
}

fn chain(steps: &[[&str; 3]]) -> Value {
    let step = |(at, [name, _, id]): (usize, &[&str; 3])| {
        json!({
            "kind": "ours", "plugin": name, "file": name, "clap": id,
            "maker": kit::VENDOR, "version": "1", "key": at + 1, "match": true,
        })
    };
    let steps: Vec<Value> = steps.iter().enumerate().map(step).collect();
    json!({ "form": 1, "last": steps.len(), "hands": [], "steps": steps })
}

// Plays until each step says how loud it is, which it does once it is
// in the chain and sounding.
fn in_it(open: &mut Open, look: &Look, many: usize) {
    let until = Instant::now() + Duration::from_secs(20);
    loop {
        open.play();
        look.go_on();
        let told = look.about().chain.clone().unwrap_or_default();
        let told: Value = serde_json::from_str(&told).unwrap_or_default();
        let steps = told["steps"].as_array().cloned().unwrap_or_default();
        if steps.iter().filter(|step| step["uid"].is_string()).count() == many {
            return;
        }
        assert!(Instant::now() < until, "{many} never came: {told}");
    }
}

fn copied(open: &mut Open, look: &Look) -> bool {
    let (values, sound) = (open.values(), [0.1f32; 600]);
    let until = Instant::now() + Duration::from_secs(20);
    let mut asked = None;
    while Instant::now() < until {
        look.go_on();
        open.play();
        asked = asked.or_else(|| look.try_out(512, false, &values, [&sound, &sound]));
        match asked.map(|asked| look.tried(asked)) {
            Some(Answer::Yes(_)) => return true,
            Some(Answer::No) => return false,
            _ => (),
        }
    }
    false
}

// The host went down with the last of these: Kit Valve was in the chain,
// and a copy of it all was made to be tried.
#[test]
fn a_chain_of_ours_is_put_together_and_copied_on_half_a_hosts_stack() {
    let folder = folder();
    let ran = std::thread::Builder::new()
        .stack_size(HALF)
        .spawn(move || {
            let mut open = Open::new(&folder);
            let look = open.look();
            for steps in [&[VALVE][..], &[VALVE, ROOM]] {
                open.say(json!({ "open": true, "chain": chain(steps) }));
                in_it(&mut open, &look, steps.len());
                assert!(copied(&mut open, &look), "{} were not", steps.len());
            }
        })
        .expect("a thread to run it on")
        .join();
    assert!(ran.is_ok());
}
