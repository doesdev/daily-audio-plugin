//! The one idea: where each part of the sound stands from left to
//! right is taken from its own beating. A part is a stretch of pitch
//! a little wider than the ear's own; its level is read a frame at a
//! time, and what swells and fades in it between two speeds is the
//! beat. How fast the level is climbing says which side the part is
//! on, so it climbs on one side, is loudest as it crosses the middle
//! and fades on the other, and comes back round while it is quiet.
//!
//! Neighbours go round against each other, so a note lying across the
//! border of two parts would be sent both ways and stay where it is.
//! So the spectrum is not cut at fixed borders: each hill in it, from
//! the valley under it to the valley over it, goes whole to the part
//! its top is in.

use kit_dsp::{Frames, Spectra};

/// The most parts there can be, and what each choice of Parts is.
pub const MOST_PARTS: usize = 24;
pub const PARTS: [usize; 3] = [6, 12, 24];
/// The lowest and highest pitch the parts are laid out over, in Hz.
pub const LOWEST_HZ: f64 = 40.0;
pub const HIGHEST_HZ: f64 = 16_000.0;
/// How long a frame is, in ms.
pub const FRAME_MS: f32 = 43.0;
/// The most Swell may turn a part up or down by, in dB.
pub const MOST_DB: f64 = 9.0;

// What is added to a part's power before its level is read, so that
// a part with nothing to speak of in it has no beat: 70 dB under a
// full-scale tone.
const FLOOR: f64 = 1e-7;
// A decibel is this many of the natural logs levels are kept in.
const DB: f64 = std::f64::consts::LN_10 / 20.0;
// How long a part that has started over takes to be trusted, in s.
const SURE_S: f64 = 0.25;

/// What the settings ask, in the terms the parts are worked in.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Asked {
    /// How far from the middle a part goes, 0 to 1.
    pub swing: f64,
    /// Under 0 the beat is taken out of the level, over 0 deepened.
    pub swell: f64,
    /// Where a part is when it is loudest, -1 (left) to 1 (right).
    pub loudest: f64,
    /// Whether every other part goes round the other way.
    pub other: bool,
    /// The slowest and fastest beat that counts, in Hz.
    pub slowest: f64,
    pub fastest: f64,
    /// How deep a beat goes half of the way, peak to trough, in dB.
    pub reach: f64,
    /// Which of `PARTS`.
    pub parts: usize,
    /// How long everything stands still after a hit, in s; nought and
    /// hits are not looked for.
    pub hold: f64,
    /// The pitches between which anything moves, in Hz.
    pub from: f64,
    pub to: f64,
}

/// A pitch on the scale the ear spaces its own bands by.
pub fn steps_of(hz: f64) -> f64 {
    21.4 * (1.0 + 0.00437 * hz).log10()
}

pub fn hz_of(steps: f64) -> f64 {
    (10f64.powf(steps / 21.4) - 1.0) / 0.00437
}

/// The pitch part `index` of `parts` is centred on, in Hz.
pub fn centre_of(index: usize, parts: usize) -> f64 {
    hz_of(middle_of(index, parts))
}

/// How much of the way a beat `deep` dB from peak to trough is
/// carried, where one `reach` dB deep goes half of it.
pub fn carried(deep: f64, reach: f64) -> f64 {
    let r = (deep / reach.max(0.01)).powi(4);
    r / (1.0 + r)
}

/// Where a part stands, -1 (left) to 1 (right), from how fast its
/// level is climbing and how far it stands over its own middle, both
/// from -1 to 1. `loudest` is where it is to be when it is loudest;
/// `turn` is 1, or -1 for a part that goes the other way round.
pub fn place(climbing: f64, standing: f64, loudest: f64, turn: f64) -> f64 {
    let angle = loudest.clamp(-1.0, 1.0) * std::f64::consts::FRAC_PI_2;
    (-climbing * turn * angle.cos() + standing * angle.sin()).clamp(-1.0, 1.0)
}

// A mean that counts from where it was started: after one reading it
// is that reading, and it forgets over a time from then on.
#[derive(Debug, Clone, Copy, Default)]
struct Mean {
    sum: f64,
    weight: f64,
}

impl Mean {
    fn next(&mut self, x: f64, keeps: f64) -> f64 {
        self.sum = self.sum * keeps + x * (1.0 - keeps);
        self.weight = self.weight * keeps + (1.0 - keeps);
        self.sum / self.weight
    }
}

#[derive(Debug, Clone, Copy, Default)]
struct Part {
    // The level, smoothed twice.
    quick: [f64; 2],
    // How fast it has been climbing on the whole, which a note dying
    // away steadily has and no beat has, and the beat, which is what
    // is left added up.
    drift: Mean,
    beat: f64,
    deep: Mean,
    fast: Mean,
    // Frames since it started over; nought is never yet.
    age: u32,
    // Where it stands, and what it is turned up by.
    place: f64,
    gain: f64,
    // For the picture.
    standing: f64,
    heard: bool,
}

/// The poles the parts are followed with, worked out once a frame.
struct Pace {
    dt: f64,
    quick: f64,
    slow: f64,
    keeps: f64,
}

impl Pace {
    fn of(asked: &Asked, dt: f64) -> Self {
        let pole = |hz: f64| 1.0 - (-std::f64::consts::TAU * hz * dt).exp();
        Self {
            dt,
            quick: pole(asked.fastest * 1.5),
            slow: pole(asked.slowest * 0.5),
            keeps: (-dt * asked.slowest * 2.0).exp(),
        }
    }
}

impl Part {
    // A level to start again from: nothing before it counts.
    fn start(&mut self, level: f64) {
        self.quick = [level; 2];
        self.beat = 0.0;
        (self.drift, self.deep, self.fast) = Default::default();
        self.age = 1;
    }

    fn next(&mut self, power: f64, asked: &Asked, pace: &Pace, turn: f64, still: bool) {
        let level = 0.5 * (power + FLOOR).ln();
        self.heard = power > FLOOR;
        if self.age == 0 || still {
            self.start(level);
            // What was on its way goes back to the middle, not at
            // once: a hit is not to jump.
            self.place *= 0.6;
            self.gain *= 0.6;
            self.standing *= 0.6;
            return;
        }
        self.age = self.age.saturating_add(1);
        let was = self.quick[1];
        self.quick[0] += (level - self.quick[0]) * pace.quick;
        self.quick[1] += (self.quick[0] - self.quick[1]) * pace.quick;
        let climb = (self.quick[1] - was) / pace.dt;
        let climb = climb - self.drift.next(climb, 1.0 - pace.slow);
        self.beat += climb * pace.dt - self.beat * pace.slow;
        let beat = self.beat;
        let size = |mean: f64| (2.0 * mean).sqrt().max(1e-9);
        let deep = size(self.deep.next(beat * beat, pace.keeps));
        let fast = size(self.fast.next(climb * climb, pace.keeps));
        let sure = (self.age as f64 * pace.dt / SURE_S).min(1.0);
        let share = sure * carried(2.0 * deep / DB, asked.reach);
        self.standing = share * (beat / deep).clamp(-1.0, 1.0);
        let climbing = share * (climb / fast).clamp(-1.0, 1.0);
        self.place = place(climbing, self.standing, asked.loudest, turn);
        let most = MOST_DB * DB;
        self.gain = (asked.swell * sure * beat).clamp(-most, most);
    }
}

pub struct Ring {
    rate: f32,
    frames: Frames,
    // Where each bin is, on the ear's scale.
    steps: Vec<f64>,
    // How loud each bin of the sound that is moved has been lately,
    // and the part it is in.
    lately: Vec<f64>,
    owners: Vec<u8>,
    parts: [Part; MOST_PARTS],
    // How many there were last frame: another number starts over.
    count: usize,
    // How many more frames all stand still, and whether a hit has
    // come since the last.
    still: usize,
    struck: bool,
}

impl Ring {
    /// Allocates.
    pub fn new(rate: f32) -> Self {
        let frames = Frames::new(Frames::size_for(rate, FRAME_MS));
        let bin = rate as f64 / frames.size() as f64;
        Self {
            rate,
            lately: vec![0.0; frames.size() / 2 + 1],
            owners: vec![0; frames.size() / 2 + 1],
            steps: (0..=frames.size() / 2)
                .map(|k| steps_of(k as f64 * bin))
                .collect(),
            frames,
            parts: [Part::default(); MOST_PARTS],
            count: 0,
            still: 0,
            struck: false,
        }
    }

    pub fn delay(&self) -> usize {
        self.frames.delay()
    }

    pub fn reset(&mut self) {
        self.frames.reset();
        self.parts = [Part::default(); MOST_PARTS];
        self.lately.fill(0.0);
        (self.count, self.still, self.struck) = (0, 0, false);
    }

    /// A hit, heard now.
    pub fn strike(&mut self) {
        self.struck = true;
    }

    /// Where part `index` stands, -1 to 1, and whether it is louder
    /// or quieter than its own middle, -1 to 1; `None` where there is
    /// no such part or nothing in it.
    pub fn part(&self, index: usize) -> Option<(f64, f64)> {
        let part = self.parts.get(index)?;
        (index < self.count && part.heard).then_some((part.place, part.standing))
    }

    /// The middle and the sound whose beats are followed, in; out,
    /// `delay()` late, what is to be added to the sides and what to
    /// the middle.
    #[inline]
    pub fn next(&mut self, middle: f32, followed: f32, asked: &Asked) -> (f64, f64) {
        let dt = self.frames.step() as f64 / self.rate as f64;
        let size = self.frames.size();
        let Self {
            frames,
            steps,
            lately,
            owners,
            parts,
            count,
            still,
            struck,
            ..
        } = self;
        frames.next(middle, followed, |spectra| {
            let n = PARTS[asked.parts.min(PARTS.len() - 1)];
            if n != *count {
                parts.iter_mut().for_each(|p| *p = Part::default());
                *count = n;
                for (owner, step) in owners.iter_mut().zip(steps.iter()) {
                    *owner = part_at(*step, n) as u8;
                }
            }
            // A hit is at the very end of the frame it is heard in,
            // and is in every frame until one has gone by.
            if std::mem::take(struck) && asked.hold > 0.0 {
                *still = 4 + (asked.hold / dt).round() as usize;
            }
            let holding = *still > 0;
            *still = still.saturating_sub(1);
            share_out(&spectra, steps, lately, owners, n, dt);
            let within = Within { steps, owners };
            turn_round(spectra, &within, &mut parts[..n], asked, dt, size, holding);
        })
    }
}

// How wide each of `parts` is on the ear's scale, and where part
// `index` has its middle there.
fn wide_of(parts: usize) -> f64 {
    (steps_of(HIGHEST_HZ) - steps_of(LOWEST_HZ)) / parts as f64
}

fn middle_of(index: usize, parts: usize) -> f64 {
    steps_of(LOWEST_HZ) + wide_of(parts) * (index as f64 + 0.5)
}

// The part a pitch is in, by its middle alone.
fn part_at(step: f64, parts: usize) -> usize {
    let at = (step - steps_of(LOWEST_HZ)) / wide_of(parts);
    (at.max(0.0) as usize).min(parts - 1)
}

// Gives each hill of the spectrum, valley to valley, to the part its
// top is in. A hill whose top is close by a border stays with the part
// it was in, so that it does not change sides as it wavers.
fn share_out(
    spectra: &Spectra,
    steps: &[f64],
    lately: &mut [f64],
    owners: &mut [u8],
    parts: usize,
    dt: f64,
) {
    let follows = 1.0 - (-dt / 0.2).exp();
    let (re, im) = (&*spectra.first.0, &*spectra.first.1);
    for ((lately, re), im) in lately.iter_mut().zip(re).zip(im) {
        *lately += (re * re + im * im - *lately) * follows;
    }
    let last = lately.len() - 1;
    let mut from = 0;
    while from <= last {
        let mut top = from;
        while top < last && lately[top + 1] >= lately[top] {
            top += 1;
        }
        let mut to = top;
        while to < last && lately[to + 1] < lately[to] {
            to += 1;
        }
        let was = (owners[top] as usize).min(parts - 1);
        let off = (steps[top] - middle_of(was, parts)).abs() / wide_of(parts);
        let own = match off < 0.65 {
            true => was,
            false => part_at(steps[top], parts),
        };
        owners[from..=to].fill(own as u8);
        from = to + 1;
    }
}

// Which part each bin is in.
struct Within<'a> {
    steps: &'a [f64],
    owners: &'a [u8],
}

impl Within<'_> {
    // Calls `each` with every bin, the part it is in, and the part it
    // leans to with how much: a quarter at a border, so that a gain
    // does not jump from one bin to the next.
    fn walk(&self, mut each: impl FnMut(usize, usize, usize, f64)) {
        let last = self.owners.len() - 1;
        for (k, &own) in self.owners.iter().enumerate() {
            let before = self.owners[k.max(1) - 1];
            let after = self.owners[(k + 1).min(last)];
            let next = if before != own { before } else { after };
            let lean = if next != own { 0.25 } else { 0.0 };
            each(k, own as usize, next as usize, lean);
        }
    }
}

fn turn_round(
    spectra: Spectra,
    within: &Within,
    parts: &mut [Part],
    asked: &Asked,
    dt: f64,
    size: usize,
    still: bool,
) {
    let mut power = [0.0f64; MOST_PARTS];
    let (fr, fi) = (&*spectra.second.0, &*spectra.second.1);
    within.walk(|k, part, _, _| power[part] += fr[k] * fr[k] + fi[k] * fi[k]);
    // So that a full-scale tone alone in a part is one.
    let scale = 8.0 / (size as f64 * size as f64);
    let pace = Pace::of(asked, dt);
    for (i, part) in parts.iter_mut().enumerate() {
        let turn = match asked.other && i % 2 == 1 {
            true => -1.0,
            false => 1.0,
        };
        part.next(power[i] * scale, asked, &pace, turn, still);
    }
    // Nothing moves outside From and To, each an edge as wide as a
    // step of the ear's own.
    let (from, to) = (steps_of(asked.from), steps_of(asked.to.max(asked.from)));
    let (fr, fi) = spectra.first;
    let (sr, si) = spectra.second;
    let moved = |a: &Part, b: &Part, t: f64, inside: f64| {
        let gain = (inside * (a.gain + (b.gain - a.gain) * t)).exp();
        let place = a.place + (b.place - a.place) * t;
        (gain, inside * asked.swing * place * gain)
    };
    // Nearly every bin is well inside its part, and has what the rest
    // of the part has: worked out once, not a thousand times.
    let mut whole = [(1.0, 0.0); MOST_PARTS];
    for (whole, part) in whole.iter_mut().zip(parts.iter()) {
        *whole = moved(part, part, 0.0, 1.0);
    }
    within.walk(|k, own, next, t| {
        let step = within.steps[k];
        let inside = (step - from + 0.5).clamp(0.0, 1.0) * (to - step + 0.5).clamp(0.0, 1.0);
        let (gain, side) = match t == 0.0 && inside == 1.0 {
            true => whole[own],
            false => moved(&parts[own], &parts[next], t, inside),
        };
        // The second sound's place holds what goes on the middle,
        // and the first's what goes on the sides.
        let (re, im) = (fr[k], fi[k]);
        // Right is minus the sides, so a part on the left adds.
        (fr[k], fi[k]) = (-re * side, -im * side);
        (sr[k], si[k]) = (re * (gain - 1.0), im * (gain - 1.0));
    });
}
