//! Ironside: the sides are wound on a core that the middle fills. The
//! middle goes through a transformer; the sides go through a choke on
//! the same core, across their path. With the core empty the choke
//! holds back only what is below Corner. As the middle's flux fills
//! the core the choke's inductance falls away and the sides' corner
//! climbs toward Ceiling, on each swing of the bass. A saturable
//! reactor, between the two halves of a stereo sound.

use kit::level::{peak, to_fraction};
use kit::{Asset, Block, Info, Param, Plugin, Rate, Role, meter, quality, range};
use kit_dsp::{
    BandMix, Bands, Bend, Coupling, Delay, Filters, Follow, IronShape, LevelPair, Match, MidSide,
    Need, OF_MIDDLE, Oversampled, Transformer, pole,
};

// Indexes into PARAMS, for `Block`.
pub const FILL: usize = 0;
pub const CORNER: usize = 1;
pub const CEILING: usize = 2;
pub const RECOVER: usize = 3;
pub const MIX: usize = 4;
pub const OUTPUT: usize = 5;
pub const BYPASS: usize = 6;
pub const MATCH: usize = 7;
pub const BALANCE: usize = 8;
pub const LISTEN: usize = 9;
pub const KEY: usize = 10;
pub const IRON_DRIVE: usize = 11;
pub const IRON_SIZE: usize = 12;
pub const IRON_MATERIAL: usize = 13;
pub const IRON_SOURCE: usize = 14;
pub const IRON_GRIP: usize = 15;
pub const IRON_TOP: usize = 16;
pub const IRON_RING: usize = 17;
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
pub const FULL: usize = 2;

// How fast a moved setting is followed, in ms.
const EASE_MS: f32 = 20.0;

/// How hard the sides' winding is pushed at Fill 100%: 24 dB. At 50%
/// a bass at -12 dB at the core's size all but shuts it.
pub const MOST_FILL: f32 = 16.0;

// The fill meter holds its peak this long, so the picture's corner is
// readable at the rate an editor redraws.
const FULL_HOLD_MS: f32 = 60.0;

/// Where the sides' corner stands, in hertz, for a core `open` (one
/// empty, toward nought full) with the corner at `rest` with it
/// empty and never above `ceiling`. A choke's corner is its source's
/// resistance over its inductance, and the inductance is the core's
/// slope: half as open, twice as high.
pub fn corner_of(rest: f32, ceiling: f32, open: f32) -> f32 {
    (rest / open.max(1e-6)).min(ceiling.max(rest))
}

/// The choke the sides pass through: a high-pass whose corner is set
/// every sample by how open the core is. It runs at whatever rate
/// keeps what its moving corner adds from folding back.
#[derive(Clone, Copy)]
pub struct Choke {
    rate: f32,
    rest: f32,
    ceiling: f32,
    // What the choke has let through below the corner so far. Kept
    // in a double: with a low corner at a high rate each sample adds
    // very little to it, and a single rounded that away.
    low: f64,
    // A high-pass whose corner moves within each swing no longer
    // stops a steady level: it leaves one, 7 dB under the sides at
    // worst. So the same choke runs beside it with its corner where
    // the moving one has stood of late, and what the moving one leaves
    // standing beyond that is taken off. While the corner stands still
    // the two are one choke and nothing is.
    late: f64,
    late_low: f64,
    ease: f64,
    coupling: Coupling,
}

// How long the corner is averaged over, in ms: longer than any swing
// of the sound, so the choke beside leaves nothing standing itself.
const OF_LATE_MS: f32 = 500.0;

// One sample through a high-pass in its trapezoidal form, which stays
// what it is however fast its corner is moved.
#[inline]
fn high_pass(x: f64, g: f64, low: &mut f64) -> f64 {
    let v = (x - *low) * g / (1.0 + g);
    let passed = v + *low;
    *low = passed + v;
    x - passed
}

impl Choke {
    pub fn new(rate: f32) -> Self {
        let mut new = Self {
            rate,
            rest: 30.0,
            ceiling: 1200.0,
            low: 0.0,
            late: 0.0,
            late_low: 0.0,
            ease: 0.0,
            coupling: Coupling::new(rate),
        };
        new.retune(rate);
        new
    }

    pub fn set(&mut self, rest: f32, ceiling: f32) {
        (self.rest, self.ceiling) = (rest, ceiling);
    }

    pub fn reset(&mut self) {
        (self.low, self.late, self.late_low) = (0.0, 0.0, 0.0);
        self.coupling.reset();
    }

    /// One sample of the sides with the core `open`.
    #[inline]
    pub fn next(&mut self, x: f32, open: f32) -> f32 {
        let (x, corner) = (x as f64, corner_of(self.rest, self.ceiling, open) as f64);
        let g = (std::f64::consts::PI * corner / self.rate as f64)
            .min(1.5)
            .tan();
        self.late = match self.late > 0.0 {
            true => self.late + (corner - self.late) * self.ease,
            false => corner,
        };
        let made = high_pass(x, g, &mut self.low);
        // One corner is as near the other in `g` as in hertz.
        let beside = high_pass(x, g * (self.late / corner), &mut self.late_low);
        (made - self.coupling.standing(beside, made)) as f32
    }
}

impl Bend for Choke {
    fn retune(&mut self, rate: f32) {
        self.rate = rate;
        self.ease = 1.0 - (-1000.0 / (OF_LATE_MS as f64 * rate as f64)).exp();
        self.coupling.retune(rate);
    }
}

pub struct Ironside {
    rate: f32,
    // The Mix, plain or by band, and what it was last settled to.
    bands: Bands,
    band_start: BandMix,
    // The corner and the slope of the guard for bass on the sides, where a render at
    // its best does it with no turn of phase; nought where not.
    guard_start: (f32, usize),
    levels: LevelPair,
    matcher: Match,
    follow: Follow,
    halves: MidSide,
    rendering: bool,
    // Whether the filters for playing are the soonest there are, as the
    // setting stood when the plugin was last started.
    soon: bool,
    // Whether what a render at Best gets is what is played, as that
    // setting stood then.
    played: bool,
    // The middle's own core, heard, and the same core again read by
    // the sides' winding at the plain rate.
    heard: Oversampled<Transformer>,
    core: Transformer,
    choke: Oversampled<Choke>,
    needs: [Need; 2],
    // How open the core is held, letting go as Recover says.
    open: f32,
    full: f32,
    full_fall: f32,
    waiting: [Delay; 2],
}

impl Plugin for Ironside {
    // A transformer's colour on the stereo image: what it adds is what
    // the core takes away.
    const CATEGORY: kit::Category = kit::Category::Distortion;
    const INFO: &'static Info = &Info {
        name: "Ironside",
        vendor: kit::VENDOR,
        url: "https://github.com/doesdev/daily-audio-plugin",
        description: "The sides are wound on a core the middle fills",
        version: env!("CARGO_PKG_VERSION"),
        // Fixed for good: hosts save projects by these three.
        clap_id: "dev.doesdev.ironside",
        vst3_processor: [0xEBE9_D7AE, 0x55A8_F427, 0x4079_0B13, 0x15FF_34A6],
        vst3_controller: [0xCBA0_841C, 0x8F6C_F817, 0xA344_3E88, 0x7EC1_26F8],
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
        range(0, "fill", "Fill", "Core", (0.0, 100.0, 50.0), "%")
            .decimals(0)
            .about("How hard the middle's flux fills the core the sides are wound on"),
        range(1, "corner", "Corner", "Sides", (10.0, 300.0, 30.0), "Hz")
            .skew(2.0)
            .step(1.0)
            .decimals(0)
            .about("Where the sides' lows start to go with the core empty"),
        range(2, "ceiling", "Ceiling", "Sides", (0.2, 5.0, 1.2), "kHz")
            .skew(2.5)
            .step(0.1)
            .decimals(1)
            .about("The highest the middle can push the sides' corner, with the core full"),
        range(3, "recover", "Recover", "Core", (0.0, 500.0, 5.0), "ms")
            .skew(3.0)
            .step(0.1)
            .decimals(1)
            .about(
                "How long the core takes to let the sides back: at nought, every swing of the bass",
            ),
        kit::mix(4),
        range(5, "output", "Output", "Output", (-24.0, 12.0, 0.0), "dB")
            .decimals(1)
            .about("Level after everything else"),
        // Ids 6 to 8 are the meters'.
        kit::bypass(9),
        kit::level_match(10),
        kit::balance(11),
        kit::listen(12),
        kit::key(13),
        kit::iron_drive(14),
        kit::iron_size(15),
        kit::iron_material(16),
        kit::iron_source(17),
        kit::iron_grip(18),
        kit::iron_top(19),
        kit::iron_ring(20),
        kit::oversampling(21),
        kit::render_quality(22),
        // Output, above, shipped before these and keeps its id and
        // its range; the knob in the editor goes by their keys.
        kit::input_level(23),
        kit::level_link(24),
        kit::sides_from(25),
        kit::band_count(26),
        kit::band_border(27, 1),
        kit::band_border(28, 2),
        kit::band_border(29, 3),
        kit::band_border(30, 4),
        kit::band_border(31, 5),
        kit::band_mix(32, 1),
        kit::band_mix(33, 2),
        kit::band_mix(34, 3),
        kit::band_mix(35, 4),
        kit::band_mix(36, 5),
        kit::band_mix(37, 6),
        kit::key_half(38),
        kit::key_from(39),
        kit::key_to(40),
        kit::key_hear(41),
        kit::sides_slope(42),
        kit::sides_makeup(43),
        kit::filters(44),
        kit::play_best(45),
        kit::sides_taken(46),
        kit::sides_higher(47),
    ];

    // A sidechain: another track's bass can fill the core.
    const KEY_IN: u32 = 2;
    const METERS: &'static [Param] = &[
        meter(6, "input", "In"),
        meter(7, "level", "Out"),
        meter(8, "full", "Full").fraction(),
    ];

    const ASSETS: &'static [Asset] = &[
        ("/main.js", "text/javascript", include_str!("../ui/main.js")),
        ("/style.css", "text/css", include_str!("../ui/style.css")),
        ("/core.js", "text/javascript", include_str!("../ui/core.js")),
    ];

    fn new() -> Self {
        let rate = 48_000.0;
        Self {
            rate,
            bands: Bands::new(48_000.0, 0),
            band_start: BandMix::plain(1.0),
            guard_start: (0.0, 0),
            levels: LevelPair::new(EASE_MS, rate, 0),
            matcher: Match::new(rate),
            follow: Follow::new(rate),
            halves: MidSide::new(rate),
            rendering: false,
            soon: false,
            played: false,
            heard: Oversampled::new(rate, false, Transformer::new(rate)),
            core: Transformer::new(rate),
            choke: Oversampled::new(rate, false, Choke::new(rate)),
            needs: [Need::new(rate); 2],
            open: 1.0,
            full: 0.0,
            full_fall: 0.0,
            waiting: std::array::from_fn(|_| Delay::new(1)),
        }
    }

    fn rendering(&mut self, on: bool) {
        self.rendering = on;
    }

    fn latency(&self) -> u32 {
        (self.heard.delay() + self.bands.delay() + self.halves.delay()) as u32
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
        self.rate = rate;
        self.bands = Bands::new(rate, self.band_start.latency_ms());
        self.bands.start(self.band_start);
        self.matcher = Match::new(rate);
        self.follow = Follow::new(rate);
        self.halves = MidSide::new(rate);
        let (guard, slope) = self.guard_start;
        self.halves.straighten(guard, slope);
        self.heard = Oversampled::new(
            rate,
            Filters::of(self.rendering || self.played, self.soon),
            Transformer::new(rate),
        );
        self.core = Transformer::new(rate);
        self.choke = Oversampled::new(
            rate,
            Filters::of(self.rendering || self.played, self.soon),
            Choke::new(rate),
        );
        self.needs = [Need::new(rate); 2];
        let late = self.heard.delay() + 1;
        self.waiting = std::array::from_fn(|_| Delay::new(late));
        self.open = 1.0;
        self.full = 0.0;
        self.full_fall = 1.0 / (FULL_HOLD_MS * 0.001 * rate);
        self.levels = LevelPair::new(EASE_MS, rate, self.latency() as usize);
    }

    fn reset(&mut self) {
        self.levels.reset();
        self.bands.reset();
        self.follow.reset();
        self.halves.reset();
        self.heard.reset(Transformer::reset);
        self.core.reset();
        self.choke.reset(Choke::reset);
        self.needs.iter_mut().for_each(Need::reset);
        self.waiting.iter_mut().for_each(Delay::reset);
        self.open = 1.0;
        self.full = 0.0;
    }

    fn process(&mut self, block: &mut Block) {
        let push = block.value(FILL) / 100.0 * MOST_FILL;
        let rest = block.value(CORNER);
        let ceiling = block.value(CEILING) * 1000.0;
        let recover = block.value(RECOVER);
        self.bands
            .tend(BandMix::read(|i| block.value(i), MIX, BANDS));
        let output = block.value(OUTPUT);
        let gain_in = block.value(GAIN_IN);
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
        // What fills the core is set and left: once a block.
        self.follow.shape(&block.followed_bands());
        self.follow.set(
            block.followed_part(OF_MIDDLE + block.choice(KEY_OF)),
            block.value(KEY_FROM),
            block.value(KEY_TO),
        );
        let hearing = block.on(KEY_HEAR);
        let quality = quality(
            block.choice(OVERSAMPLING),
            block.choice(RENDER),
            self.rendering,
        )
        .as_rendered(self.played);
        // The core is set once a block from the transformer window:
        // it is the same core heard on the middle and read by the
        // sides' winding.
        let shape = IronShape {
            drive: block.value(IRON_DRIVE) / 100.0,
            size: block.value(IRON_SIZE),
            iron: block.value(IRON_MATERIAL) / 100.0,
            source: block.value(IRON_SOURCE) / 100.0,
            grip: block.value(IRON_GRIP) / 100.0,
            top: block.value(IRON_TOP) / 100.0,
            ring: block.value(IRON_RING) / 100.0,
        };
        self.heard.each(|core| core.set(shape));
        self.core.set(shape);
        self.choke.each(|choke| choke.set(rest, ceiling));
        // Recover lets the core open again; it closes at once.
        let back = match recover > 0.0 {
            true => 1.0 - pole(recover, self.rate),
            false => 1.0,
        };
        let late = (self.heard.delay() + 1) as f32;

        let mut heard = 0.0f32;
        for ch in 0..block.inputs() {
            heard = heard.max(peak(block.input(ch)));
        }
        for i in 0..block.frames() {
            let (gain_in, output) = self.levels.next(gain_in, output);
            // Input is the level of everything that follows: what
            // fills the core, what is wound on it, and what that is
            // mixed with. A sidechain is another track's and is left
            // as it comes.
            let (left, right) = (sample(block, 0, i) * gain_in, sample(block, 1, i) * gain_in);
            let (mid, side) = kit_dsp::encode(left, right);
            // What fills the core: the middle, or with the sidechain on
            // the middle of the track routed there, and then nothing
            // of this sound's own. Of either it can be the sides in
            // place of the middle, and only between two pitches.
            let heard = match keyed {
                true => self
                    .follow
                    .next(key_sample(block, 0, i), key_sample(block, 1, i)),
                false => self.follow.next(left, right),
            };
            block.follow(i, heard.raw);
            self.core.next(heard.one);
            let open = self.core.opening(push);
            self.open = open.min(self.open + (1.0 - self.open) * back);
            self.full = (self.full - self.full_fall).max(1.0 - self.open);

            // The middle through its core, and the sides through the
            // choke, each at the rate that keeps what it adds from
            // folding back.
            let [mid_rate, side_rate] = match quality.rate {
                Rate::Fixed(log2) => [log2, log2],
                Rate::Auto => [
                    self.needs[0].next(mid, self.heard.inner().reach()),
                    // A corner that moves hard and fast shapes the
                    // sides as a curve driven that far would.
                    self.needs[1].next(side, (1.0 - self.open) * 4.0),
                ],
            };
            let bent_mid = self
                .heard
                .next(mid, 0.0, mid_rate, |core, x, _| core.next(x));
            let open = self.open;
            let bent_side = self
                .choke
                .next(side, open, side_rate, |choke, x, open| choke.next(x, open));

            // Both come out late, so what they are mixed with waits.
            let [left_was, right_was] = &mut self.waiting;
            left_was.write(left);
            right_was.write(right);
            let (left, right) = (left_was.read(late), right_was.read(late));
            let (mid, side) = kit_dsp::encode(left, right);
            // The Mix, plain or by band. By band it is late by what the
            // bands need, and what the level is matched to waits as
            // long.
            let mid = self.bands.next(0, mid, bent_mid);
            let side = self.bands.next(1, side, bent_side);

            // Matched to what came in before the output trim, which is
            // then the person's own to set on top.
            let (out_l, out_r) = kit_dsp::decode(mid, side);
            let came = self
                .bands
                .wait(0, self.matcher.came(0, left) + self.matcher.came(1, right));
            let made = self.matcher.made(0, out_l) + self.matcher.made(1, out_r);
            let output = output * self.matcher.next(came, made, matching);
            // Soloing and weighing the halves come last.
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
        block.meter(FULL, self.full.min(1.0) as f64);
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

kit_vst3::export!(Ironside);
kit_clap::export!(Ironside);
