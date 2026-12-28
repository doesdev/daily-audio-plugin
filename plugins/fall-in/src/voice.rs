//! One key: a body struck, its overtones each pulled onto a harmonic.
//!
//! Each overtone is kept as two turning phasors in doubles: where its
//! harmonic is (turning at exactly that harmonic of the note) and how
//! far behind the harmonic the overtone is, `lag`. The lag turns by
//! Adler's rule, d lag / dt = w (off - pull sin lag), so with no pull
//! the overtone runs at the body's own pitch, and once the pull is
//! greater than how far off it started it stands still behind its
//! harmonic: caught. What is heard is the one turned back by the other.

use crate::law::{Own, PARTIALS, harmonic, is_note, pull_at, ratios, settle_for};
use std::f64::consts::TAU;

/// Below this a voice is done.
const QUIET: f64 = 1e-5;
/// How long a strike takes to come up, so that it does not click.
const ONSET_S: f64 = 0.001;
/// How fast how far off an overtone is heard is followed, for its
/// place in the field and for the picture.
const FOLLOW_S: f64 = 0.03;
/// Above this share of the rate an overtone is left out.
const TOP: f64 = 0.45;
/// How often, in samples, the phasors are put back to a length of one.
const UNIT_EVERY: u64 = 64;
/// Where a sound brought in keeps its own balance and its own rings:
/// the tilt at Bright's default for a strike of middling force, and
/// Damp's default. Either side of them the two do to it what they do to
/// a body.
const OWN_TILT: f64 = 1.18;
const OWN_DAMP: f64 = 0.4;

#[derive(Clone, Copy)]
pub struct Shape {
    pub body: usize,
    /// The sound struck in place of the body.
    pub own: Option<[Own; PARTIALS]>,
    pub pull: f64,
    pub settle_s: f64,
    pub hold: f64,
    pub bright: f64,
    pub decay_s: f64,
    pub damp: f64,
    pub stray: f64,
    pub release_s: f64,
}

#[derive(Clone, Copy, Default)]
struct Overtone {
    // Where its harmonic is, and how that turns a sample.
    at: (f64, f64),
    turn: (f64, f64),
    // How far behind its harmonic it is, as e^(-i lag).
    lag: (f64, f64),
    // Its harmonic less where it would be with no pull, in notes.
    off: f64,
    gain: f64,
    fall: f64,
    // Its side, and how far off it is heard, followed.
    side: f64,
    heard: f64,
}

pub struct Voice {
    rate: f64,
    pub on: bool,
    pub key: u8,
    pub down: bool,
    pub pedalled: bool,
    pub velocity: f64,
    hz: f64,
    // Seconds since the strike, and how long its pull takes to grow.
    pub age: f64,
    settle_s: f64,
    onset: f64,
    letting: f64,
    overtones: [Overtone; PARTIALS],
    follow: f64,
    count: u64,
}

/// What a voice says of itself to the picture.
pub struct Seen {
    pub off: [f64; PARTIALS],
    pub loud: [f64; PARTIALS],
    pub caught: f64,
}

impl Voice {
    pub fn new(rate: f64) -> Self {
        Self {
            rate,
            on: false,
            key: 0,
            down: false,
            pedalled: false,
            velocity: 0.0,
            hz: 0.0,
            age: 0.0,
            settle_s: 0.0,
            onset: 0.0,
            letting: 1.0,
            overtones: [Overtone::default(); PARTIALS],
            follow: 1.0 - (-1.0 / (FOLLOW_S * rate)).exp(),
            count: 0,
        }
    }

    pub fn reset(&mut self) {
        self.on = false;
        self.down = false;
        self.pedalled = false;
    }

    pub fn held(&self) -> bool {
        self.on && (self.down || self.pedalled)
    }

    /// How loud it still is, to choose one to give up.
    pub fn level(&self) -> f64 {
        self.overtones.iter().map(|o| o.gain).sum()
    }

    pub fn strike(&mut self, key: u8, velocity: u8, s: &Shape) {
        let v = velocity as f64 / 127.0;
        let hz = 440.0 * 2f64.powf((key as f64 - 69.0) / 12.0);
        self.on = true;
        self.down = true;
        self.pedalled = false;
        self.key = key;
        self.velocity = v;
        self.hz = hz;
        self.age = 0.0;
        self.settle_s = settle_for(s.settle_s, s.hold, v);
        self.onset = 0.0;
        self.letting = 1.0;
        self.count = 0;
        let bright = (s.bright + 0.4 * (v - 0.6)).clamp(0.0, 1.0);
        let tilt = 2.2 * (1.0 - bright) + 0.3;
        let loud = 0.25 + 0.75 * v;
        let ratios = match s.own {
            Some(own) => own.map(|one| one.ratio),
            None => ratios(s.body),
        };
        let weight = |k: usize| match s.own {
            Some(own) => own[k].gain * ratios[k].max(1.0).powf(OWN_TILT - tilt),
            None => ratios[k].powf(-tilt),
        };
        let damped = |ratio: f64, damp: f64| 1.0 + 0.5 * damp * (ratio - 1.0);
        let ring_of = |k: usize| match s.own {
            Some(own) => {
                let ratio = ratios[k].max(1.0);
                s.decay_s * own[k].ring * damped(ratio, OWN_DAMP) / damped(ratio, s.damp)
            }
            None => s.decay_s / damped(ratios[k], s.damp),
        };
        let total: f64 = (0..PARTIALS).map(weight).sum();
        for (k, (o, ratio)) in self.overtones.iter_mut().zip(ratios).enumerate() {
            let n = harmonic(ratio);
            // One past the top of the rate, where it is or where it is
            // pulled, is left out.
            let heard = ratio.max(n) * hz < TOP * self.rate;
            let w = TAU * n * hz / self.rate;
            let ring_s = ring_of(k);
            *o = Overtone {
                at: (1.0, 0.0),
                turn: (w.cos(), w.sin()),
                lag: (1.0, 0.0),
                off: n - ratio,
                gain: match heard {
                    true => loud * weight(k) / total,
                    false => 0.0,
                },
                fall: (-6.9 / (ring_s * self.rate)).exp(),
                // The note itself in the middle, the rest each side by
                // turns.
                side: match k % 2 {
                    _ if is_note(ratio) => 0.0,
                    1 => 1.0,
                    _ => -1.0,
                },
                heard: -(n - ratio),
            };
        }
    }

    pub fn let_go(&mut self, s: &Shape) {
        self.letting = (-6.9 / (s.release_s.max(0.001) * self.rate)).exp();
    }

    /// Adds `n` samples of the voice to the middle and the side.
    pub fn sound(&mut self, s: &Shape, mid: &mut [f64], side: &mut [f64]) {
        let dt = 1.0 / self.rate;
        let w = TAU * self.hz / self.rate;
        let rise = dt / ONSET_S;
        let mut loudest = 0.0f64;
        for (mid, side) in mid.iter_mut().zip(side.iter_mut()) {
            let pull = pull_at(s.pull, self.settle_s, self.age);
            self.onset = (self.onset + rise).min(1.0);
            let (mut m, mut d) = (0.0, 0.0);
            for o in self.overtones.iter_mut().filter(|o| o.gain > 0.0) {
                // The lag turns by Adler's rule.
                let sin_lag = -o.lag.1;
                let step = w * (o.off - pull * sin_lag);
                let (c, sn) = turn_by(step);
                let (lr, li) = o.lag;
                o.lag = (lr * c + li * sn, li * c - lr * sn);
                let (ar, ai) = o.at;
                o.at = (ar * o.turn.0 - ai * o.turn.1, ar * o.turn.1 + ai * o.turn.0);
                // Heard: the harmonic turned back by the lag.
                let x = o.at.1 * o.lag.0 + o.at.0 * o.lag.1;
                let g = o.gain * self.onset;
                // How far off it is heard now: the harmonic less how
                // fast the lag turns, in notes.
                let now = -step / w;
                o.heard += self.follow * (now - o.heard);
                let wide = s.stray * o.side * (2.0 * o.heard.abs()).min(1.0);
                m += g * x;
                d += g * x * wide;
                o.gain *= o.fall * self.letting;
                // An overtone a hundred decibels down is let go, so a
                // dying note costs less as it dies.
                if o.gain < QUIET {
                    o.gain = 0.0;
                }
                loudest = loudest.max(o.gain);
            }
            *mid += m;
            *side += d;
            self.age += dt;
            // Each phasor's length is put back to one now and then, on
            // the voice's own count so that a block's size is not heard.
            self.count += 1;
            if self.count.is_multiple_of(UNIT_EVERY) {
                for o in &mut self.overtones {
                    o.at = unit(o.at);
                    o.lag = unit(o.lag);
                }
            }
        }
        if loudest < QUIET {
            self.on = false;
        }
    }

    pub fn seen(&self, pull: f64) -> Seen {
        let mut caught = 0.0;
        let mut heard = 0.0;
        for o in self.overtones.iter().filter(|o| o.gain > 0.0) {
            heard += 1.0;
            if o.off.abs() <= pull_at(pull, self.settle_s, self.age) {
                caught += 1.0;
            }
        }
        Seen {
            off: std::array::from_fn(|k| self.overtones[k].heard),
            loud: std::array::from_fn(|k| self.overtones[k].gain),
            caught: match heard > 0.0 {
                true => caught / heard,
                false => 0.0,
            },
        }
    }
}
// A turn by `a`, as its cosine and sine: by series where it is small,
// which is nearly always, and exactly where it is not.
fn turn_by(a: f64) -> (f64, f64) {
    match a.abs() < 0.25 {
        true => {
            let a2 = a * a;
            (
                1.0 - a2 * (0.5 - a2 * (1.0 / 24.0 - a2 / 720.0)),
                a * (1.0 - a2 * (1.0 / 6.0 - a2 * (1.0 / 120.0 - a2 / 5040.0))),
            )
        }
        false => (a.cos(), a.sin()),
    }
}

fn unit((r, i): (f64, f64)) -> (f64, f64) {
    let length = (r * r + i * i).sqrt();
    match length > 0.0 {
        true => (r / length, i / length),
        false => (1.0, 0.0),
    }
}
