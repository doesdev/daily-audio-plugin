//! Drip Feed with a sound brought in. The faucet is the plugin's own,
//! untouched, so a drop falls when it always did and is as big as it
//! always was; what is new is only what a drop is heard as.
//!
//! A drop was a sine struck once. That is a resonator of one mode with
//! an impulse put in, so both halves can be something else: the modes
//! can be those of a sound (`Body`), and what strikes them can be a
//! slice of one. A slice can also be heard as it is.

use crate::cast::{Body, MODES};
use crate::faucet::{self, Faucet, STEP};
use std::f64::consts::{FRAC_PI_4, TAU};

pub const TAPS: usize = 16;
pub const PINGS: usize = 4;
const FADE_IN_S: f64 = 0.0005;
const SPLASH_S: f64 = 0.0012;
const HEARD: f64 = 0.3;
/// A bank's pitch climbs in steps this long.
const BEND: usize = 16;
/// The longest a slice strikes for.
const STRIKE_S: f64 = 0.06;
/// How many modes are worked side by side.
const WIDE: usize = 8;

/// What a drop is heard as.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Way {
    /// The body's modes, struck once, with the sound's own hit in
    /// place of the splash.
    Cast,
    /// A slice of the sound, on the key.
    Slice,
    /// The body's modes, struck by a slice of the sound.
    Struck,
}

#[derive(Debug, Clone, Copy)]
pub struct Shape {
    pub unrest: f64,
    pub touch: f64,
    /// Seconds a drop takes on average.
    pub beat_s: f64,
    pub ring_s: f64,
    pub rise_st: f64,
    pub give: f64,
    pub splash: f64,
    pub width: f64,
}

impl Default for Shape {
    /// As the plugin opens, at 100 beats a minute.
    fn default() -> Self {
        Self {
            unrest: 0.6,
            touch: 0.3,
            beat_s: 0.3,
            ring_s: 0.3,
            rise_st: 3.0,
            give: 40.0,
            splash: 0.15,
            width: 0.6,
        }
    }
}

/// What a sound is made into before it is played.
pub struct Seed {
    pub way: Way,
    /// What rings.
    pub body: Body,
    /// What the slices are of.
    pub sound: Vec<f64>,
    pub sound_hz: f64,
    /// The loudness of the sound from each place in it, for a slice
    /// from a quiet place to be heard.
    lift: Vec<f64>,
    rate: f64,
}

const PLACES: usize = 64;

impl Seed {
    pub fn new(way: Way, body: Body, from: &Body, rate: f64) -> Self {
        let sound = from.sound.clone();
        let long = (0.05 * rate) as usize;
        let lift = (0..PLACES)
            .map(|i| {
                let at = i * sound.len() / PLACES;
                let run = &sound[at..(at + long).min(sound.len())];
                let mean = run.iter().map(|x| x * x).sum::<f64>() / run.len().max(1) as f64;
                // Never more than 24 dB, so a silence is not made loud.
                (0.5 / mean.sqrt().max(1e-9)).min(16.0)
            })
            .collect();
        Self {
            way,
            body,
            sound,
            sound_hz: from.root_hz,
            lift,
            rate,
        }
    }

    pub fn plain(rate: f64) -> Self {
        Self::new(Way::Cast, Body::plain(), &Body::plain(), rate)
    }
}

#[derive(Clone, Copy)]
struct Ping {
    on: bool,
    modes: usize,
    re: [f32; MODES],
    im: [f32; MODES],
    // Each mode's turn a sample, with what it loses in it.
    tr: [f32; MODES],
    ti: [f32; MODES],
    gain: [f32; MODES],
    base: [f64; MODES],
    fall: [f64; MODES],
    bend: f64,
    rise: f64,
    ring: f64,
    age: usize,
    loud: f64,
    fade: f64,
    // Where in the sound it is, how fast through it, and how loud.
    at: f64,
    pace: f64,
    slice: f64,
    splash: f64,
}

impl Ping {
    const NONE: Self = Self {
        on: false,
        modes: 0,
        re: [0.0; MODES],
        im: [0.0; MODES],
        tr: [0.0; MODES],
        ti: [0.0; MODES],
        gain: [0.0; MODES],
        base: [0.0; MODES],
        fall: [0.0; MODES],
        bend: 1.0,
        rise: 1.0,
        ring: 0.0,
        age: 0,
        loud: 0.0,
        fade: 0.0,
        at: 0.0,
        pace: 1.0,
        slice: 0.0,
        splash: 0.0,
    };

    #[inline]
    fn turn(&mut self, x: f64) -> f64 {
        let x = x as f32;
        let n = self.modes.div_ceil(WIDE);
        let mut sum = [0.0f32; WIDE];
        let sets = self.re.as_chunks_mut::<WIDE>().0.iter_mut();
        let sets = sets.zip(self.im.as_chunks_mut::<WIDE>().0);
        let turns = self.tr.as_chunks::<WIDE>().0.iter();
        let turns = turns.zip(self.ti.as_chunks::<WIDE>().0);
        let gains = self.gain.as_chunks::<WIDE>().0;
        for (((re, im), (tr, ti)), g) in sets.zip(turns).zip(gains).take(n) {
            for j in 0..WIDE {
                let r = re[j] + x;
                sum[j] += g[j] * im[j];
                re[j] = r * tr[j] - im[j] * ti[j];
                im[j] = im[j] * tr[j] + r * ti[j];
            }
        }
        sum.iter().sum::<f32>() as f64
    }

    /// Where each mode's turn starts.
    fn wind(&mut self) {
        for k in 0..self.modes {
            let (s, c) = self.base[k].sin_cos();
            self.tr[k] = (self.fall[k] * c) as f32;
            self.ti[k] = (self.fall[k] * s) as f32;
        }
    }

    // Each turn moved round by the little it climbs, by series: a sine
    // worked out for each was half of what a full body cost.
    fn climb(&mut self, rise: f64) {
        let to = (rise * (1.0 - self.rise)).exp();
        let by = to - self.bend;
        self.bend = to;
        for k in 0..self.modes.next_multiple_of(WIDE) {
            let d = (self.base[k] * by) as f32;
            let d2 = d * d;
            let c = 1.0 - d2 * (0.5 - d2 * (1.0 / 24.0));
            let s = d * (1.0 - d2 * (1.0 / 6.0 - d2 * (1.0 / 120.0)));
            let (r, i) = (self.tr[k], self.ti[k]);
            self.tr[k] = r * c - i * s;
            self.ti[k] = i * c + r * s;
        }
    }
}

fn read(x: &[f64], at: f64) -> f64 {
    let i = at as usize;
    let get = |i: usize| x.get(i).copied().unwrap_or(0.0);
    let (a, b, c, d) = (get(i.wrapping_sub(1)), get(i), get(i + 1), get(i + 2));
    let f = at - i as f64;
    b + 0.5 * f * (c - a + f * (2.0 * a - 5.0 * b + 4.0 * c - d + f * (3.0 * (b - c) + d - a)))
}

struct Tap {
    key: u8,
    down: bool,
    velocity: f64,
    faucet: Faucet,
    owed: f64,
    pings: [Ping; PINGS],
    noise: u32,
    last_noise: f64,
}

/// When each drop fell, in samples, and how big it was.
pub type Falls = Vec<(usize, f64)>;

pub struct Drips {
    rate: f64,
    taps: Vec<Tap>,
    pub falls: Falls,
    now: usize,
}

// Drip Feed's own two rules, said again here since a program that
// links it can link no other plugin. `tests/same.rs` holds them to it.
fn seat(key: u8) -> f64 {
    ((key as f64 - 66.0) / 30.0).clamp(-1.0, 1.0)
}

fn touched(unrest: f64, touch: f64, velocity: f64) -> f64 {
    (unrest + touch * (velocity - 0.5) * 0.5).clamp(0.0, 1.0)
}

fn keyed(key: u8) -> f64 {
    440.0 * 2f64.powf((key as f64 - 69.0) / 12.0)
}

impl Tap {
    fn unrest(&self, s: &Shape) -> f64 {
        touched(s.unrest, s.touch, self.velocity)
    }

    fn drop(&mut self, fell: f64, s: &Shape, seed: &Seed) -> f64 {
        let rate = seed.rate;
        let u = self.unrest(s);
        let size = (fell / (faucet::flow(u) * faucet::mean_interval(u))).max(1e-3);
        let hz = keyed(self.key) * 2f64.powf(-s.give * size.log2() / 1200.0);
        let slot = (0..PINGS)
            .min_by(|a, b| {
                let l = |p: &Ping| if p.on { p.loud * p.ring } else { -1.0 };
                l(&self.pings[*a]).total_cmp(&l(&self.pings[*b]))
            })
            .unwrap_or(0);
        let mut p = Ping {
            on: true,
            loud: self.velocity * size.sqrt().min(2.0),
            ring: 1.0,
            splash: 1.0,
            ..Ping::NONE
        };
        for m in &seed.body.modes {
            let hz = hz * m.ratio;
            if hz >= 0.45 * rate {
                continue;
            }
            let k = p.modes;
            p.base[k] = TAU * hz / rate;
            p.fall[k] = (-6.907_755 / (s.ring_s * m.ring * rate)).exp();
            p.gain[k] = m.gain as f32;
            p.modes += 1;
        }
        p.wind();
        // The bigger the drop, the later in the sound its slice: a
        // steady tap plays one place in it, and a restless one goes
        // round as many as it has sizes of drop.
        let place = ((size - 0.4) / 1.4).clamp(0.0, 0.999);
        let from = place * 0.8 * seed.sound.len() as f64;
        match seed.way {
            Way::Cast => {}
            Way::Slice => {
                p.at = from;
                p.pace = hz / seed.sound_hz;
                p.slice = seed.lift[((place * 0.8) * PLACES as f64) as usize];
            }
            Way::Struck => {
                p.at = from;
                p.slice = self.strikes(&p, from as usize, seed);
            }
        }
        self.pings[slot] = p;
        size
    }

    // What a slice is to be turned up by for the body to ring as loud
    // as when it is struck once.
    fn strikes(&self, p: &Ping, from: usize, seed: &Seed) -> f64 {
        let long = (STRIKE_S * seed.rate) as usize;
        let run = &seed.sound[from.min(seed.sound.len())..];
        let (mut heard, mut meant) = (0.0, 1e-12);
        for k in 0..p.modes {
            let (s, c) = p.base[k].sin_cos();
            let (mut re, mut im) = (0.0, 0.0);
            for x in run.iter().take(long).rev() {
                (re, im) = (re * c - im * s + x, re * s + im * c);
            }
            heard += (p.gain[k] as f64).powi(2) * (re * re + im * im);
            meant += (p.gain[k] as f64).powi(2);
        }
        (meant / heard.max(1e-9)).sqrt().min(8.0)
    }

    fn noise(&mut self) -> f64 {
        self.noise ^= self.noise << 13;
        self.noise ^= self.noise >> 17;
        self.noise ^= self.noise << 5;
        let white = self.noise as f64 / u32::MAX as f64 * 2.0 - 1.0;
        let high = 0.5 * (white - self.last_noise);
        self.last_noise = white;
        high
    }

    fn sample(&mut self, s: &Shape, w: &Worked, seed: &Seed) -> f64 {
        let (mut out, mut splashing) = (0.0, 0.0);
        let strike = STRIKE_S * seed.rate;
        for p in self.pings.iter_mut().filter(|p| p.on) {
            let heard = match seed.way {
                Way::Cast => {
                    let hit = seed.body.hit.get(p.age).copied().unwrap_or(0.0);
                    let struck = if p.age == 0 { 1.0 } else { 0.0 };
                    p.fade * p.turn(struck) + 4.0 * s.splash * hit
                }
                Way::Slice => {
                    let x = read(&seed.sound, p.at) * p.slice;
                    p.at += p.pace * p.bend;
                    p.fade * p.ring * x
                }
                Way::Struck => {
                    let gone = p.age as f64 / strike;
                    let x = match gone < 1.0 {
                        true => read(&seed.sound, p.at) * p.slice * (1.0 - gone).powi(2),
                        false => 0.0,
                    };
                    p.at += 1.0;
                    p.fade * p.turn(x)
                }
            };
            out += p.loud * heard;
            splashing += p.loud * p.splash;
            p.fade = (p.fade + w.fade).min(1.0);
            p.ring *= w.ring;
            p.rise *= w.rise;
            p.splash *= w.splash;
            p.age += 1;
            if w.climb > 0.0 && p.age % BEND == 0 && p.rise > 1e-3 {
                p.climb(w.climb);
            }
            // Modes can outlast the note's own, by as much as four.
            if p.ring < 1e-4 && (seed.body.modes.len() == 1 || p.ring < 1e-9) {
                p.on = false;
            }
        }
        // The hiss is only for a drop with no hit of its own.
        if seed.body.hit.is_empty() && seed.way == Way::Cast && s.splash > 0.0 && splashing > 1e-5 {
            out += s.splash * splashing * 4.0 * self.noise();
        }
        out
    }
}

struct Worked {
    fade: f64,
    ring: f64,
    rise: f64,
    splash: f64,
    climb: f64,
}

/// Seconds from the start, how long held, the key, how hard.
pub type Note = (f64, f64, u8, u8);

impl Drips {
    pub fn new(rate: f64) -> Self {
        faucet::ready();
        let tap = || Tap {
            key: 0,
            down: false,
            velocity: 0.0,
            faucet: Faucet::new(),
            owed: 0.0,
            pings: [Ping::NONE; PINGS],
            noise: 1,
            last_noise: 0.0,
        };
        Self {
            rate,
            taps: (0..TAPS).map(|_| tap()).collect(),
            falls: Vec::new(),
            now: 0,
        }
    }

    pub fn press(&mut self, key: u8, velocity: u8, s: &Shape, seed: &Seed) {
        let quiet = |t: &Tap| !t.down && t.pings.iter().all(|p| !p.on);
        let slot = self.taps.iter().position(quiet).unwrap_or(0);
        let t = &mut self.taps[slot];
        t.key = key;
        t.down = true;
        t.velocity = velocity as f64 / 127.0;
        let at = faucet::nearest(t.unrest(s));
        t.faucet = at.faucet;
        t.owed = 0.0;
        t.noise = 0x9E37_79B9 ^ key as u32;
        let size = t.drop(at.fell, s, seed);
        self.falls.push((self.now, size));
    }

    pub fn lift(&mut self, key: u8) {
        let held = self.taps.iter_mut().filter(|t| t.down && t.key == key);
        held.for_each(|t| t.down = false);
    }

    pub fn play(&mut self, notes: &[Note], long_s: f64, s: &Shape, seed: &Seed) -> [Vec<f32>; 2] {
        let rate = self.rate;
        let at = |s: f64| (s * rate) as usize;
        let w = Worked {
            fade: 1.0 / (FADE_IN_S * rate),
            ring: (-6.907_755 / (s.ring_s * rate)).exp(),
            rise: (-3.0 / (s.ring_s / 3.0 * rate)).exp(),
            splash: (-1.0 / (SPLASH_S * rate)).exp(),
            climb: s.rise_st * std::f64::consts::LN_2 / 12.0,
        };
        let mut out = [Vec::new(), Vec::new()];
        for i in 0..at(long_s) {
            self.now = i;
            for &(from, held, key, velocity) in notes {
                if at(from + held) == i {
                    self.lift(key);
                }
                if at(from) == i {
                    self.press(key, velocity, s, seed);
                }
            }
            let (mut l, mut r) = (0.0, 0.0);
            for t in &mut self.taps {
                if t.down {
                    let u = t.unrest(s);
                    t.owed += faucet::mean_interval(u) / (s.beat_s * rate * STEP);
                    while t.owed >= 1.0 {
                        t.owed -= 1.0;
                        if let Some(fell) = t.faucet.step(faucet::flow(u), STEP) {
                            let size = t.drop(fell, s, seed);
                            self.falls.push((i, size));
                        }
                    }
                }
                let x = t.sample(s, &w, seed) * HEARD;
                let angle = (s.width * seat(t.key) + 1.0) * FRAC_PI_4;
                l += x * angle.cos();
                r += x * angle.sin();
            }
            out[0].push(l as f32);
            out[1].push(r as f32);
        }
        out
    }
}
