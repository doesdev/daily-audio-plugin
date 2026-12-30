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
//!
//! A band that follows the level cannot be a level in a long filter,
//! since its level moves. But what it adds as it moves can be: the
//! difference between everything with the band at the end of its
//! range and everything with it as set is one more long filter, and
//! the sound through that, turned up and down as the band's gain
//! moves, is the band moving, in linear phase and no later than the
//! rest. Another, for the band a little short of half way there, has it
//! nearer still in between, for who can wait for it. A few such filters
//! are kept for the bands that want them.
//! And since the sound is late already, such a band can be let hear
//! it early and move before it arrives, which no filter that is
//! not late can do.

use super::{BETWEEN, EqBand, MOST_EQ_BANDS, Place, Shape, Swing, analog_power, swings};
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
    // Laying one of the filters out for its transform, from this
    // pitch on; the transform; and taking the filter from it, from
    // this tap on.
    Lay(usize, usize),
    Turn(usize),
    Take(usize, usize),
    // Handing one of the filters to its engine, from this tap on.
    Give(usize, usize),
}

// The long filters kept for a band that follows the level: which band
// has them, the band as they are being made for, and the band's
// listening.
#[derive(Clone)]
struct Slot {
    index: Option<usize>,
    band: EqBand,
    swing: Swing,
}

#[derive(Clone)]
pub(super) struct Linear {
    rate: f64,
    half: usize,
    n: usize,
    // Four long filters, then `EACH` for each slot: what its band adds at
    // the end of its range, and `BETWEEN` of the way there. What the bands
    // come to at each pitch is four numbers: left to left, right to
    // left, left to right and right to right. Most of the time the
    // two sides are alike and nothing crosses, so they are kept as:
    // what both sides have of themselves; what each has of the
    // other; and what the right has over the left of each. Then the
    // first runs both sides and is all there is, the second runs
    // only if a band is on the middle or sides, and the last two
    // only if one is on the left or right alone.
    engines: Vec<Bands>,
    // Which of them are running, and how many samples one that is
    // now nothing still has to run before it can stop.
    awake: Vec<bool>,
    until: Vec<usize>,
    // How often the engines are told to carry on, and the count.
    block: usize,
    tick: usize,
    fft: Staged,
    re: Vec<f64>,
    im: Vec<f64>,
    // What each of the four is at each pitch, from nothing to half
    // the rate.
    levels: [Vec<f64>; 4],
    // The filters as last worked out, from the middle out.
    taps: Vec<Vec<f64>>,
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
    slots: Vec<Slot>,
    // The sound and the key as they came in, kept as long as the
    // sound is late: a band listens to them as late as the sound
    // comes out, or a little earlier.
    ring: Vec<[f32; 4]>,
    ring_at: usize,
}

// How many long filters a band that follows the level has: what it adds
// at the end of its range, and `BETWEEN` of the way there.
const EACH: usize = 2;

// Puts every slot's filters past its first where that one is.
fn pair(slotted: &mut [Bands]) {
    for engines in slotted.chunks_exact_mut(EACH) {
        let (first, more) = engines.split_first_mut().expect("one");
        more.iter_mut().for_each(|engine| engine.reset_with(first));
    }
}

impl std::fmt::Debug for Linear {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Linear({} samples late)", self.half)
    }
}

impl Linear {
    // Allocates: everything it will ever want, with `EACH` long filters
    // more for each of `slots` bands that follow the level.
    pub(super) fn new(rate: f64, ms: u32, slots: usize) -> Self {
        let count = 4 + slots * EACH;
        let wire = |n: usize| if n == 0 { 1.0 } else { 0.0 };
        let mut engines = vec![Bands::shaped(rate as f32, ms, wire)];
        // The second of a slot's two is given the same sound as the first,
        // so it goes by that one's transforms.
        engines.extend((1..count).map(|n| match n >= 4 && (n - 4) % EACH > 0 {
            true => Bands::shaped_beside(rate as f32, ms, |_| 0.0),
            false => Bands::shaped(rate as f32, ms, |_| 0.0),
        }));
        let (four, slotted) = engines.split_at_mut(4);
        let alone = four.iter_mut().chain(slotted.iter_mut().step_by(EACH));
        for (n, engine) in alone.enumerate() {
            engine.stagger(n);
        }
        pair(slotted);
        let half = engines[0].delay();
        // As many pitches as the filter has taps, or the next
        // round number over.
        let n = (2 * half.max(1)).next_power_of_two().max(64);
        let mut taps = vec![vec![0.0; half + 1]; count];
        taps[0][0] = 1.0;
        let mut awake = vec![false; count];
        awake[0] = true;
        Self {
            rate,
            half,
            n,
            engines,
            awake,
            until: vec![0; count],
            block: ((rate / 1500.0) as usize).next_power_of_two().max(64),
            tick: 0,
            fft: Staged::new(n),
            re: vec![0.0; n],
            im: vec![0.0; n],
            levels: std::array::from_fn(|_| vec![0.0; n / 2 + 1]),
            taps,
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
            slots: vec![
                Slot {
                    index: None,
                    band: EqBand::default(),
                    swing: Swing::new(),
                };
                slots
            ],
            ring: vec![[0.0; 4]; half + 1],
            ring_at: 0,
        }
    }

    pub(super) fn latency(&self) -> usize {
        self.half
    }

    pub(super) fn reset(&mut self) {
        self.engines.iter_mut().for_each(Bands::reset);
        pair(&mut self.engines[4..]);
        self.ring.iter_mut().for_each(|kept| *kept = [0.0; 4]);
        for slot in &mut self.slots {
            slot.swing.forget();
        }
    }

    // Holds a slot's band at `depth` of its range, and says whether
    // band `index` has a slot: for tests.
    #[cfg(test)]
    pub(super) fn pin(&mut self, index: usize, depth: f64) -> bool {
        match self.slot_of(index) {
            Some(slot) => {
                self.slots[slot].swing.pin(depth);
                true
            }
            None => false,
        }
    }

    #[cfg(test)]
    pub(super) fn running(&self) -> usize {
        self.awake.iter().filter(|awake| **awake).count()
    }

    pub(super) fn idle(&self) -> bool {
        self.job == Job::Idle
    }

    // The long filters of slot `slot`.
    fn of_slot(slot: usize) -> std::ops::Range<usize> {
        4 + slot * EACH..4 + (slot + 1) * EACH
    }

    // Starts from nothing a filter that had been stopped, as far from
    // the others in its sums as it was made, and with a slot's first any
    // other the slot has.
    fn start(&mut self, which: usize) {
        let (first, rest) = self.engines.split_first_mut().expect("four");
        rest[which - 1].reset_beside(first);
        self.awake[which] = true;
        if which >= 4 {
            let with = which - 1..which - 1 + EACH;
            pair(&mut rest[with.clone()]);
            self.awake[with.start + 1..with.end + 1].fill(true);
        }
    }

    // The slot band `index` has, if it has one.
    fn slot_of(&self, index: usize) -> Option<usize> {
        self.slots.iter().position(|slot| slot.index == Some(index))
    }

    // Whether band `index` is done here, as a level, or left to run
    // as a filter after. One that only turns phase has no level to
    // give, and one that follows the level is done here only if it
    // has a slot.
    pub(super) fn takes(&self, index: usize, band: &EqBand) -> bool {
        band.on && band.shape != Shape::AllPass && (!swings(band) || self.slot_of(index).is_some())
    }

    // Gives the slots to the bands that follow the level, may be
    // linear (`EqDynamic::linear`) and can be done here, lowest first; a band that has one keeps it. A band
    // on both sides can be if no band at all is on a part alone,
    // since what it adds is then one filter for both sides; one on
    // the middle or the sides can be if none is on the left or
    // right alone. The rest run as filters after.
    pub(super) fn assign(&mut self, bands: impl Iterator<Item = (usize, EqBand)> + Clone) {
        let on = || {
            bands
                .clone()
                .filter(|(_, b)| b.on && b.shape != Shape::AllPass)
        };
        let sided = on().any(|(_, b)| matches!(b.place, Place::Left | Place::Right));
        let crossed = on().any(|(_, b)| matches!(b.place, Place::Mid | Place::Side));
        let can = |band: &EqBand| {
            swings(band)
                && band.dynamic.is_some_and(|dynamic| dynamic.linear)
                && !sided
                && match band.place {
                    Place::Stereo => !crossed,
                    _ => true,
                }
        };
        for slot in &mut self.slots {
            let kept = slot
                .index
                .and_then(|index| on().find(|(i, band)| *i == index && can(band)));
            match kept {
                Some((_, band)) => slot.swing.tune(&band, self.rate),
                None => slot.index = None,
            }
        }
        for (index, band) in on().filter(|(_, band)| can(band)) {
            if self.slot_of(index).is_some() {
                continue;
            }
            let Some(free) = self.slots.iter().position(|slot| slot.index.is_none()) else {
                break;
            };
            let slot = &mut self.slots[free];
            slot.index = Some(index);
            slot.swing.forget();
            slot.swing.tune(&band, self.rate);
            // An engine that had stopped starts from nothing.
            let theirs = Self::of_slot(free);
            if !self.awake[theirs.start] {
                self.start(theirs.start);
            }
            self.until[theirs].fill(0);
        }
    }

    // How far band `index`'s gain has moved, in dB, if it is done
    // here.
    pub(super) fn moved_db(&self, index: usize) -> Option<f32> {
        self.slot_of(index).map(|slot| {
            let swing = &self.slots[slot].swing;
            (swing.depth() * swing.range()) as f32
        })
    }

    // How loud what band `index` listens to is, if it is done here.
    pub(super) fn heard_db(&self, index: usize) -> Option<Option<f32>> {
        self.slot_of(index)
            .map(|slot| self.slots[slot].swing.heard())
    }

    // Starts on filters for these bands, in their order.
    pub(super) fn begin(&mut self, bands: impl Iterator<Item = (usize, EqBand)>) {
        self.count = 0;
        (self.sided, self.crossed) = (false, false);
        for (index, band) in bands {
            if !self.takes(index, &band) || self.count == MOST_EQ_BANDS {
                continue;
            }
            if let Some(slot) = self.slot_of(index) {
                self.slots[slot].band = band.held(self.rate);
            }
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
                self.start(which);
            }
            if wanted {
                self.until[which] = 0;
            }
        }
        (self.stale, self.job) = (false, Job::Levels(0));
    }

    // Whether one of the filters is nothing just now: with nothing
    // on the middle or sides alone nothing crosses, with nothing on
    // one side alone the right has nothing over the left, and a
    // slot no band has adds nothing.
    fn nothing(&self, which: usize) -> bool {
        match which {
            0 => false,
            1 => !self.crossed,
            2 | 3 => !self.sided,
            _ => self.slots[(which - 4) / EACH].index.is_none(),
        }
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

    // What a slot's filter `which` is at pitch `bin`: everything on the
    // band's part, times what the band moved as far as the filter is for
    // is over the band as set, less one.
    fn slot_level(&self, which: usize, bin: usize) -> f64 {
        let band = &self.slots[(which - 4) / EACH].band;
        let hz = bin as f64 * self.rate / self.n as f64;
        let part = [1.0, BETWEEN as f32][(which - 4) % EACH];
        let range = part * band.dynamic.map_or(0.0, |d| d.range_db);
        let moved = EqBand {
            gain_db: band.gain_db + range,
            ..*band
        }
        .held(self.rate);
        let set = analog_power(band, hz).max(1e-30);
        let over = (analog_power(&moved, hz).max(0.0) / set).sqrt() - 1.0;
        let part = match band.place {
            Place::Mid => self.levels[0][bin] + self.levels[1][bin],
            Place::Side => self.levels[0][bin] - self.levels[1][bin],
            _ => self.levels[0][bin],
        };
        part * over
    }

    // A little more of the work, if there is any: `most` is how
    // many times the usual sample's worth.
    fn work(&mut self, most: usize) {
        let last = self.engines.len() - 1;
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
                // Those that are nothing are not worked out.
                if self.nothing(which) {
                    self.job = Job::Take(which, 0);
                    return;
                }
                // A slot's levels are worked out as they are laid,
                // two bands' worth a pitch; the four's are there.
                let each = match which < 4 {
                    true => most.saturating_mul(MOVES),
                    false => most.saturating_mul(BAND_PITCHES / 2),
                };
                let to = from.saturating_add(each).min(self.n / 2 + 1);
                for i in from..to {
                    // Left to left; right to left; left to right
                    // over that; right to right over the first.
                    let level = match which {
                        0 => self.levels[0][i],
                        1 => self.levels[1][i],
                        2 => self.levels[2][i] - self.levels[1][i],
                        3 => self.levels[3][i] - self.levels[0][i],
                        _ => self.slot_level(which, i),
                    };
                    // The same either side of nothing, so what
                    // comes back is a filter the same both ways.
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
                let nothing = self.nothing(which);
                for i in from..to {
                    self.taps[which][i] = match nothing {
                        true => 0.0,
                        false => self.re[i] * scale * self.window[i],
                    };
                }
                self.job = match (to == self.half + 1, which == last) {
                    (false, _) => Job::Take(which, to),
                    (true, true) => Job::Give(0, 0),
                    (true, false) => Job::Lay(which + 1, 0),
                };
            }
            Job::Give(which, from) => {
                let next = match which == last {
                    true => Job::Idle,
                    false => Job::Give(which + 1, 0),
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
                if self.nothing(which) && self.until[which] == 0 {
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
        for (which, (engine, taps)) in self.engines.iter_mut().zip(&self.taps).enumerate() {
            engine.shape_now(|n| taps[n]);
            self.until[which] = 0;
        }
        for which in 0..self.awake.len() {
            self.awake[which] = !self.nothing(which);
        }
    }

    /// One sample in, one out, `latency()` late. `key` is what a
    /// keyed band listens to, and `whole` how loud the whole sound
    /// and the whole key are, in dB. With the sound comes what
    /// went in, both sides and then the key's, as late as the sound:
    /// for the bands that run as filters after, and to say how loud
    /// the whole was before any band had turned it.
    #[inline]
    pub(super) fn next(
        &mut self,
        (left, right): (f32, f32),
        key: (f32, f32),
        whole: [f64; 2],
    ) -> ((f32, f32), [f32; 4]) {
        self.work(1);
        self.tick += 1;
        if self.tick >= self.block {
            self.tick = 0;
            for (engine, awake) in self.engines.iter_mut().zip(&self.awake) {
                if *awake {
                    engine.shape_on();
                }
            }
        }
        for which in 1..self.until.len() {
            if self.until[which] > 0 {
                self.until[which] -= 1;
                self.awake[which] = self.until[which] > 0;
            }
        }
        let room = self.ring.len();
        self.ring[self.ring_at] = [left, right, key.0, key.1];
        let (four, slotted) = self.engines.split_at_mut(4);
        let (own, rest) = four.split_first_mut().expect("four");
        let (mut l, mut r) = (own.next(0, 0.0, left), own.next(1, 0.0, right));
        if self.awake[1] {
            l += rest[0].next(0, 0.0, right);
            r += rest[0].next(1, 0.0, left);
        }
        if self.awake[2] {
            r += rest[1].next(0, 0.0, left);
        }
        if self.awake[3] {
            r += rest[2].next(0, 0.0, right);
        }
        let (mid, side) = (0.5 * (left + right), 0.5 * (left - right));
        let theirs = slotted.chunks_exact_mut(EACH);
        for (n, (slot, engines)) in self.slots.iter_mut().zip(theirs).enumerate() {
            if !self.awake[4 + n * EACH] {
                continue;
            }
            // Listening first: as late as the sound comes out, less
            // however far ahead the band is told to hear.
            if slot.index.is_some() {
                let back = self.half.saturating_sub(slot.swing.ahead(self.rate));
                let [hl, hr, kl, kr] = self.ring[(self.ring_at + room - back) % room];
                let keyed = slot.swing.keyed();
                let heard = match keyed {
                    true => (kl as f64, kr as f64),
                    false => (hl as f64, hr as f64),
                };
                slot.swing
                    .listen(slot.band.place, heard, whole[keyed as usize]);
            }
            let by = slot.swing.shares().map(|by| by as f32);
            let mut added = |side: usize, x: f32| -> f32 {
                let (first, more) = engines.split_first_mut().expect("one");
                let own = by[0] * first.next(side, 0.0, x);
                let more = more.iter_mut().zip(&by[1..]);
                more.fold(own, |sum, (engine, by)| {
                    sum + by * engine.next_beside(first, side)
                })
            };
            match slot.band.place {
                Place::Mid => {
                    let add = added(0, mid);
                    (l, r) = (l + add, r + add);
                }
                Place::Side => {
                    let add = added(0, side);
                    (l, r) = (l + add, r - add);
                }
                _ => {
                    l += added(0, left);
                    r += added(1, right);
                }
            }
        }
        let late = self.ring[(self.ring_at + room - self.half) % room];
        self.ring_at = (self.ring_at + 1) % room;
        ((l, r), late)
    }

    // What the four numbers are at `hz`, from the filters as last
    // worked out.
    fn at(&self, hz: f64) -> [f64; 4] {
        let kept: [f64; 4] = std::array::from_fn(|k| self.filter_at(k, hz));
        [kept[0], kept[1], kept[1] + kept[2], kept[0] + kept[3]]
    }

    // What one of the filters as last worked out is at `hz`.
    fn filter_at(&self, which: usize, hz: f64) -> f64 {
        let turn = 2.0 * PI * hz / self.rate;
        let taps = &self.taps[which];
        taps[0]
            + 2.0
                * taps[1..]
                    .iter()
                    .enumerate()
                    .map(|(i, t)| t * (turn * (i + 1) as f64).cos())
                    .sum::<f64>()
    }

    // What they do to one part of the sound at `hz`, as a ratio:
    // the middle is both sides alike going in, the sides both sides
    // opposite, and a side is that side alone. `moved` counts the
    // bands that follow the level where their gain is now; without
    // it, where they were set.
    pub(super) fn response(&self, hz: f64, part: Place, moved: bool) -> f64 {
        let [a, b, c, d] = self.at(hz);
        let set = match part {
            Place::Stereo | Place::Left => a,
            Place::Right => d,
            Place::Mid => 0.5 * (a + b + c + d),
            Place::Side => 0.5 * (a - b - c + d),
        };
        if !moved {
            return set;
        }
        let slots = self.slots.iter().enumerate().filter(|(_, slot)| {
            slot.index.is_some()
                && match slot.band.place {
                    Place::Mid => matches!(part, Place::Mid),
                    Place::Side => matches!(part, Place::Side),
                    _ => true,
                }
        });
        set + slots
            .flat_map(|(n, slot)| Self::of_slot(n).zip(slot.swing.shares()))
            .map(|(which, by)| by * self.filter_at(which, hz))
            .sum::<f64>()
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
