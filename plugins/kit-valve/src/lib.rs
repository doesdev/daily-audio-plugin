//! Kit Valve: the kit's valve, alone. Every plugin of this line that
//! models a valve runs it through `kit_dsp::Tube`; this is that valve
//! with nothing in front of it and nothing after, so it can be had on
//! its own, and free. Its seven settings are the kit's, its input
//! level is how hard it is pushed, and what its glass shows is its
//! curve with the sound on it.

use kit::level::{db_to_gain, peak, to_fraction};
use kit::{Asset, Block, Info, Param, Plugin, Rate, Role, meter, quality};
use kit_dsp::{
    BandMix, Bands, Delay, Filters, Match, Need, Oversampled, PLAYING_TURNS, RENDERING_TURNS,
    Smooth, Tube, TubeShape,
};

// Indexes into PARAMS, for `Block`.
pub const GAIN_IN: usize = 0;
pub const TUBE_STAGE: usize = 1;
pub const TUBE_BIAS: usize = 2;
pub const TUBE_GRID: usize = 3;
pub const TUBE_BLOOM: usize = 4;
pub const TUBE_FEEDBACK: usize = 5;
pub const TUBE_SAG: usize = 6;
pub const TUBE_GLOW: usize = 7;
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
pub const SWING: usize = 2;

// How fast a moved setting is followed, in ms.
const EASE_MS: f32 = 20.0;
/// How far along the valve's curve the picture reaches either way,
/// and so what the swing meter is a share of.
pub const SPAN: f32 = 4.0;
// How fast the swing meter falls back, in seconds.
const SWING_FALLS: f32 = 0.3;

pub struct KitValve {
    rate: f32,
    rendering: bool,
    // Whether the filters for playing are the soonest there are, as the
    // setting stood when the plugin was last started.
    soon: bool,
    // Whether what a render at Best gets is what is played, as that
    // setting stood then.
    played: bool,
    // On the heap: each is 20 KB, and is made on a stack that is the
    // host's.
    valves: [Box<Oversampled<Tube>>; 2],
    needs: [Need; 2],
    // What the valve is mixed with waits as long as the valve is late.
    waiting: [Delay; 2],
    // The Mix, plain or by band, and what it was last settled to.
    bands: Bands,
    band_start: BandMix,
    matcher: Match,
    gain_in: Smooth,
    output: Smooth,
    swing: f32,
}

impl Plugin for KitValve {
    // Where a host files it: say what the plugin is.
    const CATEGORY: kit::Category = kit::Category::Distortion;
    const INFO: &'static Info = &Info {
        name: "Kit Valve",
        vendor: kit::VENDOR,
        url: "https://github.com/doesdev/daily-audio-plugin",
        description: "The kit's valve, alone",
        version: env!("CARGO_PKG_VERSION"),
        // Fixed for good: hosts save projects by these three.
        clap_id: "dev.doesdev.kit-valve",
        vst3_processor: [0x69E2_773C, 0xAA65_7FB7, 0x4EAB_77C1, 0x995A_F667],
        vst3_controller: [0xB5D6_7F21, 0xCAD5_C720, 0xAA2B_84F9, 0x0057_2950],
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
    // valve's seven are the kit's own, as every plugin with a valve
    // has them. Here they open on a triode already a little warm, not
    // on the plain curve they rest at inside another effect: a valve
    // on its own is put on a track to be heard.
    const PARAMS: &'static [Param] = &[
        // First in the list, though its id is 16: the order is free.
        kit::input_level(16),
        Param {
            default: 0.0,
            ..kit::tube_stage(0)
        },
        Param {
            default: 25.0,
            ..kit::tube_bias(1)
        },
        Param {
            default: 30.0,
            ..kit::tube_grid(2)
        },
        Param {
            default: 10.0,
            ..kit::tube_bloom(3)
        },
        kit::tube_feedback(4),
        kit::tube_sag(5),
        kit::tube_glow(6),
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
        meter(11, "swing", "Swing").fraction(),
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
            valves: std::array::from_fn(|_| {
                Box::new(Oversampled::new(rate, false, Tube::new(rate)))
            }),
            needs: [Need::new(rate); 2],
            waiting: std::array::from_fn(|_| Delay::new(1)),
            bands: Bands::new(rate, 0),
            band_start: BandMix::plain(1.0),
            matcher: Match::new(rate),
            gain_in: Smooth::new(1.0, EASE_MS, rate),
            output: Smooth::new(1.0, EASE_MS, rate),
            swing: 0.0,
        }
    }

    fn rendering(&mut self, on: bool) {
        self.rendering = on;
    }

    // Late by what the valve's oversampling needs and what the Mix by
    // band needs, as they stood when the plugin was last started.
    fn latency(&self) -> u32 {
        (self.valves[0].delay() + self.bands.delay()) as u32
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
        self.valves = std::array::from_fn(|_| {
            Box::new(Oversampled::new(
                rate,
                Filters::of(self.rendering || self.played, self.soon),
                Tube::new(rate),
            ))
        });
        self.needs = [Need::new(rate); 2];
        let late = self.valves[0].delay();
        self.waiting = std::array::from_fn(|_| Delay::new(late + 1));
        self.bands = Bands::new(rate, self.band_start.latency_ms());
        self.bands.start(self.band_start);
        self.matcher = Match::new(rate);
        self.gain_in = Smooth::new(db_to_gain(at(GAIN_IN)), EASE_MS, rate);
        self.output = Smooth::new(db_to_gain(at(OUTPUT)), EASE_MS, rate);
        self.swing = 0.0;
    }

    fn reset(&mut self) {
        self.needs.iter_mut().for_each(Need::reset);
        self.valves.iter_mut().for_each(|v| v.reset(Tube::reset));
        self.waiting.iter_mut().for_each(Delay::reset);
        self.bands.reset();
        self.swing = 0.0;
    }

    fn process(&mut self, block: &mut Block) {
        self.bands
            .tend(BandMix::read(|i| block.value(i), MIX, BANDS));
        let gain_in = db_to_gain(block.value(GAIN_IN));
        let output = db_to_gain(block.value(OUTPUT));
        let matching = block.choice(MATCH) == 1;
        // The valve is shaped once a block: these are set and left,
        // not ridden.
        let quality = quality(
            block.choice(OVERSAMPLING),
            block.choice(RENDER),
            self.rendering,
        )
        .as_rendered(self.played);
        let turns = match quality.best {
            true => RENDERING_TURNS,
            false => PLAYING_TURNS,
        };
        let shape = TubeShape {
            stage: block.choice(TUBE_STAGE),
            bias: block.value(TUBE_BIAS) / 100.0,
            grid: block.value(TUBE_GRID) / 100.0,
            bloom: block.value(TUBE_BLOOM) / 100.0,
            feedback: block.value(TUBE_FEEDBACK) / 100.0,
            sag: block.value(TUBE_SAG) / 100.0,
            glow: block.value(TUBE_GLOW) / 100.0,
        };
        self.valves.iter_mut().for_each(|valve| {
            valve.each(|tube| {
                tube.set(shape);
                tube.turns(turns);
            })
        });
        let late = self.valves[0].delay();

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
                // The input level is the push into the valve, and it
                // is the pushed sound the valve is mixed with and
                // matched to.
                let x = block.input(ch).get(i).copied().unwrap_or(0.0) * gain_in;
                furthest = furthest.max(x.abs());
                let valve = &mut self.valves[ch];
                let rate = match quality.rate {
                    Rate::Fixed(log2) => log2,
                    Rate::Auto => {
                        let reach = valve.inner().reach(x, 0.0);
                        self.needs[ch].next(x, reach)
                    }
                };
                let bent = valve.next(x, 0.0, rate, |tube, x, _| tube.next(x, 0.0));
                // The valve comes out late, so what it is mixed with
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
        // How far along the curve the sound swings: up at once, and
        // back slowly enough to be read.
        let falls = (-(block.frames() as f32) / (SWING_FALLS * self.rate)).exp();
        self.swing = (furthest / SPAN).min(1.0).max(self.swing * falls);
        block.meter(INPUT, to_fraction(heard));
        block.meter(LEVEL, to_fraction(loudest));
        block.meter(SWING, self.swing as f64);
    }
}

kit_vst3::export!(KitValve);
kit_clap::export!(KitValve);
