//! Tickler: a superregenerative receiver tuned to a note, with the
//! track as what it receives. A valve keeps a tank ringing at the
//! pitch it is tuned to, pushed so hard that its grid charges and
//! chokes it: the tone dies, the charge leaks away and the tone builds
//! again, a few times a second (`kit_dsp::ValveLoop`, Quench's
//! oscillator). The track goes into that tank, so each build starts
//! from whatever of the track is at the tank's pitch rather than from
//! the valve's hiss: the more of it there, the sooner each pulse
//! comes, the same loudness elsewhere changes nothing, and enough of
//! it holds the tank up through the quench into a steady tone.
//!
//! Or the tank is quenched from outside, in time: a clock cuts the
//! valve off and lets it go again, so when each pulse comes is the
//! clock's, and how loud it gets before the next is the track's.
//!
//! The loop bends, so it runs through the kit's oversampler; the
//! track is mixed with it as late as the oversampler is.

use kit::level::{db_to_gain, peak, to_fraction};
use kit::{Asset, Block, Info, Param, Plugin, Rate, Role, list, meter, quality, range};
use kit_dsp::{
    Delay, Filters, Match, Need, Oversampled, PLAYING_TURNS, RENDERING_TURNS, Smooth, Svf,
    TubeShape, ValveLoop, quench_at, tank_q,
};

// Indexes into PARAMS, for `Block`.
pub const GAIN_IN: usize = 0;
pub const TUNED: usize = 1;
pub const REGEN: usize = 2;
pub const LEAK: usize = 3;
pub const CHARGE: usize = 4;
pub const RING: usize = 5;
pub const SPREAD: usize = 6;
pub const TIE: usize = 7;
pub const MIX: usize = 8;
pub const OUTPUT: usize = 9;
pub const BYPASS: usize = 10;
pub const MATCH: usize = 11;
pub const OVERSAMPLING: usize = 12;
pub const RENDER: usize = 13;
pub const LEVEL_LINK: usize = 14;
pub const TUBE_STAGE: usize = 15;
pub const TUBE_BIAS: usize = 16;
pub const TUBE_GRID: usize = 17;
pub const TUBE_BLOOM: usize = 18;
pub const TUBE_FEEDBACK: usize = 19;
pub const TUBE_SAG: usize = 20;
pub const TUBE_GLOW: usize = 21;
pub const FILTERS: usize = 22;
pub const PLAYED: usize = 23;
pub const QUENCH: usize = 24;
pub const ROUNDS: usize = 25;
// Indexes into METERS.
pub const LEVEL: usize = 0;
pub const INPUT: usize = 1;
/// How deep the grid's capacitor is charged, 0 to 1 of `SHOWN_CHARGE`.
pub const CHARGED: usize = 2;
/// How far the tank swings, 0 to 1 of `SHOWN_SWING`.
pub const SWING: usize = 3;
/// How much of the sound is at the tank's pitch, as a level.
pub const HEARD: usize = 4;

/// How much of the sound reaches the tank: at an Input of 0 dB, a
/// track at full scale at the tank's pitch puts a tenth of a full
/// swing into it a sample, which is enough to hold it up; one 30 dB
/// down, at a typical level, makes each pulse come about half again
/// as soon as the hiss alone would.
pub const AERIAL: f32 = 0.3;

/// How loud the tank is heard: a full swing of the tank is this much
/// of full scale, before the Mix.
pub const HEARD_AT: f32 = 0.35;

/// How deep a charge and how loud a swing the meters go to.
pub const SHOWN_CHARGE: f32 = 3.0;
pub const SHOWN_SWING: f32 = 1.5;

/// How far apart Spread 100% sets the leaks: the right one this much
/// longer than the left. As Quench has it.
pub const MOST_SPREAD: f32 = 0.5;

/// How long Tie takes to share one charge between the two sides at
/// 50%, in ms. At 100% they are one capacitor; at 0% two.
pub const TIE_MS: f32 = 30.0;

/// What quenches the tank: its own grid, a clock of so many rounds a
/// second, or a note of the host's tempo, each as long in quarter notes.
pub const NOTES: [f64; 8] = [0.0, 0.0, 1.0, 0.5, 1.0 / 3.0, 0.25, 1.0 / 6.0, 0.125];
pub const ITS_OWN: usize = 0;

/// The slowest and the quickest a clock quenches, in rounds a second.
const SLOWEST: f64 = 0.25;
const QUICKEST: f64 = 60.0;

/// How many rounds a second the tank is quenched from outside: by a
/// note of the host's tempo, or with none told by `by_hand`; nothing
/// where it is left to its own grid.
pub fn rounds_hz(quench: usize, by_hand: f64, tempo: Option<f64>) -> Option<f64> {
    let note = NOTES[quench.min(NOTES.len() - 1)];
    let hz = match tempo {
        _ if quench == ITS_OWN => return None,
        Some(bpm) if note > 0.0 && bpm.is_finite() && bpm > 0.0 => bpm / 60.0 / note,
        _ => by_hand,
    };
    Some(hz.clamp(SLOWEST, QUICKEST))
}

/// How far through its round the clock is on the note itself: a valve
/// driven as hard as Tickler starts comes over its edge about a sixth of
/// a round before it is let go furthest, so the pulse begins on the note.
pub const ON_THE_NOTE: f64 = 0.35;

/// How far through its round a clock is `beats` quarter notes into the
/// song.
pub fn turn_at(quench: usize, beats: f64) -> Option<f64> {
    let note = NOTES[quench.min(NOTES.len() - 1)];
    (note > 0.0 && beats.is_finite()).then(|| (beats / note + ON_THE_NOTE).rem_euclid(1.0))
}

/// With nothing coming in for this long, the valve is let go, and it
/// takes as long again to cool: a track that stops leaves no pulse
/// running on its own.
pub const IDLE_S: f32 = 0.5;

/// What counts as nothing coming in: 90 dB under full scale.
pub const NOTHING: f32 = 3.2e-5;

// How fast a moved level is followed, in ms.
const EASE_MS: f32 = 20.0;
// The most a sample can come out at: 18 dB over full scale.
const CEILING: f32 = 8.0;

/// How sharply the tank is tuned at `hz` for a ring of `ring_ms`: the
/// kit's own sum, said here so the picture's is held to it.
pub fn tuned_q(ring_ms: f32, hz: f32) -> f32 {
    tank_q(ring_ms as f64, hz as f64) as f32
}

pub struct Tickler {
    rate: f32,
    rendering: bool,
    // Whether the filters for playing are the soonest there are, as the
    // setting stood when the plugin was last started.
    soon: bool,
    // Whether what a render at Best gets is what is played, as that
    // setting stood then.
    played: bool,
    // A tank a side, each run at whatever rate the valve needs. On the
    // heap: they are large, and are made on a stack that is the host's.
    sides: [Box<Oversampled<ValveLoop>>; 2],
    needs: [Need; 2],
    // The sound as it came, as late as the loop, for the Mix.
    waiting: [Delay; 2],
    // What of the sound is at the tank's pitch, for the meter alone.
    ears: [Svf; 2],
    matcher: Match,
    gain_in: Smooth,
    mix: Smooth,
    output: Smooth,
    // How hard the valve is run now, 0 to 1, and how long nothing has
    // come in, in samples.
    power: f32,
    idle: f32,
    // How far through its round the clock is, and how far the clock has
    // taken over from the grid's own quench: eased, so turning to it and
    // back is no click.
    turn: f64,
    clocked: Smooth,
    rounds: f64,
}

impl Tickler {
    fn shape(block: &Block) -> TubeShape {
        TubeShape {
            stage: block.choice(TUBE_STAGE),
            bias: block.value(TUBE_BIAS) / 100.0,
            grid: block.value(TUBE_GRID) / 100.0,
            bloom: block.value(TUBE_BLOOM) / 100.0,
            feedback: block.value(TUBE_FEEDBACK) / 100.0,
            sag: block.value(TUBE_SAG) / 100.0,
            glow: block.value(TUBE_GLOW) / 100.0,
        }
    }
}

impl Plugin for Tickler {
    // A tuned tone the track rings and pulses: a filter's kind of
    // thing more than a tremolo's.
    const CATEGORY: kit::Category = kit::Category::Filter;
    const INFO: &'static Info = &Info {
        name: "Tickler",
        vendor: kit::VENDOR,
        url: "https://github.com/doesdev/daily-audio-plugin",
        description: "A valve that pulses sooner the more the track plays its note",
        version: env!("CARGO_PKG_VERSION"),
        // Fixed for good: hosts save projects by these three.
        clap_id: "dev.doesdev.tickler",
        vst3_processor: [0xFE19_D086, 0xAD93_4D75, 0xE616_7DC3, 0xFF1F_EA37],
        vst3_controller: [0xC49A_FA62, 0x49A6_95E6, 0x8E19_0263, 0x7113_0499],
        role: Role::Effect,
        audio_in: 2,
        audio_out: 2,
        midi_in: false,
        midi_out: false,
        size: (860, 600),
        min_size: (645, 450),
    };

    // The ids are fixed for good too. A new setting takes the next id
    // and goes wherever it reads best; none is ever reused. The
    // oscillator's keys are Quench's, which means the same by them.
    const PARAMS: &'static [Param] = &[
        kit::input_level(0),
        range(1, "tuned", "Tuned to", "Tank", (40.0, 2000.0, 220.0), "Hz")
            .skew(3.0)
            .step(1.0)
            .decimals(0)
            .about("The note the tank rings at: the more of the track at this pitch, the sooner each pulse comes"),
        range(2, "regen", "Regeneration", "Tank", (50.0, 800.0, 500.0), "%")
            .decimals(0)
            .about("How hard the tank drives the valve's grid: under 100% it only rings with the track; well over, it chokes itself and builds again"),
        range(3, "leak", "Leak", "Grid", (5.0, 2000.0, 150.0), "ms")
            .skew(3.0)
            .step(1.0)
            .decimals(0)
            .about("How long the grid's charge takes to leak away: the pulses' own pace, before the track hurries them"),
        range(4, "charge", "Charge", "Grid", (0.2, 50.0, 2.0), "ms")
            .skew(3.0)
            .step(0.1)
            .decimals(1)
            .about("How fast the grid charges once the swing drives it past where it conducts: short, and each pulse is cut off sharply"),
        range(5, "ring", "Ring", "Tank", (3.0, 300.0, 15.0), "ms")
            .skew(3.0)
            .step(1.0)
            .decimals(0)
            .about("How long the tank rings on its own: longer is a narrower tuning, and pulses that swell more slowly"),
        range(6, "spread", "Spread", "Stereo", (0.0, 100.0, 20.0), "%")
            .decimals(0)
            .about("How much longer the right side's leak is than the left's: their pulses drift apart"),
        range(7, "tie", "Tie", "Stereo", (0.0, 100.0, 60.0), "%")
            .decimals(0)
            .about("How much the two sides share one grid capacitor: tied, they choke as one"),
        Param {
            default: 50.0,
            ..kit::mix(8)
        },
        kit::output_level(9),
        kit::bypass(10),
        kit::level_match(11),
        kit::oversampling(12),
        kit::render_quality(13),
        kit::level_link(14),
        kit::tube_stage(15),
        kit::tube_bias(16),
        kit::tube_grid(17),
        kit::tube_bloom(18),
        kit::tube_feedback(19),
        kit::tube_sag(20),
        kit::tube_glow(21),
        kit::filters(27),
        kit::play_best(28),
        list(
            29,
            "quench",
            "Quench",
            "Grid",
            &["Its own", "Timed", "1/4", "1/8", "1/8T", "1/16", "1/16T", "1/32"],
            ITS_OWN,
        )
        .about("What cuts each pulse off: its own grid, or a clock, so the pulses keep time and how loud each gets is the track's doing"),
        range(30, "rounds", "Rounds", "Grid", (0.5, 60.0, 8.0), "Hz")
            .skew(2.5)
            .step(0.1)
            .decimals(1)
            .about("How many times a second the clock cuts it off, with Quench at Timed, or at a note while the host tells no tempo"),
    ];

    const METERS: &'static [Param] = &[
        meter(22, "level", "Out"),
        meter(23, "input", "In"),
        meter(24, "charged", "Charge").fraction(),
        meter(25, "swing", "Swing").fraction(),
        meter(26, "heard", "At its pitch"),
    ];

    const ASSETS: &'static [Asset] = &[
        ("/main.js", "text/javascript", include_str!("../ui/main.js")),
        ("/style.css", "text/css", include_str!("../ui/style.css")),
        (
            "/tickler.js",
            "text/javascript",
            include_str!("../ui/tickler.js"),
        ),
    ];

    fn new() -> Self {
        let mut me = Self {
            rate: 48_000.0,
            rendering: false,
            soon: false,
            played: false,
            sides: std::array::from_fn(|_| {
                Box::new(Oversampled::new(
                    48_000.0,
                    false,
                    ValveLoop::new(48_000.0, 1),
                ))
            }),
            needs: [Need::new(48_000.0); 2],
            waiting: std::array::from_fn(|_| Delay::new(1)),
            ears: [Svf::new(48_000.0); 2],
            matcher: Match::new(48_000.0),
            gain_in: Smooth::new(1.0, EASE_MS, 48_000.0),
            mix: Smooth::new(0.5, EASE_MS, 48_000.0),
            output: Smooth::new(1.0, EASE_MS, 48_000.0),
            power: 0.0,
            idle: 0.0,
            turn: 0.0,
            clocked: Smooth::new(0.0, EASE_MS, 48_000.0),
            rounds: 8.0,
        };
        me.prepare(48_000.0, 512);
        me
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

    fn prepare(&mut self, rate: f32, _max_block: usize) {
        let at = |index: usize| Self::PARAMS[index].default as f32;
        self.rate = rate;
        let filters = Filters::of(self.rendering || self.played, self.soon);
        // Each side hears its own hiss, so two sides set alike still
        // build a little apart until Tie joins them.
        self.sides = std::array::from_fn(|side| {
            Box::new(Oversampled::new(
                rate,
                filters,
                ValveLoop::new(rate, 0x9E37_79B9u32.wrapping_mul(side as u32 + 1)),
            ))
        });
        self.needs = [Need::new(rate); 2];
        let late = self.sides[0].delay();
        self.waiting = std::array::from_fn(|_| Delay::new(late + 1));
        self.ears = [Svf::new(rate); 2];
        self.matcher = Match::new(rate);
        self.gain_in = Smooth::new(db_to_gain(at(GAIN_IN)), EASE_MS, rate);
        self.mix = Smooth::new(at(MIX) / 100.0, EASE_MS, rate);
        self.output = Smooth::new(db_to_gain(at(OUTPUT)), EASE_MS, rate);
        self.power = 0.0;
        self.idle = 0.0;
        self.turn = 0.0;
        self.clocked = Smooth::new(0.0, EASE_MS, rate);
    }

    // The oversampler is late by the same at every rate.
    fn latency(&self) -> u32 {
        self.sides[0].delay() as u32
    }

    fn reset(&mut self) {
        self.sides
            .iter_mut()
            .for_each(|s| s.reset(ValveLoop::restart));
        self.needs.iter_mut().for_each(Need::reset);
        self.waiting.iter_mut().for_each(Delay::reset);
        self.ears.iter_mut().for_each(Svf::reset);
        self.power = 0.0;
        self.idle = 0.0;
        self.turn = 0.0;
    }

    fn tail(&self) -> u32 {
        // Idle, then cooling, then the longest ring.
        ((2.0 * IDLE_S + 0.5) * self.rate) as u32 + self.latency()
    }

    fn process(&mut self, block: &mut Block) {
        let rate = self.rate;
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
        let turns = match quality.best {
            true => RENDERING_TURNS,
            false => PLAYING_TURNS,
        };
        let shape = Self::shape(block);
        let tuned = block.value(TUNED).min(0.45 * rate);
        let ring = block.value(RING);
        let regen = block.value(REGEN) as f64 / 100.0;
        let leak_s = block.value(LEAK) as f64 * 1e-3;
        let charge_s = block.value(CHARGE) as f64 * 1e-3;
        let spread = block.value(SPREAD) / 100.0;
        let tie = match block.value(TIE) / 100.0 {
            t if t >= 1.0 => 1.0,
            t if t <= 0.0 => 0.0,
            t => {
                let ms = TIE_MS * (1.0 - t) / t;
                1.0 - (-1.0 / (ms * 1e-3 * rate)).exp() as f64
            }
        };
        // The clock, in step with the song where it is one of its notes.
        let quench = block.choice(QUENCH);
        let rounds = rounds_hz(quench, block.value(ROUNDS) as f64, block.transport.tempo);
        let clocked = rounds.is_some() as u8 as f32;
        self.rounds = rounds.unwrap_or(self.rounds);
        if let Some(turn) = block.transport.beats.and_then(|at| turn_at(quench, at))
            && block.transport.playing
        {
            self.turn = turn;
        }
        let on = self.rounds / rate as f64;
        // Spread has the right side's round come later as well.
        let later = [0.0, (MOST_SPREAD * spread) as f64];
        for (side, lane) in self.sides.iter_mut().enumerate() {
            let leak = leak_s * (1.0 + (MOST_SPREAD * spread * side as f32) as f64);
            lane.each(|tank| {
                tank.set_note(tuned, ring);
                tank.set_grid(leak, charge_s, shape.bias as f64);
                tank.set_tube(shape, turns);
            });
        }
        let q = tuned_q(ring, tuned);
        self.ears.iter_mut().for_each(|ear| ear.set(tuned, q));
        let late = self.sides[0].delay();
        // How fast the valve cools once the track has stopped.
        let cooling = (-6.9 / (IDLE_S * rate)).exp();
        let idle_after = IDLE_S * rate;

        let mut heard = 0.0f32;
        for ch in 0..block.inputs() {
            heard = heard.max(peak(block.input(ch)));
        }
        let (mut swung, mut at_pitch) = (0.0f32, 0.0f32);
        let sides = block.outputs().min(2);
        let ins = block.inputs().max(1);
        for i in 0..block.frames() {
            let (gain_in, output) = (self.gain_in.next(gain_in), self.output.next(output));
            let mix = self.mix.next(mix);
            let came: [f32; 2] = std::array::from_fn(|ch| {
                block.input(ch.min(ins - 1)).get(i).copied().unwrap_or(0.0)
            });
            // The valve is run while the track plays, and let go once
            // it has been silent for a while.
            match came[0].abs().max(came[1].abs()) > NOTHING {
                true => {
                    self.idle = 0.0;
                    self.power = 1.0;
                }
                false => {
                    self.idle += 1.0;
                    if self.idle > idle_after {
                        self.power *= cooling;
                    }
                }
            }
            let regen = (regen * self.power as f64) as f32;
            let clocked = self.clocked.next(clocked) as f64;
            if clocked > 0.0 {
                self.turn = (self.turn + on).fract();
                for (lane, later) in self.sides.iter_mut().zip(later) {
                    let down = clocked * quench_at(self.turn - later);
                    lane.each(|tank| tank.set_quench(down));
                }
            }
            let (mut into_match, mut made) = (0.0, 0.0);
            let mut outs = [0.0f32; 2];
            for (ch, out) in outs.iter_mut().enumerate().take(sides) {
                let x = came[ch] * gain_in;
                at_pitch = at_pitch.max(self.ears[ch].next(came[ch]).band.abs() / q);
                let lane = &mut self.sides[ch];
                let log2 = match quality.rate {
                    Rate::Fixed(log2) => log2,
                    Rate::Auto => {
                        let inner = lane.inner();
                        let drive = regen * inner.swing() as f32;
                        self.needs[ch].next(drive, inner.reach(regen))
                    }
                };
                let swing = lane.next(x * AERIAL, regen, log2, |tank, x, regen| {
                    tank.next(x as f64, regen as f64) as f32
                });
                swung = swung.max(swing.abs());
                let made_here = swing * HEARD_AT;
                // What the tank is mixed with waits as long as it is
                // late.
                let waiting = &mut self.waiting[ch];
                waiting.write(x);
                let dry = waiting.read(late as f32 + 1.0);
                *out = dry + (made_here - dry) * mix;
                // Matched to the sound as it came, before it was
                // pushed in.
                let unpushed = dry / gain_in.max(1e-6);
                into_match += self.matcher.came(ch, unpushed);
                made += self.matcher.made(ch, *out);
            }
            // The two sides' capacitors, joined by Tie.
            if tie > 0.0 {
                let mean = 0.5 * (self.sides[0].inner().charge + self.sides[1].inner().charge);
                for lane in &mut self.sides {
                    lane.each(move |tank| tank.charge += tie * (mean - tank.charge));
                }
            }
            let gain = self.matcher.next(into_match, made, matching) * output;
            for (ch, out) in outs.iter().enumerate().take(sides) {
                block.output(ch)[i] = (out * gain).clamp(-CEILING, CEILING);
            }
        }
        let mut loudest = 0.0f32;
        for ch in 0..block.outputs() {
            loudest = loudest.max(peak(block.output(ch)));
        }
        let charge = -0.5 * (self.sides[0].inner().charge + self.sides[1].inner().charge);
        block.meter(INPUT, to_fraction(heard));
        block.meter(LEVEL, to_fraction(loudest));
        block.meter(HEARD, to_fraction(at_pitch));
        block.meter(
            CHARGED,
            (charge as f32 / SHOWN_CHARGE).clamp(0.0, 1.0) as f64,
        );
        block.meter(SWING, (swung / SHOWN_SWING).clamp(0.0, 1.0) as f64);
    }
}

kit_vst3::export!(Tickler);
kit_clap::export!(Tickler);
