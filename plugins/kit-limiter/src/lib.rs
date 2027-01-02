//! Kit Limiter: the kit's three ridden bands (`kit_dsp::BandRide`) on
//! their own. The sound is driven into three bands, each with a gain
//! that rides it towards a mark of its own under the ceiling, and Hold
//! gives each back its place in the balance, which the riding moves.
//! It is what Brimful brings a mix up with, and free. A plain ceiling
//! after them catches what is left; with Catch off it hands over to
//! whatever holds the ceiling next.

use kit::aim::{Ear, LIMITER, Learner};
use kit::level::{db_to_gain, lean_told, peak, to_fraction};
use kit::{Asset, Block, Common, Info, Param, Plugin, Role, Side, list, meter};
use kit_dsp::{
    BandMix, BandRide, Bands, Ceiling, Match, RIDE_BANDS, Release, RideShape, Smooth, Wait,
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
pub const CATCH: usize = 11;
pub const HEAR: usize = 12;
pub const GAIN_IN: usize = 13;
pub const LINK: usize = 14;
pub const BYPASS: usize = 15;
pub const MATCH: usize = 16;
pub const MIX: usize = 17;
/// The first of the twelve settings of the Mix by band.
pub const MIX_BANDS: usize = 18;
pub const RENDER: usize = 30;
pub const PLAYED: usize = 31;
pub const AUTO: usize = 32;
pub const SIDES: usize = 33;
/// How long each band's Rise and Fall are beside the two that are set,
/// low first.
pub const PACE: usize = 34;
/// How far the bands go down with the one ridden hardest.
pub const TOGETHER: usize = 37;
/// And what the catch is held by.
pub const GAINS: usize = 38;
pub const STRIKES: usize = 39;
/// The mark Learn aims for.
pub const AIM: usize = 40;

/// What holds the ceiling after the bands.
pub const CATCHES: [&str; 3] = ["Off", "Samples", "True peak"];
pub const CATCH_OFF: usize = 0;
pub const CATCH_TRUE_PEAK: usize = 2;
/// How far ahead the catch looks, in ms.
pub const AHEAD_MS: f32 = 2.0;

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
/// The catch's gain on what it let out: its least in the block.
pub const TAKEN: usize = 8;
/// Where each band sits in the balance against where it came in, low
/// first (`kit::level::lean_told`).
pub const LEAN: usize = 9;
/// How far over the ceiling what goes out is, as its share of
/// `OVER_DB`: nought where anything catches it.
pub const OVER: usize = 12;
/// The most over the ceiling that is told, in dB.
pub const OVER_DB: f32 = 24.0;

// How fast a moved drive is followed, in ms.
const EASE_MS: f32 = 20.0;

pub struct KitLimiter {
    // What the latency follows, as it stood when the plugin was last
    // started, and whether the host is rendering to a file.
    catch: usize,
    mix_start: BandMix,
    render: usize,
    played: usize,
    rendering: bool,
    ride: BandRide,
    // The Mix, plain or by band, of the ridden bands with the sound as
    // driven in, which waits as long as the ride takes.
    mix: Bands,
    dry: [Wait; 2],
    ceiling: Option<Ceiling>,
    // Whether the catch was last told to follow the sound.
    auto: bool,
    drive: Smooth,
    matcher: Match,
    // The sound as driven, waiting as long as what comes out, for
    // Taken; each band as it went on, waiting as long as what follows
    // it, to be heard alone; and what came in, for matching.
    driven: [Wait; 2],
    bands: [[Wait; 2]; RIDE_BANDS],
    heard: Wait,
    // What the side is handed while it learns.
    ear: Option<Arc<Ear>>,
}

impl KitLimiter {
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

    // How late the Mix and the catch are, which is as late as a band
    // heard alone has to wait.
    fn after_the_bands(&self) -> usize {
        self.mix.delay() + self.ceiling.as_ref().map_or(0, Ceiling::delay)
    }
}

fn plain_of(settings: &[f64]) -> impl Fn(usize) -> f32 {
    move |i| KitLimiter::PARAMS[i].plain(settings[i]) as f32
}

impl Plugin for KitLimiter {
    const CATEGORY: kit::Category = kit::Category::Mastering;
    // The catch comes after the Mix, and holds whatever the Mix makes.
    const PAST_THE_MIX: &'static [(&'static str, f64)] = &[("catch", CATCH_OFF as f64)];
    const INFO: &'static Info = &Info {
        name: "Kit Limiter",
        vendor: kit::VENDOR,
        url: "https://github.com/doesdev/daily-audio-plugin",
        description: "The kit's three ridden bands, alone",
        version: env!("CARGO_PKG_VERSION"),
        // Fixed for good: hosts save projects by these three.
        clap_id: "dev.doesdev.kit-limiter",
        vst3_processor: [0xB08E_1221, 0x238E_BBC3, 0x9AE1_8A98, 0xB69A_D1EF],
        vst3_controller: [0xBE32_4860, 0xCAE9_08F6, 0x20C6_7766, 0x2EB0_4581],
        role: Role::Effect,
        audio_in: 2,
        audio_out: 2,
        midi_in: false,
        midi_out: false,
        size: (980, 640),
        min_size: (735, 480),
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
        kit::ceiling(10).about("What each band's mark is set against, and what Catch holds: with Catch off nothing here stops the sound at it"),
        list(11, "catch", "Catch", "Ride", &CATCHES, CATCH_TRUE_PEAK)
            .about("What holds the ceiling after the bands: a gain that looks 3 ms ahead, by true peak or by the samples alone. Off, nothing does, and whatever comes next has to"),
        list(
            12,
            "hear",
            "Hear",
            "Ride",
            &["Out", "Taken", "Low", "Middle", "Top"],
            HEAR_OUT,
        )
        .about("Play what goes out, what was taken off alone, or one band as it went on"),
        kit::input_level(13).about("How hard the sound is driven into the bands"),
        kit::level_link(14),
        kit::bypass(15),
        kit::level_match(16),
        kit::mix(17).about("How much of the ridden bands is heard, against the sound as it was driven in. It comes before the catch, which holds whatever the Mix makes"),
        kit::band_count(18),
        kit::band_border(19, 1),
        kit::band_border(20, 2),
        kit::band_border(21, 3),
        kit::band_border(22, 4),
        kit::band_border(23, 5),
        kit::band_mix(24, 1),
        kit::band_mix(25, 2),
        kit::band_mix(26, 3),
        kit::band_mix(27, 4),
        kit::band_mix(28, 5),
        kit::band_mix(29, 6),
        kit::render_best(30),
        kit::play_best(31),
        // Ids 32 to 44 are the meters'.
        kit::ceiling_auto(45).about("Let what Catch takes come back by itself: at once after a lone peak, and slowly where the sound keeps it down. Off, One gain comes back as fast as it fell, and the slow one of Two over 10 ms, or slower under a bass"),
        kit::ceiling_sides(46).about("How far a peak Catch takes on one side turns the other down with it. At 100% the picture holds still; at 0% each side is turned down for its own peaks alone, which keeps more level and lets the picture move. The bands always turn both sides alike"),
        kit::ride_pace(47, 0),
        kit::ride_pace(48, 1),
        kit::ride_pace(49, 2),
        kit::ride_together(50),
        kit::ceiling_gains(51),
        kit::ceiling_strikes(52),
        kit::learn_aim(53),
    ];

    const METERS: &'static [Param] = &[
        meter(32, "input", "In"),
        meter(33, "level", "Out"),
        meter(34, "low_in", "Low in"),
        meter(35, "low_out", "Low out"),
        meter(36, "middle_in", "Middle in"),
        meter(37, "middle_out", "Middle out"),
        meter(38, "top_in", "Top in"),
        meter(39, "top_out", "Top out"),
        meter(40, "taken", "Caught").dips(),
        meter(41, "lean_low", "Low lean"),
        meter(42, "lean_middle", "Middle lean"),
        meter(43, "lean_top", "Top lean"),
        meter(44, "over", "Over").fraction(),
    ];

    const ASSETS: &'static [Asset] = &[
        ("/main.js", "text/javascript", include_str!("../ui/main.js")),
        ("/style.css", "text/css", include_str!("../ui/style.css")),
    ];

    fn new() -> Self {
        let rate = 48_000.0;
        Self {
            catch: CATCH_TRUE_PEAK,
            mix_start: BandMix::plain(1.0),
            render: 0,
            played: 0,
            rendering: false,
            ride: BandRide::new(rate, &RideShape::default()),
            mix: Bands::new(rate, 0),
            dry: std::array::from_fn(|_| Wait::new(0)),
            ceiling: Some(Ceiling::new(rate, AHEAD_MS, true)),
            auto: false,
            drive: Smooth::new(1.0, EASE_MS, rate),
            matcher: Match::new(rate),
            driven: std::array::from_fn(|_| Wait::new(0)),
            bands: std::array::from_fn(|_| std::array::from_fn(|_| Wait::new(0))),
            heard: Wait::new(0),
            ear: None,
        }
    }

    fn side() -> Option<Box<dyn Side>> {
        Some(Box::new(Learner::<Self>::new(&LIMITER)))
    }

    fn join(&mut self, common: &Common) {
        self.ear = common.clone().downcast().ok();
    }

    fn settle(&mut self, settings: &[f64]) {
        let at = plain_of(settings);
        self.catch = at(CATCH).round() as usize;
        self.render = at(RENDER).round() as usize;
        self.played = at(PLAYED).round() as usize;
        self.mix_start = kit::mix_by_band::<Self>(settings);
    }

    // The catch, what the Mix by band needs, which is 40 ms at most,
    // and which design of the catch is taken.
    fn latency_key(settings: &[f64]) -> u32 {
        let at = plain_of(settings);
        let catch = at(CATCH).round() as u32;
        let best = at(RENDER).round() as u32 * 2 + at(PLAYED).round() as u32;
        let bands = kit::mix_by_band::<Self>(settings).latency_ms();
        (bands * 4 + best) * CATCHES.len() as u32 + catch
    }

    fn rendering(&mut self, on: bool) {
        self.rendering = on;
    }

    fn prepare(&mut self, rate: f32, _max_block: usize) {
        if let Some(ear) = &self.ear {
            ear.at_rate(rate);
        }
        self.ride = BandRide::new(rate, &RideShape::default());
        self.mix = Bands::new(rate, self.mix_start.latency_ms());
        self.mix.start(self.mix_start);
        // At 88.2 kHz and over the catch played is made cheaper than
        // the one a render at Best gets.
        let best = kit::takes_best(self.render, self.rendering, self.played);
        let true_peak = self.catch == CATCH_TRUE_PEAK;
        self.ceiling = (self.catch != CATCH_OFF).then(|| match best {
            true => Ceiling::finest(rate, AHEAD_MS, true_peak),
            false => Ceiling::new(rate, AHEAD_MS, true_peak),
        });
        self.auto = false;
        let rest = Self::PARAMS[GAIN_IN].default as f32;
        self.drive = Smooth::new(db_to_gain(rest), EASE_MS, rate);
        self.matcher = Match::new(rate);
        let ride_late = self.ride.delay();
        let after = self.after_the_bands();
        self.dry = std::array::from_fn(|_| Wait::new(ride_late));
        self.driven = std::array::from_fn(|_| Wait::new(ride_late + after));
        self.bands = std::array::from_fn(|_| std::array::from_fn(|_| Wait::new(after)));
        self.heard = Wait::new(ride_late + after);
    }

    fn latency(&self) -> u32 {
        (self.ride.delay() + self.after_the_bands()) as u32
    }

    fn reset(&mut self) {
        self.ride.reset();
        self.mix.reset();
        if let Some(ceiling) = self.ceiling.as_mut() {
            ceiling.reset();
        }
        self.matcher.reset();
        self.dry.iter_mut().for_each(Wait::reset);
        self.driven.iter_mut().for_each(Wait::reset);
        self.bands.iter_mut().flatten().for_each(Wait::reset);
        self.heard.reset();
    }

    fn process(&mut self, block: &mut Block) {
        self.ride.set(&Self::shape(block));
        self.ride.tend();
        self.mix
            .tend(BandMix::read(|i| block.value(i), MIX, MIX_BANDS));
        let top = db_to_gain(block.value(OUTPUT));
        let auto = block.on(AUTO);
        if let Some(ceiling) = self.ceiling.as_mut() {
            ceiling.set_ceiling(top);
            ceiling.set_link(block.value(SIDES) / 100.0);
            ceiling.set_two(block.choice(GAINS) == 1);
            ceiling.set_strikes(block.value(STRIKES) / 100.0);
            // Told only when it moves: it starts from where the gain is.
            if auto != self.auto {
                ceiling.set_release(auto.then_some(Release::FOLLOWS));
            }
        }
        self.auto = auto;
        let drive = db_to_gain(block.value(GAIN_IN));
        let hear = block.choice(HEAR);
        // Matching rests while something other than the result is
        // heard, and only ever turns it down, so the ceiling holds.
        let matching = block.on(MATCH) && hear == HEAR_OUT;
        let sides = block.outputs().min(2);

        let mut heard = 0.0f32;
        for ch in 0..block.inputs().min(2) {
            heard = heard.max(peak(block.input(ch)));
        }
        if let Some(ear) = &self.ear {
            ear.listen(block);
        }
        let (mut least, mut most) = (1.0f32, 0.0f32);
        for i in 0..block.frames() {
            let drive = self.drive.next(drive);
            let input = |ch: usize| {
                let ch = ch.min(block.inputs().saturating_sub(1));
                block.input(ch).get(i).copied().unwrap_or(0.0)
            };
            let (left, right) = (input(0), input(1));
            let (l, r) = (left * drive, right * drive);
            let ridden = self.ride.next(l, r);
            let dry = [self.dry[0].next(l), self.dry[1].next(r)];
            let mixed = (
                self.mix.next(0, dry[0], ridden.0),
                self.mix.next(1, dry[1], ridden.1),
            );
            let (out_l, out_r) = match self.ceiling.as_mut() {
                Some(ceiling) => {
                    let out = ceiling.next(mixed.0, mixed.1);
                    least = least.min(ceiling.gain());
                    out
                }
                None => mixed,
            };
            most = most.max(out_l.abs()).max(out_r.abs());
            let heard_now = self
                .heard
                .next(self.matcher.came(0, left) + self.matcher.came(1, right));
            let driven = [self.driven[0].next(l), self.driven[1].next(r)];
            // Each band as it went on, as late as what goes out, to be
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
            let out = match hear {
                HEAR_OUT => [out_l * gain, out_r * gain],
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
        block.meter(TAKEN, to_fraction(least));
        let over = 20.0 * (most / top).max(1.0).log10() / OVER_DB;
        block.meter(OVER, over.min(1.0) as f64);
    }
}

kit_vst3::export!(KitLimiter);
kit_clap::export!(KitLimiter);
