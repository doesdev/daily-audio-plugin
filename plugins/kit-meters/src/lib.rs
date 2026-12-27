//! Kit Meters: the kit's loudness meter, alone. It listens and
//! changes nothing: the sound goes out as it came in, to the bit.
//! What it shows is `kit_dsp::Loudness`: how loud the sound is to an
//! ear (momentary, short term and integrated, in LUFS), how far that
//! moves (the range) and how high the wave really reaches (the true
//! peak). Beside those it keeps the highest momentary and short term,
//! and says how far the peak stands over the loudness (PLR), and it
//! keeps how the loudness went over the whole of it. All that
//! is counted is counted from when the song starts. Free, like the
//! kit's other pieces given away on their own.

mod side;

use kit::level::{peak, to_fraction};
use kit::{Asset, Block, Common, Info, Param, Plugin, Role, Side, meter, range, toggle};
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
pub const TOP_MOMENTARY: usize = 7;
pub const TOP_SHORT: usize = 8;
pub const PLR: usize = 9;

/// The loudness meters run from this to `LOUDEST`, in LUFS.
pub const QUIETEST: f32 = -70.0;
pub const LOUDEST: f32 = 5.0;
/// The range meter's full travel, in loudness units.
pub const WIDEST: f32 = 30.0;
/// The true peak meter runs from this to `HIGHEST`, in dB.
pub const LOWEST: f32 = -60.0;
pub const HIGHEST: f32 = 6.0;
/// The meter of the true peak less the integrated loudness runs from
/// this to `MOST`, in loudness units. Under nought is a wave squarer
/// than any music.
pub const LEAST: f32 = -10.0;
pub const MOST: f32 = 50.0;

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
    teller: side::Teller,
    // Whether the host was playing at the last block and where Restart
    // stood, so that a start of play, or a flip, starts the count again.
    playing: bool,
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
            .about("Flip it, either way, to count again from now. Starting to play counts again too"),
    ];

    // Ids 2 to 11 are the meters'.
    const METERS: &'static [Param] = &[
        meter(2, "level", "Out"),
        meter(3, "input", "In"),
        meter(4, "momentary", "Momentary").fraction(),
        meter(5, "short", "Short term").fraction(),
        meter(6, "integrated", "Integrated").fraction(),
        meter(7, "range", "Range").fraction(),
        meter(8, "true_peak", "True peak").fraction(),
        meter(9, "top_momentary", "Highest momentary").fraction(),
        meter(10, "top_short", "Highest short term").fraction(),
        meter(11, "plr", "PLR").fraction(),
    ];

    const ASSETS: &'static [Asset] = &[
        ("/main.js", "text/javascript", include_str!("../ui/main.js")),
        ("/style.css", "text/css", include_str!("../ui/style.css")),
        ("/told.js", "text/javascript", include_str!("../ui/told.js")),
    ];

    fn new() -> Self {
        Self {
            loudness: Loudness::new(48_000.0),
            teller: side::Teller::default(),
            playing: false,
            restart: false,
        }
    }

    fn side() -> Option<Box<dyn Side>> {
        Some(Box::<side::Keeper>::default())
    }

    fn join(&mut self, common: &Common) {
        self.teller.join(common);
    }

    fn prepare(&mut self, rate: f32, _max_block: usize) {
        self.loudness = Loudness::new(rate);
    }

    // What was read is kept: a host may reset a plugin as it stops, and
    // that is when the count is read. If the song then plays, or plays
    // on, the count starts again there, though no block said it stopped.
    fn reset(&mut self) {
        self.playing = false;
    }

    fn process(&mut self, block: &mut Block) {
        // The count starts again when play starts, or Restart is flipped.
        let (playing, restart) = (block.transport.playing, block.on(RESTART));
        if (playing && !self.playing) || restart != self.restart {
            self.loudness.reset();
            self.teller.restart();
        }
        (self.playing, self.restart) = (playing, restart);
        let mut heard = 0.0f32;
        for ch in 0..block.inputs() {
            heard = heard.max(peak(block.input(ch)));
        }
        for i in 0..block.frames() {
            let at = |ch: usize| block.input(ch).get(i).copied().unwrap_or(0.0);
            let (left, right) = (at(0), at(1));
            self.loudness.next(left, right);
            self.teller.hear(&self.loudness, playing);
            // The sound goes out as it came in: a meter changes nothing.
            for (ch, value) in [left, right].iter().enumerate().take(block.outputs()) {
                block.output(ch)[i] = *value;
            }
        }
        self.teller.tell();
        block.meter(INPUT, to_fraction(heard));
        block.meter(LEVEL, to_fraction(heard));
        let loud = |reading: f32| share(reading, QUIETEST, LOUDEST);
        let of = &self.loudness;
        block.meter(MOMENTARY, loud(of.momentary()));
        block.meter(SHORT, loud(of.short_term()));
        block.meter(INTEGRATED, loud(of.integrated()));
        block.meter(RANGE, share(of.range(), 0.0, WIDEST));
        block.meter(TRUE_PEAK, share(of.true_peak(), LOWEST, HIGHEST));
        block.meter(TOP_MOMENTARY, loud(of.highest_momentary()));
        block.meter(TOP_SHORT, loud(of.highest_short_term()));
        block.meter(PLR, share(of.plr(), LEAST, MOST));
    }
}

kit_vst3::export!(KitMeters);
kit_clap::export!(KitMeters);
