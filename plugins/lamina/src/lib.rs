//! Lamina: a transformer whose iron sings. Iron stretches a little as
//! it is magnetised, either way, and shrinks back as the flux falls
//! away (magnetostriction), which is why a mains transformer hums at
//! twice the mains. Here the music plays it: the core's stretch, the
//! square of how far the flux has magnetised it, moves a stack of
//! plates with a ring of its own, and plates that are loose strike
//! their neighbours. The bass makes nearly all of it, at twice its
//! pitch, and only once it fills the core.

use kit::level::{db_to_gain, peak, to_fraction};
use kit::{Asset, Block, Info, Param, Plugin, Rate, Role, meter, quality, range, toggle};
use kit_dsp::{
    BandMix, Bands, Bend, Delay, Filters, Follow, IronShape, Match, Need, Oversampled, Smooth,
    Transformer, iron_curve,
};

// Indexes into PARAMS, for `Block`.
pub const SING: usize = 0;
pub const STACK: usize = 1;
pub const DECAY: usize = 2;
pub const LOOSE: usize = 3;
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
pub const HUM: usize = 2;
pub const STRETCH: usize = 3;
pub const STRUCK: usize = 4;

// How fast a moved setting is followed, in ms.
const EASE_MS: f32 = 20.0;

/// How loud the iron's voice is at Sing 100%, for a stretch of one
/// (a core swung from empty to full).
pub const LOUDEST: f64 = 0.5;

/// The plates strike something as stiff as this many times their own
/// spring, which puts the strike's ring about fourteen times over
/// Stack.
pub const CONTACT: f64 = 200.0;

/// How much of a blow the strike takes in: little, so a plate that
/// strikes bounces back off and strikes again, which is the buzz.
const BOUNCE: f64 = 0.1;

/// How firmly a loose plate is held to the stack, against the stack's
/// own spring: weakly, so it can be thrown.
const PLATE_HOLD: f64 = 0.1;

/// How much of what is heard the loose plates are, against the stack.
const LOOSE_SHARE: f64 = 0.3;

/// The highest Stack, against the rate: a ring nearer half the rate
/// than this is not one the sums can follow.
const STACK_OF_RATE: f64 = 0.4;

/// How far a loose plate may travel before it strikes, at Loose
/// `loose`, 0 to 1, on the stretch's own scale (where a core swung
/// from empty to full stretches one): tight at nought, with no plate
/// loose, and then from a fiftieth of the widest stretch, where the
/// plates touch and buzz softly on almost anything, to a half, where
/// only a hard swing throws them that far and they strike hard.
pub fn gap(loose: f32) -> Option<f64> {
    match loose {
        l if l <= 0.0 => None,
        l => {
            let open = l.min(1.0) as f64;
            Some(0.02 + 0.48 * open * open)
        }
    }
}

/// How far the core is stretched with flux `flux` (on the core's own
/// scale, where a full level note at its Size swings it one either
/// way) driven by `push` through a core of `iron`: the square of its
/// magnetisation, from nought empty to one full. It has no sign: a
/// core stretches whichever way it is magnetised.
pub fn strain(flux: f64, push: f32, iron: f32) -> f64 {
    let push = push.max(1.0);
    let m = iron_curve(flux as f32, push, iron) as f64 * push as f64;
    (m * m).min(1.0)
}

/// How a block sets the iron's voice.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Voice {
    /// The core's Size in hertz, its push (Drive times `PUSH`, at
    /// least one) and its Iron, 0 to 1.
    pub size: f32,
    pub push: f32,
    pub iron: f32,
    /// Sing, 0 to 1.
    pub sing: f32,
    /// The stack's own ring, in hertz, and how long it takes to fall
    /// 60 dB, in seconds.
    pub stack: f32,
    pub decay: f32,
    /// Loose, 0 to 1.
    pub loose: f32,
}

impl Voice {
    pub fn new(shape: IronShape, sing: f32, stack: f32, decay: f32, loose: f32) -> Self {
        Self {
            size: shape.size.clamp(20.0, 1000.0),
            push: (shape.drive * kit_dsp::PUSH).max(1.0),
            iron: shape.iron,
            sing: sing.clamp(0.0, 1.0),
            stack: stack.max(1.0),
            decay: decay.max(0.001),
            loose: loose.clamp(0.0, 1.0),
        }
    }
}

impl Default for Voice {
    fn default() -> Self {
        Self::new(IronShape::default(), 0.5, 600.0, 0.15, 0.3)
    }
}

/// The iron's voice for one side: the flux it counts, the stretch,
/// and the stack of plates the stretch moves. Everything it keeps
/// between samples is a double: the plates move by very little.
#[derive(Clone, Copy)]
pub struct Hum {
    voice: Voice,
    rate: f32,
    flux: f64,
    leak: f64,
    scale: f64,
    // The stretch's own resting point, which the plates move about.
    rest: f64,
    rest_pole: f64,
    // The plates: where they are and how fast they move.
    at: f64,
    speed: f64,
    // A loose plate: where it is against the stack, and how fast.
    plate: f64,
    plate_speed: f64,
    spring: f64,
    damping: f64,
    gap: Option<f64>,
    steps: usize,
    dt: f64,
    gain: f64,
    // What it last stretched, how far the plates went and whether they
    // struck, for the meters.
    pub stretched: f64,
    pub struck: bool,
    pub heard: f32,
}

impl Hum {
    pub fn new(rate: f32) -> Self {
        let mut hum = Self {
            voice: Voice::default(),
            rate,
            flux: 0.0,
            leak: 0.0,
            scale: 0.0,
            rest: 0.0,
            rest_pole: 0.0,
            at: 0.0,
            speed: 0.0,
            plate: 0.0,
            plate_speed: 0.0,
            spring: 0.0,
            damping: 0.0,
            gap: None,
            steps: 1,
            dt: 0.0,
            gain: 0.0,
            stretched: 0.0,
            struck: false,
            heard: 0.0,
        };
        hum.set(Voice::default());
        hum
    }

    pub fn reset(&mut self) {
        (self.flux, self.rest, self.at, self.speed) = (0.0, 0.0, 0.0, 0.0);
        (self.plate, self.plate_speed) = (0.0, 0.0);
        (self.stretched, self.struck, self.heard) = (0.0, false, 0.0);
    }

    pub fn set(&mut self, voice: Voice) {
        self.voice = voice;
        let rate = self.rate as f64;
        let tau = std::f64::consts::TAU;
        // The same count of flux as the core's: a full level sound at
        // Size is a flux of one, and it leaks away below 1.5 Hz.
        self.leak = (-tau * 1.5 / rate).exp();
        self.scale = tau * voice.size as f64 / rate;
        self.rest_pole = (-tau * 4.0 / rate).exp();
        let w = tau * (voice.stack as f64).min(rate * STACK_OF_RATE);
        self.spring = w * w;
        // Falls 60 dB over Decay: a thousandth in amplitude.
        self.damping = 2.0 * 1000f64.ln() / voice.decay as f64;
        self.gap = gap(voice.loose);
        // The strike is the stiffest thing in it, so it sets how many
        // steps a sample takes for the sums to hold.
        let stiffest = w * (CONTACT + 1.0).sqrt();
        self.steps = ((stiffest / rate / 0.5).ceil() as usize).clamp(1, 64);
        self.dt = 1.0 / (rate * self.steps as f64);
        self.gain = LOUDEST * (voice.sing as f64).powi(2);
    }

    /// One sample: `fill` is the sound that fills the core. Answers
    /// with the iron's voice, before any gain of the plugin's.
    #[inline]
    pub fn next(&mut self, fill: f32) -> f32 {
        let voice = self.voice;
        // The sound added up into flux, and how far that stretches the
        // core: the square of its magnetisation, whichever way.
        self.flux = self.flux * self.leak + fill as f64 * self.scale;
        let stretch = strain(self.flux, voice.push, voice.iron);
        // The plates move about where the stretch has lately rested,
        // so a stretch that stands still is not heard.
        self.rest = self.rest * self.rest_pole + stretch * (1.0 - self.rest_pole);
        let pull = stretch - self.rest;
        let mut struck = false;
        // How hard the plates meet their neighbours, summed over the
        // sample's steps: what a strike is heard by.
        let mut blows = 0.0;
        for _ in 0..self.steps {
            // The stack, clamped: a spring with a ring of its own,
            // pulled by the stretch.
            let thrown = self.spring * (pull - self.at) - self.damping * self.speed;
            self.speed += thrown * self.dt;
            self.at += self.speed * self.dt;
            // A loose plate rides the stack on a weak hold of its own,
            // so the stack's swing throws it about inside its gap, and
            // past the gap it meets its neighbour: a far stiffer
            // spring, which takes in a little of each blow.
            if let Some(gap) = self.gap {
                let hold = self.spring * PLATE_HOLD;
                let mut push = -thrown - hold * self.plate - self.damping * 2.0 * self.plate_speed;
                let over = self.plate.abs() - gap;
                if over > 0.0 {
                    let stiff = self.spring * CONTACT;
                    let blow = stiff * over * self.plate.signum()
                        + BOUNCE * stiff.sqrt() * self.plate_speed;
                    push -= blow;
                    blows += blow;
                    struck = true;
                }
                self.plate_speed += push * self.dt;
                self.plate += self.plate_speed * self.dt;
            }
        }
        // A strike is heard as the blow itself, on the stretch's scale:
        // the force against the stack's own spring.
        let loose = blows / (self.steps as f64 * self.spring) * LOOSE_SHARE;
        (self.stretched, self.struck) = (stretch, struck);
        self.heard = ((self.at + loose) * self.gain) as f32;
        self.heard
    }
}

impl Bend for Hum {
    fn retune(&mut self, rate: f32) {
        // The flux and the plates are in the same units at any rate,
        // so they carry over as they are.
        self.rate = rate;
        self.set(self.voice);
    }
}

/// The core and its voice, which bend together at the oversampled
/// rate: the plates' strikes make harmonics as surely as the core
/// does.
#[derive(Clone, Copy)]
pub struct Iron {
    pub core: Transformer,
    pub hum: Hum,
    pub alone: bool,
}

impl Iron {
    pub fn new(rate: f32) -> Self {
        Self {
            core: Transformer::new(rate),
            hum: Hum::new(rate),
            alone: false,
        }
    }

    pub fn reset(&mut self) {
        self.core.reset();
        self.hum.reset();
    }

    #[inline]
    fn next(&mut self, x: f32, fill: f32) -> f32 {
        let bent = self.core.next(x);
        let hum = self.hum.next(fill);
        match self.alone {
            true => hum,
            false => bent + hum,
        }
    }
}

impl Bend for Iron {
    fn retune(&mut self, rate: f32) {
        self.core.retune(rate);
        self.hum.retune(rate);
    }
}

pub struct Lamina {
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
    irons: Box<[Oversampled<Iron>; 2]>,
    needs: [Need; 2],
    follow: Follow,
    waiting: [Delay; 2],
    // The voice's loudness, stretch and strikes lately, for the meters.
    heard_hum: f32,
    heard_stretch: f32,
    heard_struck: f32,
}

impl Plugin for Lamina {
    // A transformer's colour and its voice: what it adds is what its
    // core does.
    const CATEGORY: kit::Category = kit::Category::Distortion;
    const INFO: &'static Info = &Info {
        name: "Lamina",
        vendor: kit::VENDOR,
        url: "https://github.com/doesdev/daily-audio-plugin",
        description: "A transformer whose iron sings at twice the bass, and rattles",
        version: env!("CARGO_PKG_VERSION"),
        // Fixed for good: hosts save projects by these three.
        clap_id: "dev.doesdev.lamina",
        vst3_processor: [0x322F_2A65, 0x063C_E0E0, 0x7DCC_6323, 0xDE8B_2370],
        vst3_controller: [0x81E4_7143, 0x8529_6DEC, 0xD5B3_A83C, 0x7DC1_4464],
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
        range(0, "sing", "Sing", "Iron", (0.0, 100.0, 50.0), "%")
            .decimals(0)
            .about("How loud the iron's own voice is: the core stretching as the bass fills it"),
        range(1, "stack", "Stack", "Iron", (100.0, 3000.0, 600.0), "Hz")
            .skew(2.5)
            .decimals(0)
            .about(
                "The pitch the stack of plates rings at: the hum's harmonic nearest it rings out",
            ),
        range(
            2,
            "stack_decay",
            "Decay",
            "Iron",
            (10.0, 1000.0, 120.0),
            "ms",
        )
        .skew(2.5)
        .decimals(0)
        .about("How long the plates ring on once struck, to fall 60 dB"),
        range(3, "loose", "Loose", "Iron", (0.0, 100.0, 30.0), "%")
            .decimals(0)
            .about("How loose the plates are: the gap they cross before they rattle on each other"),
        toggle(4, "alone", "Iron alone", "Iron", false)
            .about("Hear the iron's voice alone, without the sound that plays it"),
        kit::mix(5),
        kit::output_level(6),
        // Ids 7 to 9 are the meters', and 40 and 41.
        kit::bypass(10),
        kit::level_match(11),
        kit::key(12),
        // The core is driven from the start, so it is full enough to
        // sing on a bass at its own level.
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
        kit::filters(42),
        kit::play_best(43),
    ];

    // A sidechain: another track's flux can play the iron.
    const KEY_IN: u32 = 2;
    const METERS: &'static [Param] = &[
        meter(7, "input", "In"),
        meter(8, "level", "Out"),
        meter(9, "hum", "Hum"),
        meter(40, "stretch", "Stretch").fraction(),
        meter(41, "struck", "Struck").fraction(),
    ];

    const ASSETS: &'static [Asset] = &[
        ("/main.js", "text/javascript", include_str!("../ui/main.js")),
        ("/style.css", "text/css", include_str!("../ui/style.css")),
        ("/iron.js", "text/javascript", include_str!("../ui/iron.js")),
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
            irons: Box::new(std::array::from_fn(|_| {
                Oversampled::new(rate, false, Iron::new(rate))
            })),
            needs: [Need::new(rate); 2],
            follow: Follow::new(rate),
            waiting: std::array::from_fn(|_| Delay::new(1)),
            heard_hum: 0.0,
            heard_stretch: 0.0,
            heard_struck: 0.0,
        }
    }

    fn rendering(&mut self, on: bool) {
        self.rendering = on;
    }

    fn latency(&self) -> u32 {
        (self.irons[0].delay() + self.bands.delay()) as u32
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
        let filters = Filters::of(self.rendering || self.played, self.soon);
        *self.irons = std::array::from_fn(|_| Oversampled::new(rate, filters, Iron::new(rate)));
        self.needs = [Need::new(rate); 2];
        self.follow = Follow::new(rate);
        let late = self.irons[0].delay() + 1;
        self.waiting = std::array::from_fn(|_| Delay::new(late));
        (self.heard_hum, self.heard_stretch, self.heard_struck) = (0.0, 0.0, 0.0);
    }

    fn reset(&mut self) {
        self.bands.reset();
        self.irons.iter_mut().for_each(|c| c.reset(Iron::reset));
        self.needs.iter_mut().for_each(Need::reset);
        self.follow.reset();
        self.waiting.iter_mut().for_each(Delay::reset);
        (self.heard_hum, self.heard_stretch, self.heard_struck) = (0.0, 0.0, 0.0);
    }

    fn process(&mut self, block: &mut Block) {
        self.bands
            .tend(BandMix::read(|i| block.value(i), MIX, BANDS));
        let output = db_to_gain(block.value(OUTPUT));
        let gain_in = db_to_gain(block.value(GAIN_IN));
        let matching = block.choice(MATCH) == 1;
        let keyed = block.on(KEY);
        let alone = block.on(ALONE);
        // What plays the iron is set and left: once a block.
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
        let voice = Voice::new(
            shape,
            block.value(SING) / 100.0,
            block.value(STACK),
            block.value(DECAY) / 1000.0,
            block.value(LOOSE) / 100.0,
        );
        self.irons.iter_mut().for_each(|iron| {
            iron.each(|i| {
                i.core.set(shape);
                if i.hum.voice != voice {
                    i.hum.set(voice);
                }
                i.alone = alone;
            })
        });
        let late = (self.irons[0].delay() + 1) as f32;
        // The meters fall away over about a third of a second.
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
            // The iron is played by this side's own sound, or with the
            // sidechain on by the routed track's same side, and then
            // none of this sound's own: the part of either that is
            // asked for, between the pitches asked for.
            let filling = match keyed {
                true => self
                    .follow
                    .next(key_sample(block, 0, i), key_sample(block, 1, i)),
                false => self.follow.next(ins[0], ins[1]),
            };
            block.follow(i, filling.raw);
            let fills = [filling.left, filling.right];
            for ch in 0..2 {
                let x = ins[ch];
                let iron = &mut self.irons[ch];
                let rate = match quality.rate {
                    Rate::Fixed(log2) => log2,
                    Rate::Auto => self.needs[ch].next(x, iron.inner().core.reach()),
                };
                // The fill arrives at the high rate beside the sound,
                // as late as the sound is by then.
                let wet = iron.next(x, fills[ch], rate, |iron, x, fill| iron.next(x, fill));
                let hum = &iron.inner().hum;
                self.heard_hum = (self.heard_hum * fall).max(hum.heard.abs());
                self.heard_stretch = (self.heard_stretch * fall).max(hum.stretched as f32);
                let struck = if hum.struck { 1.0 } else { 0.0 };
                self.heard_struck = (self.heard_struck * fall).max(struck);
                // The bend comes out late, so what it is mixed with
                // waits as long.
                let waiting = &mut self.waiting[ch];
                waiting.write(x);
                let dry = waiting.read(late);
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
                true => fills,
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
        block.meter(HUM, to_fraction(self.heard_hum));
        block.meter(STRETCH, self.heard_stretch.clamp(0.0, 1.0) as f64);
        block.meter(STRUCK, self.heard_struck.clamp(0.0, 1.0) as f64);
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

kit_vst3::export!(Lamina);
kit_clap::export!(Lamina);
