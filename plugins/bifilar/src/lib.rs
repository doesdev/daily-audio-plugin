//! Bifilar: an equaliser with one band on the middle of the sound and
//! one on its sides, each made by a coil, the two coils wound on one
//! core. A loud middle fills the core, and the band on the sides moves
//! up and widens along with the middle's own; loud sides do the same
//! to the middle. A bifilar coil is two wires wound together on one
//! core.
//!
//! The sound is the kit's coil (`kit_dsp::Inductor`, `docs/tone.md`),
//! one for each half, each told the other's flux, run through the
//! kit's oversampler since it bends.

use kit::level::{peak, to_fraction};
use kit::{Asset, Block, Info, Param, Plugin, Rate, Role, list, meter, quality, range};
use kit_dsp::{
    CoilBand, CoilKind, CoilShape, Delay, Filters, Inductor, LevelPair, Match, MidSide, Need,
    Oversampled, Smooth, coil_fill,
};

// Indexes into PARAMS, for `Block`.
pub const GAIN_IN: usize = 0;
/// The first setting of the middle's band: each band is four
/// settings from there, the middle's and then the sides'.
pub const BAND: usize = 1;
/// Which of a band's four settings is which.
pub const SHAPE: usize = 0;
pub const HZ: usize = 1;
pub const GAIN: usize = 2;
pub const Q: usize = 3;
pub const DRIVE: usize = 9;
pub const SHARE: usize = 10;
pub const SIZE: usize = 11;
pub const IRON: usize = 12;
pub const MIX: usize = 13;
pub const OUTPUT: usize = 14;
pub const BYPASS: usize = 15;
pub const MATCH: usize = 16;
pub const BALANCE: usize = 17;
pub const LISTEN: usize = 18;
pub const OVERSAMPLING: usize = 19;
pub const RENDER: usize = 20;
pub const LEVEL_LINK: usize = 21;
/// The first of two: whether each band is there at all.
pub const ON: usize = 22;
pub const GUARD: usize = 24;
pub const SLOPE: usize = 25;
pub const SIDES_MAKEUP: usize = 26;
pub const SIDES_TAKEN: usize = 29;
pub const SIDES_HIGHER: usize = 30;
pub const FILTERS: usize = 27;
pub const PLAYED: usize = 28;
// Indexes into METERS.
pub const LEVEL: usize = 0;
pub const INPUT: usize = 1;
/// How loud the middle and the sides come in.
pub const MID_LEVEL: usize = 2;
pub const SIDE_LEVEL: usize = 3;
/// How much of the core each half would have filled by itself: the
/// middle's, then the sides'.
pub const FULL: usize = 4;
/// How full the core is, with both on it.
pub const CORE: usize = 6;

/// The two halves: the middle and the sides.
pub const HALVES: usize = 2;

// How fast a moved level is followed, in ms.
const EASE_MS: f32 = 20.0;
// How long the meters of the core take to fall back, in seconds.
const FILL_FALLS: f32 = 0.3;
// The most a sample can come out at: 18 dB over full scale.
const CEILING: f32 = 8.0;

const SHAPES: [&str; 3] = ["Bell", "Low shelf", "High shelf"];

// One band's four settings. `at` is where it starts: its shape, its
// pitch, its gain and its width.
const fn band(
    id: u32,
    keys: [&'static str; 4],
    titles: [&'static str; 4],
    group: &'static str,
    (shape, hz, gain, q): (usize, f64, f64, f64),
) -> [Param; 4] {
    [
        list(id, keys[0], titles[0], group, &SHAPES, shape)
            .short("Shape")
            .about("What the band does: lifts or cuts round its pitch, or everything to one side of it"),
        range(id + 1, keys[1], titles[1], group, (20.0, 20_000.0, hz), "Hz")
            .skew(3.0)
            .step(1.0)
            .decimals(0)
            .short("Frequency")
            .about("The pitch the band is at, played quietly. The core moves it up as either half fills it"),
        range(id + 2, keys[2], titles[2], group, (-18.0, 18.0, gain), "dB")
            .step(0.1)
            .decimals(1)
            .short("Gain")
            .about("How far the band lifts or cuts, played quietly"),
        range(id + 3, keys[3], titles[3], group, (0.3, 10.0, q), "Q")
            .skew(2.0)
            .step(0.01)
            .decimals(2)
            .short("Width")
            .about("How narrow the band is: higher is narrower. On a shelf, how much it rings at its corner"),
    ]
}

const MIDDLE: [Param; 4] = band(
    1,
    ["mid_shape", "mid_hz", "mid_gain", "mid_q"],
    [
        "Middle shape",
        "Middle frequency",
        "Middle gain",
        "Middle width",
    ],
    "Middle",
    (0, 300.0, -4.0, 1.2),
);
const SIDES: [Param; 4] = band(
    5,
    ["side_shape", "side_hz", "side_gain", "side_q"],
    [
        "Sides shape",
        "Sides frequency",
        "Sides gain",
        "Sides width",
    ],
    "Sides",
    (2, 6000.0, 6.0, 0.8),
);

pub struct Bifilar {
    rate: f32,
    rendering: bool,
    // Whether the filters for playing are the soonest there are, as the
    // setting stood when the plugin was last started.
    soon: bool,
    // Whether what a render at Best gets is what is played, as that
    // setting stood then.
    played: bool,
    // One coil a half, the middle's and the sides', each run at
    // whatever rate the bend needs, and always the same rate as the
    // other so that the halves are as late as each other.
    coils: [Oversampled<Inductor>; HALVES],
    needs: [Need; HALVES],
    // Each half as it came, waiting as long as the oversampler is
    // late, for the Mix and for Match.
    waiting: [Delay; HALVES],
    // The solo, the balance and the guard for bass on the sides.
    halves: MidSide,
    // The guard's corner and slope as the plugin was last started with it, when
    // a render at its best does it with no turn of phase.
    guard_start: (f32, usize),
    matcher: Match,
    levels: LevelPair,
    mix: Smooth,
    // How full each half alone would lately have had the core, and
    // how full it has been with both.
    full: [f32; HALVES],
    core: f32,
}

impl Plugin for Bifilar {
    // Where a host files it: say what the plugin is.
    const CATEGORY: kit::Category = kit::Category::Eq;
    const INFO: &'static Info = &Info {
        name: "Bifilar",
        vendor: kit::VENDOR,
        url: "https://github.com/doesdev/daily-audio-plugin",
        description: "The middle and the sides on one core",
        version: env!("CARGO_PKG_VERSION"),
        // Fixed for good: hosts save projects by these three.
        clap_id: "dev.doesdev.bifilar",
        vst3_processor: [0x4DC3_D520, 0x823D_6F9C, 0x638F_1B9B, 0x2461_5DE6],
        vst3_controller: [0x2F0D_7603, 0xA113_6A3F, 0xE68C_DAB9, 0xBB97_8519],
        role: Role::Effect,
        audio_in: 2,
        audio_out: 2,
        midi_in: false,
        midi_out: false,
        size: (860, 720),
        min_size: (645, 540),
    };

    // The ids are fixed for good too. A new setting takes the next id
    // and goes wherever it reads best; none is ever reused.
    const PARAMS: &'static [Param] = &[
        kit::input_level(0),
        MIDDLE[0],
        MIDDLE[1],
        MIDDLE[2],
        MIDDLE[3],
        SIDES[0],
        SIDES[1],
        SIDES[2],
        SIDES[3],
        Param {
            default: 60.0,
            ..kit::coil_drive(9)
        },
        // The whole of one core: that each half moves the other's
        // band is the plugin.
        Param {
            default: 100.0,
            ..kit::coil_share(10)
        },
        // The size of the middle's band as it starts, so that band
        // fills the core at a full level.
        Param {
            default: 300.0,
            ..kit::coil_size(11)
        },
        Param {
            default: 30.0,
            ..kit::coil_iron(12)
        },
        kit::mix(13),
        kit::output_level(14),
        // Ids 15 to 20 are the meters'.
        kit::bypass(21),
        kit::level_match(22),
        kit::balance(23),
        kit::listen(24),
        kit::oversampling(25),
        kit::render_quality(26),
        kit::level_link(27),
        kit::coil_on(28, "mid_on", "Middle band", "Middle"),
        kit::coil_on(29, "side_on", "Sides band", "Sides"),
        kit::sides_from(30),
        kit::sides_slope(32),
        kit::sides_makeup(33),
        kit::filters(34),
        kit::play_best(35),
        kit::sides_taken(36),
        kit::sides_higher(37),
    ];

    const METERS: &'static [Param] = &[
        meter(15, "level", "Out"),
        meter(16, "input", "In"),
        meter(17, "mid_level", "Middle"),
        meter(18, "side_level", "Sides"),
        meter(19, "full_mid", "Core, by the middle").fraction(),
        meter(20, "full_side", "Core, by the sides").fraction(),
        meter(31, "core", "Core").fraction(),
    ];

    const ASSETS: &'static [Asset] = &[
        ("/main.js", "text/javascript", include_str!("../ui/main.js")),
        ("/style.css", "text/css", include_str!("../ui/style.css")),
        (
            "/bifilar.js",
            "text/javascript",
            include_str!("../ui/bifilar.js"),
        ),
    ];

    fn new() -> Self {
        let rate = 48_000.0;
        Self {
            rate,
            rendering: false,
            soon: false,
            played: false,
            coils: std::array::from_fn(|_| Oversampled::new(rate, false, Inductor::new(rate))),
            needs: [Need::new(rate); HALVES],
            waiting: std::array::from_fn(|_| Delay::new(1)),
            halves: MidSide::new(rate),
            guard_start: (0.0, 0),
            matcher: Match::new(rate),
            levels: LevelPair::new(EASE_MS, rate, 0),
            mix: Smooth::new(1.0, EASE_MS, rate),
            full: [0.0; HALVES],
            core: 0.0,
        }
    }

    fn rendering(&mut self, on: bool) {
        self.rendering = on;
    }

    // The oversampler is late by the same at every rate; the guard
    // for bass on the sides is late only in a render at its best.
    fn latency(&self) -> u32 {
        (self.coils[0].delay() + self.halves.delay()) as u32
    }

    // Rendering at its best, the guard for bass on the sides is done
    // with no turn of phase, which costs latency: so it is decided
    // here, from the settings the render starts with.
    fn settle(&mut self, settings: &[f64]) {
        self.soon = Self::PARAMS[FILTERS].plain(settings[FILTERS]) > 0.5;
        self.played = Self::PARAMS[PLAYED].plain(settings[PLAYED]) > 0.5;
        let at = |i: usize| Self::PARAMS[i].plain(settings[i]) as f32;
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
        let on = |i: usize| (Self::PARAMS[i].plain(settings[i]) > 0.5) as u32;
        2 * on(PLAYED) + on(FILTERS)
    }

    fn prepare(&mut self, rate: f32, _max_block: usize) {
        let at = |index: usize| Self::PARAMS[index].default as f32;
        self.rate = rate;
        self.coils = std::array::from_fn(|_| {
            Oversampled::new(
                rate,
                Filters::of(self.rendering || self.played, self.soon),
                Inductor::new(rate),
            )
        });
        self.needs = [Need::new(rate); HALVES];
        let late = self.coils[0].delay();
        self.waiting = std::array::from_fn(|_| Delay::new(late + 1));
        self.halves = MidSide::new(rate);
        let (guard, slope) = self.guard_start;
        self.halves.straighten(guard, slope);
        self.matcher = Match::new(rate);
        self.mix = Smooth::new(at(MIX) / 100.0, EASE_MS, rate);
        self.full = [0.0; HALVES];
        self.core = 0.0;
        self.levels = LevelPair::new(EASE_MS, rate, self.latency() as usize);
    }

    fn reset(&mut self) {
        self.levels.reset();
        self.needs.iter_mut().for_each(Need::reset);
        self.coils.iter_mut().for_each(|c| c.reset(Inductor::reset));
        self.waiting.iter_mut().for_each(Delay::reset);
        self.halves.reset();
        self.full = [0.0; HALVES];
        self.core = 0.0;
    }

    fn process(&mut self, block: &mut Block) {
        let gain_in = block.value(GAIN_IN);
        let mix = block.value(MIX) / 100.0;
        let output = block.value(OUTPUT);
        let matching = block.choice(MATCH) == 1;
        let balance = block.value(BALANCE) / 100.0;
        let listen = block.choice(LISTEN);
        let share = block.value(SHARE) / 100.0;
        // The guard for bass on the sides is set and left: once a block.
        let makeup = block.value(SIDES_MAKEUP) / 100.0;
        self.halves.make_up(makeup, block.hearing_guard());
        self.halves.watch(block.guarded());
        self.halves.take(block.value(SIDES_TAKEN) / 100.0);
        let corner = kit::sides_corner(block.value(GUARD), block.value(SIDES_HIGHER));
        self.halves.guard(corner, block.choice(SLOPE));
        let quality = quality(
            block.choice(OVERSAMPLING),
            block.choice(RENDER),
            self.rendering,
        )
        .as_rendered(self.played);
        let coil = CoilShape {
            drive: block.value(DRIVE) / 100.0,
            size: block.value(SIZE),
            iron: block.value(IRON) / 100.0,
        };
        let on: [bool; HALVES] = std::array::from_fn(|n| block.on(ON + n));
        for (n, half) in self.coils.iter_mut().enumerate() {
            let at = BAND + n * 4;
            let band = CoilBand {
                kind: match block.choice(at + SHAPE) {
                    1 => CoilKind::LowShelf,
                    2 => CoilKind::HighShelf,
                    _ => CoilKind::Bell,
                },
                hz: block.value(at + HZ),
                gain_db: block.value(at + GAIN),
                q: block.value(at + Q),
            };
            half.each(|inductor| {
                inductor.set(&band, &coil);
                // Off, a band is not there: it comes back empty.
                if !on[n] {
                    inductor.reset();
                }
            });
        }
        let late = self.coils[0].delay();

        let mut heard = 0.0f32;
        for ch in 0..block.inputs() {
            heard = heard.max(peak(block.input(ch)));
        }
        let mut fullest = [0.0f32; HALVES];
        let mut core = 0.0f32;
        let mut loud = [0.0f32; HALVES];
        for i in 0..block.frames() {
            let (gain_in, output) = self.levels.next(gain_in, output);
            let mix = self.mix.next(mix);
            let (left, right) = (sample(block, 0, i) * gain_in, sample(block, 1, i) * gain_in);
            let (mid, side) = kit_dsp::encode(left, right);
            let ins = [mid, side];
            loud = [loud[0].max(mid.abs()), loud[1].max(side.abs())];
            // What each coil has in the core, as it stood before this
            // sample: the other feels its share of it. A band that is
            // off has none.
            let felt: [f32; HALVES] = std::array::from_fn(|n| {
                if on[n] {
                    self.coils[n].inner().felt()
                } else {
                    0.0
                }
            });
            // Both halves at one rate, the higher either needs, so
            // that neither is later than the other.
            let rate = match quality.rate {
                Rate::Fixed(log2) => log2,
                Rate::Auto => {
                    let needs: [usize; HALVES] = std::array::from_fn(|n| {
                        self.needs[n].next(ins[n], self.coils[n].inner().reach())
                    });
                    needs[0].max(needs[1])
                }
            };
            let mut made = [0.0f32; HALVES];
            let mut dry = [0.0f32; HALVES];
            for n in 0..HALVES {
                let beside = felt[1 - n] * share;
                let bent = match on[n] {
                    true => self.coils[n].next(ins[n], beside, rate, |coil, x, beside| {
                        coil.next_beside(x, beside)
                    }),
                    // Off, the half goes through as it came, as late
                    // as the other.
                    false => self.coils[n].next(ins[n], 0.0, rate, |_, x, _| x),
                };
                // What this half alone has put in the core, and how
                // full the core is with the other's share on it too.
                fullest[n] = fullest[n].max(coil_fill(felt[n].abs(), coil.iron));
                core = core.max(self.coils[n].inner().full());
                let waiting = &mut self.waiting[n];
                waiting.write(ins[n]);
                dry[n] = waiting.read(late as f32 + 1.0);
                made[n] = dry[n] + (bent - dry[n]) * mix;
            }
            // Matched to the sound as it came, before it was pushed in.
            let (dry_l, dry_r) = kit_dsp::decode(dry[0], dry[1]);
            let (out_l, out_r) = kit_dsp::decode(made[0], made[1]);
            let unpushed = 1.0 / gain_in.max(1e-6);
            let came = (dry_l * dry_l + dry_r * dry_r) * unpushed * unpushed;
            let gain = self
                .matcher
                .next(came, out_l * out_l + out_r * out_r, matching)
                * output;
            // Soloing and weighing the halves come last, with the
            // guard for bass on the sides.
            let (mid, side) = self.halves.weigh(made[0], made[1], balance, listen);
            let (out_l, out_r) = kit_dsp::decode(mid, side);
            for (ch, out) in [out_l, out_r].iter().enumerate().take(block.outputs()) {
                block.output(ch)[i] = (out * gain).clamp(-CEILING, CEILING);
            }
        }
        let mut loudest = 0.0f32;
        for ch in 0..block.outputs() {
            loudest = loudest.max(peak(block.output(ch)));
        }
        let falls = (-(block.frames() as f32) / (FILL_FALLS * self.rate)).exp();
        for (n, (full, most)) in self.full.iter_mut().zip(fullest).enumerate() {
            *full = most.max(*full * falls);
            block.meter(FULL + n, *full as f64);
        }
        self.core = core.max(self.core * falls);
        block.meter(CORE, self.core as f64);
        block.meter(INPUT, to_fraction(heard));
        block.meter(LEVEL, to_fraction(loudest));
        block.meter(MID_LEVEL, to_fraction(loud[0]));
        block.meter(SIDE_LEVEL, to_fraction(loud[1]));
    }
}

// Sample `i` of input `ch`; a mono input answers for both sides.
#[inline]
fn sample(block: &Block, ch: usize, i: usize) -> f32 {
    let ch = ch.min(block.inputs().saturating_sub(1));
    block.input(ch).get(i).copied().unwrap_or(0.0)
}

kit_vst3::export!(Bifilar);
kit_clap::export!(Bifilar);
