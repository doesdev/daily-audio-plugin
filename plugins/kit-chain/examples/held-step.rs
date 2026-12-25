//! A plugin for the tests to put in a chain, from a file of its own.
//! What it gives depends on what came before, how late it is on a
//! setting, and how loud a sidechain is counts.

use kit::{Block, Info, Param, Plugin, Role, range};
use std::collections::VecDeque;
use std::sync::atomic::{AtomicUsize, Ordering};

pub const DRIVE: u32 = 10;
pub const LATE: u32 = 11;
pub const SLOW: u32 = 12;
pub const KEYED: u32 = 13;

static ALIVE: AtomicUsize = AtomicUsize::new(0);

/// How many there are that play, or are ready to: for a test to see
/// that none is left behind.
#[unsafe(no_mangle)]
pub extern "C" fn steps_alive() -> usize {
    ALIVE.load(Ordering::SeqCst)
}

pub struct Step {
    low: [f32; 2],
    late: usize,
    kept: VecDeque<[f32; 2]>,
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
    ];
    const KEY_IN: u32 = 2;

    fn new() -> Self {
        ALIVE.fetch_add(1, Ordering::SeqCst);
        Self {
            low: [0.0; 2],
            late: 0,
            kept: VecDeque::new(),
        }
    }

    fn latency_key(settings: &[f64]) -> u32 {
        Self::PARAMS[1].plain(settings[1]).round() as u32
    }

    fn settle(&mut self, settings: &[f64]) {
        self.late = Self::latency_key(settings) as usize;
    }

    fn prepare(&mut self, _rate: f32, _max_block: usize) {
        self.kept = VecDeque::with_capacity(self.late + 1);
        self.kept.extend(std::iter::repeat_n([0.0; 2], self.late));
    }

    fn latency(&self) -> u32 {
        self.late as u32
    }

    fn process(&mut self, block: &mut Block) {
        let (drive, slow, keyed) = (block.value(0), block.value(2), block.value(3));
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
