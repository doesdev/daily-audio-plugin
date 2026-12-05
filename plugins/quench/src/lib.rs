//! Quench: every note is a valve oscillator that can quench itself.
//! A tank tuned to the key is kept ringing by a valve. When the swing
//! drives the valve's grid positive the grid draws current, charges
//! the capacitor feeding it and pushes the valve's resting point down;
//! the leak lets it back up. Held gently that steadies the note. Pushed,
//! the grid charges faster than the tank can follow, the valve is
//! driven past cutoff, the note dies, the leak brings the valve back
//! and the note builds again out of its hiss: squegging. Each note is
//! two such oscillators, one a side, whose leaks can be set apart and
//! whose capacitors can be tied together.

use kit::level::{db_to_gain, to_fraction};
use kit::{Asset, Block, Info, Param, Plugin, Rate, Role, meter, quality, range};
use kit_dsp::{
    Bend, MidSide, Need, Oversampled, PLAYING_TURNS, RENDERING_TURNS, Smooth, Tube, TubeShape,
    tube_curve,
};

// Indexes into PARAMS, for `Block`.
pub const REGEN: usize = 0;
pub const LEAK: usize = 1;
pub const CHARGE: usize = 2;
pub const RING: usize = 3;
pub const TOUCH: usize = 4;
pub const SPREAD: usize = 5;
pub const TIE: usize = 6;
pub const RELEASE: usize = 7;
pub const OUTPUT: usize = 8;
pub const BYPASS: usize = 9;
pub const BALANCE: usize = 10;
pub const LISTEN: usize = 11;
pub const GUARD: usize = 12;
pub const TUBE_STAGE: usize = 13;
pub const TUBE_BIAS: usize = 14;
pub const TUBE_GRID: usize = 15;
pub const TUBE_BLOOM: usize = 16;
pub const TUBE_FEEDBACK: usize = 17;
pub const TUBE_SAG: usize = 18;
pub const TUBE_GLOW: usize = 19;
pub const OVERSAMPLING: usize = 20;
pub const RENDER: usize = 21;
// Indexes into METERS.
pub const LEVEL: usize = 0;
pub const MID: usize = 1;
pub const SIDE: usize = 2;
pub const CHARGED: usize = 3;
pub const SWING: usize = 4;

// How fast a moved setting is followed, in ms.
const EASE_MS: f32 = 20.0;

/// How many notes sound at once. A key struck again strikes its own
/// oscillators again.
pub const VOICES: usize = 8;

/// The pitch the picture and `foreseen` work at, A below middle C.
pub const REFERENCE_HZ: f32 = 220.0;

/// How far up its curve the valve's grid starts to draw current, as
/// the kit's valve has it.
pub const CONDUCTS: f64 = 0.5;

/// The deepest the grid's capacitor can charge, on the valve's own
/// scale: far past where any stage has cut off.
pub const DEEPEST: f64 = 8.0;

/// How deep a charge and how loud a swing the picture and the meters
/// go to: the right and the top of the glass.
pub const SHOWN_CHARGE: f32 = 3.0;
pub const SHOWN_SWING: f32 = 1.5;

/// The least a tank is tuned to ring for, in its own swings: below
/// this it would hardly be tuned at all.
pub const LEAST_Q: f64 = 2.0;

/// The quietest swing the trim listens to, the most it may trim the
/// tank by either way, and how much of what it hears in one swing it
/// takes: a little, so a note settles on its key in a few dozen
/// swings and no single odd one is heard.
const TRIMS_FROM: f64 = 1e-3;
const MOST_TRIM: f64 = 1.06;
const TRIM_PULL: f64 = 0.3;

/// How far apart Spread 100% sets the leaks: the right one this much
/// longer than the left.
pub const MOST_SPREAD: f32 = 0.5;

/// How long Tie takes to share one charge between the two sides at
/// 50%, in ms. At 100% they are one capacitor; at 0% two.
pub const TIE_MS: f32 = 30.0;

/// The valve's own hiss into the tank: what a quenched note builds
/// out of again, about 100 dB under a full swing.
pub const HISS: f64 = 1e-5;

/// How loud the tank sits when the hiss alone feeds it, for
/// `foreseen`: the floor a quenched note falls to and builds from.
pub const HISS_SWING: f64 = 2e-4;

/// How hard a key at full velocity strikes the tank, on the tank's
/// own scale, so a note starts at once rather than out of the hiss.
pub const STRIKE: f64 = 0.15;

/// How loud the tank is heard, before the velocity and the output:
/// low enough that four notes held steady at full velocity, their
/// swings meeting, stay under full scale.
pub const HEARD: f32 = 0.18;

/// How much Touch at 100% adds to Regeneration for a key at full
/// velocity, as a part of it: half as much again.
pub const MOST_TOUCH: f32 = 0.5;

// Below this a released voice is silent and free.
const QUIET: f32 = 1e-5;

// The lowest a tank is tuned: below this a key plays this.
const LOWEST_HZ: f32 = 20.0;

/// The loop gain a valve resting at `bias` gives a small swing, at
/// Regeneration `regen` (1 is the edge): the slope of its curve there.
pub fn gain_at(regen: f64, bias: f64, grid: f32, stage: usize) -> f64 {
    let d = 1e-3;
    let slope = (tube_curve((bias + d) as f32, grid, stage) as f64
        - tube_curve((bias - d) as f32, grid, stage) as f64)
        / (2.0 * d);
    regen * slope
}

/// The settings `foreseen` works from, in their working terms.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Shape {
    /// Regeneration, 1 at the edge.
    pub regen: f64,
    pub leak_ms: f64,
    pub charge_ms: f64,
    pub ring_ms: f64,
    /// The valve's own Bias, -1 to 1, and its Grid and Stage.
    pub bias: f64,
    pub grid: f32,
    pub stage: usize,
}

/// How long `foreseen` looks, in seconds, and how often it says
/// where the note is.
pub const FORESEEN_SECONDS: f64 = 3.0;
pub const FORESEEN_EVERY_MS: f64 = 2.0;
// Its step, in ms, and how many points round one swing it reads the
// valve at.
const STEP_MS: f64 = 0.125;
const ROUND: usize = 24;

/// How long the tank at `hz` takes to follow a change, in seconds: its
/// ring to fall 60 dB, or the least a tank is tuned to, which is the
/// longer.
pub fn follows_in(ring_ms: f64, hz: f64) -> f64 {
    let q = tank_q(ring_ms, hz);
    q / (std::f64::consts::PI * hz)
}

/// How sharply the tank at `hz` is tuned for a ring of `ring_ms`.
pub fn tank_q(ring_ms: f64, hz: f64) -> f64 {
    (std::f64::consts::PI * hz * ring_ms * 1e-3 / 1000f64.ln()).max(LEAST_Q)
}

/// A note at `REFERENCE_HZ`, struck to `start` and held, as the law
/// the sound follows has it a swing at a time: how loud the tank is
/// (`swing`) and how deep the grid's capacitor is charged (`charge`,
/// 0 or more), every `FORESEEN_EVERY_MS`. The valve is read round one
/// swing for what it gives the tank and what its grid draws. This is
/// the picture's loop; `foreseen` in `ui/foreseen.js` is the same,
/// held to it by a test on each side with the same numbers.
pub fn foreseen(s: &Shape, start: f64) -> Vec<(f64, f64)> {
    let dt = STEP_MS * 1e-3;
    let tau = follows_in(s.ring_ms, REFERENCE_HZ as f64);
    let (leak, charge) = (s.leak_ms * 1e-3, s.charge_ms * 1e-3);
    let every = (FORESEEN_EVERY_MS / STEP_MS).round() as usize;
    let steps = (FORESEEN_SECONDS * 1e3 / STEP_MS).round() as usize;
    let floor = |b: f64| tube_curve(b as f32, s.grid, s.stage) as f64;
    let (mut a, mut b) = (start, 0.0f64);
    let mut out = Vec::with_capacity(steps / every + 1);
    for n in 0..=steps {
        if n % every == 0 {
            out.push((a, -b));
        }
        let rest = s.bias + b;
        let at_rest = floor(rest);
        let (mut fundamental, mut drawn) = (0.0, 0.0);
        for k in 0..ROUND {
            let turn = std::f64::consts::TAU * (k as f64 + 0.5) / ROUND as f64;
            let grid = s.regen * a * turn.sin();
            fundamental += (floor(grid + rest) - at_rest) * turn.sin();
            drawn += (grid + rest - CONDUCTS).max(0.0);
        }
        fundamental *= 2.0 / ROUND as f64;
        drawn /= ROUND as f64;
        a += (fundamental - a) / tau * dt;
        a = a.max(HISS_SWING);
        b += (-drawn / charge - b / leak) * dt;
        b = b.max(-DEEPEST);
    }
    out
}

/// What `foreseen` comes to once it has settled, over its last two
/// seconds: how many times a second the note quenches and builds
/// again (none for a steady note), and how far its swing falls
/// between, as the least over the most.
pub fn settles(points: &[(f64, f64)]) -> (f64, f64) {
    let span = (2000.0 / FORESEEN_EVERY_MS) as usize;
    let tail = &points[points.len().saturating_sub(span)..];
    let most = tail.iter().map(|p| p.0).fold(0.0, f64::max);
    let least = tail.iter().map(|p| p.0).fold(f64::INFINITY, f64::min);
    let half = 0.5 * most;
    let builds = tail
        .windows(2)
        .filter(|w| w[0].0 <= half && w[1].0 > half)
        .count();
    let seconds = tail.len() as f64 * FORESEEN_EVERY_MS * 1e-3;
    (builds as f64 / seconds, least / most.max(1e-12))
}

/// One oscillator: the tank, the valve that keeps it going, and the
/// grid's capacitor and its leak. Runs at whatever rate the
/// oversampler asks, so it is `Copy` and retunes itself.
///
/// What it keeps between samples is in doubles: a quenched note builds
/// again out of a hiss 100 dB down, and in singles that hiss would be
/// lost against the larger numbers it is added to.
#[derive(Clone, Copy)]
pub struct Loop {
    rate: f32,
    hz: f32,
    ring_ms: f32,
    // The tank, a band-pass tuned a little above the note so that its
    // lead makes up the sample the loop is late by, and what makes up
    // its loss there so the edge is at Regeneration 100%.
    a1: f64,
    a2: f64,
    a3: f64,
    k: f64,
    make_up: f64,
    s1: f64,
    s2: f64,
    v: f64,
    // The trim that keeps the swing on the key, and what it is worked
    // out from: the samples since the last rising crossing of nought,
    // where in its sample that crossing fell, and the most the tank
    // swung since.
    trim: f64,
    since: f64,
    crossed: Option<f64>,
    swung: f64,
    // The grid's capacitor: 0 at rest, negative as it charges.
    pub charge: f64,
    leak_s: f64,
    charge_s: f64,
    rest: f64,
    seed: u32,
    tube: Tube,
}

impl Loop {
    pub fn new(rate: f32, seed: u32) -> Self {
        let mut made = Self {
            rate,
            hz: REFERENCE_HZ,
            ring_ms: 20.0,
            a1: 0.0,
            a2: 0.0,
            a3: 0.0,
            k: 1.0,
            make_up: 1.0,
            s1: 0.0,
            s2: 0.0,
            v: 0.0,
            trim: 1.0,
            since: 0.0,
            crossed: None,
            swung: 0.0,
            charge: 0.0,
            leak_s: 0.1,
            charge_s: 0.002,
            rest: 0.0,
            seed: seed.max(1),
            tube: Tube::new(rate),
        };
        made.tune();
        made
    }

    /// Tunes the tank to `hz` with a ring of `ring_ms`.
    pub fn set_note(&mut self, hz: f32, ring_ms: f32) {
        if hz != self.hz || ring_ms != self.ring_ms {
            self.hz = hz;
            self.ring_ms = ring_ms;
            self.tune();
        }
    }

    /// The leak and the charge, in seconds, and the valve's own Bias,
    /// which moves where its grid starts to draw.
    pub fn set_grid(&mut self, leak_s: f64, charge_s: f64, rest: f64) {
        self.leak_s = leak_s.max(1e-4);
        self.charge_s = charge_s.max(1e-5);
        self.rest = rest;
    }

    pub fn set_tube(&mut self, shape: TubeShape, turns: u8) {
        self.tube.set(shape);
        self.tube.turns(turns);
    }

    fn tune(&mut self) {
        let rate = self.rate as f64;
        let hz = (self.hz as f64).min(rate * 0.45);
        let q = tank_q(self.ring_ms as f64, hz);
        // The loop is one sample late: a band-pass tuned above the
        // note leads there by just as much, so the loop comes round in
        // step at the note itself.
        let late = (std::f64::consts::TAU * hz / rate).tan();
        let above = (late + (late * late + 4.0 * q * q).sqrt()) / (2.0 * q);
        let centre = (hz * above * self.trim).min(rate * 0.49);
        let g = (std::f64::consts::PI * centre / rate).tan();
        let k = 1.0 / q;
        self.a1 = 1.0 / (1.0 + g * (g + k));
        self.a2 = g * self.a1;
        self.a3 = g * self.a2;
        self.k = k;
        // Off its centre the band-pass passes a little less; make that
        // up so a loop gain of one is Regeneration 100% at any pitch.
        self.make_up = (1.0 + late * late).sqrt();
    }

    pub fn reset(&mut self) {
        (self.s1, self.s2, self.v, self.charge) = (0.0, 0.0, 0.0, 0.0);
        (self.since, self.crossed, self.swung) = (0.0, None, 0.0);
        if self.trim != 1.0 {
            self.trim = 1.0;
            self.tune();
        }
        self.tube.reset();
    }

    // Each time the swing comes up through nought: how long the swing
    // just gone took against the note's own period, and the tank
    // trimmed toward it. The grid's charge ripples at the note's own
    // rate, and in a loosely tuned tank that pulls the note flat, as
    // much as 40 cents on a low key driven hard; a tank is trimmed
    // until it plays the note, and this does so as it plays. Only a
    // swing clear of the hiss is listened to, so a quenched note
    // keeps the trim it had.
    #[inline]
    fn listen(&mut self, was: f64) {
        self.since += 1.0;
        self.swung = self.swung.max(self.v.abs());
        if !(was <= 0.0 && self.v > 0.0) {
            return;
        }
        let at = was / (was - self.v);
        let period = self.rate as f64 / self.hz as f64;
        if let Some(before) = self.crossed {
            let took = self.since + at - before;
            let off = took / period;
            if self.swung > TRIMS_FROM && (0.7..1.4).contains(&off) {
                self.trim = (self.trim * off.powf(TRIM_PULL)).clamp(1.0 / MOST_TRIM, MOST_TRIM);
                self.tune();
            }
        }
        self.crossed = Some(at);
        self.since = 0.0;
        self.swung = 0.0;
    }

    /// Strikes the tank: it swings by about `amount` at once.
    pub fn strike(&mut self, amount: f64) {
        self.s1 += 2.0 * amount / self.k;
    }

    /// The tank's last swing.
    pub fn swing(&self) -> f64 {
        self.v
    }

    /// How far up its curve the valve is reached at `regen`, as `Need`
    /// wants it.
    pub fn reach(&self, regen: f32) -> f32 {
        self.tube
            .reach((regen as f64 * self.v) as f32, self.charge as f32)
    }

    // The valve's hiss: a seeded noise, so two runs are the same.
    #[inline]
    fn hiss(&mut self) -> f64 {
        let mut x = self.seed;
        x ^= x << 13;
        x ^= x >> 17;
        x ^= x << 5;
        self.seed = x;
        (x as f64 / u32::MAX as f64 * 2.0 - 1.0) * HISS
    }

    /// One sample: `struck` is what the key puts into the tank and
    /// `regen` how hard the tank drives the grid.
    #[inline]
    pub fn next(&mut self, struck: f64, regen: f64) -> f64 {
        let grid = regen * self.v;
        let plate = self.tube.next(grid as f32, self.charge as f32) as f64;
        let into = plate * self.make_up + struck + self.hiss();
        let v3 = into - self.s2;
        let v1 = self.a1 * self.s1 + self.a2 * v3;
        let v2 = self.s2 + self.a2 * self.s1 + self.a3 * v3;
        self.s1 = 2.0 * v1 - self.s1;
        self.s2 = 2.0 * v2 - self.s2;
        let was = self.v;
        self.v = v1 * self.k;
        self.listen(was);
        // The grid draws once it is pushed past where it conducts,
        // and the charge leaks away whatever it does.
        let drawn = (grid + self.charge + self.rest - CONDUCTS).max(0.0);
        let dt = 1.0 / self.rate as f64;
        self.charge += (-drawn / self.charge_s - self.charge / self.leak_s) * dt;
        self.charge = self.charge.clamp(-DEEPEST, 0.0);
        self.v
    }
}

impl Bend for Loop {
    fn retune(&mut self, rate: f32) {
        self.rate = rate;
        self.tune();
        self.tube.retune(rate);
    }
}

/// One note: an oscillator a side, each run at its own rate.
struct Voice {
    key: u8,
    sounding: bool,
    released: bool,
    pedalled: bool,
    velocity: f32,
    regen: f64,
    level: f32,
    // The most the tank swung this block, for the picture.
    swung: f32,
    sides: [Oversampled<Loop>; 2],
    needs: [Need; 2],
}

impl Voice {
    fn new(rate: f32, rendering: bool, index: usize) -> Self {
        // Both sides hear the one hiss, so two sides set alike are the
        // same note.
        let seed = |_side: u32| 0x9E37_79B9u32.wrapping_mul(index as u32 + 1);
        Self {
            key: 0,
            sounding: false,
            released: false,
            pedalled: false,
            velocity: 0.0,
            regen: 0.0,
            level: 0.0,
            swung: 0.0,
            sides: [
                Oversampled::new(rate, rendering, Loop::new(rate, seed(0))),
                Oversampled::new(rate, rendering, Loop::new(rate, seed(1))),
            ],
            needs: [Need::new(rate); 2],
        }
    }

    fn reset(&mut self) {
        self.sides.iter_mut().for_each(|s| s.reset(Loop::reset));
        self.needs.iter_mut().for_each(Need::reset);
        self.sounding = false;
        self.level = 0.0;
        self.regen = 0.0;
    }
}

/// The settings a voice reads, in their working terms.
#[derive(Clone, Copy)]
struct Settings {
    shape: TubeShape,
    turns: u8,
    regen: f32,
    leak_s: f64,
    charge_s: f64,
    ring_ms: f32,
    touch: f32,
    spread: f32,
    tie: f32,
    release_s: f32,
}

fn hz_of(key: u8) -> f32 {
    (440.0 * 2f32.powf((key as f32 - 69.0) / 12.0)).max(LOWEST_HZ)
}

pub struct Quench {
    rate: f32,
    rendering: bool,
    voices: Vec<Voice>,
    sustain: bool,
    halves: MidSide,
    output: Smooth,
    // What the picture is shown: the loudest note's charge and swing.
    shown: (f32, f32),
}

impl Voice {
    // Everything the note is tuned by, from the settings as they stand:
    // once a block, and at once when it is struck.
    fn tune(&mut self, s: &Settings) {
        let hz = hz_of(self.key);
        for (side, lane) in self.sides.iter_mut().enumerate() {
            let leak = s.leak_s * (1.0 + (MOST_SPREAD * s.spread * side as f32) as f64);
            lane.each(|tube| {
                tube.set_note(hz, s.ring_ms);
                tube.set_grid(leak, s.charge_s, s.shape.bias as f64);
                tube.set_tube(s.shape, s.turns);
            });
        }
    }
}

impl Quench {
    fn settings(block: &Block, rendering: bool) -> Settings {
        let quality = quality(block.choice(OVERSAMPLING), block.choice(RENDER), rendering);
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
            regen: block.value(REGEN) / 100.0,
            leak_s: block.value(LEAK) as f64 * 1e-3,
            charge_s: block.value(CHARGE) as f64 * 1e-3,
            ring_ms: block.value(RING),
            touch: block.value(TOUCH) / 100.0,
            spread: block.value(SPREAD) / 100.0,
            tie: block.value(TIE) / 100.0,
            release_s: block.value(RELEASE),
        }
    }

    fn hear(&mut self, data: [u8; 3], s: &Settings) {
        let (kind, key, value) = (data[0] & 0xF0, data[1], data[2]);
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
        let Some(voice) = self.voices.get_mut(slot) else {
            return;
        };
        if !voice.sounding || voice.key != key {
            voice.reset();
        }
        voice.key = key;
        voice.tune(s);
        voice.sounding = true;
        voice.released = false;
        voice.pedalled = false;
        voice.velocity = velocity as f32 / 127.0;
        let strike = STRIKE * voice.velocity as f64;
        voice
            .sides
            .iter_mut()
            .for_each(|lane| lane.each(|tube| tube.strike(strike)));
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

impl Plugin for Quench {
    // Notes made by oscillators.
    const CATEGORY: kit::Category = kit::Category::Synth;
    const INFO: &'static Info = &Info {
        name: "Quench",
        vendor: kit::VENDOR,
        url: "https://github.com/doesdev/daily-audio-plugin",
        description: "Valve oscillators that quench themselves and build again",
        version: env!("CARGO_PKG_VERSION"),
        // Fixed for good: hosts save projects by these three.
        clap_id: "dev.doesdev.quench",
        vst3_processor: [0xC790_856D, 0x59DD_050C, 0x0219_D5EF, 0xE028_9CF4],
        vst3_controller: [0x5982_0387, 0xF346_501E, 0x5628_D11D, 0x9FD4_0CF0],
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
        range(0, "regen", "Regeneration", "Oscillator", (50.0, 400.0, 340.0), "%")
            .decimals(0)
            .about("How hard the tank drives the valve's grid: past 100% a note holds itself up"),
        range(1, "leak", "Leak", "Grid", (1.0, 2000.0, 150.0), "ms")
            .skew(3.0)
            .step(1.0)
            .decimals(0)
            .about("How long the grid's charge takes to leak away: long, and a note quenches and builds again"),
        range(2, "charge", "Charge", "Grid", (0.2, 50.0, 2.0), "ms")
            .skew(3.0)
            .step(0.1)
            .decimals(1)
            .about("How fast the grid charges its capacitor once the swing drives it past where it conducts"),
        range(3, "ring", "Ring", "Oscillator", (3.0, 300.0, 15.0), "ms")
            .skew(3.0)
            .step(1.0)
            .decimals(0)
            .about("How long the tank rings on its own: short, and it follows the valve faster"),
        range(4, "touch", "Touch", "Oscillator", (0.0, 100.0, 50.0), "%")
            .decimals(0)
            .about("How much a harder key adds to Regeneration: played harder, a note quenches sooner"),
        range(5, "spread", "Spread", "Stereo", (0.0, 100.0, 20.0), "%")
            .decimals(0)
            .about("How much longer the right side's leak is than the left's: their pulses drift apart"),
        range(6, "tie", "Tie", "Stereo", (0.0, 100.0, 40.0), "%")
            .decimals(0)
            .about("How much the two sides share one grid capacitor: tied, they quench as one"),
        range(7, "release", "Release", "Oscillator", (0.05, 3.0, 0.25), "s")
            .skew(2.0)
            .decimals(2)
            .about("How fast the valve lets go once the key is let go, before the tank rings out"),
        kit::output_level(8),
        kit::bypass(9),
        kit::balance(10),
        kit::listen(11),
        kit::sides_from(12),
        kit::tube_stage(13),
        kit::tube_bias(14),
        kit::tube_grid(15),
        kit::tube_bloom(16),
        kit::tube_feedback(17),
        kit::tube_sag(18),
        kit::tube_glow(19),
        kit::oversampling(20),
        kit::render_quality(21),
    ];

    const METERS: &'static [Param] = &[
        meter(22, "level", "Out"),
        meter(23, "mid", "Mid"),
        meter(24, "side", "Side"),
        meter(25, "charged", "Charge").fraction(),
        meter(26, "swing", "Swing").fraction(),
    ];

    const ASSETS: &'static [Asset] = &[
        ("/main.js", "text/javascript", include_str!("../ui/main.js")),
        ("/style.css", "text/css", include_str!("../ui/style.css")),
        (
            "/foreseen.js",
            "text/javascript",
            include_str!("../ui/foreseen.js"),
        ),
    ];

    fn new() -> Self {
        let mut me = Self {
            rate: 48_000.0,
            rendering: false,
            voices: Vec::new(),
            sustain: false,
            halves: MidSide::new(48_000.0),
            output: Smooth::new(1.0, EASE_MS, 48_000.0),
            shown: (0.0, 0.0),
        };
        me.prepare(48_000.0, 512);
        me
    }

    fn rendering(&mut self, on: bool) {
        self.rendering = on;
    }

    fn prepare(&mut self, rate: f32, _max_block: usize) {
        let at = |index: usize| Self::PARAMS[index].default as f32;
        self.rate = rate;
        let rendering = self.rendering;
        self.voices = (0..VOICES)
            .map(|i| Voice::new(rate, rendering, i))
            .collect();
        self.sustain = false;
        self.halves = MidSide::new(rate);
        self.output = Smooth::new(db_to_gain(at(OUTPUT)), EASE_MS, rate);
        self.shown = (0.0, 0.0);
    }

    fn latency(&self) -> u32 {
        self.voices.first().map_or(0, |v| v.sides[0].delay() as u32)
    }

    fn reset(&mut self) {
        self.halves.reset();
        self.voices.iter_mut().for_each(Voice::reset);
        self.sustain = false;
        self.shown = (0.0, 0.0);
    }

    fn tail(&self) -> u32 {
        // The longest release, and the longest ring after it.
        (3.5 * self.rate) as u32 + self.latency()
    }

    fn process(&mut self, block: &mut Block) {
        let s = Self::settings(block, self.rendering);
        let output = db_to_gain(block.value(OUTPUT));
        let balance = block.value(BALANCE) / 100.0;
        let listen = block.choice(LISTEN);
        self.halves.guard(block.value(GUARD));
        let quality = quality(
            block.choice(OVERSAMPLING),
            block.choice(RENDER),
            self.rendering,
        );
        let rate = self.rate;
        // How fast a released note's valve lets go, a sample at a time.
        let letting = (-6.9 / (s.release_s * rate)).exp() as f64;
        let tie = match s.tie {
            t if t >= 1.0 => 1.0,
            t if t <= 0.0 => 0.0,
            t => {
                let ms = TIE_MS * (1.0 - t) / t;
                1.0 - (-1.0 / (ms * 1e-3 * rate)).exp() as f64
            }
        };
        // Everything a sounding note is tuned by is set once a block.
        for voice in self.voices.iter_mut().filter(|v| v.sounding) {
            voice.tune(&s);
            voice.swung = 0.0;
        }

        let (mut loudest, mut mids, mut sides) = (0.0f32, 0.0f32, 0.0f32);
        let mut shown = (0.0f32, 0.0f32);
        let mut next_event = 0;
        for i in 0..block.frames() {
            while next_event < block.events.len() && block.events[next_event].offset as usize <= i {
                let data = block.events[next_event].data;
                self.hear(data, &s);
                next_event += 1;
            }
            let (mut l, mut r) = (0.0f32, 0.0f32);
            for voice in self.voices.iter_mut().filter(|v| v.sounding) {
                let held = s.regen * (1.0 + MOST_TOUCH * s.touch * voice.velocity);
                voice.regen = match voice.released {
                    false => held as f64,
                    true => voice.regen * letting,
                };
                let regen = voice.regen as f32;
                let mut out = [0.0f32; 2];
                for (side, lane) in voice.sides.iter_mut().enumerate() {
                    let log2 = match quality.rate {
                        Rate::Fixed(log2) => log2,
                        Rate::Auto => {
                            let inner = lane.inner();
                            let x = regen * inner.swing() as f32;
                            voice.needs[side].next(x, inner.reach(regen))
                        }
                    };
                    out[side] = lane.next(0.0, regen, log2, |tube, x, regen| {
                        tube.next(x as f64, regen as f64) as f32
                    });
                }
                // The two sides' capacitors, joined by Tie.
                if tie > 0.0 {
                    let mean =
                        0.5 * (voice.sides[0].inner().charge + voice.sides[1].inner().charge);
                    for lane in &mut voice.sides {
                        lane.each(move |tube| tube.charge += tie * (mean - tube.charge));
                    }
                }
                let gain = HEARD * (0.3 + 0.7 * voice.velocity);
                l += out[0] * gain;
                r += out[1] * gain;
                let level = out[0].abs().max(out[1].abs());
                voice.level = level.max(voice.level * 0.9995);
                // The tank's own swing, before it is heard at any level.
                voice.swung = voice.swung.max(level);
                if voice.released && voice.level < QUIET && voice.regen < 0.5 {
                    voice.sounding = false;
                }
            }
            let trim = self.output.next(output);
            let (l, r) = (l * trim, r * trim);
            // Last of all, which half is heard and how they weigh.
            let (mid, side) = kit_dsp::encode(l, r);
            let (mid, side) = self.halves.weigh(mid, side, balance, listen);
            let (l, r) = kit_dsp::decode(mid, side);
            mids = mids.max(mid.abs());
            sides = sides.max(side.abs());
            loudest = loudest.max(l.abs()).max(r.abs());
            block.output(0)[i] = l;
            if block.outputs() > 1 {
                block.output(1)[i] = r;
            }
        }
        while next_event < block.events.len() {
            let data = block.events[next_event].data;
            self.hear(data, &s);
            next_event += 1;
        }
        // The loudest note's swing this block, and its charge now.
        if let Some(voice) = self
            .voices
            .iter()
            .filter(|v| v.sounding)
            .max_by(|a, b| a.swung.total_cmp(&b.swung))
        {
            let charge = -0.5 * (voice.sides[0].inner().charge + voice.sides[1].inner().charge);
            shown = (charge as f32, voice.swung);
        }
        self.shown = shown;
        block.meter(LEVEL, to_fraction(loudest));
        block.meter(MID, to_fraction(mids));
        block.meter(SIDE, to_fraction(sides));
        block.meter(CHARGED, (shown.0 / SHOWN_CHARGE).clamp(0.0, 1.0) as f64);
        block.meter(SWING, (shown.1 / SHOWN_SWING).clamp(0.0, 1.0) as f64);
    }
}

kit_vst3::export!(Quench);
kit_clap::export!(Quench);
