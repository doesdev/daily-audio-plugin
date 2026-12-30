//! Yoke: three bands of an equaliser, each made by a coil, and all
//! three wound on one core. No passive equaliser is built that way:
//! there each band has a coil of its own. Here the bands share the
//! iron, so a loud low note under the low band fills the core for
//! all of them, and the bands above it move up and widen for as long
//! as it sounds. Share is how much of one core they are on.
//!
//! The sound is the kit's (`kit_dsp::Coils`, `docs/tone.md`), run
//! through the kit's oversampler since it bends.

use kit::level::{db_to_gain, peak, to_fraction};
use kit::{Asset, Block, Info, Param, Plugin, Rate, Role, list, meter, quality, range};
use kit_dsp::{
    CoilBand, CoilKind, CoilShape, Coils, Delay, Filters, Match, Need, Oversampled, Smooth,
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
pub const DRIVE: usize = 13;
pub const SHARE: usize = 14;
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
pub const FILTERS: usize = 27;
pub const PLAYED: usize = 28;
// Indexes into METERS.
pub const LEVEL: usize = 0;
pub const INPUT: usize = 1;
/// How full the core is, at its fullest band.
pub const CORE: usize = 2;
/// The first of three: how full each band's own part of the core is.
pub const FULL: usize = 3;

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
    (shape, hz, gain): (usize, f64, f64),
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
            .about("The pitch the band is at, played quietly. Its coil moves it up as the core fills"),
        range(id + 2, keys[2], titles[2], group, (-18.0, 18.0, gain), "dB")
            .step(0.1)
            .decimals(1)
            .short("Gain")
            .about("How far the band lifts or cuts, played quietly"),
        range(id + 3, keys[3], titles[3], group, (0.3, 10.0, 1.0), "Q")
            .skew(2.0)
            .step(0.01)
            .decimals(2)
            .short("Width")
            .about("How narrow the band is: higher is narrower, and a narrow lift can hold a loud note. On a shelf, how much it rings at its corner"),
    ]
}

const LOW: [Param; 4] = band(
    1,
    ["low_shape", "low_hz", "low_gain", "low_q"],
    ["Low shape", "Low frequency", "Low gain", "Low width"],
    "Low",
    (1, 120.0, 4.0),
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
    (0, 900.0, -2.0),
);
const TOP: [Param; 4] = band(
    9,
    ["top_shape", "top_hz", "top_gain", "top_q"],
    ["Top shape", "Top frequency", "Top gain", "Top width"],
    "Top",
    (0, 3200.0, 4.0),
);

pub struct YokeEq {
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
    // The sound as it came, waiting as long as the oversampler is
    // late, for the Mix and for Match.
    waiting: [Delay; 2],
    matcher: Match,
    gain_in: Smooth,
    mix: Smooth,
    output: Smooth,
    // How full each band's part of the core has lately been.
    full: [f32; BANDS],
}

impl Plugin for YokeEq {
    // Where a host files it: say what the plugin is.
    const CATEGORY: kit::Category = kit::Category::Eq;
    const INFO: &'static Info = &Info {
        name: "Yoke",
        vendor: kit::VENDOR,
        url: "https://github.com/doesdev/daily-audio-plugin",
        description: "Three bands of coils on one core",
        version: env!("CARGO_PKG_VERSION"),
        // Fixed for good: hosts save projects by these three.
        clap_id: "dev.doesdev.yoke-eq",
        vst3_processor: [0xFF5E_F3A2, 0x533B_7681, 0x733F_CB54, 0xAE5D_25BE],
        vst3_controller: [0xDE43_8EA6, 0xEA91_A351, 0x86BD_5B4F, 0xBA7C_3D75],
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
            default: 50.0,
            ..kit::coil_drive(13)
        },
        Param {
            default: 100.0,
            ..kit::coil_share(14)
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
        // Ids 19 to 24 are the meters'.
        kit::bypass(25),
        kit::level_match(26),
        kit::oversampling(27),
        kit::render_quality(28),
        kit::level_link(29),
        kit::coil_on(30, "low_on", "Low band", "Low"),
        kit::coil_on(31, "mid_on", "Middle band", "Middle"),
        kit::coil_on(32, "top_on", "Top band", "Top"),
        kit::filters(33),
        kit::play_best(34),
    ];

    const METERS: &'static [Param] = &[
        meter(19, "level", "Out"),
        meter(20, "input", "In"),
        meter(21, "core", "Core").fraction(),
        meter(22, "full_low", "Low").fraction(),
        meter(23, "full_mid", "Middle").fraction(),
        meter(24, "full_top", "Top").fraction(),
    ];

    const ASSETS: &'static [Asset] = &[
        ("/main.js", "text/javascript", include_str!("../ui/main.js")),
        ("/style.css", "text/css", include_str!("../ui/style.css")),
        ("/yoke.js", "text/javascript", include_str!("../ui/yoke.js")),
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
            waiting: std::array::from_fn(|_| Delay::new(1)),
            matcher: Match::new(rate),
            gain_in: Smooth::new(1.0, EASE_MS, rate),
            mix: Smooth::new(1.0, EASE_MS, rate),
            output: Smooth::new(1.0, EASE_MS, rate),
            full: [0.0; BANDS],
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
        let late = self.cores[0].delay();
        self.waiting = std::array::from_fn(|_| Delay::new(late + 1));
        self.matcher = Match::new(rate);
        self.gain_in = Smooth::new(db_to_gain(at(GAIN_IN)), EASE_MS, rate);
        self.mix = Smooth::new(at(MIX) / 100.0, EASE_MS, rate);
        self.output = Smooth::new(db_to_gain(at(OUTPUT)), EASE_MS, rate);
        self.full = [0.0; BANDS];
    }

    fn reset(&mut self) {
        self.needs.iter_mut().for_each(Need::reset);
        self.cores.iter_mut().for_each(|c| c.reset(Coils::reset));
        self.waiting.iter_mut().for_each(Delay::reset);
        self.full = [0.0; BANDS];
    }

    fn process(&mut self, block: &mut Block) {
        let gain_in = db_to_gain(block.value(GAIN_IN));
        let mix = block.value(MIX) / 100.0;
        let output = db_to_gain(block.value(OUTPUT));
        let matching = block.choice(MATCH) == 1;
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
        let share = block.value(SHARE) / 100.0;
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
                coils.share(share);
            })
        });
        let late = self.cores[0].delay();

        let mut heard = 0.0f32;
        for ch in 0..block.inputs() {
            heard = heard.max(peak(block.input(ch)));
        }
        let mut fullest = [0.0f32; BANDS];
        let sides = block.outputs().min(2);
        for i in 0..block.frames() {
            let (gain_in, output) = (self.gain_in.next(gain_in), self.output.next(output));
            let mix = self.mix.next(mix);
            let (mut came, mut made) = (0.0, 0.0);
            let mut outs = [0.0f32; 2];
            for (ch, out) in outs.iter_mut().enumerate().take(sides) {
                let x = block.input(ch).get(i).copied().unwrap_or(0.0) * gain_in;
                let core = &mut self.cores[ch];
                let rate = match quality.rate {
                    Rate::Fixed(log2) => log2,
                    Rate::Auto => self.needs[ch].next(x, core.inner().reach()),
                };
                let bent = core.next(x, 0.0, rate, |coils, x, _| coils.next(x));
                for (n, most) in fullest.iter_mut().enumerate() {
                    *most = most.max(core.inner().full(n));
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
            for (ch, out) in outs.iter().enumerate().take(sides) {
                block.output(ch)[i] = (out * gain).clamp(-CEILING, CEILING);
            }
        }
        let mut loudest = 0.0f32;
        for ch in 0..block.outputs() {
            loudest = loudest.max(peak(block.output(ch)));
        }
        let falls = (-(block.frames() as f32) / (FILL_FALLS * self.rate)).exp();
        for (kept, now) in self.full.iter_mut().zip(fullest) {
            *kept = now.max(*kept * falls);
        }
        block.meter(INPUT, to_fraction(heard));
        block.meter(LEVEL, to_fraction(loudest));
        block.meter(CORE, self.full.iter().copied().fold(0.0, f32::max) as f64);
        for (n, full) in self.full.iter().enumerate() {
            block.meter(FULL + n, *full as f64);
        }
    }
}

kit_vst3::export!(YokeEq);
kit_clap::export!(YokeEq);
