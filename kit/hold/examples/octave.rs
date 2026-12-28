//! A plugin for the tests that plays notes of its own: each that is
//! played to it, some way up. The sound goes by as it came.

use kit::{Block, Info, Param, Plugin, Role, range};

pub const UP: u32 = 10;

pub struct Octave;

impl Plugin for Octave {
    const INFO: &'static Info = &Info {
        name: "Held Octave",
        vendor: "kit",
        url: "https://example.invalid",
        description: "Plays what is played, higher",
        version: "0.1.0",
        clap_id: "dev.kit.held-octave",
        vst3_processor: [0x1111_0911, 0x2222_0912, 0x3333_0913, 0x4444_0914],
        vst3_controller: [0x5555_0915, 0x6666_0916, 0x7777_0917, 0x8888_0918],
        role: Role::Effect,
        audio_in: 2,
        audio_out: 2,
        midi_in: true,
        midi_out: true,
        size: (480, 300),
        min_size: (320, 200),
    };
    const PARAMS: &'static [Param] = &[range(UP, "up", "Up", "Notes", (0.0, 24.0, 12.0), "st")];

    fn new() -> Self {
        Self
    }

    fn prepare(&mut self, _rate: f32, _max_block: usize) {}

    fn process(&mut self, block: &mut Block) {
        let up = block.value(0).round() as u8;
        for ch in 0..block.outputs() {
            let (input, output) = block.io(ch);
            output.copy_from_slice(input);
        }
        for k in 0..block.events.len() {
            let event = block.events[k];
            let [status, key, hard] = event.data;
            let key = match status & 0xF0 {
                0x80 | 0x90 => (key + up).min(127),
                _ => key,
            };
            block.send(event.offset as usize, [status, key, hard]);
        }
    }
}

kit_clap::export!(Octave);
kit_vst3::export!(Octave);
