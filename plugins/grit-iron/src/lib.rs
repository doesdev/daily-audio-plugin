//! Grit Iron: a transformer whose core crackles. The walls between
//! the core's magnetic domains stick on flaws in the iron and break
//! free in small avalanches as the flux moves, and each break is a
//! click in the winding: Barkhausen noise. The clicks follow the
//! core's flux, so the low end makes them, inside each swing of it,
//! once the flux has come back past where the walls were pinned, and
//! fewer where the core is full.

use kit::level::{db_to_gain, peak, to_fraction};
use kit::{Asset, Block, Info, Param, Plugin, Rate, Role, meter, quality, range, toggle};
use kit_dsp::{
    BandMix, Bands, Delay, Filters, Follow, IronShape, Match, Need, Oversampled, Smooth, Svf,
    Transformer, iron_slope,
};

// Indexes into PARAMS, for `Block`.
pub const CRACKLE: usize = 0;
pub const PINNING: usize = 1;
pub const GRAIN: usize = 2;
pub const TONE: usize = 3;
pub const ALONE: usize = 4;
pub const MIX: usize = 5;
pub const OUTPUT: usize = 6;
pub const BYPASS: usize = 7;
pub const MATCH: usize = 8;
pub const KEY: usize = 9;
pub const IRON_DRIVE: usize = 10;
pub const IRON_SIZE: usize = 11;
pub const IRON_MATERIAL: usize = 12;
pub const IRON_SOURCE: usize = 13;
pub const IRON_GRIP: usize = 14;
pub const IRON_TOP: usize = 15;
pub const IRON_RING: usize = 16;
pub const OVERSAMPLING: usize = 17;
pub const RENDER: usize = 18;
pub const GAIN_IN: usize = 19;
pub const LEVEL_LINK: usize = 20;
pub const BANDS: usize = 21;
pub const KEY_OF: usize = 33;
pub const KEY_FROM: usize = 34;
pub const KEY_TO: usize = 35;
pub const KEY_HEAR: usize = 36;
pub const FILTERS: usize = 37;
pub const PLAYED: usize = 38;
// Indexes into METERS.
pub const INPUT: usize = 0;
pub const LEVEL: usize = 1;
pub const GRIT: usize = 2;

// How fast a moved setting is followed, in ms.
const EASE_MS: f32 = 20.0;

/// The widest Pinning, on the core's own scale (where a full level
/// note at the core's size, driven at Drive 25%, swings it one either
/// way): the flux must come back this far after it turns before the
/// walls break free.
pub const MOST_PINNING: f32 = 1.0;

/// How many clicks a unit of the walls' travel makes, at Grain's two
/// ends: many fine ones, or a few coarse.
pub const FINEST: f32 = 4000.0;
pub const COARSEST: f32 = 12.0;

/// The biggest avalanche, against the smallest. Sizes between come
/// from a power law with exponent `SPREAD + 1`, as avalanches in iron
/// do: many small and a few large.
pub const BIGGEST: f64 = 50.0;
pub const SPREAD: f64 = 0.5;

// The mean square of an avalanche's size, worked out from the two
// above: each click is scaled by this so Grain changes the texture
// and not the loudness.
fn mean_square() -> f64 {
    let a = SPREAD;
    let norm = a / (1.0 - BIGGEST.powf(-a));
    norm * (BIGGEST.powf(2.0 - a) - 1.0) / (2.0 - a)
}

// How loud the grit is at Crackle 100%, for a unit of the walls'
// travel a second, before Tone's filter.
const LOUDEST: f64 = 0.03;

// The most avalanches one sample can fire: a sudden jump of the flux
// cannot fire more than this, so a sample's work is bounded.
const MOST_A_SAMPLE: usize = 16;

/// Clicks a unit of the walls' travel at Grain `grain`, 0 (fine) to
/// 1 (coarse), between `FINEST` and `COARSEST` evenly in a log.
pub fn clicks_per_travel(grain: f32) -> f32 {
    FINEST * (COARSEST / FINEST).powf(grain.clamp(0.0, 1.0))
}

/// Where the domain walls stand once the flux is at `flux`, having
/// stood at `wall`, with walls pinned `pinning` either way: they do
/// not move until the flux has pulled them that far, and then they
/// follow it that far behind. All on the core's own scale.
pub fn pinned(wall: f64, flux: f64, pinning: f64) -> f64 {
    wall.clamp(flux - pinning, flux + pinning)
}

/// What draws the grit for one side: the core's flux as the grit's
/// own count of it, the walls, and the avalanches they let go.
#[derive(Clone, Copy)]
pub struct Grit {
    flux: f64,
    leak: f64,
    wall: f64,
    // How much the walls have been pulled since the last avalanche,
    // in clicks, and how much the next one waits for.
    pressure: f64,
    due: f64,
    seed: u64,
    band: Svf,
    // How many avalanches fired, for tests and the meter.
    pub fired: u64,
}

/// How each block sets the grit.
#[derive(Clone, Copy)]
pub struct Rule {
    /// The flux a full level sound adds a sample, as the core counts.
    pub scale: f64,
    /// Drive times `PUSH`, at least one, and the core's Iron, 0 to 1.
    pub push: f64,
    pub iron: f32,
    /// Pinning on the core's own scale.
    pub pinning: f64,
    /// Clicks a unit of travel, and the gain of each.
    pub clicks: f64,
    pub gain: f64,
}

impl Rule {
    /// The rule for a block: `crackle` and `grain` 0 to 1, `pinning`
    /// on the core's scale, at `rate`, through a core set as `shape`.
    pub fn new(shape: IronShape, crackle: f32, pinning: f32, grain: f32, rate: f32) -> Self {
        let push = (shape.drive * kit_dsp::PUSH).max(1.0) as f64;
        let clicks = clicks_per_travel(grain) as f64;
        // Each click is as loud as its share of the travel, so the
        // grit's loudness follows the travel and not the Grain.
        let gain =
            LOUDEST * (crackle as f64).powi(2) * (rate as f64 / clicks / mean_square()).sqrt();
        Self {
            scale: std::f64::consts::TAU * shape.size.clamp(20.0, 1000.0) as f64 / rate as f64,
            push,
            iron: shape.iron,
            pinning: pinning as f64,
            clicks,
            gain,
        }
    }
}

impl Grit {
    pub fn new(rate: f32, seed: u64) -> Self {
        let mut grit = Self {
            flux: 0.0,
            leak: (-std::f64::consts::TAU * 1.5 / rate as f64).exp(),
            wall: 0.0,
            pressure: 0.0,
            due: 1.0,
            seed: seed | 1,
            band: Svf::new(rate),
            fired: 0,
        };
        grit.due = grit.wait();
        grit
    }

    pub fn reset(&mut self, seed: u64) {
        (self.flux, self.wall, self.pressure, self.fired) = (0.0, 0.0, 0.0, 0);
        self.seed = seed | 1;
        self.band.reset();
        self.due = self.wait();
    }

    /// Where the pick-up hears the clicks.
    pub fn tone(&mut self, hz: f32) {
        self.band.set(hz, 1.2);
    }

    // A number from 0 to 1, never 0: a xorshift, seeded, so a render
    // is the same each time.
    fn uniform(&mut self) -> f64 {
        self.seed ^= self.seed << 13;
        self.seed ^= self.seed >> 7;
        self.seed ^= self.seed << 17;
        ((self.seed >> 11) as f64 + 1.0) / (1u64 << 53) as f64
    }

    // How many clicks' worth of travel the next avalanche waits for:
    // one on average, at random, as avalanches come.
    fn wait(&mut self) -> f64 {
        -self.uniform().ln()
    }

    // How big the next avalanche is: from one to `BIGGEST`, by the
    // power law.
    fn size(&mut self) -> f64 {
        let u = self.uniform();
        (1.0 - u * (1.0 - BIGGEST.powf(-SPREAD))).powf(-1.0 / SPREAD)
    }

    /// One sample: `x` is the sound that fills the core. Answers with
    /// the grit, before any gain of the plugin's.
    #[inline]
    pub fn next(&mut self, x: f32, rule: &Rule) -> f32 {
        // The sound added up into flux, on the core's own scale.
        self.flux = self.flux * self.leak + x as f64 * rule.scale;
        let was = self.wall;
        self.wall = pinned(was, self.flux * rule.push, rule.pinning);
        let moved = self.wall - was;
        let mut kick = 0.0;
        if moved != 0.0 {
            // How much the magnetisation moves with the walls: all of
            // it where the core is empty, little where it is full.
            let give = iron_slope((self.wall / rule.push) as f32, rule.push as f32, rule.iron);
            self.pressure += moved.abs() * give as f64 * rule.clicks;
            let way = moved.signum();
            let mut fired = 0;
            while self.pressure >= self.due && fired < MOST_A_SAMPLE {
                self.pressure -= self.due;
                self.due = self.wait();
                kick += way * self.size();
                fired += 1;
            }
            // A jump bigger than a sample can fire is let go, not
            // carried: the walls have passed those flaws.
            if fired == MOST_A_SAMPLE {
                self.pressure = 0.0;
            }
            self.fired += fired as u64;
        }
        if rule.gain <= 0.0 {
            return 0.0;
        }
        self.band.next((kick * rule.gain) as f32).band
    }
}

pub struct GritIron {
    rate: f32,
    // The Mix, plain or by band, and what it was last settled to.
    bands: Bands,
    band_start: BandMix,
    output: Smooth,
    gain_in: Smooth,
    matcher: Match,
    rendering: bool,
    // Whether the filters for playing are the soonest there are, as the
    // setting stood when the plugin was last started.
    soon: bool,
    // Whether what a render at Best gets is what is played, as that
    // setting stood then.
    played: bool,
    cores: [Oversampled<Transformer>; 2],
    needs: [Need; 2],
    grits: [Grit; 2],
    follow: Follow,
    waiting: [Delay; 2],
    gritting: [Delay; 2],
    // The grit's loudness lately, for the meter.
    heard_grit: f32,
}

// Each side's grit is seeded apart, so the two crackle apart.
const SEEDS: [u64; 2] = [0x9E37_79B9_7F4A_7C15, 0xD1B5_4A32_D192_ED03];

impl Plugin for GritIron {
    // A transformer's colour and its grit: what it adds is what its
    // core does.
    const CATEGORY: kit::Category = kit::Category::Distortion;
    const INFO: &'static Info = &Info {
        name: "Grit Iron",
        vendor: kit::VENDOR,
        url: "https://github.com/doesdev/daily-audio-plugin",
        description: "A transformer whose core crackles with the swing of the bass",
        version: env!("CARGO_PKG_VERSION"),
        // Fixed for good: hosts save projects by these three.
        clap_id: "dev.doesdev.grit-iron",
        vst3_processor: [0xFA91_A1FC, 0x4CF9_E416, 0xA00F_98BD, 0xE047_21E3],
        vst3_controller: [0x9C7F_684C, 0x02A8_00F4, 0x80C1_F8CF, 0xA05A_F77B],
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
        range(0, "crackle", "Crackle", "Grit", (0.0, 100.0, 50.0), "%")
            .decimals(0)
            .about("How loud the core's crackle is: the clicks of its domain walls breaking free"),
        range(
            1,
            "pinning",
            "Pinning",
            "Grit",
            (0.0, MOST_PINNING as f64, 0.3),
            "",
        )
        .step(0.01)
        .decimals(2)
        .about("How far the flux must come back after it turns before the walls break free"),
        range(2, "grain", "Grain", "Grit", (0.0, 100.0, 40.0), "%")
            .decimals(0)
            .about("Many fine clicks or a few big ones, at the same loudness"),
        range(3, "tone", "Tone", "Grit", (500.0, 12_000.0, 3500.0), "Hz")
            .skew(3.0)
            .decimals(0)
            .about("Where the clicks are heard: low thuds to a fine fizz"),
        toggle(4, "alone", "Grit alone", "Grit", false)
            .about("Hear the crackle alone, without the sound that makes it"),
        kit::mix(5),
        kit::output_level(6),
        // Ids 7 to 9 are the meters'.
        kit::bypass(10),
        kit::level_match(11),
        kit::key(12),
        // The core is driven from the start, so it bends as it
        // crackles.
        Param {
            default: 50.0,
            ..kit::iron_drive(13)
        },
        kit::iron_size(14),
        kit::iron_material(15),
        kit::iron_source(16),
        kit::iron_grip(17),
        kit::iron_top(18),
        kit::iron_ring(19),
        kit::oversampling(20),
        kit::render_quality(21),
        kit::input_level(22),
        kit::level_link(23),
        kit::band_count(24),
        kit::band_border(25, 1),
        kit::band_border(26, 2),
        kit::band_border(27, 3),
        kit::band_border(28, 4),
        kit::band_border(29, 5),
        kit::band_mix(30, 1),
        kit::band_mix(31, 2),
        kit::band_mix(32, 3),
        kit::band_mix(33, 4),
        kit::band_mix(34, 5),
        kit::band_mix(35, 6),
        kit::key_of(36),
        kit::key_from(37),
        kit::key_to(38),
        kit::key_hear(39),
        kit::filters(40),
        kit::play_best(41),
    ];

    // A sidechain: another track's flux can fill the core the grit
    // counts.
    const KEY_IN: u32 = 2;
    const METERS: &'static [Param] = &[
        meter(7, "input", "In"),
        meter(8, "level", "Out"),
        meter(9, "grit", "Grit"),
    ];

    const ASSETS: &'static [Asset] = &[
        ("/main.js", "text/javascript", include_str!("../ui/main.js")),
        ("/style.css", "text/css", include_str!("../ui/style.css")),
        ("/loop.js", "text/javascript", include_str!("../ui/loop.js")),
    ];

    fn new() -> Self {
        let rate = 48_000.0;
        Self {
            rate,
            bands: Bands::new(48_000.0, 0),
            band_start: BandMix::plain(1.0),
            output: Smooth::new(1.0, EASE_MS, rate),
            gain_in: Smooth::new(1.0, EASE_MS, rate),
            matcher: Match::new(rate),
            rendering: false,
            soon: false,
            played: false,
            cores: std::array::from_fn(|_| Oversampled::new(rate, false, Transformer::new(rate))),
            needs: [Need::new(rate); 2],
            grits: std::array::from_fn(|ch| Grit::new(rate, SEEDS[ch])),
            follow: Follow::new(rate),
            waiting: std::array::from_fn(|_| Delay::new(1)),
            gritting: std::array::from_fn(|_| Delay::new(1)),
            heard_grit: 0.0,
        }
    }

    fn rendering(&mut self, on: bool) {
        self.rendering = on;
    }

    fn latency(&self) -> u32 {
        (self.cores[0].delay() + self.bands.delay()) as u32
    }

    // The Mix by band is late by what its bands need, and only as
    // they stood when the plugin was last started.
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
        self.bands = Bands::new(rate, self.band_start.latency_ms());
        self.bands.start(self.band_start);
        self.output = Smooth::new(db_to_gain(at(OUTPUT)), EASE_MS, rate);
        self.gain_in = Smooth::new(db_to_gain(at(GAIN_IN)), EASE_MS, rate);
        self.matcher = Match::new(rate);
        self.cores = std::array::from_fn(|_| {
            Oversampled::new(
                rate,
                Filters::of(self.rendering || self.played, self.soon),
                Transformer::new(rate),
            )
        });
        self.needs = [Need::new(rate); 2];
        self.grits = std::array::from_fn(|ch| Grit::new(rate, SEEDS[ch]));
        self.follow = Follow::new(rate);
        let late = self.cores[0].delay() + 1;
        self.waiting = std::array::from_fn(|_| Delay::new(late));
        self.gritting = std::array::from_fn(|_| Delay::new(late));
        self.heard_grit = 0.0;
    }

    fn reset(&mut self) {
        self.bands.reset();
        self.cores
            .iter_mut()
            .for_each(|c| c.reset(Transformer::reset));
        self.needs.iter_mut().for_each(Need::reset);
        self.grits
            .iter_mut()
            .zip(SEEDS)
            .for_each(|(g, seed)| g.reset(seed));
        self.follow.reset();
        self.waiting.iter_mut().for_each(Delay::reset);
        self.gritting.iter_mut().for_each(Delay::reset);
        self.heard_grit = 0.0;
    }

    fn process(&mut self, block: &mut Block) {
        self.bands
            .tend(BandMix::read(|i| block.value(i), MIX, BANDS));
        let output = db_to_gain(block.value(OUTPUT));
        let gain_in = db_to_gain(block.value(GAIN_IN));
        let matching = block.choice(MATCH) == 1;
        let keyed = block.on(KEY);
        let alone = block.on(ALONE);
        // What fills the counted core is set and left: once a block.
        self.follow.shape(&block.followed_bands());
        self.follow.set(
            block.followed_part(block.choice(KEY_OF)),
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
        let shape = IronShape {
            drive: block.value(IRON_DRIVE) / 100.0,
            size: block.value(IRON_SIZE),
            iron: block.value(IRON_MATERIAL) / 100.0,
            source: block.value(IRON_SOURCE) / 100.0,
            grip: block.value(IRON_GRIP) / 100.0,
            top: block.value(IRON_TOP) / 100.0,
            ring: block.value(IRON_RING) / 100.0,
        };
        self.cores
            .iter_mut()
            .for_each(|core| core.each(|c| c.set(shape)));
        let rule = Rule::new(
            shape,
            block.value(CRACKLE) / 100.0,
            block.value(PINNING),
            block.value(GRAIN) / 100.0,
            self.rate,
        );
        let tone = block.value(TONE);
        self.grits.iter_mut().for_each(|g| g.tone(tone));
        let late = (self.cores[0].delay() + 1) as f32;
        // The grit's loudness falls away over about a third of a
        // second, for the meter.
        let fall = (-1.0 / (0.3 * self.rate)).exp();

        let mut heard = 0.0f32;
        for ch in 0..block.inputs() {
            heard = heard.max(peak(block.input(ch)));
        }
        for i in 0..block.frames() {
            let output = self.output.next(output);
            // What came in, before Input: matching holds the level
            // going out to it.
            let came = self.matcher.came(0, sample(block, 0, i))
                + self.matcher.came(1, sample(block, 1, i));
            let gain_in = self.gain_in.next(gain_in);
            let ins = [sample(block, 0, i) * gain_in, sample(block, 1, i) * gain_in];
            let mut outs = [0.0f32; 2];
            let mut made = 0.0;
            // The core the grit counts is filled by this side's own
            // sound, or with the sidechain on by the routed track's
            // same side, and then none of this sound's own: the part
            // of either that is asked for, between the pitches asked
            // for.
            let filling = match keyed {
                true => self
                    .follow
                    .next(key_sample(block, 0, i), key_sample(block, 1, i)),
                false => self.follow.next(ins[0], ins[1]),
            };
            block.follow(i, filling.raw);
            for ch in 0..2 {
                let x = ins[ch];
                let grit = self.grits[ch].next([filling.left, filling.right][ch], &rule);
                self.heard_grit = (self.heard_grit * fall).max(grit.abs());
                let core = &mut self.cores[ch];
                let rate = match quality.rate {
                    Rate::Fixed(log2) => log2,
                    Rate::Auto => self.needs[ch].next(x, core.inner().reach()),
                };
                let bent = core.next(x, 0.0, rate, |core, x, _| core.next(x));
                // The bend comes out late, so the grit, which is
                // counted from the sound as it comes, and what the
                // bend is mixed with both wait as long.
                let gritting = &mut self.gritting[ch];
                gritting.write(grit);
                let grit = gritting.read(late);
                let waiting = &mut self.waiting[ch];
                waiting.write(x);
                let dry = waiting.read(late);
                let wet = match alone {
                    true => grit,
                    false => bent + grit,
                };
                // The Mix, plain or by band: by band it is late by
                // what the bands need.
                outs[ch] = self.bands.next(ch, dry, wet);
                made += self.matcher.made(ch, outs[ch]);
            }
            // Matched to what came in before the output trim, which is
            // then the person's own to set on top.
            // What it is matched to waits as long as the Mix is late.
            let came = self.bands.wait(0, came);
            let output = output * self.matcher.next(came, made, matching);
            // Hearing what is followed is for setting it by ear: it
            // is played as it is, in place of what was made.
            let outs = match hearing {
                true => [filling.left, filling.right],
                false => [outs[0] * output, outs[1] * output],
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
        block.meter(GRIT, to_fraction(self.heard_grit));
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

kit_vst3::export!(GritIron);
kit_clap::export!(GritIron);
