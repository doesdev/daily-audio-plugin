//! Kindling: every key switches on the heater of its own valve. Each
//! key is a valve oscillator (`kit_dsp::ValveLoop`), a tank tuned to
//! the key kept ringing by a valve whose pull follows how much its
//! cathode emits, and a cathode emits only once it is hot. A cold key
//! answers with the ping of its tank and then waits for its cathode:
//! once the loop can carry itself the note builds out of the hiss,
//! starved at first (the plate can have no more current than the
//! cathode gives) and round once it is warm. Let go, the heater is
//! off and the note lasts as long as the heat. Each key keeps its own
//! heat between notes, and every heater hangs on one supply, which a
//! chord sags.

use kit::level::{db_to_gain, to_fraction};
use kit::{Asset, Block, Info, Param, Plugin, Rate, Role, meter, quality, range};
use kit_dsp::{
    Filters, Need, Oversampled, PLAYING_TURNS, RENDERING_TURNS, Smooth, TubeShape, ValveLoop,
    loop_gain,
};

// Indexes into PARAMS, for `Block`.
pub const HEATER: usize = 0;
pub const WARM: usize = 1;
pub const COOL: usize = 2;
pub const SUPPLY: usize = 3;
pub const REGEN: usize = 4;
pub const RING: usize = 5;
pub const TOUCH: usize = 6;
pub const PLATE: usize = 7;
pub const OUTPUT: usize = 8;
pub const BYPASS: usize = 9;
pub const TUBE_STAGE: usize = 10;
pub const TUBE_BIAS: usize = 11;
pub const TUBE_GRID: usize = 12;
pub const TUBE_BLOOM: usize = 13;
pub const TUBE_FEEDBACK: usize = 14;
pub const TUBE_SAG: usize = 15;
pub const TUBE_GLOW: usize = 16;
pub const OVERSAMPLING: usize = 17;
pub const RENDER: usize = 18;
pub const FILTERS: usize = 19;
pub const PLAYED: usize = 20;
// Indexes into METERS.
pub const LEVEL: usize = 0;
pub const EDGE: usize = 1;
pub const KEYS_AT: usize = 2;
pub const HEATS_AT: usize = 2 + VOICES;

// How fast a moved setting is followed, in ms.
const EASE_MS: f32 = 20.0;

/// How many notes sound at once. A key struck again is its own valve
/// again, with whatever heat it kept.
pub const VOICES: usize = 8;

/// A key's heat is 0 cold and 1 at its working heat, as the heater
/// at 100% brings it. The heat meters run from nought to `SHOWN_HEAT`.
pub const SHOWN_HEAT: f64 = 1.4;

/// The heat under which a cathode emits nothing at all, and how
/// steeply its emission climbs from there to 1 at its working heat:
/// thermionic emission rises far faster than the heat does.
pub const DARK: f64 = 0.3;
/// `emission` works this power out as a root: change both.
pub const EMITS_AS: f64 = 1.5;

/// The most current the plate can have from a cathode at its working
/// heat, on the plate's own scale, where the curve itself has stopped
/// first: under it, a cathode not yet warm holds the swing low and flat
/// at the top.
pub const FULL_EMISSION: f64 = 1.2;

/// How much of what a cathode at its heat emits the valve draws at
/// rest. Once a cathode gives that much the valve has its whole pull
/// on a small swing; it is the tops of the swing, which ask for more,
/// that stay starved until the cathode is hotter.
pub const AT_REST: f64 = 0.15;

/// How far Supply at 100% sags each heater for every other heater on:
/// four keys held is a heater at 70% of what it would be alone.
pub const MOST_SAG: f64 = 0.15;

/// How much less a key at the softest touch is heated than one at
/// full, at Touch 100%.
pub const MOST_TOUCH: f64 = 0.35;

/// How hard a key at full velocity strikes its tank, so a key answers
/// at once with the ping of its tank, warm or not.
pub const STRIKE: f64 = 0.12;

/// How loud the valve is heard, before the velocity and the output.
pub const HEARD: f32 = 0.13;

// The grid's leak and charge: quick, so the loop holds steady and the
// heat alone decides how it swings.
const LEAK_S: f64 = 0.01;
const CHARGE_S: f64 = 0.002;

// Below this a released voice is silent and may be freed.
const QUIET: f32 = 1e-5;

// The lowest a tank is tuned: below this a key plays this.
const LOWEST_HZ: f32 = 20.0;

/// How much a cathode at `heat` emits, 1 at its working heat.
pub fn emission(heat: f64) -> f64 {
    // To the power of one and a half (`EMITS_AS`), as the thing times
    // its own root, which costs a fraction of a power on every sample
    // of every note.
    let x = ((heat - DARK) / (1.0 - DARK)).max(0.0);
    x * x.sqrt()
}

/// How hard the tank drives the grid at Regeneration `regen` (1 at the
/// edge for a valve at its heat) once the cathode is at `heat`: until
/// the cathode gives what the valve draws at rest its pull goes as the
/// root of what it emits, and then it has the whole of it.
pub fn drive(regen: f64, heat: f64) -> f64 {
    regen * (emission(heat) / AT_REST).min(1.0).sqrt()
}

/// The heat at which a key's valve can just hold a note up, for a
/// loop whose valve at its heat gives `gain` at its resting point: under
/// it a note rings out, over it the note carries itself. Infinite for
/// a loop that never can.
pub fn edge_heat(gain: f64) -> f64 {
    if gain <= 1.0 {
        return f64::INFINITY;
    }
    // drive = gain * (e / AT_REST)^(1/2) = 1, so e = AT_REST / gain^2.
    let e = AT_REST / (gain * gain);
    DARK + (1.0 - DARK) * e.powf(1.0 / EMITS_AS)
}

/// The heat a held key's heater brings it to: the Heater setting,
/// less for a softer key, and sagged by how many other heaters are on.
pub fn heated_to(heater: f64, touch: f64, velocity: f64, others: usize, supply: f64) -> f64 {
    let soft = 1.0 - MOST_TOUCH * touch * (1.0 - velocity);
    heater * soft / (1.0 + MOST_SAG * supply * others as f64)
}

/// One note: a key's valve, run at its own rate.
struct Voice {
    key: u8,
    sounding: bool,
    released: bool,
    pedalled: bool,
    velocity: f32,
    heat: f64,
    level: f32,
    lane: Oversampled<ValveLoop>,
    need: Need,
}

impl Voice {
    fn new(rate: f32, filters: Filters, index: usize) -> Self {
        let seed = 0x9E37_79B9u32.wrapping_mul(index as u32 + 1);
        Self {
            key: 0,
            sounding: false,
            released: false,
            pedalled: false,
            velocity: 0.0,
            heat: 0.0,
            level: 0.0,
            lane: Oversampled::new(rate, filters, ValveLoop::new(rate, seed)),
            need: Need::new(rate),
        }
    }

    fn reset(&mut self) {
        self.lane.reset(ValveLoop::reset);
        self.need.reset();
        self.sounding = false;
        self.level = 0.0;
    }

    fn tune(&mut self, s: &Settings) {
        let hz = hz_of(self.key);
        self.lane.each(|tube| {
            tube.set_note(hz, s.ring_ms);
            tube.set_grid(LEAK_S, CHARGE_S, s.shape.bias as f64);
            tube.set_tube(s.shape, s.turns);
        });
    }
}

/// The settings a voice reads, in their working terms.
#[derive(Clone, Copy)]
struct Settings {
    shape: TubeShape,
    turns: u8,
    heater: f64,
    warm_s: f64,
    cool_s: f64,
    supply: f64,
    regen: f64,
    ring_ms: f32,
    touch: f64,
    plate: f32,
}

fn hz_of(key: u8) -> f32 {
    (440.0 * 2f32.powf((key as f32 - 69.0) / 12.0)).max(LOWEST_HZ)
}

pub struct Kindling {
    rate: f32,
    rendering: bool,
    // Whether the filters for playing are the soonest there are, as the
    // setting stood when the plugin was last started.
    soon: bool,
    // Whether what a render at Best gets is what is played, as that
    // setting stood then.
    played: bool,
    render_best: bool,
    voices: Vec<Voice>,
    sustain: bool,
    output: Smooth,
    // Every key's heat as it was last left, and the sample it was left
    // at: a key with no voice cools on its own, worked out when it is
    // next struck, so no block size is heard in it.
    left: [(f64, u64); 128],
    now: u64,
}

impl Kindling {
    fn settings(block: &Block, rendering: bool, played: bool) -> Settings {
        let quality = quality(block.choice(OVERSAMPLING), block.choice(RENDER), rendering)
            .as_rendered(played);
        Settings {
            shape: TubeShape {
                stage: block.choice(TUBE_STAGE),
                bias: block.value(TUBE_BIAS) / 100.0,
                grid: block.value(TUBE_GRID) / 100.0,
                bloom: block.value(TUBE_BLOOM) / 100.0,
                feedback: block.value(TUBE_FEEDBACK) / 100.0,
                sag: block.value(TUBE_SAG) / 100.0,
                glow: block.value(TUBE_GLOW) / 100.0,
            },
            turns: match quality.best {
                true => RENDERING_TURNS,
                false => PLAYING_TURNS,
            },
            heater: block.value(HEATER) as f64 / 100.0,
            warm_s: block.value(WARM) as f64,
            cool_s: block.value(COOL) as f64,
            supply: block.value(SUPPLY) as f64 / 100.0,
            regen: block.value(REGEN) as f64 / 100.0,
            ring_ms: block.value(RING),
            touch: block.value(TOUCH) as f64 / 100.0,
            plate: block.value(PLATE) / 100.0,
        }
    }

    // A key's heat now, had it cooled on its own since it was left.
    fn kept(&self, key: u8, cool_s: f64) -> f64 {
        let (heat, at) = self.left[key as usize];
        let seconds = (self.now - at) as f64 / self.rate as f64;
        heat * (-seconds / cool_s).exp()
    }

    fn leave(&mut self, slot: usize) {
        let voice = &self.voices[slot];
        self.left[voice.key as usize] = (voice.heat, self.now);
    }

    fn hear(&mut self, data: [u8; 3], s: &Settings) {
        let (kind, key, value) = (data[0] & 0xF0, data[1] & 0x7F, data[2]);
        match (kind, value) {
            (0x90, v) if v > 0 => self.press(key, v, s),
            (0x80, _) | (0x90, _) => self.lift(key),
            (0xB0, _) if key == 64 => {
                self.sustain = value >= 64;
                if !self.sustain {
                    for voice in self.voices.iter_mut().filter(|v| v.pedalled) {
                        voice.released = true;
                        voice.pedalled = false;
                    }
                }
            }
            (0xB0, _) if key == 120 || key == 123 => {
                self.sustain = false;
                for voice in &mut self.voices {
                    voice.released = true;
                }
            }
            _ => {}
        }
    }

    fn press(&mut self, key: u8, velocity: u8, s: &Settings) {
        let same = self.voices.iter().position(|v| v.sounding && v.key == key);
        let free = || self.voices.iter().position(|v| !v.sounding);
        let quietest = || {
            (0..self.voices.len())
                .min_by(|&a, &b| self.voices[a].level.total_cmp(&self.voices[b].level))
                .unwrap_or(0)
        };
        let slot = same.or_else(free).unwrap_or_else(quietest);
        if slot >= self.voices.len() {
            return;
        }
        let fresh = !self.voices[slot].sounding || self.voices[slot].key != key;
        if fresh {
            if self.voices[slot].sounding {
                self.leave(slot);
            }
            let heat = self.kept(key, s.cool_s);
            let voice = &mut self.voices[slot];
            voice.reset();
            voice.heat = heat;
        }
        let voice = &mut self.voices[slot];
        voice.key = key;
        voice.tune(s);
        voice.sounding = true;
        voice.released = false;
        voice.pedalled = false;
        voice.velocity = velocity as f32 / 127.0;
        let strike = STRIKE * voice.velocity as f64;
        voice.lane.each(|tube| tube.strike(strike));
    }

    fn lift(&mut self, key: u8) {
        let sustain = self.sustain;
        for voice in self
            .voices
            .iter_mut()
            .filter(|v| v.sounding && v.key == key)
        {
            match sustain {
                true => voice.pedalled = true,
                false => voice.released = true,
            }
        }
    }
}

impl Plugin for Kindling {
    // Notes made by oscillators.
    const CATEGORY: kit::Category = kit::Category::Synth;
    const INFO: &'static Info = &Info {
        name: "Kindling",
        vendor: kit::VENDOR,
        url: "https://github.com/doesdev/daily-audio-plugin",
        description: "Every key switches on a valve, and the note is its warming",
        version: env!("CARGO_PKG_VERSION"),
        // Fixed for good: hosts save projects by these three.
        clap_id: "dev.doesdev.kindling",
        vst3_processor: [0x3BDD_F26B, 0x554F_4220, 0x79B7_518E, 0x9780_D577],
        vst3_controller: [0xE6C2_095F, 0xDD19_847C, 0xE649_2711, 0xAE8A_A19F],
        role: Role::Instrument,
        audio_in: 0,
        audio_out: 2,
        midi_in: true,
        midi_out: false,
        size: (900, 600),
        min_size: (675, 450),
    };

    // The ids are fixed for good too. A new setting takes the next id
    // and goes wherever it reads best; none is ever reused.
    const PARAMS: &'static [Param] = &[
        range(0, "heater", "Heater", "Heat", (60.0, 130.0, 100.0), "%")
            .decimals(0)
            .about("How hot a held key's cathode gets: under 100% a note never comes fully round"),
        range(1, "warm", "Warm", "Heat", (0.05, 8.0, 0.45), "s")
            .skew(3.0)
            .decimals(2)
            .about("How long a cold cathode takes to come up to its heat once its key is held"),
        range(2, "cool", "Cool", "Heat", (0.1, 20.0, 1.25), "s")
            .skew(3.0)
            .decimals(2)
            .about("How long a cathode takes to cool once its key is let go: the note lasts while it is warm"),
        range(3, "supply", "Supply", "Heat", (0.0, 100.0, 35.0), "%")
            .decimals(0)
            .about("How much every other key held sags the one supply the heaters share: a chord warms slower"),
        range(4, "regen", "Regeneration", "Valve", (110.0, 300.0, 170.0), "%")
            .decimals(0)
            .about("How hard the tank drives the valve: higher, and a note holds itself up at a cooler heat"),
        range(5, "ring", "Ring", "Valve", (5.0, 300.0, 30.0), "ms")
            .skew(3.0)
            .step(1.0)
            .decimals(0)
            .about("How long the tank rings on its own: the ping a key answers with before its valve is warm"),
        range(6, "touch", "Touch", "Keys", (0.0, 100.0, 50.0), "%")
            .decimals(0)
            .about("How much less a softer key heats its cathode: held soft, a note stays thin"),
        range(7, "plate", "Plate", "Valve", (0.0, 100.0, 60.0), "%")
            .decimals(0)
            .about("How much of the valve's own current is heard beside its tank: where the starving is heard most"),
        kit::output_level(8),
        kit::bypass(9),
        kit::tube_stage(10),
        kit::tube_bias(11),
        kit::tube_grid(12),
        kit::tube_bloom(13),
        kit::tube_feedback(14),
        kit::tube_sag(15),
        kit::tube_glow(16),
        kit::oversampling(17),
        kit::render_quality(18),
        kit::filters(37),
        kit::play_best(38),
    ];

    const METERS: &'static [Param] = &[
        meter(19, "level", "Out"),
        meter(20, "edge", "Edge").fraction(),
        meter(21, "key1", "Key 1").fraction(),
        meter(22, "key2", "Key 2").fraction(),
        meter(23, "key3", "Key 3").fraction(),
        meter(24, "key4", "Key 4").fraction(),
        meter(25, "key5", "Key 5").fraction(),
        meter(26, "key6", "Key 6").fraction(),
        meter(27, "key7", "Key 7").fraction(),
        meter(28, "key8", "Key 8").fraction(),
        meter(29, "heat1", "Heat 1").fraction(),
        meter(30, "heat2", "Heat 2").fraction(),
        meter(31, "heat3", "Heat 3").fraction(),
        meter(32, "heat4", "Heat 4").fraction(),
        meter(33, "heat5", "Heat 5").fraction(),
        meter(34, "heat6", "Heat 6").fraction(),
        meter(35, "heat7", "Heat 7").fraction(),
        meter(36, "heat8", "Heat 8").fraction(),
    ];

    const ASSETS: &'static [Asset] = &[
        ("/main.js", "text/javascript", include_str!("../ui/main.js")),
        ("/style.css", "text/css", include_str!("../ui/style.css")),
        ("/heat.js", "text/javascript", include_str!("../ui/heat.js")),
    ];

    fn new() -> Self {
        let mut me = Self {
            rate: 48_000.0,
            rendering: false,
            soon: false,
            played: false,
            render_best: true,
            voices: Vec::new(),
            sustain: false,
            output: Smooth::new(1.0, EASE_MS, 48_000.0),
            left: [(0.0, 0); 128],
            now: 0,
        };
        me.prepare(48_000.0, 512);
        me
    }

    fn rendering(&mut self, on: bool) {
        self.rendering = on;
    }

    // The steeper filters are later, so where When rendering stands
    // decides how late a render is.
    fn settle(&mut self, settings: &[f64]) {
        self.soon = Self::PARAMS[FILTERS].plain(settings[FILTERS]) > 0.5;
        self.played = Self::PARAMS[PLAYED].plain(settings[PLAYED]) > 0.5;
        let render = Self::PARAMS[RENDER].plain(settings[RENDER]);
        self.render_best = render.round() as usize == 0;
    }

    fn latency_key(settings: &[f64]) -> u32 {
        let render = Self::PARAMS[RENDER].plain(settings[RENDER]);
        let soon = (Self::PARAMS[FILTERS].plain(settings[FILTERS]) > 0.5) as u32;
        let played = (Self::PARAMS[PLAYED].plain(settings[PLAYED]) > 0.5) as u32;
        4 * ((render.round() as usize == 0) as u32) + 2 * played + soon
    }

    fn prepare(&mut self, rate: f32, _max_block: usize) {
        let at = |index: usize| Self::PARAMS[index].default as f32;
        self.rate = rate;
        let steep = self.played || self.rendering && self.render_best;
        let filters = Filters::of(steep, self.soon && !self.rendering);
        self.voices = (0..VOICES).map(|i| Voice::new(rate, filters, i)).collect();
        self.sustain = false;
        self.output = Smooth::new(db_to_gain(at(OUTPUT)), EASE_MS, rate);
        self.left = [(0.0, 0); 128];
        self.now = 0;
    }

    fn latency(&self) -> u32 {
        self.voices
            .first()
            .map_or(0, |v| v.lane.delay_of_made() as u32)
    }

    fn reset(&mut self) {
        self.voices.iter_mut().for_each(|v| {
            v.reset();
            v.heat = 0.0;
        });
        self.sustain = false;
        self.left = [(0.0, 0); 128];
        self.now = 0;
    }

    fn tail(&self) -> u32 {
        // The longest cooling, until a cathode at its hottest falls
        // under where any loop holds up, and the ring after it.
        (2.0 * 20.0 * self.rate) as u32 + self.latency()
    }

    fn process(&mut self, block: &mut Block) {
        let s = Self::settings(block, self.rendering, self.played);
        let output = db_to_gain(block.value(OUTPUT));
        let quality = quality(
            block.choice(OVERSAMPLING),
            block.choice(RENDER),
            self.rendering,
        )
        .as_rendered(self.played);
        let rate = self.rate as f64;
        let warming = 1.0 - (-1.0 / (s.warm_s * rate)).exp();
        let cooling = 1.0 - (-1.0 / (s.cool_s * rate)).exp();
        // Where the valve rests on its curve, and so where a loop can
        // just hold a note up.
        let gain = loop_gain(s.regen, s.shape.bias as f64, s.shape.grid, s.shape.stage);
        let edge = edge_heat(gain);
        for voice in self.voices.iter_mut().filter(|v| v.sounding) {
            voice.tune(&s);
        }

        let mut loudest = 0.0f32;
        let mut next_event = 0;
        for i in 0..block.frames() {
            while next_event < block.events.len() && block.events[next_event].offset as usize <= i {
                let data = block.events[next_event].data;
                self.hear(data, &s);
                next_event += 1;
            }
            // Every heater on the one supply: each sags the rest.
            let on = self
                .voices
                .iter()
                .filter(|v| v.sounding && !v.released)
                .count();
            let mut out = 0.0f32;
            let mut freed = [false; VOICES];
            for (slot, voice) in self.voices.iter_mut().enumerate() {
                if !voice.sounding {
                    continue;
                }
                voice.heat += match voice.released {
                    false => {
                        let to = heated_to(
                            s.heater,
                            s.touch,
                            voice.velocity as f64,
                            on.saturating_sub(1),
                            s.supply,
                        );
                        (to - voice.heat) * warming
                    }
                    true => -voice.heat * cooling,
                };
                let e = emission(voice.heat);
                let regen = drive(s.regen, voice.heat);
                let most = (FULL_EMISSION * e).max(1e-6);
                let log2 = match quality.rate {
                    Rate::Fixed(log2) => log2,
                    Rate::Auto => {
                        let inner = voice.lane.inner();
                        let x = regen as f32 * inner.swing() as f32;
                        voice.need.next(x, inner.reach(regen as f32))
                    }
                };
                let plate = s.plate;
                let made = voice.lane.next(0.0, regen as f32, log2, |tube, x, regen| {
                    tube.set_emission(most);
                    let swing = tube.next(x as f64, regen as f64) as f32;
                    let current = (tube.plate() / FULL_EMISSION) as f32;
                    swing * (1.0 - plate) + current * plate
                });
                let heard = made * HEARD * (0.4 + 0.6 * voice.velocity);
                out += heard;
                voice.level = made.abs().max(voice.level * 0.999);
                if voice.released && voice.level < QUIET && voice.heat < edge {
                    freed[slot] = true;
                }
            }
            for (slot, free) in freed.iter().enumerate() {
                if *free {
                    self.leave(slot);
                    self.voices[slot].sounding = false;
                }
            }
            self.now += 1;
            let out = out * self.output.next(output);
            loudest = loudest.max(out.abs());
            block.output(0)[i] = out;
            if block.outputs() > 1 {
                block.output(1)[i] = out;
            }
        }
        while next_event < block.events.len() {
            let data = block.events[next_event].data;
            self.hear(data, &s);
            next_event += 1;
        }
        block.meter(LEVEL, to_fraction(loudest));
        block.meter(EDGE, (edge / SHOWN_HEAT).clamp(0.0, 1.0));
        for (v, voice) in self.voices.iter().enumerate() {
            let (key, heat) = match voice.sounding {
                true => (voice.key.max(1) as f64 / 128.0, voice.heat / SHOWN_HEAT),
                false => (0.0, 0.0),
            };
            block.meter(KEYS_AT + v, key);
            block.meter(HEATS_AT + v, heat.clamp(0.0, 1.0));
        }
    }
}

kit_vst3::export!(Kindling);
kit_clap::export!(Kindling);
