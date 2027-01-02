//! Undertow: the sides go through a valve-like curve whose resting
//! point is set, sample by sample, by the low end of the middle. The
//! middle passes untouched; what the bass put on the curve is taken
//! off again after it, so a mono sound comes out as it went in.

use kit::level::{db_to_gain, peak, to_fraction};
use kit::{Asset, Block, Info, Param, Plugin, Rate, Role, list, meter, quality, range};
use kit_dsp::{
    BandMix, Bands, Delay, Filters, Follow, LevelPair, Match, MidSide, Need, OF_MIDDLE,
    Oversampled, PLAYING_TURNS, RENDERING_TURNS, Smooth, Svf, Tube, TubeShape,
};

// Indexes into PARAMS, for `Block`.
pub const PUSH: usize = 0;
pub const FOLLOW: usize = 1;
pub const DRIVE: usize = 2;
pub const STEER: usize = 3;
pub const MIX: usize = 4;
pub const OUTPUT: usize = 5;
pub const BYPASS: usize = 6;
pub const MATCH: usize = 7;
pub const BALANCE: usize = 8;
pub const LISTEN: usize = 9;
pub const TUBE_BIAS: usize = 10;
pub const TUBE_GRID: usize = 11;
pub const TUBE_SAG: usize = 12;
pub const TUBE_GLOW: usize = 13;
pub const KEY: usize = 14;
pub const TUBE_STAGE: usize = 15;
pub const TUBE_BLOOM: usize = 16;
pub const TUBE_FEEDBACK: usize = 17;
pub const OVERSAMPLING: usize = 18;
pub const RENDER: usize = 19;
pub const GAIN_IN: usize = 20;
pub const LEVEL_LINK: usize = 21;
pub const GUARD: usize = 22;
pub const BANDS: usize = 23;
pub const KEY_OF: usize = 35;
pub const KEY_FROM: usize = 36;
pub const KEY_TO: usize = 37;
pub const KEY_HEAR: usize = 38;
pub const SLOPE: usize = 39;
pub const SIDES_MAKEUP: usize = 40;
pub const SIDES_TAKEN: usize = 43;
pub const SIDES_HIGHER: usize = 44;
pub const FILTERS: usize = 41;
pub const PLAYED: usize = 42;
// Indexes into METERS.
pub const INPUT: usize = 0;
pub const LEVEL: usize = 1;
pub const LEAN: usize = 2;
pub const SWING: usize = 3;

// Steer: which half leans on the other.
pub const MID_ON_SIDE: usize = 0;
pub const SIDE_ON_MID: usize = 1;

// How fast a moved setting is followed, in ms.
const EASE_MS: f32 = 20.0;

// Push at 100% puts a full-scale low end this far along the curve:
// far enough to reach the flat of it.
const REACH: f32 = 3.0;

// The lean meter holds its peak this long, so the picture's point
// is readable at the rate an editor redraws.
const LEAN_HOLD_MS: f32 = 60.0;

/// The valve's curve: smooth, odd and level at its centre, so at rest
/// it only rounds the sides and adds no even harmonics of its own.
pub fn curve(x: f32) -> f32 {
    x.tanh()
}

/// One sample of the carried half `x`, driven by `drive` (a gain) with
/// the curve's resting point moved to `bias`. What the bias alone
/// would give is taken off, so silence in gives silence out whatever
/// the bias, and the result is scaled back so a small sound at rest
/// comes out at its own level.
pub fn leaned(x: f32, drive: f32, bias: f32) -> f32 {
    (curve(x * drive + bias) - curve(bias)) / drive
}

pub struct Undertow {
    rate: f32,
    // The low end of the half that leans, which becomes the bias.
    low: Svf,
    push: Smooth,
    drive: Smooth,
    // The Mix, plain or by band, and what it was last settled to.
    bands: Bands,
    band_start: BandMix,
    // The corner and the slope of the guard for bass on the sides, where a render at
    // its best does it with no turn of phase; nought where not.
    guard_start: (f32, usize),
    matcher: Match,
    follow: Follow,
    // The valve itself, as the tube window sets it, and which of the
    // middle and the sides is heard.
    // It runs at whatever rate keeps what it adds from folding back
    // (`docs/quality.md`), and comes out late by a fixed count, so
    // everything it is mixed with waits that long too.
    tube: Oversampled<Tube>,
    need: Need,
    rendering: bool,
    // Whether the filters for playing are the soonest there are, as the
    // setting stood when the plugin was last started.
    soon: bool,
    // Whether what a render at Best gets is what is played, as that
    // setting stood then.
    played: bool,
    waiting: [Delay; 3],
    halves: MidSide,
    levels: LevelPair,
    lean: f32,
    lean_fall: f32,
}

impl Plugin for Undertow {
    const INFO: &'static Info = &Info {
        name: "Undertow",
        vendor: kit::VENDOR,
        url: "https://github.com/doesdev/daily-audio-plugin",
        description: "The middle's low end biases the sides' valve",
        version: env!("CARGO_PKG_VERSION"),
        // Fixed for good: hosts save projects by these three.
        clap_id: "dev.doesdev.undertow",
        vst3_processor: [0x8D90_BCE9, 0x59A0_01C4, 0xA086_8586, 0x4C51_D271],
        vst3_controller: [0xDB88_ADD7, 0xC030_1314, 0xB1EE_9227, 0x4459_001B],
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
        range(0, "push", "Push", "Lean", (0.0, 100.0, 50.0), "%")
            .decimals(0)
            .about("How far the low end of one half moves the other's resting point on the curve"),
        range(1, "follow", "Follow", "Lean", (30.0, 1000.0, 160.0), "Hz")
            .skew(2.5)
            .step(1.0)
            .decimals(0)
            .about("How much of the leaning half does the pushing: everything below this"),
        range(2, "drive", "Drive", "Valve", (0.0, 24.0, 6.0), "dB")
            .decimals(1)
            .about("How hard the carried half goes into the curve"),
        list(
            3,
            "steer",
            "Steer",
            "Lean",
            &["Mid on side", "Side on mid"],
            MID_ON_SIDE,
        )
        .about("Which half leans: the middle's bass on the sides, or the sides on the middle"),
        range(4, "mix", "Mix", "Output", (0.0, 100.0, 100.0), "%")
            .decimals(0)
            .about("How much of the leaned half against its own dry signal"),
        range(5, "output", "Output", "Output", (-24.0, 12.0, 0.0), "dB")
            .decimals(1)
            .about("Level after everything else"),
        // Ids 6 to 9 are the meters'.
        kit::bypass(10),
        kit::level_match(11),
        kit::balance(12),
        kit::listen(13),
        kit::tube_bias(14),
        kit::tube_grid(15),
        kit::tube_sag(16),
        kit::tube_glow(17),
        kit::key(18),
        kit::tube_stage(19),
        kit::tube_bloom(20),
        kit::tube_feedback(21),
        kit::oversampling(22),
        kit::render_quality(23),
        // Output, above, shipped before these and keeps its id and
        // its range; the knob in the editor goes by their keys.
        kit::input_level(24),
        kit::level_link(25),
        kit::sides_from(26),
        kit::band_count(27),
        kit::band_border(28, 1),
        kit::band_border(29, 2),
        kit::band_border(30, 3),
        kit::band_border(31, 4),
        kit::band_border(32, 5),
        kit::band_mix(33, 1),
        kit::band_mix(34, 2),
        kit::band_mix(35, 3),
        kit::band_mix(36, 4),
        kit::band_mix(37, 5),
        kit::band_mix(38, 6),
        kit::key_half(39),
        kit::key_from(40),
        kit::key_to(41),
        kit::key_hear(42),
        kit::sides_slope(43),
        kit::sides_makeup(44),
        kit::filters(45),
        kit::play_best(46),
        kit::sides_taken(47),
        kit::sides_higher(48),
    ];

    // A sidechain: another track can do the pushing.
    const KEY_IN: u32 = 2;
    // A valve's saturation is what it adds.
    const CATEGORY: kit::Category = kit::Category::Distortion;
    const METERS: &'static [Param] = &[
        meter(6, "input", "In"),
        meter(7, "level", "Out"),
        meter(8, "lean", "Lean").fraction(),
        meter(9, "swing", "Swing").fraction(),
    ];

    const ASSETS: &'static [Asset] = &[
        ("/main.js", "text/javascript", include_str!("../ui/main.js")),
        ("/style.css", "text/css", include_str!("../ui/style.css")),
    ];

    fn new() -> Self {
        let rate = 48_000.0;
        Self {
            rate,
            low: Svf::new(rate),
            push: Smooth::new(0.0, EASE_MS, rate),
            drive: Smooth::new(1.0, EASE_MS, rate),
            bands: Bands::new(48_000.0, 0),
            band_start: BandMix::plain(1.0),
            guard_start: (0.0, 0),
            matcher: Match::new(rate),
            follow: Follow::new(rate),
            tube: Oversampled::new(rate, false, Tube::new(rate)),
            need: Need::new(rate),
            rendering: false,
            soon: false,
            played: false,
            waiting: std::array::from_fn(|_| Delay::new(1)),
            halves: MidSide::new(rate),
            levels: LevelPair::new(EASE_MS, rate, 0),
            lean: 0.0,
            lean_fall: 0.0,
        }
    }

    fn rendering(&mut self, on: bool) {
        self.rendering = on;
    }

    fn latency(&self) -> u32 {
        (self.tube.delay() + self.bands.delay() + self.halves.delay()) as u32
    }

    // The Mix by band is late by what its bands need, and only as
    // they stood when the plugin was last started.
    fn settle(&mut self, settings: &[f64]) {
        self.soon = Self::PARAMS[FILTERS].plain(settings[FILTERS]) > 0.5;
        self.played = Self::PARAMS[PLAYED].plain(settings[PLAYED]) > 0.5;
        let at = |i: usize| Self::PARAMS[i].plain(settings[i]) as f32;
        self.band_start = BandMix::read(at, MIX, BANDS);
        // Rendering at its best, the guard for bass on the sides is
        // done with no turn of phase, which costs latency: so it is
        // decided here, from the settings the render starts with.
        let choice = |i: usize| Self::PARAMS[i].plain(settings[i]).round() as usize;
        let best = quality(choice(OVERSAMPLING), choice(RENDER), self.rendering)
            .as_rendered(self.played)
            .best;
        self.guard_start = match best {
            true => (
                kit::sides_corner(at(GUARD), at(SIDES_HIGHER)),
                choice(SLOPE),
            ),
            false => (0.0, 0),
        };
    }

    fn latency_key(settings: &[f64]) -> u32 {
        let at = |i: usize| Self::PARAMS[i].plain(settings[i]) as f32;
        let soon = (Self::PARAMS[FILTERS].plain(settings[FILTERS]) > 0.5) as u32;
        let played = (Self::PARAMS[PLAYED].plain(settings[PLAYED]) > 0.5) as u32;
        4 * (BandMix::read(at, MIX, BANDS).latency_ms()) + 2 * played + soon
    }

    fn prepare(&mut self, rate: f32, _max_block: usize) {
        let at = |index: usize| Self::PARAMS[index].default as f32;
        self.rate = rate;
        self.low = Svf::new(rate);
        self.push = Smooth::new(at(PUSH) / 100.0, EASE_MS, rate);
        self.drive = Smooth::new(db_to_gain(at(DRIVE)), EASE_MS, rate);
        self.bands = Bands::new(rate, self.band_start.latency_ms());
        self.bands.start(self.band_start);
        self.matcher = Match::new(rate);
        self.follow = Follow::new(rate);
        self.tube = Oversampled::new(
            rate,
            Filters::of(self.rendering || self.played, self.soon),
            Tube::new(rate),
        );
        self.need = Need::new(rate);
        let late = self.tube.delay() + 1;
        self.waiting = std::array::from_fn(|_| Delay::new(late));
        self.halves = MidSide::new(rate);
        let (guard, slope) = self.guard_start;
        self.halves.straighten(guard, slope);
        self.lean = 0.0;
        self.lean_fall = 1.0 / (LEAN_HOLD_MS * 0.001 * rate);
        self.levels = LevelPair::new(EASE_MS, rate, self.latency() as usize);
    }

    fn reset(&mut self) {
        self.levels.reset();
        self.bands.reset();
        self.follow.reset();
        self.halves.reset();
        self.low.reset();
        self.lean = 0.0;
        self.tube.reset(Tube::reset);
        self.need.reset();
        self.waiting.iter_mut().for_each(Delay::reset);
    }

    fn process(&mut self, block: &mut Block) {
        let push = block.value(PUSH) / 100.0 * REACH;
        let follow = block.value(FOLLOW);
        let drive = db_to_gain(block.value(DRIVE));
        self.bands
            .tend(BandMix::read(|i| block.value(i), MIX, BANDS));
        let output = block.value(OUTPUT);
        let gain_in = block.value(GAIN_IN);
        let mid_leans = block.choice(STEER) == MID_ON_SIDE;
        let matching = block.choice(MATCH) == 1;
        let balance = block.value(BALANCE) / 100.0;
        let listen = block.choice(LISTEN);
        // The guard for bass on the sides is set and left: once a block.
        let makeup = block.value(SIDES_MAKEUP) / 100.0;
        self.halves.make_up(makeup, block.hearing_guard());
        self.halves.watch(block.guarded());
        self.halves.take(block.value(SIDES_TAKEN) / 100.0);
        let corner = kit::sides_corner(block.value(GUARD), block.value(SIDES_HIGHER));
        self.halves.guard(corner, block.choice(SLOPE));
        let keyed = block.on(KEY);
        // What pushes is set and left: once a block. Of this sound's
        // own it is the half that Steer names, which is the effect;
        // of a sidechain it is the half that is asked for. Either is
        // followed only between the two pitches.
        let part = match keyed {
            true => block.followed_part(OF_MIDDLE + block.choice(KEY_OF)),
            false => OF_MIDDLE,
        };
        self.follow.shape(&block.followed_bands());
        self.follow
            .set(part, block.value(KEY_FROM), block.value(KEY_TO));
        let hearing = block.on(KEY_HEAR);
        // The valve is refined once a block: these are set and left,
        // not ridden.
        let quality = quality(
            block.choice(OVERSAMPLING),
            block.choice(RENDER),
            self.rendering,
        )
        .as_rendered(self.played);
        let turns = match quality.best {
            true => RENDERING_TURNS,
            false => PLAYING_TURNS,
        };
        let shape = TubeShape {
            stage: block.choice(TUBE_STAGE),
            bloom: block.value(TUBE_BLOOM) / 100.0,
            feedback: block.value(TUBE_FEEDBACK) / 100.0,
            bias: block.value(TUBE_BIAS) / 100.0,
            grid: block.value(TUBE_GRID) / 100.0,
            sag: block.value(TUBE_SAG) / 100.0,
            glow: block.value(TUBE_GLOW) / 100.0,
        };
        self.tube.each(|tube| {
            tube.set(shape);
            tube.turns(turns);
        });
        let late = (self.tube.delay() + 1) as f32;
        // The filter's corner moves once a block: it shapes the bias,
        // never the sound directly, so a step in it is not heard.
        self.low.set(follow, 0.707);

        let mut heard = 0.0f32;
        for ch in 0..block.inputs() {
            heard = heard.max(peak(block.input(ch)));
        }
        let mut swing = 0.0f32;
        for i in 0..block.frames() {
            let (push, drive) = (self.push.next(push), self.drive.next(drive));
            let (gain_in, output) = self.levels.next(gain_in, output);
            // Input is the level of everything that follows: what
            // leans, what is bent, and what it is mixed with.
            let (left, right) = (sample(block, 0, i) * gain_in, sample(block, 1, i) * gain_in);
            let (mid, side) = kit_dsp::encode(left, right);
            let (passed, carried) = if mid_leans { (mid, side) } else { (side, mid) };
            // What does the pushing: the other half of this sound, or
            // with the sidechain on, the middle of the track routed
            // there, and then nothing of this sound's own.
            let heard = match keyed {
                true => self
                    .follow
                    .next(key_sample(block, 0, i), key_sample(block, 1, i)),
                false => self.follow.next(passed, passed),
            };
            block.follow(i, heard.raw);
            let pusher = heard.one;

            // The bias is the leaning half's own low wave, not an
            // envelope of it: up and down push opposite ways.
            let bias = self.low.next(pusher).low * push;
            // With the tube window at rest this is `leaned` exactly.
            let driven = carried * drive;
            let rate = match quality.rate {
                Rate::Fixed(log2) => log2,
                Rate::Auto => {
                    let reach = self.tube.inner().reach(driven, bias);
                    self.need.next(driven, reach)
                }
            };
            let bent = self
                .tube
                .next(driven, bias, rate, |tube, x, swing| tube.next(x, swing));
            // The valve's sound comes out late, so what it is mixed
            // with, and the drive it is scaled back by, wait for it.
            let [left_was, right_was, drive_was] = &mut self.waiting;
            left_was.write(left);
            right_was.write(right);
            drive_was.write(drive);
            let (left, right) = (left_was.read(late), right_was.read(late));
            let drive = drive_was.read(late).max(1e-6);
            let (mid, side) = kit_dsp::encode(left, right);
            let (passed, carried) = if mid_leans { (mid, side) } else { (side, mid) };
            let wet = bent / drive;
            // The Mix, plain or by band. By band it is late by what the
            // bands need, so the half that is passed waits as long,
            // and so does what the level is matched to.
            let carried = self.bands.next(0, carried, wet);
            let passed = self.bands.wait(0, passed);
            let heard_now = self
                .bands
                .wait(1, self.matcher.came(0, left) + self.matcher.came(1, right));

            self.lean = (self.lean - self.lean_fall).max(bias.abs() / REACH);
            swing = swing.max((carried * drive).abs() / REACH);
            let (mid, side) = if mid_leans {
                (passed, carried)
            } else {
                (carried, passed)
            };
            // Matched to what came in before the output trim, which is
            // then the person's own to set on top.
            let (out_l, out_r) = kit_dsp::decode(mid, side);
            let made = self.matcher.made(0, out_l) + self.matcher.made(1, out_r);
            let output = output * self.matcher.next(heard_now, made, matching);
            // Soloing and weighing the halves come last, after the
            // level is matched on the whole: a solo is for hearing, and
            // must not make the matcher turn the rest up.
            let (mid, side) = self.halves.weigh(mid, side, balance, listen);
            let (out_l, out_r) = kit_dsp::decode(mid, side);
            let outs = [out_l * output, out_r * output];
            // Hearing what is followed is for setting it by ear: it
            // is played as it is, in place of what was made.
            let outs = match hearing {
                true => [heard.left, heard.right],
                false => outs,
            };
            for (ch, value) in outs.iter().enumerate().take(block.outputs()) {
                block.output(ch)[i] = *value;
            }
        }
        let mut loudest = 0.0f32;
        for ch in 0..block.outputs() {
            loudest = loudest.max(peak(block.output(ch)));
        }
        block.meter(INPUT, to_fraction(heard));
        block.meter(LEVEL, to_fraction(loudest));
        block.meter(LEAN, self.lean.min(1.0) as f64);
        block.meter(SWING, swing.min(1.0) as f64);
    }
}

// Sample `i` of sidechain channel `ch`: silence if nothing is routed.
#[inline]
fn key_sample(block: &Block, ch: usize, i: usize) -> f32 {
    block.key(ch).map_or(0.0, |buf| buf[i])
}

// Sample `i` of input `ch`; a mono input answers for both sides.
fn sample(block: &Block, ch: usize, i: usize) -> f32 {
    let ch = ch.min(block.inputs().saturating_sub(1));
    block.input(ch).get(i).copied().unwrap_or(0.0)
}

kit_vst3::export!(Undertow);
kit_clap::export!(Undertow);
