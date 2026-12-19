//! One note: a sum of sines on one phase, so that where each overtone
//! is in its turn is known exactly and can be put on the song's beat.

use crate::TICK;
use crate::tuning::PARTIALS;
use std::f64::consts::TAU;

/// How loud one note is, before its velocity and the output.
const HEARD: f64 = 0.15;
/// How loud the overtones that meet are made at all Meet, the pair
/// itself and then the two pairs above it that meet as well.
const MET: [f64; 3] = [0.7, 0.28, 0.12];
/// How much of the rest of the note is left then.
const LEFT: f64 = 0.2;
/// How much of the way back to the beat is made up in a second.
const PULL: f64 = 4.0;
/// The most a note is bent while it gets there, as a share of it: 12
/// cents.
const MOST_BEND: f64 = 0.007;
const GLIDE_MS: f64 = 30.0;
const EASE_MS: f64 = 12.0;
// Nothing is played over this, and it is faded out on the way there.
const HIGHEST_HZ: f64 = 20_000.0;
// Below this a note let go is over.
const QUIET: f64 = 1e-5;
// Below this, 120 dB under full scale, an overtone is not summed.
const FAINT: f64 = 1e-6;
// And below this it is not there.
const GONE: f64 = 1e-12;
// How many sines are worked side by side.
const WIDE: usize = 8;

/// The settings a note reads, in their working terms.
#[derive(Clone, Copy)]
pub struct Shape {
    pub meet: f64,
    pub tone: f64,
    /// How much later the right side's swells come, in swells.
    pub apart: f64,
    pub twin: f64,
    pub land: f64,
    pub attack_s: f64,
    pub release_s: f64,
}

/// What a note beats against, and how.
#[derive(Clone, Copy, PartialEq)]
pub struct Pair {
    /// The voice below it.
    pub low: usize,
    pub p: usize,
    pub q: usize,
    /// Swells in a whole note, under nought if it is flat of pure.
    pub count: f64,
}

/// How much of each overtone a note has at `tone`, 0 to 1, at one
/// power whatever the tone.
fn spread(tone: f64) -> [f64; PARTIALS] {
    let slope = 0.9 + 4.1 * (1.0 - tone).powi(2);
    let raw: [f64; PARTIALS] = std::array::from_fn(|k| (k as f64 + 1.0).powf(-slope));
    let power = raw.iter().map(|a| a * a).sum::<f64>().sqrt();
    raw.map(|a| a / power)
}

/// How far from a whole turn, -0.5 to 0.5.
fn wrapped(turns: f64) -> f64 {
    turns - turns.round()
}

fn eased(ms: f64, dt: f64) -> f64 {
    1.0 - (-1000.0 * dt / ms).exp()
}

type Sines = [f64; PARTIALS];

// One side's gain on each sine, a size and a turn, on its way to the
// next tick's.
struct Side {
    re: Sines,
    im: Sines,
    step_re: Sines,
    step_im: Sines,
}

impl Side {
    const SILENT: Side = Side {
        re: [0.0; PARTIALS],
        im: [0.0; PARTIALS],
        step_re: [0.0; PARTIALS],
        step_im: [0.0; PARTIALS],
    };

    // One let down to nothing is nothing, and not what rounding left
    // of it on the way there, so it is not summed any more.
    fn aim(&mut self, k: usize, (re, im): (f64, f64)) {
        if re == 0.0 && im == 0.0 && self.re[k].abs() + self.im[k].abs() < GONE {
            self.re[k] = 0.0;
            self.im[k] = 0.0;
        }
        self.step_re[k] = (re - self.re[k]) / TICK as f64;
        self.step_im[k] = (im - self.im[k]) / TICK as f64;
    }

    fn moves(&self, k: usize) -> bool {
        self.re[k] != 0.0 || self.step_re[k] != 0.0
    }

    fn quiet(&self, at: usize) -> bool {
        let none = |x: &Sines| x[at..at + WIDE].iter().all(|x| *x == 0.0);
        none(&self.re) && none(&self.im) && none(&self.step_re) && none(&self.step_im)
    }
}

pub struct Voice {
    rate: f64,
    pub key: u8,
    pub velocity: f64,
    pub on: bool,
    pub down: bool,
    pub pedalled: bool,
    pub gain: f64,
    /// Where it should be, where it is, and how far through its turn.
    pub target: f64,
    pub hz: f64,
    pub phase: f64,
    /// Its phase as this tick began, which is what the notes above it
    /// are put in their places by.
    pub began: f64,
    pub pair: Option<Pair>,
    /// Swells in a whole note between its two strings, and how far
    /// through one they are.
    pub twin_count: f64,
    pub twin_hz: f64,
    twin: f64,
    /// How loud each overtone is made for meeting another.
    pub met: Sines,
    fresh: bool,
    jumped: bool,
    amp: Sines,
    // How many of the overtones, from the first, are summed at all.
    live: usize,
    toned: f64,
    spread: Sines,
    re: Sines,
    im: Sines,
    cos: Sines,
    sin: Sines,
    sides: [Side; 2],
}

impl Voice {
    pub fn new(rate: f64) -> Self {
        Self {
            rate,
            key: 0,
            velocity: 0.0,
            on: false,
            down: false,
            pedalled: false,
            gain: 0.0,
            target: 0.0,
            hz: 0.0,
            phase: 0.0,
            began: 0.0,
            pair: None,
            twin_count: 1.0,
            twin_hz: 0.5,
            twin: 0.0,
            met: [0.0; PARTIALS],
            fresh: true,
            jumped: false,
            amp: [0.0; PARTIALS],
            live: 0,
            toned: -1.0,
            spread: [0.0; PARTIALS],
            re: [1.0; PARTIALS],
            im: [0.0; PARTIALS],
            cos: [1.0; PARTIALS],
            sin: [0.0; PARTIALS],
            sides: [Side::SILENT; 2],
        }
    }

    pub fn reset(&mut self) {
        self.on = false;
        self.down = false;
        self.pedalled = false;
        self.gain = 0.0;
        self.phase = 0.0;
        self.twin = 0.0;
        self.pair = None;
        self.fresh = true;
        self.sides = [Side::SILENT; 2];
    }

    pub fn held(&self) -> bool {
        self.on && (self.down || self.pedalled)
    }

    /// A key struck. A voice still sounding goes on from where it is,
    /// so that nothing steps.
    pub fn strike(&mut self, key: u8, velocity: u8) {
        match self.on {
            false => self.reset(),
            true => self.jumped = self.key != key,
        }
        self.on = true;
        self.down = true;
        self.pedalled = false;
        self.key = key;
        self.velocity = velocity as f64 / 127.0;
    }

    /// Says that this note's overtone `part` meets another's.
    pub fn meets(&mut self, part: usize) {
        for (m, loud) in MET.iter().enumerate() {
            let k = part * (m + 1);
            if k <= PARTIALS {
                self.met[k - 1] = self.met[k - 1].max(*loud);
            }
        }
    }

    /// Goes on to the next tick. `low` is how far through its turn the
    /// note below it is, `wholes` how many whole notes of the song
    /// have gone by.
    pub fn tick(&mut self, s: &Shape, low: f64, wholes: f64, dt: f64) {
        let held = self.held();
        match held {
            true => {
                let to = 0.25 + 0.75 * self.velocity;
                self.gain += (to - self.gain) * (1.0 - (-3.0 * dt / s.attack_s).exp());
            }
            false => self.gain *= 10f64.powf(-3.0 * dt / s.release_s),
        }
        if !held && self.gain < QUIET {
            self.reset();
            return;
        }
        if self.fresh || self.jumped {
            self.hz = self.target;
        }
        self.hz += (self.target - self.hz) * eased(GLIDE_MS, dt);
        let mut bend = 0.0;
        if let Some(pair) = self.pair.filter(|_| held) {
            let q = pair.q as f64;
            let want = pair.count * wholes - s.land * pair.count.signum();
            let late = wrapped(q * self.phase - pair.p as f64 * low - want) / q;
            match self.fresh {
                true => self.phase -= late,
                false => {
                    let most = self.hz * MOST_BEND;
                    bend = (-PULL * late).clamp(-most, most);
                }
            }
        }
        let late = wrapped(self.twin - (self.twin_count * wholes - s.land));
        match self.fresh {
            true => self.twin -= late,
            false if held => self.twin -= late * (1.0 - (-PULL * dt).exp()),
            false => {}
        }
        self.aim(s, dt);
        self.twin = (self.twin + self.twin_hz * dt).fract();
        self.began = self.phase;
        self.turn(self.hz + bend, dt);
        self.fresh = false;
        self.jumped = false;
    }

    // Puts every sine where the phase says it is, and how far each
    // turns in a sample.
    fn turn(&mut self, hz: f64, dt: f64) {
        let first = turned(self.phase);
        let step = turned(hz / self.rate);
        let (mut at, mut by) = (first, step);
        for k in 0..self.live {
            (self.re[k], self.im[k]) = at;
            (self.cos[k], self.sin[k]) = by;
            at = times(at, first);
            by = times(by, step);
        }
        self.phase = (self.phase + hz * dt).fract();
    }

    fn aim(&mut self, s: &Shape, dt: f64) {
        if self.toned != s.tone {
            self.toned = s.tone;
            self.spread = spread(s.tone);
        }
        let alone = self.met.iter().all(|m| *m == 0.0);
        let (kept, raised) = match alone {
            true => (1.0, 0.0),
            false => (1.0 - (1.0 - LEFT) * s.meet, s.meet),
        };
        let easing = match self.fresh {
            true => 1.0,
            false => eased(EASE_MS, dt),
        };
        let top = HIGHEST_HZ.min(0.48 * self.rate);
        let level = self.gain * HEARD / (1.0 + s.twin * s.twin).sqrt();
        let upper = self.pair.map_or(0, |p| p.q);
        let way = self.pair.map_or(1.0, |p| p.count.signum());
        // Each overtone's turn is so many times the first's, so it is
        // multiplied up and not worked out again.
        let mut first = [(1.0, 0.0); 2];
        let mut later = (1.0, 0.0);
        if s.twin > 0.0 {
            first = std::array::from_fn(|ch| turned(self.twin - s.apart * ch as f64));
        }
        if s.apart > 0.0 && upper > 0 {
            later = turned(-way * s.apart);
        }
        let (mut strings, mut meeting) = (first, (1.0, 0.0));
        let mut to_meet = upper;
        self.live = 0;
        for k in 0..PARTIALS {
            let hz = self.hz * (k + 1) as f64;
            let under = ((top - hz) / (0.15 * top)).clamp(0.0, 1.0);
            let to = (kept * self.spread[k] + raised * self.met[k]) * under;
            self.amp[k] += (to - self.amp[k]) * easing;
            let a = self.amp[k] * level;
            let here = strings;
            for (string, first) in strings.iter_mut().zip(first) {
                *string = times(*string, first);
            }
            // Only the overtones that beat against the note below.
            let beats = to_meet == k + 1;
            if beats {
                to_meet += upper;
                meeting = times(meeting, later);
            }
            for (ch, side) in self.sides.iter_mut().enumerate() {
                if a < FAINT {
                    side.aim(k, (0.0, 0.0));
                    continue;
                }
                let (re, im) = here[ch];
                let mut gain = (a * (1.0 + s.twin * re), a * s.twin * im);
                if beats && ch == 1 {
                    gain = times(gain, meeting);
                }
                side.aim(k, gain);
            }
            if self.sides.iter().any(|side| side.moves(k)) {
                self.live = k + 1;
            }
        }
    }

    /// Adds `n` samples to the two sides.
    pub fn sound(&mut self, out: &mut [[f64; TICK]; 2], n: usize) {
        for at in (0..PARTIALS).step_by(WIDE) {
            if self.sides.iter().all(|side| side.quiet(at)) {
                continue;
            }
            self.sound_four(out, n, at);
        }
    }

    // The sines turn once and each side takes its own share of them:
    // of how they stand, and of a quarter turn on where a side has
    // turned them.
    fn sound_four(&mut self, out: &mut [[f64; TICK]; 2], n: usize, at: usize) {
        let take = |x: &Sines| -> [f64; WIDE] { std::array::from_fn(|j| x[at + j]) };
        let (cos, sin) = (take(&self.cos), take(&self.sin));
        let (mut re, mut im) = (take(&self.re), take(&self.im));
        let (mut ups, mut acrosses) = ([[0.0; WIDE]; TICK], [[0.0; WIDE]; TICK]);
        for (up, across) in ups[..n].iter_mut().zip(&mut acrosses[..n]) {
            (*up, *across) = (im, re);
            for j in 0..WIDE {
                let turned = re[j] * cos[j] - im[j] * sin[j];
                im[j] = re[j] * sin[j] + im[j] * cos[j];
                re[j] = turned;
            }
        }
        self.re[at..at + WIDE].copy_from_slice(&re);
        self.im[at..at + WIDE].copy_from_slice(&im);
        for (side, out) in self.sides.iter_mut().zip(out) {
            share(&mut side.re, &side.step_re, at, &ups[..n], out);
            share(&mut side.im, &side.step_im, at, &acrosses[..n], out);
        }
    }
}

fn share(gain: &mut Sines, step: &Sines, at: usize, waves: &[[f64; WIDE]], out: &mut [f64]) {
    let mut g: [f64; WIDE] = std::array::from_fn(|j| gain[at + j]);
    let step: [f64; WIDE] = std::array::from_fn(|j| step[at + j]);
    if g == [0.0; WIDE] && step == [0.0; WIDE] {
        return;
    }
    for (wave, out) in waves.iter().zip(out) {
        let mut sum = 0.0;
        for j in 0..WIDE {
            sum += g[j] * wave[j];
            g[j] += step[j];
        }
        *out += sum;
    }
    gain[at..at + WIDE].copy_from_slice(&g);
}

/// Where `turns` whole turns come to, on a circle of one.
fn turned(turns: f64) -> (f64, f64) {
    let (im, re) = (TAU * turns).sin_cos();
    (re, im)
}

fn times(a: (f64, f64), b: (f64, f64)) -> (f64, f64) {
    (a.0 * b.0 - a.1 * b.1, a.0 * b.1 + a.1 * b.0)
}
