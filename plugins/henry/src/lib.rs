//! Henry: a wah that nothing sweeps but the note. A wah is a narrow
//! peak made by a coil, moved by a foot or by a follower. Here there
//! are two peaks an octave apart, both wound on one core, and no
//! foot and no follower: a loud note fills the core, the coil's
//! inductance falls, and both peaks go up together, coming back as
//! the note dies. It can only go up, as the iron does.
//!
//! The sound is the kit's (`kit_dsp::Coils`, `docs/tone.md`), run
//! through the kit's oversampler since it bends.

use kit::level::{db_to_gain, peak, to_fraction};
use kit::{Asset, Block, Info, Param, Plugin, Rate, Role, meter, quality, range};
use kit_dsp::{
    CoilBand, CoilKind, CoilShape, Coils, Delay, Filters, Match, Need, Oversampled, Smooth,
};

// Indexes into PARAMS, for `Block`.
pub const GAIN_IN: usize = 0;
pub const REST: usize = 1;
pub const PEAK: usize = 2;
pub const UPPER: usize = 3;
pub const Q: usize = 4;
pub const DRIVE: usize = 5;
pub const SIZE: usize = 6;
pub const IRON: usize = 7;
pub const MIX: usize = 8;
pub const OUTPUT: usize = 9;
pub const BYPASS: usize = 10;
pub const MATCH: usize = 11;
pub const OVERSAMPLING: usize = 12;
pub const RENDER: usize = 13;
pub const LEVEL_LINK: usize = 14;
pub const FILTERS: usize = 15;
pub const PLAYED: usize = 16;
// Indexes into METERS.
pub const LEVEL: usize = 0;
pub const INPUT: usize = 1;
/// How full the core is.
pub const CORE: usize = 2;

/// The two peaks: the one that is set, and the one an octave over it.
pub const PEAKS: usize = 2;

// How fast a moved level is followed, in ms.
const EASE_MS: f32 = 20.0;
// How long the core's meter takes to fall back, in seconds.
const FILL_FALLS: f32 = 0.3;
// The most a sample can come out at: 18 dB over full scale. Two tall
// peaks on a sound pushed in 24 dB hard is a mistake when it happens
// and should not be a blown speaker; nothing short of that is
// touched.
const CEILING: f32 = 8.0;

pub struct Henry {
    rate: f32,
    rendering: bool,
    // Whether the filters for playing are the soonest there are, as the
    // setting stood when the plugin was last started.
    soon: bool,
    // Whether what a render at Best gets is what is played, as that
    // setting stood then.
    played: bool,
    // The two peaks on their core, one pair a side, each run at
    // whatever rate the bend needs.
    cores: [Oversampled<Coils<PEAKS>>; 2],
    needs: [Need; 2],
    // The sound as it came, waiting as long as the oversampler is
    // late, for the Mix and for Match.
    waiting: [Delay; 2],
    matcher: Match,
    gain_in: Smooth,
    mix: Smooth,
    output: Smooth,
    // How full the core has lately been.
    full: f32,
}

impl Plugin for Henry {
    // Where a host files it: say what the plugin is.
    const CATEGORY: kit::Category = kit::Category::Filter;
    const INFO: &'static Info = &Info {
        name: "Henry",
        vendor: kit::VENDOR,
        url: "https://github.com/doesdev/daily-audio-plugin",
        description: "A wah the note itself sweeps",
        version: env!("CARGO_PKG_VERSION"),
        // Fixed for good: hosts save projects by these three.
        clap_id: "dev.doesdev.henry",
        vst3_processor: [0xD6FF_C925, 0x4CD6_2001, 0xFC1D_2E31, 0xE355_EDBD],
        vst3_controller: [0x9AF7_30E0, 0x0D7D_A2ED, 0x6F16_4791, 0xE29A_5889],
        role: Role::Effect,
        audio_in: 2,
        audio_out: 2,
        midi_in: false,
        midi_out: false,
        size: (860, 600),
        min_size: (645, 450),
    };

    // The ids are fixed for good too. A new setting takes the next id
    // and goes wherever it reads best; none is ever reused.
    const PARAMS: &'static [Param] = &[
        kit::input_level(0),
        range(1, "rest", "Rests at", "Peak", (150.0, 1500.0, 450.0), "Hz")
            .skew(2.0)
            .step(1.0)
            .decimals(0)
            .about("The pitch the lower peak is at, played quietly. The other rests an octave over it, and a loud note moves both up"),
        range(2, "peak", "Peak", "Peak", (0.0, 18.0, 14.0), "dB")
            .step(0.1)
            .decimals(1)
            .about("How tall the lower peak is"),
        range(3, "upper", "Upper", "Peak", (0.0, 18.0, 8.0), "dB")
            .step(0.1)
            .decimals(1)
            .about("How tall the peak an octave over it is. At nothing there is one peak"),
        range(4, "q", "Width", "Peak", (1.0, 10.0, 5.0), "Q")
            .skew(2.0)
            .step(0.1)
            .decimals(1)
            .about("How narrow the peaks are: higher is narrower, and more of a voice. They widen as the core fills"),
        Param {
            default: 70.0,
            ..kit::coil_drive(5)
        },
        Param {
            default: 1000.0,
            ..kit::coil_size(6)
        },
        // Nickel: it holds straight and then gives way at once, so
        // the peaks rest exactly where they are set and go at a
        // level, which is a wah's quack.
        Param {
            default: 0.0,
            ..kit::coil_iron(7)
        },
        kit::mix(8),
        kit::output_level(9),
        // Ids 10 to 12 are the meters'.
        kit::bypass(13),
        kit::level_match(14),
        kit::oversampling(15),
        kit::render_quality(16),
        kit::level_link(17),
        kit::filters(18),
        kit::play_best(19),
    ];

    const METERS: &'static [Param] = &[
        meter(10, "level", "Out"),
        meter(11, "input", "In"),
        meter(12, "core", "Core").fraction(),
    ];

    const ASSETS: &'static [Asset] = &[
        ("/main.js", "text/javascript", include_str!("../ui/main.js")),
        ("/style.css", "text/css", include_str!("../ui/style.css")),
        (
            "/henry.js",
            "text/javascript",
            include_str!("../ui/henry.js"),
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
            waiting: std::array::from_fn(|_| Delay::new(1)),
            matcher: Match::new(rate),
            gain_in: Smooth::new(1.0, EASE_MS, rate),
            mix: Smooth::new(1.0, EASE_MS, rate),
            output: Smooth::new(1.0, EASE_MS, rate),
            full: 0.0,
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
        self.full = 0.0;
    }

    fn reset(&mut self) {
        self.needs.iter_mut().for_each(Need::reset);
        self.cores.iter_mut().for_each(|c| c.reset(Coils::reset));
        self.waiting.iter_mut().for_each(Delay::reset);
        self.full = 0.0;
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
        let (rest, q) = (block.value(REST), block.value(Q));
        // The peak that is set, and the one an octave over it.
        let peaks: [CoilBand; PEAKS] = [(1.0, PEAK), (2.0, UPPER)].map(|(times, gain)| CoilBand {
            kind: CoilKind::Bell,
            hz: rest * times,
            gain_db: block.value(gain),
            q,
        });
        self.cores.iter_mut().for_each(|core| {
            core.each(|coils| {
                for (n, band) in peaks.iter().enumerate() {
                    coils.set(n, band, &coil);
                }
                // With Upper at nothing there is one peak: the
                // second coil is off the core, not on it doing
                // nothing.
                coils.on(1, peaks[1].gain_db > 0.0);
                // One core between them: that they move together is
                // the plugin.
                coils.share(1.0);
            })
        });
        let late = self.cores[0].delay();

        let mut heard = 0.0f32;
        for ch in 0..block.inputs() {
            heard = heard.max(peak(block.input(ch)));
        }
        let mut fullest = 0.0f32;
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
                let inner = core.inner();
                fullest = fullest.max(inner.full(0)).max(inner.full(1));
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
        self.full = fullest.max(self.full * falls);
        block.meter(INPUT, to_fraction(heard));
        block.meter(LEVEL, to_fraction(loudest));
        block.meter(CORE, self.full as f64);
    }
}

kit_vst3::export!(Henry);
kit_clap::export!(Henry);
