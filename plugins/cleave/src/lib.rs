//! Cleave: a note cut in two by its own harmonics. The pitch of what
//! is played is read as it plays, and the middle is laid beside
//! itself made late by half the note's period: their sum is the even
//! harmonics alone, their difference the odd ones, the fundamental
//! among them. The even half goes through the kit's valve and the odd
//! half through its transformer, the colour that already lives in
//! each, and the two are put on opposite sides. A curve that is the
//! same both ways up leaves an odd half odd, and a sound that repeats
//! every half period still does after any curve, so each side keeps
//! its own harmonics whatever its colour does. In mono the two halves
//! add up to the note again.

use kit::level::{db_to_gain, peak, to_fraction};
use kit::{Asset, Block, Info, Param, Plugin, Rate, Role, list, meter, quality, range};
use kit_dsp::{
    BandMix, Bands, Delay, Filters, Follow, IronShape, LevelPair, Match, MidSide, Need, OF_MIDDLE,
    Oversampled, PLAYING_TURNS, Pitch, PitchRead, RENDERING_TURNS, STILL_SURE, Smooth, Transformer,
    Tube, TubeShape, decode, encode,
};

// Indexes into PARAMS, for `Block`.
pub const SPLIT: usize = 0;
pub const EVENS: usize = 1;
pub const VALVE: usize = 2;
pub const GLIDE: usize = 3;
pub const GAIN_IN: usize = 4;
pub const TUBE_STAGE: usize = 5;
pub const TUBE_BIAS: usize = 6;
pub const TUBE_GRID: usize = 7;
pub const TUBE_BLOOM: usize = 8;
pub const TUBE_FEEDBACK: usize = 9;
pub const TUBE_SAG: usize = 10;
pub const TUBE_GLOW: usize = 11;
pub const IRON_DRIVE: usize = 12;
pub const IRON_SIZE: usize = 13;
pub const IRON_MATERIAL: usize = 14;
pub const IRON_SOURCE: usize = 15;
pub const IRON_GRIP: usize = 16;
pub const IRON_TOP: usize = 17;
pub const IRON_RING: usize = 18;
pub const MIX: usize = 19;
pub const OUTPUT: usize = 20;
pub const BYPASS: usize = 21;
pub const MATCH: usize = 22;
pub const OVERSAMPLING: usize = 23;
pub const RENDER: usize = 24;
pub const LEVEL_LINK: usize = 25;
pub const KEY: usize = 26;
pub const BANDS: usize = 27;
pub const KEY_OF: usize = 39;
pub const KEY_FROM: usize = 40;
pub const KEY_TO: usize = 41;
pub const KEY_HEAR: usize = 42;
pub const LISTEN: usize = 43;
pub const BALANCE: usize = 44;
pub const GUARD: usize = 45;
pub const SLOPE: usize = 46;
pub const SIDES_MAKEUP: usize = 47;
pub const SIDES_TAKEN: usize = 50;
pub const SIDES_HIGHER: usize = 51;
pub const FILTERS: usize = 48;
pub const PLAYED: usize = 49;
// Indexes into METERS.
pub const INPUT: usize = 0;
pub const LEVEL: usize = 1;
pub const NOTE: usize = 2;
pub const PARTED: usize = 3;

// Evens to's choices.
pub const LEFT: usize = 0;
pub const RIGHT: usize = 1;

/// The notes listened for: from E2, a guitar's lowest string and
/// the upper half of a bass, to the top of a soprano. A reading costs
/// more than the square of the longest period: from A1 one reading
/// took two thirds of a short block at 96 kHz, over the suite's half,
/// and from E2 it takes under a third.
pub const LOWEST_HZ: f32 = 82.4;
pub const HIGHEST_HZ: f32 = 1200.0;

/// The Note meter's scale: a pitch as a fraction from `LOWEST_HZ` to
/// `HIGHEST_HZ`, evenly in octaves.
pub fn note_fraction(hz: f32) -> f32 {
    ((hz / LOWEST_HZ).log2() / (HIGHEST_HZ / LOWEST_HZ).log2()).clamp(0.0, 1.0)
}

/// What each side gives a tone at `ratio` times the note, as two
/// gains (left, right): `split` from 0 to 1, `parted` how far the note
/// is cut now, from 0 to 1, and whether the even harmonics go left.
/// The colours are left out: this is the cut alone. A harmonic is a
/// whole ratio; an even one is all on one side and an odd one all on
/// the other once both are at one, and between harmonics the two
/// sides are two combs, each with its teeth in the other's gaps. Held
/// to ui/cleave.js by a test on each side.
pub fn sides_at(ratio: f32, split: f32, parted: f32, evens_left: bool) -> (f32, f32) {
    // The middle and the middle half a period late, by which a tone at
    // `ratio` is turned `ratio` half turns. Left is the middle plus
    // the cut, right the middle less it.
    let reach = (split * parted) as f64 * if evens_left { 1.0 } else { -1.0 };
    let turn = std::f64::consts::PI * ratio as f64;
    let (re, im) = (reach * turn.cos(), -reach * turn.sin());
    let left = ((1.0 + re).powi(2) + im * im).sqrt();
    let right = ((1.0 - re).powi(2) + im * im).sqrt();
    (left as f32, right as f32)
}

/// The middle `back` samples ago, `back` at least one, read between
/// samples by a cubic through the four around it (Lagrange): a
/// straight line between two would dull the upper harmonics and so
/// leave them on both sides.
fn read_between(line: &[f32], at: usize, back: f64) -> f64 {
    let n = line.len();
    let back = back.clamp(2.0, (n - 3) as f64);
    let whole = back.floor();
    let d = back - whole;
    let whole = whole as usize;
    // The four samples, newest first: back - 1, back, back + 1, back + 2.
    let get = |k: usize| line[(at + n - k) % n] as f64;
    let (a, b, c, e) = (get(whole - 1), get(whole), get(whole + 1), get(whole + 2));
    // Lagrange weights for points at -1, 0, 1, 2, read at d.
    let wa = -d * (d - 1.0) * (d - 2.0) / 6.0;
    let wb = (d + 1.0) * (d - 1.0) * (d - 2.0) / 2.0;
    let wc = -(d + 1.0) * d * (d - 2.0) / 2.0;
    let we = (d + 1.0) * d * (d - 1.0) / 6.0;
    a * wa + b * wb + c * wc + e * we
}

// How fast a moved setting is followed, in ms.
const EASE_MS: f32 = 20.0;

pub struct Cleave {
    rate: f32,
    rendering: bool,
    // Whether the filters for playing are the soonest there are, as the
    // setting stood when the plugin was last started.
    soon: bool,
    // Whether what a render at Best gets is what is played, as that
    // setting stood then.
    played: bool,
    valve: Box<Oversampled<Tube>>,
    core: Box<Oversampled<Transformer>>,
    needs: [Need; 2],
    // The middle, kept long enough to read half the longest period
    // back.
    line: Vec<f32>,
    line_at: usize,
    // Half the note's period, in samples, as it glides, and how far
    // the note is cut: both kept in doubles, as they run on.
    half: f64,
    parted: f64,
    // What the colours are mixed with, and the cut's reach, wait as
    // long as the colours are late.
    waiting: [Delay; 2],
    sides: Delay,
    reach: Delay,
    bands: Bands,
    band_start: BandMix,
    // The guard for bass on the sides, which a render at its best does
    // with no turn of phase; nought where not.
    guard_start: (f32, usize),
    matcher: Match,
    levels: LevelPair,
    push: Smooth,
    split: Smooth,
    follow: Follow,
    pitch: Pitch,
    halves: MidSide,
    reading: Option<PitchRead>,
}

impl Plugin for Cleave {
    const CATEGORY: kit::Category = kit::Category::Spatial;
    const INFO: &'static Info = &Info {
        name: "Cleave",
        vendor: kit::VENDOR,
        url: "https://github.com/doesdev/daily-audio-plugin",
        description: "A note's even harmonics through a valve to one side, its odd through iron to the other",
        version: env!("CARGO_PKG_VERSION"),
        // Fixed for good: hosts save projects by these three.
        clap_id: "dev.doesdev.cleave",
        vst3_processor: [0x3ACE_7567, 0x10C4_2817, 0x4B36_CBDF, 0xA4E3_C002],
        vst3_controller: [0xE705_D298, 0x9D8A_C155, 0x9A1E_E4EE, 0x3E8D_D7D0],
        role: Role::Effect,
        audio_in: 2,
        audio_out: 2,
        midi_in: false,
        midi_out: false,
        // The listen pills, their line and the knob of two rings stand
        // on the glass: 536 tall at 820 wide at least.
        size: (860, 720),
        min_size: (645, 540),
    };

    // The ids are fixed for good too. A new setting takes the next id
    // and goes wherever it reads best; none is ever reused.
    const PARAMS: &'static [Param] = &[
        range(0, "split", "Split", "Cleave", (0.0, 100.0, 100.0), "%")
            .decimals(0)
            .about("How far apart the two halves are put: at 100% the evens are all on one side and the odds all on the other"),
        list(1, "evens", "Evens to", "Cleave", &["Left", "Right"], LEFT)
            .about("Which side the even harmonics and the valve go to; the odd harmonics, the note itself and the iron go to the other"),
        range(2, "valve", "Valve", "Cleave", (-12.0, 24.0, 6.0), "dB")
            .decimals(1)
            .about("How hard the even half is pushed into the valve; the level is given back after"),
        range(3, "glide", "Glide", "Cleave", (1.0, 200.0, 15.0), "ms")
            .decimals(0)
            .about("How quickly the cut follows a new note, and comes in and goes as a note starts and stops"),
        kit::input_level(4),
        kit::tube_stage(5),
        kit::tube_bias(6),
        kit::tube_grid(7),
        kit::tube_bloom(8),
        kit::tube_feedback(9),
        kit::tube_sag(10),
        kit::tube_glow(11),
        // The odd half is pushed into the core from the start, as the
        // even half is into the valve.
        Param {
            default: 40.0,
            ..kit::iron_drive(12)
        },
        kit::iron_size(13),
        kit::iron_material(14),
        kit::iron_source(15),
        kit::iron_grip(16),
        kit::iron_top(17),
        kit::iron_ring(18),
        kit::mix(19),
        kit::output_level(20),
        kit::bypass(21),
        kit::level_match(22),
        kit::oversampling(23),
        kit::render_quality(24),
        kit::level_link(25),
        kit::key(26),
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
        kit::listen(43),
        kit::balance(44),
        kit::sides_from(45),
        kit::sides_slope(50),
        kit::sides_makeup(51),
        kit::filters(52),
        kit::play_best(53),
        kit::sides_taken(54),
        kit::sides_higher(55),
    ];

    // A sidechain: another track's notes can be the ones that cut.
    const KEY_IN: u32 = 2;
    const METERS: &'static [Param] = &[
        meter(46, "input", "In"),
        meter(47, "level", "Out"),
        meter(48, "note", "Note").fraction(),
        meter(49, "parted", "Parted").fraction(),
    ];

    const ASSETS: &'static [Asset] = &[
        ("/main.js", "text/javascript", include_str!("../ui/main.js")),
        ("/style.css", "text/css", include_str!("../ui/style.css")),
        (
            "/cleave.js",
            "text/javascript",
            include_str!("../ui/cleave.js"),
        ),
    ];

    fn new() -> Self {
        let rate = 48_000.0;
        Self {
            rate,
            rendering: false,
            soon: false,
            played: false,
            valve: Box::new(Oversampled::new(rate, false, Tube::new(rate))),
            core: Box::new(Oversampled::new(rate, false, Transformer::new(rate))),
            needs: [Need::new(rate); 2],
            line: vec![0.0; 8],
            line_at: 0,
            half: 0.0,
            parted: 0.0,
            waiting: std::array::from_fn(|_| Delay::new(1)),
            sides: Delay::new(1),
            reach: Delay::new(1),
            bands: Bands::new(rate, 0),
            band_start: BandMix::plain(1.0),
            guard_start: (0.0, 0),
            matcher: Match::new(rate),
            levels: LevelPair::new(EASE_MS, rate, 0),
            push: Smooth::new(db_to_gain(6.0), EASE_MS, rate),
            split: Smooth::new(1.0, EASE_MS, rate),
            follow: Follow::new(rate),
            pitch: Pitch::new(rate, LOWEST_HZ, HIGHEST_HZ),
            halves: MidSide::new(rate),
            reading: None,
        }
    }

    fn rendering(&mut self, on: bool) {
        self.rendering = on;
    }

    // Late by what the colours' oversampling needs and what the Mix by
    // band needs, as they stood when the plugin was last started. The
    // cut itself looks only back, so it adds nothing.
    fn latency(&self) -> u32 {
        (self.valve.delay() + self.bands.delay() + self.halves.delay()) as u32
    }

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
        *self.valve = Oversampled::new(
            rate,
            Filters::of(self.rendering || self.played, self.soon),
            Tube::new(rate),
        );
        *self.core = Oversampled::new(
            rate,
            Filters::of(self.rendering || self.played, self.soon),
            Transformer::new(rate),
        );
        self.needs = [Need::new(rate); 2];
        self.line = vec![0.0; (rate / LOWEST_HZ) as usize + 8];
        self.line_at = 0;
        (self.half, self.parted) = (0.0, 0.0);
        let late = self.valve.delay();
        self.waiting = std::array::from_fn(|_| Delay::new(late + 1));
        self.sides = Delay::new(late + 1);
        self.reach = Delay::new(late + 1);
        self.bands = Bands::new(rate, self.band_start.latency_ms());
        self.bands.start(self.band_start);
        self.matcher = Match::new(rate);
        self.push = Smooth::new(db_to_gain(at(VALVE)), EASE_MS, rate);
        self.split = Smooth::new(at(SPLIT) / 100.0, EASE_MS, rate);
        self.follow = Follow::new(rate);
        self.pitch = Pitch::new(rate, LOWEST_HZ, HIGHEST_HZ);
        self.halves = MidSide::new(rate);
        let (guard, slope) = self.guard_start;
        self.halves.straighten(guard, slope);
        self.reading = None;
        self.levels = LevelPair::new(EASE_MS, rate, self.latency() as usize);
    }

    fn reset(&mut self) {
        self.levels.reset();
        self.valve.reset(Tube::reset);
        self.core.reset(Transformer::reset);
        self.needs.iter_mut().for_each(Need::reset);
        self.line.iter_mut().for_each(|x| *x = 0.0);
        (self.half, self.parted) = (0.0, 0.0);
        self.waiting.iter_mut().for_each(Delay::reset);
        self.sides.reset();
        self.reach.reset();
        self.bands.reset();
        self.follow.reset();
        self.pitch.reset();
        self.halves.reset();
        self.reading = None;
    }

    fn process(&mut self, block: &mut Block) {
        self.bands
            .tend(BandMix::read(|i| block.value(i), MIX, BANDS));
        let gain_in = block.value(GAIN_IN);
        let output = block.value(OUTPUT);
        let push = db_to_gain(block.value(VALVE));
        let split = block.value(SPLIT) / 100.0;
        let evens = match block.choice(EVENS) {
            LEFT => 1.0f32,
            _ => -1.0,
        };
        let matching = block.choice(MATCH) == 1;
        let keyed = block.on(KEY);
        let hearing = block.on(KEY_HEAR);
        let balance = block.value(BALANCE) / 100.0;
        let listen = block.choice(LISTEN);
        let makeup = block.value(SIDES_MAKEUP) / 100.0;
        self.halves.make_up(makeup, block.hearing_guard());
        self.halves.watch(block.guarded());
        self.halves.take(block.value(SIDES_TAKEN) / 100.0);
        let corner = kit::sides_corner(block.value(GUARD), block.value(SIDES_HIGHER));
        self.halves.guard(corner, block.choice(SLOPE));
        self.follow.shape(&block.followed_bands());
        self.follow.set(
            block.followed_part(OF_MIDDLE + block.choice(KEY_OF)),
            block.value(KEY_FROM),
            block.value(KEY_TO),
        );
        // One pole for the glide: a new note's half period and the cut
        // coming in or going are followed over Glide.
        let glide = 1.0 - (-1000.0 / (block.value(GLIDE) as f64 * self.rate as f64)).exp();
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
        let tube = TubeShape {
            stage: block.choice(TUBE_STAGE),
            bias: block.value(TUBE_BIAS) / 100.0,
            grid: block.value(TUBE_GRID) / 100.0,
            bloom: block.value(TUBE_BLOOM) / 100.0,
            feedback: block.value(TUBE_FEEDBACK) / 100.0,
            sag: block.value(TUBE_SAG) / 100.0,
            glow: block.value(TUBE_GLOW) / 100.0,
        };
        self.valve.each(|valve| {
            valve.set(tube);
            valve.turns(turns);
        });
        let iron = IronShape {
            drive: block.value(IRON_DRIVE) / 100.0,
            size: block.value(IRON_SIZE),
            iron: block.value(IRON_MATERIAL) / 100.0,
            source: block.value(IRON_SOURCE) / 100.0,
            grip: block.value(IRON_GRIP) / 100.0,
            top: block.value(IRON_TOP) / 100.0,
            ring: block.value(IRON_RING) / 100.0,
        };
        self.core.each(|core| core.set(iron));
        let late = self.valve.delay() as f32 + 1.0;

        let mut heard = 0.0f32;
        for ch in 0..block.inputs() {
            heard = heard.max(peak(block.input(ch)));
        }
        for i in 0..block.frames() {
            let (gain_in, output) = self.levels.next(gain_in, output);
            let (push, split) = (self.push.next(push), self.split.next(split));
            let ins = [sample(block, 0, i) * gain_in, sample(block, 1, i) * gain_in];
            // The notes that cut are this sound's own, or with the
            // sidechain on the routed track's.
            let listened = match keyed {
                true => self
                    .follow
                    .next(key_sample(block, 0, i), key_sample(block, 1, i)),
                false => self.follow.next(ins[0], ins[1]),
            };
            block.follow(i, listened.raw);
            self.reading = self.pitch.next(listened.one);
            let sure = self.reading.filter(|r| r.sure >= STILL_SURE);
            // While a note is sure the cut comes in and its half
            // period glides to the note's; with none it goes, and the
            // last note's half period is kept for it to go on.
            if let Some(r) = sure {
                let want = self.rate as f64 / r.hz as f64 / 2.0;
                self.half = match self.half > 0.0 {
                    true => self.half + (want - self.half) * glide,
                    false => want,
                };
            }
            let target = if sure.is_some() { 1.0 } else { 0.0 };
            self.parted += (target - self.parted) * glide;

            let (mid, side) = encode(ins[0], ins[1]);
            self.line[self.line_at] = mid;
            let n = self.line.len();
            self.line_at = (self.line_at + 1) % n;
            // The newest sample is one back.
            let at = self.line_at;
            let back = match self.half > 0.0 {
                true => read_between(&self.line, at, self.half + 1.0),
                false => mid as f64,
            };
            // The two halves: the sum keeps what repeats each half
            // period, the even harmonics; the difference what turns
            // over, the odd. Not yet cut, each is half the middle.
            let reach = self.parted;
            let even = (mid as f64 + reach * back) * 0.5;
            let odd = (mid as f64 - reach * back) * 0.5;
            let (even, odd) = (even as f32, odd as f32);

            let (rate_even, rate_odd) = match quality.rate {
                Rate::Fixed(log2) => (log2, log2),
                Rate::Auto => {
                    let reach_even = self.valve.inner().reach(even * push, 0.0);
                    let reach_odd = self.core.inner().reach();
                    (
                        self.needs[0].next(even * push, reach_even),
                        self.needs[1].next(odd, reach_odd),
                    )
                }
            };
            let glowed = self
                .valve
                .next(even * push, 0.0, rate_even, |tube, x, swing| {
                    tube.next(x, swing)
                })
                / push;
            let ironed = self
                .core
                .next(odd, 0.0, rate_odd, |core, x, _| core.next(x));
            // The input's own sides wait as long as the colours, and
            // so does how far the note was cut.
            self.sides.write(side);
            let side = self.sides.read(late);
            self.reach.write(reach as f32 * split * evens);
            let cut = self.reach.read(late);
            let wet = decode(glowed + ironed, side + cut * (glowed - ironed));

            let (mut came, mut made) = (0.0, 0.0);
            let mut outs = [0.0f32; 2];
            let wets = [wet.0, wet.1];
            for (ch, out) in outs.iter_mut().enumerate() {
                let waiting = &mut self.waiting[ch];
                waiting.write(ins[ch]);
                let dry = waiting.read(late);
                *out = self.bands.next(ch, dry, wets[ch]);
                let unpushed = dry / gain_in.max(1e-6);
                came += self.matcher.came(ch, unpushed);
                made += self.matcher.made(ch, *out);
            }
            // Matched to what came in, before it was pushed and before
            // the output trim. What it is matched to waits as long as
            // the Mix.
            let came = self.bands.wait(0, came);
            let gain = self.matcher.next(came, made, matching) * output;
            let outs = match hearing {
                true => [listened.left, listened.right],
                false => {
                    // Soloing and weighing the halves come last.
                    let (m, s) = encode(outs[0] * gain, outs[1] * gain);
                    let (m, s) = self.halves.weigh(m, s, balance, listen);
                    let (l, r) = decode(m, s);
                    [l, r]
                }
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
        block.meter(
            NOTE,
            self.reading
                .filter(|r| r.sure >= STILL_SURE)
                .map_or(0.0, |r| note_fraction(r.hz) as f64),
        );
        block.meter(PARTED, self.parted);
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

kit_vst3::export!(Cleave);
kit_clap::export!(Cleave);
