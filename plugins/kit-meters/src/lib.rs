//! Kit Meters: the kit's loudness meter, alone. It listens and
//! changes nothing: the sound goes out as it came in, to the bit.
//! What it shows is `kit_dsp::Loudness`: how loud the sound is to an
//! ear (momentary, short term and integrated, in LUFS), how far that
//! moves (the range) and how high the wave really reaches (the true
//! peak). Free, like the kit's other pieces given away on their own.

use kit::level::{peak, to_fraction};
use kit::{Asset, Block, Info, Param, Plugin, Role, meter, range, toggle};
use kit_dsp::Loudness;

// Indexes into PARAMS, for `Block`.
pub const TARGET: usize = 0;
pub const RESTART: usize = 1;
// Indexes into METERS.
pub const LEVEL: usize = 0;
pub const INPUT: usize = 1;
pub const MOMENTARY: usize = 2;
pub const SHORT: usize = 3;
pub const INTEGRATED: usize = 4;
pub const RANGE: usize = 5;
pub const TRUE_PEAK: usize = 6;

/// The loudness meters run from this to `LOUDEST`, in LUFS.
pub const QUIETEST: f32 = -70.0;
pub const LOUDEST: f32 = 5.0;
/// The range meter's full travel, in loudness units.
pub const WIDEST: f32 = 30.0;
/// The true peak meter runs from this to `HIGHEST`, in dB.
pub const LOWEST: f32 = -60.0;
pub const HIGHEST: f32 = 6.0;

/// A reading as the share of the way from `from` to `to` it is, which
/// is how a meter is sent to the editor. Nothing at all is nought.
pub fn share(reading: f32, from: f32, to: f32) -> f64 {
    match reading.is_finite() {
        true => ((reading - from) / (to - from)).clamp(0.0, 1.0) as f64,
        false => 0.0,
    }
}

pub struct KitMeters {
    loudness: Loudness,
    restart: bool,
}

impl Plugin for KitMeters {
    // Where a host files it: say what the plugin is.
    const CATEGORY: kit::Category = kit::Category::Analyzer;
    const INFO: &'static Info = &Info {
        name: "Kit Meters",
        vendor: kit::VENDOR,
        url: "https://github.com/doesdev/daily-audio-plugin",
        description: "The kit's loudness meter, alone",
        version: env!("CARGO_PKG_VERSION"),
        // Fixed for good: hosts save projects by these three.
        clap_id: "dev.doesdev.kit-meters",
        vst3_processor: [0x26DB_4E1F, 0xFABF_1269, 0x39D8_4A6C, 0x35EB_7361],
        vst3_controller: [0xEDE4_D7DC, 0xEB39_B8C2, 0xD3A2_54DF, 0x9C44_D498],
        role: Role::Effect,
        audio_in: 2,
        audio_out: 2,
        midi_in: false,
        midi_out: false,
        size: (820, 590),
        min_size: (615, 443),
    };

    // The ids are fixed for good too. A new setting takes the next id
    // and goes wherever it reads best; none is ever reused.
    const PARAMS: &'static [Param] = &[
        range(0, "target", "Target", "Meter", (-36.0, -6.0, -14.0), "LUFS")
            .step(1.0)
            .decimals(0)
            .about("The loudness you are aiming for: a line on the meters, and what Integrated is told against"),
        toggle(1, "restart", "Restart", "Meter", false)
            .about("Flip it, either way, to start Integrated, Range and True peak again from now"),
    ];

    // Ids 2 to 8 are the meters'.
    const METERS: &'static [Param] = &[
        meter(2, "level", "Out"),
        meter(3, "input", "In"),
        meter(4, "momentary", "Momentary").fraction(),
        meter(5, "short", "Short term").fraction(),
        meter(6, "integrated", "Integrated").fraction(),
        meter(7, "range", "Range").fraction(),
        meter(8, "true_peak", "True peak").fraction(),
    ];

    const ASSETS: &'static [Asset] = &[
        ("/main.js", "text/javascript", include_str!("../ui/main.js")),
        ("/style.css", "text/css", include_str!("../ui/style.css")),
    ];

    fn new() -> Self {
        Self {
            loudness: Loudness::new(48_000.0),
            restart: false,
        }
    }

    fn prepare(&mut self, rate: f32, _max_block: usize) {
        self.loudness = Loudness::new(rate);
    }

    // A reset is the host stopping and starting: the count starts again.
    fn reset(&mut self) {
        self.loudness.reset();
    }

    fn process(&mut self, block: &mut Block) {
        // Restart flipped, either way, starts the count again.
        let restart = block.on(RESTART);
        if restart != self.restart {
            self.restart = restart;
            self.loudness.reset();
        }
        let mut heard = 0.0f32;
        for ch in 0..block.inputs() {
            heard = heard.max(peak(block.input(ch)));
        }
        for i in 0..block.frames() {
            let at = |ch: usize| block.input(ch).get(i).copied().unwrap_or(0.0);
            let (left, right) = (at(0), at(1));
            self.loudness.next(left, right);
            // The sound goes out as it came in: a meter changes nothing.
            for (ch, value) in [left, right].iter().enumerate().take(block.outputs()) {
                block.output(ch)[i] = *value;
            }
        }
        block.meter(INPUT, to_fraction(heard));
        block.meter(LEVEL, to_fraction(heard));
        let loud = |reading: f32| share(reading, QUIETEST, LOUDEST);
        block.meter(MOMENTARY, loud(self.loudness.momentary()));
        block.meter(SHORT, loud(self.loudness.short_term()));
        block.meter(INTEGRATED, loud(self.loudness.integrated()));
        block.meter(RANGE, share(self.loudness.range(), 0.0, WIDEST));
        block.meter(TRUE_PEAK, share(self.loudness.true_peak(), LOWEST, HIGHEST));
    }
}

kit_vst3::export!(KitMeters);
kit_clap::export!(KitMeters);
