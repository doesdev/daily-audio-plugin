//! The equaliser in linear phase: every pitch comes out equally
//! late, so nothing is smeared in time, at the price of that
//! lateness and of a little of every sound arriving before it.
//!
//! The bands are not run as filters here. What they do together at
//! every pitch is worked out as a level and nothing else, and turned
//! into one long filter that is the same forwards and backwards,
//! which the kit's long-filter engine (`Bands`) sums cheaply. Two
//! things follow that the filters in a row cannot have.
//!
//! The level asked for is the analog curve itself, so there is
//! nothing squeezed toward the top and nothing to put right.
//!
//! And bands on the left, the right, the middle and the sides go
//! into the same one pass. Whatever the bands do to a left and a
//! right is, at each pitch, four numbers: how much of the left comes
//! out on the left, of the right on the left, of the left on the
//! right, and of the right on the right. Each band changes those
//! four in its turn, so four long filters hold all the bands there
//! are, in any mixture, at one latency. The usual way, a pass for
//! left and right and another for middle and sides, doubles it.
//!
//! Working the filters out takes far longer than one sample has, so
//! it is done a little a sample: the levels a few pitches at a
//! time, then the transform a few steps at a time, then the long
//! filter is handed over and crossed to. The sound follows a change
//! about a tenth of a second behind, and never steps.

use super::{EqBand, MOST_EQ_BANDS, Place, Shape, analog_power, swings};
use crate::bands::{BETA, Bands, bessel};
use std::f64::consts::PI;

// How much is done a sample while new filters are being worked out:
// levels of this many bands at one pitch each, or this many steps of
// the transform. About a microsecond either way.
const BAND_PITCHES: usize = 24;
const STEPS: usize = 192;
// And this many numbers moved from one place to another.
const MOVES: usize = 1024;

// A transform (radix two, in place) that can be done a few steps at
// a time and picked up where it was left.
#[derive(Clone)]
struct Staged {
    n: usize,
    swap: Vec<u32>,
    cos: Vec<f64>,
    sin: Vec<f64>,
    // Where it has got to: the swaps first, then each pass.
    at: usize,
    len: usize,
    start: usize,
    j: usize,
}

impl Staged {
    fn new(n: usize) -> Self {
        let bits = n.trailing_zeros();
        Self {
            n,
            swap: (0..n as u32)
                .map(|i| i.reverse_bits() >> (32 - bits))
                .collect(),
            cos: (0..n / 2)
                .map(|i| (2.0 * PI * i as f64 / n as f64).cos())
                .collect(),
            sin: (0..n / 2)
                .map(|i| (2.0 * PI * i as f64 / n as f64).sin())
                .collect(),
            at: 0,
            len: 2,
            start: 0,
            j: 0,
        }
    }

    fn begin(&mut self) {
        (self.at, self.len, self.start, self.j) = (0, 2, 0, 0);
    }

    // Up to `most` steps more. True once it is done.
    fn work(&mut self, re: &mut [f64], im: &mut [f64], most: usize) -> bool {
        let mut left = most;
        while self.at < self.n && left > 0 {
            let other = self.swap[self.at] as usize;
            if self.at < other {
                re.swap(self.at, other);
                im.swap(self.at, other);
            }
            self.at += 1;
            left -= 1;
        }
        while self.len <= self.n && left > 0 {
            let half = self.len / 2;
            let turn = self.j * (self.n / self.len);
            let (c, s) = (self.cos[turn], -self.sin[turn]);
            let (a, b) = (self.start + self.j, self.start + self.j + half);
            let (xr, xi) = (re[b] * c - im[b] * s, re[b] * s + im[b] * c);
            (re[b], im[b]) = (re[a] - xr, im[a] - xi);
            (re[a], im[a]) = (re[a] + xr, im[a] + xi);
            left -= 1;
            self.j += 1;
            if self.j == half {
                (self.j, self.start) = (0, self.start + self.len);
                if self.start == self.n {
                    (self.start, self.len) = (0, self.len * 2);
                }
            }
        }
        self.len > self.n
    }
}

// What is being done about new filters.
#[derive(Clone, Copy, PartialEq)]
enum Job {
    Idle,
    // The levels, from this pitch on.
    Levels(usize),
    // Laying one of the four out for its transform, from this
    // pitch on; the transform; and taking the filter from it, from
    // this tap on.
    Lay(usize, usize),
    Turn(usize),
    Take(usize, usize),
    // Handing one of the four to its engine, from this tap on.
    Give(usize, usize),
}

#[derive(Clone)]
pub(super) struct Linear {
    rate: f64,
    half: usize,
    n: usize,
    // Four long filters. What the bands come to at each pitch is
    // four numbers: left to left, right to left, left to right and
    // right to right. Most of the time the two sides are alike and
    // nothing crosses, so they are kept as: what both sides have of
    // themselves; what each has of the other; and what the right
    // has over the left of each. Then the first runs both sides
    // and is all there is, the second runs only if a band is on
    // the middle or sides, and the last two only if one is on the
    // left or right alone.
    engines: [Bands; 4],
    // Which of them are running, and how many samples one that is
    // now nothing still has to run before it can stop.
    awake: [bool; 4],
    until: [usize; 4],
    // How often the engines are told to carry on, and the count.
    block: usize,
    tick: usize,
    fft: Staged,
    re: Vec<f64>,
    im: Vec<f64>,
    // What each of the four is at each pitch, from nothing to half
    // the rate.
    levels: [Vec<f64>; 4],
    // The four filters as last worked out, from the middle out.
    taps: [Vec<f64>; 4],
    window: Vec<f64>,
    job: Job,
    pub(super) stale: bool,
    doing: [EqBand; MOST_EQ_BANDS],
    count: usize,
    // Whether any band being done is on one side alone, or on the
    // middle or sides alone: without the first the two sides are
    // alike, and without the second nothing crosses.
    sided: bool,
    crossed: bool,
}

impl std::fmt::Debug for Linear {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Linear({} samples late)", self.half)
    }
}

impl Linear {
    // Allocates: everything it will ever want.
    pub(super) fn new(rate: f64, ms: u32) -> Self {
        let wire = |n: usize| if n == 0 { 1.0 } else { 0.0 };
        let engines = [
            Bands::shaped(rate as f32, ms, wire),
            Bands::shaped(rate as f32, ms, |_| 0.0),
            Bands::shaped(rate as f32, ms, |_| 0.0),
            Bands::shaped(rate as f32, ms, |_| 0.0),
        ];
        let half = engines[0].delay();
        // As many pitches as the filter has taps, or the next
        // round number over.
        let n = (2 * half.max(1)).next_power_of_two().max(64);
        let tapped = |on: bool| {
            let mut taps = vec![0.0; half + 1];
            taps[0] = if on { 1.0 } else { 0.0 };
            taps
        };
        Self {
            rate,
            half,
            n,
            engines,
            awake: [true, false, false, false],
            until: [0; 4],
            block: ((rate / 1500.0) as usize).next_power_of_two().max(64),
            tick: 0,
            fft: Staged::new(n),
            re: vec![0.0; n],
            im: vec![0.0; n],
            levels: std::array::from_fn(|_| vec![0.0; n / 2 + 1]),
            taps: [tapped(true), tapped(false), tapped(false), tapped(false)],
            window: (0..=half)
                .map(|i| {
                    let x = i as f64 / half.max(1) as f64;
                    bessel(BETA * (1.0 - x * x).max(0.0).sqrt()) / bessel(BETA)
                })
                .collect(),
            job: Job::Idle,
            stale: false,
            doing: [EqBand::default(); MOST_EQ_BANDS],
            count: 0,
            sided: false,
            crossed: false,
        }
    }

    pub(super) fn latency(&self) -> usize {
        self.half
    }

    pub(super) fn reset(&mut self) {
        self.engines.iter_mut().for_each(Bands::reset);
    }

    #[cfg(test)]
    pub(super) fn running(&self) -> usize {
        self.awake.iter().filter(|awake| **awake).count()
    }

    pub(super) fn idle(&self) -> bool {
        self.job == Job::Idle
    }

    // Whether a band is done here, as a level, or left to run as a
    // filter after: one that follows the level has to be a filter,
    // and one that only turns phase has no level to give.
    pub(super) fn takes(band: &EqBand) -> bool {
        band.on && !swings(band) && band.shape != Shape::AllPass
    }

    // Starts on filters for these bands, in their order.
    pub(super) fn begin(&mut self, bands: impl Iterator<Item = EqBand>) {
        self.count = 0;
        (self.sided, self.crossed) = (false, false);
        for band in bands.filter(Self::takes).take(MOST_EQ_BANDS) {
            self.doing[self.count] = band.held(self.rate);
            self.count += 1;
            self.sided |= matches!(band.place, Place::Left | Place::Right);
            self.crossed |= matches!(band.place, Place::Mid | Place::Side);
        }
        // A filter that has been stopped is started from nothing
        // before it is wanted, so that what it held from long ago
        // is not heard.
        for (which, wanted) in [(1, self.crossed), (2, self.sided), (3, self.sided)] {
            if wanted && !self.awake[which] {
                self.engines[which].reset();
                self.awake[which] = true;
            }
            if wanted {
                self.until[which] = 0;
            }
        }
        (self.stale, self.job) = (false, Job::Levels(0));
    }

    // What the bands being done come to at one pitch.
    fn level_at(&self, hz: f64) -> [f64; 4] {
        let mut m = [1.0, 0.0, 0.0, 1.0];
        for band in &self.doing[..self.count] {
            let g = analog_power(band, hz).max(0.0).sqrt();
            m = match band.place {
                Place::Stereo => m.map(|v| v * g),
                Place::Left => [m[0] * g, m[1] * g, m[2], m[3]],
                Place::Right => [m[0], m[1], m[2] * g, m[3] * g],
                Place::Mid | Place::Side => {
                    // The middle is half the sum and the sides half
                    // the difference: a gain on one of them is this
                    // much of each side kept and this much crossed.
                    let (keep, cross) = match band.place {
                        Place::Mid => (0.5 * (g + 1.0), 0.5 * (g - 1.0)),
                        _ => (0.5 * (1.0 + g), 0.5 * (1.0 - g)),
                    };
                    [
                        keep * m[0] + cross * m[2],
                        keep * m[1] + cross * m[3],
                        cross * m[0] + keep * m[2],
                        cross * m[1] + keep * m[3],
                    ]
                }
            };
        }
        m
    }

    // A little more of the work, if there is any: `most` is how
    // many times the usual sample's worth.
    fn work(&mut self, most: usize) {
        match self.job {
            Job::Idle => {}
            Job::Levels(from) => {
                let bins = self.n / 2 + 1;
                let each = (most.saturating_mul(BAND_PITCHES) / self.count.max(1)).max(1);
                let to = from.saturating_add(each).min(bins);
                for bin in from..to {
                    let m = self.level_at(bin as f64 * self.rate / self.n as f64);
                    (0..4).for_each(|k| self.levels[k][bin] = m[k]);
                }
                self.job = match to == bins {
                    true => Job::Lay(0, 0),
                    false => Job::Levels(to),
                };
            }
            Job::Lay(which, from) => {
                // With nothing on the middle or sides alone nothing
                // crosses, and with nothing on one side alone the
                // right has nothing over the left: those are nothing
                // and are not worked out.
                let nothing = match which {
                    0 => false,
                    1 => !self.crossed,
                    _ => !self.sided,
                };
                if nothing {
                    self.job = Job::Take(which, 0);
                    return;
                }
                // The same either side of nothing, so what comes
                // back is a filter the same both ways.
                let to = from
                    .saturating_add(most.saturating_mul(MOVES))
                    .min(self.n / 2 + 1);
                for i in from..to {
                    // Left to left; right to left; left to right
                    // over that; right to right over the first.
                    let level = match which {
                        0 => self.levels[0][i],
                        1 => self.levels[1][i],
                        2 => self.levels[2][i] - self.levels[1][i],
                        _ => self.levels[3][i] - self.levels[0][i],
                    };
                    self.re[i] = level;
                    self.re[(self.n - i) % self.n] = level;
                    self.im[i] = 0.0;
                    self.im[(self.n - i) % self.n] = 0.0;
                }
                if to == self.n / 2 + 1 {
                    self.fft.begin();
                    self.job = Job::Turn(which);
                } else {
                    self.job = Job::Lay(which, to);
                }
            }
            Job::Turn(which) => {
                if self
                    .fft
                    .work(&mut self.re, &mut self.im, most.saturating_mul(STEPS))
                {
                    self.job = Job::Take(which, 0);
                }
            }
            Job::Take(which, from) => {
                let to = from
                    .saturating_add(most.saturating_mul(MOVES))
                    .min(self.half + 1);
                let scale = 1.0 / self.n as f64;
                for i in from..to {
                    self.taps[which][i] = match which {
                        1 if !self.crossed => 0.0,
                        2 | 3 if !self.sided => 0.0,
                        _ => self.re[i] * scale * self.window[i],
                    };
                }
                self.job = match (to == self.half + 1, which) {
                    (false, _) => Job::Take(which, to),
                    (true, 3) => Job::Give(0, 0),
                    (true, _) => Job::Lay(which + 1, 0),
                };
            }
            Job::Give(which, from) => {
                let nothing = match which {
                    0 => false,
                    1 => !self.crossed,
                    _ => !self.sided,
                };
                let next = match which {
                    3 => Job::Idle,
                    _ => Job::Give(which + 1, 0),
                };
                if !self.awake[which] {
                    self.job = next;
                    return;
                }
                if from == 0 && !self.engines[which].reshape_open() {
                    // Still crossing to the last: asked again.
                    return;
                }
                let to = from
                    .saturating_add(most.saturating_mul(MOVES))
                    .min(self.half + 1);
                self.engines[which].reshape_fill(from, &self.taps[which][from..to]);
                if to <= self.half {
                    self.job = Job::Give(which, to);
                    return;
                }
                self.engines[which].reshape_close();
                // One given nothing runs on until what it had has
                // been crossed from and has rung out.
                if nothing && self.until[which] == 0 {
                    self.until[which] = 2 * self.half + self.rate as usize / 10 + 4 * self.block;
                }
                self.job = next;
            }
        }
    }

    // Does all of the work there is, now, and puts the filters in
    // use whole: for before the sound starts.
    pub(super) fn settle(&mut self) {
        while self.job != Job::Idle && !matches!(self.job, Job::Give(..)) {
            self.work(usize::MAX);
        }
        self.job = Job::Idle;
        for (engine, taps) in self.engines.iter_mut().zip(&self.taps) {
            engine.shape_now(|n| taps[n]);
        }
        self.awake = [true, self.crossed, self.sided, self.sided];
        self.until = [0; 4];
    }

    /// One sample in, one out, `latency()` late.
    #[inline]
    pub(super) fn next(&mut self, left: f32, right: f32) -> (f32, f32) {
        self.work(1);
        self.tick += 1;
        if self.tick >= self.block {
            self.tick = 0;
            self.engines.iter_mut().for_each(Bands::shape_on);
        }
        for which in 1..4 {
            if self.until[which] > 0 {
                self.until[which] -= 1;
                self.awake[which] = self.until[which] > 0;
            }
        }
        let [own, other, across, more] = &mut self.engines;
        let (mut l, mut r) = (own.next(0, 0.0, left), own.next(1, 0.0, right));
        if self.awake[1] {
            l += other.next(0, 0.0, right);
            r += other.next(1, 0.0, left);
        }
        if self.awake[2] {
            r += across.next(0, 0.0, left);
        }
        if self.awake[3] {
            r += more.next(0, 0.0, right);
        }
        (l, r)
    }

    // Something else made as late as the sound is: a key.
    #[inline]
    pub(super) fn wait(&mut self, slot: usize, x: f32) -> f32 {
        self.engines[0].wait(slot, x)
    }

    // What the four numbers are at `hz`, from the filters as last
    // worked out.
    fn at(&self, hz: f64) -> [f64; 4] {
        let turn = 2.0 * PI * hz / self.rate;
        let kept: [f64; 4] = std::array::from_fn(|k| {
            let taps = &self.taps[k];
            taps[0]
                + 2.0
                    * taps[1..]
                        .iter()
                        .enumerate()
                        .map(|(i, t)| t * (turn * (i + 1) as f64).cos())
                        .sum::<f64>()
        });
        [kept[0], kept[1], kept[1] + kept[2], kept[0] + kept[3]]
    }

    // What they do to one part of the sound at `hz`, as a ratio:
    // the middle is both sides alike going in, the sides both sides
    // opposite, and a side is that side alone.
    pub(super) fn response(&self, hz: f64, part: Place) -> f64 {
        let [a, b, c, d] = self.at(hz);
        match part {
            Place::Stereo | Place::Left => a,
            Place::Right => d,
            Place::Mid => 0.5 * (a + b + c + d),
            Place::Side => 0.5 * (a - b - c + d),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_transform_done_in_steps_is_the_transform() {
        // Against the sum written out, for a size small enough to
        // write out: a few steps at a time, and all at once.
        let n = 64;
        let input: Vec<f64> = (0..n).map(|i| ((i * 37 % 11) as f64 - 5.0) / 5.0).collect();
        for most in [1, 7, usize::MAX] {
            let (mut re, mut im) = (input.clone(), vec![0.0; n]);
            let mut fft = Staged::new(n);
            fft.begin();
            while !fft.work(&mut re, &mut im, most) {}
            for k in 0..n {
                let (mut wr, mut wi) = (0.0, 0.0);
                for (i, x) in input.iter().enumerate() {
                    let turn = -2.0 * PI * (k * i) as f64 / n as f64;
                    wr += x * turn.cos();
                    wi += x * turn.sin();
                }
                assert!(
                    (re[k] - wr).abs() < 1e-9 && (im[k] - wi).abs() < 1e-9,
                    "{k}"
                );
            }
        }
    }
}
