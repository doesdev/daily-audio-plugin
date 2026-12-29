//! Stillglow: a valve whose character follows whether the note is
//! standing still. The pitch of what is played is read as it plays;
//! while one note holds its pitch the valve is pushed harder, from
//! Moving toward Held, and its resting point leans off the middle of
//! its curve, so a held note turns over from the odd harmonics of a
//! valve run straight to the even bloom of one run lopsided. The
//! moment the pitch moves it goes back. What the push adds in level
//! is taken off again after the valve: a held note grows richer, not
//! louder.

use kit::level::{db_to_gain, peak, to_fraction};
use kit::{Asset, Block, Info, Param, Plugin, Rate, Role, list, meter, quality, range};
use kit_dsp::{
    BandMix, Bands, Delay, Filters, Follow, Match, Need, OF_MIDDLE, Oversampled, PLAYING_TURNS,
    RENDERING_TURNS, REST_HELD, REST_KEEP, REST_MOVING, Smooth, StillPitch, Tube, TubeShape,
    tube_curve,
};

// Indexes into PARAMS, for `Block`.
pub const MOVING: usize = 0;
pub const HELD: usize = 1;
pub const LEAN: usize = 2;
pub const SETTLE: usize = 3;
pub const LET_GO: usize = 4;
pub const STEADY: usize = 5;
pub const RESTS: usize = 6;
pub const GAIN_IN: usize = 7;
pub const TUBE_STAGE: usize = 8;
pub const TUBE_BIAS: usize = 9;
pub const TUBE_GRID: usize = 10;
pub const TUBE_BLOOM: usize = 11;
pub const TUBE_FEEDBACK: usize = 12;
pub const TUBE_SAG: usize = 13;
pub const TUBE_GLOW: usize = 14;
pub const MIX: usize = 15;
pub const OUTPUT: usize = 16;
pub const BYPASS: usize = 17;
pub const MATCH: usize = 18;
pub const OVERSAMPLING: usize = 19;
pub const RENDER: usize = 20;
pub const LEVEL_LINK: usize = 21;
pub const KEY: usize = 22;
pub const BANDS: usize = 23;
pub const KEY_OF: usize = 35;
pub const KEY_FROM: usize = 36;
pub const KEY_TO: usize = 37;
pub const KEY_HEAR: usize = 38;
pub const HEARS: usize = 39;
pub const STRUCK: usize = 40;
pub const FILTERS: usize = 41;
pub const PLAYED: usize = 42;
// Indexes into METERS.
pub const INPUT: usize = 0;
pub const LEVEL: usize = 1;
pub const STILL: usize = 2;
pub const NOTE: usize = 3;

// What a rest does, In rests' choices: the kit's.
pub const KEEP: usize = REST_KEEP;
pub const AS_HELD: usize = REST_HELD;
pub const AS_MOVING: usize = REST_MOVING;

/// The notes listened for, as in Stillroom and Stillwide: from G2 to
/// the top of a soprano. A reading costs in proportion to the square
/// of the longest period, so no lower than is needed.
pub const LOWEST_HZ: f32 = 100.0;
pub const HIGHEST_HZ: f32 = 1200.0;

/// How far Lean at 100% moves the valve's resting point, in the
/// curve's own units: as far as the Bias setting reaches, so a held
/// note can lean the valve as far again as a person can set it.
pub const LEAN_MOST: f32 = 1.0;

/// The harmonics the picture shows: the second to the ninth.
pub const RUNGS: usize = 8;
/// How many points of one cycle the picture's harmonics are found
/// from. The same in ui/glow.js.
pub const CYCLE: usize = 64;

/// The Note meter's scale: a pitch as a fraction from `LOWEST_HZ` to
/// `HIGHEST_HZ`, evenly in octaves.
pub fn note_fraction(hz: f32) -> f32 {
    ((hz / LOWEST_HZ).log2() / (HIGHEST_HZ / LOWEST_HZ).log2()).clamp(0.0, 1.0)
}

/// The push into the valve at stillness `still`, 0 (moving) to 1
/// (held), between `moving` and `held` dB: in a straight line in dB.
pub fn push_at(moving: f32, held: f32, still: f32) -> f32 {
    moving + (held - moving) * still.clamp(0.0, 1.0)
}

/// How far the resting point is leant at stillness `still`, for Lean
/// `lean` percent, in the curve's own units.
pub fn lean_at(lean: f32, still: f32) -> f32 {
    LEAN_MOST * lean / 100.0 * still.clamp(0.0, 1.0)
}

/// How steeply the curve rises where the valve rests: what a quiet
/// sound is given.
pub fn slope_at(rest: f32, grid: f32, stage: usize) -> f32 {
    // Measured either side, so a grid's corner at nought is met
    // half from each.
    const H: f32 = 1e-3;
    (tube_curve(rest + H, grid, stage) - tube_curve(rest - H, grid, stage)) / (2.0 * H)
}

/// What Stillglow does to a quiet sound beyond what the valve as set
/// would: the push, and the slope the lean moves it to, against the
/// slope at the Bias setting. Dividing by this after the valve gives
/// a quiet sound back at the level the valve alone would give it.
pub fn made_up(push_db: f32, bias: f32, swing: f32, grid: f32, stage: usize) -> f32 {
    let lean = match swing == 0.0 {
        true => 1.0,
        // Never less than a tenth: a triode leant down to its cutoff
        // rises hardly at all there, and making that up in full would
        // be a gain of hundreds on whatever does get through.
        false => {
            (slope_at(bias + swing, grid, stage) / slope_at(bias, grid, stage).max(1e-3)).max(0.1)
        }
    };
    db_to_gain(push_db) * lean
}

/// The harmonics a tone of `level` is given, the second to the ninth,
/// each in dB against what it keeps of itself: through the curve
/// alone (no bloom, sag, glow or feedback, which move with time),
/// pushed by `push_db`, resting at `bias` leant by `swing`, and made
/// up as the sound is. Held to ui/glow.js by a test on each side.
pub fn ladder(
    level: f32,
    push_db: f32,
    bias: f32,
    swing: f32,
    grid: f32,
    stage: usize,
) -> [f32; RUNGS] {
    let push = db_to_gain(push_db);
    let rest = bias + swing;
    let floor = tube_curve(rest, grid, stage) as f64;
    let up = made_up(push_db, bias, swing, grid, stage) as f64;
    let cycle: Vec<f64> = (0..CYCLE)
        .map(|n| {
            let x = level * push * (std::f32::consts::TAU * n as f32 / CYCLE as f32).sin();
            (tube_curve(x + rest, grid, stage) as f64 - floor) / up
        })
        .collect();
    // Each harmonic's share of the cycle, by its own sum.
    let part = |k: usize| {
        let (re, im) = cycle
            .iter()
            .enumerate()
            .fold((0.0, 0.0), |(re, im), (n, y)| {
                let a = std::f64::consts::TAU * (k * n) as f64 / CYCLE as f64;
                (re + y * a.cos(), im + y * a.sin())
            });
        (re * re + im * im).sqrt()
    };
    let own = part(1).max(1e-30);
    std::array::from_fn(|i| (20.0 * (part(i + 2) / own).max(1e-9).log10()) as f32)
}

// How fast a moved setting is followed, in ms.
const EASE_MS: f32 = 20.0;

pub struct Stillglow {
    rate: f32,
    rendering: bool,
    // Whether the filters for playing are the soonest there are, as the
    // setting stood when the plugin was last started.
    soon: bool,
    // Whether what a render at Best gets is what is played, as that
    // setting stood then.
    played: bool,
    valves: [Oversampled<Tube>; 2],
    needs: [Need; 2],
    // What the valve is mixed with waits as long as the valve is late.
    waiting: [Delay; 2],
    // What a quiet sound is made up by, waiting as long as the valve.
    ups: Delay,
    // The Mix, plain or by band, and what it was last settled to.
    bands: Bands,
    band_start: BandMix,
    matcher: Match,
    gain_in: Smooth,
    output: Smooth,
    moving: Smooth,
    held: Smooth,
    lean: Smooth,
    follow: Follow,
    still: StillPitch,
}

impl Plugin for Stillglow {
    const CATEGORY: kit::Category = kit::Category::Distortion;
    const INFO: &'static Info = &Info {
        name: "Stillglow",
        vendor: kit::VENDOR,
        url: "https://github.com/doesdev/daily-audio-plugin",
        description: "A valve that blooms while the note holds still",
        version: env!("CARGO_PKG_VERSION"),
        // Fixed for good: hosts save projects by these three.
        clap_id: "dev.doesdev.stillglow",
        vst3_processor: [0x481F_0AA9, 0xECBD_6DA9, 0x1420_B8E2, 0x8972_38A6],
        vst3_controller: [0xC9D8_6936, 0xD1F5_D3E3, 0x6108_6C37, 0xF72C_A10C],
        role: Role::Effect,
        audio_in: 2,
        audio_out: 2,
        midi_in: false,
        midi_out: false,
        size: (820, 620),
        min_size: (615, 465),
    };

    // The ids are fixed for good too. A new setting takes the next id
    // and goes wherever it reads best; none is ever reused.
    const PARAMS: &'static [Param] = &[
        range(0, "moving", "Moving", "Push", (-12.0, 24.0, 0.0), "dB")
            .decimals(1)
            .about("How hard the valve is pushed while the pitch is moving: a run, a slide, a new note"),
        range(1, "held", "Held", "Push", (-12.0, 24.0, 12.0), "dB")
            .decimals(1)
            .about("How hard it is pushed once a note has held still for Settle; the level is given back after"),
        range(2, "lean", "Lean", "Push", (-100.0, 100.0, 50.0), "%")
            .decimals(0)
            .about("How far a held note leans the valve off the middle of its curve: odd harmonics turn to even"),
        range(
            3,
            "settle",
            "Settle",
            "Stillness",
            (50.0, 4000.0, 600.0),
            "ms",
        )
        .skew(2.5)
        .decimals(0)
        .about("How long a note must hold before it glows all the way to Held"),
        range(
            4,
            "let_go",
            "Let go",
            "Stillness",
            (10.0, 1000.0, 120.0),
            "ms",
        )
        .skew(2.5)
        .decimals(0)
        .about("How quickly it goes back to Moving once the pitch moves"),
        range(5, "steady", "Steady", "Stillness", (5.0, 300.0, 60.0), "ct")
            .skew(2.0)
            .decimals(1)
            .about("How far the pitch may waver, as vibrato does, and still count as held"),
        list(
            6,
            "rests",
            "In rests",
            "Stillness",
            &["Keep", "Held", "Moving"],
            KEEP,
        )
        .about("What a rest does to the glow: keeps it as it was, lets it grow, or takes it back"),
        kit::input_level(7),
        kit::tube_stage(8),
        kit::tube_bias(9),
        kit::tube_grid(10),
        kit::tube_bloom(11),
        kit::tube_feedback(12),
        kit::tube_sag(13),
        kit::tube_glow(14),
        kit::mix(15),
        kit::output_level(16),
        kit::bypass(17),
        kit::level_match(18),
        kit::oversampling(19),
        kit::render_quality(20),
        kit::level_link(21),
        kit::key(22),
        kit::band_count(23),
        kit::band_border(24, 1),
        kit::band_border(25, 2),
        kit::band_border(26, 3),
        kit::band_border(27, 4),
        kit::band_border(28, 5),
        kit::band_mix(29, 1),
        kit::band_mix(30, 2),
        kit::band_mix(31, 3),
        kit::band_mix(32, 4),
        kit::band_mix(33, 5),
        kit::band_mix(34, 6),
        kit::key_half(35),
        kit::key_from(36),
        kit::key_to(37),
        kit::key_hear(38),
        kit::hears(60),
        kit::struck(61),
        kit::filters(43),
        kit::play_best(62),
    ];

    // A sidechain: another track's notes can be the ones listened to.
    const KEY_IN: u32 = 2;
    const METERS: &'static [Param] = &[
        meter(39, "input", "In"),
        meter(40, "level", "Out"),
        meter(41, "still", "Still").fraction(),
        meter(42, "note", "Note").fraction(),
    ];

    const ASSETS: &'static [Asset] = &[
        ("/main.js", "text/javascript", include_str!("../ui/main.js")),
        ("/style.css", "text/css", include_str!("../ui/style.css")),
        ("/glow.js", "text/javascript", include_str!("../ui/glow.js")),
    ];

    fn new() -> Self {
        let rate = 48_000.0;
        Self {
            rate,
            rendering: false,
            soon: false,
            played: false,
            valves: std::array::from_fn(|_| Oversampled::new(rate, false, Tube::new(rate))),
            needs: [Need::new(rate); 2],
            waiting: std::array::from_fn(|_| Delay::new(1)),
            ups: Delay::new(1),
            bands: Bands::new(rate, 0),
            band_start: BandMix::plain(1.0),
            matcher: Match::new(rate),
            gain_in: Smooth::new(1.0, EASE_MS, rate),
            output: Smooth::new(1.0, EASE_MS, rate),
            moving: Smooth::new(0.0, EASE_MS, rate),
            held: Smooth::new(12.0, EASE_MS, rate),
            lean: Smooth::new(50.0, EASE_MS, rate),
            follow: Follow::new(rate),
            still: StillPitch::new(rate, LOWEST_HZ, HIGHEST_HZ),
        }
    }

    fn rendering(&mut self, on: bool) {
        self.rendering = on;
    }

    // Late by what the valve's oversampling needs and what the Mix by
    // band needs, as they stood when the plugin was last started.
    fn latency(&self) -> u32 {
        (self.valves[0].delay() + self.bands.delay()) as u32
    }

    fn settle(&mut self, settings: &[f64]) {
        self.soon = Self::PARAMS[FILTERS].plain(settings[FILTERS]) > 0.5;
        self.played = Self::PARAMS[PLAYED].plain(settings[PLAYED]) > 0.5;
        let at = |i: usize| Self::PARAMS[i].plain(settings[i]) as f32;
        self.band_start = BandMix::read(at, MIX, BANDS);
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
        self.valves = std::array::from_fn(|_| {
            Oversampled::new(
                rate,
                Filters::of(self.rendering || self.played, self.soon),
                Tube::new(rate),
            )
        });
        self.needs = [Need::new(rate); 2];
        let late = self.valves[0].delay();
        self.waiting = std::array::from_fn(|_| Delay::new(late + 1));
        self.ups = Delay::new(late + 1);
        self.bands = Bands::new(rate, self.band_start.latency_ms());
        self.bands.start(self.band_start);
        self.matcher = Match::new(rate);
        self.gain_in = Smooth::new(db_to_gain(at(GAIN_IN)), EASE_MS, rate);
        self.output = Smooth::new(db_to_gain(at(OUTPUT)), EASE_MS, rate);
        self.moving = Smooth::new(at(MOVING), EASE_MS, rate);
        self.held = Smooth::new(at(HELD), EASE_MS, rate);
        self.lean = Smooth::new(at(LEAN), EASE_MS, rate);
        self.follow = Follow::new(rate);
        self.still = StillPitch::new(rate, LOWEST_HZ, HIGHEST_HZ);
    }

    fn reset(&mut self) {
        self.needs.iter_mut().for_each(Need::reset);
        self.valves.iter_mut().for_each(|v| v.reset(Tube::reset));
        self.waiting.iter_mut().for_each(Delay::reset);
        self.ups.reset();
        self.bands.reset();
        self.follow.reset();
        self.still.reset();
    }

    fn process(&mut self, block: &mut Block) {
        self.bands
            .tend(BandMix::read(|i| block.value(i), MIX, BANDS));
        let gain_in = db_to_gain(block.value(GAIN_IN));
        let output = db_to_gain(block.value(OUTPUT));
        let matching = block.choice(MATCH) == 1;
        let keyed = block.on(KEY);
        let hearing = block.on(KEY_HEAR);
        // What is listened to and how still it must be are set and
        // left: once a block.
        self.follow.shape(&block.followed_bands());
        self.follow.set(
            block.followed_part(OF_MIDDLE + block.choice(KEY_OF)),
            block.value(KEY_FROM),
            block.value(KEY_TO),
        );
        self.still.set(
            block.value(SETTLE),
            block.value(LET_GO),
            block.value(STEADY),
            block.choice(RESTS),
        );
        self.still.listen(block.choice(HEARS), block.choice(STRUCK));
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
            bias: block.value(TUBE_BIAS) / 100.0,
            grid: block.value(TUBE_GRID) / 100.0,
            bloom: block.value(TUBE_BLOOM) / 100.0,
            feedback: block.value(TUBE_FEEDBACK) / 100.0,
            sag: block.value(TUBE_SAG) / 100.0,
            glow: block.value(TUBE_GLOW) / 100.0,
        };
        self.valves.iter_mut().for_each(|valve| {
            valve.each(|tube| {
                tube.set(shape);
                tube.turns(turns);
            })
        });
        let late = self.valves[0].delay();
        let (moving, held, lean) = (block.value(MOVING), block.value(HELD), block.value(LEAN));

        let mut heard = 0.0f32;
        for ch in 0..block.inputs() {
            heard = heard.max(peak(block.input(ch)));
        }
        for i in 0..block.frames() {
            let (gain_in, output) = (self.gain_in.next(gain_in), self.output.next(output));
            let (moving, held, lean) = (
                self.moving.next(moving),
                self.held.next(held),
                self.lean.next(lean),
            );
            let ins = [sample(block, 0, i), sample(block, 1, i)];
            // The notes listened to are this sound's own, or with the
            // sidechain on the routed track's, and then none of this
            // sound's: the half asked for, between the pitches asked
            // for.
            let listened = match keyed {
                true => self
                    .follow
                    .next(key_sample(block, 0, i), key_sample(block, 1, i)),
                false => self.follow.next(ins[0], ins[1]),
            };
            block.follow(i, listened.raw);
            let still = self.still.next(listened.one);
            // How hard the valve is pushed and where it rests follow
            // how still the note is; what that adds to a quiet sound
            // is taken off again as it comes out, as late as the
            // valve is.
            let push_db = push_at(moving, held, still);
            let push = db_to_gain(push_db);
            let swing = lean_at(lean, still);
            let up = made_up(push_db, shape.bias, swing, shape.grid, shape.stage);
            self.ups.write(up);
            // Never under the least `made_up` gives, a fortieth: a
            // line just emptied reads nought.
            let up = self.ups.read(late as f32 + 1.0).max(0.025);
            let (mut came, mut made) = (0.0, 0.0);
            let mut outs = [0.0f32; 2];
            for (ch, out) in outs.iter_mut().enumerate() {
                // The input level is the push into the valve, and it
                // is the pushed sound the valve is mixed with and
                // matched to.
                let x = ins[ch] * gain_in;
                let valve = &mut self.valves[ch];
                let rate = match quality.rate {
                    Rate::Fixed(log2) => log2,
                    Rate::Auto => {
                        let reach = valve.inner().reach(x * push, swing);
                        self.needs[ch].next(x * push, reach)
                    }
                };
                let bent =
                    valve.next(x * push, swing, rate, |tube, x, swing| tube.next(x, swing)) / up;
                let waiting = &mut self.waiting[ch];
                waiting.write(x);
                let dry = waiting.read(late as f32 + 1.0);
                // The Mix, plain or by band: by band it is late by
                // what the bands need.
                *out = self.bands.next(ch, dry, bent);
                let unpushed = dry / gain_in.max(1e-6);
                came += self.matcher.came(ch, unpushed);
                made += self.matcher.made(ch, *out);
            }
            // Matched to what came in, before it was pushed and
            // before the output trim, which is the person's own on
            // top. What it is matched to waits as long as the Mix.
            let came = self.bands.wait(0, came);
            let gain = self.matcher.next(came, made, matching) * output;
            // Hearing what is followed is for setting it by ear: it
            // is played as it is, in place of what was made.
            let outs = match hearing {
                true => [listened.left, listened.right],
                false => [outs[0] * gain, outs[1] * gain],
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
        block.meter(STILL, self.still.get() as f64);
        block.meter(
            NOTE,
            self.still
                .pitch()
                .map_or(0.0, |r| note_fraction(r.hz) as f64),
        );
    }
}

// Sample `i` of sidechain channel `ch`: silence if nothing is routed.
// A mono sidechain answers for both sides.
#[inline]
fn key_sample(block: &Block, ch: usize, i: usize) -> f32 {
    block
        .key(ch)
        .map_or(0.0, |buf| buf.get(i).copied().unwrap_or(0.0))
}

// Sample `i` of input `ch`; a mono input answers for both sides.
fn sample(block: &Block, ch: usize, i: usize) -> f32 {
    let ch = ch.min(block.inputs().saturating_sub(1));
    block.input(ch).get(i).copied().unwrap_or(0.0)
}

kit_vst3::export!(Stillglow);
kit_clap::export!(Stillglow);
