//! One note: a sum of sines, each side with its own, whose gains are
//! worked out once a tick from how the note stands in the ring and how
//! its overtones stand among themselves.

use crate::TICK;
use crate::game::{floor_of, play};
use std::f64::consts::{FRAC_PI_4, SQRT_2, TAU};

/// The most overtones a note has, the note itself among them.
const PARTIALS: usize = 32;
/// How long a note takes to come to where it should stand.
const ATTACK_MS: f64 = 4.0;
/// How long a strike is heard past it, to a third.
const STRIKE_S: f64 = 0.35;
/// How much a move from side to side is eased.
const PLACE_MS: f64 = 60.0;
/// How much the overtones' turns run into each other.
pub const INNER_OVERLAP: f64 = 0.5;
/// How loud one leading note is, before its velocity and the output.
const HEARD: f64 = 0.2;
/// How much duller a note is while it loses, in each overtone's power.
const CLOSES: f64 = 0.22;
// Nothing is played over this, and it is faded out on the way there.
const HIGHEST_HZ: f64 = 20_000.0;
// Below this a note let go is over.
const QUIET: f64 = 1e-6;
// And below this, 120 dB under full scale, an overtone is not summed: a
// losing note has few that are worth it.
const FAINT: f64 = 1e-6;
// How many sines are worked side by side.
const WIDE: usize = 4;

/// The settings a note reads, in their working terms.
#[derive(Clone, Copy, PartialEq)]
pub struct Shape {
    pub losers: f64,
    pub strike: f64,
    pub release_s: f64,
    pub overtones: f64,
    pub tone: f64,
    pub width: f64,
    pub drift: f64,
}

/// How much of each overtone a note has at `tone`, 0 to 1, at one
/// power whatever the tone.
fn spread(tone: f64) -> [f64; PARTIALS] {
    let slope = 0.8 + 5.2 * (1.0 - tone).powf(2.5);
    let raw: [f64; PARTIALS] = std::array::from_fn(|k| (k as f64 + 1.0).powf(-slope));
    let power = raw.iter().map(|a| a * a).sum::<f64>().sqrt();
    raw.map(|a| a / power)
}

// How much louder each of the three hands of overtones is made when it
// leads, so that the turn passes and not the loudness. Most of the way
// and not all, as a note with no body is a whistle.
fn evened(spread: &[f64; PARTIALS]) -> [f64; 3] {
    std::array::from_fn(|hand| {
        let power: f64 = spread.iter().skip(hand).step_by(3).map(|a| a * a).sum();
        power.max(1e-4).powf(-0.5 * 0.8)
    })
}

// One side's sines: where each is, how it turns a sample on, and its
// gain on its way to the next tick's.
struct Side {
    re: [f64; PARTIALS],
    im: [f64; PARTIALS],
    cos: [f64; PARTIALS],
    sin: [f64; PARTIALS],
    gain: [f64; PARTIALS],
    step: [f64; PARTIALS],
}

impl Side {
    fn new() -> Self {
        Self {
            re: [1.0; PARTIALS],
            im: [0.0; PARTIALS],
            cos: [1.0; PARTIALS],
            sin: [0.0; PARTIALS],
            gain: [0.0; PARTIALS],
            step: [0.0; PARTIALS],
        }
    }

    fn reset(&mut self) {
        self.re = [1.0; PARTIALS];
        self.im = [0.0; PARTIALS];
        self.gain = [0.0; PARTIALS];
        self.step = [0.0; PARTIALS];
    }

    // The note itself is the same on both sides and only its overtones
    // are `off` it: two sides each with a bass note of their own would
    // cancel and come back, over and over, wherever they are summed.
    fn tune(&mut self, hz: f64, off: f64, rate: f64) {
        for k in 0..PARTIALS {
            let hz = match k {
                0 => hz,
                _ => hz * off,
            };
            let turn = TAU * hz * (k as f64 + 1.0) / rate;
            (self.sin[k], self.cos[k]) = turn.sin_cos();
        }
    }

    // Aims every gain at `to`, reached at the next tick, and takes out
    // what rounding has done to each circle since the last.
    fn aim(&mut self, to: &[f64; PARTIALS]) {
        for (k, to) in to.iter().enumerate() {
            self.step[k] = (to - self.gain[k]) / TICK as f64;
            let off = 1.5 - 0.5 * (self.re[k] * self.re[k] + self.im[k] * self.im[k]);
            self.re[k] *= off;
            self.im[k] *= off;
        }
    }

    fn sound(&mut self, out: &mut [f64; TICK], n: usize) {
        for at in (0..PARTIALS).step_by(WIDE) {
            let span = at..at + WIDE;
            let quiet = |x: &[f64]| x.iter().all(|x| *x == 0.0);
            if quiet(&self.gain[span.clone()]) && quiet(&self.step[span.clone()]) {
                continue;
            }
            let take = |x: &[f64; PARTIALS]| -> [f64; WIDE] { std::array::from_fn(|j| x[at + j]) };
            let (mut re, mut im, mut gain) = (take(&self.re), take(&self.im), take(&self.gain));
            let (cos, sin, step) = (take(&self.cos), take(&self.sin), take(&self.step));
            for out in &mut out[..n] {
                let mut sum = 0.0;
                for j in 0..WIDE {
                    sum += gain[j] * im[j];
                    gain[j] += step[j];
                    let r = re[j] * cos[j] - im[j] * sin[j];
                    im[j] = re[j] * sin[j] + im[j] * cos[j];
                    re[j] = r;
                }
                *out += sum;
            }
            self.re[span.clone()].copy_from_slice(&re);
            self.im[span.clone()].copy_from_slice(&im);
            self.gain[span].copy_from_slice(&gain);
        }
    }
}

pub struct Voice {
    rate: f64,
    pub key: u8,
    pub velocity: f64,
    pub on: bool,
    pub down: bool,
    pub pedalled: bool,
    /// Which press this was, counted from the first.
    pub pressed: u64,
    /// How far up it starts when it joins the ring.
    pub starts: f64,
    /// Where it stands, -1 at the left to 1 at the right.
    pub place: f64,
    /// How its three hands of overtones stand.
    pub inner: [f64; 3],
    pub gain: f64,
    strike: f64,
    at: f64,
    fresh: bool,
    sides: [Side; 2],
    // What the sines were last tuned to and the tone last worked out.
    tuned: (u8, f64),
    toned: f64,
    spread: [f64; PARTIALS],
    even: [f64; 3],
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
            pressed: 0,
            starts: 0.0,
            place: 0.0,
            inner: [0.0; 3],
            gain: 0.0,
            strike: 0.0,
            at: 0.0,
            fresh: true,
            sides: [Side::new(), Side::new()],
            tuned: (255, 0.0),
            toned: -1.0,
            spread: [0.0; PARTIALS],
            even: [1.0; 3],
        }
    }

    pub fn reset(&mut self) {
        self.on = false;
        self.down = false;
        self.pedalled = false;
        self.gain = 0.0;
        self.strike = 0.0;
        self.fresh = true;
        self.sides.iter_mut().for_each(Side::reset);
    }

    pub fn held(&self) -> bool {
        self.on && (self.down || self.pedalled)
    }

    /// A key struck. One still sounding, its own or one taken for it,
    /// goes on from where it is, so that nothing steps.
    pub fn strike(&mut self, key: u8, velocity: u8, starts: f64, pressed: u64) {
        if !self.on {
            self.reset();
        }
        if !self.on || self.key != key {
            // Each key begins on a hand of its own.
            self.inner = std::array::from_fn(|k| 0.5f64.powi(((k + key as usize) % 3) as i32));
        }
        self.on = true;
        self.down = true;
        self.pedalled = false;
        self.key = key;
        self.velocity = velocity as f64 / 127.0;
        self.starts = starts;
        self.pressed = pressed;
        self.strike = 1.0;
    }

    /// Works out the gains for the end of this tick. `stands` is how
    /// the note stands in the ring, `inner` how far the overtones' own
    /// game goes in a tick and `dt` how long a tick is.
    pub fn tick(&mut self, s: &Shape, stands: f64, inner: f64, dt: f64) {
        self.tune(s);
        play(&mut self.inner, &[1.0; 3], floor_of(INNER_OVERLAP), inner);
        self.strike *= (-dt / STRIKE_S).exp();
        let stands = stands.clamp(0.0, 1.7);
        match self.held() {
            true => {
                let least = s.losers * s.losers;
                let stood = least + (1.0 - least) * stands;
                let struck = (s.strike * self.strike).powi(2);
                let to = (stood + struck).sqrt().min(1.3) * (0.4 + 0.6 * self.velocity);
                self.gain += (to - self.gain) * (1.0 - (-1000.0 * dt / ATTACK_MS).exp());
            }
            false => self.gain *= 10f64.powf(-3.0 * dt / s.release_s),
        }
        if !self.held() && self.gain < QUIET {
            self.reset();
            return;
        }
        let easing = match self.fresh {
            true => 1.0,
            false => 1.0 - (-1000.0 * dt / PLACE_MS).exp(),
        };
        self.fresh = false;
        self.at += (self.place * s.width - self.at) * easing;
        let angle = (self.at + 1.0) * FRAC_PI_4;
        let sides = [SQRT_2 * angle.cos(), SQRT_2 * angle.sin()];
        let hands: [f64; 3] = std::array::from_fn(|k| {
            let led = self.even[k] * self.even[k] * self.inner[k];
            (1.0 - s.overtones + s.overtones * led).sqrt()
        });
        let top = HIGHEST_HZ.min(0.48 * self.rate);
        let hz = hz_of(self.key);
        let closing = (-CLOSES * (1.0 - stands.min(1.0))).exp();
        let mut closed = 1.0;
        let mut gains = [0.0; PARTIALS];
        for (k, gain) in gains.iter_mut().enumerate() {
            let under = ((top - hz * (k as f64 + 1.0)) / (0.15 * top)).clamp(0.0, 1.0);
            let a = self.spread[k] * hands[k % 3] * closed * under;
            let a = a * self.gain * HEARD;
            *gain = match a > FAINT {
                true => a,
                false => 0.0,
            };
            closed *= closing;
        }
        for (side, level) in self.sides.iter_mut().zip(sides) {
            side.aim(&gains.map(|g| g * level));
        }
    }

    fn tune(&mut self, s: &Shape) {
        if self.tuned != (self.key, s.drift) {
            self.tuned = (self.key, s.drift);
            let hz = hz_of(self.key);
            let half = 2f64.powf(s.drift / 2400.0);
            self.sides[0].tune(hz, 1.0 / half, self.rate);
            self.sides[1].tune(hz, half, self.rate);
        }
        if self.toned != s.tone {
            self.toned = s.tone;
            self.spread = spread(s.tone);
            self.even = evened(&self.spread);
        }
    }

    pub fn sound(&mut self, out: &mut [[f64; TICK]; 2], n: usize) {
        for (side, out) in self.sides.iter_mut().zip(out) {
            side.sound(out, n);
        }
    }
}

fn hz_of(key: u8) -> f64 {
    440.0 * 2f64.powf((key as f64 - 69.0) / 12.0)
}
