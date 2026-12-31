//! The equaliser with its phase an analog one's: every band turns each
//! pitch as far round as the circuit it is fitted to, and is as loud there,
//! to the top of hearing.
//!
//! The bands run as they do with no latency. Each is fitted to its analog
//! curve by its level, and how far it turns a pitch follows from that only
//! nearly: a bell is a few degrees out near the top and a steep high cut put
//! high is out by two whole turns. What all of them together are still out
//! by, in level and in turn, is smooth from one pitch to the next, so one
//! short filter after them holds it, and that filter is all there is to be
//! late for: `WAIT` samples, a millisecond and a half.
//!
//! It is found by least squares over the pitches that are heard, which is
//! two tables made once and a sum for each tap. As in linear phase that is
//! done a little a sample, and the taps then glide to where they are to be.
//! While a band moves it is the band, and this catches up within some ten
//! milliseconds.

use super::{
    Coefs, EQ_Q_FLAT, EqBand, MOST_EQ_BANDS, Place, Rungs, SECTIONS, SLOPE_STEP, Shape, THROUGH,
    TOP_HZ, WALL, analog_db, between, butterworth, flat_parts, flat_whole, old, section_at,
    sections,
};
use std::f64::consts::PI;

// How far round `c`, as (1, s, s squared), turns what is `x` times the
// pitch: from none to half way round, and never past it, so parts in a row
// add up with no jump.
fn round(c: [f64; 3], x: f64) -> f64 {
    (c[1] * x).atan2(c[0] - c[2] * x * x)
}

// The same for one over another.
fn over(top: [f64; 3], under: [f64; 3], x: f64) -> f64 {
    round(top, x) - round(under, x)
}

// A 12 dB an octave high shelf whose gain is `root` to the fourth in power.
fn shelf(root: f64, q: f64, x: f64) -> f64 {
    let bend = root.sqrt() / q;
    over([1.0, bend, root], [root, bend, 1.0], x)
}

// One of 6, whose gain is `root` squared.
fn shelf_6(root: f64, x: f64) -> f64 {
    (root * x).atan() - (x / root).atan()
}

/// How far round, in radians, an analog circuit of the band's kind turns
/// `hz`, `rungs` being the band's own. `analog_power` is how much it does
/// there.
pub(super) fn analog_turn(band: &EqBand, rungs: &Rungs, hz: f64) -> f64 {
    let x = hz / band.hz as f64;
    let q = band.q as f64;
    let flat = EQ_Q_FLAT as f64;
    let root = 10f64.powf(band.gain_db as f64 / 40.0);
    if let Some(ratio) = old::ratio(band) {
        return old::turn(&ratio, x);
    }
    if let Some(slope) = band.flatness() {
        // The steps are a lift's: a cut turns the other way.
        let (lift, way) = match root < 1.0 {
            true => (1.0 / root, -1.0),
            false => (root, 1.0),
        };
        let (parts, count) = flat_whole(slope, q, lift, rungs);
        let [top, under] = parts.map(|parts| -> f64 {
            parts[..count]
                .iter()
                .map(|c| round([c[1], c[0], 1.0], x))
                .sum()
        });
        return way * (top - under);
    }
    if let Some(slope) = band.steepness() {
        // A low shelf turns as the high one that takes it back does.
        let root = if band.shape == Shape::LowShelf {
            1.0 / root
        } else {
            root
        };
        let order = slope as f64 / SLOPE_STEP as f64;
        let share = root.powf(1.0 / order);
        let pairs: f64 = (0..between::pairs(order))
            .map(|pair| shelf(share * share, butterworth(order, pair), x))
            .sum();
        let odd = if order % 2.0 == 1.0 {
            shelf_6(share, x)
        } else {
            0.0
        };
        // The steps are a lift's, and what undoes it turns the other way.
        let way = if root < 1.0 { -1.0 } else { 1.0 };
        return pairs + odd + way * rungs.turn(x);
    }
    if let Some(order) = band.sides() {
        let under: f64 = flat_parts(order as f64, q, 1.0)[..order]
            .iter()
            .map(|c| round([c[1], c[0], 1.0], x))
            .sum();
        // Each has a zero at its pitch, or one at nothing.
        let each = match band.shape {
            Shape::Notch if x > 1.0 => PI,
            Shape::Notch => 0.0,
            _ => 0.5 * PI,
        };
        return order as f64 * each - under;
    }
    match band.shape {
        Shape::Bell => over([1.0, root / q, 1.0], [1.0, 1.0 / (root * q), 1.0], x),
        // A straight line of so many dB an octave turns every pitch alike,
        // a quarter of the way round for each 6.
        Shape::Tilt if band.is_straight() => {
            0.5 * PI * (band.gain_db as f64 / 5.0) / (20.0 * 2f64.log10())
        }
        Shape::HighShelf if band.is_shaped() => shelf(root, q, x),
        Shape::LowShelf if band.is_shaped() => -shelf(root, q, x),
        Shape::HighShelf | Shape::Tilt if band.slope == 12 => shelf(root, flat, x),
        Shape::LowShelf if band.slope == 12 => -shelf(root, flat, x),
        Shape::HighShelf | Shape::Tilt => shelf_6(root, x),
        Shape::LowShelf => -shelf_6(root, x),
        Shape::LowCut | Shape::HighCut if band.is_wall() => {
            let low = band.shape == Shape::LowCut;
            WALL.iter()
                .map(|[ring, q, zero]| {
                    let (ring, zero) = if low {
                        (1.0 / ring, 1.0 / zero)
                    } else {
                        (*ring, *zero)
                    };
                    let y = x / ring;
                    let past = if x > zero { PI } else { 0.0 };
                    past - round([1.0, 1.0 / q, 1.0], y)
                })
                .sum()
        }
        Shape::LowCut | Shape::HighCut => {
            let order = band.slope as f64 / SLOPE_STEP as f64;
            let pairs = between::pairs(order);
            let under: f64 = (0..pairs)
                .map(|pair| {
                    let q = match pair {
                        0 => butterworth(order, 0) * q / flat,
                        _ => butterworth(order, pair),
                    };
                    round([1.0, 1.0 / q, 1.0], x)
                })
                .sum();
            let odd = order % 2.0 == 1.0;
            let over = if odd { x.atan() } else { 0.0 };
            match band.shape {
                // A high cut's with the pitches turned over.
                Shape::LowCut => {
                    let whole = pairs as f64 + if odd { 0.5 } else { 0.0 };
                    let (rungs, zero) = rungs.low();
                    // One of its zeros may be a little way up.
                    let zero = zero.map_or(0.0, |zero| (x / zero).atan() - 0.5 * PI);
                    PI * whole + zero - under - over + rungs.turn(x)
                }
                _ => rungs.turn(x) - under - over,
            }
        }
        Shape::Notch => (if x > 1.0 { PI } else { 0.0 }) - round([1.0, 1.0 / q, 1.0], x),
        Shape::BandPass => 0.5 * PI - round([1.0, 1.0 / q, 1.0], x),
        Shape::AllPass => over([1.0, -1.0 / q, 1.0], [1.0, 1.0 / q, 1.0], x),
    }
}

// How many samples late it is, and the filter either side of that. Even, so
// that it is a whole number of samples at half the rate as well.
pub(super) const WAIT: usize = 64;
const TAPS: usize = 2 * WAIT + 1;
// How many pitches it is fitted at, evenly from nothing to half the rate.
const PITCHES: usize = 256;
// Over the top of hearing it is let be anything, but for this much.
const UNHEARD: f64 = 1e-3;
// How far down, in dB, what is out begins to be let go, and where it is let
// go whole. A cut's far slope is not heard, and following it would bend what
// is. The most it lifts or lowers any pitch.
const LET_GO: (f64, f64) = (-40.0, -80.0);
const MOST_DB: f64 = 12.0;
// How much is done a sample while a new filter is worked out: sections of
// bands at one pitch each, pitches put together, and taps summed. Each comes
// to a microsecond at most.
const LOOKS: usize = 8;
const SUMS: usize = 4;
const FITS: usize = 6;
// And how many samples the taps take to get there.
const GLIDE: usize = 128;

type Complex = (f64, f64);

fn times(a: Complex, b: Complex) -> Complex {
    (a.0 * b.0 - a.1 * b.1, a.0 * b.1 + a.1 * b.0)
}

// What a band is out by at a pitch: how loud its analog self is there and
// how loud it is, in dB, and how much further round it should be.
#[derive(Clone, Copy, Default)]
struct Off {
    want: f64,
    is: f64,
    turn: f64,
}

impl Off {
    fn of(band: &EqBand, (made, rungs): (&[Coefs], &Rungs), w: f64, rate: f64) -> Self {
        let hz = w * rate / (2.0 * PI);
        let (size, turned) = made.iter().fold((1.0, 0.0), |(size, turned), c| {
            let (by, round) = section_at(c, w);
            (size * by, turned + round)
        });
        Self {
            want: analog_db(band, hz),
            is: 20.0 * size.max(1e-15).log10(),
            turn: analog_turn(band, rungs, hz) - turned,
        }
    }

    fn and(self, other: &Self) -> Self {
        Self {
            want: self.want + other.want,
            is: self.is + other.is,
            turn: self.turn + other.turn,
        }
    }

    // What puts it right.
    fn right(self) -> Complex {
        let heard = |db: f64| ((db - LET_GO.1) / (LET_GO.0 - LET_GO.1)).clamp(0.0, 1.0);
        let much = heard(self.want).min(heard(self.is));
        let db = (self.want - self.is).clamp(-MOST_DB, MOST_DB) * much;
        let (sin, cos) = (self.turn * much).sin_cos();
        let size = 10f64.powf(db / 20.0);
        (size * cos, size * sin)
    }
}

// What is being done about a new filter.
#[derive(Clone, Copy, PartialEq)]
enum Job {
    Idle,
    // What each band is out by, this one from this pitch on.
    Look(usize, usize),
    // What the filter is to be at each pitch, from this one on.
    Sum(usize),
    // Its taps: which of the four, and from which on.
    Fit(usize, usize),
    // The taps on their way, with so many samples to go.
    Glide(usize),
}

const PARTS: [Place; 5] = [
    Place::Stereo,
    Place::Left,
    Place::Right,
    Place::Mid,
    Place::Side,
];

#[derive(Clone)]
pub(super) struct AsAnalog {
    rate: f64,
    // What turns what is wanted at each pitch into taps: those the same
    // either side of the middle from the one part of it, and those turned
    // over from the other. A row of `PITCHES` for each.
    even: Vec<f64>,
    odd: Vec<f64>,
    // Each band as it was last looked at, the sections it is, and what it
    // is out by at each pitch.
    bands: [EqBand; MOST_EQ_BANDS],
    made: ([Coefs; SECTIONS], usize),
    rungs: Rungs,
    offs: Vec<Off>,
    top: usize,
    // Left to left, right to left, left to right and right to right: what
    // each is to be at each pitch, less a wire, and its taps as they are,
    // as they are to be, and how far they go a sample. The one for the
    // oldest sample first. With no band on a part alone the first is both sides' and
    // there is no other.
    wants: [Vec<Complex>; 4],
    taps: [Vec<f64>; 4],
    to: [Vec<f64>; 4],
    step: [Vec<f64>; 4],
    parted: bool,
    to_part: bool,
    job: Job,
    pub(super) stale: bool,
    // The last `TAPS` samples of each side, kept twice over so that they
    // are always one piece.
    held: [Vec<f64>; 2],
    at: usize,
}

impl std::fmt::Debug for AsAnalog {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "AsAnalog({WAIT} samples late)")
    }
}

fn turn_of(k: usize) -> f64 {
    PI * (k as f64 + 0.5) / PITCHES as f64
}

// The table that has `count` taps from what is wanted at each pitch, where
// tap `n` is worth `worth(n, w)` at `w`: the least squares sum, solved once.
fn table(rate: f64, count: usize, worth: impl Fn(usize, f64) -> f64) -> Vec<f64> {
    let share = |k: usize| match turn_of(k) * rate / (2.0 * PI) <= TOP_HZ {
        true => 1.0,
        false => UNHEARD,
    };
    let worths: Vec<f64> = (0..count * PITCHES)
        .map(|i| worth(i / PITCHES, turn_of(i % PITCHES)))
        .collect();
    let row = |n: usize| &worths[n * PITCHES..(n + 1) * PITCHES];
    let shares: Vec<f64> = (0..PITCHES).map(share).collect();
    // Cholesky's way: the sums as a lower triangle times itself.
    let mut low = vec![0.0; count * count];
    for i in 0..count {
        for j in 0..=i {
            let all: f64 = (0..PITCHES)
                .map(|k| row(i)[k] * row(j)[k] * shares[k])
                .sum();
            let pull = if i == j { 1e-9 * PITCHES as f64 } else { 0.0 };
            let known: f64 = (0..j)
                .map(|m| low[i * count + m] * low[j * count + m])
                .sum();
            let left = all + pull - known;
            low[i * count + j] = match i == j {
                true => left.max(1e-12).sqrt(),
                false => left / low[j * count + j],
            };
        }
    }
    let mut out: Vec<f64> = (0..count * PITCHES)
        .map(|i| worths[i] * shares[i % PITCHES])
        .collect();
    for k in 0..PITCHES {
        for i in 0..count {
            let known: f64 = (0..i)
                .map(|m| low[i * count + m] * out[m * PITCHES + k])
                .sum();
            out[i * PITCHES + k] = (out[i * PITCHES + k] - known) / low[i * count + i];
        }
        for i in (0..count).rev() {
            let known: f64 = (i + 1..count)
                .map(|m| low[m * count + i] * out[m * PITCHES + k])
                .sum();
            out[i * PITCHES + k] = (out[i * PITCHES + k] - known) / low[i * count + i];
        }
    }
    out
}

// The sum of one times another, eight side by side.
#[inline]
fn summed(a: &[f64], b: &[f64]) -> f64 {
    let (a, b) = (a.chunks_exact(8), b.chunks_exact(8));
    let rest: f64 = a
        .remainder()
        .iter()
        .zip(b.remainder())
        .map(|(a, b)| a * b)
        .sum();
    let mut all = [0.0; 8];
    for (a, b) in a.zip(b) {
        for k in 0..8 {
            all[k] += a[k] * b[k];
        }
    }
    all.iter().sum::<f64>() + rest
}

impl AsAnalog {
    // Allocates: everything it will ever want.
    pub(super) fn new(rate: f64) -> Self {
        let four = |n: usize| std::array::from_fn(|_| vec![0.0; n]);
        let mut taps: [Vec<f64>; 4] = four(TAPS);
        taps[0][WAIT] = 1.0;
        Self {
            rate,
            even: table(rate, WAIT + 1, |n, w| match n {
                0 => 1.0,
                _ => 2.0 * (n as f64 * w).cos(),
            }),
            odd: table(rate, WAIT, |n, w| -2.0 * ((n + 1) as f64 * w).sin()),
            bands: [EqBand::default(); MOST_EQ_BANDS],
            made: ([THROUGH; SECTIONS], 0),
            rungs: Rungs::NONE,
            offs: vec![Off::default(); MOST_EQ_BANDS * PITCHES],
            top: 0,
            wants: std::array::from_fn(|_| vec![(0.0, 0.0); PITCHES]),
            to: taps.clone(),
            taps,
            step: four(TAPS),
            parted: false,
            to_part: false,
            job: Job::Idle,
            stale: false,
            held: std::array::from_fn(|_| vec![0.0; 2 * TAPS]),
            at: 0,
        }
    }

    pub(super) fn reset(&mut self) {
        self.held.iter_mut().for_each(|held| held.fill(0.0));
    }

    pub(super) fn idle(&self) -> bool {
        self.job == Job::Idle
    }

    // Begins a filter for the bands as they are now asked.
    pub(super) fn begin(&mut self, asked: impl Iterator<Item = (usize, EqBand)>) {
        self.stale = false;
        let mut first = None;
        for (n, band) in asked {
            self.top = self.top.max(n + 1);
            if self.bands[n] == band {
                continue;
            }
            // Said by being unlike what was looked at: one is gone over
            // again only if it has changed.
            self.bands[n] = band;
            self.offs[n * PITCHES].want = f64::NAN;
            first = first.or(Some(n));
        }
        if let Some(n) = first {
            self.look_at(n);
        }
    }

    // Goes on to band `n`, or the next one that has changed.
    fn look_at(&mut self, n: usize) {
        let next = (n..self.top).find(|n| self.offs[n * PITCHES].want.is_nan());
        let Some(n) = next else {
            self.job = Job::Sum(0);
            return;
        };
        let band = self.bands[n];
        // A wall is flat and then it is gone: there is nothing to be nearer
        // to that anyone would hear.
        if !band.on || band.is_wall() {
            self.offs[n * PITCHES..(n + 1) * PITCHES].fill(Off::default());
            return self.look_at(n + 1);
        }
        self.made = sections(&band, self.rate);
        self.rungs = Rungs::of(&band.held(self.rate));
        self.job = Job::Look(n, 0);
    }

    // A little more of what is being done.
    fn work(&mut self) {
        match self.job {
            Job::Idle => {}
            Job::Look(n, k) => {
                let band = self.bands[n].held(self.rate);
                let made = &self.made.0[..self.made.1];
                let to = (k + (LOOKS / made.len().max(1)).max(1)).min(PITCHES);
                for k in k..to {
                    let at = n * PITCHES + k;
                    let mut off = match made.is_empty() {
                        true => Off::default(),
                        false => Off::of(&band, (made, &self.rungs), turn_of(k), self.rate),
                    };
                    // Whole turns are nothing to the sound, but part of one
                    // is where what is out is let go: from none at the
                    // bottom up, each pitch is as near the last as can be.
                    let last = if k == 0 { 0.0 } else { self.offs[at - 1].turn };
                    off.turn -= 2.0 * PI * ((off.turn - last) / (2.0 * PI)).round();
                    self.offs[at] = off;
                }
                match to == PITCHES {
                    true => self.look_at(n + 1),
                    false => self.job = Job::Look(n, to),
                }
            }
            Job::Sum(k) => {
                let on = |place: Place| {
                    self.bands[..self.top]
                        .iter()
                        .any(|band| band.on && band.place == place)
                };
                self.to_part = PARTS[1..].iter().any(|place| on(*place));
                let to = (k + SUMS).min(PITCHES);
                (k..to).for_each(|k| self.sum(k));
                self.job = match to == PITCHES {
                    true => Job::Fit(0, 0),
                    false => Job::Sum(to),
                };
            }
            Job::Fit(which, n) => {
                let to = (n + FITS).min(WAIT + 1);
                (n..to).for_each(|n| self.fit(which, n));
                let last = if self.to_part { 3 } else { 0 };
                self.job = match (to > WAIT, which == last) {
                    (false, _) => Job::Fit(which, to),
                    (true, false) => Job::Fit(which + 1, 0),
                    (true, true) => {
                        self.set_off();
                        Job::Glide(GLIDE)
                    }
                };
            }
            Job::Glide(left) => {
                let count = if self.parted { 4 } else { 1 };
                for (taps, step) in self.taps[..count].iter_mut().zip(&self.step) {
                    taps.iter_mut().zip(step).for_each(|(tap, by)| *tap += by);
                }
                self.job = match left > 1 {
                    true => Job::Glide(left - 1),
                    false => {
                        self.arrive();
                        Job::Idle
                    }
                };
            }
        }
    }

    // What the four are to be at pitch `k`. Bands on a part are put right
    // after all of them, those on a side first, as if they stood so in the
    // row: which is so but where bands on a side and on the middle or sides
    // are both put near the top.
    fn sum(&mut self, k: usize) {
        let mut all = [Off::default(); 5];
        for (n, band) in self.bands[..self.top].iter().enumerate() {
            if let (true, Some(p)) = (band.on, PARTS.iter().position(|p| *p == band.place)) {
                all[p] = all[p].and(&self.offs[n * PITCHES + k]);
            }
        }
        let both = all[0].right();
        if !self.to_part {
            self.wants[0][k] = (both.0 - 1.0, both.1);
            return;
        }
        let [_, left, right, mid, side] = all.map(Off::right);
        let same = (0.5 * (mid.0 + side.0), 0.5 * (mid.1 + side.1));
        let cross = (0.5 * (mid.0 - side.0), 0.5 * (mid.1 - side.1));
        let (left, right) = (times(both, left), times(both, right));
        let four = [
            times(left, same),
            times(right, cross),
            times(left, cross),
            times(right, same),
        ];
        for (which, (wants, want)) in self.wants.iter_mut().zip(four).enumerate() {
            let wire = if which.is_multiple_of(3) { 1.0 } else { 0.0 };
            wants[k] = (want.0 - wire, want.1);
        }
    }

    // The two taps `n` from the middle of filter `which`.
    fn fit(&mut self, which: usize, n: usize) {
        let wants = &self.wants[which];
        let row = |table: &[f64], n: usize, of: fn(&Complex) -> f64| -> f64 {
            let row = &table[n * PITCHES..(n + 1) * PITCHES];
            wants.iter().zip(row).map(|(want, by)| of(want) * by).sum()
        };
        let same = row(&self.even, n, |want| want.0);
        let turned = match n {
            0 => 0.0,
            _ => row(&self.odd, n - 1, |want| want.1),
        };
        let to = &mut self.to[which];
        if n == 0 {
            to[WAIT] = same + if which.is_multiple_of(3) { 1.0 } else { 0.0 };
            return;
        }
        // The oldest sample first, so what is later is lower.
        (to[WAIT - n], to[WAIT + n]) = (same + turned, same - turned);
    }

    // Sets the taps off toward where they are to be.
    fn set_off(&mut self) {
        if self.to_part && !self.parted {
            let (first, rest) = self.taps.split_at_mut(1);
            rest[0].fill(0.0);
            rest[1].fill(0.0);
            rest[2].copy_from_slice(&first[0]);
            self.parted = true;
        }
        if self.parted && !self.to_part {
            let (first, rest) = self.to.split_at_mut(1);
            rest[0].fill(0.0);
            rest[1].fill(0.0);
            rest[2].copy_from_slice(&first[0]);
        }
        for ((step, to), taps) in self.step.iter_mut().zip(&self.to).zip(&self.taps) {
            for ((step, to), tap) in step.iter_mut().zip(to).zip(taps) {
                *step = (to - tap) / GLIDE as f64;
            }
        }
    }

    fn arrive(&mut self) {
        for (taps, to) in self.taps.iter_mut().zip(&self.to) {
            taps.copy_from_slice(to);
        }
        self.parted = self.to_part;
    }

    // Everything at once: for when no sound has started.
    pub(super) fn settle(&mut self) {
        while !matches!(self.job, Job::Idle | Job::Glide(_)) {
            self.work();
        }
        if !self.idle() {
            self.arrive();
            self.job = Job::Idle;
        }
    }

    #[inline]
    pub(super) fn next(&mut self, left: f64, right: f64) -> (f64, f64) {
        if self.job != Job::Idle {
            self.work();
        }
        for (held, x) in self.held.iter_mut().zip([left, right]) {
            (held[self.at], held[self.at + TAPS]) = (x, x);
        }
        self.at = (self.at + 1) % TAPS;
        let now = self.at..self.at + TAPS;
        let (l, r) = (&self.held[0][now.clone()], &self.held[1][now]);
        let through = |which: usize, x: &[f64]| summed(&self.taps[which], x);
        match self.parted {
            false => (through(0, l), through(0, r)),
            true => (through(0, l) + through(1, r), through(2, l) + through(3, r)),
        }
    }

    // What puts `bands` right at `w`, as it is asked for.
    pub(super) fn meant(&self, w: f64, bands: impl Iterator<Item = EqBand>) -> (f64, f64) {
        let off =
            bands
                .filter(|band| band.on && !band.is_wall())
                .fold(Off::default(), |all, band| {
                    let (made, count) = sections(&band, self.rate);
                    let band = band.held(self.rate);
                    let made = (&made[..count], &Rungs::of(&band));
                    match count {
                        0 => all,
                        _ => all.and(&Off::of(&band, made, w, self.rate)),
                    }
                });
        let (re, im) = off.right();
        (re.hypot(im), im.atan2(re))
    }

    // What the filter as last worked out does at `w` to one part of the
    // sound with every band on that part or on both sides in it: how much,
    // and how far round, its lateness taken off. `None` for both sides where
    // bands are on a part alone, since then no one filter is theirs.
    pub(super) fn response(&self, w: f64, part: Place) -> Option<(f64, f64)> {
        let of = |which: usize| -> Complex {
            self.to[which]
                .iter()
                .enumerate()
                .fold((0.0, 0.0), |(re, im), (i, tap)| {
                    let (sin, cos) = ((i as f64 - WAIT as f64) * w).sin_cos();
                    (re + tap * cos, im + tap * sin)
                })
        };
        let (re, im) = match (self.to_part, part) {
            (false, _) | (true, Place::Left) => of(0),
            (true, Place::Right) => of(3),
            (true, Place::Mid | Place::Side) => {
                let (own, other) = (of(0), of(1));
                let by = if part == Place::Mid { 1.0 } else { -1.0 };
                (own.0 + by * other.0, own.1 + by * other.1)
            }
            (true, Place::Stereo) => return None,
        };
        Some((re.hypot(im), im.atan2(re)))
    }
}
