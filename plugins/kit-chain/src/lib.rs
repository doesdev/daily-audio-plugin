//! KitChain: drive into a shaper, a tone filter after it, and a mix
//! back against the dry signal. It is not shipped. It is the plugin
//! `npm run new` copies, and the proof that the kit works end to end:
//! spec, sound, editor, tests, screenshots and manual.

pub mod crew;
pub mod layout;
pub mod parts;
pub mod plan;
pub mod player;
pub mod stage;
pub mod tripwire;
pub mod turns;
pub mod worn;

use kit::level::{db_to_gain, peak, to_fraction};
use kit::{Asset, Block, Info, Param, Plugin, Role, list, meter, range};
use kit_dsp::{BandMix, Bands, Match, Smooth, Svf};

// Indexes into PARAMS, for `Block`.
pub const DRIVE: usize = 0;
pub const SHAPE: usize = 1;
pub const TONE: usize = 2;
pub const MIX: usize = 3;
pub const OUTPUT: usize = 4;
pub const BYPASS: usize = 5;
pub const MATCH: usize = 6;
pub const BANDS: usize = 7;
// Indexes into METERS.
pub const LEVEL: usize = 0;
pub const INPUT: usize = 1;

pub const SOFT: usize = 0;
pub const HARD: usize = 1;
pub const FOLD: usize = 2;

// How fast a moved setting is followed, in ms.
const EASE_MS: f32 = 20.0;

pub struct KitChain {
    rate: f32,
    filters: [Svf; 2],
    drive: Smooth,
    tone: Smooth,
    // The Mix, plain or by band, and what it was last settled to.
    bands: Bands,
    band_start: BandMix,
    matcher: Match,
    output: Smooth,
}

/// One sample through the shaper `shape` names.
pub fn shaped(shape: usize, x: f32) -> f32 {
    match shape {
        SOFT => x.tanh(),
        HARD => x.clamp(-1.0, 1.0),
        // Folds back from the rails rather than stopping at them.
        _ => {
            let t = (x + 1.0).rem_euclid(4.0);
            if t < 2.0 { t - 1.0 } else { 3.0 - t }
        }
    }
}

impl Plugin for KitChain {
    // Where a host files it: say what the plugin is.
    const CATEGORY: kit::Category = kit::Category::Distortion;
    const INFO: &'static Info = &Info {
        name: "Kit Chain",
        vendor: kit::VENDOR,
        url: "https://github.com/doesdev/daily-audio-plugin",
        description: "Drive, tone and mix",
        version: env!("CARGO_PKG_VERSION"),
        // Fixed for good: hosts save projects by these three.
        clap_id: "dev.doesdev.kit-chain",
        vst3_processor: [0xFA76_47BA, 0xDE69_A0DC, 0x9FE3_9A07, 0x3206_B67E],
        vst3_controller: [0x9029_C71B, 0xC9C2_125B, 0x98B6_B017, 0xFA1B_141A],
        role: Role::Effect,
        audio_in: 2,
        audio_out: 2,
        midi_in: false,
        midi_out: false,
        size: (820, 500),
        min_size: (615, 375),
    };

    // The ids are fixed for good too. A new setting takes the next id
    // and goes wherever it reads best; none is ever reused.
    const PARAMS: &'static [Param] = &[
        range(0, "drive", "Drive", "Shape", (0.0, 36.0, 12.0), "dB")
            .decimals(1)
            .about("How hard the signal is pushed into the shaper"),
        list(
            1,
            "shape",
            "Shape",
            "Shape",
            &["Soft", "Hard", "Fold"],
            SOFT,
        )
        .about("How the shaper bends what goes past its limit"),
        range(2, "tone", "Tone", "Colour", (200.0, 16_000.0, 6000.0), "Hz")
            .skew(3.0)
            .decimals(0)
            .about("Where the low-pass after the shaper starts to cut"),
        kit::mix(3),
        range(4, "output", "Output", "Output", (-24.0, 12.0, -6.0), "dB")
            .decimals(1)
            .about("Level after everything else"),
        // Ids 5 and 6 are the meters'.
        kit::bypass(7),
        kit::level_match(8),
        kit::band_count(9),
        kit::band_border(10, 1),
        kit::band_border(11, 2),
        kit::band_border(12, 3),
        kit::band_border(13, 4),
        kit::band_border(14, 5),
        kit::band_mix(15, 1),
        kit::band_mix(16, 2),
        kit::band_mix(17, 3),
        kit::band_mix(18, 4),
        kit::band_mix(19, 5),
        kit::band_mix(20, 6),
    ];

    const METERS: &'static [Param] = &[meter(5, "level", "Out"), meter(6, "input", "In")];

    const ASSETS: &'static [Asset] = &[
        ("/main.js", "text/javascript", include_str!("../ui/main.js")),
        ("/style.css", "text/css", include_str!("../ui/style.css")),
    ];

    fn new() -> Self {
        let rate = 48_000.0;
        Self {
            rate,
            filters: [Svf::new(rate); 2],
            drive: Smooth::new(0.0, EASE_MS, rate),
            tone: Smooth::new(0.0, EASE_MS, rate),
            bands: Bands::new(48_000.0, 0),
            band_start: BandMix::plain(1.0),
            matcher: Match::new(rate),
            output: Smooth::new(0.0, EASE_MS, rate),
        }
    }

    // The Mix by band is late by what its bands need, and only as
    // they stood when the plugin was last started.
    fn settle(&mut self, settings: &[f64]) {
        let at = |i: usize| Self::PARAMS[i].plain(settings[i]) as f32;
        self.band_start = BandMix::read(at, MIX, BANDS);
    }

    fn latency_key(settings: &[f64]) -> u32 {
        let at = |i: usize| Self::PARAMS[i].plain(settings[i]) as f32;
        BandMix::read(at, MIX, BANDS).latency_ms()
    }

    fn prepare(&mut self, rate: f32, _max_block: usize) {
        let at = |index: usize| Self::PARAMS[index].default as f32;
        self.rate = rate;
        self.filters = [Svf::new(rate); 2];
        self.drive = Smooth::new(db_to_gain(at(DRIVE)), EASE_MS, rate);
        self.tone = Smooth::new(at(TONE), EASE_MS, rate);
        self.bands = Bands::new(rate, self.band_start.latency_ms());
        self.bands.start(self.band_start);
        self.matcher = Match::new(rate);
        self.output = Smooth::new(db_to_gain(at(OUTPUT)), EASE_MS, rate);
    }

    fn latency(&self) -> u32 {
        self.bands.delay() as u32
    }

    fn reset(&mut self) {
        self.bands.reset();
        self.filters.iter_mut().for_each(Svf::reset);
    }

    fn process(&mut self, block: &mut Block) {
        let drive = db_to_gain(block.value(DRIVE));
        let tone = block.value(TONE);
        self.bands
            .tend(BandMix::read(|i| block.value(i), MIX, BANDS));
        let output = db_to_gain(block.value(OUTPUT));
        let shape = block.choice(SHAPE);
        let matching = block.choice(MATCH) == 1;

        let mut loudest = 0.0f32;
        let mut heard = 0.0f32;
        for ch in 0..block.inputs() {
            heard = heard.max(peak(block.input(ch)));
        }
        for i in 0..block.frames() {
            // Each setting eased once a sample, the same for both sides.
            let drive = self.drive.next(drive);
            let (tone, output) = (self.tone.next(tone), self.output.next(output));
            let (mut heard_now, mut made) = (0.0, 0.0);
            let mut mixed = [0.0f32; 2];
            let sides = block.outputs().min(2);
            for (ch, mixed) in mixed.iter_mut().enumerate().take(sides) {
                let dry = block.input(ch).get(i).copied().unwrap_or(0.0);
                let filter = &mut self.filters[ch];
                filter.set(tone, 0.707);
                let wet = filter.next(shaped(shape, dry * drive)).low;
                // The Mix, plain or by band: `Bands` eases the one
                // and filters the other, and is late by what its
                // bands need.
                *mixed = self.bands.next(ch, dry, wet);
                heard_now += dry * dry;
                made += *mixed * *mixed;
            }
            // What it is matched to waits as long as the Mix is late.
            let heard_now = self.bands.wait(0, heard_now);
            // Matched to what came in before the output trim, which is
            // then the person's own to set on top.
            let gain = self.matcher.next(heard_now, made, matching) * output;
            for (ch, mixed) in mixed.iter().enumerate().take(sides) {
                block.output(ch)[i] = mixed * gain;
            }
        }
        for ch in 0..block.outputs() {
            loudest = loudest.max(peak(block.output(ch)));
        }
        block.meter(LEVEL, to_fraction(loudest));
        block.meter(INPUT, to_fraction(heard));
    }
}

kit_vst3::export!(KitChain);
kit_clap::export!(KitChain);
