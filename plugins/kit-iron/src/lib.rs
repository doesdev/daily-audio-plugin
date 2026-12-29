//! Kit Iron: the kit's transformer, alone. Every plugin of this line
//! that models a transformer runs it through `kit_dsp::Transformer`;
//! this is that transformer with nothing in front of it and nothing
//! after, so it can be had on its own, and free. Its seven settings
//! are the kit's, and what its glass shows is its core's curve with
//! the sound on it.

use kit::level::{db_to_gain, peak, to_fraction};
use kit::{Asset, Block, Info, Param, Plugin, Rate, Role, meter, quality};
use kit_dsp::{
    BandMix, Bands, Delay, Filters, IronShape, Match, Need, Oversampled, Smooth, Transformer,
};

// Indexes into PARAMS, for `Block`.
pub const GAIN_IN: usize = 0;
pub const IRON_DRIVE: usize = 1;
pub const IRON_SIZE: usize = 2;
pub const IRON_MATERIAL: usize = 3;
pub const IRON_SOURCE: usize = 4;
pub const IRON_GRIP: usize = 5;
pub const IRON_TOP: usize = 6;
pub const IRON_RING: usize = 7;
pub const MIX: usize = 8;
pub const OUTPUT: usize = 9;
pub const BYPASS: usize = 10;
pub const MATCH: usize = 11;
pub const OVERSAMPLING: usize = 12;
pub const RENDER: usize = 13;
pub const LEVEL_LINK: usize = 14;
pub const BANDS: usize = 15;
pub const FILTERS: usize = 27;
pub const PLAYED: usize = 28;
// Indexes into METERS.
pub const LEVEL: usize = 0;
pub const INPUT: usize = 1;
pub const FILL: usize = 2;

// How fast a moved setting is followed, in ms.
const EASE_MS: f32 = 20.0;
/// How far along the core's curve the picture reaches either way, on
/// the curve's own scale where the core is full at one, and so what
/// the fill meter is a share of.
pub const SPAN: f32 = 3.0;
// How fast the fill meter falls back, in seconds.
const FILL_FALLS: f32 = 0.3;

pub struct KitIron {
    rate: f32,
    rendering: bool,
    // Whether the filters for playing are the soonest there are, as the
    // setting stood when the plugin was last started.
    soon: bool,
    // Whether what a render at Best gets is what is played, as that
    // setting stood then.
    played: bool,
    cores: [Oversampled<Transformer>; 2],
    needs: [Need; 2],
    // What the core is mixed with waits as long as the core is late.
    waiting: [Delay; 2],
    // The Mix, plain or by band, and what it was last settled to.
    bands: Bands,
    band_start: BandMix,
    matcher: Match,
    gain_in: Smooth,
    output: Smooth,
    fill: f32,
}

impl Plugin for KitIron {
    // Where a host files it: say what the plugin is.
    const CATEGORY: kit::Category = kit::Category::Distortion;
    const INFO: &'static Info = &Info {
        name: "Kit Iron",
        vendor: kit::VENDOR,
        url: "https://github.com/doesdev/daily-audio-plugin",
        description: "The kit's transformer, alone",
        version: env!("CARGO_PKG_VERSION"),
        // Fixed for good: hosts save projects by these three.
        clap_id: "dev.doesdev.kit-iron",
        vst3_processor: [0xAEB2_6296, 0xCCEC_CF32, 0x4C9C_32E3, 0x0268_B43D],
        vst3_controller: [0xFF4D_6012, 0x4F28_A57E, 0xF7E7_02DC, 0x0BB0_308C],
        role: Role::Effect,
        audio_in: 2,
        audio_out: 2,
        midi_in: false,
        midi_out: false,
        size: (820, 500),
        min_size: (615, 375),
    };

    // The ids are fixed for good too. A new setting takes the next id
    // and goes wherever it reads best; none is ever reused. The
    // transformer's seven are the kit's own, as every plugin with a
    // transformer has them. Here Drive and Iron open a little way up,
    // not at the nought they rest at inside another effect: a
    // transformer on its own is put on a track to be heard.
    const PARAMS: &'static [Param] = &[
        // First in the list, though its id is 16: the order is free.
        kit::input_level(16),
        Param {
            default: 25.0,
            ..kit::iron_drive(0)
        },
        kit::iron_size(1),
        Param {
            default: 25.0,
            ..kit::iron_material(2)
        },
        kit::iron_source(3),
        kit::iron_grip(4),
        kit::iron_top(5),
        kit::iron_ring(6),
        kit::mix(7),
        kit::output_level(8),
        // Ids 9 to 11 are the meters'.
        kit::bypass(12),
        kit::level_match(13),
        kit::oversampling(14),
        kit::render_quality(15),
        kit::level_link(17),
        kit::band_count(18),
        kit::band_border(19, 1),
        kit::band_border(20, 2),
        kit::band_border(21, 3),
        kit::band_border(22, 4),
        kit::band_border(23, 5),
        kit::band_mix(24, 1),
        kit::band_mix(25, 2),
        kit::band_mix(26, 3),
        kit::band_mix(27, 4),
        kit::band_mix(28, 5),
        kit::band_mix(29, 6),
        kit::filters(30),
        kit::play_best(31),
    ];

    const METERS: &'static [Param] = &[
        meter(9, "level", "Out"),
        meter(10, "input", "In"),
        meter(11, "fill", "Fill").fraction(),
    ];

    const ASSETS: &'static [Asset] = &[
        ("/main.js", "text/javascript", include_str!("../ui/main.js")),
        ("/style.css", "text/css", include_str!("../ui/style.css")),
    ];

    fn new() -> Self {
        let rate = 48_000.0;
        Self {
            rate,
            rendering: false,
            soon: false,
            played: false,
            cores: std::array::from_fn(|_| Oversampled::new(rate, false, Transformer::new(rate))),
            needs: [Need::new(rate); 2],
            waiting: std::array::from_fn(|_| Delay::new(1)),
            bands: Bands::new(rate, 0),
            band_start: BandMix::plain(1.0),
            matcher: Match::new(rate),
            gain_in: Smooth::new(1.0, EASE_MS, rate),
            output: Smooth::new(1.0, EASE_MS, rate),
            fill: 0.0,
        }
    }

    fn rendering(&mut self, on: bool) {
        self.rendering = on;
    }

    // Late by what the core's oversampling needs and what the Mix by
    // band needs, as they stood when the plugin was last started.
    fn latency(&self) -> u32 {
        (self.cores[0].delay() + self.bands.delay()) as u32
    }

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
        self.cores = std::array::from_fn(|_| {
            Oversampled::new(
                rate,
                Filters::of(self.rendering || self.played, self.soon),
                Transformer::new(rate),
            )
        });
        self.needs = [Need::new(rate); 2];
        let late = self.cores[0].delay();
        self.waiting = std::array::from_fn(|_| Delay::new(late + 1));
        self.bands = Bands::new(rate, self.band_start.latency_ms());
        self.bands.start(self.band_start);
        self.matcher = Match::new(rate);
        self.gain_in = Smooth::new(db_to_gain(at(GAIN_IN)), EASE_MS, rate);
        self.output = Smooth::new(db_to_gain(at(OUTPUT)), EASE_MS, rate);
        self.fill = 0.0;
    }

    fn reset(&mut self) {
        self.needs.iter_mut().for_each(Need::reset);
        self.cores
            .iter_mut()
            .for_each(|v| v.reset(Transformer::reset));
        self.waiting.iter_mut().for_each(Delay::reset);
        self.bands.reset();
        self.fill = 0.0;
    }

    fn process(&mut self, block: &mut Block) {
        self.bands
            .tend(BandMix::read(|i| block.value(i), MIX, BANDS));
        let gain_in = db_to_gain(block.value(GAIN_IN));
        let output = db_to_gain(block.value(OUTPUT));
        let matching = block.choice(MATCH) == 1;
        // The core is shaped once a block: these are set and left,
        // not ridden.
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
            .for_each(|core| core.each(|iron| iron.set(shape)));
        let late = self.cores[0].delay();

        let mut heard = 0.0f32;
        for ch in 0..block.inputs() {
            heard = heard.max(peak(block.input(ch)));
        }
        let mut furthest = 0.0f32;
        let sides = block.outputs().min(2);
        for i in 0..block.frames() {
            let (gain_in, output) = (self.gain_in.next(gain_in), self.output.next(output));
            let (mut came, mut made) = (0.0, 0.0);
            let mut outs = [0.0f32; 2];
            for (ch, out) in outs.iter_mut().enumerate().take(sides) {
                // The input level is the push into the core, and it
                // is the pushed sound the core is mixed with and
                // matched to.
                let x = block.input(ch).get(i).copied().unwrap_or(0.0) * gain_in;
                let core = &mut self.cores[ch];
                let rate = match quality.rate {
                    Rate::Fixed(log2) => log2,
                    Rate::Auto => self.needs[ch].next(x, core.inner().reach()),
                };
                let bent = core.next(x, 0.0, rate, |iron, x, _| iron.next(x));
                furthest = furthest.max(core.inner().reach().up);
                // The core comes out late, so what it is mixed with
                // waits as long.
                let waiting = &mut self.waiting[ch];
                waiting.write(x);
                let dry = waiting.read(late as f32 + 1.0);
                // The Mix, plain or by band: by band it is late by
                // what the bands need.
                *out = self.bands.next(ch, dry, bent);
                let unpushed = dry / gain_in.max(1e-6);
                came += self.matcher.came(ch, unpushed);
                made += self.matcher.made(ch, *out);
            }
            // Matched to what came in, before it was pushed and
            // before the output trim, which is the person's own on
            // top. What it is matched to waits as long as the Mix.
            let came = self.bands.wait(0, came);
            let gain = self.matcher.next(came, made, matching) * output;
            for (ch, out) in outs.iter().enumerate().take(sides) {
                block.output(ch)[i] = out * gain;
            }
        }
        let mut loudest = 0.0f32;
        for ch in 0..block.outputs() {
            loudest = loudest.max(peak(block.output(ch)));
        }
        // How far up its curve the core is filled: up at once, and
        // back slowly enough to be read.
        let falls = (-(block.frames() as f32) / (FILL_FALLS * self.rate)).exp();
        self.fill = (furthest / SPAN).min(1.0).max(self.fill * falls);
        block.meter(INPUT, to_fraction(heard));
        block.meter(LEVEL, to_fraction(loudest));
        block.meter(FILL, self.fill as f64);
    }
}

kit_vst3::export!(KitIron);
kit_clap::export!(KitIron);
