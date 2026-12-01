//! A mix set band by band (`docs/multiband.md`).
//!
//! A mix is the dry sound plus some of what was changed. So for a mix
//! by band the dry sound is never split: only the difference between
//! wet and dry is, and each band of it is weighed. Since the bands'
//! filters and their weights are all linear, the whole of that is one
//! filter on the difference, however many bands there are:
//!
//! ```text
//! out = dry + G(wet - dry),    G = sum of mix[b] * H[b]
//! ```
//!
//! The bands' filters add up to exactly one by construction, so:
//!
//! - every band at nought gives back the dry sound, sample for sample;
//! - every band at the same mix is the plain mix, and then nothing is
//!   filtered at all and it costs a multiply;
//! - no setting ever lifts the difference above what was set.
//!
//! `G` has no turn of phase, so what it passes of the difference adds
//! to the dry sound exactly as a plain mix would, and for that it has
//! latency: the dry sound is made to wait as long. How much follows
//! the bands (`BandMix::latency_ms`): wide bands high up need a short
//! filter and narrow ones low down a long one. A way with no latency
//! was built and measured and is not here: a filter with the same
//! gain and its phase turned leaves the dry sound in where the mix
//! says it should be gone.
//!
//! The filter's length is fixed when it is made, since a plugin's
//! latency is (`Plugin::settle`). Everything is allocated in `new`. A
//! change of border or mix is worked out by `tend` and crossed to.
//!
//! The sum is done in pieces. The first `block` taps are summed
//! directly, so nothing is added to the latency; the rest are summed a
//! block at a time by transform, each piece of the filter against the
//! block of sound it reaches. That is what makes twenty milliseconds
//! of filter cost a few hundred sums a sample and not thousands.

use crate::{Smooth, dot};

/// The most bands a mix can be cut into.
pub const MOST_BANDS: usize = 6;
/// No band is narrower than this.
pub const NARROWEST_HZ: f32 = 50.0;
/// The lowest a border goes.
pub const LOWEST_HZ: f32 = 25.0;
/// How many signals one `Bands` filters: a left and a right, or a
/// middle and a side.
pub const LANES: usize = 2;
/// How many other things can be made to wait as long (`Bands::wait`).
pub const WAITS: usize = 4;
/// The latencies a mix by band can have, in milliseconds.
pub const LATENCIES_MS: [u32; 4] = [5, 10, 20, 40];

// A filter `ms` long either way finishes a border within this many Hz
// over `ms`: at 20 ms a band 100 Hz wide reaches 98.6% of its mix.
const REACH: f32 = 2000.0;
// The Kaiser window's shape for 80 dB.
const BETA: f64 = 7.857;
// The crossing from one filter to the next: this many blocks.
const STEPS: usize = 32;
// How many pieces of a filter are cut in one go of the working-out.
const CUT_AT_ONCE: usize = 8;

/// What a mix by band is set to.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BandMix {
    /// How many bands: one is the plain mix.
    pub count: usize,
    /// Where each band ends and the next begins, low to high, in Hz.
    /// Only the first `count - 1` are read.
    pub borders: [f32; MOST_BANDS - 1],
    /// Each band's mix, from 0 to 1. Only the first `count` are read.
    pub mixes: [f32; MOST_BANDS],
}

impl BandMix {
    /// One band at `mix`: the plain mix.
    pub fn plain(mix: f32) -> Self {
        Self {
            count: 1,
            borders: [0.0; MOST_BANDS - 1],
            mixes: [mix; MOST_BANDS],
        }
    }

    /// The latency these bands need, in milliseconds: none for one
    /// band, and otherwise the shortest filter that still finishes
    /// the narrowest of them. The lowest band counts as twice as wide
    /// as its border is high, since it reaches as far below nought.
    pub fn latency_ms(&self) -> u32 {
        let kept = self.kept(96_000.0);
        if kept.count < 2 {
            return 0;
        }
        let borders = &kept.borders[..kept.count - 1];
        let narrowest = borders
            .windows(2)
            .map(|pair| pair[1] - pair[0])
            .fold(2.0 * borders[0], f32::min);
        LATENCIES_MS
            .into_iter()
            .find(|ms| REACH / *ms as f32 <= narrowest)
            .unwrap_or(LATENCIES_MS[LATENCIES_MS.len() - 1])
    }

    /// From a plugin's settings, each in its own terms as `at` gives
    /// them: `mix` is which is the plain Mix, in percent, and `first`
    /// which is `kit::band_count`, with the five borders and the six
    /// bands' mixes after it in order. One band is the plain Mix.
    pub fn read(at: impl Fn(usize) -> f32, mix: usize, first: usize) -> Self {
        let count = (at(first).round() as usize).clamp(1, MOST_BANDS);
        match count {
            1 => Self::plain(at(mix) / 100.0),
            _ => Self {
                count,
                borders: std::array::from_fn(|k| at(first + 1 + k)),
                mixes: std::array::from_fn(|k| at(first + MOST_BANDS + k) / 100.0),
            },
        }
    }

    // The same with every band the same mix: nothing to filter.
    fn flat(&self) -> Option<f32> {
        let first = self.mixes[0];
        self.mixes[..self.count.clamp(1, MOST_BANDS)]
            .iter()
            .all(|m| *m == first)
            .then_some(first)
    }

    // The bands' mixes as one, for when there is no filter to tell
    // them apart with.
    fn mean(&self) -> f32 {
        let count = self.count.clamp(1, MOST_BANDS);
        self.mixes[..count].iter().sum::<f32>() / count as f32
    }

    /// Borders in order, no band narrower than it may be, none outside
    /// what the rate can carry; mixes from nought to one. The sheet
    /// keeps to the same (`bandsKept` in the page).
    pub fn kept(mut self, rate: f32) -> Self {
        self.count = self.count.clamp(1, MOST_BANDS);
        let top = (rate * 0.45).min(20_000.0);
        let mut floor = LOWEST_HZ;
        for k in 0..self.count - 1 {
            let room = (self.count - 2 - k) as f32 * NARROWEST_HZ;
            let at = self.borders[k].clamp(floor, (top - room).max(floor));
            self.borders[k] = at;
            floor = at + NARROWEST_HZ;
        }
        self.mixes.iter_mut().for_each(|m| *m = m.clamp(0.0, 1.0));
        self
    }
}

// Where the working-out of a filter has got to. It is done a little
// each block, so no block pays for the whole of it.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Job {
    Idle,
    // The low-pass of this border is next to be added.
    Border(usize),
    // The filter is whole; this piece of it is next to be cut.
    Cut(usize),
}

// A transform of one size, its turns worked out once.
struct Fft {
    size: usize,
    turns: Vec<(f32, f32)>,
}

impl Fft {
    fn new(size: usize) -> Self {
        let turns = (0..size / 2)
            .map(|k| (std::f64::consts::TAU * k as f64 / size as f64).sin_cos())
            .map(|(sin, cos)| (cos as f32, sin as f32))
            .collect();
        Self { size, turns }
    }

    // In place, unscaled; `back` is the way home.
    fn run(&self, re: &mut [f32], im: &mut [f32], back: bool) {
        let size = self.size;
        let bits = size.trailing_zeros();
        for i in 0..size {
            let j = i.reverse_bits() >> (usize::BITS - bits);
            if j > i {
                re.swap(i, j);
                im.swap(i, j);
            }
        }
        let sign = if back { 1.0 } else { -1.0 };
        let mut width = 2;
        while width <= size {
            let stride = size / width;
            for start in (0..size).step_by(width) {
                for k in 0..width / 2 {
                    let (cos, sin) = self.turns[k * stride];
                    let sin = sin * sign;
                    let (a, b) = (start + k, start + k + width / 2);
                    let (x, y) = (re[b] * cos - im[b] * sin, re[b] * sin + im[b] * cos);
                    (re[b], im[b]) = (re[a] - x, im[a] - y);
                    (re[a], im[a]) = (re[a] + x, im[a] + y);
                }
            }
            width *= 2;
        }
    }
}

// A filter, cut up for the sum in pieces: its first `block` taps as
// they are, newest sample's tap last, and each later piece as its
// transform, the lower half and the middle of it.
struct Taps {
    head: Vec<f32>,
    re: Vec<f32>,
    im: Vec<f32>,
}

impl Taps {
    fn new(block: usize, pieces: usize) -> Self {
        Self {
            head: vec![0.0; block],
            re: vec![0.0; pieces * (block + 1)],
            im: vec![0.0; pieces * (block + 1)],
        }
    }
}

// One signal's memory.
struct Lane {
    // The dry sound and the difference, to be read as late as the
    // filter is.
    dry: Vec<f32>,
    old: Vec<f32>,
    at: usize,
    // The latest `block` of the difference, kept twice over so they
    // are side by side for the head's sum.
    near: Vec<f32>,
    near_at: usize,
    // The block before and the block being filled, for the transform.
    blocks: Vec<f32>,
    fill: usize,
    // The transforms of the latest blocks, newest at `seen_at`.
    seen_re: Vec<f32>,
    seen_im: Vec<f32>,
    seen_at: usize,
    // What the pieces past the head add to each sample of this block.
    tail: Vec<f32>,
}

pub struct Bands {
    rate: f32,
    // The latency, in samples: half the filter's length. Nought is no
    // filter at all, only the plain mix.
    half: usize,
    // The head's length and the pieces' size, and how many pieces.
    block: usize,
    pieces: usize,
    fft: Fft,
    window: Vec<f64>,
    // Where a filter is worked out, oldest tap first, and a border's
    // low-pass on its way there.
    work: Vec<f64>,
    low: Vec<f64>,
    // The filter in use and the one being crossed to.
    now: Taps,
    next: Taps,
    steps_left: usize,
    // What `now` (or, while crossing, `next`) was made for, and what
    // is being worked out.
    made: BandMix,
    job: Job,
    doing: BandMix,
    // The mix when nothing needs filtering, eased so a moving Mix
    // does not step; `leaving` is set when the next block is to be
    // filtered.
    flat: Option<f32>,
    leaving: bool,
    ease: Smooth,
    level: f32,
    re: Vec<f32>,
    im: Vec<f32>,
    lanes: [Lane; LANES],
    // What is not mixed and must wait as long as what is.
    waits: [Vec<f32>; WAITS],
    wait_at: [usize; WAITS],
}

impl Bands {
    /// A mix by band with `ms` of latency: one of `LATENCIES_MS`, or
    /// nought for the plain mix alone, which is what one band needs.
    /// Allocates.
    pub fn new(rate: f32, ms: u32) -> Self {
        let half = (ms as f32 * 0.001 * rate).round() as usize;
        let block = ((rate / 750.0) as usize).next_power_of_two().max(16);
        let len = 2 * half + 1;
        let pieces = len.saturating_sub(block).div_ceil(block).max(1);
        let window = (0..len)
            .map(|n| {
                let x = n as f64 / half.max(1) as f64 - 1.0;
                bessel(BETA * (1.0 - x * x).max(0.0).sqrt()) / bessel(BETA)
            })
            .collect();
        let lane = || Lane {
            dry: vec![0.0; half.max(1)],
            old: vec![0.0; half.max(1)],
            at: 0,
            near: vec![0.0; 2 * block],
            near_at: 0,
            blocks: vec![0.0; 2 * block],
            fill: 0,
            seen_re: vec![0.0; pieces * (block + 1)],
            seen_im: vec![0.0; pieces * (block + 1)],
            seen_at: 0,
            tail: vec![0.0; block],
        };
        let plain = BandMix::plain(1.0);
        Self {
            rate,
            half,
            block,
            pieces,
            fft: Fft::new(2 * block),
            window,
            work: vec![0.0; len],
            low: vec![0.0; len],
            now: Taps::new(block, pieces),
            next: Taps::new(block, pieces),
            steps_left: 0,
            made: plain,
            job: Job::Idle,
            doing: plain,
            flat: Some(1.0),
            leaving: false,
            ease: Smooth::new(1.0, 20.0, rate),
            level: 1.0,
            re: vec![0.0; 2 * block],
            im: vec![0.0; 2 * block],
            lanes: [lane(), lane()],
            waits: std::array::from_fn(|_| vec![0.0; half.max(1)]),
            wait_at: [0; WAITS],
        }
    }

    /// The same engine with a filter of the caller's own in place of
    /// bands: `out = dry + G(wet - dry)`, where `G` is the filter whose
    /// tap `n` samples either side of its middle is `tap(n)`. For a
    /// filter with no turn of phase that is too long to sum directly,
    /// which is what this sums cheaply. `tend` is not for it;
    /// `reshape` gives it another filter. Allocates.
    pub fn shaped(rate: f32, ms: u32, tap: impl Fn(usize) -> f64) -> Self {
        let mut bands = Self::new(rate, ms);
        // Never the plain mix: two bands that are not alike stand for
        // "a filter is in use".
        let mut stand_in = BandMix::plain(1.0);
        stand_in.count = 2;
        stand_in.mixes[1] = 0.0;
        bands.made = stand_in;
        bands.flat = None;
        bands.fill_work(tap);
        cut_head(&bands.work, &mut bands.now);
        for piece in 0..bands.pieces {
            cut_piece(
                &bands.work,
                &mut bands.now,
                piece,
                &bands.fft,
                &mut bands.re,
                &mut bands.im,
            );
        }
        bands
    }

    /// Another filter for one made by `shaped`, crossed to over the
    /// next blocks. Passed over while the last is still being crossed
    /// to: ask again. Never allocates.
    pub fn reshape(&mut self, tap: impl Fn(usize) -> f64) -> bool {
        if self.job != Job::Idle || self.steps_left > 0 {
            return false;
        }
        self.fill_work(tap);
        self.doing = self.made;
        self.job = Job::Cut(0);
        true
    }

    /// Carries on with a filter `reshape` began. Once a block.
    pub fn shape_on(&mut self) {
        if self.job != Job::Idle {
            self.work_on();
        }
    }

    fn fill_work(&mut self, tap: impl Fn(usize) -> f64) {
        let half = self.half;
        for n in 0..=half {
            let value = tap(half - n);
            self.work[n] = value;
            self.work[2 * half - n] = value;
        }
    }

    /// The latency, in samples, always: the plugin tells its host this
    /// and makes whatever else it has wait as long.
    pub fn delay(&self) -> usize {
        self.half
    }

    /// Forgets the sound, not the settings.
    pub fn reset(&mut self) {
        for lane in &mut self.lanes {
            for kept in [
                &mut lane.dry,
                &mut lane.old,
                &mut lane.near,
                &mut lane.blocks,
                &mut lane.seen_re,
                &mut lane.seen_im,
                &mut lane.tail,
            ] {
                kept.fill(0.0);
            }
            lane.fill = 0;
        }
        self.waits.iter_mut().for_each(|wait| wait.fill(0.0));
    }

    /// Whatever else the plugin has that is not mixed here, made to
    /// wait as long as what is: the half it leaves alone, or what the
    /// level going out is matched to. Each such thing has its own
    /// `slot`, under `WAITS`.
    #[inline]
    pub fn wait(&mut self, slot: usize, x: f32) -> f32 {
        if self.half == 0 {
            return x;
        }
        let at = self.wait_at[slot];
        self.wait_at[slot] = (at + 1) % self.half;
        std::mem::replace(&mut self.waits[slot][at], x)
    }

    /// Sets it at once, with nothing crossed or eased: for `prepare`,
    /// and for a test that wants the filter and not the way to it.
    pub fn start(&mut self, to: BandMix) {
        let to = to.kept(self.rate);
        self.steps_left = 0;
        self.leaving = false;
        self.flat = self.flat_for(&to);
        let level = self.flat.unwrap_or(0.0);
        self.ease.snap(level);
        self.level = level;
        if self.half > 0 {
            self.begin(to);
            while self.job != Job::Idle {
                self.work_on();
            }
            std::mem::swap(&mut self.now, &mut self.next);
            self.steps_left = 0;
            self.leaving = false;
            self.flat = to.flat();
        }
        self.made = to;
        // What the pieces add to the block being filled was worked
        // out for the filter before: none is known for this one yet.
        self.lanes.iter_mut().for_each(|lane| lane.tail.fill(0.0));
    }

    /// Once a block, with what is asked for: notices a change and
    /// works out the filter for it, a little each block, then begins
    /// the crossing. One change is crossed to before the next is
    /// looked at, so a border being dragged is followed about twenty
    /// times a second. Never allocates.
    pub fn tend(&mut self, to: BandMix) {
        if self.job != Job::Idle {
            return self.work_on();
        }
        let to = to.kept(self.rate);
        if to == self.made || self.steps_left > 0 || self.leaving {
            return;
        }
        match (self.flat, self.flat_for(&to)) {
            // From one plain mix to another there is nothing to work
            // out: the easing does it.
            (Some(_), Some(mix)) => {
                self.flat = Some(mix);
                self.made = to;
            }
            _ => self.begin(to),
        }
    }

    fn begin(&mut self, to: BandMix) {
        self.doing = to;
        self.work.fill(0.0);
        self.work[self.half] = to.mixes[to.count - 1] as f64;
        self.job = Job::Border(0);
    }

    // One go at the filter being worked out: a border's low-pass, or
    // a few pieces cut, and at the last the crossing is begun.
    fn work_on(&mut self) {
        let to = self.doing;
        match self.job {
            Job::Idle => {}
            Job::Border(from) => {
                // The next border with a step in mix across it.
                let next = (from..to.count - 1).find(|k| to.mixes[*k] != to.mixes[k + 1]);
                match next {
                    Some(k) => {
                        self.add_border(to.borders[k], (to.mixes[k] - to.mixes[k + 1]) as f64);
                        self.job = Job::Border(k + 1);
                    }
                    None => self.job = Job::Cut(0),
                }
            }
            Job::Cut(from) => {
                let to_piece = (from + CUT_AT_ONCE).min(self.pieces);
                if from == 0 {
                    cut_head(&self.work, &mut self.next);
                }
                for piece in from..to_piece {
                    cut_piece(
                        &self.work,
                        &mut self.next,
                        piece,
                        &self.fft,
                        &mut self.re,
                        &mut self.im,
                    );
                }
                self.job = match to_piece == self.pieces {
                    true => self.cross_to(to),
                    false => Job::Cut(to_piece),
                };
            }
        }
    }

    // The filter worked out is whole and cut: the crossing begins.
    fn cross_to(&mut self, to: BandMix) -> Job {
        if self.flat.is_some() {
            // Leaving the plain mix, the filter in use is that mix
            // alone, as it stands now: one tap, at the middle.
            self.now.head.fill(0.0);
            self.now.re.fill(0.0);
            self.now.im.fill(0.0);
            self.low.fill(0.0);
            self.low[self.half] = self.level as f64;
            match self.half.checked_sub(self.block) {
                None => cut_head(&self.low, &mut self.now),
                Some(past) => cut_piece(
                    &self.low,
                    &mut self.now,
                    past / self.block,
                    &self.fft,
                    &mut self.re,
                    &mut self.im,
                ),
            }
            self.leaving = true;
        }
        self.made = to;
        self.steps_left = STEPS;
        Job::Idle
    }

    // What mix stands for these bands with no filtering: theirs, if
    // they are alike, and with no filter to tell them apart, their
    // mean.
    fn flat_for(&self, to: &BandMix) -> Option<f32> {
        match self.half {
            0 => Some(to.mean()),
            _ => to.flat(),
        }
    }

    /// One frame of one signal: the dry sound and the wet, and what
    /// comes out, `delay()` samples late. Lane 0 goes first.
    #[inline]
    pub fn next(&mut self, lane: usize, dry: f32, wet: f32) -> f32 {
        if lane == 0
            && let Some(mix) = self.flat
        {
            self.level = self.ease.next(mix);
        }
        let diff = wet - dry;
        if self.half == 0 {
            return dry + diff * self.level;
        }
        let block = self.block;
        let it = &mut self.lanes[lane];
        // The oldest kept was written as long ago as the filter is
        // late: read it, then write over it.
        let (was, was_diff) = (it.dry[it.at], it.old[it.at]);
        it.dry[it.at] = dry;
        it.old[it.at] = diff;
        it.at = (it.at + 1) % self.half;
        let near = it.near_at;
        it.near[near] = diff;
        it.near[near + block] = diff;
        it.near_at = (near + 1) % block;
        it.blocks[block + it.fill] = diff;
        let out = match self.flat {
            // Nothing to filter: the plain mix, as late as the filter
            // would have been.
            Some(_) => was + was_diff * self.level,
            None => {
                let head = dot(&self.now.head, &it.near[near + 1..near + 1 + block]);
                was + head + it.tail[it.fill]
            }
        };
        it.fill += 1;
        if it.fill == block {
            self.turn(lane);
        }
        out
    }

    // A block is full: its transform is kept, and what the pieces of
    // the filter past the head will add to the next block is summed.
    fn turn(&mut self, lane: usize) {
        if lane == 0 {
            if self.leaving {
                self.flat = None;
                self.leaving = false;
            }
            if self.steps_left > 0 && self.flat.is_none() {
                self.cross();
            }
        }
        let (block, pieces) = (self.block, self.pieces);
        let bins = block + 1;
        let it = &mut self.lanes[lane];
        self.re.copy_from_slice(&it.blocks);
        self.im.fill(0.0);
        self.fft.run(&mut self.re, &mut self.im, false);
        it.seen_at = (it.seen_at + 1) % pieces;
        let at = it.seen_at * bins;
        it.seen_re[at..at + bins].copy_from_slice(&self.re[..bins]);
        it.seen_im[at..at + bins].copy_from_slice(&self.im[..bins]);
        it.blocks.copy_within(block.., 0);
        it.fill = 0;
        if self.flat.is_some() {
            return;
        }
        self.re[..bins].fill(0.0);
        self.im[..bins].fill(0.0);
        for piece in 0..pieces {
            // Piece `piece` of the filter meets the block that many
            // back.
            let seen = ((it.seen_at + pieces - piece) % pieces) * bins;
            let taps = piece * bins;
            let (gr, gi) = (
                &self.now.re[taps..taps + bins],
                &self.now.im[taps..taps + bins],
            );
            let (xr, xi) = (
                &it.seen_re[seen..seen + bins],
                &it.seen_im[seen..seen + bins],
            );
            for k in 0..bins {
                self.re[k] += gr[k] * xr[k] - gi[k] * xi[k];
                self.im[k] += gr[k] * xi[k] + gi[k] * xr[k];
            }
        }
        // The upper half is the lower turned about, the sound being
        // real.
        for k in 1..block {
            self.re[2 * block - k] = self.re[k];
            self.im[2 * block - k] = -self.im[k];
        }
        self.fft.run(&mut self.re, &mut self.im, true);
        let scale = 1.0 / (2 * block) as f32;
        for (tail, sum) in it.tail.iter_mut().zip(&self.re[block..]) {
            *tail = sum * scale;
        }
    }

    // Moves the filter in use a step toward the one being crossed to.
    fn cross(&mut self) {
        let by = 1.0 / self.steps_left as f32;
        for (now, next) in [
            (&mut self.now.head, &self.next.head),
            (&mut self.now.re, &self.next.re),
            (&mut self.now.im, &self.next.im),
        ] {
            for (now, next) in now.iter_mut().zip(next.iter()) {
                *now += (*next - *now) * by;
            }
        }
        self.steps_left -= 1;
        if self.steps_left == 0
            && let Some(mix) = self.made.flat()
        {
            self.flat = Some(mix);
            self.ease.snap(mix);
            self.level = mix;
        }
    }

    // Adds to `work`, oldest tap first, the low-pass of the border at
    // `hz`, weighed by the step in mix across it. With the top band's
    // mix at the middle, the borders' low-passes are the whole filter.
    fn add_border(&mut self, hz: f32, step: f64) {
        let (half, len) = (self.half, 2 * self.half + 1);
        let turn = std::f64::consts::TAU * hz as f64 / self.rate as f64;
        // Alike either side of the middle, so half is worked out.
        for n in 0..half {
            let t = (half - n) as f64;
            self.low[n] = (turn * t).sin() / (std::f64::consts::PI * t) * self.window[n];
        }
        self.low[half] = turn / std::f64::consts::PI;
        // Scaled to pass the lowest note whole.
        let whole = 2.0 * self.low[..half].iter().sum::<f64>() + self.low[half];
        let by = step / whole;
        for n in 0..=half {
            self.work[n] += by * self.low[n];
        }
        for n in half + 1..len {
            self.work[n] += by * self.low[len - 1 - n];
        }
    }
}

// The head of a filter given oldest tap first: its first `block` taps.
// Tap `n` is for the sample `n` back, so the newest is last.
fn cut_head(work: &[f64], into: &mut Taps) {
    let block = into.head.len();
    for n in 0..block {
        into.head[block - 1 - n] = work.get(n).copied().unwrap_or(0.0) as f32;
    }
}

// One piece of a filter past its head, as its transform.
fn cut_piece(
    work: &[f64],
    into: &mut Taps,
    piece: usize,
    fft: &Fft,
    re: &mut [f32],
    im: &mut [f32],
) {
    let block = into.head.len();
    let bins = block + 1;
    for (i, tap) in re[..block].iter_mut().enumerate() {
        *tap = work.get(block + piece * block + i).copied().unwrap_or(0.0) as f32;
    }
    re[block..].fill(0.0);
    im.fill(0.0);
    fft.run(re, im, false);
    into.re[piece * bins..(piece + 1) * bins].copy_from_slice(&re[..bins]);
    into.im[piece * bins..(piece + 1) * bins].copy_from_slice(&im[..bins]);
}

// The modified Bessel function of the first kind, order nought, for
// the window.
fn bessel(x: f64) -> f64 {
    let mut term = 1.0;
    let mut sum = 1.0;
    for k in 1..40 {
        term *= (x / (2.0 * k as f64)).powi(2);
        sum += term;
    }
    sum
}

#[cfg(test)]
mod tests {
    use super::*;

    const RATE: f32 = 48_000.0;

    fn four(mixes: [f32; 4]) -> BandMix {
        BandMix {
            count: 4,
            borders: [120.0, 800.0, 5000.0, 0.0, 0.0],
            mixes: [mixes[0], mixes[1], mixes[2], mixes[3], 0.0, 0.0],
        }
    }

    fn tone(hz: f32, i: usize) -> f32 {
        (std::f32::consts::TAU * hz * i as f32 / RATE).sin()
    }

    // How loud a tone at `hz` comes out when the wet sound is silence:
    // one less the mix there.
    fn kept_at(bands: &mut Bands, hz: f32) -> f32 {
        bands.reset();
        let n = 24_000;
        (0..n).fold(0.0f32, |top, i| {
            let out = bands.next(0, tone(hz, i), 0.0);
            if i > n / 2 { top.max(out.abs()) } else { top }
        })
    }

    #[test]
    fn every_band_at_nought_is_the_dry_sound_to_the_sample() {
        let mut bands = Bands::new(RATE, 20);
        bands.start(four([0.0; 4]));
        let late = bands.delay();
        assert_eq!(late, 960);
        let dry: Vec<f32> = (0..4000).map(|i| tone(310.0, i) * 0.7).collect();
        let out: Vec<f32> = dry.iter().map(|d| bands.next(0, *d, d * d - 0.3)).collect();
        assert_eq!(out[late..], dry[..dry.len() - late]);
    }

    #[test]
    fn every_band_alike_is_the_plain_mix() {
        let mut bands = Bands::new(RATE, 20);
        bands.start(four([0.37; 4]));
        let late = bands.delay();
        let dry: Vec<f32> = (0..4000).map(|i| tone(310.0, i) * 0.7).collect();
        let wet: Vec<f32> = dry.iter().map(|d| (d * 3.0).tanh()).collect();
        for i in 0..dry.len() {
            let out = bands.next(0, dry[i], wet[i]);
            if i >= late {
                let want = dry[i - late] + (wet[i - late] - dry[i - late]) * 0.37;
                assert!((out - want).abs() < 1e-6, "{i}: {out} for {want}");
            }
        }
    }

    #[test]
    fn each_band_holds_the_mix_it_was_given() {
        let cases: [[f32; 4]; 3] = [
            [1.0, 0.0, 1.0, 0.0],
            [0.2, 1.0, 0.6, 0.0],
            [1.0, 0.5, 1.0, 1.0],
        ];
        for mixes in cases {
            let mut bands = Bands::new(RATE, 20);
            bands.start(four(mixes));
            for (hz, mix) in [45.0, 400.0, 2500.0, 12_000.0].into_iter().zip(mixes) {
                // With the wet sound silent, what is left of the dry
                // is one less the mix: gone, where the mix is whole.
                let kept = kept_at(&mut bands, hz);
                assert!(
                    (kept - (1.0 - mix)).abs() < 0.002,
                    "{mixes:?}, {hz} Hz: {kept}"
                );
            }
        }
    }

    #[test]
    fn a_sound_the_plugin_did_not_change_comes_out_as_it_went_in() {
        // Wet and dry alike, bands as unlike as they can be: there is
        // no difference to filter, so no border can be heard.
        let mut bands = Bands::new(RATE, 20);
        bands.start(four([1.0, 0.0, 1.0, 0.0]));
        let late = bands.delay();
        for hz in [60.0, 120.0, 800.0, 5000.0] {
            bands.reset();
            let out: Vec<f32> = (0..6000)
                .map(|i| bands.next(0, tone(hz, i), tone(hz, i)))
                .collect();
            let off = (late..6000).fold(0.0f32, |off, i| {
                off.max((out[i] - tone(hz, i - late)).abs())
            });
            assert_eq!(off, 0.0, "{hz} Hz");
        }
    }

    #[test]
    fn no_setting_lifts_what_was_changed_above_what_was_set() {
        // The whole of the filter's gain, by its taps: with every
        // band at one or under, what it passes is never much over one.
        let mut bands = Bands::new(RATE, 20);
        bands.start(four([1.0, 0.0, 1.0, 0.0]));
        for hz in [30.0, 100.0, 125.0, 700.0, 850.0, 4800.0, 5300.0, 15_000.0] {
            // The wet sound alone: what comes out is the mix there.
            bands.reset();
            let top = (0..24_000).fold(0.0f32, |top, i| {
                let out = bands.next(0, 0.0, tone(hz, i));
                if i > 12_000 { top.max(out.abs()) } else { top }
            });
            assert!(top < 1.002, "{hz} Hz: {top}");
        }
    }

    #[test]
    fn a_change_is_crossed_to_with_no_jump() {
        let mut bands = Bands::new(RATE, 20);
        bands.start(BandMix::plain(1.0));
        let to = four([1.0, 0.0, 1.0, 0.0]);
        // A steady tone in the band that is to be turned off, dry
        // silence: it must fade, with no jump on the way.
        let (mut last, mut jump, mut end) = (0.0f32, 0.0f32, 0.0f32);
        for block in 0..100 {
            bands.tend(to);
            for i in 0..64 {
                let out = bands.next(0, 0.0, tone(400.0, block * 64 + i));
                jump = jump.max((out - last).abs());
                last = out;
                if block >= 90 {
                    end = end.max(out.abs());
                }
            }
        }
        // A 400 Hz tone at full scale moves 0.052 a sample.
        assert!(jump < 0.06, "a jump of {jump}");
        assert!(end < 0.002, "still {end} of it");
        // And back to one band it is the plain mix again, filtering
        // nothing.
        for _ in 0..100 {
            bands.tend(BandMix::plain(1.0));
            (0..64).for_each(|_| {
                bands.next(0, 0.0, 0.5);
            });
        }
        assert_eq!(bands.flat, Some(1.0));
        assert_eq!(bands.next(0, 0.0, 0.5), 0.5);
    }

    #[test]
    fn borders_are_kept_in_order_and_no_band_too_narrow() {
        let wild = BandMix {
            count: 4,
            borders: [5000.0, 10.0, 30_000.0, 0.0, 0.0],
            mixes: [2.0, -1.0, 0.5, 0.5, 0.0, 0.0],
        }
        .kept(RATE);
        assert_eq!(wild.borders[..3], [5000.0, 5050.0, 20_000.0]);
        assert_eq!(wild.mixes[..4], [1.0, 0.0, 0.5, 0.5]);
        // Borders asked for past the top still leave each band its room.
        let high = BandMix {
            count: 3,
            borders: [30_000.0, 30_000.0, 0.0, 0.0, 0.0],
            mixes: [0.0; 6],
        }
        .kept(RATE);
        assert_eq!(high.borders[..2], [19_950.0, 20_000.0]);
    }

    #[test]
    fn the_two_lanes_keep_their_own_sound() {
        let mut bands = Bands::new(RATE, 20);
        bands.start(four([1.0, 0.0, 1.0, 0.0]));
        let late = bands.delay();
        let out: Vec<(f32, f32)> = (0..3000)
            .map(|i| {
                (
                    bands.next(0, tone(400.0, i), tone(400.0, i)),
                    bands.next(1, 0.25, 0.25),
                )
            })
            .collect();
        // Wet and dry alike: the dry sound, whatever the bands.
        assert!((out[2999].0 - tone(400.0, 2999 - late)).abs() < 1e-6);
        assert_eq!(out[2999].1, 0.25);
    }

    #[test]
    fn the_sum_in_pieces_is_the_filter_tap_for_tap() {
        // One sample of difference in: what comes out is the filter
        // itself, head and every piece of it in its place.
        for ms in LATENCIES_MS {
            let mut bands = Bands::new(RATE, ms);
            bands.start(four([0.2, 1.0, 0.6, 0.0]));
            let taps = bands.work.clone();
            // Not on a block's edge, so the pieces must line up.
            for _ in 0..37 {
                bands.next(0, 0.0, 0.0);
            }
            let out: Vec<f32> = (0..taps.len() + 64)
                .map(|i| bands.next(0, 0.0, if i == 0 { 1.0 } else { 0.0 }))
                .collect();
            for (n, tap) in taps.iter().enumerate() {
                assert!(
                    (out[n] as f64 - tap).abs() < 2e-6,
                    "{ms} ms, tap {n}: {} for {tap}",
                    out[n]
                );
            }
            assert!(
                out[taps.len()..].iter().all(|x| x.abs() < 2e-6),
                "{ms} ms: it rings on"
            );
        }
    }

    #[test]
    fn a_filter_of_the_callers_own_is_summed_as_given_and_crossed_to() {
        // A three-tap smoother, then nothing at all.
        let smooth = |n: usize| match n {
            0 => 0.5,
            1 => 0.25,
            _ => 0.0,
        };
        let mut bands = Bands::shaped(RATE, 5, smooth);
        let late = bands.delay();
        let out: Vec<f32> = (0..600)
            .map(|i| bands.next(0, 0.0, if i == 100 { 1.0 } else { 0.0 }))
            .collect();
        for (got, want) in out[100 + late - 1..100 + late + 2]
            .iter()
            .zip([0.25, 0.5, 0.25])
        {
            assert!((got - want).abs() < 1e-6, "{got} for {want}");
        }
        assert!(out.iter().map(|x| x.abs()).sum::<f32>() < 1.0 + 1e-5);
        // Reshaped to nothing, it fades to the dry sound alone.
        assert!(bands.reshape(|_| 0.0));
        let mut last = 1.0f32;
        for _ in 0..200 {
            bands.shape_on();
            for _ in 0..64 {
                last = bands.next(0, 0.25, 1.0);
            }
        }
        assert_eq!(last, 0.25);
    }

    #[test]
    fn what_is_not_mixed_waits_as_long_as_what_is() {
        let mut bands = Bands::new(RATE, 5);
        bands.start(four([1.0, 0.0, 1.0, 0.0]));
        let out: Vec<f32> = (0..500).map(|i| bands.wait(2, i as f32)).collect();
        assert_eq!(
            out[bands.delay()..],
            (0..500 - bands.delay())
                .map(|i| i as f32)
                .collect::<Vec<_>>()
        );
        // With no latency nothing waits.
        let mut none = Bands::new(RATE, 0);
        assert_eq!(none.wait(0, 0.5), 0.5);
    }

    #[test]
    fn a_plugins_settings_are_read_as_bands_or_as_the_plain_mix() {
        // Mix, then the count, five borders and six mixes.
        let mut settings = [
            40.0, 1.0, 100.0, 500.0, 2000.0, 6000.0, 12_000.0, 10.0, 20.0, 30.0, 40.0, 50.0, 60.0,
        ];
        let read = |s: &[f32; 13]| BandMix::read(|i| s[i], 0, 1);
        assert_eq!(read(&settings), BandMix::plain(0.4));
        settings[1] = 3.0;
        let three = read(&settings);
        assert_eq!(three.count, 3);
        assert_eq!(three.borders[..2], [100.0, 500.0]);
        assert_eq!(three.mixes[..3], [0.1, 0.2, 0.3]);
        assert_eq!(three.latency_ms(), 10);
    }

    #[test]
    fn the_latency_follows_the_narrowest_band() {
        let with = |borders: &[f32]| {
            let mut mix = BandMix::plain(1.0);
            mix.count = borders.len() + 1;
            mix.borders[..borders.len()].copy_from_slice(borders);
            mix.latency_ms()
        };
        // One band is the plain mix, and has none.
        assert_eq!(with(&[]), 0);
        // (borders, milliseconds): the lowest band counts for twice
        // its border, the others for their width.
        let cases: [(&[f32], u32); 8] = [
            (&[1000.0], 5),
            (&[200.0], 5),
            (&[199.0], 10),
            (&[100.0, 1000.0], 10),
            (&[1000.0, 1200.0, 5000.0], 10),
            (&[90.0, 190.0], 20),
            (&[50.0], 20),
            (&[30.0, 80.0], 40),
        ];
        for (borders, ms) in cases {
            assert_eq!(with(borders), ms, "{borders:?}");
        }
    }

    #[test]
    fn at_every_latency_the_narrowest_band_it_allows_holds_its_mix() {
        for ms in LATENCIES_MS {
            // As narrow as this latency is chosen for, set low down
            // where it is hardest, between two bands at nought.
            let width = REACH / ms as f32;
            let low = width.max(60.0);
            let mix = BandMix {
                count: 3,
                borders: [low, low + width, 0.0, 0.0, 0.0],
                mixes: [0.0, 1.0, 0.0, 0.0, 0.0, 0.0],
            };
            assert!(mix.latency_ms() <= ms, "{ms} ms is not enough for itself");
            let mut bands = Bands::new(RATE, ms);
            bands.start(mix);
            assert_eq!(bands.delay(), (ms as f32 * 0.001 * RATE) as usize);
            let kept = kept_at(&mut bands, low + width / 2.0);
            assert!(
                kept < 0.02,
                "{ms} ms: {kept} of the dry sound left at the middle"
            );
        }
    }

    #[test]
    fn with_no_latency_it_is_the_plain_mix_eased() {
        let mut bands = Bands::new(RATE, 0);
        bands.start(BandMix::plain(0.25));
        assert_eq!(bands.delay(), 0);
        assert_eq!(bands.next(0, 1.0, 0.0), 0.75);
        // A moving mix is eased, not stepped.
        bands.tend(BandMix::plain(1.0));
        let first = bands.next(0, 1.0, 0.0);
        assert!(first < 0.75 && first > 0.7, "{first}");
        let last = (0..9600).fold(0.0, |_, _| bands.next(0, 1.0, 0.0));
        assert_eq!(last, 0.0);
        // Bands asked of it before it has been given the latency for
        // them are heard as their mean, which is the nearest it has.
        bands.start(four([1.0, 0.0, 1.0, 0.0]));
        assert_eq!(bands.next(0, 1.0, 0.0), 0.5);
    }

    // What it costs, for `docs/multiband.md`: run with
    // `cargo test --release -p kit-dsp bands::tests::cost -- --ignored --nocapture`.
    #[test]
    #[ignore]
    fn cost() {
        for rate in [48_000.0f32, 96_000.0, 192_000.0] {
            for ms in [0, 5, 20, 40] {
                for (name, mix) in [
                    ("one band", BandMix::plain(0.5)),
                    ("four bands", four([1.0, 0.0, 1.0, 0.0])),
                ] {
                    let mut bands = Bands::new(rate, ms);
                    bands.start(mix);
                    let n = rate as usize;
                    let began = std::time::Instant::now();
                    let mut sum = 0.0f32;
                    for i in 0..n {
                        let x = tone(400.0, i);
                        sum += bands.next(0, x, x * 0.5) + bands.next(1, -x, x * 0.25);
                    }
                    let took = began.elapsed().as_secs_f64() * 100.0;
                    println!(
                        "{rate} Hz, {ms} ms, {name}, two signals: {took:.2}% of a core ({sum})"
                    );
                }
            }
            let mut bands = Bands::new(rate, 40);
            bands.start(BandMix::plain(1.0));
            let mut mix = BandMix::plain(1.0);
            mix.count = 6;
            mix.borders = [100.0, 300.0, 1000.0, 3000.0, 9000.0];
            mix.mixes = [1.0, 0.0, 1.0, 0.0, 1.0, 0.0];
            let (mut worst, mut calls) = (0.0f64, 0);
            bands.tend(mix);
            while bands.job != Job::Idle {
                let began = std::time::Instant::now();
                bands.tend(mix);
                worst = worst.max(began.elapsed().as_secs_f64() * 1e6);
                calls += 1;
            }
            println!(
                "{rate} Hz, 40 ms, six bands worked out in {calls} blocks, the dearest {worst:.0} us"
            );
        }
    }
}
