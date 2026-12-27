//! Lodestone: a transformer whose core remembers the last hit. Each
//! hit of the sound magnetises the core the way the hit's flux swung,
//! and what follows plays through a core that leans that way, with
//! even harmonics turned over when it leans the other. The sound that
//! follows wipes the memory as it plays, the louder the faster, the
//! way a fading tone takes the magnetism out of a tape head. Silence
//! keeps it, so a hard hit colours the next quiet note.

use kit::level::{db_to_gain, peak, to_fraction};
use kit::{Asset, Block, Info, Param, Plugin, Rate, Role, meter, quality, range};
use kit_dsp::{
    BandMix, Bands, Delay, Filters, Follow, Follower, IronShape, Match, Need, Oversampled, Smooth,
    Transformer,
};

// Indexes into PARAMS, for `Block`.
pub const MEMORY: usize = 0;
pub const SENSE: usize = 1;
pub const WIPE: usize = 2;
pub const HOLD: usize = 3;
pub const MIX: usize = 4;
pub const OUTPUT: usize = 5;
pub const BYPASS: usize = 6;
pub const MATCH: usize = 7;
pub const KEY: usize = 8;
pub const IRON_DRIVE: usize = 9;
pub const IRON_SIZE: usize = 10;
pub const IRON_MATERIAL: usize = 11;
pub const IRON_SOURCE: usize = 12;
pub const IRON_GRIP: usize = 13;
pub const IRON_TOP: usize = 14;
pub const IRON_RING: usize = 15;
pub const OVERSAMPLING: usize = 16;
pub const RENDER: usize = 17;
pub const GAIN_IN: usize = 18;
pub const LEVEL_LINK: usize = 19;
pub const BANDS: usize = 20;
pub const KEY_OF: usize = 32;
pub const KEY_FROM: usize = 33;
pub const KEY_TO: usize = 34;
pub const KEY_HEAR: usize = 35;
pub const FILTERS: usize = 36;
pub const PLAYED: usize = 37;
// Indexes into METERS.
pub const INPUT: usize = 0;
pub const LEVEL: usize = 1;
pub const SCAR: usize = 2;

// How fast a moved setting is followed, in ms.
const EASE_MS: f32 = 20.0;

/// The most a hit can lean the core, on the core's own scale: nearly
/// three times as far as Grip at full, where the curve has bent well
/// over on one side and not yet on the other.
pub const MOST_SCAR: f32 = 1.0;

/// How fast a full level sound wipes the memory at Wipe 100%, as a
/// rate a second: about a sixtieth of a second to halve it. A sound
/// a tenth as loud takes ten times as long.
pub const WIPE_RATE: f32 = 40.0;

/// How long after a hit starts its flux is watched for the way it
/// swung, in ms.
pub const STRIKE_MS: f32 = 8.0;

// How quickly the core takes up a new memory, in ms: fast enough to
// sit inside the hit, slow enough to leave no corner in the wave.
const TAKE_MS: f32 = 3.0;

// Quieter than this is not a hit, however sudden: -60 dB.
const FLOOR: f32 = 0.001;

/// What the core keeps when a hit that would leave `hit` lands on a
/// core holding `was`, both on the core's own scale, signed. A harder
/// hit writes over what was there; a softer one the same way leaves
/// it; a softer one the other way pulls it back by as much as it is
/// softer. Which is how a magnet's memory goes: only a bigger swing
/// rewrites it, and a smaller swing the other way takes some away.
pub fn written(was: f32, hit: f32) -> f32 {
    if hit.abs() >= was.abs() {
        hit
    } else if hit * was >= 0.0 {
        was
    } else {
        was + (hit - was) * hit.abs() / was.abs()
    }
}

/// What a hit that swung the core as far as `reach`, either way, on
/// its own scale, leaves at Memory `memory` (0 to 1).
pub fn left_by(reach: f32, memory: f32) -> f32 {
    reach.signum() * reach.abs().tanh() * memory * MOST_SCAR
}

/// What is left of a memory `kept` after `seconds` of a sound whose
/// level is `body` (a gain) at Wipe `wipe` (0 to 1) and Hold `hold`
/// seconds: what the sound wipes and what silence lets go, together.
pub fn wiped_after(kept: f32, seconds: f32, wipe: f32, body: f32, hold: f32) -> f32 {
    kept * (-(wipe * wipe * WIPE_RATE * body + 1.0 / hold) * seconds).exp()
}

/// The scar meter's reading for a lean of `lean`: a half with nothing
/// kept, toward one for a core leaning up and nought for down.
pub fn scar_fraction(lean: f32) -> f32 {
    (0.5 + 0.5 * lean / MOST_SCAR).clamp(0.0, 1.0)
}

/// The lean a scar meter reading stands for: `scar_fraction` undone.
pub fn lean_of(fraction: f32) -> f32 {
    (fraction - 0.5) * 2.0 * MOST_SCAR
}

/// The hit detector and the memory for one side.
#[derive(Clone, Copy)]
pub struct Memory {
    fast: Follower,
    slow: Follower,
    body: Follower,
    // The flux the detector counts, as the core counts its own.
    flux: f32,
    leak: f32,
    armed: bool,
    // Samples left of the hit being watched, how far it has swung,
    // and what the core held when it landed.
    striking: usize,
    reach: f32,
    before: f32,
    // What is kept, and the lean the core has taken up from it.
    pub kept: f32,
    pub lean: f32,
    take: f32,
}

impl Memory {
    pub fn new(rate: f32) -> Self {
        Self {
            fast: Follower::new(0.2, 8.0, rate),
            slow: Follower::new(40.0, 250.0, rate),
            body: Follower::new(5.0, 80.0, rate),
            flux: 0.0,
            leak: (-std::f32::consts::TAU * 1.5 / rate).exp(),
            armed: true,
            striking: 0,
            reach: 0.0,
            before: 0.0,
            kept: 0.0,
            lean: 0.0,
            take: 1.0 - kit_dsp::pole(TAKE_MS, rate),
        }
    }

    pub fn reset(&mut self) {
        let rate_poles = (self.leak, self.take);
        *self = Self {
            leak: rate_poles.0,
            take: rate_poles.1,
            fast: {
                let mut f = self.fast;
                f.reset();
                f
            },
            slow: {
                let mut f = self.slow;
                f.reset();
                f
            },
            body: {
                let mut f = self.body;
                f.reset();
                f
            },
            flux: 0.0,
            armed: true,
            striking: 0,
            reach: 0.0,
            before: 0.0,
            kept: 0.0,
            lean: 0.0,
        };
    }
}

/// How each block sets the memory.
#[derive(Clone, Copy)]
pub struct Rule {
    /// Memory, 0 to 1.
    pub memory: f32,
    /// How far a sound must leap over its own recent level, as a gain.
    pub leap: f32,
    /// What the wipe takes a sample, for a full level sound.
    pub wipe: f32,
    /// What Hold lets go a sample in silence.
    pub fade: f32,
    /// The core's flux scale and push, as the transformer has them.
    pub scale: f32,
    pub push: f32,
    /// Samples a hit is watched for.
    pub strike: usize,
}

impl Memory {
    /// One sample: `hitter` is what the hits are heard in, `body` the
    /// sound passing through the core. Answers with the lean.
    #[inline]
    pub fn next(&mut self, hitter: f32, body: f32, rule: &Rule) -> f32 {
        self.flux = self.flux * self.leak + hitter * rule.scale;
        let fast = self.fast.next(hitter);
        let slow = self.slow.next(hitter);
        let body = self.body.next(body);
        // A hit is the sound leaping well over its own recent level.
        // It is heard again only once it has fallen back by half.
        if self.armed && fast > FLOOR && fast > slow * rule.leap {
            (self.armed, self.striking) = (false, rule.strike);
            (self.reach, self.before) = (0.0, self.kept);
        } else if !self.armed && self.striking == 0 && fast < slow * rule.leap * 0.5 {
            self.armed = true;
        }
        if self.striking > 0 {
            // While the hit lasts, the furthest its flux has swung, and
            // the memory written from that over what was there.
            self.striking -= 1;
            let reach = self.flux * rule.push;
            if reach.abs() > self.reach.abs() {
                self.reach = reach;
            }
            self.kept = written(self.before, left_by(self.reach, rule.memory));
        } else {
            // After it, the sound passing wipes the memory, the louder
            // the faster, and silence lets it go as Hold says.
            self.kept *= (1.0 - rule.wipe * body - rule.fade).max(0.0);
        }
        self.lean += (self.kept - self.lean) * self.take;
        self.lean
    }
}

pub struct Lodestone {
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
    memories: [Memory; 2],
    follow: Follow,
    waiting: [Delay; 2],
}

impl Plugin for Lodestone {
    // A transformer's colour: what it adds is what its core bends.
    const CATEGORY: kit::Category = kit::Category::Distortion;
    const INFO: &'static Info = &Info {
        name: "Lodestone",
        vendor: kit::VENDOR,
        url: "https://github.com/doesdev/daily-audio-plugin",
        description: "A transformer whose core remembers the last hit",
        version: env!("CARGO_PKG_VERSION"),
        // Fixed for good: hosts save projects by these three.
        clap_id: "dev.doesdev.lodestone",
        vst3_processor: [0xDFEF_D173, 0x1091_A9DA, 0xABDC_832F, 0x3C4E_8A6A],
        vst3_controller: [0x3CDC_B25B, 0x67C9_7663, 0x8F3C_71D9, 0xE378_471A],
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
        range(0, "memory", "Memory", "Memory", (0.0, 100.0, 70.0), "%")
            .decimals(0)
            .about("How much of a hit's swing the core keeps after it, leaning the way it swung"),
        range(1, "sense", "Sense", "Memory", (3.0, 24.0, 9.0), "dB")
            .step(0.5)
            .decimals(1)
            .about("How far a sound must leap over its own recent level to count as a hit"),
        range(2, "wipe", "Wipe", "Memory", (0.0, 100.0, 25.0), "%")
            .decimals(0)
            .about(
                "How fast the sound that follows a hit wipes the memory: the louder, the faster",
            ),
        range(3, "hold", "Hold", "Memory", (0.1, 60.0, 8.0), "s")
            .skew(3.0)
            .step(0.1)
            .decimals(1)
            .about("How long the memory lasts through silence"),
        kit::mix(4),
        kit::output_level(5),
        // Ids 6 to 8 are the meters'.
        kit::bypass(9),
        kit::level_match(10),
        kit::key(11),
        // The core is driven from the start: a memory in a core that
        // is never pushed would change nothing heard.
        Param {
            default: 50.0,
            ..kit::iron_drive(12)
        },
        kit::iron_size(13),
        kit::iron_material(14),
        kit::iron_source(15),
        kit::iron_grip(16),
        kit::iron_top(17),
        kit::iron_ring(18),
        kit::oversampling(19),
        kit::render_quality(20),
        kit::input_level(21),
        kit::level_link(22),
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
        kit::key_of(35),
        kit::key_from(36),
        kit::key_to(37),
        kit::key_hear(38),
        kit::filters(39),
        kit::play_best(40),
    ];

    // A sidechain: another track's hits can magnetise the core.
    const KEY_IN: u32 = 2;
    const METERS: &'static [Param] = &[
        meter(6, "input", "In"),
        meter(7, "level", "Out"),
        meter(8, "scar", "Memory").fraction(),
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
            output: Smooth::new(1.0, EASE_MS, rate),
            gain_in: Smooth::new(1.0, EASE_MS, rate),
            matcher: Match::new(rate),
            rendering: false,
            soon: false,
            played: false,
            cores: std::array::from_fn(|_| Oversampled::new(rate, false, Transformer::new(rate))),
            needs: [Need::new(rate); 2],
            memories: [Memory::new(rate); 2],
            follow: Follow::new(rate),
            waiting: std::array::from_fn(|_| Delay::new(1)),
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
        self.memories = [Memory::new(rate); 2];
        self.follow = Follow::new(rate);
        let late = self.cores[0].delay() + 1;
        self.waiting = std::array::from_fn(|_| Delay::new(late));
    }

    fn reset(&mut self) {
        self.bands.reset();
        self.cores
            .iter_mut()
            .for_each(|c| c.reset(Transformer::reset));
        self.needs.iter_mut().for_each(Need::reset);
        self.memories.iter_mut().for_each(Memory::reset);
        self.follow.reset();
        self.waiting.iter_mut().for_each(Delay::reset);
    }

    fn process(&mut self, block: &mut Block) {
        self.bands
            .tend(BandMix::read(|i| block.value(i), MIX, BANDS));
        let output = db_to_gain(block.value(OUTPUT));
        let gain_in = db_to_gain(block.value(GAIN_IN));
        let matching = block.choice(MATCH) == 1;
        let keyed = block.on(KEY);
        // What the hits are heard in is set and left: once a block.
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
        let rule = Rule {
            memory: block.value(MEMORY) / 100.0,
            leap: db_to_gain(block.value(SENSE)),
            wipe: (block.value(WIPE) / 100.0).powi(2) * WIPE_RATE / self.rate,
            fade: 1.0 / (block.value(HOLD) * self.rate),
            scale: std::f32::consts::TAU * shape.size.clamp(20.0, 1000.0) / self.rate,
            push: (shape.drive * kit_dsp::PUSH).max(1.0),
            strike: (STRIKE_MS * 0.001 * self.rate) as usize,
        };
        let late = (self.cores[0].delay() + 1) as f32;

        let mut heard = 0.0f32;
        for ch in 0..block.inputs() {
            heard = heard.max(peak(block.input(ch)));
        }
        for i in 0..block.frames() {
            let output = self.output.next(output);
            // Input is the level of everything that follows. A sidechain
            // is another track's and is left as it comes.
            // What came in, before Input: matching holds the level
            // going out to it.
            let came = self.matcher.came(0, sample(block, 0, i))
                + self.matcher.came(1, sample(block, 1, i));
            let gain_in = self.gain_in.next(gain_in);
            let ins = [sample(block, 0, i) * gain_in, sample(block, 1, i) * gain_in];
            let mut outs = [0.0f32; 2];
            let mut made = 0.0;
            // The hits are this side's own, or with the sidechain on
            // the routed track's same side, and then none of this
            // sound's own: the part of either that is asked for, and
            // between the pitches asked for. Either way this sound
            // wipes.
            let heard = match keyed {
                true => self
                    .follow
                    .next(key_sample(block, 0, i), key_sample(block, 1, i)),
                false => self.follow.next(ins[0], ins[1]),
            };
            block.follow(i, heard.raw);
            for ch in 0..2 {
                let x = ins[ch];
                let hitter = [heard.left, heard.right][ch];
                let lean = self.memories[ch].next(hitter, x, &rule);
                let core = &mut self.cores[ch];
                let rate = match quality.rate {
                    Rate::Fixed(log2) => log2,
                    Rate::Auto => self.needs[ch].next(x, core.inner().reach()),
                };
                let bent = core.next(x, lean, rate, |core, x, lean| core.next_leaning(x, lean));
                // The bend comes out late, so what it is mixed with
                // waits as long.
                let waiting = &mut self.waiting[ch];
                waiting.write(x);
                let dry = waiting.read(late);
                // The Mix, plain or by band: by band it is late by
                // what the bands need.
                outs[ch] = self.bands.next(ch, dry, bent);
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
                true => [heard.left, heard.right],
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
        // The side whose core leans furthest, either way.
        let lean = self
            .memories
            .iter()
            .map(|m| m.lean)
            .fold(0.0f32, |a, b| if b.abs() > a.abs() { b } else { a });
        block.meter(INPUT, to_fraction(heard));
        block.meter(LEVEL, to_fraction(loudest));
        block.meter(SCAR, scar_fraction(lean) as f64);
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

kit_vst3::export!(Lodestone);
kit_clap::export!(Lodestone);
