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

use kit::aim::{Ear, LIMITER, Learner};
use kit::level::{PEAK_SPAN, db_to_gain, lean_told, peak, to_fraction, told};
use kit::{Asset, Block, Common, Info, Param, Plugin, Role, Side, list, meter, range, toggle};
use kit_dsp::{
    BandMix, BandRide, Bands, Depth, Dither, DitherShape, Held, Loudness, Match, RIDE_BANDS,
    Release, RideShape, Smooth, Wait,
};
use std::sync::Arc;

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
/// How long each band's Rise and Fall are beside the two that are set,
/// low first.
pub const PACE: usize = 39;
/// How far the bands go down with the one ridden hardest.
pub const TOGETHER: usize = 42;
/// What the ceiling is held by, and how its gain comes back.
pub const GAINS: usize = 43;
pub const STRIKES: usize = 44;
pub const SIDES: usize = 45;
pub const AUTO: usize = 46;
/// How far the peaks may stand over the loudest three seconds: what
/// Learn aims for.
pub const AIM: usize = 47;

/// The four ways the ceiling is held (`kit::HELD_WAYS`).
pub const DEPTHS: [&str; 4] = kit::HELD_WAYS;
pub const LIGHT: usize = kit::HELD_LIGHT;
pub const PRISTINE: usize = kit::HELD_PRISTINE;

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
/// dB. Each is sent as its share of its span (`kit::level::told`).
pub const MOMENTARY: usize = 12;
pub const SHORT_TERM: usize = 13;
pub const INTEGRATED: usize = 14;
pub const LOUDNESS_RANGE: usize = 15;
pub const HIGHEST: usize = 16;

/// The spans the loudness readings are sent across, as Kit Meters
/// sends them: loudness in LUFS, its range in loudness units.
pub const LOUDNESS_SPAN: (f32, f32) = (-70.0, 5.0);
pub const RANGE_SPAN: (f32, f32) = (0.0, 30.0);
// How fast a moved drive is followed, in ms.
const EASE_MS: f32 = 20.0;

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
    // The ceiling, held whichever of the four ways, and whether its
    // release was last told to follow the sound.
    held: Held,
    auto: bool,
    drive: Smooth,
    matcher: Match,
    // The sound as driven, waiting as long as what comes out, for
    // Taken; each band as it went on, waiting as long as the ceiling
    // takes, to be heard alone; and what came in, waiting as long, for
    // matching.
    driven: [Wait; 2],
    bands: [[Wait; 2]; RIDE_BANDS],
    heard: Wait,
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
    dry: [Wait; 2],
    // What the side is handed while it learns.
    ear: Option<Arc<Ear>>,
}

impl Brimful {
    fn shape(block: &Block) -> RideShape {
        let ceiling = db_to_gain(block.value(OUTPUT));
        RideShape {
            borders: [block.value(LOW_TO), block.value(MIDDLE_TO)],
            marks: std::array::from_fn(|band| ceiling * db_to_gain(-block.value(PUSH + band))),
            attack_ms: block.value(RISE),
            release_ms: block.value(FALL),
            paces: std::array::from_fn(|band| block.value(PACE + band) / 100.0),
            together: block.value(TOGETHER) / 100.0,
            how_far: block.value(RIDE) / 100.0,
            dry: block.value(ROUND) / 100.0,
            hold: block.value(HOLD) / 100.0,
        }
    }

    fn latency_samples(&self) -> usize {
        self.ride.delay() + self.mix.delay() + self.held.delay()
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
        kit::ride(0),
        kit::ride_round(1),
        kit::ride_rise(2),
        kit::ride_fall(3),
        kit::ride_push(4, 0),
        kit::ride_push(5, 1),
        kit::ride_push(6, 2),
        kit::ride_low_to(7),
        kit::ride_middle_to(8),
        kit::ride_hold(9),
        kit::ceiling(10),
        kit::ceiling_ahead(11),
        kit::ceiling_between(12),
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
        kit::held_follow(30),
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
        kit::held_playing(53),
        kit::held_tones(54),
        kit::held_file(55),
        kit::ride_pace(56, 0),
        kit::ride_pace(57, 1),
        kit::ride_pace(58, 2),
        kit::ride_together(59),
        kit::ceiling_gains(60),
        kit::ceiling_strikes(61),
        kit::ceiling_sides(62),
        kit::ceiling_auto(63),
        kit::learn_aim(64),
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
        meter(26, "taken", "Ceiling").dips(),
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
        ("/style.css", "text/css", include_str!("../ui/style.css")),
        ("/told.js", "text/javascript", include_str!("../ui/told.js")),
    ];

    fn new() -> Self {
        let rate = 48_000.0;
        let ride = BandRide::new(rate, &RideShape::default());
        Self {
            rate,
            ahead_ms: 2.0,
            rendering: false,
            playing_at: LIGHT,
            follows: true,
            file_at: PRISTINE,
            true_peak: true,
            ride,
            held: Held::new(rate, 2.0, true, None, true),
            auto: false,
            drive: Smooth::new(1.0, EASE_MS, rate),
            matcher: Match::new(rate),
            driven: std::array::from_fn(|_| Wait::new(0)),
            bands: std::array::from_fn(|_| std::array::from_fn(|_| Wait::new(0))),
            heard: Wait::new(0),
            loudness: Loudness::new(rate),
            playing: false,
            restart: false,
            dither: Dither::new(rate),
            mix: Bands::new(rate, 0),
            mix_start: BandMix::plain(1.0),
            dry: std::array::from_fn(|_| Wait::new(0)),
            ear: None,
        }
    }

    fn side() -> Option<Box<dyn Side>> {
        Some(Box::new(Learner::<Self>::new(&LIMITER)))
    }

    fn join(&mut self, common: &Common) {
        self.ear = common.clone().downcast().ok();
    }

    // The latency follows how far the ceiling looks ahead and whether
    // it holds by true peak, as they stood when it was last started.
    fn settle(&mut self, settings: &[f64]) {
        (self.playing_at, self.follows, self.file_at) = held_of(settings);
        (self.ahead_ms, self.true_peak) = ahead_of(settings);
        self.mix_start = kit::mix_by_band::<Self>(settings);
    }

    fn latency_key(settings: &[f64]) -> u32 {
        let (ahead, true_peak) = ahead_of(settings);
        // And what the Mix by band needs, which is 40 ms at most.
        let bands = kit::mix_by_band::<Self>(settings).latency_ms();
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
        if let Some(ear) = &self.ear {
            ear.at_rate(rate);
        }
        self.ride = BandRide::new(rate, &RideShape::default());
        let way = kit::held_way(self.rendering, self.playing_at, self.follows, self.file_at);
        // A file that follows is made the way it is played, its work
        // spread the same, and so is what was played to the last bit;
        // a file of its own has no one waiting.
        self.auto = false;
        self.held = Held::new(
            rate,
            self.ahead_ms,
            self.true_peak,
            Depth::of_way(way),
            !self.rendering || self.follows,
        );
        self.drive = Smooth::new(db_to_gain(at(GAIN_IN)), EASE_MS, rate);
        self.matcher = Match::new(rate);
        self.mix = Bands::new(rate, self.mix_start.latency_ms());
        self.mix.start(self.mix_start);
        let ride_late = self.ride.delay();
        self.dry = std::array::from_fn(|_| Wait::new(ride_late));
        let late = self.latency_samples();
        // A band heard alone goes round the Mix and the ceiling, and
        // waits as long as both.
        let ceiling_late = self.mix.delay() + self.held.delay();
        self.driven = std::array::from_fn(|_| Wait::new(late));
        self.bands = std::array::from_fn(|_| std::array::from_fn(|_| Wait::new(ceiling_late)));
        self.heard = Wait::new(late);
        self.loudness = Loudness::new(rate);
        self.dither = Dither::new(rate);
    }

    fn latency(&self) -> u32 {
        self.latency_samples() as u32
    }

    fn reset(&mut self) {
        self.ride.reset();
        self.held.reset();
        self.matcher.reset();
        self.driven.iter_mut().for_each(Wait::reset);
        self.bands.iter_mut().flatten().for_each(Wait::reset);
        self.heard.reset();
        self.mix.reset();
        self.dry.iter_mut().for_each(Wait::reset);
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
        self.held.set_ceiling(ceiling - self.dither.headroom());
        self.held.set_tone(block.value(TONES));
        self.held
            .set_two(block.choice(GAINS) == 1, block.value(STRIKES) / 100.0);
        self.held.set_link(block.value(SIDES) / 100.0);
        // Told only when it moves: it starts from where the gain is.
        let auto = block.on(AUTO);
        if auto != self.auto {
            self.auto = auto;
            self.held.set_release(auto.then_some(Release::FOLLOWS));
        }
        // Between the three depths past Light nothing is later or
        // sooner, so a change of depth is taken at the next frame.
        self.held.set_depth(Depth::of_way(kit::held_way(
            self.rendering,
            block.choice(PLAYING),
            block.on(FOLLOW),
            block.choice(FILE),
        )));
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
        if let Some(ear) = &self.ear {
            ear.listen(block);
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
            let (out_l, out_r) = self.held.next(mixed_l, mixed_r);
            least = least.min(self.held.gain());
            // How loud the master is, before any matching for a listen.
            self.loudness.next(out_l, out_r);
            // What came in, as late as what goes out: for matching, and
            // for Taken.
            let heard_now = self
                .heard
                .next(self.matcher.came(0, left) + self.matcher.came(1, right));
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
            let made = self.matcher.made(0, out_l) + self.matcher.made(1, out_r);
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
