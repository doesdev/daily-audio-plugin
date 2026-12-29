//! Ballast: three bands of an equaliser made by coils on one core,
//! with one more winding on it that a key is sent through. The key
//! is never heard here. It only fills the iron, so for as long as it
//! sounds every band that is on moves up and widens, leaving less of
//! it where it was set, and comes back when the key stops. Where a
//! ducker turns a track down, this moves bands of it out of the way.
//!
//! The key is the track routed to the sidechain, or with none the
//! sound itself between the pitches the Sidechain sheet sets.
//!
//! The sound is the kit's (`kit_dsp::Coils`, `kit_dsp::Winding`,
//! `docs/tone.md`), run through the kit's oversampler since it bends.

use kit::level::{db_to_gain, peak, to_fraction};
use kit::{Asset, Block, Info, Param, Plugin, Rate, Role, list, meter, quality, range};
use kit_dsp::{
    CoilBand, CoilKind, CoilShape, Coils, Delay, Filters, Follow, Match, Need, Oversampled, Smooth,
    Winding, coil_fill,
};

// Indexes into PARAMS, for `Block`.
pub const GAIN_IN: usize = 0;
/// The first setting of the low band: each band is four settings
/// from there, low, middle and top.
pub const BAND: usize = 1;
/// Which of a band's four settings is which.
pub const SHAPE: usize = 0;
pub const HZ: usize = 1;
pub const GAIN: usize = 2;
pub const Q: usize = 3;
/// How hard the key is pushed into the core.
pub const KEYED: usize = 13;
pub const DRIVE: usize = 14;
pub const SIZE: usize = 15;
pub const IRON: usize = 16;
pub const MIX: usize = 17;
pub const OUTPUT: usize = 18;
pub const BYPASS: usize = 19;
pub const MATCH: usize = 20;
pub const OVERSAMPLING: usize = 21;
pub const RENDER: usize = 22;
pub const LEVEL_LINK: usize = 23;
/// The first of three: whether each band is there at all.
pub const ON: usize = 24;
pub const KEY: usize = 27;
pub const KEY_OF: usize = 28;
pub const KEY_FROM: usize = 29;
pub const KEY_TO: usize = 30;
pub const KEY_HEAR: usize = 31;
pub const FILTERS: usize = 32;
pub const PLAYED: usize = 33;
// Indexes into METERS.
pub const LEVEL: usize = 0;
pub const INPUT: usize = 1;
/// How loud what is followed is.
pub const KEY_LEVEL: usize = 2;
/// How full the core is, at its fullest band.
pub const CORE: usize = 3;
/// How full the key alone would have it.
pub const BY_KEY: usize = 4;

/// How many bands there are.
pub const BANDS: usize = 3;

// How fast a moved level is followed, in ms.
const EASE_MS: f32 = 20.0;
// How long the meters of the core take to fall back, in seconds.
const FILL_FALLS: f32 = 0.3;
// The most a sample can come out at: 18 dB over full scale. Three
// lifts of 18 dB on a sound pushed in 24 dB hard is a mistake when
// it happens and should not be a blown speaker; nothing short of
// that is touched.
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
            .about("The pitch the band is at with the key silent. The core moves it up as the key fills it"),
        range(id + 2, keys[2], titles[2], group, (-18.0, 18.0, gain), "dB")
            .step(0.1)
            .decimals(1)
            .short("Gain")
            .about("How far the band lifts or cuts with the key silent"),
        range(id + 3, keys[3], titles[3], group, (0.3, 10.0, q), "Q")
            .skew(2.0)
            .step(0.01)
            .decimals(2)
            .short("Width")
            .about("How narrow the band is: higher is narrower. On a shelf, how much it rings at its corner"),
    ]
}

const LOW: [Param; 4] = band(
    1,
    ["low_shape", "low_hz", "low_gain", "low_q"],
    ["Low shape", "Low frequency", "Low gain", "Low width"],
    "Low",
    (1, 120.0, 5.0, 0.8),
);
const MIDDLE: [Param; 4] = band(
    5,
    ["mid_shape", "mid_hz", "mid_gain", "mid_q"],
    [
        "Middle shape",
        "Middle frequency",
        "Middle gain",
        "Middle width",
    ],
    "Middle",
    (0, 2500.0, 6.0, 1.5),
);
const TOP: [Param; 4] = band(
    9,
    ["top_shape", "top_hz", "top_gain", "top_q"],
    ["Top shape", "Top frequency", "Top gain", "Top width"],
    "Top",
    (2, 8000.0, 5.0, 0.8),
);

pub struct Ballast {
    rate: f32,
    rendering: bool,
    // Whether the filters for playing are the soonest there are, as the
    // setting stood when the plugin was last started.
    soon: bool,
    // Whether what a render at Best gets is what is played, as that
    // setting stood then.
    played: bool,
    // The three bands on their core, one set a side, each run at
    // whatever rate the bend needs.
    cores: [Oversampled<Coils<BANDS>>; 2],
    needs: [Need; 2],
    // The winding the key goes through, one a side.
    windings: [Winding; 2],
    // What is followed: the part of it, between the pitches set.
    follow: Follow,
    // The sound as it came, waiting as long as the oversampler is
    // late, for the Mix and for Match.
    waiting: [Delay; 2],
    matcher: Match,
    gain_in: Smooth,
    mix: Smooth,
    output: Smooth,
    // How full the core has lately been, how full the key alone
    // would have had it, and how loud the key has been.
    full: f32,
    by_key: f32,
    key_level: f32,
}

impl Plugin for Ballast {
    // Where a host files it: say what the plugin is.
    const CATEGORY: kit::Category = kit::Category::Eq;
    const INFO: &'static Info = &Info {
        name: "Ballast",
        vendor: kit::VENDOR,
        url: "https://github.com/doesdev/daily-audio-plugin",
        description: "Bands another track moves",
        version: env!("CARGO_PKG_VERSION"),
        // Fixed for good: hosts save projects by these three.
        clap_id: "dev.doesdev.ballast",
        vst3_processor: [0xC691_BA5E, 0xA52A_C0C0, 0x8A6F_C4F5, 0xE046_0FA1],
        vst3_controller: [0x9505_123F, 0xF9F2_0495, 0x6EBE_0DC2, 0x503A_39D3],
        role: Role::Effect,
        audio_in: 2,
        audio_out: 2,
        midi_in: false,
        midi_out: false,
        size: (860, 640),
        min_size: (645, 480),
    };

    // The ids are fixed for good too. A new setting takes the next id
    // and goes wherever it reads best; none is ever reused.
    const PARAMS: &'static [Param] = &[
        kit::input_level(0),
        LOW[0],
        LOW[1],
        LOW[2],
        LOW[3],
        MIDDLE[0],
        MIDDLE[1],
        MIDDLE[2],
        MIDDLE[3],
        TOP[0],
        TOP[1],
        TOP[2],
        TOP[3],
        Param {
            default: 70.0,
            ..kit::coil_key(13)
        },
        Param {
            default: 20.0,
            ..kit::coil_drive(14)
        },
        Param {
            default: 120.0,
            ..kit::coil_size(15)
        },
        Param {
            default: 30.0,
            ..kit::coil_iron(16)
        },
        kit::mix(17),
        kit::output_level(18),
        // Ids 19 to 23 are the meters'.
        kit::bypass(24),
        kit::level_match(25),
        kit::oversampling(26),
        kit::render_quality(27),
        kit::level_link(28),
        // It starts as one band, the middle one: the other two are
        // there to be switched on.
        Param {
            default: 0.0,
            ..kit::coil_on(29, "low_on", "Low band", "Low")
        },
        kit::coil_on(30, "mid_on", "Middle band", "Middle"),
        Param {
            default: 0.0,
            ..kit::coil_on(31, "top_on", "Top band", "Top")
        },
        kit::key(32),
        kit::key_of(33),
        kit::key_from(34),
        kit::key_to(35),
        kit::key_hear(36),
        kit::filters(37),
        kit::play_best(38),
    ];

    const METERS: &'static [Param] = &[
        meter(19, "level", "Out"),
        meter(20, "input", "In"),
        meter(21, "key_level", "Key"),
        meter(22, "core", "Core").fraction(),
        meter(23, "by_key", "By the key").fraction(),
    ];

    const KEY_IN: u32 = 2;

    const ASSETS: &'static [Asset] = &[
        ("/main.js", "text/javascript", include_str!("../ui/main.js")),
        ("/style.css", "text/css", include_str!("../ui/style.css")),
        (
            "/ballast.js",
            "text/javascript",
            include_str!("../ui/ballast.js"),
        ),
    ];

    fn new() -> Self {
        let rate = 48_000.0;
        Self {
            rate,
            rendering: false,
            soon: false,
            played: false,
            cores: std::array::from_fn(|_| Oversampled::new(rate, false, Coils::new(rate))),
            needs: [Need::new(rate); 2],
            windings: [Winding::new(rate); 2],
            follow: Follow::new(rate),
            waiting: std::array::from_fn(|_| Delay::new(1)),
            matcher: Match::new(rate),
            gain_in: Smooth::new(1.0, EASE_MS, rate),
            mix: Smooth::new(1.0, EASE_MS, rate),
            output: Smooth::new(1.0, EASE_MS, rate),
            full: 0.0,
            by_key: 0.0,
            key_level: 0.0,
        }
    }

    fn rendering(&mut self, on: bool) {
        self.rendering = on;
    }

    fn settle(&mut self, settings: &[f64]) {
        self.soon = Self::PARAMS[FILTERS].plain(settings[FILTERS]) > 0.5;
        self.played = Self::PARAMS[PLAYED].plain(settings[PLAYED]) > 0.5;
    }

    fn latency_key(settings: &[f64]) -> u32 {
        let on = |i: usize| (Self::PARAMS[i].plain(settings[i]) > 0.5) as u32;
        2 * on(PLAYED) + on(FILTERS)
    }

    // The oversampler is late by the same at every rate.
    fn latency(&self) -> u32 {
        self.cores[0].delay() as u32
    }

    fn prepare(&mut self, rate: f32, _max_block: usize) {
        let at = |index: usize| Self::PARAMS[index].default as f32;
        self.rate = rate;
        self.cores = std::array::from_fn(|_| {
            Oversampled::new(
                rate,
                Filters::of(self.rendering || self.played, self.soon),
                Coils::new(rate),
            )
        });
        self.needs = [Need::new(rate); 2];
        self.windings = [Winding::new(rate); 2];
        self.follow = Follow::new(rate);
        let late = self.cores[0].delay();
        self.waiting = std::array::from_fn(|_| Delay::new(late + 1));
        self.matcher = Match::new(rate);
        self.gain_in = Smooth::new(db_to_gain(at(GAIN_IN)), EASE_MS, rate);
        self.mix = Smooth::new(at(MIX) / 100.0, EASE_MS, rate);
        self.output = Smooth::new(db_to_gain(at(OUTPUT)), EASE_MS, rate);
        (self.full, self.by_key, self.key_level) = (0.0, 0.0, 0.0);
    }

    fn reset(&mut self) {
        self.needs.iter_mut().for_each(Need::reset);
        self.cores.iter_mut().for_each(|c| c.reset(Coils::reset));
        self.windings.iter_mut().for_each(Winding::reset);
        self.follow.reset();
        self.waiting.iter_mut().for_each(Delay::reset);
        (self.full, self.by_key, self.key_level) = (0.0, 0.0, 0.0);
    }

    fn process(&mut self, block: &mut Block) {
        let gain_in = db_to_gain(block.value(GAIN_IN));
        let mix = block.value(MIX) / 100.0;
        let output = db_to_gain(block.value(OUTPUT));
        let matching = block.choice(MATCH) == 1;
        let keyed = block.on(KEY);
        let hearing = block.on(KEY_HEAR);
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
        let bands: [CoilBand; BANDS] = std::array::from_fn(|n| {
            let at = BAND + n * 4;
            CoilBand {
                kind: match block.choice(at + SHAPE) {
                    1 => CoilKind::LowShelf,
                    2 => CoilKind::HighShelf,
                    _ => CoilKind::Bell,
                },
                hz: block.value(at + HZ),
                gain_db: block.value(at + GAIN),
                q: block.value(at + Q),
            }
        });
        let on: [bool; BANDS] = std::array::from_fn(|n| block.on(ON + n));
        self.cores.iter_mut().for_each(|core| {
            core.each(|coils| {
                for (n, band) in bands.iter().enumerate() {
                    coils.set(n, band, &coil);
                    // Off, a band is not there: no part in the
                    // sound and none in the core.
                    coils.on(n, on[n]);
                }
                // One core between them, and the key's winding on it.
                coils.share(1.0);
            })
        });
        // What is followed is set and left: once a block.
        self.follow.shape(&block.followed_bands());
        self.follow.set(
            block.followed_part(block.choice(KEY_OF)),
            block.value(KEY_FROM),
            block.value(KEY_TO),
        );
        let pushed = block.value(KEYED) / 100.0;
        self.windings
            .iter_mut()
            .for_each(|w| w.set(coil.size, pushed));
        let late = self.cores[0].delay();

        let mut heard = 0.0f32;
        for ch in 0..block.inputs() {
            heard = heard.max(peak(block.input(ch)));
        }
        let (mut fullest, mut by_key, mut key_most) = (0.0f32, 0.0f32, 0.0f32);
        let sides = block.outputs().min(2);
        for i in 0..block.frames() {
            let (gain_in, output) = (self.gain_in.next(gain_in), self.output.next(output));
            let mix = self.mix.next(mix);
            let ins = [sample(block, 0, i) * gain_in, sample(block, 1, i) * gain_in];
            // The key: the track routed to the sidechain, or with
            // the switch off the sound itself, the part of either
            // that is asked for, between the pitches asked for.
            let key = match keyed {
                true => self
                    .follow
                    .next(key_sample(block, 0, i), key_sample(block, 1, i)),
                false => self.follow.next(ins[0], ins[1]),
            };
            block.follow(i, key.raw);
            key_most = key_most.max(key.left.abs()).max(key.right.abs());
            let (mut came, mut made) = (0.0, 0.0);
            let mut outs = [0.0f32; 2];
            for (ch, out) in outs.iter_mut().enumerate().take(sides) {
                let x = ins[ch];
                // The key's flux in the core. It goes to the bands
                // as the side of the sound and is never part of it.
                let beside = self.windings[ch].next([key.left, key.right][ch]);
                by_key = by_key.max(coil_fill(beside, coil.iron));
                let core = &mut self.cores[ch];
                let rate = match quality.rate {
                    Rate::Fixed(log2) => log2,
                    Rate::Auto => self.needs[ch].next(x, core.inner().reach()),
                };
                let bent = core.next(x, beside, rate, |coils, x, beside| {
                    coils.next_beside(x, beside)
                });
                let inner = core.inner();
                for n in 0..BANDS {
                    fullest = fullest.max(inner.full(n));
                }
                // What the bands are mixed with waits as long as
                // they are late.
                let waiting = &mut self.waiting[ch];
                waiting.write(x);
                let dry = waiting.read(late as f32 + 1.0);
                *out = dry + (bent - dry) * mix;
                // Matched to the sound as it came, before it was
                // pushed in.
                let unpushed = dry / gain_in.max(1e-6);
                came += self.matcher.came(ch, unpushed);
                made += self.matcher.made(ch, *out);
            }
            let gain = self.matcher.next(came, made, matching) * output;
            // Hearing what is followed is for setting it by ear: it
            // is played as it is, in place of what was made.
            let outs = match hearing {
                true => [key.left, key.right],
                false => outs.map(|out| (out * gain).clamp(-CEILING, CEILING)),
            };
            for (ch, out) in outs.iter().enumerate().take(sides) {
                block.output(ch)[i] = *out;
            }
        }
        let mut loudest = 0.0f32;
        for ch in 0..block.outputs() {
            loudest = loudest.max(peak(block.output(ch)));
        }
        let falls = (-(block.frames() as f32) / (FILL_FALLS * self.rate)).exp();
        self.full = fullest.max(self.full * falls);
        self.by_key = by_key.max(self.by_key * falls);
        self.key_level = key_most.max(self.key_level * falls);
        block.meter(INPUT, to_fraction(heard));
        block.meter(LEVEL, to_fraction(loudest));
        block.meter(KEY_LEVEL, to_fraction(self.key_level));
        block.meter(CORE, self.full as f64);
        block.meter(BY_KEY, self.by_key.min(self.full) as f64);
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
#[inline]
fn sample(block: &Block, ch: usize, i: usize) -> f32 {
    let ch = ch.min(block.inputs().saturating_sub(1));
    block.input(ch).get(i).copied().unwrap_or(0.0)
}

kit_vst3::export!(Ballast);
kit_clap::export!(Ballast);
