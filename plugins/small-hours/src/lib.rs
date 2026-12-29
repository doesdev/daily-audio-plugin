//! Small Hours: a loudness contour that steps back by itself. Played
//! quietly the ear loses the bass and the top, so a contour lifts
//! both; it should ease as the sound gets louder. Here it is two
//! shelves made by coils on one core, each taken off a second
//! winding: the louder the sound, the fuller the core, and the less
//! of each lift the winding is given. No detector, and nothing to
//! set for attack or release.
//!
//! The sound is the kit's (`kit_dsp::Coils`, tapped, `docs/tone.md`),
//! run through the kit's oversampler since it bends.

use kit::level::{db_to_gain, peak, to_fraction};
use kit::{Asset, Block, Info, Param, Plugin, Rate, Role, meter, quality, range};
use kit_dsp::{
    CoilBand, CoilKind, CoilShape, Coils, Delay, Filters, Match, Need, Oversampled, Smooth,
};

// Indexes into PARAMS, for `Block`.
pub const GAIN_IN: usize = 0;
pub const BASS: usize = 1;
pub const UNDER: usize = 2;
pub const TOP: usize = 3;
pub const OVER: usize = 4;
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

/// The two lifts: the bass and the top.
pub const LIFTS: usize = 2;

/// How much each shelf rings at its corner: none to speak of, as a
/// contour's are.
pub const RING: f32 = 0.7;

// How fast a moved level is followed, in ms.
const EASE_MS: f32 = 20.0;
// How long the core's meter takes to fall back, in seconds.
const FILL_FALLS: f32 = 0.3;
// The most a sample can come out at: 18 dB over full scale.
const CEILING: f32 = 8.0;

pub struct SmallHours {
    rate: f32,
    rendering: bool,
    // Whether the filters for playing are the soonest there are, as the
    // setting stood when the plugin was last started.
    soon: bool,
    // Whether what a render at Best gets is what is played, as that
    // setting stood then.
    played: bool,
    // The two lifts on their core, one pair a side, each run at
    // whatever rate the bend needs.
    cores: [Oversampled<Coils<LIFTS>>; 2],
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

impl Plugin for SmallHours {
    // Where a host files it: say what the plugin is.
    const CATEGORY: kit::Category = kit::Category::Eq;
    const INFO: &'static Info = &Info {
        name: "Small Hours",
        vendor: kit::VENDOR,
        url: "https://github.com/doesdev/daily-audio-plugin",
        description: "A loudness contour that steps back by itself",
        version: env!("CARGO_PKG_VERSION"),
        // Fixed for good: hosts save projects by these three.
        clap_id: "dev.doesdev.small-hours",
        vst3_processor: [0x9009_C4D6, 0x17DE_83AA, 0xBF84_E39D, 0xEF40_30E3],
        vst3_controller: [0xB4A8_7C76, 0x222A_D5A8, 0x7781_B6AB, 0x12F3_0291],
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
        range(1, "bass", "Bass", "Contour", (0.0, 12.0, 8.0), "dB")
            .step(0.1)
            .decimals(1)
            .about("How far the bass is lifted, played quietly. It eases as the sound gets louder"),
        range(2, "under", "Under", "Contour", (40.0, 400.0, 100.0), "Hz")
            .skew(2.0)
            .step(1.0)
            .decimals(0)
            .about("The pitch the bass is lifted under"),
        range(3, "top", "Top", "Contour", (0.0, 12.0, 5.0), "dB")
            .step(0.1)
            .decimals(1)
            .about(
                "How far the top is lifted, played quietly. It eases as the bass fills the core",
            ),
        range(
            4,
            "over",
            "Over",
            "Contour",
            (2000.0, 16_000.0, 8000.0),
            "Hz",
        )
        .skew(2.0)
        .step(10.0)
        .decimals(0)
        .about("The pitch the top is lifted over"),
        Param {
            default: 70.0,
            ..kit::coil_drive(5)
        },
        Param {
            default: 500.0,
            ..kit::coil_size(6)
        },
        Param {
            default: 30.0,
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
            "/hours.js",
            "text/javascript",
            include_str!("../ui/hours.js"),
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
        // The two lifts: the bass under its corner, the top over its.
        let lifts: [CoilBand; LIFTS] = [
            (CoilKind::LowShelf, UNDER, BASS),
            (CoilKind::HighShelf, OVER, TOP),
        ]
        .map(|(kind, hz, gain)| CoilBand {
            kind,
            hz: block.value(hz),
            gain_db: block.value(gain),
            q: RING,
        });
        self.cores.iter_mut().for_each(|core| {
            core.each(|coils| {
                for (n, band) in lifts.iter().enumerate() {
                    coils.set(n, band, &coil);
                    // Each is taken off a second winding: that is
                    // what makes it give way as the core fills.
                    coils.tapped(n, true);
                }
                // One core between them, so the bass, which fills a
                // core soonest, takes the top's lift with its own.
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

kit_vst3::export!(SmallHours);
kit_clap::export!(SmallHours);
