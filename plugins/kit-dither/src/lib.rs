//! Kit Dither: the kit's dither (`kit_dsp::Dither`) on its own. The
//! last thing before a file of fewer bits than the sound was made with:
//! each sample rounded to the word length with a little hiss, moved to
//! where the ear hears least. It is what Brimful ends in and nothing
//! else, so it can end any chain, and free. The glass shows how long
//! the words are that come in and that go out, and the hiss against
//! what the ear can hear at all.

use kit::level::{peak, to_fraction};
use kit::{Asset, Block, Info, Param, Plugin, Role, list, meter};
use kit_dsp::{Dither, DitherShape};

// Indexes into PARAMS, for `Block`.
pub const DITHER: usize = 0;
pub const SHAPE: usize = 1;
pub const HEAR: usize = 2;
pub const BYPASS: usize = 3;
// What Hear plays.
pub const HEAR_OUT: usize = 0;
pub const HEAR_HISS: usize = 1;
// Indexes into METERS.
pub const LEVEL: usize = 0;
pub const INPUT: usize = 1;
/// How many bits the words coming in use, and those going out, as a
/// share of `MOST_BITS`; nought for silence.
pub const BITS_IN: usize = 2;
pub const BITS_OUT: usize = 3;

/// The longest word told apart: past it is past it.
pub const MOST_BITS: u32 = 32;

/// How loud the hiss is played on its own, as a peak would be if it
/// were a square wave: 40 dB down, whatever the word length.
pub const HISS_HEARD: f32 = 0.01;

// How long the longest word is remembered for, at least, in seconds.
const REMEMBERS_S: f32 = 0.25;

/// How many bits a word has to have to hold `x` exactly, where full
/// scale is one: 16 for whatever a 16 bit file can hold. Nought for
/// silence.
pub fn bits_used(x: f32) -> u32 {
    if x == 0.0 || !x.is_finite() {
        return 0;
    }
    let raw = x.to_bits();
    let power = (raw >> 23) & 0xff;
    let part = raw & 0x7f_ffff;
    let (part, power) = match power {
        0 => (part, 1),
        _ => (part | 0x80_0000, power),
    };
    // The lowest bit set stands for two to this.
    let lowest = power as i32 - 150 + part.trailing_zeros() as i32;
    (1 - lowest).max(1) as u32
}

// The longest word lately: of this stretch and the one before it.
struct Longest {
    stretch: usize,
    left: usize,
    now: u32,
    before: u32,
}

impl Longest {
    fn new(rate: f32) -> Self {
        let stretch = ((REMEMBERS_S * rate) as usize).max(1);
        Self {
            stretch,
            left: stretch,
            now: 0,
            before: 0,
        }
    }

    fn next(&mut self, left: f32, right: f32) {
        self.now = self.now.max(bits_used(left)).max(bits_used(right));
        self.left -= 1;
        if self.left == 0 {
            (self.before, self.now, self.left) = (self.now, 0, self.stretch);
        }
    }

    fn told(&self) -> f64 {
        self.now.max(self.before).min(MOST_BITS) as f64 / MOST_BITS as f64
    }

    fn reset(&mut self) {
        (self.before, self.now, self.left) = (0, 0, self.stretch);
    }
}

pub struct KitDither {
    dither: Dither,
    came: Longest,
    went: Longest,
}

impl Plugin for KitDither {
    const CATEGORY: kit::Category = kit::Category::Mastering;
    const INFO: &'static Info = &Info {
        name: "Kit Dither",
        vendor: kit::VENDOR,
        url: "https://github.com/doesdev/daily-audio-plugin",
        description: "The kit's dither, alone",
        version: env!("CARGO_PKG_VERSION"),
        // Fixed for good: hosts save projects by these three.
        clap_id: "dev.doesdev.kit-dither",
        vst3_processor: [0x0BC8_9086, 0xAF1B_6E74, 0xFC4B_5D82, 0x92AA_FC27],
        vst3_controller: [0xD469_1CA7, 0x387A_D346, 0x9F6B_4C46, 0xCF06_5EE0],
        role: Role::Effect,
        audio_in: 2,
        audio_out: 2,
        midi_in: false,
        midi_out: false,
        size: (820, 536),
        min_size: (615, 402),
    };

    // The ids are fixed for good too. A new setting takes the next id
    // and goes wherever it reads best; none is ever reused.
    const PARAMS: &'static [Param] = &[
        // Its whole job, so it opens doing it, at the length most
        // files are made at. In a limiter it opens off.
        kit::dither(0).starts_at(1.0),
        kit::dither_shape(1),
        list(2, "hear", "Hear", "Dither", &["Out", "Hiss"], HEAR_OUT)
            .about("Play what goes out, or only the hiss that was put on it, turned up to be heard. Put it back to Out before you make a file"),
        kit::bypass(3),
    ];

    // Ids 4 to 7 are the meters'.
    const METERS: &'static [Param] = &[
        meter(4, "level", "Out"),
        meter(5, "input", "In"),
        meter(6, "bits_in", "Bits in").fraction(),
        meter(7, "bits_out", "Bits out").fraction(),
    ];

    const ASSETS: &'static [Asset] = &[
        ("/main.js", "text/javascript", include_str!("../ui/main.js")),
        ("/hiss.js", "text/javascript", include_str!("../ui/hiss.js")),
        ("/style.css", "text/css", include_str!("../ui/style.css")),
    ];

    fn new() -> Self {
        let rate = 48_000.0;
        Self {
            dither: Dither::new(rate),
            came: Longest::new(rate),
            went: Longest::new(rate),
        }
    }

    fn prepare(&mut self, rate: f32, _max_block: usize) {
        self.dither = Dither::new(rate);
        self.came = Longest::new(rate);
        self.went = Longest::new(rate);
    }

    fn reset(&mut self) {
        self.dither.reset();
        self.came.reset();
        self.went.reset();
    }

    fn process(&mut self, block: &mut Block) {
        let bits = kit::dither_bits(block.choice(DITHER));
        self.dither
            .set(bits, DitherShape::from_choice(block.choice(SHAPE)));
        let hiss = block.choice(HEAR) == HEAR_HISS;
        // The hiss is half a step loud, whatever its shape lifts or
        // lowers: brought up to where it can be heard.
        let up = bits.map_or(0.0, |bits| HISS_HEARD * 2f32.powi(bits as i32));

        let mut heard = 0.0f32;
        for ch in 0..block.inputs() {
            heard = heard.max(peak(block.input(ch)));
        }
        for i in 0..block.frames() {
            let at = |ch: usize| {
                let ch = ch.min(block.inputs().saturating_sub(1));
                block.input(ch).get(i).copied().unwrap_or(0.0)
            };
            let (left, right) = (at(0), at(1));
            let (l, r) = self.dither.next(left, right);
            self.came.next(left, right);
            self.went.next(l, r);
            let out = match hiss {
                true => [(l - left) * up, (r - right) * up],
                false => [l, r],
            };
            for (ch, value) in out.iter().enumerate().take(block.outputs()) {
                block.output(ch)[i] = *value;
            }
        }
        let mut loudest = 0.0f32;
        for ch in 0..block.outputs() {
            loudest = loudest.max(peak(block.output(ch)));
        }
        block.meter(LEVEL, to_fraction(loudest));
        block.meter(INPUT, to_fraction(heard));
        block.meter(BITS_IN, self.came.told());
        block.meter(BITS_OUT, self.went.told());
    }
}

kit_vst3::export!(KitDither);
kit_clap::export!(KitDither);
