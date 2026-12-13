//! Brimful: a limiter for a loud mix. The sound is driven into three
//! bands cut where the owner's Kraftur cuts them, each with a gain that
//! rides it towards a mark of its own, and then into a ceiling that
//! looks ahead and holds by true peak (`docs/limiter.md`, "The owner's
//! ear on a limiter"). Each band's push sets how far under the ceiling
//! its mark is; Hold gives each band back its place in the balance,
//! which the riding moves. The editor draws each band as it came in and
//! as it went on, its mark, where it now sits in the balance, and what
//! the ceiling took. Under them, how loud what goes out is, against a
//! target, and last of all, if asked, dither to the file's word length.

use kit::level::{db_to_gain, peak, to_fraction};
use kit::{Asset, Block, Info, Param, Plugin, Role, list, meter, range, toggle};
use kit_dsp::{
    BandMix, BandRide, Bands, Ceiling, Depth, Dither, DitherShape, LeastChange, Loudness, Match,
    RIDE_BANDS, RideShape, Smooth,
};

// Indexes into PARAMS, for `Block`.
pub const RIDE: usize = 0;
pub const ROUND: usize = 1;
pub const RISE: usize = 2;
pub const FALL: usize = 3;
/// The three pushes, low first.
pub const PUSH: usize = 4;
pub const LOW_TO: usize = 7;
pub const MIDDLE_TO: usize = 8;
pub const HOLD: usize = 9;
/// The ceiling, which is the outer ring of the level knob.
pub const OUTPUT: usize = 10;
pub const AHEAD: usize = 11;
pub const TRUE_PEAK: usize = 12;
pub const HEAR: usize = 13;
pub const GAIN_IN: usize = 14;
pub const LINK: usize = 15;
pub const BYPASS: usize = 16;
pub const MATCH: usize = 17;
/// Whether a file is made as the sound is played. Off, a file is made
/// at `FILE`'s depth, whatever is played.
pub const FOLLOW: usize = 18;
/// The loudness aimed for, in LUFS: drawn on the page, and what the
/// integrated loudness is told against.
pub const TARGET: usize = 19;
/// Off, or the word length to dither to, last of all (`kit::dither`).
pub const DITHER: usize = 20;
pub const SHAPE: usize = 21;
/// Flipped either way, the loudness is counted again from now.
pub const RESTART: usize = 22;
/// How much of the ridden bands is heard against the sound as it was
/// driven in, before the ceiling: the kit's Mix, plain or by band.
pub const MIX: usize = 23;
/// The first of the twelve settings of the Mix by band.
pub const MIX_BANDS: usize = 24;
/// How the ceiling is held while playing: `DEPTHS`.
pub const PLAYING: usize = 36;
/// How many dB less a tone is taken to hide than noise as loud, where
/// the ceiling is held by the least change.
pub const TONES: usize = 37;
/// How the ceiling is held in a file, when it does not follow.
pub const FILE: usize = 38;

/// The four ways the ceiling is held. Light is a gain that looks
/// ahead. The other three are the least change that holds it
/// (`kit_dsp::LeastChange`) at a tenth, a third and all of its work.
pub const DEPTHS: [&str; 4] = ["Light", "Fair", "Fine", "Pristine"];
pub const LIGHT: usize = 0;
pub const PRISTINE: usize = 3;

/// Which of `DEPTHS` holds the ceiling: what is played, and in a
/// render the file's own where it does not follow.
pub const fn depth_held(rendering: bool, playing: usize, follows: bool, file: usize) -> usize {
    if rendering && !follows { file } else { playing }
}

const fn depth_of(held: usize) -> Option<Depth> {
    match held {
        0 => None,
        1 => Some(Depth::Fair),
        2 => Some(Depth::Fine),
        _ => Some(Depth::Pristine),
    }
}

// What Hear plays.
pub const HEAR_OUT: usize = 0;
pub const HEAR_TAKEN: usize = 1;
/// The low band alone; the middle and the top follow it.
pub const HEAR_LOW: usize = 2;

// Indexes into METERS.
pub const INPUT: usize = 0;
pub const LEVEL: usize = 1;
/// Each band's highest as it came in and as it went on, low first, in
/// pairs.
pub const BAND_LEVELS: usize = 2;
/// The gain on what the ceiling let out: its least in the block.
pub const CEILING_GAIN: usize = 8;
/// Where each band sits in the balance against where it came in,
/// low first (`lean_told`).
pub const LEAN: usize = 9;
/// How loud what goes out is, as a meter reads it: over the last
/// 400 ms, the last three seconds and the whole pass, in LUFS; how far
/// that has moved, in loudness units; and the highest true peak, in
/// dB. Each is sent as its share of its span (`told`).
pub const MOMENTARY: usize = 12;
pub const SHORT_TERM: usize = 13;
pub const INTEGRATED: usize = 14;
pub const LOUDNESS_RANGE: usize = 15;
pub const HIGHEST: usize = 16;

/// The spans the loudness readings are sent across, as Kit Meters
/// sends them: loudness in LUFS, its range in loudness units, the true
/// peak in dB.
pub const LOUDNESS_SPAN: (f32, f32) = (-70.0, 5.0);
pub const RANGE_SPAN: (f32, f32) = (0.0, 30.0);
pub const PEAK_SPAN: (f32, f32) = (-60.0, 6.0);

/// A reading as the share of its span it is. Nothing at all is
/// nought.
pub fn told(reading: f32, (from, to): (f32, f32)) -> f64 {
    match reading.is_finite() {
        true => ((reading - from) / (to - from)).clamp(0.0, 1.0) as f64,
        false => 0.0,
    }
}

/// A share back as its reading, or none for nothing at all.
pub fn read(share: f64, (from, to): (f32, f32)) -> Option<f32> {
    (share > 0.0).then_some(from + share as f32 * (to - from))
}

/// How far a lean is told either way, in dB: the meter's fraction is
/// `(lean + LEAN_DB) / (2 * LEAN_DB)`.
pub const LEAN_DB: f32 = 12.0;

/// A lean in dB as its meter tells it.
pub fn lean_told(db: f32) -> f64 {
    (((db + LEAN_DB) / (2.0 * LEAN_DB)).clamp(0.0, 1.0)) as f64
}

// How fast a moved drive is followed, in ms.
const EASE_MS: f32 = 20.0;

// A sound made to wait a fixed number of samples: what went in that
// long ago comes out. Wrapped by a compare, which costs a great deal
// less than a remainder at every sample.
struct Waiting {
    ring: Vec<f32>,
    at: usize,
}

impl Waiting {
    fn new(late: usize) -> Self {
        Self {
            ring: vec![0.0; late],
            at: 0,
        }
    }

    #[inline]
    fn next(&mut self, x: f32) -> f32 {
        if self.ring.is_empty() {
            return x;
        }
        let out = std::mem::replace(&mut self.ring[self.at], x);
        self.at = if self.at + 1 == self.ring.len() {
            0
        } else {
            self.at + 1
        };
        out
    }

    fn reset(&mut self) {
        self.ring.fill(0.0);
    }
}

pub struct Brimful {
    rate: f32,
    // How far ahead the ceiling looks and whether it holds by true
    // peak, as they were when the plugin was last started: the latency
    // follows them.
    ahead_ms: f32,
    true_peak: bool,
    // Whether the host is rendering to a file.
    rendering: bool,
    // How the ceiling is held while playing, whether a file follows
    // that, and how a file is held where it does not, as they stood
    // when the plugin was last started.
    playing_at: usize,
    follows: bool,
    file_at: usize,
    ride: BandRide,
    ceiling: Ceiling,
    // Past Light, what goes over is first held by the least change
    // that holds it, a frame at a time; the ceiling after it then has
    // next to nothing to do, and is what guarantees the hold.
    least: Option<LeastChange>,
    drive: Smooth,
    matcher: Match,
    // The sound as driven, waiting as long as what comes out, for
    // Taken; each band as it went on, waiting as long as the ceiling
    // takes, to be heard alone; and what came in, waiting as long, for
    // matching.
    driven: [Waiting; 2],
    bands: [[Waiting; 2]; RIDE_BANDS],
    heard: Waiting,
    // How loud what goes out is, and whether the host was playing at
    // the last block and where Restart stood, so that a start of play
    // or a flip counts again.
    loudness: Loudness,
    playing: bool,
    restart: bool,
    // Last of all, when asked.
    dither: Dither,
    // The Mix, plain or by band, of the ridden bands with the sound as
    // driven in, before the ceiling; what it was last settled to; and
    // the driven sound waiting as long as the ride takes, to be mixed.
    mix: Bands,
    mix_start: BandMix,
    dry: [Waiting; 2],
}

impl Brimful {
    fn shape(block: &Block) -> RideShape {
        let ceiling = db_to_gain(block.value(OUTPUT));
        RideShape {
            borders: [block.value(LOW_TO), block.value(MIDDLE_TO)],
            marks: std::array::from_fn(|band| ceiling * db_to_gain(-block.value(PUSH + band))),
            attack_ms: block.value(RISE),
            release_ms: block.value(FALL),
            how_far: block.value(RIDE) / 100.0,
            dry: block.value(ROUND) / 100.0,
            hold: block.value(HOLD) / 100.0,
        }
    }

    fn latency_samples(&self) -> usize {
        self.ride.delay() + self.mix.delay() + self.held_late()
    }

    // How late the ceiling and what goes before it make the sound.
    fn held_late(&self) -> usize {
        self.least.as_ref().map_or(0, LeastChange::delay) + self.ceiling.delay()
    }
}

// How the ceiling is held, read from a host's list: playing, whether
// a file follows, and a file's own.
fn held_of(settings: &[f64]) -> (usize, bool, usize) {
    let at = |i: usize| Brimful::PARAMS[i].plain(settings[i]);
    (
        at(PLAYING).round() as usize,
        at(FOLLOW) >= 0.5,
        at(FILE).round() as usize,
    )
}

// The settings that the latency follows, read from a host's list.
fn ahead_of(settings: &[f64]) -> (f32, bool) {
    let at = |i: usize| Brimful::PARAMS[i].plain(settings[i]);
    (at(AHEAD) as f32, at(TRUE_PEAK) >= 0.5)
}

impl Plugin for Brimful {
    const CATEGORY: kit::Category = kit::Category::Mastering;
    // The ceiling comes after the Mix. By the sample and at full scale
    // it leaves alone whatever stays under it, which is how the suite
    // holds the Mix's own path to the sample; by true peak it first
    // takes off the very top, which `tests/sound.rs` holds it to.
    const PAST_THE_MIX: &'static [(&'static str, f64)] = &[("true_peak", 0.0)];
    const INFO: &'static Info = &Info {
        name: "Brimful",
        vendor: kit::VENDOR,
        url: "https://github.com/doesdev/daily-audio-plugin",
        description: "Three bands ridden into a ceiling that holds",
        version: env!("CARGO_PKG_VERSION"),
        // Fixed for good: hosts save projects by these three.
        clap_id: "dev.doesdev.brimful",
        vst3_processor: [0x82A9_5801, 0x27A8_EAF7, 0x25E8_FB3F, 0x3117_2051],
        vst3_controller: [0x5A21_DBC9, 0xCE10_7D4A, 0x2B1E_BB16, 0x480D_49CB],
        role: Role::Effect,
        audio_in: 2,
        audio_out: 2,
        midi_in: false,
        midi_out: false,
        // Larger than most: three bands, the ceiling and the loudness
        // share the glass.
        size: (1080, 720),
        min_size: (810, 540),
    };

    // The ids are fixed for good too. A new setting takes the next id
    // and goes wherever it reads best; none is ever reused.
    const PARAMS: &'static [Param] = &[
        range(0, "ride", "Ride", "Ride", (0.0, 100.0, 75.0), "%")
            .step(1.0)
            .decimals(0)
            .about("How far a band over its mark is brought back towards it: at 75%, a band 12 dB over comes out 3 dB over, for the ceiling"),
        range(1, "round", "Round", "Ride", (0.0, 100.0, 15.0), "%")
            .step(1.0)
            .decimals(0)
            .about("How much of the sound goes round the bands untouched, into the ceiling"),
        range(2, "rise", "Rise", "Ride", (0.05, 10.0, 0.3), "ms")
            .skew(3.0)
            .step(0.01)
            .decimals(2)
            .about("How soon a band's gain follows it down"),
        range(3, "fall", "Fall", "Ride", (10.0, 1000.0, 120.0), "ms")
            .skew(3.0)
            .step(1.0)
            .decimals(0)
            .about("How soon a band's gain comes back up once it is under its mark"),
        range(4, "push_low", "Low", "Bands", (-5.0, 10.0, 0.0), "dB")
            .step(0.1)
            .decimals(1)
            .about("How much harder the low band is pushed into its ride: its mark is this far under the ceiling"),
        range(5, "push_middle", "Middle", "Bands", (-5.0, 10.0, 0.0), "dB")
            .step(0.1)
            .decimals(1)
            .about("How much harder the middle band is pushed into its ride: its mark is this far under the ceiling"),
        range(6, "push_top", "Top", "Bands", (-5.0, 10.0, 0.0), "dB")
            .step(0.1)
            .decimals(1)
            .about("How much harder the top band is pushed into its ride: its mark is this far under the ceiling"),
        range(7, "low_to", "Low to", "Bands", (60.0, 1000.0, 250.0), "Hz")
            .skew(3.0)
            .step(1.0)
            .decimals(0)
            .about("Where the low band meets the middle"),
        range(8, "middle_to", "Middle to", "Bands", (1000.0, 12_000.0, 3500.0), "Hz")
            .skew(3.0)
            .step(1.0)
            .decimals(0)
            .about("Where the middle band meets the top"),
        range(9, "hold", "Hold", "Bands", (0.0, 100.0, 0.0), "%")
            .step(1.0)
            .decimals(0)
            .about("How much of its place in the balance each band is given back. At 0 the band ridden hardest sits lower; at 100 each sits where it came in"),
        range(10, "output", "Ceiling", "Ceiling", (-24.0, 0.0, 0.0), "dB")
            .step(0.1)
            .decimals(1)
            .about("Nothing goes past it, between the samples either with true peak on"),
        range(11, "ahead", "Ahead", "Ceiling", (0.5, 10.0, 3.0), "ms")
            .skew(2.0)
            .step(0.1)
            .decimals(1)
            .about("How far the ceiling looks ahead: its gain falls over this long before a peak and rises as fast after"),
        toggle(12, "true_peak", "True peak", "Ceiling", true)
            .about("Hold the ceiling between the samples too, as a meter 32 times finer reads them; the top 4% of the band is taken off first"),
        list(
            13,
            "hear",
            "Hear",
            "Ceiling",
            &["Out", "Taken", "Low", "Middle", "Top"],
            HEAR_OUT,
        )
        .about("Play what goes out, what was taken off alone, or one band as it went on"),
        kit::input_level(14).about("How hard the sound is driven into the bands and the ceiling"),
        kit::level_link(15),
        kit::bypass(16),
        kit::level_match(17),
        // Until 0.1.8 this was When rendering, Best or As playing: a
        // project saved at Best opens with the file its own, at
        // Pristine, and one saved at As playing opens following.
        toggle(30, "follow", "File as heard", "Ceiling", true)
            .about("On, a file is made as the sound is played, to the last bit. Off, a file is made as Rendering says, whatever is played"),
        range(31, "target", "Target", "Finish", (-36.0, -6.0, -14.0), "LUFS")
            .step(0.5)
            .decimals(1)
            .about("The loudness you are aiming for: dashed across the loudness, and what the integrated loudness is told against"),
        kit::dither(32),
        kit::dither_shape(33),
        toggle(34, "restart", "Restart", "Finish", false)
            .about("Flip it, either way, to count the loudness again from now. Starting to play counts again too"),
        kit::mix(40).about("How much of the ridden bands is heard, against the sound as it was driven in. It comes before the ceiling, which holds whatever the Mix makes"),
        kit::band_count(41),
        kit::band_border(42, 1),
        kit::band_border(43, 2),
        kit::band_border(44, 3),
        kit::band_border(45, 4),
        kit::band_border(46, 5),
        kit::band_mix(47, 1),
        kit::band_mix(48, 2),
        kit::band_mix(49, 3),
        kit::band_mix(50, 4),
        kit::band_mix(51, 5),
        kit::band_mix(52, 6),
        // Until 0.1.8 this was When playing, Light or As rendered,
        // which are the first and the last of these.
        list(53, "playing", "Playing", "Ceiling", &DEPTHS, LIGHT)
            .about("How the ceiling is held while playing. Light is a gain that looks ahead, and costs little. Fair, Fine and Pristine hold it by the least change that holds it, at a tenth, a third and all of its work: 35 ms late, and heavier at each step"),
        range(54, "tones", "Spare tones", "Ceiling", (0.0, kit_dsp::TONE as f64, kit_dsp::TONE as f64), "dB")
            .step(1.0)
            .decimals(0)
            .about("Past Light, how much less of the change is put under a voice or a held note than under noise as loud. At 0 loudness alone says where the change goes"),
        list(55, "file", "Rendering", "Ceiling", &DEPTHS, PRISTINE)
            .about("How the ceiling is held in a file, where the file is not made as heard"),
    ];

    const METERS: &'static [Param] = &[
        meter(18, "input", "In"),
        meter(19, "level", "Out"),
        meter(20, "low_in", "Low in"),
        meter(21, "low_out", "Low out"),
        meter(22, "middle_in", "Middle in"),
        meter(23, "middle_out", "Middle out"),
        meter(24, "top_in", "Top in"),
        meter(25, "top_out", "Top out"),
        meter(26, "taken", "Ceiling"),
        meter(27, "lean_low", "Low lean"),
        meter(28, "lean_middle", "Middle lean"),
        meter(29, "lean_top", "Top lean"),
        meter(35, "momentary", "Momentary").fraction(),
        meter(36, "short_term", "Short term").fraction(),
        meter(37, "integrated", "Integrated").fraction(),
        meter(38, "range", "Range").fraction(),
        meter(39, "highest", "True peak").fraction(),
    ];

    const ASSETS: &'static [Asset] = &[
        ("/main.js", "text/javascript", include_str!("../ui/main.js")),
        ("/held.js", "text/javascript", include_str!("../ui/held.js")),
        ("/style.css", "text/css", include_str!("../ui/style.css")),
    ];

    fn new() -> Self {
        let rate = 48_000.0;
        let ride = BandRide::new(rate, &RideShape::default());
        let ceiling = Ceiling::new(rate, 3.0, true);
        Self {
            rate,
            ahead_ms: 3.0,
            rendering: false,
            playing_at: LIGHT,
            follows: true,
            file_at: PRISTINE,
            true_peak: true,
            ride,
            ceiling,
            least: None,
            drive: Smooth::new(1.0, EASE_MS, rate),
            matcher: Match::new(rate),
            driven: std::array::from_fn(|_| Waiting::new(0)),
            bands: std::array::from_fn(|_| std::array::from_fn(|_| Waiting::new(0))),
            heard: Waiting::new(0),
            loudness: Loudness::new(rate),
            playing: false,
            restart: false,
            dither: Dither::new(rate),
            mix: Bands::new(rate, 0),
            mix_start: BandMix::plain(1.0),
            dry: std::array::from_fn(|_| Waiting::new(0)),
        }
    }

    // The latency follows how far the ceiling looks ahead and whether
    // it holds by true peak, as they stood when it was last started.
    fn settle(&mut self, settings: &[f64]) {
        (self.playing_at, self.follows, self.file_at) = held_of(settings);
        (self.ahead_ms, self.true_peak) = ahead_of(settings);
        let at = |i: usize| Self::PARAMS[i].plain(settings[i]) as f32;
        self.mix_start = BandMix::read(at, MIX, MIX_BANDS);
    }

    fn latency_key(settings: &[f64]) -> u32 {
        let (ahead, true_peak) = ahead_of(settings);
        // And what the Mix by band needs, which is 40 ms at most.
        let at = |i: usize| Self::PARAMS[i].plain(settings[i]) as f32;
        let bands = BandMix::read(at, MIX, MIX_BANDS).latency_ms();
        // Whether each is past Light, and whether a file follows: past
        // Light the depths are as late as each other.
        let (playing, follows, file) = held_of(settings);
        let held = (playing > LIGHT) as u32 * 4 + follows as u32 * 2 + (file > LIGHT) as u32;
        (((ahead * 10.0).round() as u32 * 2 + true_peak as u32) * 64 + bands) * 8 + held
    }

    fn rendering(&mut self, on: bool) {
        self.rendering = on;
    }

    fn prepare(&mut self, rate: f32, _max_block: usize) {
        let at = |index: usize| Self::PARAMS[index].default as f32;
        self.rate = rate;
        self.ride = BandRide::new(rate, &RideShape::default());
        let held = depth_held(self.rendering, self.playing_at, self.follows, self.file_at);
        let depth = depth_of(held);
        // Past Light the ceiling keeps the design of the plain rates
        // at any rate (`Ceiling::finest`).
        self.ceiling = match depth {
            Some(_) => Ceiling::finest(rate, self.ahead_ms, self.true_peak),
            None => Ceiling::new(rate, self.ahead_ms, self.true_peak),
        };
        // Playing, the work of each frame is spread over the half
        // frame after it, half a frame later still, so that no block
        // the host waits for carries a frame's worth. A file that
        // follows is made the same way, and so is what was played to
        // the last bit; a file of its own has no one waiting.
        let alone = self.rendering && !self.follows;
        self.least = depth.map(|depth| {
            let mut least = match alone {
                true => LeastChange::new(rate, self.true_peak),
                false => LeastChange::spread(rate, self.true_peak),
            };
            least.set_depth(depth);
            least
        });
        self.drive = Smooth::new(db_to_gain(at(GAIN_IN)), EASE_MS, rate);
        self.matcher = Match::new(rate);
        self.mix = Bands::new(rate, self.mix_start.latency_ms());
        self.mix.start(self.mix_start);
        let ride_late = self.ride.delay();
        self.dry = std::array::from_fn(|_| Waiting::new(ride_late));
        let late = self.latency_samples();
        // A band heard alone goes round the Mix and the ceiling, and
        // waits as long as both.
        let ceiling_late = self.mix.delay() + self.held_late();
        self.driven = std::array::from_fn(|_| Waiting::new(late));
        self.bands = std::array::from_fn(|_| std::array::from_fn(|_| Waiting::new(ceiling_late)));
        self.heard = Waiting::new(late);
        self.loudness = Loudness::new(rate);
        self.dither = Dither::new(rate);
    }

    fn latency(&self) -> u32 {
        self.latency_samples() as u32
    }

    fn reset(&mut self) {
        self.ride.reset();
        self.ceiling.reset();
        if let Some(least) = self.least.as_mut() {
            least.reset();
        }
        self.matcher.reset();
        self.driven.iter_mut().for_each(Waiting::reset);
        self.bands.iter_mut().flatten().for_each(Waiting::reset);
        self.heard.reset();
        self.mix.reset();
        self.dry.iter_mut().for_each(Waiting::reset);
        // The loudness read is kept: it is counted again when play
        // starts, not when the host stops or jumps.
        self.dither.reset();
    }

    fn process(&mut self, block: &mut Block) {
        let shape = Self::shape(block);
        self.ride.set(&shape);
        self.ride.tend();
        // The count starts again when play starts, or Restart is flipped.
        let (playing, restart) = (block.transport.playing, block.on(RESTART));
        if (playing && !self.playing) || restart != self.restart {
            self.loudness.reset();
        }
        (self.playing, self.restart) = (playing, restart);
        // With dither on, the ceiling is held lower by as far as the
        // dither can move a sample, so it holds with the dither in.
        self.dither.set(
            kit::dither_bits(block.choice(DITHER)),
            DitherShape::from_choice(block.choice(SHAPE)),
        );
        let ceiling = db_to_gain(block.value(OUTPUT));
        self.ceiling.set_ceiling(ceiling - self.dither.headroom());
        // Between the three depths past Light nothing is later or
        // sooner, so a change of depth is taken at the next frame.
        let held = depth_held(
            self.rendering,
            block.choice(PLAYING),
            block.on(FOLLOW),
            block.choice(FILE),
        );
        if let Some(least) = self.least.as_mut() {
            least.set_ceiling(ceiling - self.dither.headroom());
            least.set_tone(block.value(TONES));
            if let Some(depth) = depth_of(held) {
                least.set_depth(depth);
            }
        }
        self.mix
            .tend(BandMix::read(|i| block.value(i), MIX, MIX_BANDS));
        let drive = db_to_gain(block.value(GAIN_IN));
        let hear = block.choice(HEAR);
        // Matching rests while something other than the result is
        // heard, and only ever turns it down, so the ceiling holds.
        let matching = block.choice(MATCH) == 1 && hear == HEAR_OUT;
        let sides = block.outputs().min(2);

        let mut heard = 0.0f32;
        for ch in 0..block.inputs().min(2) {
            heard = heard.max(peak(block.input(ch)));
        }
        let mut least = 1.0f32;
        for i in 0..block.frames() {
            let drive = self.drive.next(drive);
            let input = |ch: usize| {
                let ch = ch.min(block.inputs().saturating_sub(1));
                block.input(ch).get(i).copied().unwrap_or(0.0)
            };
            let (left, right) = (input(0), input(1));
            let (l, r) = (left * drive, right * drive);
            let ridden = self.ride.next(l, r);
            // The Mix, plain or by band, before the ceiling: the
            // ridden bands against the sound as driven, which waits
            // as long as the ride took. The ceiling then holds
            // whatever the Mix makes.
            let dry = [self.dry[0].next(l), self.dry[1].next(r)];
            let mixed_l = self.mix.next(0, dry[0], ridden.0);
            let mixed_r = self.mix.next(1, dry[1], ridden.1);
            let (mixed_l, mixed_r) = match self.least.as_mut() {
                Some(least) => least.next(mixed_l, mixed_r),
                None => (mixed_l, mixed_r),
            };
            let (out_l, out_r) = self.ceiling.next(mixed_l, mixed_r);
            least = least.min(self.ceiling.gain());
            // How loud the master is, before any matching for a listen.
            self.loudness.next(out_l, out_r);
            // What came in, as late as what goes out: for matching, and
            // for Taken.
            let heard_now = self.heard.next(left * left + right * right);
            let driven = [self.driven[0].next(l), self.driven[1].next(r)];
            // Each band as it went on, as late as the ceiling, to be
            // heard alone.
            let alone = self.ride.bands();
            let mut band_late = [0.0f32; 2];
            for (band, both) in alone.iter().enumerate() {
                for (ch, x) in both.iter().enumerate() {
                    let y = self.bands[band][ch].next(*x);
                    if hear == HEAR_LOW + band {
                        band_late[ch] = y;
                    }
                }
            }
            let made = out_l * out_l + out_r * out_r;
            let gain = self.matcher.next(heard_now, made, matching).min(1.0);
            // Dither is last of all, and only on what goes out.
            let out = match hear {
                HEAR_OUT => {
                    let (l, r) = self.dither.next(out_l * gain, out_r * gain);
                    [l, r]
                }
                HEAR_TAKEN => [driven[0] - out_l, driven[1] - out_r],
                _ => band_late,
            };
            for (ch, out) in out.iter().enumerate().take(sides) {
                block.output(ch)[i] = *out;
            }
        }

        let mut loudest = 0.0f32;
        for ch in 0..block.outputs() {
            loudest = loudest.max(peak(block.output(ch)));
        }
        block.meter(INPUT, to_fraction(heard));
        block.meter(LEVEL, to_fraction(loudest));
        for (band, [came, went]) in self.ride.band_peaks().into_iter().enumerate() {
            block.meter(BAND_LEVELS + 2 * band, to_fraction(came));
            block.meter(BAND_LEVELS + 2 * band + 1, to_fraction(went));
            block.meter(LEAN + band, lean_told(self.ride.lean(band)));
        }
        block.meter(CEILING_GAIN, to_fraction(least));
        let loud = &self.loudness;
        block.meter(MOMENTARY, told(loud.momentary(), LOUDNESS_SPAN));
        block.meter(SHORT_TERM, told(loud.short_term(), LOUDNESS_SPAN));
        block.meter(INTEGRATED, told(loud.integrated(), LOUDNESS_SPAN));
        block.meter(LOUDNESS_RANGE, told(loud.range(), RANGE_SPAN));
        block.meter(HIGHEST, told(loud.true_peak(), PEAK_SPAN));
    }
}

kit_vst3::export!(Brimful);
kit_clap::export!(Brimful);
