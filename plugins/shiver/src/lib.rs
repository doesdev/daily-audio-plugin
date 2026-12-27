//! Shiver: a valve whose grid shivers. A preamp valve's grid is a fine
//! wire, and in a vacuum nothing damps it: the loudspeaker the valve
//! feeds shakes it, it rings at a few kilohertz, and as it moves the
//! valve's gain moves with it. That is microphony. Here the sound
//! going out is the loudspeaker, so the ring follows the music, and
//! past a point the ring holds itself up and the valve howls.

use kit::level::{db_to_gain, peak, to_fraction};
use kit::{Asset, Block, Info, Param, Plugin, Rate, Role, meter, quality, range};
use kit_dsp::{
    BandMix, Bands, Delay, Filters, Follow, Match, Need, Oversampled, PLAYING_TURNS,
    RENDERING_TURNS, Smooth, Svf, Tube, TubeShape,
};

// Indexes into PARAMS, for `Block`.
pub const SHAKE: usize = 0;
pub const PITCH: usize = 1;
pub const RING: usize = 2;
pub const SWAY: usize = 3;
pub const PING: usize = 4;
pub const SPREAD: usize = 5;
pub const MIX: usize = 6;
pub const OUTPUT: usize = 7;
pub const BYPASS: usize = 8;
pub const MATCH: usize = 9;
pub const KEY: usize = 10;
pub const TUBE_STAGE: usize = 11;
pub const TUBE_BIAS: usize = 12;
pub const TUBE_GRID: usize = 13;
pub const TUBE_BLOOM: usize = 14;
pub const TUBE_FEEDBACK: usize = 15;
pub const TUBE_SAG: usize = 16;
pub const TUBE_GLOW: usize = 17;
pub const OVERSAMPLING: usize = 18;
pub const RENDER: usize = 19;
pub const GAIN_IN: usize = 20;
pub const LEVEL_LINK: usize = 21;
pub const BANDS: usize = 22;
pub const KEY_OF: usize = 34;
pub const KEY_FROM: usize = 35;
pub const KEY_TO: usize = 36;
pub const KEY_HEAR: usize = 37;
pub const FILTERS: usize = 38;
pub const PLAYED: usize = 39;
// Indexes into METERS.
pub const INPUT: usize = 0;
pub const LEVEL: usize = 1;
pub const WIRE: usize = 2;

// How fast a moved setting is followed, in ms.
const EASE_MS: f32 = 20.0;

/// The wire's three ways of bending: each one's pitch against the
/// first, and how much of it the wire's movement carries. The pitches
/// are those of a wire clamped at both ends (a beam's 1, 2.76, 5.40),
/// which is how a grid's half-turn is held between its two rods.
pub const MODES: [(f32, f32); 3] = [(1.0, 1.0), (2.756, 0.5), (5.404, 0.25)];

/// How far apart Spread 100% sets the two sides' wires: the right one
/// rings this much higher than the left. Two valves of one type are
/// commonly further apart than this; any more and the two sides stop
/// sounding like one sound.
pub const MOST_SPREAD: f32 = 0.12;

/// How far a wire moving its full travel moves the valve's gain at
/// Sway 100%: all the way, from nothing to twice. At the default of
/// half that, a hit pulls the notes after it by half either way.
pub const MOST_SWAY: f32 = 1.0;

/// What the wire's movement puts on the grid at Ping 100%, on the
/// valve's own scale, for each unit it moves: small, since the wire
/// moves far further than the gain can follow.
pub const MOST_PING: f32 = 0.006_25;

/// How far the wire can travel, on the scale `MOST_PING` counts: it
/// meets the end of it gently. A howl is held there, so at Ping 100%
/// it stands at most about -18 dB, under the music and not over it.
pub const MOST_TRAVEL: f32 = 20.0;

/// How hard the loudspeaker shakes the wire at Shake 100%: a hit near
/// full scale throws the gain as far as it goes. With `MOST_PING` it
/// sets where the loop holds itself up: at Shake and Ping both full
/// the loop gives back two and a half times what it takes.
pub const MOST_SHAKE: f32 = 400.0;

/// How far the loudspeaker is from the valve, in ms: half a metre, as
/// across a cabinet. Never less than the valve's own lateness.
pub const SPEAKER_MS: f32 = 1.5;

/// The longest Ring, in seconds, for the tail.
const LONGEST_RING: f32 = 4.0;

/// The pitch of `mode` (0 to 2) of the wire on `side` (0 left, 1
/// right) at Pitch `pitch` Hz and Spread `spread` (0 to 1).
pub fn mode_hz(pitch: f32, spread: f32, side: usize, mode: usize) -> f32 {
    let apart = if side == 1 {
        1.0 + MOST_SPREAD * spread
    } else {
        1.0
    };
    pitch * apart * MODES[mode].0
}

/// What the loop gives back for what it takes, at the wire's own
/// pitch, at Shake `shake` and Ping `ping` (each 0 to 1): from the
/// loudspeaker to the wire, the wire to the grid, and back out of the
/// valve. At one or more a ring holds itself up and the valve howls.
pub fn loop_gain(shake: f32, ping: f32) -> f32 {
    shake * MOST_SHAKE * ping * MOST_PING
}

/// How long a ring at `ring` seconds takes to fall by 60 dB once the
/// loop is closed at `gain` (under one): the loop gives back part of
/// what the wire loses, so it rings on longer. Infinite at one or
/// more.
pub fn rings_for(ring: f32, gain: f32) -> f32 {
    if gain >= 1.0 {
        f32::INFINITY
    } else {
        ring / (1.0 - gain)
    }
}

/// The grid wire of one valve: three ways of bending, each a ringing
/// filter whose peak passes what shakes it at one to one, so that the
/// loop's gain is the same at every Ring.
#[derive(Clone, Copy)]
pub struct Wire {
    modes: [Svf; 3],
    weights: [f32; 3],
    // Each filter's damping: its band output times this peaks at one.
    norms: [f32; 3],
}

impl Wire {
    pub fn new(rate: f32) -> Self {
        Self {
            modes: [Svf::new(rate); 3],
            weights: [0.0; 3],
            norms: [0.0; 3],
        }
    }

    pub fn reset(&mut self) {
        self.modes.iter_mut().for_each(Svf::reset);
    }

    /// Tunes it, once a block: Pitch and Spread as `mode_hz` has them,
    /// ringing for `ring` seconds to fall 60 dB. A higher bend loses
    /// its energy faster, as its own count of swings says. A bend
    /// above what the rate can carry is left out.
    pub fn tune(&mut self, rate: f32, pitch: f32, spread: f32, side: usize, ring: f32) {
        for (mode, (&(ratio, weight), svf)) in MODES.iter().zip(&mut self.modes).enumerate() {
            let hz = mode_hz(pitch, spread, side, mode);
            let lasts = ring / ratio;
            // A ring of T60 seconds is a resonance of Q = pi f T60 / ln 1000.
            let q = std::f32::consts::PI * hz * lasts / 1000f32.ln();
            svf.set(hz, q.max(0.5));
            self.norms[mode] = 1.0 / q.max(0.5);
            self.weights[mode] = if hz < rate * 0.45 { weight } else { 0.0 };
        }
    }

    /// One sample: `shaken` is what shakes it. Answers with how far
    /// the wire has moved.
    #[inline]
    pub fn next(&mut self, shaken: f32) -> f32 {
        let mut moved = 0.0;
        for mode in 0..3 {
            let band = self.modes[mode].next(shaken).band;
            moved += band * self.norms[mode] * self.weights[mode];
        }
        moved
    }
}

/// How far a wire that has moved `wire` has closed or opened the gap
/// to the cathode, from nought to one either way: the gap can only
/// close so far, however hard the wire is thrown.
#[inline]
pub fn travel(wire: f32) -> f32 {
    wire.tanh()
}

/// One sample into the valve: the sound `x` with the valve's gain
/// moved by a wire that has moved `wire`, at Sway `sway` and Ping
/// `ping` (each 0 to 1), and the wire's own voltage beside it. A ring
/// held up by the loop grows until the wire meets the end of its
/// travel.
#[inline]
pub fn into_grid(x: f32, wire: f32, sway: f32, ping: f32) -> f32 {
    let voltage = MOST_TRAVEL * (wire / MOST_TRAVEL).tanh();
    x * (1.0 + MOST_SWAY * sway * travel(wire)) + MOST_PING * ping * voltage
}

pub struct Shiver {
    rate: f32,
    // The Mix, plain or by band, and what it was last settled to.
    bands: Bands,
    band_start: BandMix,
    output: Smooth,
    gain_in: Smooth,
    shake: Smooth,
    sway: Smooth,
    ping: Smooth,
    matcher: Match,
    follow: Follow,
    rendering: bool,
    // Whether the filters for playing are the soonest there are, as the
    // setting stood when the plugin was last started.
    soon: bool,
    // Whether what a render at Best gets is what is played, as that
    // setting stood then.
    played: bool,
    // One valve and one wire a side. Each valve runs at whatever rate
    // keeps what it adds from folding back, and comes out late by a
    // fixed count, so what it is mixed with waits that long too.
    valves: [Oversampled<Tube>; 2],
    needs: [Need; 2],
    wires: [Wire; 2],
    waiting: [Delay; 2],
    // What each side's valve put out, on its way back to the wire.
    speakers: [Delay; 2],
    moved: [f32; 2],
}

impl Plugin for Shiver {
    // A valve's saturation, and what shakes it.
    const CATEGORY: kit::Category = kit::Category::Distortion;
    const INFO: &'static Info = &Info {
        name: "Shiver",
        vendor: kit::VENDOR,
        url: "https://github.com/doesdev/daily-audio-plugin",
        description: "A valve whose grid is shaken by its own loudspeaker",
        version: env!("CARGO_PKG_VERSION"),
        // Fixed for good: hosts save projects by these three.
        clap_id: "dev.doesdev.shiver",
        vst3_processor: [0x102D_E226, 0x4908_3AAE, 0x948D_A695, 0x8EE9_4BE5],
        vst3_controller: [0x42D1_6AC5, 0x5406_E4D3, 0xFC9D_3A6F, 0x5E6A_96E0],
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
        range(0, "shake", "Shake", "Wire", (0.0, 100.0, 50.0), "%")
            .decimals(0)
            .about("How hard the sound coming out shakes the valve's grid wire"),
        range(1, "pitch", "Pitch", "Wire", (300.0, 8000.0, 2800.0), "Hz")
            .skew(2.5)
            .step(1.0)
            .decimals(0)
            .about("Where the grid wire rings: its first bend, with two higher above it"),
        range(2, "ring", "Ring", "Wire", (0.02, 4.0, 0.4), "s")
            .skew(3.0)
            .step(0.01)
            .decimals(2)
            .about("How long the wire rings once shaken, to fall 60 dB, with the loop open"),
        range(3, "sway", "Sway", "Wire", (0.0, 100.0, 50.0), "%")
            .decimals(0)
            .about("How far the wire's movement moves the valve's gain: a shimmer on every note"),
        range(4, "ping", "Ping", "Wire", (0.0, 100.0, 40.0), "%")
            .decimals(0)
            .about("How much of the wire's own ring is heard, and how much it feeds back"),
        range(5, "spread", "Spread", "Wire", (0.0, 100.0, 30.0), "%")
            .decimals(0)
            .about("How far apart the two sides' wires ring: the right one higher"),
        kit::mix(6),
        kit::output_level(7),
        kit::bypass(8),
        kit::level_match(9),
        kit::key(10),
        kit::tube_stage(11),
        kit::tube_bias(12),
        kit::tube_grid(13),
        kit::tube_bloom(14),
        kit::tube_feedback(15),
        kit::tube_sag(16),
        kit::tube_glow(17),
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
        kit::key_of(37),
        kit::key_from(38),
        kit::key_to(39),
        kit::key_hear(40),
        kit::filters(41),
        kit::play_best(42),
    ];

    // A sidechain: another track can shake the wire.
    const KEY_IN: u32 = 2;
    const METERS: &'static [Param] = &[
        meter(34, "input", "In"),
        meter(35, "level", "Out"),
        meter(36, "wire", "Wire").fraction(),
    ];

    const ASSETS: &'static [Asset] = &[
        ("/main.js", "text/javascript", include_str!("../ui/main.js")),
        ("/style.css", "text/css", include_str!("../ui/style.css")),
        ("/grid.js", "text/javascript", include_str!("../ui/grid.js")),
    ];

    fn new() -> Self {
        let rate = 48_000.0;
        Self {
            rate,
            bands: Bands::new(48_000.0, 0),
            band_start: BandMix::plain(1.0),
            output: Smooth::new(1.0, EASE_MS, rate),
            gain_in: Smooth::new(1.0, EASE_MS, rate),
            shake: Smooth::new(0.0, EASE_MS, rate),
            sway: Smooth::new(0.0, EASE_MS, rate),
            ping: Smooth::new(0.0, EASE_MS, rate),
            matcher: Match::new(rate),
            follow: Follow::new(rate),
            rendering: false,
            soon: false,
            played: false,
            valves: std::array::from_fn(|_| Oversampled::new(rate, false, Tube::new(rate))),
            needs: [Need::new(rate); 2],
            wires: [Wire::new(rate); 2],
            waiting: std::array::from_fn(|_| Delay::new(1)),
            speakers: std::array::from_fn(|_| Delay::new(1)),
            moved: [0.0; 2],
        }
    }

    fn rendering(&mut self, on: bool) {
        self.rendering = on;
    }

    fn latency(&self) -> u32 {
        (self.valves[0].delay() + self.bands.delay()) as u32
    }

    // A ring held up by the loop never ends; one that is not lasts at
    // most a few times the longest Ring.
    fn tail(&self) -> u32 {
        (LONGEST_RING * 2.0 * self.rate) as u32 + self.latency()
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
        self.shake = Smooth::new(at(SHAKE) / 100.0, EASE_MS, rate);
        self.sway = Smooth::new(at(SWAY) / 100.0, EASE_MS, rate);
        self.ping = Smooth::new(at(PING) / 100.0, EASE_MS, rate);
        self.matcher = Match::new(rate);
        self.follow = Follow::new(rate);
        self.valves = std::array::from_fn(|_| {
            Oversampled::new(
                rate,
                Filters::of(self.rendering || self.played, self.soon),
                Tube::new(rate),
            )
        });
        self.needs = [Need::new(rate); 2];
        self.wires = [Wire::new(rate); 2];
        let late = self.valves[0].delay();
        self.waiting = std::array::from_fn(|_| Delay::new(late + 1));
        // The loudspeaker is as far away whatever the rate, and never
        // nearer than the valve is late.
        // A whole number of the lowest wire's swings past SPEAKER_MS.
        let farthest = (SPEAKER_MS * 0.001 * rate).max((late + 1) as f32) + rate / 300.0;
        self.speakers = std::array::from_fn(|_| Delay::new(farthest.ceil() as usize + 2));
        self.moved = [0.0; 2];
    }

    fn reset(&mut self) {
        self.bands.reset();
        self.follow.reset();
        self.valves.iter_mut().for_each(|v| v.reset(Tube::reset));
        self.needs.iter_mut().for_each(Need::reset);
        self.wires.iter_mut().for_each(Wire::reset);
        self.waiting.iter_mut().for_each(Delay::reset);
        self.speakers.iter_mut().for_each(Delay::reset);
        self.moved = [0.0; 2];
    }

    fn process(&mut self, block: &mut Block) {
        self.bands
            .tend(BandMix::read(|i| block.value(i), MIX, BANDS));
        let output = db_to_gain(block.value(OUTPUT));
        let gain_in = db_to_gain(block.value(GAIN_IN));
        let (shake, sway, ping) = (
            block.value(SHAKE) / 100.0,
            block.value(SWAY) / 100.0,
            block.value(PING) / 100.0,
        );
        let (pitch, ring) = (block.value(PITCH), block.value(RING));
        let spread = block.value(SPREAD) / 100.0;
        let matching = block.choice(MATCH) == 1;
        let keyed = block.on(KEY);
        // What shakes the wires is set and left: once a block.
        self.follow.shape(&block.followed_bands());
        self.follow.set(
            block.followed_part(block.choice(KEY_OF)),
            block.value(KEY_FROM),
            block.value(KEY_TO),
        );
        let hearing = block.on(KEY_HEAR);
        // The valve is refined once a block: these are set and left,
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
        // The wires are tuned once a block, and each loudspeaker set
        // a whole number of its wire's swings away, at least as far
        // as SPEAKER_MS: so whatever the pitch, the loop comes back in
        // step, and whether it howls is the loop's gain alone.
        let nearest = (SPEAKER_MS * 0.001 * self.rate).max((late + 1) as f32);
        let mut across = [1.0f32; 2];
        for (side, wire) in self.wires.iter_mut().enumerate() {
            wire.tune(self.rate, pitch, spread, side, ring);
            let swing = self.rate / mode_hz(pitch, spread, side, 0);
            across[side] = ((nearest / swing).ceil() * swing - late as f32).max(1.0);
        }

        let mut heard = 0.0f32;
        for ch in 0..block.inputs() {
            heard = heard.max(peak(block.input(ch)));
        }
        let mut moved = [0.0f32; 2];
        for i in 0..block.frames() {
            let output = self.output.next(output);
            let (shake, sway, ping) = (
                self.shake.next(shake) * MOST_SHAKE,
                self.sway.next(sway),
                self.ping.next(ping),
            );
            // What came in, before Input: matching holds the level
            // going out to it.
            let came = self.matcher.came(0, sample(block, 0, i))
                + self.matcher.came(1, sample(block, 1, i));
            let gain_in = self.gain_in.next(gain_in);
            let mut outs = [0.0f32; 2];
            let mut made = 0.0;
            // What shakes the wire: this side's own loudspeaker, or
            // with the sidechain on, the routed track's same side,
            // and then none of this sound's own. Of either it can be
            // the middle or the sides alone, and only between two
            // pitches.
            let heard = match keyed {
                true => self
                    .follow
                    .next(key_sample(block, 0, i), key_sample(block, 1, i)),
                false => self.follow.next(
                    self.speakers[0].read(across[0]),
                    self.speakers[1].read(across[1]),
                ),
            };
            block.follow(i, heard.raw);
            for ch in 0..2 {
                let x = sample(block, ch, i) * gain_in;
                let shaker = [heard.left, heard.right][ch];
                let wire = self.wires[ch].next(shaker * shake);
                moved[ch] = moved[ch].max(travel(wire).abs());
                let valve = &mut self.valves[ch];
                let rate = match quality.rate {
                    Rate::Fixed(log2) => log2,
                    Rate::Auto => {
                        let reach = valve.inner().reach(into_grid(x, wire, sway, ping), 0.0);
                        self.needs[ch].next(x, reach)
                    }
                };
                // The wire is carried up to the valve's own rate beside
                // the sound, so what it does to the gain is made there
                // and nothing it adds folds back.
                let bent = valve.next(x, wire, rate, |tube, x, wire| {
                    tube.next(into_grid(x, wire, sway, ping), 0.0)
                });
                self.speakers[ch].write(bent);
                // The valve comes out late, so what it is mixed with
                // waits as long.
                let waiting = &mut self.waiting[ch];
                waiting.write(x);
                let dry = waiting.read(late as f32 + 1.0);
                // The Mix, plain or by band: by band it is late by
                // what the bands need.
                outs[ch] = self.bands.next(ch, dry, bent);
                made += self.matcher.made(ch, outs[ch]);
            }
            // Matched to what came in before the output trim, which is
            // then the person's own to set on top. What it is matched
            // to waits as long as the Mix is late.
            let came = self.bands.wait(0, came);
            let output = output * self.matcher.next(came, made, matching);
            // Hearing what is followed is for setting it by ear: it
            // is played as it is, in place of what was made.
            let outs = match hearing {
                true => [heard.left, heard.right],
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
        // The wire meter holds the furthest either wire moved, and
        // falls as the wire does, so the picture can draw it ringing.
        let furthest = moved[0].max(moved[1]);
        let falls = (-(block.frames() as f32) / (0.05 * self.rate)).exp();
        self.moved[0] = furthest.max(self.moved[0] * falls);
        block.meter(INPUT, to_fraction(heard));
        block.meter(LEVEL, to_fraction(loudest));
        block.meter(WIRE, self.moved[0].min(1.0) as f64);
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

kit_vst3::export!(Shiver);
kit_clap::export!(Shiver);
