//! An instrument for the tests to open from its own file: every key
//! that is down is a level, as hard as it was struck, from the sample
//! it was.

use kit::{Block, Info, Param, Plugin, Role, range};

pub const LEVEL: u32 = 10;

pub struct Voice {
    down: [f32; 128],
}

impl Plugin for Voice {
    const INFO: &'static Info = &Info {
        name: "Held Voice",
        vendor: "kit",
        url: "https://example.invalid",
        description: "Plays what is struck",
        version: "0.1.0",
        clap_id: "dev.kit.held-voice",
        vst3_processor: [0x1111_0901, 0x2222_0902, 0x3333_0903, 0x4444_0904],
        vst3_controller: [0x5555_0905, 0x6666_0906, 0x7777_0907, 0x8888_0908],
        role: Role::Instrument,
        audio_in: 0,
        audio_out: 2,
        midi_in: true,
        midi_out: false,
        size: (480, 300),
        min_size: (320, 200),
    };
    const PARAMS: &'static [Param] = &[range(
        LEVEL,
        "level",
        "Level",
        "Level",
        (0.0, 2.0, 1.0),
        "x",
    )];

    fn new() -> Self {
        Self { down: [0.0; 128] }
    }

    fn prepare(&mut self, _rate: f32, _max_block: usize) {}

    fn reset(&mut self) {
        self.down = [0.0; 128];
    }

    fn process(&mut self, block: &mut Block) {
        let level = block.value(0);
        let mut next = 0;
        for i in 0..block.frames() {
            while next < block.events.len() && block.events[next].offset as usize <= i {
                let [status, key, hard] = block.events[next].data;
                next += 1;
                let hard = f32::from(hard) / 127.0;
                match status & 0xF0 {
                    0x90 => self.down[usize::from(key)] = hard,
                    0x80 => self.down[usize::from(key)] = 0.0,
                    _ => {}
                }
            }
            let sum = self.down.iter().sum::<f32>() * level;
            for ch in 0..block.outputs() {
                block.output(ch)[i] = sum;
            }
        }
    }
}

kit_clap::export!(Voice);
kit_vst3::export!(Voice);
