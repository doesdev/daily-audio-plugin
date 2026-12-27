//! A plugin for the tests to open from its own file: a level, a turn
//! upside down, a sidechain added in, and the block before remembered,
//! so that what it plays depends on what it has heard.

use kit::{Block, Info, Param, Plugin, Role, list, range};

pub const GAIN: u32 = 10;
pub const INVERT: u32 = 11;
pub const LATE_IN_A_RENDER: u32 = 5;

pub struct Gain {
    before: [f32; 2],
    rendering: bool,
}

impl Plugin for Gain {
    const INFO: &'static Info = &Info {
        name: "Held Gain",
        vendor: "kit",
        url: "https://example.invalid",
        description: "Louder or quieter",
        version: "0.3.0",
        clap_id: "dev.kit.held-gain",
        vst3_processor: [0x1111_0101, 0x2222_0102, 0x3333_0103, 0x4444_0104],
        vst3_controller: [0x5555_0105, 0x6666_0106, 0x7777_0107, 0x8888_0108],
        role: Role::Effect,
        audio_in: 2,
        audio_out: 2,
        midi_in: false,
        midi_out: false,
        size: (480, 300),
        min_size: (320, 200),
    };
    const PARAMS: &'static [Param] = &[
        range(GAIN, "gain", "Gain", "Level", (0.0, 2.0, 1.0), "x"),
        list(INVERT, "invert", "Invert", "Level", &["Off", "On"], 0),
    ];
    const KEY_IN: u32 = 2;

    fn new() -> Self {
        Self {
            before: [0.0; 2],
            rendering: false,
        }
    }

    fn prepare(&mut self, _rate: f32, _max_block: usize) {}

    fn rendering(&mut self, on: bool) {
        self.rendering = on;
    }

    fn latency(&self) -> u32 {
        if self.rendering { LATE_IN_A_RENDER } else { 0 }
    }

    fn process(&mut self, block: &mut Block) {
        let sign = if block.on(1) { -1.0 } else { 1.0 };
        let gain = block.value(0) * sign;
        let outputs = block.outputs();
        for (ch, before) in self.before.iter_mut().enumerate().take(outputs) {
            let (input, key, output) = block.keyed_io(ch);
            for ((o, i), k) in output.iter_mut().zip(input).zip(key) {
                *before = *before * 0.5 + i * 0.5;
                *o = *before * gain + k;
            }
        }
    }
}

/// How many have this library open, for a test to ask.
#[unsafe(no_mangle)]
pub extern "C" fn how_many_have_it_open() -> usize {
    kit::leaving::inside()
}

kit_clap::export!(Gain);
kit_vst3::export!(Gain);
