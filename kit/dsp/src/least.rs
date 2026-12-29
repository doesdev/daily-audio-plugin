//! A ceiling held by the least change that holds it
//! (`docs/limiter.md`, "Stage 5").
//!
//! A gain turns the whole sound down for the sake of its highest
//! sample. This changes only what has to change, and puts the change
//! where the sound itself hides it: frame by frame it finds the
//! output nearest the input with nothing over the ceiling, where
//! "nearest" weighs each part of the spectrum by one over how much
//! of the sound is there, and, where a plugin asks (`set_tone`), by
//! how like a tone the sound there is, since a tone hides far less
//! than noise as loud. The change is weighed as middle and side,
//! each against its own spectrum on one scale, so the side, which is
//! quiet, is not spent to spare the middle. In the later turns each
//! frame is held at four times the rate, so what stands between the
//! samples is held too, to within a few tenths of a decibel; a
//! `Ceiling` after it has those to do and is what guarantees the
//! hold.
//!
//! It is heavy: some hundreds of transforms a frame. `new` solves a
//! frame all at once, on the sample that completes it, which is for
//! a render. `spread` is for playing: the same work a few transforms
//! a sample over the half frame that follows, half a frame later, so
//! no block carries a frame's worth; it still takes a large share of
//! a core. Nothing here allocates after it is made.
//!
//! After Defraene, van Waterschoot, Ferreau, Diehl and Moonen,
//! "Real-time perception-based clipping of audio signals using
//! convex optimization", 2012. Theirs weighs by a model of masking;
//! this weighs by the smoothed spectrum, which is the plainest thing
//! of that kind, and was chosen by ear over a gain on 11 December
//! 2026.

use crate::bands::Fft;
use std::ops::Range;

/// The turns a frame is given, and how many of the last of them hold
/// it between the samples.
const TURNS: usize = 100;
const LATE: usize = 40;

/// How much of that work a frame is given. Fewer turns stop short of
/// the nearest thing and nearer a plain clip: on the owner's mix a
/// third of the work kept nine tenths of the strikes' edge and half
/// of what makes the sides clean, a tenth two thirds and a third.
/// `Pristine` is all of it, and where a `LeastChange` starts.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Depth {
    Fair,
    Fine,
    Pristine,
}

impl Depth {
    // The turns, and how many of the last of them hold between the
    // samples: the same two fifths at every depth.
    const fn turns(self) -> (usize, usize) {
        match self {
            Depth::Fair => (12, 5),
            Depth::Fine => (30, 12),
            Depth::Pristine => (TURNS, LATE),
        }
    }
}

/// How many times the rate a frame is held at between the samples. It
/// is clipped there and brought back once each turn. The bringing back
/// lets a little through again, and twice over leaves less of it (0.07
/// dB over on the owner's mix, where once leaves 0.27), but the ceiling
/// after takes either, the two are 62 dB apart once it has, and twice
/// costs most of half as much again, which matters to whoever plays it.
const FINER: usize = 4;

/// A frame with nothing over this much of the ceiling is let by as it
/// is. Under the ceiling by the sample a frame can still stand over
/// it between the samples, by 3 dB at the very worst.
const IDLE: f64 = 0.7;

/// How far each way a part of the spectrum is smoothed to weigh the
/// change: a third of an octave.
const SPREAD: f64 = 1.26;

/// The weights never stand further apart than this, in power: change
/// is not free anywhere, however loud the sound is there.
const SPAN: f64 = 1e-4;

/// How many dB less a tone is taken to hide than noise as loud, when
/// a plugin asks for it (`set_tone`): the figure the owner ranked
/// first, blind, on the hottest stretch of his own mix on 12 December
/// 2026. Models of masking put the difference between 9 and 18 dB.
pub const TONE: f32 = 18.0;

/// How far under its mean a stretch of spectrum's geometric mean
/// must lie, in dB, to be taken for nothing but tone. A stretch of
/// noise has the two about alike; a lone partial in a third of an
/// octave has them tens of decibels apart.
const ALL_TONE: f64 = 20.0;

/// The frame at rates to 50 kHz, doubled for each doubling above: 21
/// ms, long enough to tell a bass from what rides on it.
const FRAME: usize = 1024;

#[derive(Clone)]
pub struct LeastChange {
    size: usize,
    between: bool,
    ceiling: f64,
    small: Fft,
    // How far each part of the spectrum turns from one of the `FINER`
    // samples in the place of each of the frame's to the next, as
    // cosines and sines, for each of them but the first.
    turning: [[Vec<f64>; 2]; FINER - 1],
    window: Vec<f64>,
    // The last frame's worth of each side as it came in, and what is
    // owed out: both are rings of the frame's length.
    kept: [Vec<f64>; 2],
    owed: [Vec<f64>; 2],
    at: usize,
    // The frame being solved, as left and right: where it is, where
    // it was a turn ago, and the point the next turn starts from. In
    // the late turns each is its spectrum instead, middle and side in
    // one as `aim` has them, and `stepped` is what a turn is to clip.
    now: [Vec<f64>; 2],
    was: [Vec<f64>; 2],
    lean: [Vec<f64>; 2],
    stepped: [Vec<f64>; 2],
    // The frame's own spectrum as middle (real part) and side, the
    // weights for each, and room to work in.
    aim: [Vec<f64>; 2],
    weigh: [Vec<f64>; 2],
    sums: [Vec<f64>; 2],
    // The same of the power's logarithm, for how like a tone a stretch
    // is, and how many dB less a tone is taken to hide.
    logs: [Vec<f64>; 2],
    tone: f64,
    // The same for the frame in hand, which keeps what it was begun at.
    hides: f64,
    re: Vec<f64>,
    im: Vec<f64>,
    solved: u32,
    // Spread for playing: the frame in `now` waits half a frame to be
    // laid, and its turns are taken a few a sample till then. Which
    // turn it is on (`TURNS` when it is done), how far into that turn,
    // the momentum's pace, and how much work the samples since have
    // paid for and not yet had. `share` is what each sample pays.
    spread: bool,
    // The depth asked for, and the turns of the frame in hand, which
    // keeps the depth it was begun at.
    depth: Depth,
    turns: usize,
    late: usize,
    waiting: bool,
    // Which piece of `OPENING` is next, and the most any weight has come
    // to so far.
    opened: usize,
    most: f64,
    turn: usize,
    stage: usize,
    pace: f64,
    credit: f64,
    share: f64,
    worked: u32,
}

// What each piece of a frame's work costs, in transforms of the
// frame's length: one for its spectrum, and one for each piece its
// weights are found in where tones count (`opening`); a step down the
// slope, there and back, or in the late turns its sums alone, counted
// as one; the late turns begun and ended; and one of the `FINER` clips
// of a late turn, there and back.
const SLOPE: u32 = 2;
const SLOPE_LATE: u32 = 1;
const INTO: u32 = 2;
const OUT_OF: u32 = 1;
const CLIP: u32 = 2;

// The pieces a frame is opened in: its spectrum; the running sums of
// the middle's and of the side's; the weights of each, a quarter at a
// time; and all of them set on one scale. The weights take a logarithm
// or a power for each part of the spectrum, which done at once is most
// of a small buffer's time at 96 kHz.
const QUARTERS: usize = 4;
const OPENING: usize = 1 + 2 + 2 * QUARTERS + 1;

impl LeastChange {
    /// `between`: hold what stands between the samples as well.
    pub fn new(rate: f32, between: bool) -> Self {
        let size = FRAME << ((rate / 50_000.0).max(1.0).log2().ceil() as usize).min(2);
        let window = (0..size)
            .map(|n| 0.5 - 0.5 * (std::f64::consts::TAU * n as f64 / size as f64).cos())
            .collect();
        let zeros = |n: usize| [vec![0.0; n], vec![0.0; n]];
        Self {
            size,
            between,
            ceiling: 1.0,
            small: Fft::new(size),
            turning: std::array::from_fn(|m| {
                let by = std::f64::consts::TAU * (m + 1) as f64 / (FINER * size) as f64;
                let of = |f: fn(f64) -> f64| (0..=size / 2).map(|k| f(by * k as f64)).collect();
                [of(f64::cos), of(f64::sin)]
            }),
            window,
            kept: zeros(size),
            owed: zeros(size),
            at: 0,
            now: zeros(size),
            was: zeros(size),
            lean: zeros(size),
            stepped: zeros(size),
            aim: zeros(size),
            weigh: zeros(size),
            sums: zeros(size / 2 + 2),
            logs: zeros(size / 2 + 2),
            tone: 0.0,
            hides: 0.0,
            re: vec![0.0; size],
            im: vec![0.0; size],
            solved: 0,
            spread: false,
            depth: Depth::Pristine,
            turns: TURNS,
            late: LATE,
            waiting: false,
            opened: OPENING,
            most: 0.0,
            turn: TURNS,
            stage: 0,
            pace: 1.0,
            credit: 0.0,
            share: 0.0,
            worked: 0,
        }
    }

    /// The same for playing: the work of each frame spread over the
    /// half frame that follows it, so no block the host asks for
    /// carries a frame's worth, at the price of half a frame more
    /// delay. The sound is the same to the last bit.
    pub fn spread(rate: f32, between: bool) -> Self {
        Self {
            spread: true,
            ..Self::new(rate, between)
        }
    }

    /// How late what comes out is, in samples: one frame, and half a
    /// frame more when the work is spread.
    pub fn delay(&self) -> usize {
        self.size + if self.spread { self.size / 2 } else { 0 }
    }

    /// The work done since the last `reset`, in transforms of the
    /// frame's length: for the tests, and for a plugin to say what it costs.
    pub fn worked(&self) -> u32 {
        self.worked
    }

    /// How many dB less a tone is taken to hide than noise as loud:
    /// nought, where it starts, weighs by loudness alone. See `TONE`.
    pub fn set_tone(&mut self, db: f32) {
        self.tone = db.max(0.0) as f64;
    }

    /// How much of its work each frame from the next is given.
    pub fn set_depth(&mut self, depth: Depth) {
        self.depth = depth;
    }

    pub fn set_ceiling(&mut self, ceiling: f32) {
        self.ceiling = ceiling.max(1e-6) as f64;
    }

    /// How many frames have been solved since the last `reset`, the
    /// rest having been let by: for a meter, and for the tests.
    pub fn solved(&self) -> u32 {
        self.solved
    }

    pub fn reset(&mut self) {
        self.kept.iter_mut().for_each(|k| k.fill(0.0));
        self.owed.iter_mut().for_each(|o| o.fill(0.0));
        (self.at, self.solved, self.worked) = (0, 0, 0);
        (self.waiting, self.turn, self.stage, self.credit) = (false, self.turns, 0, 0.0);
    }

    pub fn next(&mut self, left: f32, right: f32) -> (f32, f32) {
        let at = self.at;
        let out = (self.owed[0][at] as f32, self.owed[1][at] as f32);
        (self.owed[0][at], self.owed[1][at]) = (0.0, 0.0);
        (self.kept[0][at], self.kept[1][at]) = (left as f64, right as f64);
        self.at = (at + 1) % self.size;
        // Half a frame on from the last: the frame that ends here is
        // whole, oldest sample first from where the ring now stands.
        if self.at.is_multiple_of(self.size / 2) {
            self.frame();
        }
        // Spread, each sample pays for its share of the frame in hand,
        // and a tenth over so the frame is done before it is wanted.
        if self.turn < self.turns {
            self.credit += self.share;
            while self.turn < self.turns && self.credit > 0.0 {
                self.credit -= self.step() as f64;
            }
        }
        out
    }

    // What a piece of the opening costs. Weighed by loudness alone there
    // are no logarithms nor powers in it, and past the spectrum it is
    // next to nothing.
    fn opening(&self, piece: usize) -> u32 {
        u32::from(piece == 0 || self.hides > 0.0)
    }

    // What the frame in hand costs in all.
    fn whole(&self) -> u32 {
        let late = if self.between { self.late as u32 } else { 0 };
        let early = self.turns as u32 - late;
        let ends = if late > 0 { INTO + OUT_OF } else { 0 };
        let opening = (0..OPENING).map(|piece| self.opening(piece)).sum::<u32>();
        opening + SLOPE * early + ends + (SLOPE_LATE + CLIP * FINER as u32) * late
    }

    // A frame has just been completed. All at once: it is solved if
    // it needs to be and laid into what is owed under the window.
    // Spread: the frame before it, which has had half a frame to be
    // solved in, is laid, and this one takes its place.
    fn frame(&mut self) {
        if self.spread && self.waiting {
            self.finish();
            self.lay();
        }
        let (size, at) = (self.size, self.at);
        let mut top = 0.0f64;
        for side in 0..2 {
            for n in 0..size {
                let v = self.kept[side][(at + n) & (size - 1)];
                self.now[side][n] = v;
                top = top.max(v.abs());
            }
        }
        let idle = if self.between { IDLE } else { 1.0 };
        if top > self.ceiling * idle {
            self.begin();
            self.solved += 1;
        }
        match self.spread {
            true => (self.waiting, self.credit) = (true, 0.0),
            false => {
                self.finish();
                self.lay();
            }
        }
    }

    // What is in `now` goes into what is owed, under the window, from
    // where the ring stands: the sample about to go out is its first.
    fn lay(&mut self) {
        let (size, at) = (self.size, self.at);
        for side in 0..2 {
            for n in 0..size {
                self.owed[side][(at + n) & (size - 1)] += self.window[n] * self.now[side][n];
            }
        }
    }

    // `now` holds the frame as it came in, and the turns that follow
    // leave it holding the nearest thing to it that keeps the ceiling:
    // steps down the slope of the weighed change, each brought back
    // under the ceiling, and each started a little past the last in
    // the way it was going (Nesterov's momentum), which is what makes
    // a hundred enough.
    fn begin(&mut self) {
        (self.turns, self.late) = self.depth.turns();
        (self.turn, self.stage, self.pace) = (0, 0, 1.0);
        (self.opened, self.most, self.hides) = (0, 0.0, self.tone);
        self.share = 1.1 * self.whole() as f64 / (self.size / 2) as f64;
    }

    fn finish(&mut self) {
        while self.turn < self.turns {
            self.step();
        }
    }

    // The next piece of the frame's work, and what it cost: a piece of
    // its opening, a step down the slope, or one of the clips of a late
    // turn.
    fn step(&mut self) -> u32 {
        if self.opened < OPENING {
            let cost = self.opening(self.opened);
            self.open(self.opened);
            self.opened += 1;
            self.worked += cost;
            return cost;
        }
        let late = self.between && self.turn >= self.turns - self.late;
        let mut cost = 0;
        match (late, self.stage) {
            (false, _) => {
                cost += SLOPE;
                self.turn_early();
            }
            (true, 0) => {
                if self.turn == self.turns - self.late {
                    self.enter_the_spectrum();
                    cost += INTO;
                }
                self.step_in_the_spectrum();
                cost += SLOPE_LATE;
            }
            (true, stage) => {
                self.clip_between(stage - 1);
                cost += CLIP;
            }
        }
        self.stage += 1;
        if self.stage > if late { FINER } else { 0 } {
            self.carry_on();
            if late && self.turn == self.turns {
                self.leave_the_spectrum();
                cost += OUT_OF;
            }
        }
        self.worked += cost;
        cost
    }

    // The turn is done: the next starts a little past it.
    fn carry_on(&mut self) {
        let next = (1.0 + (1.0 + 4.0 * self.pace * self.pace).sqrt()) / 2.0;
        let carry = (self.pace - 1.0) / next;
        self.pace = next;
        for part in 0..2 {
            for n in 0..self.size {
                let (now, was) = (self.now[part][n], self.was[part][n]);
                self.lean[part][n] = now + carry * (now - was);
            }
        }
        (self.turn, self.stage) = (self.turn + 1, 0);
    }

    fn turn_early(&mut self) {
        let ceiling = self.ceiling;
        self.slope();
        // `re` and `im` now hold the slope for left and right.
        for n in 0..self.size {
            (self.was[0][n], self.was[1][n]) = (self.now[0][n], self.now[1][n]);
            self.now[0][n] = (self.lean[0][n] - self.re[n]).clamp(-ceiling, ceiling);
            self.now[1][n] = (self.lean[1][n] - self.im[n]).clamp(-ceiling, ceiling);
        }
    }

    // A late turn needs the sound itself only to clip it, and that at
    // `FINER` times the rate. Everything else in it is sums, which come
    // to the same in the spectrum, so that is where the late turns
    // stay: nothing goes there and back but what is clipped.
    fn enter_the_spectrum(&mut self) {
        for held in [&mut self.now, &mut self.lean] {
            let [first, second] = held;
            for (l, r) in first.iter_mut().zip(second.iter_mut()) {
                (*l, *r) = ((*l + *r) * 0.5, (*l - *r) * 0.5);
            }
            self.small.run(first, second, false);
        }
    }

    fn leave_the_spectrum(&mut self) {
        let [first, second] = &mut self.now;
        self.small.run(first, second, true);
        let scale = 1.0 / self.size as f64;
        for (m, s) in first.iter_mut().zip(second.iter_mut()) {
            (*m, *s) = ((*m + *s) * scale, (*m - *s) * scale);
        }
    }

    // The step down the slope from `lean`, left in `stepped`.
    fn step_in_the_spectrum(&mut self) {
        let size = self.size;
        self.re.copy_from_slice(&self.lean[0]);
        self.im.copy_from_slice(&self.lean[1]);
        self.weigh_the_change();
        for n in 0..size {
            self.stepped[0][n] = self.lean[0][n] - 0.5 * self.re[n];
            self.stepped[1][n] = self.lean[1][n] - 0.5 * self.im[n];
        }
        for part in 0..2 {
            self.was[part].copy_from_slice(&self.now[part]);
            self.now[part].fill(0.0);
        }
    }

    // One in `FINER` of the samples of `stepped` at `FINER` times the
    // rate, clipped, and its share of the spectrum put back in `now`.
    //
    // A frame's spectrum at that rate is all nothing but for the
    // frame's own part of it, so the samples that stand `which` places
    // after each of the frame's own are a transform of the frame's
    // length, of its spectrum turned by how far each part of it goes in
    // that time. And of the clipped sound only the same part is kept,
    // which is each of those turned back and added up.
    fn clip_between(&mut self, which: usize) {
        let (size, half, ceiling) = (self.size, self.size / 2, self.ceiling);
        let (from, to) = (&self.stepped, &mut self.now);
        let (re, im) = (&mut self.re[..size], &mut self.im[..size]);
        re.copy_from_slice(&from[0]);
        im.copy_from_slice(&from[1]);
        // The part at half the rate is shared between the two ends of
        // the wider spectrum, which turn opposite ways.
        let mut shared = 1.0;
        if which > 0 {
            let [cos, sin] = &self.turning[which - 1];
            shared = cos[half];
            turned(re, im, cos, sin, 1.0);
            (re[half], im[half]) = (from[0][half] * shared, from[1][half] * shared);
        }
        self.small.run(re, im, true);
        let scale = 1.0 / size as f64;
        for (m, s) in re.iter_mut().zip(im.iter_mut()) {
            let l = ((*m + *s) * scale).clamp(-ceiling, ceiling);
            let r = ((*m - *s) * scale).clamp(-ceiling, ceiling);
            (*m, *s) = ((l + r) * 0.5, (l - r) * 0.5);
        }
        self.small.run(re, im, false);
        let (nr, ni) = (re[half] * 2.0 * shared, im[half] * 2.0 * shared);
        if which > 0 {
            let [cos, sin] = &self.turning[which - 1];
            turned(re, im, cos, sin, -1.0);
        }
        (re[half], im[half]) = (nr, ni);
        let scale = 1.0 / FINER as f64;
        for (to, of) in to.iter_mut().zip([re, im]) {
            to.iter_mut().zip(of).for_each(|(t, v)| *t += *v * scale);
        }
    }

    // The frame's spectrum as middle and side, kept as the aim, and
    // the weight of a change at each part of each: one over the power
    // there, smoothed a third of an octave each way, on one scale for
    // both so that the quieter of the two weighs the more.
    //
    // Middle goes in as the real part and side as the imaginary, so
    // one transform does both: at each part of the spectrum the two
    // are told apart by it and its mirror.
    fn open(&mut self, piece: usize) {
        let half = self.size / 2;
        match piece {
            0 => self.aim(),
            1 | 2 => self.add_up(piece - 1),
            _ if piece + 1 < OPENING => {
                let (which, quarter) = ((piece - 3) / QUARTERS, (piece - 3) % QUARTERS);
                let all = half + 1;
                let part = all * quarter / QUARTERS..all * (quarter + 1) / QUARTERS;
                self.weigh_up(which, part);
            }
            _ => self.on_one_scale(),
        }
    }

    fn aim(&mut self) {
        let (size, ceiling) = (self.size, self.ceiling);
        for n in 0..size {
            let (l, r) = (self.now[0][n], self.now[1][n]);
            (self.re[n], self.im[n]) = ((l + r) * 0.5, (l - r) * 0.5);
        }
        self.small.run(&mut self.re, &mut self.im, false);
        self.aim[0].copy_from_slice(&self.re);
        self.aim[1].copy_from_slice(&self.im);
        for side in 0..2 {
            for n in 0..size {
                let v = self.now[side][n].clamp(-ceiling, ceiling);
                (self.now[side][n], self.was[side][n], self.lean[side][n]) = (v, v, v);
            }
        }
    }

    // Running sums of the power, so any stretch is a difference.
    fn add_up(&mut self, which: usize) {
        let (size, half) = (self.size, self.size / 2);
        let (sums, logs) = (&mut self.sums[which], &mut self.logs[which]);
        for k in 0..=half {
            let (a, b) = (self.re[k], self.im[k]);
            let (c, d) = (self.re[(size - k) % size], self.im[(size - k) % size]);
            let power = match which {
                0 => ((a + c).powi(2) + (b - d).powi(2)) * 0.25,
                _ => ((a - c).powi(2) + (b + d).powi(2)) * 0.25,
            };
            sums[k + 1] = sums[k] + power;
            if self.hides > 0.0 {
                logs[k + 1] = logs[k] + (power + 1e-300).ln();
            }
        }
    }

    fn weigh_up(&mut self, which: usize, part: Range<usize>) {
        let half = self.size / 2;
        let (sums, logs) = (&self.sums[which], &self.logs[which]);
        for k in part {
            let from = (k as f64 / SPREAD) as usize;
            let to = ((k as f64 * SPREAD) as usize + 2).min(half + 1);
            let mean = (sums[to] - sums[from]) / (to - from) as f64;
            self.most = self.most.max(mean);
            // How like a tone the stretch is: how far its geometric mean
            // lies under its mean. As much of `tone` as it is like one
            // comes off what it is credited with hiding.
            self.weigh[which][k] = match self.hides > 0.0 {
                false => mean,
                true => {
                    let middle = ((logs[to] - logs[from]) / (to - from) as f64).exp();
                    let under = -10.0 * (middle / mean.max(1e-300)).max(1e-30).log10();
                    let like = (under / ALL_TONE).clamp(0.0, 1.0);
                    mean * 10f64.powf(-self.hides * like / 10.0)
                }
            };
        }
    }

    fn on_one_scale(&mut self) {
        let half = self.size / 2;
        let floor = (self.most * SPAN).max(f64::MIN_POSITIVE);
        let mut least = f64::INFINITY;
        // The upper halves are not read.
        for weigh in &mut self.weigh {
            for held in &mut weigh[..=half] {
                *held = held.max(floor);
                least = least.min(*held);
            }
        }
        for weigh in &mut self.weigh {
            weigh[..=half].iter_mut().for_each(|w| *w = least / *w);
        }
    }

    // The slope of the weighed change at `lean`, left as left in `re`
    // and right in `im`: how far `lean` is from the aim, as middle and
    // side, each part weighed, and turned back into left and right.
    fn slope(&mut self) {
        let size = self.size;
        for n in 0..size {
            let (l, r) = (self.lean[0][n], self.lean[1][n]);
            (self.re[n], self.im[n]) = ((l + r) * 0.5, (l - r) * 0.5);
        }
        self.small.run(&mut self.re, &mut self.im, false);
        self.weigh_the_change();
        self.small.run(&mut self.re, &mut self.im, true);
        // Back to left and right, and half a step: the turn to middle
        // and side and back doubles the slope.
        let scale = 0.5 / size as f64;
        for n in 0..size {
            let (m, s) = (self.re[n] * scale, self.im[n] * scale);
            (self.re[n], self.im[n]) = (m + s, m - s);
        }
    }

    // How far the spectrum in `re` and `im` is from the aim, as middle
    // and side, each part weighed, left where it was.
    fn weigh_the_change(&mut self) {
        let (size, half) = (self.size, self.size / 2);
        for k in 0..=half {
            let j = (size - k) % size;
            let (a, b) = (self.re[k] - self.aim[0][k], self.im[k] - self.aim[1][k]);
            let (c, d) = (self.re[j] - self.aim[0][j], self.im[j] - self.aim[1][j]);
            // Middle and side at this part, each a real and an
            // imaginary part, weighed.
            let (wm, ws) = (self.weigh[0][k], self.weigh[1][k]);
            let (mr, mi) = ((a + c) * 0.5 * wm, (b - d) * 0.5 * wm);
            let (sr, si) = ((b + d) * 0.5 * ws, (c - a) * 0.5 * ws);
            (self.re[k], self.im[k]) = (mr - si, mi + sr);
            (self.re[j], self.im[j]) = (mr + si, sr - mi);
        }
    }
}

// Each part of a spectrum turned by its own cosine and sine, the upper
// half, which is the pitches under nought, the other way; the part at
// half the rate is let be. `way` is one to turn it and less one to turn
// it back.
fn turned(re: &mut [f64], im: &mut [f64], cos: &[f64], sin: &[f64], way: f64) {
    let half = re.len() / 2;
    let ((low_re, high_re), (low_im, high_im)) = (re.split_at_mut(half), im.split_at_mut(half));
    let by = cos[1..half].iter().zip(&sin[1..half]);
    let low = low_re[1..].iter_mut().zip(&mut low_im[1..]);
    let high = high_re[1..].iter_mut().zip(&mut high_im[1..]).rev();
    for (((c, s), (a, b)), (x, y)) in by.zip(low).zip(high) {
        let s = s * way;
        (*a, *b) = (*a * c - *b * s, *a * s + *b * c);
        (*x, *y) = (*x * c + *y * s, *y * c - *x * s);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Loudness;

    const RATES: [f32; 3] = [44_100.0, 48_000.0, 96_000.0];

    fn db(x: f64) -> f64 {
        20.0 * x.max(1e-12).log10()
    }

    // What comes out for what went in, lined up with it.
    fn through(least: &mut LeastChange, x: &[(f32, f32)]) -> Vec<(f32, f32)> {
        let late = least.delay();
        (0..x.len() + late)
            .map(|i| {
                let (l, r) = x.get(i).copied().unwrap_or((0.0, 0.0));
                least.next(l, r)
            })
            .skip(late)
            .collect()
    }

    // A made mix: a low drum struck four times a second under two
    // held notes and a little hiss, the hiss and one note leaning to
    // one side. Its highest sample is `peak`.
    fn mix(rate: f32, seconds: f32, peak: f32) -> Vec<(f32, f32)> {
        let n = (rate * seconds) as usize;
        let mut seed = 0x2545_f491_4f6c_dd1du64;
        let mut noise = move || {
            seed ^= seed << 13;
            seed ^= seed >> 7;
            seed ^= seed << 17;
            (seed >> 40) as f32 / (1u64 << 23) as f32 - 1.0
        };
        let raw: Vec<(f32, f32)> = (0..n)
            .map(|i| {
                let t = i as f32 / rate;
                let since = t % 0.25;
                let drum = (std::f32::consts::TAU * 60.0 * t).sin() * (-since * 18.0).exp();
                let a = 0.25 * (std::f32::consts::TAU * 220.0 * t).sin();
                let b = 0.15 * (std::f32::consts::TAU * 1318.5 * t).sin();
                let hiss = 0.02 * noise();
                (drum + a + 0.3 * b + 0.2 * hiss, drum + a + b + hiss)
            })
            .collect();
        let top = raw
            .iter()
            .fold(0.0f32, |m, &(l, r)| m.max(l.abs()).max(r.abs()));
        raw.iter()
            .map(|&(l, r)| (l * peak / top, r * peak / top))
            .collect()
    }

    fn top(x: &[(f32, f32)]) -> f64 {
        x.iter()
            .fold(0.0f32, |m, &(l, r)| m.max(l.abs()).max(r.abs())) as f64
    }

    // The power of a difference, of either side or of the side signal.
    fn power(x: impl Iterator<Item = f64>) -> f64 {
        let (sum, n) = x.fold((0.0, 0usize), |(s, n), v| (s + v * v, n + 1));
        sum / n.max(1) as f64
    }

    // The power of `x` at `hz`, by a plain sum against a turning point.
    fn at_hz(x: &[f64], hz: f64, rate: f64) -> f64 {
        let (mut re, mut im) = (0.0, 0.0);
        for (n, &v) in x.iter().enumerate() {
            let turn = std::f64::consts::TAU * hz * n as f64 / rate;
            re += v * turn.cos();
            im += v * turn.sin();
        }
        (re * re + im * im) / (x.len() as f64).powi(2)
    }

    // The late turns as they were first written, which is how the sums
    // read on paper: each goes there and back for its slope, and again
    // for a clip of the whole frame at `FINER` times the rate.
    // `now` clipped once at `FINER` times the rate and brought back, so
    // what stands between its samples is under the ceiling too, but
    // for what the bringing back lets through. Left goes as the real
    // part and right as the imaginary: clipping each is clipping both.
    fn hold_between(least: &mut LeastChange, large: &Fft, re: &mut [f64], im: &mut [f64]) {
        let (size, half, ceiling) = (least.size, least.size / 2, least.ceiling);
        let wide = size * FINER;
        {
            re[..size].copy_from_slice(&least.now[0]);
            im[..size].copy_from_slice(&least.now[1]);
            least.small.run(re, im, false);
            // The upper half of the spectrum goes to the top of the
            // wider one, the part at half the rate shared between
            // the two, and nothing between.
            for k in 1..half {
                (re[wide - k], im[wide - k]) = (re[size - k], im[size - k]);
            }
            let (nr, ni) = (re[half] * 0.5, im[half] * 0.5);
            re[half..=wide - half].fill(0.0);
            im[half..=wide - half].fill(0.0);
            (re[half], im[half]) = (nr, ni);
            (re[wide - half], im[wide - half]) = (nr, ni);
            large.run(re, im, true);
            let scale = 1.0 / size as f64;
            for n in 0..wide {
                re[n] = (re[n] * scale).clamp(-ceiling, ceiling);
                im[n] = (im[n] * scale).clamp(-ceiling, ceiling);
            }
            large.run(re, im, false);
            let (nr, ni) = (re[half] + re[wide - half], im[half] + im[wide - half]);
            for k in 1..half {
                (re[size - k], im[size - k]) = (re[wide - k], im[wide - k]);
            }
            (re[half], im[half]) = (nr, ni);
            least.small.run(re, im, true);
            let scale = 1.0 / (FINER * size) as f64;
            for n in 0..size {
                (least.now[0][n], least.now[1][n]) = (re[n] * scale, im[n] * scale);
            }
        }
    }

    fn turn_plainly(least: &mut LeastChange, large: &Fft, re: &mut [f64], im: &mut [f64]) {
        least.slope();
        for n in 0..least.size {
            (least.was[0][n], least.was[1][n]) = (least.now[0][n], least.now[1][n]);
            least.now[0][n] = least.lean[0][n] - least.re[n];
            least.now[1][n] = least.lean[1][n] - least.im[n];
        }
        hold_between(least, large, re, im);
        least.carry_on();
    }

    // The way the late turns are taken is a matter of cost and of
    // nothing else: what comes out is what came out before.
    #[test]
    fn the_late_turns_kept_in_the_spectrum_come_to_what_they_do_out_of_it() {
        for (rate, over) in [(48_000.0, 2.0), (48_000.0, 5.0), (96_000.0, 2.0)] {
            for tone in [0.0, TONE] {
                let (mut kept, mut plain) =
                    (LeastChange::new(rate, true), LeastChange::new(rate, true));
                let size = kept.size;
                let x = mix(rate, 0.5, over);
                for least in [&mut kept, &mut plain] {
                    least.set_tone(tone);
                    for side in 0..2 {
                        for (n, v) in least.now[side].iter_mut().enumerate() {
                            *v = [x[n].0, x[n].1][side] as f64;
                        }
                    }
                    least.begin();
                }
                kept.finish();
                let large = Fft::new(size * FINER);
                let (mut re, mut im) = (vec![0.0; size * FINER], vec![0.0; size * FINER]);
                while plain.turn < plain.turns - plain.late {
                    plain.step();
                }
                while plain.turn < plain.turns {
                    turn_plainly(&mut plain, &large, &mut re, &mut im);
                }
                let off = (0..2).flat_map(|side| {
                    let pairs = kept.now[side].iter().zip(&plain.now[side]);
                    pairs.map(|(a, b)| (a - b).abs())
                });
                let off = off.fold(0.0f64, f64::max);
                assert!(off < 1e-12, "{rate} Hz, {over} over, tone {tone}: {off:e}");
            }
        }
    }

    #[test]
    fn it_is_one_frame_late_and_the_frame_follows_the_rate() {
        for (rate, frame) in [
            (44_100.0, 1024),
            (48_000.0, 1024),
            (96_000.0, 2048),
            (192_000.0, 4096),
        ] {
            assert_eq!(LeastChange::new(rate, true).delay(), frame, "{rate} Hz");
        }
    }

    #[test]
    fn what_is_well_under_the_ceiling_comes_out_as_it_went_in() {
        for rate in RATES {
            let x = mix(rate, 1.0, 0.6);
            let mut least = LeastChange::new(rate, true);
            let out = through(&mut least, &x);
            let off = power(x.iter().zip(&out).map(|(a, b)| (a.0 - b.0) as f64));
            let of = power(x.iter().map(|a| a.0 as f64));
            assert!(
                db((off / of).sqrt()) < -120.0,
                "{rate} Hz: {} dB",
                db((off / of).sqrt())
            );
            assert_eq!(least.solved(), 0, "{rate} Hz");
        }
    }

    #[test]
    fn a_mix_driven_over_the_ceiling_comes_out_within_a_tenth_of_a_decibel_of_it() {
        // Further over it lets a little more by, 0.10 dB at 9 over
        // and 0.16 at 12, which the ceiling after takes.
        for rate in RATES {
            for over_db in [3.0f32, 6.0] {
                let x = mix(rate, 2.0, 10f32.powf(over_db / 20.0));
                let mut least = LeastChange::new(rate, true);
                let out = through(&mut least, &x);
                let mut meter = Loudness::new(rate);
                out.iter().for_each(|&(l, r)| meter.next(l, r));
                assert!(least.solved() > 0);
                assert!(
                    db(top(&out)) <= 0.1,
                    "{rate} Hz, {over_db} dB over: {:.3} dB by the sample",
                    db(top(&out))
                );
                assert!(
                    meter.true_peak() <= 0.1,
                    "{rate} Hz, {over_db} dB over: {:.3} dB between the samples",
                    meter.true_peak()
                );
            }
        }
    }

    #[test]
    fn told_not_to_mind_between_the_samples_it_holds_by_the_sample_exactly() {
        let rate = 48_000.0;
        let x = mix(rate, 2.0, 2.0);
        let mut least = LeastChange::new(rate, false);
        least.set_ceiling(0.5);
        let out = through(&mut least, &x);
        // Two frames overlap under a window that sums to one, each
        // held, so the sum is held to the rounding of an f32.
        assert!(top(&out) <= 0.5 + 1e-6, "{}", top(&out));
    }

    #[test]
    fn it_puts_less_where_the_sound_is_quiet_than_a_hard_clip_does() {
        let rate = 48_000.0;
        let x = mix(rate, 2.0, 2.0);
        let mut least = LeastChange::new(rate, false);
        let out = through(&mut least, &x);
        // Between the second note and the top there is nothing but
        // hiss: what a clip makes of the drum lands there.
        let ours: Vec<f64> = x
            .iter()
            .zip(&out)
            .map(|(a, b)| (b.1 - a.1) as f64)
            .collect();
        let clip: Vec<f64> = x
            .iter()
            .map(|a| (a.1.clamp(-1.0, 1.0) - a.1) as f64)
            .collect();
        let quiet = |e: &[f64]| {
            (0..40)
                .map(|k| at_hz(e, 3000.0 + 211.0 * k as f64, rate as f64))
                .sum::<f64>()
        };
        let less = 10.0 * (quiet(&clip) / quiet(&ours)).log10();
        assert!(
            less > 10.0,
            "only {less:.1} dB less than a hard clip from 3 to 11 kHz"
        );
    }

    // A drum over the ceiling under two things as loud as each other:
    // six steady partials of a held note from 1.1 to 2.2 kHz, and a
    // hiss from 3 to 6 kHz made of two hundred tones too close to
    // tell apart. Returns the sound and, for a change to it, how much
    // of the change lies among the partials and how much in the hiss.
    fn tone_and_hiss(rate: f32) -> Vec<(f32, f32)> {
        let n = (rate * 1.5) as usize;
        let mut seed = 0x51ed_270b_9f3a_c2e1u64;
        let mut turn = move || {
            seed ^= seed << 13;
            seed ^= seed >> 7;
            seed ^= seed << 17;
            (seed >> 11) as f64 / (1u64 << 53) as f64 * std::f64::consts::TAU
        };
        let hiss: Vec<(f64, f64)> = (0..200)
            .map(|k| (3000.0 + 15.0 * k as f64 + 3.7, turn()))
            .collect();
        let raw: Vec<f64> = (0..n)
            .map(|i| {
                let t = i as f64 / rate as f64;
                let since = t % 0.25;
                let drum = (std::f64::consts::TAU * 60.0 * t).sin() * (-since * 10.0).exp();
                let note: f64 = (5..=10)
                    .map(|h| (std::f64::consts::TAU * 220.0 * h as f64 * t).sin())
                    .sum();
                let air: f64 = hiss
                    .iter()
                    .map(|&(hz, at)| (std::f64::consts::TAU * hz * t + at).sin())
                    .sum();
                // Six partials and two hundred tones, the same power.
                drum + 0.05 * note + 0.05 * (6.0f64 / 200.0).sqrt() * air
            })
            .collect();
        let top = raw.iter().fold(0.0f64, |m, v| m.max(v.abs()));
        raw.iter()
            .map(|v| ((v * 2.0 / top) as f32, (v * 2.0 / top) as f32))
            .collect()
    }

    fn among(change: &[f64], rate: f32, from: f64, to: f64) -> f64 {
        let steps = ((to - from) / 23.0) as usize;
        (0..steps)
            .map(|k| at_hz(change, from + 23.0 * k as f64, rate as f64))
            .sum::<f64>()
            / steps as f64
    }

    // Loud hides, but a tone hides far less than noise as loud: what
    // is put under a held note is heard where the same under a hiss is
    // not. Told that a tone hides less, the note gets less of the
    // change than it did, and the hiss more.
    #[test]
    fn told_a_tone_hides_less_it_puts_less_of_the_change_under_a_held_note_than_under_a_hiss() {
        let rate = 48_000.0;
        let x = tone_and_hiss(rate);
        let lean = |tone: f32| {
            let mut least = LeastChange::new(rate, false);
            least.set_tone(tone);
            let out = through(&mut least, &x);
            let change: Vec<f64> = x
                .iter()
                .zip(&out)
                .map(|(a, b)| (b.0 - a.0) as f64)
                .collect();
            let (note, hiss) = (
                among(&change, rate, 1000.0, 2300.0),
                among(&change, rate, 3000.0, 6000.0),
            );
            10.0 * (note / hiss).log10()
        };
        // By loudness alone the note gets the more: it is the nearer
        // to the drum, and denser where it stands.
        let (plain, aware) = (lean(0.0), lean(TONE));
        assert!(
            aware < plain - 3.0,
            "told, the note has {aware:.1} dB against {plain:.1}"
        );
    }

    #[test]
    fn told_nothing_of_tones_it_is_as_it_was_and_told_it_still_holds_the_ceiling() {
        let rate = 48_000.0;
        let x = mix(rate, 1.0, 2.0);
        let (mut plain, mut nought) = (LeastChange::new(rate, true), LeastChange::new(rate, true));
        nought.set_tone(0.0);
        let same = through(&mut plain, &x)
            .iter()
            .zip(through(&mut nought, &x))
            .all(|(a, b)| a.0.to_bits() == b.0.to_bits() && a.1.to_bits() == b.1.to_bits());
        assert!(same);
        let mut aware = LeastChange::new(rate, false);
        aware.set_tone(TONE);
        aware.set_ceiling(0.5);
        assert!(top(&through(&mut aware, &x)) <= 0.5 + 1e-6);
    }

    #[test]
    fn the_side_is_changed_less_than_by_clipping_each_side_alone() {
        let rate = 48_000.0;
        let x = mix(rate, 2.0, 2.0);
        let mut least = LeastChange::new(rate, false);
        let out = through(&mut least, &x);
        let side = |p: (f32, f32)| (p.0 - p.1) as f64;
        let ours = power(x.iter().zip(&out).map(|(&a, &b)| side(b) - side(a)));
        let clip = power(
            x.iter()
                .map(|&a| side((a.0.clamp(-1.0, 1.0), a.1.clamp(-1.0, 1.0))) - side(a)),
        );
        let less = 10.0 * (clip / ours).log10();
        assert!(
            less > 3.0,
            "the side changed only {less:.1} dB less than by a clip on each side"
        );
    }

    #[test]
    fn the_same_on_both_sides_goes_out_the_same_on_both_sides() {
        let rate = 48_000.0;
        let x: Vec<(f32, f32)> = mix(rate, 1.0, 2.0).iter().map(|&(l, _)| (l, l)).collect();
        let mut least = LeastChange::new(rate, true);
        let out = through(&mut least, &x);
        let apart = out.iter().fold(0.0f32, |m, &(l, r)| m.max((l - r).abs()));
        assert!(apart < 1e-6, "{apart}");
    }

    #[test]
    fn spread_for_playing_it_gives_the_same_sound_to_the_last_bit_half_a_frame_later() {
        for (rate, tone) in [(48_000.0, 0.0), (96_000.0, 0.0), (48_000.0, TONE)] {
            let x = mix(rate, 1.5, 2.0);
            let (mut whole, mut spread) = (
                LeastChange::new(rate, true),
                LeastChange::spread(rate, true),
            );
            whole.set_tone(tone);
            spread.set_tone(tone);
            assert_eq!(spread.delay(), whole.delay() * 3 / 2);
            let (a, b) = (through(&mut whole, &x), through(&mut spread, &x));
            assert!(whole.solved() > 0);
            assert_eq!(whole.solved(), spread.solved());
            let same = a
                .iter()
                .zip(&b)
                .all(|(p, q)| p.0.to_bits() == q.0.to_bits() && p.1.to_bits() == q.1.to_bits());
            assert!(same, "{rate} Hz");
        }
    }

    // Playing, the host asks for a block and waits for it. A frame
    // solved all at once lands on the one sample that completes it;
    // spread, no sample carries more than a small share of a frame.
    #[test]
    fn spread_for_playing_no_one_sample_carries_the_work_of_a_frame() {
        let rate = 48_000.0;
        let x = mix(rate, 1.5, 2.0);
        let most = |least: &mut LeastChange| {
            x.iter().fold(0u32, |most, &(l, r)| {
                let before = least.worked();
                least.next(l, r);
                most.max(least.worked() - before)
            })
        };
        let (mut whole, mut spread) = (
            LeastChange::new(rate, true),
            LeastChange::spread(rate, true),
        );
        let (at_once, eased) = (most(&mut whole), most(&mut spread));
        // The work is counted in transforms of the frame's length; a
        // frame is some hundreds of them.
        assert!(at_once > 400, "{at_once}");
        assert!(eased <= 6, "{eased} in one sample");
        // The same work in all, but for the frame still in hand.
        assert!(whole.worked() - spread.worked() < 1200);
    }

    // Fewer turns are less work, and stop nearer a plain clip: at
    // each depth it still holds the ceiling, does more work than the
    // depth before, and puts less where the sound is quiet.
    #[test]
    fn each_depth_holds_the_ceiling_and_the_deeper_does_more_work_and_hides_more() {
        let rate = 48_000.0;
        let x = mix(rate, 2.0, 2.0);
        let clip: Vec<f64> = x
            .iter()
            .map(|a| (a.1.clamp(-1.0, 1.0) - a.1) as f64)
            .collect();
        let quiet = |e: &[f64]| {
            (0..40)
                .map(|k| at_hz(e, 3000.0 + 211.0 * k as f64, rate as f64))
                .sum::<f64>()
        };
        let mut last = (0u32, f64::MIN);
        for depth in [Depth::Fair, Depth::Fine, Depth::Pristine] {
            let mut least = LeastChange::new(rate, false);
            least.set_depth(depth);
            let out = through(&mut least, &x);
            assert!(top(&out) <= 1.0 + 1e-6, "{depth:?}: {}", top(&out));
            let ours: Vec<f64> = x
                .iter()
                .zip(&out)
                .map(|(a, b)| (b.1 - a.1) as f64)
                .collect();
            let less = 10.0 * (quiet(&clip) / quiet(&ours)).log10();
            assert!(
                least.worked() > last.0 * 2,
                "{depth:?} worked {}",
                least.worked()
            );
            assert!(
                less > last.1 + 1.0,
                "{depth:?}: {less:.1} dB less than a clip, after {:.1}",
                last.1
            );
            last = (least.worked(), less);
        }
    }

    #[test]
    fn it_starts_at_pristine_and_a_depth_asked_for_is_taken_from_the_next_frame() {
        let rate = 48_000.0;
        let x = mix(rate, 1.0, 2.0);
        let (mut plain, mut told) = (LeastChange::new(rate, true), LeastChange::new(rate, true));
        told.set_depth(Depth::Pristine);
        let same = through(&mut plain, &x)
            .iter()
            .zip(through(&mut told, &x))
            .all(|(a, b)| a.0.to_bits() == b.0.to_bits());
        assert!(same);
        // Spread, asked for a lighter depth while a frame is in hand:
        // nothing breaks, and the work falls.
        let mut spread = LeastChange::spread(rate, true);
        let half = x.len() / 2;
        x[..half].iter().for_each(|&(l, r)| {
            spread.next(l, r);
        });
        let before = spread.worked();
        spread.set_depth(Depth::Fair);
        let out: Vec<(f32, f32)> = x[half..].iter().map(|&(l, r)| spread.next(l, r)).collect();
        assert!(out.iter().all(|p| p.0.is_finite() && p.0.abs() < 1.2));
        assert!(
            spread.worked() - before < before / 3,
            "{} then {}",
            before,
            spread.worked() - before
        );
    }

    #[test]
    fn silence_goes_out_as_silence_and_reset_forgets_what_was_playing() {
        let rate = 48_000.0;
        let mut least = LeastChange::new(rate, true);
        assert!((0..4096).all(|_| least.next(0.0, 0.0) == (0.0, 0.0)));
        mix(rate, 0.5, 2.0).iter().for_each(|&(l, r)| {
            least.next(l, r);
        });
        least.reset();
        assert!((0..4096).all(|_| least.next(0.0, 0.0) == (0.0, 0.0)));
        assert_eq!(least.solved(), 0);
    }
}
