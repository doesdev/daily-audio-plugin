//! A plugin for the tests to put in a chain, from a file of its own.
//! What it gives depends on what came before, how late it is on a
//! setting, and how loud a sidechain is counts.

use kit::{Block, Hand, Info, Param, Plugin, Role, Side, Transport, range};
use std::collections::VecDeque;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};

#[path = "../tests/step/mod.rs"]
mod step;

use step::{BAR, BARS, DRIVE, KEYED, LATE, LATER, LOOP_END, LOOP_START, LOOPING, SAYS, SLOW};

static ALIVE: AtomicUsize = AtomicUsize::new(0);

/// How many there are that play, or are ready to: for a test to see
/// that none is left behind.
#[unsafe(no_mangle)]
pub extern "C" fn steps_alive() -> usize {
    ALIVE.load(Ordering::SeqCst)
}

static NUDGED: AtomicBool = AtomicBool::new(false);

/// Has one of them turn its own Drive up to 6, as a person does in its
/// editor.
#[unsafe(no_mangle)]
pub extern "C" fn step_nudged() {
    NUDGED.store(true, Ordering::SeqCst);
}

struct Turns;

impl Side for Turns {
    fn tick(&mut self, hand: &Hand) {
        if NUDGED.swap(false, Ordering::SeqCst) {
            hand.set(0, Step::PARAMS[0].normalized(6.0));
        }
    }
}

pub struct Step {
    low: [f32; 2],
    late: usize,
    rendering: bool,
    kept: VecDeque<[f32; 2]>,
}

// What was asked of where the song is, or `None` for the sound.
fn said(song: &Transport, what: f64) -> Option<f64> {
    let cycle = song.cycle.unwrap_or_default();
    Some(match what {
        LOOP_START => cycle.0,
        LOOP_END => cycle.1,
        LOOPING => f64::from(song.looping),
        BAR => song.bar.unwrap_or(-1.0),
        BARS => song.bars().map_or(-1.0, f64::from),
        _ => return None,
    })
}

impl Plugin for Step {
    const INFO: &'static Info = &Info {
        name: "Chain Step",
        vendor: "kit",
        url: "https://example.invalid",
        description: "Something to put in a chain",
        version: "0.1.0",
        clap_id: "dev.kit.chain-step",
        vst3_processor: [0x1111_0201, 0x2222_0202, 0x3333_0203, 0x4444_0204],
        vst3_controller: [0x5555_0205, 0x6666_0206, 0x7777_0207, 0x8888_0208],
        role: Role::Effect,
        audio_in: 2,
        audio_out: 2,
        midi_in: false,
        midi_out: false,
        size: (480, 300),
        min_size: (320, 200),
    };
    const PARAMS: &'static [Param] = &[
        range(DRIVE, "drive", "Drive", "Sound", (0.0, 10.0, 0.0), "x"),
        range(LATE, "late", "Late", "Sound", (0.0, 1000.0, 0.0), "smp"),
        range(SLOW, "slow", "Slow", "Sound", (0.0, 0.99, 0.0), ""),
        range(KEYED, "keyed", "Keyed", "Sound", (0.0, 1.0, 0.0), ""),
        range(SAYS, "says", "Says", "Sound", (0.0, 9.0, 0.0), ""),
        range(LATER, "later", "Later", "Sound", (0.0, 1000.0, 0.0), "smp"),
    ];
    const KEY_IN: u32 = 2;

    fn new() -> Self {
        ALIVE.fetch_add(1, Ordering::SeqCst);
        Self {
            low: [0.0; 2],
            late: 0,
            rendering: false,
            kept: VecDeque::new(),
        }
    }

    fn side() -> Option<Box<dyn Side>> {
        Some(Box::new(Turns))
    }

    fn latency_key(settings: &[f64]) -> u32 {
        Self::PARAMS[1].plain(settings[1]).round() as u32
    }

    fn settle(&mut self, settings: &[f64]) {
        self.late = Self::latency_key(settings) as usize;
        if self.rendering {
            self.late += Self::PARAMS[5].plain(settings[5]).round() as usize;
        }
    }

    fn rendering(&mut self, on: bool) {
        self.rendering = on;
    }

    fn prepare(&mut self, _rate: f32, _max_block: usize) {
        self.kept = VecDeque::with_capacity(self.late + 1);
        self.kept.extend(std::iter::repeat_n([0.0; 2], self.late));
    }

    fn reset(&mut self) {
        self.low = [0.0; 2];
        self.kept.iter_mut().for_each(|held| *held = [0.0; 2]);
    }

    fn latency(&self) -> u32 {
        self.late as u32
    }

    fn process(&mut self, block: &mut Block) {
        let (drive, slow, keyed) = (block.value(0), block.value(2), block.value(3));
        if let Some(says) = said(&block.transport, block.value(4).round() as f64) {
            for ch in 0..block.outputs() {
                block.output(ch).fill(says as f32 / 1000.0);
            }
            return;
        }
        for i in 0..block.frames() {
            let mut out = [0.0; 2];
            for (ch, out) in out.iter_mut().enumerate() {
                let x = block.input(ch)[i];
                let key = block.key(ch).map_or(0.0, |key| key[i]);
                let low = x + (self.low[ch] - x) * slow;
                self.low[ch] = low;
                let made = match drive == 0.0 {
                    true => low,
                    false => (low * drive).tanh() / drive.tanh(),
                };
                *out = made + key * keyed;
            }
            self.kept.push_back(out);
            let out = self.kept.pop_front().unwrap_or_default();
            for (ch, x) in out.into_iter().enumerate() {
                block.output(ch)[i] = x;
            }
        }
    }
}

impl Drop for Step {
    fn drop(&mut self) {
        ALIVE.fetch_sub(1, Ordering::SeqCst);
    }
}

kit_clap::export!(Step);
kit_vst3::export!(Step);
