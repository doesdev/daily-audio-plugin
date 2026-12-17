//! Switchgear: a track's own hits switch a transformer on. Each hit
//! the detector finds offsets the core's flux the way a strike does,
//! by its own strength, and the offset relaxes back over Settle; hits
//! that come before it has relaxed overlap, so a run of them leans the
//! core further than one. While the core leans, the sound playing
//! through it is bent round the lean: even harmonics, and some of the
//! bass given up, swelling after each hit and settling away. With the
//! sidechain on it is another track's hits that switch this one's core.
//!
//! This is the inrush of a transformer played as an effect, where the
//! Inrush instrument plays it per note. The kit's `Transformer` is the
//! iron and `next_leaning` is how a core is leaned from outside; the
//! kit's `Transients` is the detector that finds the hits.

use kit::level::{db_to_gain, peak, to_fraction};
use kit::{Asset, Block, Info, Param, Plugin, Rate, Role, meter, quality, range};
use kit_dsp::{
    BandMix, Bands, Ceiling, Delay, Follow, Follower, IronShape, MOST_LEAN, Match, Need,
    Oversampled, Smooth, Transformer, TransientShape, Transients, pole,
};

// Indexes into PARAMS, for `Block`. The ids skip the meters'.
pub const INRUSH: usize = 0;
pub const SETTLE: usize = 1;
pub const SENSE: usize = 2;
pub const MIX: usize = 3;
pub const OUTPUT: usize = 4;
// Ids 5 to 7 are the meters'.
pub const BYPASS: usize = 5;
pub const MATCH: usize = 6;
pub const KEY: usize = 7;
pub const IRON_DRIVE: usize = 8;
pub const IRON_SIZE: usize = 9;
pub const IRON_MATERIAL: usize = 10;
pub const IRON_SOURCE: usize = 11;
pub const IRON_GRIP: usize = 12;
pub const IRON_TOP: usize = 13;
pub const IRON_RING: usize = 14;
pub const OVERSAMPLING: usize = 15;
pub const RENDER: usize = 16;
pub const GAIN_IN: usize = 17;
pub const LEVEL_LINK: usize = 18;
pub const BANDS: usize = 19;
pub const KEY_OF: usize = 31;
pub const KEY_FROM: usize = 32;
pub const KEY_TO: usize = 33;
pub const KEY_HEAR: usize = 34;
// Indexes into METERS.
pub const INPUT: usize = 0;
pub const LEVEL: usize = 1;
pub const INRUSH_METER: usize = 2;

// How fast a moved setting is followed, in ms.
const EASE_MS: f32 = 20.0;

// How the level of what is followed is read, in ms: up in this many
// and down in these. The up is quick, so the level is the strike's
// size and not the wave's ripple; the down is slow, so a run of hits
// reads as the level it is played at and not as a series of starts.
const LEVEL_UP_MS: f32 = 1.0;
const LEVEL_DOWN_MS: f32 = 60.0;

// How long a strike's rise takes to be weighed against the level, in
// ms. The detector finds a strike at its attack, where the sound is
// still coming up; the rise waits this long for the level to come up
// to the strike's size, and is weighed against the level as it does.
const WEIGH_MS: f32 = 3.0;

// How far the ceiling looks ahead, in ms. It is a bound, not a sound:
// however far the input and output are pushed it holds the peak at
// full scale, and this is how far ahead it reads to do so. Short, so
// the bound costs as little latency as a bound can.
const CEILING_LOOK_MS: f32 = 1.0;

/// How far one strike at Inrush 100% leans the core at its most, on
/// the core's own scale: two thirds of the furthest a core can be
/// leaned from outside, so a single hit alone leans well but a run of
/// them can still lean further.
pub const MOST_PUSH: f32 = 1.0;

/// What is left of a lean after `seconds` at `rate`: a thousandth of
/// itself over Settle, so Settle is how long the inrush is heard. The
/// share left one sample after it is `relaxed(1.0, seconds, rate)`.
pub fn relaxed(lean: f64, seconds: f64, rate: f32) -> f64 {
    let per_sample = (-1000.0f64.ln() / (seconds.max(1e-3) * rate as f64)).exp();
    lean * per_sample
}

/// What a meter reading of `lean` stands for: nought with the core
/// upright, toward one as the inrush leans it the furthest it leans.
pub fn inrush_fraction(lean: f32) -> f64 {
    (lean / MOST_LEAN).clamp(0.0, 1.0) as f64
}

// The share of what has risen that is weighed against the level each
// sample, at `rate`: the one-pole share that covers 63% of WEIGH_MS,
// so a rise is all weighed in about three times that long.
fn weighed(rate: f32) -> f64 {
    1.0 - f64::from(pole(WEIGH_MS, rate))
}

pub struct Switchgear {
    rate: f32,
    rendering: bool,
    render_best: bool,
    // The Mix, plain or by band, and what it was last settled to.
    bands: Bands,
    band_start: BandMix,
    cores: [Oversampled<Transformer>; 2],
    needs: [Need; 2],
    // The detector that finds the hits, and what the lean is now and
    // was at the last sample, in doubles.
    detector: Transients,
    // How loud what is followed is right now, so a strike's strength
    // is its size and not only its shape.
    level: Follower,
    // What has risen but is not yet weighed: a strike is found at its
    // attack, where the sound is still coming up, so its rise waits
    // here for the level to come up to meet it.
    pending: f64,
    // How much of what has risen is weighed each sample: the one-pole
    // share that covers 63% of WEIGH_MS.
    weigh: f64,
    lean: f64,
    was: f32,
    follow: Follow,
    output: Smooth,
    gain_in: Smooth,
    matcher: Match,
    // The sound as it came, waiting as long as the oversampler is
    // late, for the Mix and for Match.
    waiting: [Delay; 2],
    // The ceiling the sound never passes, however far the input and
    // output levels are pushed: the kit's lookahead limiter, set to
    // full scale and held by the sample. Held by the sample and not by
    // true peak, because this is a bound and not a sound: it gives the
    // sound back to the sample, so at no mix what was given is what
    // comes back, and it is 3 ms late and not 7.7.
    ceiling: Ceiling,
}

impl Plugin for Switchgear {
    // Where a host files it.
    const CATEGORY: kit::Category = kit::Category::Distortion;
    const INFO: &'static Info = &Info {
        name: "Switchgear",
        vendor: kit::VENDOR,
        url: "https://github.com/doesdev/daily-audio-plugin",
        description: "A track's own hits switch a transformer on",
        version: env!("CARGO_PKG_VERSION"),
        // Fixed for good: hosts save projects by these three.
        clap_id: "dev.doesdev.switchgear",
        vst3_processor: [0x60A3_A4AF, 0xCF58_7A9A, 0x2DEE_FB03, 0x2D93_1C6A],
        vst3_controller: [0x1D18_D079, 0x48F1_FBE7, 0x56AB_B4BA, 0x3E63_A46A],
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
        range(0, "inrush", "Inrush", "Inrush", (0.0, 100.0, 70.0), "%")
            .decimals(0)
            .about("How far each hit leans the core: the further, the more weight each hit adds and the longer it takes to settle")
        ,
        range(1, "settle", "Settle", "Inrush", (20.0, 4000.0, 400.0), "ms")
            .skew(2.5)
            .step(1.0)
            .decimals(0)
            .about("How long a hit's lean takes to relax away: how long the weight swells after each hit and settles")
        ,
        range(2, "sense", "Sense", "Inrush", (0.0, 100.0, 50.0), "%")
            .decimals(0)
            .about("How easily a hit is found: the more, the softer a strike still switches the core")
        ,
        kit::mix(3),
        kit::output_level(4),
        // Ids 5 to 7 are the meters'.
        kit::bypass(8),
        kit::level_match(9),
        kit::key(10),
        // The core is driven from the start: a lean in a core that is
        // never pushed would change nothing heard.
        Param {
            default: 50.0,
            ..kit::iron_drive(11)
        },
        kit::iron_size(12),
        kit::iron_material(13),
        kit::iron_source(14),
        kit::iron_grip(15),
        kit::iron_top(16),
        kit::iron_ring(17),
        kit::oversampling(18),
        kit::render_quality(19),
        kit::input_level(20),
        kit::level_link(21),
        kit::band_count(22),
        kit::band_border(23, 1),
        kit::band_border(24, 2),
        kit::band_border(25, 3),
        kit::band_border(26, 4),
        kit::band_border(27, 5),
        kit::band_mix(28, 1),
        kit::band_mix(29, 2),
        kit::band_mix(30, 3),
        kit::band_mix(31, 4),
        kit::band_mix(32, 5),
        kit::band_mix(33, 6),
        kit::key_of(34),
        kit::key_from(35),
        kit::key_to(36),
        kit::key_hear(37),
    ];

    // A sidechain: another track's hits can switch this core.
    const KEY_IN: u32 = 2;
    const METERS: &'static [Param] = &[
        meter(5, "input", "In"),
        meter(6, "level", "Out"),
        meter(7, "lean", "Inrush").fraction(),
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
            rendering: false,
            render_best: true,
            bands: Bands::new(48_000.0, 0),
            band_start: BandMix::plain(1.0),
            cores: std::array::from_fn(|_| Oversampled::new(rate, false, Transformer::new(rate))),
            needs: [Need::new(rate); 2],
            detector: Transients::new(rate),
            level: Follower::new(LEVEL_UP_MS, LEVEL_DOWN_MS, rate),
            pending: 0.0,
            weigh: weighed(rate),
            lean: 0.0,
            was: 0.0,
            follow: Follow::new(rate),
            output: Smooth::new(1.0, EASE_MS, rate),
            gain_in: Smooth::new(1.0, EASE_MS, rate),
            matcher: Match::new(rate),
            waiting: std::array::from_fn(|_| Delay::new(1)),
            ceiling: Ceiling::new(rate, CEILING_LOOK_MS, false),
        }
    }

    fn rendering(&mut self, on: bool) {
        self.rendering = on;
    }

    // The Mix by band is late by what its bands need, and only as
    // they stood when the plugin was last started. The steeper filters
    // are later, so where When rendering stands decides how late a
    // render is.
    fn settle(&mut self, settings: &[f64]) {
        let at = |i: usize| Self::PARAMS[i].plain(settings[i]) as f32;
        self.band_start = BandMix::read(at, MIX, BANDS);
        let render = Self::PARAMS[RENDER].plain(settings[RENDER]);
        self.render_best = render.round() as usize == 0;
    }

    // What the settings ask for: what the bands are late by, and
    // whether a render takes the steeper filters.
    fn latency_key(settings: &[f64]) -> u32 {
        let at = |i: usize| Self::PARAMS[i].plain(settings[i]) as f32;
        let bands = BandMix::read(at, MIX, BANDS).latency_ms();
        let render = Self::PARAMS[RENDER].plain(settings[RENDER]);
        bands * 2 + (render.round() as usize == 0) as u32
    }

    fn prepare(&mut self, rate: f32, _max_block: usize) {
        let at = |index: usize| Self::PARAMS[index].default as f32;
        self.rate = rate;
        self.bands = Bands::new(rate, self.band_start.latency_ms());
        self.bands.start(self.band_start);
        let steep = self.rendering && self.render_best;
        self.cores = std::array::from_fn(|_| Oversampled::new(rate, steep, Transformer::new(rate)));
        self.needs = [Need::new(rate); 2];
        self.detector = Transients::new(rate);
        self.level = Follower::new(LEVEL_UP_MS, LEVEL_DOWN_MS, rate);
        self.pending = 0.0;
        self.weigh = weighed(rate);
        (self.lean, self.was) = (0.0, 0.0);
        self.follow = Follow::new(rate);
        // The sound waits as long as the oversampler is late, so what
        // the bend is mixed with and matched to is as late as it.
        let late = self.cores[0].delay();
        self.waiting = std::array::from_fn(|_| Delay::new(late + 1));
        self.output = Smooth::new(db_to_gain(at(OUTPUT)), EASE_MS, rate);
        self.gain_in = Smooth::new(db_to_gain(at(GAIN_IN)), EASE_MS, rate);
        self.matcher = Match::new(rate);
        self.ceiling = Ceiling::new(rate, CEILING_LOOK_MS, false);
    }

    fn latency(&self) -> u32 {
        (self.cores[0].delay() + self.bands.delay() + self.ceiling.delay()) as u32
    }

    fn reset(&mut self) {
        self.bands.reset();
        self.cores
            .iter_mut()
            .for_each(|c| c.reset(Transformer::reset));
        self.needs.iter_mut().for_each(Need::reset);
        self.detector.reset();
        self.level.reset();
        self.pending = 0.0;
        (self.lean, self.was) = (0.0, 0.0);
        self.follow.reset();
        self.waiting.iter_mut().for_each(Delay::reset);
        self.ceiling.reset();
    }

    fn process(&mut self, block: &mut Block) {
        self.bands
            .tend(BandMix::read(|i| block.value(i), MIX, BANDS));
        let output = db_to_gain(block.value(OUTPUT));
        let gain_in = db_to_gain(block.value(GAIN_IN));
        let matching = block.choice(MATCH) == 1;
        let keyed = block.on(KEY);
        // What the hits are heard in is set and left: once a block.
        self.follow.set(
            block.choice(KEY_OF),
            block.value(KEY_FROM),
            block.value(KEY_TO),
        );
        let hearing = block.on(KEY_HEAR);
        let quality = quality(
            block.choice(OVERSAMPLING),
            block.choice(RENDER),
            self.rendering,
        );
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
        // The detector listens for strikes as Sense says, and the lean
        // relaxes over Settle, a share of itself a sample.
        self.detector.set(&TransientShape {
            sensitivity: block.value(SENSE) / 100.0,
            ..TransientShape::default()
        });
        let relax = relaxed(1.0, block.value(SETTLE) as f64 / 1000.0, self.rate);
        let push = block.value(INRUSH) / 100.0 * MOST_PUSH;
        // The bend comes out as long as the oversampler is late, so
        // what it is mixed with waits as long.
        let late = self.cores[0].delay() as f32 + 1.0;

        let mut heard = 0.0f32;
        for ch in 0..block.inputs() {
            heard = heard.max(peak(block.input(ch)));
        }
        for i in 0..block.frames() {
            let (output, gain_in) = (self.output.next(output), self.gain_in.next(gain_in));
            let ins = [sample(block, 0, i) * gain_in, sample(block, 1, i) * gain_in];
            // The hits are this sound's own, or with the sidechain on
            // the routed track's: the part of either that is asked
            // for, between the pitches asked for.
            let followed = match keyed {
                true => self
                    .follow
                    .next(key_sample(block, 0, i), key_sample(block, 1, i)),
                false => self.follow.next(ins[0], ins[1]),
            };
            block.follow(i, followed.raw);
            // What the detector finds striking now, and how much it
            // rose since the last sample: the strike's own strength.
            let most = self.detector.next(followed.left, followed.right).most;
            let rise = (most - self.was).max(0.0);
            self.was = most;
            // The detector's reading is the same at any level, and a
            // strike is found at its attack, where the sound is still
            // coming up. So the rise waits to be weighed: each sample
            // weighs a share of what has risen against how loud what
            // is followed is right now, and the level comes up to the
            // strike's size over the next few milliseconds. A quiet
            // strike leans the core little, a loud one leans it far.
            self.pending += rise as f64;
            let weighed = self.pending * self.weigh;
            self.pending -= weighed;
            let level = self
                .level
                .next(followed.left.abs().max(followed.right.abs()));
            // The strike offsets the core by its weighed strength; the
            // offset relaxes over Settle, and strikes that come before
            // it has relaxed overlap. The lean is one way: a strike
            // only ever leans the core further over, never back.
            self.lean = ((self.lean + weighed * level as f64 * push as f64) * relax)
                .clamp(0.0, MOST_LEAN as f64);
            let lean = self.lean as f32;

            let mut outs = [0.0f32; 2];
            let (mut came, mut made) = (0.0, 0.0);
            for ch in 0..2 {
                let x = ins[ch];
                let core = &mut self.cores[ch];
                let rate = match quality.rate {
                    Rate::Fixed(log2) => log2,
                    Rate::Auto => self.needs[ch].next(x, core.inner().reach()),
                };
                let bent = core.next(x, lean, rate, |core, x, lean| core.next_leaning(x, lean));
                // What the bend is mixed with waits as long as it is
                // late.
                let waiting = &mut self.waiting[ch];
                waiting.write(x);
                let dry = waiting.read(late);
                // The Mix, plain or by band: by band it is late by
                // what the bands need.
                outs[ch] = self.bands.next(ch, dry, bent);
                // Matched to the sound as it came, before it was
                // pushed in.
                let unpushed = dry / gain_in.max(1e-6);
                came += unpushed * unpushed;
                made += outs[ch] * outs[ch];
            }
            // Matched to what came in before the output trim, which is
            // then the person's own to set on top.
            // What it is matched to waits as long as the Mix is late.
            let came = self.bands.wait(0, came);
            let match_gain = self.matcher.next(came, made, matching);
            let output = output * match_gain;
            // The ceiling is the effect's bound, not the monitor's.
            // However far the input and output levels are pushed it
            // holds the peak at full scale, and it is the last word on
            // what the effect made. It is fed what the effect made
            // whether that is heard or not, so its state is always in
            // line and it is ready the moment the effect is.
            let (left, right) = self.ceiling.next(outs[0] * output, outs[1] * output);
            // Hearing what is followed is for setting it by ear: it
            // is played as it is, in place of what was made. It goes
            // round the ceiling, which is the effect's bound, so what
            // is followed is what is played, sample for sample.
            let (left, right) = if hearing {
                (followed.left, followed.right)
            } else {
                (left, right)
            };
            for (ch, value) in [left, right].iter().enumerate().take(block.outputs()) {
                block.output(ch)[i] = *value;
            }
        }
        let mut loudest = 0.0f32;
        for ch in 0..block.outputs() {
            loudest = loudest.max(peak(block.output(ch)));
        }
        block.meter(INPUT, to_fraction(heard));
        block.meter(LEVEL, to_fraction(loudest));
        block.meter(INRUSH_METER, inrush_fraction(self.lean as f32));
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

kit_vst3::export!(Switchgear);
kit_clap::export!(Switchgear);
