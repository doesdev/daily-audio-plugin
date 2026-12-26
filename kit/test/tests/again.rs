//! A capture run again, on a plugin small enough to say by hand what
//! ought to come of it.

use kit::{Asset, Block, Info, Param, Plugin, Role, Runner, Spec, state};
use kit_probe::wav;
use kit_test::again;
use serde_json::{Value, json};
use std::path::{Path, PathBuf};

const RATE: f32 = 48_000.0;
const FRAMES: usize = 96_000;
const LATE: usize = 64;
const GAIN: usize = 0;

/// Holds the sound `LATE` frames, and turns it by its one setting.
struct Held {
    past: [Vec<f32>; 2],
    at: usize,
}

impl Plugin for Held {
    const INFO: &'static Info = &Info {
        name: "Held",
        vendor: kit::VENDOR,
        url: "",
        description: "",
        version: "0.0.0",
        clap_id: "dev.doesdev.test-held",
        vst3_processor: [1, 2, 3, 4],
        vst3_controller: [5, 6, 7, 8],
        role: Role::Effect,
        audio_in: 2,
        audio_out: 2,
        midi_in: false,
        midi_out: false,
        size: (400, 300),
        min_size: (200, 150),
    };
    const PARAMS: &'static [Param] = &[kit::range(0, "gain", "Gain", "", (0.0, 1.0, 0.5), "")];
    const ASSETS: &'static [Asset] = &[];

    fn new() -> Self {
        Self {
            past: [vec![0.0; LATE], vec![0.0; LATE]],
            at: 0,
        }
    }

    fn prepare(&mut self, _: f32, _: usize) {}

    fn latency(&self) -> u32 {
        LATE as u32
    }

    fn process(&mut self, block: &mut Block) {
        let gain = block.value(GAIN);
        let frames = block.frames();
        for (ch, past) in self.past.iter_mut().enumerate() {
            let (from, to) = block.io(ch);
            for i in 0..frames {
                let past = &mut past[(self.at + i) % LATE];
                to[i] = std::mem::replace(past, from[i]) * gain;
            }
        }
        self.at = (self.at + frames) % LATE;
    }
}

fn noise() -> Vec<Vec<f32>> {
    let one = kit_test::signals::white(RATE, 0.5);
    let ch = |from: usize| (0..FRAMES).map(|i| one[(i + from) % one.len()]).collect();
    vec![ch(0), ch(977)]
}

// A capture as it is left by an instance whose gain went from half to
// `gain` at `frame` of it, and that was `turned` besides.
fn kept(name: &str, gain: f64, frame: usize, turned: f32, more: Value) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("kit-again-{name}-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let before = noise();
    let after: Vec<Vec<f32>> = before
        .iter()
        .map(|ch| {
            let gain_at = |i: usize| {
                if i < frame { 0.5 } else { gain as f32 }
            };
            ch.iter()
                .enumerate()
                .map(|(i, x)| x * gain_at(i) * turned)
                .collect()
        })
        .collect();
    wav::write(&dir.join("before.wav"), RATE as u32, &before).unwrap();
    wav::write(&dir.join("after.wav"), RATE as u32, &after).unwrap();
    let spec = Spec::of::<Held>();
    let mut values = spec.defaults();
    values[GAIN] = gain;
    std::fs::write(dir.join("1-held.state"), state::encode(&spec, &values)).unwrap();
    let mut said = json!({
        "schema": "dap-capture-1",
        "what": { "clap_id": Held::INFO.clap_id, "state": "1-held.state" },
        "moves": [{ "key": "gain", "from": 0.5, "to": gain, "frame": frame }],
    });
    for (key, value) in more.as_object().unwrap() {
        said[key] = value.clone();
    }
    std::fs::write(dir.join("capture.json"), said.to_string()).unwrap();
    dir
}

fn gone(dir: &Path) {
    std::fs::remove_dir_all(dir).ok();
}

#[test]
fn what_has_not_changed_since_comes_back_to_the_bit_moves_and_all() {
    let dir = kept("same", 0.25, 48_000, 1.0, json!({}));
    let again = again::run::<Held>(&dir).unwrap();
    assert_eq!(again.off_db, [None, None]);
    assert_eq!((again.moved, again.unplaced), (1, 0));
    assert!(again.louder_db.abs() < 1e-9);
    gone(&dir);
}

#[test]
fn what_has_changed_is_said_by_how_much() {
    // It came out at half of what it does now: as far off as it is loud.
    let dir = kept("changed", 0.25, 48_000, 0.5, json!({}));
    let again = again::run::<Held>(&dir).unwrap();
    for off in &again.off_db {
        assert!(off.unwrap().abs() < 0.01, "{:?}", again.off_db);
    }
    assert!((again.louder_db - 6.02).abs() < 0.01, "{}", again.louder_db);
    gone(&dir);
}

#[test]
fn a_move_that_cannot_be_placed_is_said() {
    let moved = json!([{ "key": "gain", "from": 0.5, "to": 0.25, "frame": null }]);
    let dir = kept("unplaced", 0.25, 48_000, 1.0, json!({ "moves": moved }));
    let again = again::run::<Held>(&dir).unwrap();
    assert_eq!((again.moved, again.unplaced), (0, 1));
    assert!(again.off_db[0].is_some() && again.off_db[1].is_none());
    gone(&dir);
}

#[test]
fn a_capture_of_something_else_is_not_run() {
    let cases = [
        (
            json!({ "what": { "clap_id": "dev.doesdev.other", "state": "1-held.state" } }),
            "it is of dev.doesdev.other",
        ),
        (json!({ "chain": { "whole": true } }), "a whole chain"),
        (
            json!({ "what": { "clap_id": Held::INFO.clap_id, "state": "../1-held.state" } }),
            "no saved state",
        ),
    ];
    for (i, (more, why)) in cases.into_iter().enumerate() {
        let dir = kept(&format!("other-{i}"), 0.25, 48_000, 1.0, more);
        let said = again::run::<Held>(&dir).unwrap_err();
        assert!(said.contains(why), "{said}");
        gone(&dir);
    }
    // And the plugin it is held against does run.
    assert_eq!(Runner::<Held>::new(RATE, 64).latency(), LATE as u32);
}
