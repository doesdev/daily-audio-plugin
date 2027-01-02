//! A sound in two parts, what strikes and the rest, a few
//! milliseconds late: the second step of `docs/transients.md`.
//!
//! The rest is the sound, delayed, less the strikes. So the two sum
//! to the sound exactly, by how they are made and not by the luck of
//! any filter.
//!
//! Before anything is split, what of the sound could be foretold
//! from what it was doing is taken out of it (`transient_ongoing`):
//! the strikes are found in, and made from, only what is new.

use crate::transient::{
    BESIDE_THE_REST, NOTHING, TRANSIENT_BANDS, TransientShape, Transients, hz_at, steps,
};
use crate::transient_fit::{Fit, Lag, TRANSIENT_KEYS};
use crate::transient_ongoing::Ongoing;

/// One sample of each part, left and right.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct TransientParts {
    pub strikes: [f32; 2],
    pub rest: [f32; 2],
}

// How far apart in pitch two crossovers are at the least. Closer and
// each costs delay for a band no narrower: these bands are as wide
// as two octaves whatever is asked.
const APART: f64 = 1.45;
// A smoothing whose spread is `s` samples passes half of a pitch of
// this over `s`, as a share of the rate.
const HALF_AT: f64 = 0.1874;
// The fewest crossovers worth the name.
const FEWEST: usize = 3;
// How long the reading takes to notice a strike in a band, as a share
// of the time its quick reading takes to follow the sound: what its
// two filters hold a strike back by, and a little for the reading
// to rise.
const NOTICES: f64 = 0.4;

// A row of numbers as long as a wait: what goes in comes out that
// many samples later.
#[derive(Debug, Clone)]
struct Wait {
    held: Vec<f64>,
    at: usize,
}

impl Wait {
    fn new(samples: usize) -> Self {
        Self {
            held: vec![0.0; samples],
            at: 0,
        }
    }

    // Puts `x` in and gives back what went in as long ago as this
    // is long. With no length it gives `x` back.
    #[inline(always)]
    fn swap(&mut self, x: f64) -> f64 {
        if self.held.is_empty() {
            return x;
        }
        let out = std::mem::replace(&mut self.held[self.at], x);
        self.at += 1;
        if self.at == self.held.len() {
            self.at = 0;
        }
        out
    }

    fn reset(&mut self) {
        self.held.fill(0.0);
        self.at = 0;
    }
}

// The mean of the last so many samples, kept as a running sum: what
// comes in is added and what falls out the far end is taken off.
#[derive(Debug, Clone)]
struct Mean {
    last: Wait,
    sum: f64,
    over: f64,
}

impl Mean {
    fn new(samples: usize) -> Self {
        Self {
            last: Wait::new(samples),
            sum: 0.0,
            over: 1.0 / samples as f64,
        }
    }

    #[inline(always)]
    fn next(&mut self, x: f64) -> f64 {
        self.sum += x - self.last.swap(x);
        self.sum * self.over
    }

    fn reset(&mut self) {
        self.last.reset();
        self.sum = 0.0;
    }
}

// The most of the last so many numbers, at a cost that does not grow
// with how many: a queue of the ones that could still be the most,
// each smaller than the one before it, so a new number sweeps away
// every one it beats and the oldest falls out when its time is up.
#[derive(Debug, Clone)]
struct Most {
    queue: Vec<(f32, usize)>,
    head: usize,
    held: usize,
}

impl Most {
    fn new(window: usize) -> Self {
        Self {
            queue: vec![(0.0, 0); window.max(1)],
            head: 0,
            held: 0,
        }
    }

    #[inline(always)]
    fn next(&mut self, x: f32, now: usize) -> f32 {
        let room = self.queue.len();
        // The oldest leaves first, so there is always room.
        if self.held > 0 && self.queue[self.head].1 + room <= now {
            self.head = if self.head + 1 == room {
                0
            } else {
                self.head + 1
            };
            self.held -= 1;
        }
        // Where the newest in the queue is, and where the next goes:
        // kept by stepping, since dividing to wrap round would cost
        // more than everything else here.
        let mut back = self.head + self.held;
        if back >= room {
            back -= room;
        }
        while self.held > 0 {
            let newest = if back == 0 { room - 1 } else { back - 1 };
            if self.queue[newest].0 > x {
                break;
            }
            back = newest;
            self.held -= 1;
        }
        self.queue[back] = (x, now);
        self.held += 1;
        self.queue[self.head].0
    }

    fn reset(&mut self) {
        self.head = 0;
        self.held = 0;
    }
}

// A band's share for the strikes, made early and smooth. The most
// the share will be over the time a band opens early, then the mean
// of that over the time it takes to open: a share that jumps up
// comes out as a ramp that is there in full before the jump, and one
// that drops comes out held to the drop and ramping down after it.
// It is never under the share itself at the sample it belongs to.
#[derive(Debug, Clone)]
struct Opening {
    most: Most,
    last: Vec<f32>,
    at: usize,
    sum: f64,
    // How many of the numbers the mean is over are not nothing: at
    // none, the sum is nothing exactly, whatever rounding left.
    some: usize,
    wait: Wait,
    // How many shares in a row have been nothing, and how many it
    // takes for nothing to be all that is kept here.
    shut: usize,
    empty: usize,
}

impl Opening {
    // `early` samples open in full ahead of the share, `ramp` more
    // to get there, in a split `late` samples late.
    fn new(early: usize, ramp: usize, late: usize) -> Self {
        Self {
            most: Most::new(early + ramp + 1),
            last: vec![0.0; ramp + 1],
            at: 0,
            sum: 0.0,
            some: 0,
            wait: Wait::new(late - early - ramp),
            shut: 0,
            empty: late + ramp + 2,
        }
    }

    #[inline(always)]
    fn next(&mut self, share: f32, now: usize) -> f32 {
        // A band that has been shut for as long as it remembers holds
        // only nothings, wherever they are kept, and most bands are
        // shut most of the time.
        if share > 0.0 {
            self.shut = 0;
        } else if self.shut > self.empty {
            return 0.0;
        } else {
            self.shut += 1;
        }
        let most = self.most.next(share, now);
        let gone = std::mem::replace(&mut self.last[self.at], most);
        self.at = if self.at + 1 == self.last.len() {
            0
        } else {
            self.at + 1
        };
        self.some = self.some + (most > 0.0) as usize - (gone > 0.0) as usize;
        self.sum = if self.some == 0 {
            0.0
        } else {
            self.sum + most as f64 - gone as f64
        };
        let mean = (self.sum / self.last.len() as f64).clamp(0.0, 1.0);
        self.wait.swap(mean) as f32
    }

    fn reset(&mut self) {
        self.most.reset();
        self.last.fill(0.0);
        self.at = 0;
        self.sum = 0.0;
        self.some = 0;
        self.shut = 0;
        self.wait.reset();
    }
}

// One crossover: two running means that smooth what the crossover
// above it already smoothed, and a wait that brings the result level
// in time with the lowest crossover's.
#[derive(Debug, Clone)]
struct Rung {
    means: [Mean; 2],
    level: Wait,
}

// One side's sound through every crossover: the bands the shares
// are applied to. Any sound put through it with the shares the split
// worked out comes out split as the split's own sound was, which is
// how the tests know what of each thing in a mixture went where.
#[derive(Debug, Clone)]
struct Ladder {
    // The crossovers, from the top down.
    rungs: Vec<Rung>,
    // The sound itself, as late as the lowest rung.
    dry: Wait,
    // What each rung let through at the last sample, as soon as it was
    // known: each ahead of what leaves by as much as it has still to wait.
    early: [f64; MOST],
}

impl Ladder {
    fn new(plans: &[Plan], late: usize) -> Self {
        Self {
            rungs: plans
                .iter()
                .map(|rung| Rung {
                    means: [Mean::new(rung.means[0]), Mean::new(rung.means[1])],
                    level: Wait::new(late - rung.late),
                })
                .collect(),
            dry: Wait::new(late),
            early: [0.0; MOST],
        }
    }

    // The sound, late, and how much of it the shares send to the
    // strikes.
    //
    // The top band is the sound less the first smoothing of it; each
    // band under is one smoothing less the next; the lowest is the
    // last smoothing. Added up they are the sound, whatever the
    // smoothings are. So with a share for each band, the strikes are
    // the top band's share of the sound, and at each rung the
    // difference between the shares either side of it, times what
    // the rung lets through.
    #[inline(always)]
    fn next(&mut self, x: f64, shares: &[f32; MOST]) -> (f64, f64) {
        let dry = self.dry.swap(x);
        let mut strikes = shares[0] as f64 * dry;
        let mut smooth = x;
        for (r, rung) in self.rungs.iter_mut().enumerate() {
            let once = rung.means[0].next(smooth);
            smooth = rung.means[1].next(once);
            self.early[r] = smooth;
            let level = rung.level.swap(smooth);
            strikes += (shares[r + 1] - shares[r]) as f64 * level;
        }
        (dry, strikes)
    }

    // The sound, late, and each of its bands from the top down:
    // added up they are the sound. A fitted split takes them abreast
    // (`Ladders`); this is what each of its lanes is held to.
    #[cfg(test)]
    fn bands(&mut self, x: f64, bands: &mut [f64; MOST]) -> f64 {
        let dry = self.dry.swap(x);
        let (mut above, mut smooth) = (dry, x);
        for (r, rung) in self.rungs.iter_mut().enumerate() {
            let once = rung.means[0].next(smooth);
            smooth = rung.means[1].next(once);
            let level = rung.level.swap(smooth);
            bands[r] = above - level;
            above = level;
        }
        bands[self.rungs.len()] = above;
        dry
    }

    fn reset(&mut self) {
        for rung in &mut self.rungs {
            rung.means[0].reset();
            rung.means[1].reset();
            rung.level.reset();
        }
        self.dry.reset();
    }
}

// What is kept for several sounds at once, abreast: the same waits,
// means and crossovers as one sound's, the numbers in each place side
// by side. Each sound goes through as it would alone, to the last bit;
// what is saved is keeping the place, which costs more than the sums.
#[derive(Debug, Clone)]
struct Waits<const N: usize> {
    held: Vec<[f64; N]>,
    at: usize,
}

impl<const N: usize> Waits<N> {
    fn new(samples: usize) -> Self {
        Self {
            held: vec![[0.0; N]; samples],
            at: 0,
        }
    }

    #[inline(always)]
    fn swap(&mut self, x: [f64; N]) -> [f64; N] {
        if self.held.is_empty() {
            return x;
        }
        let out = std::mem::replace(&mut self.held[self.at], x);
        self.at += 1;
        if self.at == self.held.len() {
            self.at = 0;
        }
        out
    }

    fn reset(&mut self) {
        self.held.fill([0.0; N]);
        self.at = 0;
    }
}

#[derive(Debug, Clone)]
struct Means<const N: usize> {
    last: Waits<N>,
    sum: [f64; N],
    over: f64,
}

impl<const N: usize> Means<N> {
    fn new(samples: usize) -> Self {
        Self {
            last: Waits::new(samples),
            sum: [0.0; N],
            over: 1.0 / samples as f64,
        }
    }

    #[inline(always)]
    fn next(&mut self, x: [f64; N]) -> [f64; N] {
        let gone = self.last.swap(x);
        for lane in 0..N {
            self.sum[lane] += x[lane] - gone[lane];
        }
        self.sum.map(|sum| sum * self.over)
    }

    fn reset(&mut self) {
        self.last.reset();
        self.sum = [0.0; N];
    }
}

#[derive(Debug, Clone)]
struct Rungs<const N: usize> {
    means: [Means<N>; 2],
    level: Waits<N>,
}

#[derive(Debug, Clone)]
struct Ladders<const N: usize> {
    rungs: Vec<Rungs<N>>,
    dry: Waits<N>,
}

impl<const N: usize> Ladders<N> {
    fn new(plans: &[Plan], late: usize) -> Self {
        Self {
            rungs: plans
                .iter()
                .map(|rung| Rungs {
                    means: [Means::new(rung.means[0]), Means::new(rung.means[1])],
                    level: Waits::new(late - rung.late),
                })
                .collect(),
            dry: Waits::new(late),
        }
    }

    // `Ladder::bands` for each sound: band `r` of sound `lane` is
    // `bands[r][lane]`.
    #[inline(always)]
    fn bands(&mut self, x: [f64; N], bands: &mut [[f64; N]; MOST]) -> [f64; N] {
        let dry = self.dry.swap(x);
        let (mut above, mut smooth) = (dry, x);
        for (r, rung) in self.rungs.iter_mut().enumerate() {
            let once = rung.means[0].next(smooth);
            smooth = rung.means[1].next(once);
            let level = rung.level.swap(smooth);
            for lane in 0..N {
                bands[r][lane] = above[lane] - level[lane];
            }
            above = level;
        }
        bands[self.rungs.len()] = above;
        dry
    }

    fn reset(&mut self) {
        for rung in &mut self.rungs {
            rung.means[0].reset();
            rung.means[1].reset();
            rung.level.reset();
        }
        self.dry.reset();
    }
}

// The sound's two sides and each key's: the lanes of the ladders a
// fitted split runs abreast.
const ABREAST: usize = 2 + 2 * TRANSIENT_KEYS;

// How long a band's power is taken over, and how long its share takes
// to open.
const WATCHED_S: f64 = 0.001;
// What is new in a band is no strike while it is this far under the
// sound's own power there: it is what a foretelling got slightly wrong
// of a note that is going on.
const MISTOLD: f64 = 0.01;
// How many times what a band held it has to hold before any of it is
// the strike's. Once would be the whole of what stands over, and a
// band that wobbles stands over what it held half the time.
const OVER_HELD: f64 = 2.0;
// How sure the reading has to be that something is striking for a
// band to be taken at its own word.
const SURE: f32 = 0.5;

// The split's own bands, watched at the crossovers themselves.
//
// A reading has to wait for a few of a band's wobbles before it can
// say how much of the band is new, and a hit is loudest before it has.
// But a crossover high up is done with the sound some milliseconds
// before the lowest one is, and what it let through waits for that
// one. So each band is looked at while it waits, and its share is
// there in full when the hit leaves. This cannot tell a strike from a
// wobble, and does not try: the reading says whether anything is
// striking, and this how much of each band that is.
#[derive(Debug, Clone)]
struct Watch {
    // What lies over each crossover, kept until the crossover has it
    // too, on each side.
    above: [Vec<Wait>; 2],
    power: Vec<Mean>,
    opens: Vec<Opening>,
    bands: usize,
    // Each band's power: up at once, and down no faster than the dip
    // of the slowest wave in it.
    now: [f64; MOST],
    fall: [f64; MOST],
    // What it held a while ago, and how strong the sound itself was
    // there, notes and all.
    held: [f64; MOST],
    whole: [f64; MOST],
    pace: f64,
    rate: f64,
}

impl Watch {
    fn new(rate: f64, plans: &[Plan], late: usize) -> Self {
        let bands = plans.len() + 1;
        let over = ((WATCHED_S * rate).round() as usize).max(1);
        let above = || {
            let mut before = 0;
            plans
                .iter()
                .map(|rung| Wait::new(rung.late - std::mem::replace(&mut before, rung.late)))
                .collect::<Vec<_>>()
        };
        let mut watch = Self {
            above: [above(), above()],
            power: (0..bands).map(|_| Mean::new(over)).collect(),
            opens: (0..bands)
                .map(|band| {
                    let known = plans[band.min(plans.len() - 1)].late;
                    // The lowest is known only as it leaves, and opens
                    // as it goes.
                    Opening::new(0, over, (late - known).max(over))
                })
                .collect(),
            bands,
            now: [0.0; MOST],
            fall: std::array::from_fn(|band| {
                let low = plans.get(band).map_or(0.0, |rung| rung.hz);
                let wave = (1.5 / low.max(1.0)).clamp(WATCHED_S, 6.0 * WATCHED_S);
                (1.0 / (wave * rate)).min(1.0)
            }),
            held: [0.0; MOST],
            whole: [0.0; MOST],
            pace: 0.0,
            rate,
        };
        watch.set(&TransientShape::default());
        watch
    }

    fn set(&mut self, shape: &TransientShape) {
        let length = shape.length_ms.clamp(0.1, 1000.0) as f64 * 0.001;
        self.pace = (1.0 / (length * self.rate)).min(1.0);
    }

    fn reset(&mut self) {
        for above in self.above.iter_mut().flatten() {
            above.reset();
        }
        for power in &mut self.power {
            power.reset();
        }
        for opening in &mut self.opens {
            opening.reset();
        }
        self.now = [0.0; MOST];
        self.held = [0.0; MOST];
        self.whole = [0.0; MOST];
    }

    // Each band's share for the strikes at the next sample to leave.
    // `fed` is what the crossovers were just fed, `whole` the power of
    // the sound itself in each band, and `sure` how surely the reading
    // says something is striking.
    #[inline(always)]
    fn next(
        &mut self,
        fed: [f64; 2],
        sides: &[Ladder; 2],
        whole: &[f64; MOST],
        sure: f32,
        at: usize,
    ) -> [f32; MOST] {
        let mut power = [0.0f64; MOST];
        for ((waits, side), fed) in self.above.iter_mut().zip(sides).zip(fed) {
            let mut above = fed;
            for (band, wait) in waits.iter_mut().enumerate() {
                let under = side.early[band];
                power[band] += (wait.swap(above) - under).powi(2);
                above = under;
            }
            power[self.bands - 1] += above * above;
        }
        let floor = BESIDE_THE_REST * whole[..self.bands].iter().sum::<f64>() + NOTHING;
        let sure = (sure / SURE).min(1.0) as f64;
        let mut share = [0.0f32; MOST];
        for (band, opening) in self.opens.iter_mut().enumerate() {
            let power = self.power[band].next(power[band]).max(0.0);
            let now = power.max(self.now[band] + self.fall[band] * (power - self.now[band]));
            self.now[band] = now;
            self.whole[band] += self.pace * (whole[band] - self.whole[band]);
            let held = self.held[band] + MISTOLD * self.whole[band].min(whole[band]) + floor;
            // What it held is let down quickly, and up more slowly
            // while something stands over it.
            let (over, pace) = if now > held {
                (1.0 - OVER_HELD * held / now, 0.5 * self.pace)
            } else {
                (0.0, (3.0 * self.pace).min(1.0))
            };
            self.held[band] += pace * (now - self.held[band]);
            share[band] = opening.next((sure * over.max(0.0)) as f32, at);
        }
        share
    }
}

// The plan of one rung: its two means' lengths, how late everything
// down to it is, and the pitch it passes half of.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Plan {
    means: [usize; 2],
    late: usize,
    hz: f64,
}

// The crossovers that fit in `budget` samples, from the top down.
//
// Each is the sound smoothed until half of the crossover's pitch is
// left. Smoothing by running means has no ringing at all, before or
// after: a click comes out as one smooth bump. And of all smoothings
// it is the one that spreads a sound least in time for how sharply
// it parts pitch (a few means in a row are near enough a Gaussian),
// which is why a few milliseconds reach as low as they do. Each rung
// smooths the rung above it, so the low ones cost two means each
// and not their whole length again.
fn plan(rate: f64, centres: &[f64], budget: usize) -> Vec<Plan> {
    let mut rungs: Vec<Plan> = Vec::new();
    let (mut spread, mut late) = (0.0f64, 0usize);
    // Between each pair of the reading's bands, from the top.
    for pair in centres.windows(2).rev() {
        let hz = hz_at((steps(pair[0]) + steps(pair[1])) / 2.0);
        if rungs.last().is_some_and(|above| hz > above.hz / APART) {
            continue;
        }
        let want = (HALF_AT * rate / hz).powi(2) - spread;
        // Two means of two samples spread it by a half: less than
        // that cannot be had.
        if want < 0.4 {
            continue;
        }
        // Two means alike, or two samples apart, whose spread
        // together is nearest what is wanted. Alike, what they let
        // through far above the crossover is 50 dB down; one long
        // mean alone is quicker and lets through 20 dB more.
        let mut best: Option<(f64, [usize; 2])> = None;
        for long in 2..=(12.0 * want).sqrt() as usize + 3 {
            for short in [long, long - 2] {
                if short < 1 {
                    continue;
                }
                let has = ((long * long - 1) + (short * short - 1)) as f64 / 12.0;
                let out = (has - want).abs();
                if best.is_none_or(|(least, _)| out < least) {
                    best = Some((out, [long, short]));
                }
            }
        }
        let Some((_, means)) = best else { continue };
        let takes = (means[0] + means[1] - 2) / 2;
        if late + takes > budget {
            break;
        }
        late += takes;
        spread += ((means[0] * means[0] - 1) + (means[1] * means[1] - 1)) as f64 / 12.0;
        rungs.push(Plan {
            means,
            late,
            hz: HALF_AT * rate / spread.sqrt(),
        });
    }
    rungs
}

// The most bands there can be: one more than the crossovers, which
// are fewer than the reading's bands.
const MOST: usize = TRANSIENT_BANDS;

/// A sound heard alongside that says where the strikes are: the
/// drums of a mix, say, sent to the side input of whatever is
/// working on the whole mix.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum TransientKey {
    /// The key is only a hint of when and where. A band gives the
    /// strikes no more than the key's own strike would be of it, were
    /// the key in the sound at the level given. Nothing of the key
    /// itself reaches either part. What the hint points at is taken
    /// bed and all, so this is no cleaner than the bands are narrow.
    Hint([f32; 2]),
    /// The key is in the sound, sample for sample, as the drums are
    /// in a mix they were summed into with nothing after. Its own
    /// strikes are the strikes, and the rest is the sound less
    /// those: nothing else in the sound can come with them. Given a
    /// key that is not in the sound like that, the rest will hold
    /// the key's strikes upside down.
    Within([f32; 2]),
}

// How long the one quick gain for all fitted keys looks back: 3 ms.
// On the owner's busses through a chain of the tests' own, 1 to 10
// ms all did within a decibel of each other, and 30 ms a decibel
// worse.
const QUICK_S: f64 = 0.003;

// How long back "how much of a band the keys are" is taken over.
const OF_LATE_S: f64 = 0.3;

// And how far it may go: a squeeze of 12 dB, or 3.5 dB the other
// way.
const SQUEEZED: [f64; 2] = [0.25, 1.5];

// How strongly the quick gain is held to one by what else is in the
// sound.
const HOLDS: f64 = 1.0;

// How long each key's own quick gain looks back. Longer than the one
// for all keys, since it has to tell two keys in one band apart: a
// kick and the bass note under it are a wave or two each in this
// long.
const EACH_S: f64 = 0.02;

// What keys that are fitted to the sound need: for each a reading of
// its own, its own bands on each side, and an opening and a gain for
// each band; and the fit.
#[derive(Debug, Clone)]
struct Fitted {
    readings: [Transients; TRANSIENT_KEYS],
    // The sound's ladders and each key's, abreast: the sound's two
    // sides, then each key's two.
    ladders: Ladders<ABREAST>,
    opens: [Vec<Opening>; TRANSIENT_KEYS],
    gains: [[f32; MOST]; TRANSIENT_KEYS],
    fit: Fit,
    // How far ahead of the sound each key arrives, or behind it,
    // and each key kept back as far as it might be ahead: rings.
    lags: [Lag; TRANSIENT_KEYS],
    early: [[Vec<f32>; 2]; TRANSIENT_KEYS],
    early_at: usize,
    // Each key as it sits in the sound, at the sample now leaving.
    sits: [[f32; 2]; TRANSIENT_KEYS],
    // Each key's own strikes as they sit there, and the one quick
    // gain they and the keys were last given.
    struck: [[f32; 2]; TRANSIENT_KEYS],
    squeeze: f32,
    // Each key's own quick gain, and how fast its sums forget.
    squeezes: [f64; TRANSIENT_KEYS],
    each: f64,
    // Whether each key's strikes are worked out (`strikes_of`).
    wants: [bool; TRANSIENT_KEYS],
    // Whether any of this has been touched since it was last clear.
    used: bool,
    // For the one quick gain: each band's sums, and how fast the
    // quick ones and the slow ones forget.
    quickly: [Quickly; MOST],
    quick: f64,
    slow: f64,
}

// One band's sums for the quick gain. Over the last few
// milliseconds: how the keys as fitted, all together, have gone
// with the band's sound, how strong they were, and how strong what
// is not them was. Over the last third of a second: how strong the
// keys and what is not them have been, which says how much of the
// band the keys are.
//
// And for each key's own quick gain, over a little longer: how each
// key as fitted has gone with the band's sound, how strong each was,
// how the two have gone with each other, and how strong what is
// neither was.
#[derive(Debug, Clone, Copy, Default)]
struct Quickly {
    goes: f64,
    is: f64,
    beside: f64,
    keys: f64,
    others: f64,
    each_goes: [f64; TRANSIENT_KEYS],
    each_is: [f64; TRANSIENT_KEYS],
    together: f64,
    each_beside: f64,
}

#[derive(Debug, Clone)]
pub struct TransientSplit {
    reading: Transients,
    // What of the sound could be foretold from what it had been
    // doing: the notes already sounding. It is taken off before
    // the sound is split, so that a strike is parted from what is
    // new and not from the whole.
    ongoing: Ongoing,
    foretells: bool,
    // A second reading, of what is new. The first, of the sound
    // itself, says where and when something strikes; this one says
    // how much of each band the strike is, now that the notes it
    // fell on are out of the way. What is new is not read for
    // strikes of its own: what is left of a note that is still
    // being learned wobbles, and a wobble is not a strike.
    news: Transients,
    // A reading of the key, where there is one: a sound heard
    // alongside that says where the strikes are.
    key: Transients,
    // The sound itself, as late as the split.
    held: [Wait; 2],
    // The highest the sound reaches within the split's lateness
    // either side of the sample now leaving, on each side: neither
    // part is let stand over it.
    tops: [Most; 2],
    // In the tests, two things in the sound can be followed through
    // the split, each in bands of its own.
    #[cfg(test)]
    others: [Ladder; 2],
    late: usize,
    // The bands, for each side.
    sides: [Ladder; 2],
    // Which of the split's bands each of the reading's bands is in.
    within: [usize; TRANSIENT_BANDS],
    bands: usize,
    // Each band's share for the strikes, opened early and smoothly.
    opens: Vec<Opening>,
    now: usize,
    gains: [f32; MOST],
    fitted: Fitted,
    // The split's own bands, watched as they wait to leave, and the
    // share of each that says is the strike.
    watch: Watch,
    watched: [f32; MOST],
}

impl TransientSplit {
    /// A split that is no later than `within_ms`. The longer it may
    /// wait, the lower down it can tell one band from the next.
    pub fn new(rate: f32, within_ms: f32) -> Self {
        let reading = Transients::new(rate);
        let centres: Vec<f64> = (0..TRANSIENT_BANDS)
            .map(|b| reading.centre(b) as f64)
            .collect();
        let budget = (within_ms.max(0.0) as f64 * 0.001 * rate as f64) as usize;
        let mut plans = plan(rate as f64, &centres, budget);
        if plans.len() < FEWEST {
            // Asked for less than the top few take, it takes them.
            plans = plan(rate as f64, &centres, usize::MAX);
            plans.truncate(FEWEST);
        }
        let late = plans.last().map_or(0, |low| low.late);
        let bands = plans.len() + 1;
        let mut within = [0; TRANSIENT_BANDS];
        for (b, centre) in centres.iter().enumerate() {
            within[b] = plans.iter().filter(|rung| rung.hz >= *centre).count();
        }
        // A band opens ahead of its strike, for two reasons. The
        // band's own smoothing has spread the strike a little before
        // itself, so the band opens gradually over half the
        // smoothing's wait. And the reading takes a moment to notice
        // a strike, the longer the lower the band, so the band is
        // open in full that long before the reading says so, as far
        // as the split's own wait allows. What is let through early
        // is only what was new in a band about to strike: the notes
        // already sounding there have been foretold and taken out.
        let opens: Vec<Opening> = (0..bands)
            .map(|band| {
                let spread = plans[band.min(plans.len() - 1)].late.div_ceil(2);
                let ramp = spread.clamp(1, late.div_ceil(2));
                let lowest = within.iter().position(|of| *of == band);
                let follows = lowest.map_or(0.0, |b| reading.follows_in(b) * rate);
                let notices = (NOTICES * follows as f64) as usize;
                Opening::new(notices.min(late - ramp), ramp, late)
            })
            .collect();
        // Each band's top, for the fit: the top band's is as high
        // as there is.
        let tops: Vec<f64> = std::iter::once(rate as f64 / 2.0)
            .chain(plans.iter().map(|rung| rung.hz))
            .collect();
        let fitted = Fitted {
            readings: std::array::from_fn(|_| Transients::new(rate)),
            ladders: Ladders::new(&plans, late),
            opens: std::array::from_fn(|_| opens.clone()),
            gains: [[0.0; MOST]; TRANSIENT_KEYS],
            fit: Fit::new(rate as f64, &tops),
            lags: std::array::from_fn(|_| Lag::new(rate as f64)),
            early: {
                let ring = Lag::new(rate as f64).most() + 1;
                std::array::from_fn(|_| [vec![0.0; ring], vec![0.0; ring]])
            },
            early_at: 0,
            sits: [[0.0; 2]; TRANSIENT_KEYS],
            struck: [[0.0; 2]; TRANSIENT_KEYS],
            squeeze: 1.0,
            squeezes: [1.0; TRANSIENT_KEYS],
            each: 1.0 / (EACH_S * rate as f64),
            wants: [true; TRANSIENT_KEYS],
            used: false,
            quickly: [Quickly::default(); MOST],
            quick: 1.0 / (QUICK_S * rate as f64),
            slow: 1.0 / (OF_LATE_S * rate as f64),
        };
        Self {
            fitted,
            watched: [0.0; MOST],
            watch: Watch::new(rate as f64, &plans, late),
            ongoing: Ongoing::new(
                rate,
                &std::array::from_fn(|b| reading.centre(b)),
                2 + OTHERS,
                2,
            ),
            foretells: true,
            news: {
                let mut news = Transients::new(rate);
                news.forgets(8.0);
                news
            },
            key: Transients::new(rate),
            held: [Wait::new(late), Wait::new(late)],
            tops: [Most::new(2 * late + 1), Most::new(2 * late + 1)],
            #[cfg(test)]
            others: [Ladder::new(&plans, late), Ladder::new(&plans, late)],
            reading,
            late,
            sides: [Ladder::new(&plans, late), Ladder::new(&plans, late)],
            within,
            bands,
            opens,
            now: 0,
            gains: [0.0; MOST],
        }
    }

    /// How many samples late both parts are.
    pub fn latency(&self) -> usize {
        self.late
    }

    /// How many bands the sound is split in.
    pub fn bands(&self) -> usize {
        self.bands
    }

    /// The share of band `index`, counted from the top, that went to
    /// the strikes at the last sample.
    pub fn gain(&self, index: usize) -> f32 {
        self.gains[index]
    }

    /// The reading the split is steered by, which is `latency()`
    /// samples ahead of the parts. With fitted keys (`next_fitted`)
    /// the split is steered by the keys' own readings and this one
    /// is not taken: it stays as it last was.
    pub fn reading(&self) -> &Transients {
        &self.reading
    }

    pub fn set(&mut self, shape: &TransientShape) {
        self.reading.set(shape);
        self.news.set(shape);
        self.key.set(shape);
        self.watch.set(shape);
        for reading in &mut self.fitted.readings {
            reading.set(shape);
        }
    }

    pub fn reset(&mut self) {
        self.reading.reset();
        for side in &mut self.sides {
            side.reset();
        }
        self.ongoing.reset();
        self.news.reset();
        self.key.reset();
        for held in &mut self.held {
            held.reset();
        }
        for top in &mut self.tops {
            top.reset();
        }
        #[cfg(test)]
        for other in &mut self.others {
            other.reset();
        }
        for opening in &mut self.opens {
            opening.reset();
        }
        self.watch.reset();
        self.watched = [0.0; MOST];
        self.now = 0;
        self.gains = [0.0; MOST];
        // What fitted keys need is cleared only if keys have been
        // fitted since it was last clear: a plugin that takes none
        // does not pay for it at every reset, which has to fit in a
        // small buffer.
        if self.fitted.used {
            for reading in &mut self.fitted.readings {
                reading.reset();
            }
            self.fitted.ladders.reset();
            for opening in self.fitted.opens.iter_mut().flatten() {
                opening.reset();
            }
            self.fitted.gains = [[0.0; MOST]; TRANSIENT_KEYS];
            self.fitted.fit.reset();
            for lag in &mut self.fitted.lags {
                lag.reset();
            }
            for ring in self.fitted.early.iter_mut().flatten() {
                ring.fill(0.0);
            }
            self.fitted.early_at = 0;
            self.fitted.sits = [[0.0; 2]; TRANSIENT_KEYS];
            self.fitted.struck = [[0.0; 2]; TRANSIENT_KEYS];
            self.fitted.squeeze = 1.0;
            self.fitted.squeezes = [1.0; TRANSIENT_KEYS];
            self.fitted.quickly = [Quickly::default(); MOST];
            self.fitted.used = false;
        }
    }

    // Each band's share by what is new in the sound, given how surely
    // something is striking. A band of the split is one or more of
    // the reading's: its share is theirs, each by its power. What is
    // new says where the strike is and how much of each band it is,
    // since it can see the strike in bands where the sound itself
    // shows only the note the strike fell on.
    #[inline(always)]
    fn by_what_is_new(&self, sure: f32) -> [f32; MOST] {
        let (mut of, mut all) = ([0.0f64; MOST], [0.0f64; MOST]);
        for b in 0..TRANSIENT_BANDS {
            let power = self.news.power(b);
            let share = sure.min(self.news.part(b));
            of[self.within[b]] += power * share as f64;
            all[self.within[b]] += power;
        }
        let mut share = [0.0f32; MOST];
        for band in 0..self.bands {
            if all[band] > 0.0 {
                share[band] = (of[band] / all[band]) as f32;
            }
        }
        share
    }

    // Each band's share by a key: so much of `whole`'s power in the
    // band as the key's strike is, and no more than the key has.
    #[inline(always)]
    fn by_the_key(&self, whole: &Transients) -> [f32; MOST] {
        let (mut of, mut all) = ([0.0f64; MOST], [0.0f64; MOST]);
        for b in 0..TRANSIENT_BANDS {
            let power = whole.power(b);
            of[self.within[b]] += self.key.power(b).min(power) * self.key.part(b) as f64;
            all[self.within[b]] += power;
        }
        let mut share = [0.0f32; MOST];
        for band in 0..self.bands {
            if all[band] > 0.0 {
                share[band] = (of[band] / all[band]) as f32;
            }
        }
        share
    }

    // The most open any band of a reading is: how surely it says
    // something is striking.
    #[inline(always)]
    fn sure(of: &Transients) -> f32 {
        (0..TRANSIENT_BANDS).fold(0.0, |most, b| most.max(of.open(b)))
    }

    // Each band's share for the strikes at the sample now leaving.
    // `key` is whether a key is striking and whether it is within
    // the sound, where there is a key.
    #[inline(always)]
    fn steer(&mut self, striking: bool, key: Option<(bool, bool)>) {
        let share = match key {
            // The sound itself says whether anything is striking.
            None if striking => self.by_what_is_new(Self::sure(&self.reading)),
            // The key's own strikes. While the key strikes anywhere,
            // every band of it is the strike, as with a fitted key:
            // in the key itself there is nothing else for a band to
            // hold, and its low bands cannot be seen to rise in
            // time.
            Some((true, true)) => {
                let mut share = [0.0; MOST];
                share[..self.bands].fill(Self::sure(&self.key));
                share
            }
            // A hint says when and where, in place of the sound's
            // own reading. How much is what is new, as without a
            // key, or what the key's strike would be of the band
            // were it in the sound, whichever is more.
            Some((true, false)) => {
                let (new, keys) = (
                    self.by_what_is_new(Self::sure(&self.key)),
                    self.by_the_key(&self.reading),
                );
                std::array::from_fn(|band| new[band].max(keys[band]))
            }
            _ => [0.0; MOST],
        };
        for (band, opening) in self.opens.iter_mut().enumerate() {
            self.gains[band] = opening.next(share[band], self.now);
        }
        self.now += 1;
    }

    pub fn next(&mut self, left: f32, right: f32) -> TransientParts {
        self.step(left, right, [0.0; 2]).0
    }

    /// The same, steered by a key. Going from one kind of key to
    /// another, or to none, is a jump in what the bands are fed:
    /// `reset` first.
    pub fn next_keyed(&mut self, left: f32, right: f32, key: TransientKey) -> TransientParts {
        self.step_keyed(left, right, Some(key), [0.0; 2]).0
    }

    // One sample of the sound, and of two things in it that are
    // followed through it (silence, outside the tests): the two
    // parts, and how much of each thing went to the strikes.
    /// One sample of both sides in, with keys that are in the sound
    /// but changed on the way into it, as the drums sent to a side
    /// input are not the drums in the mix: softer or louder, toned,
    /// squeezed with whatever else they were squeezed with. Each key
    /// is fitted to the sound, band by band, and its own strikes, as
    /// they sit in the sound, are the strikes. Nothing else in the
    /// sound can come with them but by the fit's mistakes.
    ///
    /// Nobody says which key is the drums. Each key's own reading
    /// says when it strikes, so a key that only holds notes gives no
    /// strikes and still helps: fitted beside the drums, it keeps a
    /// kick from being taken for some of the bass that starts with
    /// it. A key not in use is given as silence. The same delay as
    /// `next`.
    pub fn next_fitted(
        &mut self,
        left: f32,
        right: f32,
        keys: [[f32; 2]; TRANSIENT_KEYS],
    ) -> TransientParts {
        let sound = [left, right];
        // The sound's own reading is not taken: with fitted keys it
        // is the keys' readings that say what strikes, and a reading
        // nothing steers by cost a seventh of the whole.
        let fitted = &mut self.fitted;
        fitted.used = true;
        // A key that arrives ahead of the sound is kept back until
        // the sound has caught up with it. One that arrives behind
        // cannot be made up for without making the sound wait: it
        // is said to be late (`key_lag`) and fitted as far as the
        // taps reach.
        let mut keys = keys;
        let mut moved = false;
        for (key, heard) in keys.iter_mut().enumerate() {
            let now = [sound[0] as f64, sound[1] as f64];
            moved |= fitted.lags[key].next(now, [heard[0] as f64, heard[1] as f64]);
            let ring = fitted.early[key][0].len();
            let back = fitted.lags[key].found().clamp(0, ring as isize - 1) as usize;
            let from = if fitted.early_at >= back {
                fitted.early_at - back
            } else {
                fitted.early_at + ring - back
            };
            for (ring, heard) in fitted.early[key].iter_mut().zip(heard.iter_mut()) {
                ring[fitted.early_at] = *heard;
                *heard = ring[from];
            }
        }
        fitted.early_at = if fitted.early_at + 1 == fitted.early[0][0].len() {
            0
        } else {
            fitted.early_at + 1
        };
        if moved {
            // What was fitted was fitted to the key where it was.
            fitted.fit.reset();
            fitted.quickly = [Quickly::default(); MOST];
        }
        for (key, heard) in keys.iter().enumerate() {
            if !fitted.wants[key] {
                continue;
            }
            let reading = &mut fitted.readings[key];
            // While a key strikes anywhere, every band of it is the
            // strike. A kick's thump starts with its click, and its
            // low bands cannot be seen to rise for tens of
            // milliseconds; in the key itself there is nothing else
            // for a band to hold. That cannot be said of a mix,
            // where it was tried and brought the rest along.
            let mut share = [0.0f32; MOST];
            if reading.next(heard[0], heard[1]).most > 0.0 {
                share[..self.bands].fill(Self::sure(reading));
            }
            for (band, opening) in fitted.opens[key].iter_mut().enumerate() {
                fitted.gains[key][band] = opening.next(share[band], self.now);
            }
        }
        // The sound's bands and each key's, all through one ladder
        // abreast. The sound's own ladders are not used here: a split
        // is fitted or it is not.
        let mut lanes = [0.0f64; ABREAST];
        lanes[0] = sound[0] as f64;
        lanes[1] = sound[1] as f64;
        for (key, heard) in keys.iter().enumerate() {
            lanes[2 + 2 * key] = heard[0] as f64;
            lanes[3 + 2 * key] = heard[1] as f64;
        }
        let mut abreast = [[0.0f64; ABREAST]; MOST];
        let late = fitted.ladders.bands(lanes, &mut abreast);
        let dry = [late[0], late[1]];
        let mut of_sound = [[0.0f64; MOST]; 2];
        let mut of_keys = [[[0.0f64; MOST]; 2]; TRANSIENT_KEYS];
        for (band, lanes) in abreast.iter().enumerate().take(self.bands) {
            for side in 0..2 {
                of_sound[side][band] = lanes[side];
                for (key, of_key) in of_keys.iter_mut().enumerate() {
                    of_key[side][band] = lanes[2 + 2 * key + side];
                }
            }
        }
        let mut strikes = [0.0f64; 2];
        let mut sits = [[0.0f64; 2]; TRANSIENT_KEYS];
        let mut struck = [[0.0f64; 2]; TRANSIENT_KEYS];
        // The fit is a filter, found over most of a second. What
        // squeezes a mix moves in milliseconds, and moves everything
        // it squeezes together. So one more gain, for all the keys
        // as one: what would best have made the sound of them over
        // the last few milliseconds.
        //
        // It is summed band by band, each band's keys with that
        // band's sound and no other's. Over so short a time a bass
        // note in one band goes with a voice in another, a little,
        // by chance, and a gain worked out from the whole sound at
        // once wobbled with the voice and put it into the bass: the
        // owner heard it there. And a band counts for as much as the
        // keys have lately been of it, twice over, so the gain is
        // read where the keys are the sound and not where they are
        // under it.
        let (mut goes, mut is, mut beside) = (0.0f64, 0.0f64, 0.0f64);
        // With no key's strikes wanted there are none to squeeze, and
        // the one gain is not worked out.
        let striking = fitted.wants.iter().any(|wants| *wants);
        // And a gain for each key by itself, which is what a plugin
        // that asks what squeezed one key wants. The one gain for
        // all is the loudest key's: while a kick sounds it is the
        // kick's, and a kick's own fit was found on its hits, so it
        // reads nothing taken off them. The bass note under the kick
        // was fitted between the hits, and its own gain is what
        // shows the dip. Two keys in one band are told apart by
        // fitting both at once, held to one as the gain for all is.
        let (mut each_goes, mut each_is) = ([0.0f64; TRANSIENT_KEYS], [0.0f64; TRANSIENT_KEYS]);
        let (mut together, mut each_beside) = (0.0f64, 0.0f64);
        let was = fitted.squeezes;
        for band in 0..self.bands {
            let now = std::array::from_fn(|key| [of_keys[key][0][band], of_keys[key][1][band]]);
            let got = fitted
                .fit
                .next(band, &now, [of_sound[0][band], of_sound[1][band]]);
            let mut all = [0.0f64; 2];
            for key in 0..TRANSIENT_KEYS {
                for side in 0..2 {
                    sits[key][side] += got[key][side];
                    all[side] += got[key][side];
                }
                if fitted.wants[key] {
                    for side in 0..2 {
                        let hit = fitted.gains[key][band] as f64 * got[key][side];
                        struck[key][side] += hit;
                        strikes[side] += hit;
                    }
                }
            }
            let sums = &mut fitted.quickly[band];
            for side in 0..2 {
                let other = of_sound[side][band] - all[side];
                // The first side lets the sums fade; the second
                // adds to them.
                let (quick, slow) = if side == 0 {
                    (fitted.quick, fitted.slow)
                } else {
                    (0.0, 0.0)
                };
                if striking {
                    sums.goes += of_sound[side][band] * all[side] - quick * sums.goes;
                    sums.is += all[side] * all[side] - quick * sums.is;
                    sums.beside += other * other - quick * sums.beside;
                }
                sums.keys += all[side] * all[side] - slow * sums.keys;
                sums.others += other * other - slow * sums.others;
                // Each key's own: what is neither key is the sound
                // less each key at the gain it was last found to
                // have, so a key that is squeezed is not itself
                // taken for something else holding its gain to one.
                let each = if side == 0 { fitted.each } else { 0.0 };
                let mut neither = of_sound[side][band];
                for key in 0..TRANSIENT_KEYS {
                    let it = got[key][side];
                    neither -= was[key] * it;
                    sums.each_goes[key] += of_sound[side][band] * it - each * sums.each_goes[key];
                    sums.each_is[key] += it * it - each * sums.each_is[key];
                }
                sums.together += got[0][side] * got[1][side] - each * sums.together;
                sums.each_beside += neither * neither - each * sums.each_beside;
            }
            let of_it = sums.keys / (sums.keys + sums.others + f64::MIN_POSITIVE);
            let counts = of_it * of_it;
            goes += counts * sums.goes;
            is += counts * sums.is;
            beside += counts * sums.beside;
            for key in 0..TRANSIENT_KEYS {
                each_goes[key] += counts * sums.each_goes[key];
                each_is[key] += counts * sums.each_is[key];
            }
            together += counts * sums.together;
            each_beside += counts * sums.each_beside;
        }
        // The two gains that best make the sound of the two keys,
        // each held to one by what is neither.
        {
            let held = HOLDS * each_beside + f64::MIN_POSITIVE;
            let (a, d) = (each_is[0] + held, each_is[1] + held);
            let (x, y) = (each_goes[0] + held, each_goes[1] + held);
            let det = (a * d - together * together).max(f64::MIN_POSITIVE);
            fitted.squeezes = [
                ((x * d - together * y) / det).clamp(SQUEEZED[0], SQUEEZED[1]),
                ((a * y - together * x) / det).clamp(SQUEEZED[0], SQUEEZED[1]),
            ];
        }
        fitted.fit.turn();
        // Whatever else is in a band goes with the keys there a
        // little, by chance: the more of it there is beside them,
        // the nearer the gain is held to one.
        let held = HOLDS * beside + f64::MIN_POSITIVE;
        let squeeze = if striking {
            ((goes + held) / (is + held)).clamp(SQUEEZED[0], SQUEEZED[1])
        } else {
            1.0
        };
        for side in 0..2 {
            strikes[side] *= squeeze;
            for key in sits.iter_mut() {
                key[side] *= squeeze;
            }
        }
        fitted.sits = sits.map(|key| key.map(|x| x as f32));
        fitted.struck = struck.map(|key| key.map(|x| (x * squeeze) as f32));
        fitted.squeeze = squeeze as f32;
        let mut parts = TransientParts::default();
        for side in 0..2 {
            // A fit can be wrong, most of all while it is still
            // being found: neither part may stand over the sound
            // around it, as with no key.
            let top = self.tops[side].next(sound[side].abs(), self.now) as f64;
            let rest = (dry[side] - strikes[side])
                .clamp((dry[side] - top).max(-top), (dry[side] + top).min(top));
            parts.strikes[side] = (dry[side] - rest) as f32;
            parts.rest[side] = (dry[side] - parts.strikes[side] as f64) as f32;
        }
        self.now += 1;
        parts
    }

    /// How many samples ahead of the sound a fitted key was found
    /// to arrive: under nothing, behind it. A host does not always
    /// line a side input up with the main one. A key that is ahead
    /// is kept back by as much, and nothing more need be done. One
    /// that is behind is fitted only as far as the fit's taps
    /// reach, a sample or two where a hit's edge is, and the fix is
    /// the host's or the plugin's: to make the main input wait.
    /// Nothing until a lag is found, which takes a few hits; a key
    /// that only holds notes never says.
    pub fn key_lag(&self, key: usize) -> isize {
        self.fitted.lags[key].found()
    }

    /// A fitted key as it sits in the sound, at the sample `next_fitted`
    /// last gave: the whole of it, strikes and all else.
    pub fn fitted(&self, key: usize) -> [f32; 2] {
        self.fitted.sits[key]
    }

    /// The strikes of one fitted key as they sit in the sound, at
    /// the sample `next_fitted` last gave: the part of `fitted` that
    /// is that key's hits. The strikes `next_fitted` gives are every
    /// key's together, held under the sound's own top; these are one
    /// key's, as fitted, for a plugin that does something to one
    /// key's hits and not the other's.
    pub fn fitted_strikes(&self, key: usize) -> [f32; 2] {
        self.fitted.struck[key]
    }

    /// The one quick gain the fitted keys were last given: how much
    /// louder or quieter than they have sat in the sound over most
    /// of a second they sit in it over the last few milliseconds.
    /// It is what squeezed the mix, as far as the keys show it: one
    /// where nothing has, under it while something bites. Every
    /// fitted key and its strikes already carry it.
    pub fn squeeze(&self) -> f32 {
        self.fitted.squeeze
    }

    /// Whether one fitted key's strikes are worked out: on unless
    /// told otherwise. Off, the key is found whole and none of it
    /// strikes (`fitted_strikes` is nothing, and so are the strikes
    /// the split gives, as far as that key goes); its own reading and
    /// the openings of its bands are not kept, which is a third of
    /// what a key costs. With neither key's, the one quick gain is
    /// not worked out either and `squeeze` is one. Turned on again,
    /// the key's reading and openings start afresh.
    pub fn strikes_of(&mut self, key: usize, wanted: bool) {
        let fitted = &mut self.fitted;
        if wanted && !fitted.wants[key] {
            fitted.readings[key].reset();
            fitted.opens[key].iter_mut().for_each(Opening::reset);
        }
        if !wanted {
            fitted.gains[key] = [0.0; MOST];
        }
        fitted.wants[key] = wanted;
    }

    /// One fitted key's own quick gain: how much louder or quieter
    /// than it has sat in the sound over most of a second that key
    /// sits in it over the last 20 ms, with the other key allowed
    /// for. It is not applied to anything. A key that only strikes
    /// was fitted on its strikes, so its own gain says little of
    /// what is taken off them; a key that holds was fitted between
    /// another's strikes, and its gain falls as far as it is pulled
    /// down under them. So the key that holds is the one that shows
    /// what squeezes a mix.
    pub fn squeeze_of(&self, key: usize) -> f32 {
        self.fitted.squeezes[key] as f32
    }

    #[inline(always)]
    fn step(&mut self, left: f32, right: f32, others: [f32; 2]) -> (TransientParts, [f64; 2]) {
        self.step_keyed(left, right, None, others)
    }

    #[inline(always)]
    fn step_keyed(
        &mut self,
        left: f32,
        right: f32,
        key: Option<TransientKey>,
        others: [f32; 2],
    ) -> (TransientParts, [f64; 2]) {
        let sound = [left, right];
        // What is new: the sound less what was foretold for it.
        let new: [f64; 2] = std::array::from_fn(|side| {
            let foretold = if self.foretells {
                self.ongoing.foretold(side)
            } else {
                0.0
            };
            sound[side] as f64 - foretold
        });
        let striking = self.reading.next(left, right).most > 0.0;
        self.news.next(new[0] as f32, new[1] as f32);
        let key_striking = key.map(|key| {
            let (heard, within) = match key {
                TransientKey::Hint(heard) => (heard, false),
                TransientKey::Within(heard) => (heard, true),
            };
            (self.key.next(heard[0], heard[1]).most > 0.0, within)
        });
        self.steer(striking, key_striking);
        // What the bands are fed: what is new in the sound, or the
        // key itself where the key is in the sound.
        let fed = match key {
            Some(TransientKey::Within(heard)) => [heard[0] as f64, heard[1] as f64],
            _ => new,
        };
        // Whichever of the two sees more of a strike in a band.
        if key.is_none() {
            for (gain, watched) in self.gains.iter_mut().zip(self.watched) {
                *gain = gain.max(watched);
            }
        }
        let mut parts = TransientParts::default();
        for side in 0..2 {
            let (_, strikes) = self.sides[side].next(fed[side], &self.gains);
            let dry = self.held[side].swap(sound[side] as f64);
            // Neither part may stand over the sound around it. What
            // was foretold can be wrong: a note that stops as a hit
            // lands is foretold to go on, and would come back in the
            // rest where the sound no longer has it. So the rest is
            // kept within the highest the sound reaches nearby, and
            // within that much of the sound itself, which keeps the
            // strikes within it too. Where the foretelling is right
            // this does nothing.
            let top = self.tops[side].next(sound[side].abs(), self.now) as f64;
            // A key that is within the sound is trusted as it is:
            // its strikes are its own, whatever they fell on.
            let free = dry - strikes;
            let rest = if matches!(key, Some(TransientKey::Within(_))) {
                free
            } else {
                free.clamp((dry - top).max(-top), (dry + top).min(top))
            };
            // Untouched, the strikes are exactly what they were.
            let strikes = if rest == free { strikes } else { dry - rest } as f32;
            parts.strikes[side] = strikes;
            // The rest is the sound, as late, less the strikes as
            // they leave: the two sum to the sound.
            parts.rest[side] = (dry - strikes as f64) as f32;
        }
        if key.is_none() {
            let mut own = [0.0f64; MOST];
            for b in 0..TRANSIENT_BANDS {
                own[self.within[b]] += self.reading.power(b);
            }
            let sure = Self::sure(&self.reading);
            self.watched = self.watch.next(fed, &self.sides, &own, sure, self.now);
        }
        #[allow(unused_mut)]
        let mut of_others = [0.0; 2];
        #[cfg(test)]
        for (i, other) in self.others.iter_mut().enumerate() {
            let foretold = if self.foretells {
                self.ongoing.foretold(2 + i)
            } else {
                0.0
            };
            of_others[i] = other.next(others[i] as f64 - foretold, &self.gains).1;
        }
        // What the next samples are foretold from: the sound, and
        // which bands are striking in it now.
        let mut struck = [false; TRANSIENT_BANDS];
        if striking {
            for (b, struck) in struck.iter_mut().enumerate() {
                *struck = self.reading.open(b) > 0.0 || self.news.open(b) > 0.0;
            }
        }
        // Nor is anything learned from a band the key strikes in.
        if matches!(key_striking, Some((true, _))) {
            for (b, struck) in struck.iter_mut().enumerate() {
                *struck |= self.key.open(b) > 0.0;
            }
        }
        let mut all = [0.0f32; 2 + OTHERS];
        all[..2].copy_from_slice(&sound);
        all[2..].copy_from_slice(&others[..OTHERS]);
        self.ongoing.next(&all, &struck);
        (parts, of_others)
    }
}

// How many things in a sound can be followed through it: two in the
// tests, none outside them.
const OTHERS: usize = if cfg!(test) { 2 } else { 0 };

#[cfg(test)]
mod tests {
    use super::*;
    use crate::transient::made::*;
    use std::f64::consts::PI;

    const WITHIN_MS: f32 = 5.0;

    // Both parts of a sound that is the same on both sides, and how
    // late they are.
    fn split(sound: &[f32]) -> (Vec<f32>, Vec<f32>, usize) {
        let mut made = TransientSplit::new(RATE, WITHIN_MS);
        made.foretells = foretelling();
        let (mut strikes, mut rest) = (Vec::new(), Vec::new());
        for x in sound {
            let parts = made.next(*x, *x);
            strikes.push(parts.strikes[0]);
            rest.push(parts.rest[0]);
        }
        (strikes, rest, made.latency())
    }

    // What became of a mixture of two things, both sides alike: how
    // much of the first and of the second went to the strikes, each
    // as late as the split, with the split's lateness.
    fn followed(
        first: &[f32],
        second: &[f32],
        shape: &TransientShape,
    ) -> (Vec<f32>, Vec<f32>, usize) {
        let mut made = TransientSplit::new(RATE, WITHIN_MS);
        made.foretells = foretelling();
        made.set(shape);
        let (mut of_first, mut of_second) = (Vec::new(), Vec::new());
        for (a, b) in first.iter().zip(second) {
            let (_, of) = made.step(a + b, a + b, [*a, *b]);
            of_first.push(of[0] as f32);
            of_second.push(of[1] as f32);
        }
        (of_first, of_second, made.latency())
    }

    // The tables can be printed without the foretelling, to see what
    // it is worth: `FORETELL=0`.
    fn foretelling() -> bool {
        std::env::var("FORETELL").map_or(true, |v| v != "0")
    }

    // How much of `whole` is `part`, which is `late`, between two
    // places in the whole: one power over the other, in dB.
    fn share_db(part: &[f32], whole: &[f32], late: usize, from: usize, to: usize) -> f64 {
        db(energy(&part[from + late..to + late]) / energy(&whole[from..to]))
    }

    // How much of `whole` is not in `part`, the same way.
    fn left_db(part: &[f32], whole: &[f32], late: usize, from: usize, to: usize) -> f64 {
        db(energy(&off(part, whole, late, from, to)) / energy(&whole[from..to]))
    }

    fn energy(sound: &[f32]) -> f64 {
        sound.iter().map(|x| (*x as f64).powi(2)).sum()
    }

    fn db(ratio: f64) -> f64 {
        10.0 * ratio.max(1e-30).log10()
    }

    // `part` less `truth` as late as the split is, between two
    // places in the truth.
    fn off(part: &[f32], truth: &[f32], late: usize, from: usize, to: usize) -> Vec<f32> {
        (from..to).map(|i| part[i + late] - truth[i]).collect()
    }

    #[test]
    fn the_two_parts_sum_to_the_sound_delayed_exactly() {
        for rate in [44_100.0f32, 48_000.0, 96_000.0, 192_000.0] {
            for within in [1.0, 4.0] {
                let mut made = TransientSplit::new(rate, within);
                let late = made.latency();
                let mut noise = Noise(7);
                let snare = hit(2, 1800.0, 30.0, 0.6, 6_000);
                let n = rate as usize / 2;
                let sound: Vec<[f32; 2]> = (0..n)
                    .map(|i| {
                        let t = i as f64 / rate as f64;
                        let bed = 0.2 * (2.0 * PI * 220.0 * t).sin() as f32;
                        let click = if i % 9_000 == 4_000 { 0.9 } else { 0.0 };
                        let s = snare[i % 6_000] * if (i / 6_000) % 2 == 1 { 1.0 } else { 0.0 };
                        [bed + s + click + 0.05 * noise.next(), bed - 0.7 * s]
                    })
                    .collect();
                let mut worst = 0.0f64;
                let mut moved = 0.0f64;
                for i in 0..n {
                    let parts = made.next(sound[i][0], sound[i][1]);
                    if i < late {
                        continue;
                    }
                    let was = sound[i - late];
                    for (side, was) in was.iter().enumerate() {
                        let sum = parts.strikes[side] as f64 + parts.rest[side] as f64;
                        worst = worst.max((sum - *was as f64).abs());
                        moved = moved.max(parts.strikes[side].abs() as f64);
                    }
                }
                // 140 dB under full.
                assert!(worst <= 1e-7, "{rate} Hz within {within} ms: {worst:e}");
                assert!(moved > 0.1, "{rate} Hz: the strikes hold something");
            }
        }
    }

    #[test]
    fn it_is_as_late_as_it_says_and_no_later_than_asked() {
        for rate in [44_100.0f32, 48_000.0, 96_000.0, 192_000.0] {
            for within in [1.0f32, 2.0, 4.0, 5.0] {
                let mut made = TransientSplit::new(rate, within);
                let late = made.latency();
                assert!(late > 0);
                assert!(late as f32 <= within * 0.001 * rate, "{rate} {within}");
                for i in 0..2 * late + 10 {
                    let parts = made.next(if i == 0 { 1.0 } else { 0.0 }, 0.0);
                    let sum = parts.strikes[0] as f64 + parts.rest[0] as f64;
                    let want = if i == late { 1.0 } else { 0.0 };
                    assert!((sum - want).abs() < 1e-7, "{rate} {within}: sample {i}");
                }
            }
        }
    }

    #[test]
    fn waiting_longer_it_tells_more_bands_apart() {
        let (short, long) = (
            TransientSplit::new(RATE, 1.0),
            TransientSplit::new(RATE, 4.0),
        );
        assert!(short.bands() >= 4, "{}", short.bands());
        assert!(long.bands() > short.bands());
        assert!(long.latency() > short.latency());
    }

    #[test]
    fn a_steady_tone_is_all_in_the_rest() {
        for hz in [40.0, 110.0, 440.0, 1000.0, 3300.0, 10_000.0] {
            for level in [0.01, 0.1, 1.0] {
                let sound = sine(hz, level, 24_000);
                let (strikes, rest, late) = split(&sound);
                // Its start is a strike. A third of a second on,
                // nothing is.
                assert!(strikes[16_000..].iter().all(|x| *x == 0.0), "{hz} Hz");
                for i in 16_000..24_000 {
                    assert_eq!(rest[i], sound[i - late]);
                }
            }
        }
    }

    #[test]
    fn steady_noise_is_all_but_none_of_it_in_the_strikes() {
        let mut noise = Noise(5);
        let white: Vec<f32> = (0..480_000).map(|_| 0.3 * noise.next()).collect();
        // White through a row of slow means, each an octave under
        // the last, is pink within a decibel.
        let mut held = [0.0f32; 7];
        let pink: Vec<f32> = white
            .iter()
            .map(|x| {
                let mut sum = *x;
                for (k, held) in held.iter_mut().enumerate() {
                    let pace = 0.5f32 * 0.25f32.powi(k as i32);
                    *held += pace * (x - *held);
                    sum += *held * 2f32.powi(k as i32);
                }
                0.1 * sum
            })
            .collect();
        for (name, sound) in [("white", white), ("pink", pink)] {
            let (strikes, _, _) = split(&sound);
            let came = db(energy(&strikes[48_000..]) / energy(&sound[48_000..]));
            assert!(came <= -40.0, "{name}: {came} dB of it is in the strikes");
        }
    }

    #[test]
    fn the_front_of_a_hit_on_a_bed_that_cannot_be_foretold_is_taken() {
        // Noise that comes and goes, which nothing can foretell, and a
        // hit at each of five pitches on it.
        let n = 48_000;
        let mut noise = Noise(11);
        let bed: Vec<f32> = (0..n)
            .map(|i| {
                let t = i as f64 / RATE as f64;
                (0.08 * (1.0 + 0.3 * (2.0 * PI * 3.0 * t).sin())) as f32 * noise.next()
            })
            .collect();
        for (hz, most) in [(900.0, -8.5), (9000.0, -10.5)] {
            let struck = lone(&hit(3, hz, 20.0, 0.5, 4_000), 24_000, n);
            let (_, of_hit, late) = followed(&bed, &struck, &TransientShape::default());
            let left = left_db(&of_hit, &struck, late, 24_000, 24_000 + 240);
            assert!(
                left <= most,
                "{hz} Hz: {left} dB of its front is left in the rest"
            );
        }
    }

    #[test]
    fn more_of_a_kick_is_taken_from_a_bass_that_will_not_hold_still() {
        // A bass line that bends and swells.
        let n = 48_000;
        let mut turn = 0.0f64;
        let bass: Vec<f32> = (0..n)
            .map(|i| {
                let t = i as f64 / RATE as f64;
                turn +=
                    2.0 * PI * 70.0 * 2f64.powf((2.0 * PI * 5.0 * t).sin() / 12.0) / RATE as f64;
                let swell = 1.0 + 0.3 * (2.0 * PI * 3.0 * t).sin();
                (0.3 * swell * (turn.sin() + 0.5 * (2.0 * turn).sin())) as f32
            })
            .collect();
        let thud = lone(&kick(0.8, 9_000), 24_000, n);
        let (of_bass, of_kick, late) = followed(&bass, &thud, &TransientShape::default());
        let (from, to) = (24_000, 24_000 + 960);
        let left = left_db(&of_kick, &thud, late, from, to);
        let came = share_db(&of_bass, &bass, late, from, to);
        // Not much of it, and some of the bass comes too: the two are
        // in one band. By the reading alone it was a decibel and a
        // half.
        assert!(left <= -2.5, "{left} dB of the kick is left in the rest");
        assert!(came <= -9.0, "{came} dB of the bass came with the kick");
    }

    #[test]
    fn a_click_on_a_tone_goes_to_the_strikes_and_the_tone_stays() {
        let at = 20_000;
        let bed = sine(440.0, 0.25, 30_000);
        let click = lone(&hit(3, 6000.0, 2.0, 0.6, 2_000), at, 30_000);
        let (of_bed, of_click, late) = followed(&bed, &click, &TransientShape::default());
        // Five milliseconds either side of where it starts.
        let (from, to) = (at - 240, at + 240);
        let left = left_db(&of_click, &click, late, from, to);
        assert!(left <= -20.0, "{left} dB of the click is left in the rest");
        // The tone was foretold and taken out before the split, so
        // next to none of it comes with the click.
        let came = share_db(&of_bed, &bed, late, from, to);
        assert!(came <= -80.0, "{came} dB of the tone came with it");
    }

    #[test]
    fn a_click_of_one_sample_on_a_tone_is_taken_whole() {
        let at = 20_000;
        let bed = sine(440.0, 0.25, 30_000);
        let mut click = vec![0.0f32; 30_000];
        click[at] = 0.8;
        let (of_bed, of_click, late) = followed(&bed, &click, &TransientShape::default());
        let (from, to) = (at - 240, at + 240);
        let left = left_db(&of_click, &click, late, from, to);
        let came = share_db(&of_bed, &bed, late, from, to);
        assert!(left <= -40.0, "{left} dB of the click is left in the rest");
        assert!(came <= -80.0, "{came} dB of the tone came with it");
    }

    #[test]
    fn a_kick_over_a_bass_note_in_its_own_band_is_taken_and_the_bass_is_left() {
        let at = 20_000;
        let bass = sine(55.0, 0.4, 30_000);
        let thud = lone(&kick(0.9, 9_000), at, 30_000);
        let (of_bass, of_kick, late) = followed(&bass, &thud, &TransientShape::default());
        // The 30 ms from where the kick starts.
        let left = left_db(&of_kick, &thud, late, at, at + 1_440);
        let came = share_db(&of_bass, &bass, late, at, at + 1_440);
        assert!(left <= -18.0, "{left} dB of the kick is left in the rest");
        assert!(came <= -50.0, "{came} dB of the bass came with the kick");
    }

    #[test]
    fn a_burst_among_the_notes_of_a_chord_is_taken_and_the_chord_is_left() {
        // Twelve notes from 110 Hz up, and a burst at 300 Hz in the
        // thick of them.
        let n = 48_000;
        let chord: Vec<f32> = (0..n)
            .map(|i| {
                let t = i as f64 / RATE as f64;
                (0..12)
                    .map(|k| {
                        let hz = 110.0 * 2f64.powf((k * 7 % 24) as f64 / 12.0 + k as f64 / 5.0);
                        0.04 * (2.0 * PI * hz * t + k as f64).sin()
                    })
                    .sum::<f64>() as f32
            })
            .collect();
        let burst = lone(&hit(3, 300.0, 20.0, 6.0, 4_000), 24_000, n);
        let (of_chord, of_burst, late) = followed(&chord, &burst, &TransientShape::default());
        let (from, to) = (24_000 - 240, 24_000 + 480);
        let left = left_db(&of_burst, &burst, late, from, to);
        let came = share_db(&of_chord, &chord, late, from, to);
        assert!(left <= -18.0, "{left} dB of the burst is left in the rest");
        assert!(came <= -24.0, "{came} dB of the chord came with it");
    }

    #[test]
    fn over_a_note_that_cannot_be_foretold_it_does_no_worse_than_without() {
        // Vibrato, which three hundredths of a second on is not
        // where it was foretold to be: the split falls back on the
        // bands' shares, and is none the worse for having tried.
        let n = 48_000;
        let mut turn = 0.0f64;
        let bed: Vec<f32> = (0..n)
            .map(|i| {
                let t = i as f64 / RATE as f64;
                turn += 2.0 * PI * 440.0 * 2f64.powf(0.5 / 12.0 * (2.0 * PI * 6.0 * t).sin())
                    / RATE as f64;
                (0.25 * turn.sin()) as f32
            })
            .collect();
        let click = lone(&hit(3, 6000.0, 2.0, 0.6, 2_000), 24_000, n);
        let (from, to) = (24_000 - 240, 24_000 + 240);
        let split = |foretells: bool| {
            let mut made = TransientSplit::new(RATE, WITHIN_MS);
            made.foretells = foretells;
            let (mut of_bed, mut of_click) = (Vec::new(), Vec::new());
            for (a, b) in bed.iter().zip(&click) {
                let (_, of) = made.step(a + b, a + b, [*a, *b]);
                of_bed.push(of[0] as f32);
                of_click.push(of[1] as f32);
            }
            let late = made.latency();
            (
                left_db(&of_click, &click, late, from, to),
                share_db(&of_bed, &bed, late, from, to),
            )
        };
        let ((left, came), (left_without, came_without)) = (split(true), split(false));
        assert!(
            left <= left_without + 1.0,
            "{left} dB left, {left_without} without"
        );
        assert!(
            came <= came_without + 1.0,
            "{came} dB came, {came_without} without"
        );
    }

    #[test]
    fn nothing_of_a_strike_is_heard_ahead_of_it() {
        for (bed_hz, hz, ms) in [
            (440.0, 6000.0, 2.0),
            (110.0, 1800.0, 30.0),
            (880.0, 300.0, 40.0),
        ] {
            let at = 20_000;
            let bed = sine(bed_hz, 0.25, 30_000);
            // As loud as the bed, whatever its pitch.
            let strike = hit(5, hz, ms, 1.0, 4_000);
            let level = (0.03 * 4_000.0 / energy(&strike)).sqrt() as f32;
            let strike: Vec<f32> = strike.iter().map(|x| x * level * 4.0).collect();
            let sound = mixed(&[(&bed, 0), (&strike, at)], 30_000);
            let (strikes, _, late) = split(&sound);
            // The most the strikes hold in any millisecond, and the
            // most in any from 20 ms to 2 ms before the strike.
            let most = |from: usize, to: usize| {
                (from..to - 48)
                    .map(|i| energy(&strikes[i..i + 48]))
                    .fold(0.0f64, f64::max)
            };
            let (peak, ahead) = (
                most(at + late, at + late + 4_000),
                most(at + late - 960, at + late - 96 + 48),
            );
            assert!(peak > 0.0, "a strike at {hz} Hz is found");
            assert!(
                db(ahead / peak) <= -40.0,
                "a strike at {hz} Hz over {bed_hz}: {} dB ahead of it",
                db(ahead / peak)
            );
        }
    }

    #[test]
    fn the_same_sound_forty_decibels_down_splits_the_same() {
        let bed = sine(220.0, 0.3, 48_000);
        let snare = hit(11, 1800.0, 30.0, 0.8, 9_000);
        let sound = mixed(&[(&bed, 0), (&snare, 12_000), (&snare, 30_000)], 48_000);
        let quiet: Vec<f32> = sound.iter().map(|x| x * 0.01).collect();
        let (loud, soft) = (split(&sound), split(&quiet));
        for (name, a, b) in [("strikes", &loud.0, &soft.0), ("rest", &loud.1, &soft.1)] {
            let apart = db(energy(&b[4_800..]) * 1e4 / energy(&a[4_800..]));
            assert!(apart.abs() <= 0.1, "the {name} are {apart} dB apart");
        }
    }

    #[test]
    fn each_part_keeps_the_sound_where_it_was_between_the_sides() {
        let bed = sine(330.0, 0.2, 24_000);
        let snare = hit(51, 2000.0, 30.0, 0.7, 6_000);
        let sound = mixed(&[(&bed, 0), (&snare, 12_000)], 24_000);
        let mut made = TransientSplit::new(RATE, WITHIN_MS);
        let mut heard = 0.0f32;
        for x in &sound {
            // The same sound, twice as loud on the left.
            let parts = made.next(*x, 0.5 * x);
            for part in [parts.strikes, parts.rest] {
                assert!((part[1] - 0.5 * part[0]).abs() <= 1e-6, "{part:?}");
            }
            heard = heard.max(parts.strikes[0].abs());
        }
        assert!(heard > 0.1, "the snare is in the strikes");
    }

    #[test]
    fn vibrato_tremolo_and_a_sweep_stay_in_the_rest() {
        let n = 96_000;
        let glide = |f: &dyn Fn(f64) -> f64| -> Vec<f32> {
            let mut at = 0.0f64;
            (0..n)
                .map(|i| {
                    at += 2.0 * PI * f(i as f64 / RATE as f64) / RATE as f64;
                    (0.5 * at.sin()) as f32
                })
                .collect()
        };
        let vibrato = glide(&|t| 440.0 * 2f64.powf(0.5 / 12.0 * (2.0 * PI * 6.0 * t).sin()));
        let tremolo: Vec<f32> = sine(440.0, 0.5, n)
            .iter()
            .enumerate()
            .map(|(i, x)| {
                let t = i as f64 / RATE as f64;
                (*x as f64 * 10f64.powf(-3.0 / 20.0 * (1.0 + (2.0 * PI * 6.0 * t).sin()))) as f32
            })
            .collect();
        let sweep = glide(&|t| 60.0 * 2f64.powf(5.0 * t.min(1.6)));
        for (name, sound) in [
            ("vibrato", vibrato),
            ("tremolo", tremolo),
            ("a sweep", sweep),
        ] {
            let (strikes, _, _) = split(&sound);
            let came = db(energy(&strikes[14_400..]) / energy(&sound[14_400..]));
            assert!(came <= -30.0, "{name}: {came} dB of it is in the strikes");
        }
    }

    #[test]
    fn a_kick_goes_to_the_strikes_and_more_of_its_body_the_longer_a_strike_lasts() {
        let sound = lone(&kick(0.9, 12_000), 4_800, 24_000);
        let kept = |length_ms: f32| {
            let shape = TransientShape {
                length_ms,
                ..TransientShape::default()
            };
            let (strikes, _, late) = split_with(&sound, &shape);
            // The quarter of a second it lasts.
            energy(&strikes[4_800 + late..16_800 + late]) / energy(&sound[4_800..16_800])
        };
        let (short, long) = (kept(15.0), kept(30.0));
        assert!(short >= 0.6, "{short} of the kick is in the strikes");
        assert!(
            long >= 0.8,
            "{long} of the kick with a strike twice as long"
        );
    }

    #[test]
    fn a_hat_over_a_bass_note_is_taken_and_the_bass_is_left() {
        let at = 20_000;
        let bass = sine(55.0, 0.9, 30_000);
        let hat = lone(&hit(41, 9000.0, 10.0, 0.05, 3_000), at, 30_000);
        let (of_bass, of_hat, late) = followed(&bass, &hat, &TransientShape::default());
        // The hat's strike is its first 5 ms; the 20 ms it is loud
        // for is where the bass could come with it.
        let left = left_db(&of_hat, &hat, late, at, at + 240);
        let came = share_db(&of_bass, &bass, late, at, at + 960);
        assert!(
            left <= -15.0,
            "{left} dB of the hat's strike is left in the rest"
        );
        assert!(came <= -60.0, "{came} dB of the bass came with the hat");
    }

    #[test]
    fn a_longer_length_takes_more_of_a_hit_as_it_dies_away() {
        let at = 20_000;
        let bass = sine(55.0, 0.9, 30_000);
        let hat = lone(&hit(41, 9000.0, 10.0, 0.05, 3_000), at, 30_000);
        let left = |length_ms: f32| {
            let shape = TransientShape {
                length_ms,
                ..TransientShape::default()
            };
            let (_, of_hat, late) = followed(&bass, &hat, &shape);
            // All of the 30 ms it lasts.
            left_db(&of_hat, &hat, late, at, at + 1_440)
        };
        let (short, long) = (left(15.0), left(60.0));
        assert!(long <= short - 6.0, "{short} dB left, then {long}");
    }

    // How far a part is from what it should be, as the ratio of the
    // truth to what is wrong, in dB: more is better.
    fn true_to(part: &[f32], truth: &[f32], late: usize, from: usize) -> f64 {
        let to = truth.len() - late;
        db(energy(&truth[from..to]) / energy(&off(part, truth, late, from, to)))
    }

    #[test]
    fn hits_on_a_chord_come_apart_from_it() {
        let (chord, hits, starts) = chord_and_hits();
        let (of_chord, of_hits, late) = followed(&chord, &hits, &TransientShape::default());
        let n = chord.len() - late;
        let came = share_db(&of_chord, &chord, late, 9_600, n);
        assert!(came <= -35.0, "{came} dB of the chord is in the strikes");
        // Each hit's first 5 ms.
        for at in starts {
            let left = left_db(&of_hits, &hits, late, at, at + 240);
            assert!(left <= -7.0, "the hit at {at}: {left} dB of it is left");
        }
    }

    // A limiter is fed mixes that have been pushed already: turned
    // up into another limiter, so that the hits no longer stand
    // clear and everything under a hit is pulled down as it lands.
    // The hits are still struck at and still mostly taken. The chord
    // is not kept out as it is in a mix left alone (42 dB there, 19
    // here): what was foretold for it is louder than what arrives
    // once the mix is pulled down, and the difference goes to the
    // strikes. These are what it does today, held so it gets no
    // worse; `docs/transients.md`, step 6, is to make it better.
    #[test]
    fn hits_on_a_chord_pushed_into_a_limiter_still_come_apart_from_it() {
        let (chord, hits, starts) = chord_and_hits();
        for push in [6.0, 12.0, 18.0] {
            let (chord, hits) = pushed(&chord, &hits, push);
            let mut made = TransientSplit::new(RATE, WITHIN_MS);
            made.foretells = foretelling();
            let late = made.latency();
            let (mut of_chord, mut of_hits, mut struck) = (Vec::new(), Vec::new(), Vec::new());
            for (a, b) in chord.iter().zip(&hits) {
                let (_, of) = made.step(a + b, a + b, [*a, *b]);
                of_chord.push(of[0] as f32);
                of_hits.push(of[1] as f32);
                struck.push((0..TRANSIENT_BANDS).any(|band| made.reading.open(band) > 0.0));
            }
            let n = chord.len() - late;
            let came = share_db(&of_chord, &chord, late, 9_600, n);
            let mut worst = f64::MIN;
            for at in &starts {
                // The reading strikes within 15 ms of every hit.
                assert!(
                    struck[*at..*at + 720].iter().any(|s| *s),
                    "pushed {push} dB: the hit at {at} was not struck at"
                );
                worst = worst.max(left_db(&of_hits, &hits, late, *at, *at + 240));
            }
            assert!(
                came <= -17.0,
                "pushed {push} dB: {came} dB of the chord is in the strikes"
            );
            assert!(
                worst <= -6.0,
                "pushed {push} dB: {worst} dB of a hit's first 5 ms is left"
            );
        }
    }

    // A mixture of two things split by a key: how much of each went
    // to the strikes, and how late.
    fn hinted(first: &[f32], second: &[f32], key: &[f32]) -> (Vec<f32>, Vec<f32>, usize) {
        let mut made = TransientSplit::new(RATE, WITHIN_MS);
        made.foretells = foretelling();
        let (mut of_first, mut of_second) = (Vec::new(), Vec::new());
        for ((a, b), k) in first.iter().zip(second).zip(key) {
            let key = Some(TransientKey::Hint([*k, *k]));
            let (_, of) = made.step_keyed(a + b, a + b, key, [*a, *b]);
            of_first.push(of[0] as f32);
            of_second.push(of[1] as f32);
        }
        (of_first, of_second, made.latency())
    }

    // The case a key is for: a mix pushed until its hits no longer
    // stand clear, and the hits alone, heard alongside, to say where
    // they are.
    #[test]
    fn a_hint_in_a_pushed_mix_takes_the_hits_and_keeps_most_of_the_chord_out() {
        let (chord, hits, starts) = chord_and_hits();
        let (chord, hits) = pushed(&chord, &hits, 12.0);
        let (of_chord, of_hits, late) = hinted(&chord, &hits, &hits);
        let came = share_db(&of_chord, &chord, late, 9_600, chord.len() - late);
        // With no key, 19 dB of the chord is kept out and 10.5 dB of
        // the worst hit's first 5 ms is taken. A hint takes a little
        // more of the hits and lets a little more of the chord come:
        // it is a hint, and the bands are as wide as they were.
        assert!(came <= -15.5, "{came} dB of the chord is in the strikes");
        for at in starts {
            let left = left_db(&of_hits, &hits, late, at, at + 240);
            assert!(left <= -10.0, "the hit at {at}: {left} dB of it is left");
        }
    }

    // The strikes of a key that is within the sound.
    fn within(sound: &[f32], key: &[f32]) -> (Vec<f32>, Vec<f32>, usize) {
        let mut made = TransientSplit::new(RATE, WITHIN_MS);
        let (mut strikes, mut rest) = (Vec::new(), Vec::new());
        for (x, k) in sound.iter().zip(key) {
            let parts = made.next_keyed(*x, *x, TransientKey::Within([*k, *k]));
            strikes.push(parts.strikes[0]);
            rest.push(parts.rest[0]);
        }
        (strikes, rest, made.latency())
    }

    #[test]
    fn a_key_within_the_sound_has_its_strikes_taken_out_and_nothing_else() {
        let (chord, hits, starts) = chord_and_hits();
        let (chord, hits) = pushed(&chord, &hits, 12.0);
        let mix: Vec<f32> = chord.iter().zip(&hits).map(|(a, b)| a + b).collect();
        let (strikes, rest, late) = within(&mix, &hits);
        // The strikes are the same whatever the hits fell on: none
        // of the chord is in them.
        let (alone, _, _) = within(&hits, &hits);
        let apart = strikes
            .iter()
            .zip(&alone)
            .fold(0.0f32, |most, (a, b)| most.max((a - b).abs()));
        assert!(
            apart == 0.0,
            "the strikes differ by {apart} with the chord there"
        );
        // And every hit is taken as it would be with nothing under
        // it: 16 dB of its first 5 ms or more, where the mix alone
        // gives up 10.5 of the worst.
        for at in starts {
            let left = left_db(&strikes, &hits, late, at, at + 240);
            assert!(left <= -16.0, "the hit at {at}: {left} dB of it is left");
        }
        for i in late..mix.len() {
            let sum = strikes[i] as f64 + rest[i] as f64;
            assert!((sum - mix[i - late] as f64).abs() < 1e-6);
        }
    }

    // The strikes and the rest of a sound with keys fitted to it,
    // and each key as it was found to sit in the sound.
    #[allow(clippy::type_complexity)]
    fn fitted(
        sound: &[f32],
        keys: [&[f32]; TRANSIENT_KEYS],
    ) -> (Vec<f32>, Vec<f32>, [Vec<f32>; TRANSIENT_KEYS], usize) {
        let mut made = TransientSplit::new(RATE, WITHIN_MS);
        let (mut strikes, mut rest) = (Vec::new(), Vec::new());
        let mut sits = [Vec::new(), Vec::new()];
        for (i, x) in sound.iter().enumerate() {
            let parts = made.next_fitted(*x, *x, std::array::from_fn(|key| [keys[key][i]; 2]));
            strikes.push(parts.strikes[0]);
            rest.push(parts.rest[0]);
            for (key, sits) in sits.iter_mut().enumerate() {
                sits.push(made.fitted(key)[0]);
            }
        }
        (strikes, rest, sits, made.latency())
    }

    // Two sounds squeezed together as a compressor on their sum
    // would: four to one over a threshold `over_db` under their
    // peak, taking `attack_ms` to bite and 80 ms to let go.
    fn squeezed(
        first: &[f32],
        second: &[f32],
        over_db: f64,
        attack_ms: f64,
    ) -> (Vec<f32>, Vec<f32>) {
        let peak = first
            .iter()
            .zip(second)
            .fold(0.0f64, |most, (a, b)| most.max((a + b).abs() as f64));
        let threshold = peak * 10f64.powf(-over_db / 20.0);
        let pace = |ms: f64| (-1.0 / (ms * 0.001 * RATE as f64)).exp();
        let (bites, lets_go) = (pace(attack_ms), pace(80.0));
        let mut level = 0.0f64;
        first
            .iter()
            .zip(second)
            .map(|(a, b)| {
                let now = (a + b).abs() as f64;
                let pace = if now > level { bites } else { lets_go };
                level = pace * level + (1.0 - pace) * now;
                let gain = (level / threshold).max(1.0).powf(-0.75) as f32;
                (a * gain, b * gain)
            })
            .unzip()
    }

    // Hits as they might sit in a mix: squeezed with the chord they
    // fell on, by a compressor that takes `attack_ms` to bite or,
    // at none, by a limiter that takes no time at all; then turned
    // down by half and toned, which makes them a third of a sample
    // late. The chord as
    // squeezed, the hits as they are in the mix, the hits as they
    // were, and where they start.
    fn hits_changed_on_the_way_in(attack_ms: f64) -> (Vec<f32>, Vec<f32>, Vec<f32>, Vec<usize>) {
        let (chord, key, starts) = chord_and_hits();
        let (chord, squeezed) = if attack_ms > 0.0 {
            squeezed(&chord, &key, 12.0, attack_ms)
        } else {
            pushed(&chord, &key, 12.0)
        };
        let within = (0..key.len())
            .map(|i| {
                if i >= 1 {
                    0.5 * (0.7 * squeezed[i] + 0.3 * squeezed[i - 1])
                } else {
                    0.0
                }
            })
            .collect();
        (chord, within, key, starts)
    }

    #[test]
    fn a_key_changed_on_its_way_into_the_mix_has_its_hits_taken_out_of_the_mix() {
        let (chord, within, key, starts) = hits_changed_on_the_way_in(5.0);
        let mix: Vec<f32> = chord.iter().zip(&within).map(|(a, b)| a + b).collect();
        let silent = vec![0.0f32; mix.len()];
        let (strikes, rest, sits, late) = fitted(&mix, [&key, &silent]);
        // Once it has had a second and a half to be found: the key
        // as fitted is the hits as they are in the mix, and each
        // hit's first 5 ms is taken as it would be from the hits
        // alone, whatever it fell on.
        let learnt = 72_000;
        let found = left_db(&sits[0], &within, late, learnt, mix.len() - late);
        assert!(
            found <= -12.0,
            "{found} dB of the hits in the mix is not accounted for"
        );
        let mut worst = f64::NEG_INFINITY;
        for at in starts.into_iter().filter(|at| *at >= learnt) {
            worst = worst.max(left_db(&strikes, &within, late, at, at + 240));
        }
        // 14.6 dB of the hits found over the whole and 10.9 dB of
        // the worst hit's first 5 ms taken. Squeezed by a limiter
        // with no attack: 13.9 and 9.0. Given three samples late,
        // which is further than the top bands' taps reach: 2 dB.
        assert!(worst <= -9.0, "{worst} dB of a hit's first 5 ms is left");
        // And the chord stays where it was: the rest, less what is
        // left of the hits, is the chord.
        let chord_kept: Vec<f32> = (0..mix.len() - late)
            .map(|i| rest[i + late] - (within[i] - strikes[i + late]))
            .collect();
        let moved = db(
            energy(&off(&chord_kept, &chord, 0, learnt, mix.len() - late))
                / energy(&chord[learnt..mix.len() - late]),
        );
        assert!(moved <= -60.0, "the chord is {moved} dB off what it was");
        for i in late..mix.len() {
            let sum = strikes[i] as f64 + rest[i] as f64;
            assert!((sum - mix[i - late] as f64).abs() < 1e-6);
        }
    }

    // Both keys fitted to a sound on both sides, with what the
    // split says at every sample: each key as found, each key's
    // strikes, the strikes, and the quick gain.
    struct Told {
        sits: [Vec<f32>; TRANSIENT_KEYS],
        struck: [Vec<f32>; TRANSIENT_KEYS],
        strikes: Vec<f32>,
        squeeze: Vec<f32>,
        squeezes: [Vec<f32>; TRANSIENT_KEYS],
        late: usize,
    }

    fn fitted_and_told(sound: &[f32], keys: [&[f32]; TRANSIENT_KEYS]) -> Told {
        let mut made = TransientSplit::new(RATE, WITHIN_MS);
        let mut told = Told {
            sits: [Vec::new(), Vec::new()],
            struck: [Vec::new(), Vec::new()],
            strikes: Vec::new(),
            squeeze: Vec::new(),
            squeezes: [Vec::new(), Vec::new()],
            late: made.latency(),
        };
        for (i, x) in sound.iter().enumerate() {
            let parts = made.next_fitted(*x, *x, std::array::from_fn(|key| [keys[key][i]; 2]));
            told.strikes.push(parts.strikes[0]);
            told.squeeze.push(made.squeeze());
            for key in 0..TRANSIENT_KEYS {
                told.sits[key].push(made.fitted(key)[0]);
                told.squeezes[key].push(made.squeeze_of(key));
                told.struck[key].push(made.fitted_strikes(key)[0]);
            }
        }
        told
    }

    #[test]
    fn each_fitted_key_has_strikes_of_its_own_and_a_held_note_has_next_to_none() {
        let (chord, hits, starts) = chord_and_hits();
        let n = chord.len();
        let bass = sine(55.0, 0.5, n);
        let mix: Vec<f32> = (0..n)
            .map(|i| chord[i] + 0.5 * hits[i] + 0.6 * bass[i])
            .collect();
        let Told {
            sits,
            struck,
            strikes,
            late,
            ..
        } = fitted_and_told(&mix, [&hits, &bass]);
        let learnt = 72_000;
        // The hits' key: the first 5 ms of each hit as found is its
        // strikes, all of it.
        let mut worst = f64::NEG_INFINITY;
        for at in starts.iter().copied().filter(|at| *at >= learnt) {
            let (from, to) = (at + late, at + late + 240);
            let missed: Vec<f32> = (from..to).map(|i| sits[0][i] - struck[0][i]).collect();
            worst = worst.max(db(energy(&missed) / energy(&sits[0][from..to])));
        }
        assert!(
            worst <= -30.0,
            "{worst} dB of a hit as found is not in its strikes"
        );
        // The held note's: next to none of it strikes.
        let of_bass = db(energy(&struck[1][learnt..]) / energy(&sits[1][learnt..]));
        assert!(
            of_bass <= -40.0,
            "{of_bass} dB of a held note is called its strikes"
        );
        // And the two keys' strikes are the strikes, but for where
        // those had to be held under the sound's own top: 27 dB
        // under them is the difference here.
        let both: Vec<f32> = (learnt..n)
            .map(|i| strikes[i] - struck[0][i] - struck[1][i])
            .collect();
        let apart = db(energy(&both) / energy(&strikes[learnt..]));
        assert!(
            apart <= -20.0,
            "the keys' strikes are {apart} dB off the strikes"
        );
    }

    #[test]
    fn the_quick_gain_is_told_and_falls_while_the_keys_are_held_down_in_the_sound() {
        let (chord, _, _) = chord_and_hits();
        let n = chord.len();
        let bass = sine(55.0, 0.5, n);
        let silent = vec![0.0f32; n];
        // The note pulled 6 dB down for a tenth of a second, twice a
        // second, as something that ducks it would, with edges 5 ms
        // long; the chord is left alone.
        let ducked = |i: usize| {
            let t = (i % 24_000) as f64;
            let edge =
                ((t - 12_000.0) / 240.0).clamp(0.0, 1.0) - ((t - 16_800.0) / 240.0).clamp(0.0, 1.0);
            1.0 - 0.5 * edge
        };
        let read = |held: bool| {
            let mix: Vec<f32> = (0..n)
                .map(|i| {
                    let gain = if held { ducked(i) } else { 1.0 };
                    chord[i] + (0.6 * gain * bass[i] as f64) as f32
                })
                .collect();
            let Told { squeeze, late, .. } = fitted_and_told(&mix, [&silent, &bass]);
            // The middle of each stretch held down, and of each not,
            // once the fit has had its second and a half.
            let (mut down, mut up) = (Vec::new(), Vec::new());
            for i in (72_000..n - late).filter(|i| i % 480 == 0) {
                let t = i % 24_000;
                let now = 20.0 * (squeeze[i + late] as f64).log10();
                if (13_200..16_000).contains(&t) {
                    down.push(now);
                } else if !(11_000..19_000).contains(&t) {
                    up.push(now);
                }
            }
            (middle(&mut down), middle(&mut up))
        };
        // 4.8 dB of the 6. It reads against how the note has sat
        // over most of a second, so the stretches left alone read a
        // little over nothing (0.9 dB); and where the chord is in
        // the note's band the gain is held toward one, most of all
        // as the note's wave crosses nothing, which is the rest.
        let (down, up) = read(true);
        assert!(
            (-6.5..=-4.0).contains(&(down - up)),
            "held 6 dB down, the quick gain reads {down} dB against {up} dB"
        );
        let (down, up) = read(false);
        assert!(
            down.abs() <= 0.3 && up.abs() <= 0.3,
            "left alone, it reads {down} and {up} dB"
        );
    }

    #[test]
    fn sounds_through_ladders_abreast_come_out_as_each_would_alone_to_the_last_bit() {
        let rate = 48_000.0;
        let reading = Transients::new(rate as f32);
        let centres: Vec<f64> = (0..TRANSIENT_BANDS)
            .map(|b| reading.centre(b) as f64)
            .collect();
        let plans = plan(rate, &centres, (0.005 * rate) as usize);
        let late = plans.last().map_or(0, |low| low.late);
        let mut alone: Vec<Ladder> = (0..ABREAST).map(|_| Ladder::new(&plans, late)).collect();
        let mut abreast = Ladders::<ABREAST>::new(&plans, late);
        let mut seed = 11u64;
        let mut noise = move || {
            seed = seed.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1);
            (seed >> 11) as f64 / (1u64 << 53) as f64 - 0.5
        };
        for i in 0..20_000 {
            let x: [f64; ABREAST] = std::array::from_fn(|lane| noise() * (1.0 + lane as f64));
            let mut bands = [[0.0; ABREAST]; MOST];
            let dry = abreast.bands(x, &mut bands);
            for lane in 0..ABREAST {
                let mut one = [0.0; MOST];
                let own = alone[lane].bands(x[lane], &mut one);
                assert!(own == dry[lane], "sample {i}, sound {lane}");
                for band in 0..MOST {
                    assert!(
                        one[band] == bands[band][lane],
                        "sample {i}, sound {lane}, band {band}"
                    );
                }
            }
        }
    }

    #[test]
    fn a_key_whose_strikes_are_not_wanted_is_found_the_same_and_strikes_nothing() {
        let (chord, hits, _) = chord_and_hits();
        let n = chord.len();
        let bass = sine(55.0, 0.5, n);
        let mix: Vec<f32> = (0..n)
            .map(|i| chord[i] + 0.5 * hits[i] + 0.6 * bass[i])
            .collect();
        let run = |wants: [bool; TRANSIENT_KEYS]| {
            let mut made = TransientSplit::new(RATE, WITHIN_MS);
            for (key, wanted) in wants.iter().enumerate() {
                made.strikes_of(key, *wanted);
            }
            let mut out = Vec::with_capacity(n);
            for i in 0..n {
                let parts = made.next_fitted(mix[i], mix[i], [[hits[i]; 2], [bass[i]; 2]]);
                out.push((
                    parts.strikes[0],
                    made.fitted(0)[0] / made.squeeze(),
                    made.fitted(1)[1] / made.squeeze(),
                    made.fitted_strikes(0)[0],
                    made.fitted_strikes(1)[0],
                    made.squeeze_of(1),
                ));
            }
            out
        };
        let (all, none, first) = (run([true; 2]), run([false; 2]), run([true, false]));
        for i in 0..n {
            // Each key as found, before the one gain, and each key's
            // own gain, are the same whether strikes are wanted or not.
            for (a, b) in [(all[i], none[i]), (all[i], first[i])] {
                assert!(
                    (a.1 - b.1).abs() <= 1e-6 && (a.2 - b.2).abs() <= 1e-6,
                    "sample {i}"
                );
                assert!(a.5 == b.5, "sample {i}");
            }
            // With none wanted nothing strikes; with the first, the
            // second strikes nothing.
            assert!(none[i].0 == 0.0 && none[i].3 == 0.0 && none[i].4 == 0.0);
            assert!(first[i].4 == 0.0);
        }
    }

    #[test]
    fn a_held_key_shows_by_its_own_quick_gain_how_far_it_is_pulled_down_under_anothers_hits() {
        let (chord, hits, starts) = chord_and_hits();
        let n = chord.len();
        let bass = sine(55.0, 0.5, n);
        // Everything pulled 6 dB down for 80 ms from each hit, as a
        // compressor on the whole mix would pull it, with edges 2 ms
        // long.
        let pulled = |i: usize| {
            let since = starts
                .iter()
                .filter(|at| **at <= i)
                .map(|at| (i - at) as f64)
                .fold(f64::INFINITY, f64::min);
            let edge = (since / 96.0).clamp(0.0, 1.0) - ((since - 3_840.0) / 96.0).clamp(0.0, 1.0);
            1.0 - 0.5 * edge
        };
        let mix: Vec<f32> = (0..n)
            .map(|i| (pulled(i) * (chord[i] + 0.5 * hits[i] + 0.6 * bass[i]) as f64) as f32)
            .collect();
        let Told {
            squeeze,
            squeezes,
            late,
            ..
        } = fitted_and_told(&mix, [&hits, &bass]);
        let read = |told: &[f32]| {
            let (mut down, mut up) = (Vec::new(), Vec::new());
            for i in (72_000..n - late).filter(|i| i % 48 == 0) {
                let since = starts
                    .iter()
                    .filter(|at| **at <= i)
                    .map(|at| i - at)
                    .min()
                    .unwrap_or(usize::MAX);
                let now = 20.0 * (told[i + late] as f64).log10();
                if (1_440..3_360).contains(&since) {
                    down.push(now);
                } else if since > 7_200 {
                    up.push(now);
                }
            }
            (middle(&mut down), middle(&mut up))
        };
        // The held note's own gain: 5.0 dB of the 6. It reads
        // against how the note has sat over most of a second, which
        // is a little under where it sits when let alone (1.4 dB).
        let (down, up) = read(&squeezes[1]);
        assert!(
            (-6.5..=-4.5).contains(&(down - up)),
            "pulled 6 dB down, the held note's own gain reads {down} dB against {up} dB"
        );
        // The hits' own gain says nothing: their fit was found on
        // the hits, pulled down as they are.
        let (down, up) = read(&squeezes[0]);
        assert!(
            (down - up).abs() <= 0.5,
            "the hits' own gain reads {down} dB against {up} dB"
        );
        // And the one gain for all keys says as much as the held
        // note's here, 30 ms into the hit. In the first few
        // milliseconds, where the hit is loudest, it is the hit's.
        let (down, up) = read(&squeeze);
        assert!((-6.5..=-4.0).contains(&(down - up)), "{down} against {up}");
    }

    #[test]
    fn a_key_that_arrives_early_is_kept_back_and_one_that_arrives_late_is_said_to_be() {
        let (chord, within, key, starts) = hits_changed_on_the_way_in(5.0);
        let mix: Vec<f32> = chord.iter().zip(&within).map(|(a, b)| a + b).collect();
        let n = mix.len();
        // The key 37 samples ahead of where the mix has it.
        let ahead: Vec<f32> = (0..n)
            .map(|i| key.get(i + 37).copied().unwrap_or(0.0))
            .collect();
        let mut made = TransientSplit::new(RATE, WITHIN_MS);
        let late = made.latency();
        let strikes: Vec<f32> = (0..n)
            .map(|i| {
                made.next_fitted(mix[i], mix[i], [[ahead[i]; 2], [0.0; 2]])
                    .strikes[0]
            })
            .collect();
        assert_eq!(made.key_lag(0), 37);
        // Once the lag and then the fit have been found, the hits
        // are taken as they are with the key in time.
        let mut worst = f64::NEG_INFINITY;
        for at in starts
            .into_iter()
            .filter(|at| *at >= 144_000 && *at + 240 + late < n)
        {
            worst = worst.max(left_db(&strikes, &within, late, at, at + 240));
        }
        assert!(worst <= -8.0, "{worst} dB of a hit's first 5 ms is left");
        // And 23 samples behind.
        let behind: Vec<f32> = (0..n)
            .map(|i| if i >= 23 { key[i - 23] } else { 0.0 })
            .collect();
        let mut made = TransientSplit::new(RATE, WITHIN_MS);
        for i in 0..n {
            made.next_fitted(mix[i], mix[i], [[behind[i]; 2], [0.0; 2]]);
        }
        assert_eq!(made.key_lag(0), -23);
    }

    // The same key, given as within the sound with no fitting, puts
    // its own hits into the rest upside down: this is what the fit
    // is for.
    #[test]
    fn the_same_key_not_fitted_leaves_the_hits_and_adds_its_own() {
        let (chord, within_mix, key, starts) = hits_changed_on_the_way_in(5.0);
        let mix: Vec<f32> = chord.iter().zip(&within_mix).map(|(a, b)| a + b).collect();
        let (strikes, _, late) = within(&mix, &key);
        let mut worst = f64::NEG_INFINITY;
        for at in starts.into_iter().filter(|at| *at >= 72_000) {
            worst = worst.max(left_db(&strikes, &within_mix, late, at, at + 240));
        }
        assert!(worst >= 0.0, "{worst} dB: it did well enough without");
    }

    #[test]
    fn a_fitted_key_that_is_not_in_the_sound_takes_next_to_nothing_from_it() {
        let (chord, hits, _) = chord_and_hits();
        let silent = vec![0.0f32; chord.len()];
        let (strikes, _, _, late) = fitted(&chord, [&hits, &silent]);
        let came = db(energy(&strikes[late..]) / energy(&chord));
        assert!(
            came <= -30.0,
            "{came} dB of the sound went with a key that is not in it"
        );
    }

    #[test]
    fn a_kick_is_told_from_the_bass_note_that_starts_with_it_when_both_are_keys() {
        // A bass note that starts with every kick, in the kick's own
        // band, the two squeezed together on the way in.
        let n = 4 * RATE as usize;
        let one = kick(0.5, 9_600);
        let starts: Vec<usize> = (0..8).map(|i| 6_000 + i * 21_000).collect();
        let kicks = mixed(
            &starts.iter().map(|at| (&one[..], *at)).collect::<Vec<_>>(),
            n,
        );
        let note: Vec<f32> = (0..16_000)
            .map(|i| {
                let t = i as f64 / RATE as f64;
                (0.4 * (-t * 6.0).exp() * (2.0 * PI * 82.4 * t).sin()) as f32
            })
            .collect();
        let bass = mixed(
            &starts.iter().map(|at| (&note[..], *at)).collect::<Vec<_>>(),
            n,
        );
        let (in_kicks, in_bass) = pushed(&kicks, &bass, 9.0);
        let mix: Vec<f32> = in_kicks.iter().zip(&in_bass).map(|(a, b)| a + b).collect();
        let (_, _, both, late) = fitted(&mix, [&kicks, &bass]);
        let silent = vec![0.0f32; n];
        let (_, _, alone, _) = fitted(&mix, [&kicks, &silent]);
        let learnt = 72_000;
        let with_bass = left_db(&both[0], &in_kicks, late, learnt, n - late);
        let without = left_db(&alone[0], &in_kicks, late, learnt, n - late);
        // 9.4 dB with the bass key and 6.0 without it. A limiter
        // with no attack squeezes within the hit itself, which no
        // filter follows.
        assert!(
            with_bass <= -8.0,
            "{with_bass} dB of the kicks is not accounted for"
        );
        assert!(
            with_bass <= without - 2.0,
            "the bass key helped little: {with_bass} dB with it, {without} without"
        );
    }

    // Heard by the owner in his own song: the bass as found had the
    // voice in it. The quick gain was worked out from the whole
    // sound at once, and over 3 ms a bass note in one band goes with
    // a voice in another, a little, by chance; the gain wobbled with
    // the voice and the bass came out with the voice on it.
    #[test]
    fn a_voice_over_a_held_bass_note_does_not_get_into_the_bass_as_found() {
        let n = 3 * RATE as usize;
        let key = sine(55.0, 0.5, n);
        // Bursts of noise about 900 Hz, each dying away over a third
        // of a second, one after another: as loud as the bass.
        let one = hit(11, 900.0, 300.0, 0.5, 14_400);
        let starts: Vec<(&[f32], usize)> = (0..9).map(|i| (&one[..], 2_000 + i * 15_000)).collect();
        let voice = mixed(&starts, n);
        let mix: Vec<f32> = key.iter().zip(&voice).map(|(a, b)| 0.6 * a + b).collect();
        let silent = vec![0.0f32; n];
        let (_, _, sits, late) = fitted(&mix, [&silent, &key]);
        // What is in the bass as found that is not the note: the
        // note at whatever level and turn fits best is taken off,
        // and what is left is held against the voice.
        let turned = |i: usize| (2.0 * PI * 55.0 * i as f64 / RATE as f64).cos();
        let (from, to) = (72_000, n - late);
        let (mut ss, mut sc, mut cc, mut ws, mut wc) = (0.0f64, 0.0, 0.0, 0.0, 0.0);
        for i in from..to {
            let (a, b, w) = (key[i] as f64, turned(i), sits[1][i + late] as f64);
            ss += a * a;
            sc += a * b;
            cc += b * b;
            ws += w * a;
            wc += w * b;
        }
        let det = ss * cc - sc * sc;
        let (of_note, of_turned) = ((ws * cc - wc * sc) / det, (wc * ss - ws * sc) / det);
        let (mut not_note, mut of_voice) = (0.0f64, 0.0f64);
        for i in from..to {
            let w = sits[1][i + late] as f64 - of_note * key[i] as f64 - of_turned * turned(i);
            not_note += w * w;
            of_voice += (voice[i] as f64).powi(2);
        }
        // 33 dB under the voice; 23 with the gain worked out from
        // the whole sound at once.
        let came = db(not_note / of_voice);
        assert!(
            came <= -30.0,
            "{came} dB of the voice's power is in the bass as found"
        );
    }

    #[test]
    fn after_a_reset_fitted_keys_are_fitted_again_as_if_for_the_first_time() {
        let (chord, within, key, _) = hits_changed_on_the_way_in(5.0);
        let mix: Vec<f32> = chord.iter().zip(&within).map(|(a, b)| a + b).collect();
        let mut made = TransientSplit::new(RATE, WITHIN_MS);
        let run = |made: &mut TransientSplit| -> Vec<f32> {
            (0..96_000)
                .map(|i| {
                    made.next_fitted(mix[i], mix[i], [[key[i]; 2], [0.0; 2]])
                        .strikes[0]
                })
                .collect()
        };
        let first = run(&mut made);
        made.reset();
        let again = run(&mut made);
        assert!(first == again, "a reset left something of the keys behind");
    }

    #[test]
    fn a_silent_key_lets_nothing_strike() {
        let (chord, hits, _) = chord_and_hits();
        let mut made = TransientSplit::new(RATE, WITHIN_MS);
        let late = made.latency();
        let mut rests = Vec::new();
        for (a, b) in chord.iter().zip(&hits) {
            let key = if rests.len() % 2 == 0 {
                TransientKey::Hint([0.0; 2])
            } else {
                TransientKey::Within([0.0; 2])
            };
            let parts = made.next_keyed(a + b, a - b, key);
            assert_eq!(parts.strikes, [0.0; 2]);
            rests.push(parts.rest);
        }
        for i in late..chord.len() {
            let (a, b) = (chord[i - late], hits[i - late]);
            assert_eq!(rests[i], [a + b, a - b]);
        }
    }

    #[test]
    fn the_two_parts_of_a_keyed_split_sum_to_the_sound_delayed() {
        let (chord, hits, _) = chord_and_hits();
        let mut made = TransientSplit::new(RATE, WITHIN_MS);
        let late = made.latency();
        let mut sums = Vec::new();
        let mut any = 0.0f32;
        for (a, b) in chord.iter().zip(&hits) {
            let parts = made.next_keyed(a + b, a + 0.5 * b, TransientKey::Hint([*b, 0.5 * b]));
            any = any.max(parts.strikes[0].abs());
            sums.push([
                parts.strikes[0] as f64 + parts.rest[0] as f64,
                parts.strikes[1] as f64 + parts.rest[1] as f64,
            ]);
        }
        assert!(any > 0.05, "the key took nothing: {any}");
        for i in late..chord.len() {
            let (a, b) = (chord[i - late] as f64, hits[i - late] as f64);
            assert!((sums[i][0] - (a + b)).abs() < 1e-6);
            assert!((sums[i][1] - (a + 0.5 * b)).abs() < 1e-6);
        }
    }

    // How far a part goes over the sound around it: the most any
    // sample of it stands over the highest the sound itself reaches
    // within the split's own lateness either side, as a ratio.
    fn over_the_sound(part: &[f32], sound: &[f32], late: usize) -> f32 {
        let mut worst = 0.0f32;
        for i in 2 * late..sound.len() {
            let around = sound[i - 2 * late..=i]
                .iter()
                .fold(0.0f32, |most, x| most.max(x.abs()));
            worst = worst.max(part[i].abs() - around);
        }
        worst
    }

    // A note the split expects to go on, that stops or is pulled
    // down just as a hit lands, was once given back to the rest
    // where the sound no longer had it: the rest peaked over the
    // sound it was split from. Found on a finished mix, at a Length
    // of 60 ms. Neither part may ever stand over the sound around
    // it, whatever was foretold.
    #[test]
    fn neither_part_is_ever_over_the_sound_around_it() {
        let n = 48_000;
        let shape = TransientShape {
            length_ms: 60.0,
            ..TransientShape::default()
        };
        for (name, after) in [
            ("stops", 0.0f32),
            ("is pulled down", 0.2),
            ("turns over", -1.0),
        ] {
            for at in [24_000usize, 24_137, 24_301] {
                let bass = sine(70.0, 0.8, n);
                let mut sound: Vec<f32> = bass
                    .iter()
                    .enumerate()
                    .map(|(i, x)| if i < at { *x } else { after * x })
                    .collect();
                for (i, x) in hit(3, 1500.0, 20.0, 0.5, 4_000).iter().enumerate() {
                    sound[at + i] += x;
                }
                let (strikes, rest, late) = split_with(&sound, &shape);
                for (part, of) in [(&rest, "the rest"), (&strikes, "the strikes")] {
                    let over = over_the_sound(part, &sound, late);
                    assert!(
                        over <= 1e-6,
                        "a note that {name} at {at}: {of} is {over} over the sound"
                    );
                }
            }
        }
    }

    #[test]
    fn silence_in_is_silence_in_both_parts() {
        let mut made = TransientSplit::new(RATE, WITHIN_MS);
        for _ in 0..4_800 {
            assert_eq!(made.next(0.0, 0.0), TransientParts::default());
        }
        let snare = hit(71, 2000.0, 20.0, 0.8, 4_800);
        let mut heard = 0.0f32;
        for x in &snare {
            heard = heard.max(made.next(*x, *x).strikes[0].abs());
        }
        assert!(heard > 0.1);
        let mut last = TransientParts::default();
        for _ in 0..48_000 {
            last = made.next(0.0, 0.0);
        }
        assert_eq!(last, TransientParts::default());
    }

    #[test]
    fn reset_it_is_as_new() {
        let snare = hit(81, 2000.0, 20.0, 0.8, 4_800);
        let (mut used, mut fresh) = (
            TransientSplit::new(RATE, WITHIN_MS),
            TransientSplit::new(RATE, WITHIN_MS),
        );
        for x in &snare {
            used.next(*x, -*x);
        }
        used.reset();
        for x in &snare {
            assert_eq!(used.next(*x, -*x), fresh.next(*x, -*x));
        }
    }
    fn split_with(sound: &[f32], shape: &TransientShape) -> (Vec<f32>, Vec<f32>, usize) {
        let mut made = TransientSplit::new(RATE, WITHIN_MS);
        made.foretells = foretelling();
        made.set(shape);
        let (mut strikes, mut rest) = (Vec::new(), Vec::new());
        for x in sound {
            let parts = made.next(*x, *x);
            strikes.push(parts.strikes[0]);
            rest.push(parts.rest[0]);
        }
        (strikes, rest, made.latency())
    }

    // What it does to played sound, where there is some to hand: the
    // drums of a recording, and everything else in it, as two files
    // of one side each at 48 kHz, 32 bit floats, in the directory
    // `PLAYED` names (`drums.f32` and `rest.f32`). None is kept here.
    // The same again pushed into a limiter, as a mix is that reaches
    // one: louder, flatter, its hits no longer standing clear.
    // `PLAYED=/dir cargo test --release -p kit-dsp what_the_split_does_to_played_sound -- --ignored --nocapture`
    #[test]
    #[ignore]
    fn what_the_split_does_to_played_sound() {
        let Some((drums, rest)) = played() else {
            println!("no played sound: set PLAYED");
            return;
        };
        // Where the hits are, and what the key is, are the drums
        // themselves unless the recording says otherwise. A key of
        // its own is not pushed with the mix: only the first lines,
        // of the mix as recorded, mean anything with one.
        let starts = onsets(&played_too("hits.f32").unwrap_or(drums.clone()));
        let own_key = played_too("key.f32");
        println!(
            "{} drum hits found in {:.1} s",
            starts.len(),
            drums.len() as f32 / RATE
        );
        println!(
            "each line: peak over mean of the mix (dB) | hits the reading struck at, strikes a second away from any hit | over a hit's first 10 ms, the middle hit of them all: drums left in the rest, the rest come with the strikes (dB) | over the whole: left, come"
        );
        for push in [None, Some(6.0), Some(12.0), Some(18.0)] {
            let (drums, rest) = match push {
                Some(db) => pushed(&drums, &rest, db),
                None => (drums.clone(), rest.clone()),
            };
            let mix: Vec<f32> = drums.iter().zip(&rest).map(|(a, b)| a + b).collect();
            let peak = mix.iter().fold(0.0f32, |most, x| most.max(x.abs())) as f64;
            let crest = db(peak * peak * mix.len() as f64 / energy(&mix));
            match push {
                Some(db) => println!("pushed {db} dB into a limiter: {crest:.1}"),
                None => println!("as recorded: {crest:.1}"),
            }
            let key_of = |i: usize, drum: f32| own_key.as_ref().map_or(drum, |key| key[i]);
            for (length, keyed) in [(15.0f32, 0), (60.0, 0), (15.0, 1), (15.0, 2)] {
                let mut made = TransientSplit::new(RATE, WITHIN_MS);
                made.foretells = foretelling();
                made.set(&TransientShape {
                    length_ms: length,
                    ..TransientShape::default()
                });
                let late = made.latency();
                let (mut of_rest, mut of_drums) = (Vec::new(), Vec::new());
                // Where the reading starts to strike.
                let (mut struck, mut was) = (Vec::new(), false);
                for (i, (a, b)) in rest.iter().zip(&drums).enumerate() {
                    // Keyed, the drums themselves say where they are.
                    let k = key_of(i, *b);
                    let key = match keyed {
                        1 => Some(TransientKey::Hint([k, k])),
                        2 => Some(TransientKey::Within([k, k])),
                        _ => None,
                    };
                    let (parts, of) = made.step_keyed(a + b, a + b, key, [*a, *b]);
                    if keyed == 2 {
                        // The strikes are the key's and nothing
                        // else: all of them are counted as the
                        // drums', right or wrong.
                        of_rest.push(0.0);
                        of_drums.push(parts.strikes[0]);
                    } else {
                        of_rest.push(of[0] as f32);
                        of_drums.push(of[1] as f32);
                    }
                    let is = (0..TRANSIENT_BANDS).any(|band| made.reading.open(band) > 0.0);
                    if is && !was {
                        struck.push(i);
                    }
                    was = is;
                }
                let (from, to) = (12_000, drums.len() - late);
                let hits: Vec<usize> = starts
                    .iter()
                    .copied()
                    .filter(|at| *at >= from && *at + 480 < to)
                    .collect();
                // A hit is struck at if the reading starts within
                // 2 ms before it and 15 ms after.
                let heard = hits
                    .iter()
                    .filter(|at| struck.iter().any(|s| *s + 96 >= **at && *s <= **at + 720))
                    .count();
                let away = struck
                    .iter()
                    .filter(|s| **s >= from && **s < to)
                    .filter(|s| {
                        !starts
                            .iter()
                            .any(|at| **s + 240 >= *at && **s <= *at + 2_880)
                    })
                    .count();
                // Hit by hit, and the middle one of them: one loud
                // hit does not speak for the rest.
                let mut left: Vec<f64> = hits
                    .iter()
                    .map(|at| left_db(&of_drums, &drums, late, *at, *at + 480))
                    .collect();
                let mut come: Vec<f64> = hits
                    .iter()
                    .map(|at| share_db(&of_rest, &rest, late, *at, *at + 480))
                    .collect();
                println!(
                    "  {length} ms{} | {heard} of {}, {:.1} | {:.1}, {:.1} | {:.1}, {:.1}",
                    ["", ", the drums as a hint", ", the drums as a key within"][keyed],
                    hits.len(),
                    away as f32 * RATE / (to - from) as f32,
                    middle(&mut left),
                    middle(&mut come),
                    left_db(&of_drums, &drums, late, from, to),
                    share_db(&of_rest, &rest, late, from, to),
                );
                // For a closer look outside: what went to the
                // strikes of each, as late as the split is.
                if let (Ok(dir), None, 0) = (std::env::var("PLAYED_OUT"), push, keyed) {
                    for (name, part) in [("rest", &of_rest), ("drums", &of_drums)] {
                        let bytes: Vec<u8> =
                            part[late..].iter().flat_map(|x| x.to_le_bytes()).collect();
                        let path =
                            std::path::Path::new(&dir).join(format!("of_{name}_{length}.f32"));
                        std::fs::write(path, bytes).ok();
                    }
                }
            }
        }
    }

    // Keys that are in a mix but changed on the way: a recording as
    // `PLAYED` has it, with `key.f32` the drums as they were before
    // whatever was done to them, and `key_bass.f32` and `bass.f32`
    // the bass as it was and as it sits in the mix, if they are
    // there. The mix is `drums.f32` and `rest.f32` added.
    // `PLAYED=/dir cargo test --release -p kit-dsp what_fitted_keys_do -- --ignored --nocapture`
    #[test]
    #[ignore]
    fn what_fitted_keys_do_to_played_sound() {
        let (Some((drums, rest)), Some(key)) = (played(), played_too("key.f32")) else {
            println!("no played sound with a key: set PLAYED");
            return;
        };
        let n = drums.len().min(key.len());
        let silent = vec![0.0f32; n];
        let key_bass = played_too("key_bass.f32");
        let bass = played_too("bass.f32");
        let mix: Vec<f32> = drums.iter().zip(&rest).map(|(a, b)| a + b).collect();
        // The first two seconds are for the fit to be found in.
        let learnt = 96_000;
        let hits: Vec<usize> = onsets(&played_too("hits.f32").unwrap_or(drums.clone()))
            .into_iter()
            .filter(|at| *at >= learnt && *at + 2_400 < n - 480)
            .collect();
        println!("{} hits in {:.0} s", hits.len(), n as f32 / RATE);
        println!(
            "each line: the strikes against the drums as they sit in the mix, a hit's first 10 ms, the middle hit and every hit together (dB of the drums; lower is better) | the key as fitted against the same: whole, a hit's first 10 ms, its first 50 | the bass key as fitted against the bass in the mix | the mix less the fitted keys (dB of the mix): whole, at hits"
        );
        let together = |part: &[f32], whole: &[f32], late: usize, len: usize| {
            let (mut over, mut under) = (0.0, 0.0);
            for at in &hits {
                over += energy(&off(part, whole, late, *at, *at + len));
                under += energy(&whole[*at..*at + len]);
            }
            db(over / under)
        };
        let report = |name: &str, strikes: &[f32], sits: Option<&[Vec<f32>; 2]>, late: usize| {
            let mut each: Vec<f64> = hits
                .iter()
                .map(|at| left_db(strikes, &drums, late, *at, *at + 480))
                .collect();
            let mut line = format!(
                "  {name} | {:.1}, {:.1}",
                middle(&mut each),
                together(strikes, &drums, late, 480)
            );
            if let Some(sits) = sits {
                line += &format!(
                    " | {:.1}, {:.1}, {:.1}",
                    left_db(&sits[0], &drums, late, learnt, n - late),
                    together(&sits[0], &drums, late, 480),
                    together(&sits[0], &drums, late, 2_400)
                );
                line += &match &bass {
                    Some(bass) => {
                        format!(" | {:.1}", left_db(&sits[1], bass, late, learnt, n - late))
                    }
                    None => " | none".into(),
                };
                let both: Vec<f32> = sits[0].iter().zip(&sits[1]).map(|(a, b)| a + b).collect();
                line += &format!(
                    " | {:.1}, {:.1}",
                    left_db(&both, &mix, late, learnt, n - late),
                    together(&both, &mix, late, 480)
                );
            }
            println!("{line}");
        };
        // With no key and with the key as a hint, as before.
        for hinted in [false, true] {
            let mut made = TransientSplit::new(RATE, WITHIN_MS);
            let strikes: Vec<f32> = (0..n)
                .map(|i| {
                    let hint = hinted.then_some(TransientKey::Hint([key[i]; 2]));
                    made.step_keyed(mix[i], mix[i], hint, [0.0; 2]).0.strikes[0]
                })
                .collect();
            let name = if hinted {
                "the drum key as a hint"
            } else {
                "no key"
            };
            report(name, &strikes, None, made.latency());
        }
        let (strikes, _, sits, late) = fitted(&mix[..n], [&key[..n], &silent]);
        report("the drum key fitted", &strikes, Some(&sits), late);
        if let Some(key_bass) = &key_bass {
            let (strikes, _, sits, late) = fitted(&mix[..n], [&key[..n], &key_bass[..n]]);
            report("the drum and bass keys fitted", &strikes, Some(&sits), late);
        }
        // What the split takes of the drums when they are all there
        // is, by what stands over the drums' own bed in each band:
        // how a fitted key's strikes were first made, and why they
        // are not made so now.
        let truth: Vec<f32> = drums[..n].to_vec();
        let (strikes, _, _) = within(&truth, &truth);
        report("the drums alone, split by themselves", &strikes, None, late);
    }

    // What fitted keys leave between the sides: a mix and its keys in
    // two sides each, as `mix_l.f32`, `mix_r.f32`, `key_l.f32`,
    // `key_r.f32` and, if they are there, `key_bass_l.f32` and
    // `key_bass_r.f32`, in the folder `PLAYED_SIDES` names. No truth
    // is needed: it says how much of the mix's middle and of its
    // side is left once the fitted keys are taken out.
    // `PLAYED_SIDES=/dir cargo test --release -p kit-dsp between_the_sides -- --ignored --nocapture`
    #[test]
    #[ignore]
    fn what_fitted_keys_leave_between_the_sides() {
        let Ok(dir) = std::env::var("PLAYED_SIDES") else {
            println!("no played sound in two sides: set PLAYED_SIDES");
            return;
        };
        let read = |name: &str| -> Option<Vec<f32>> {
            let bytes = std::fs::read(std::path::Path::new(&dir).join(name)).ok()?;
            Some(
                bytes
                    .as_chunks::<4>()
                    .0
                    .iter()
                    .map(|b| f32::from_le_bytes(*b))
                    .collect(),
            )
        };
        let pair = |name: &str| {
            Some([
                read(&format!("{name}_l.f32"))?,
                read(&format!("{name}_r.f32"))?,
            ])
        };
        let (Some(mix), Some(key)) = (pair("mix"), pair("key")) else {
            println!("no mix and key there");
            return;
        };
        let n = mix[0].len();
        let bass = pair("key_bass").unwrap_or([vec![0.0; n], vec![0.0; n]]);
        let mut made = TransientSplit::new(RATE, WITHIN_MS);
        let late = made.latency();
        // Middle and side of: the mix, the mix less the keys as
        // found, and each key as found.
        let mut power = [[0.0f64; 2]; 4];
        for i in 0..n {
            made.next_fitted(
                mix[0][i],
                mix[1][i],
                [[key[0][i], key[1][i]], [bass[0][i], bass[1][i]]],
            );
            if i < 96_000 + late {
                continue;
            }
            let was = [mix[0][i - late] as f64, mix[1][i - late] as f64];
            let found = [made.fitted(0), made.fitted(1)].map(|k| k.map(|x| x as f64));
            let left = [
                was[0] - found[0][0] - found[1][0],
                was[1] - found[0][1] - found[1][1],
            ];
            for (sums, of) in power.iter_mut().zip([was, left, found[0], found[1]]) {
                sums[0] += (0.5 * (of[0] + of[1])).powi(2);
                sums[1] += (0.5 * (of[0] - of[1])).powi(2);
            }
        }
        println!(
            "the mix's side is {:.1} dB under its middle; the drums as found, {:.1}; the bass as found, {:.1}",
            db(power[0][1] / power[0][0]),
            db(power[2][1] / power[2][0]),
            db(power[3][1] / power[3][0])
        );
        println!(
            "the drum key is {} samples ahead of the mix and the bass key {} (nothing if none was found)",
            made.key_lag(0),
            made.key_lag(1)
        );
        println!(
            "with the keys as found taken out, what is left: {:.1} dB of the middle, {:.1} dB of the side",
            db(power[1][0] / power[0][0]),
            db(power[1][1] / power[0][1])
        );
    }

    // The same over many recordings at once: every folder in the one
    // `PLAYED_SETS` names is a recording as `PLAYED` has it. One line
    // each, as recorded and pushed 12 dB, with no key, and the middle
    // of them all. `HINTED=1` gives the drums themselves as a hint,
    // which says what the bands could take were every hit known;
    // `WITHIN=20` lets the split wait 20 ms; `SENSITIVITY=0.8` sets
    // how little counts; `FORETELL=0` is without the foretelling.
    // `PLAYED_SETS=/dir cargo test --release -p kit-dsp what_the_split_does_to_many_recordings -- --ignored --nocapture`
    #[test]
    #[ignore]
    fn what_the_split_does_to_many_recordings() {
        let Ok(sets) = std::env::var("PLAYED_SETS") else {
            println!("no recordings: set PLAYED_SETS");
            return;
        };
        let mut folders: Vec<_> = std::fs::read_dir(&sets)
            .map(|dir| dir.flatten().map(|entry| entry.path()).collect())
            .unwrap_or_default();
        folders.sort();
        let read = |path: std::path::PathBuf| -> Vec<f32> {
            std::fs::read(path)
                .unwrap_or_default()
                .as_chunks::<4>()
                .0
                .iter()
                .map(|b| f32::from_le_bytes(*b))
                .collect()
        };
        println!(
            "each, as recorded then pushed 12 dB: hits struck at (%) | a hit's first 10 ms, the middle hit: drums left, rest come | every hit's together: the same | the whole: rest come (dB)"
        );
        let hinted = std::env::var("HINTED").is_ok_and(|v| v == "1");
        // How long the split may wait: `WITHIN=20` for 20 ms.
        let within: f32 = std::env::var("WITHIN")
            .ok()
            .and_then(|v| v.parse().ok())
            .unwrap_or(WITHIN_MS);
        let sensitivity: Option<f32> = std::env::var("SENSITIVITY")
            .ok()
            .and_then(|v| v.parse().ok());
        let mut all: Vec<Vec<f64>> = vec![Vec::new(); 12];
        let line = |row: &[f64]| {
            row.chunks(6)
                .map(|r| {
                    format!(
                        "{:3.0}% | {:5.1}, {:5.1} | {:5.1}, {:5.1} | {:5.1}",
                        r[0], r[1], r[2], r[3], r[4], r[5]
                    )
                })
                .collect::<Vec<_>>()
                .join(" || ")
        };
        for folder in folders {
            let (drums, rest) = (
                read(folder.join("drums.f32")),
                read(folder.join("rest.f32")),
            );
            let n = drums.len().min(rest.len());
            if n < 96_000 {
                continue;
            }
            let (drums, rest) = (drums[..n].to_vec(), rest[..n].to_vec());
            let starts = onsets(&drums);
            let mut row = Vec::new();
            for push in [None, Some(12.0)] {
                let (drums, rest) = match push {
                    Some(db) => pushed(&drums, &rest, db),
                    None => (drums.clone(), rest.clone()),
                };
                let mut made = TransientSplit::new(RATE, within);
                made.foretells = foretelling();
                if let Some(sensitivity) = sensitivity {
                    made.set(&TransientShape {
                        sensitivity,
                        ..TransientShape::default()
                    });
                }
                let late = made.latency();
                let (mut of_rest, mut of_drums) = (Vec::new(), Vec::new());
                let (mut struck, mut was) = (Vec::new(), false);
                for (i, (a, b)) in rest.iter().zip(&drums).enumerate() {
                    // The drums themselves as a hint say how much
                    // the bands could take, were every hit known.
                    let key = hinted.then_some(TransientKey::Hint([*b, *b]));
                    let (_, of) = made.step_keyed(a + b, a + b, key, [*a, *b]);
                    of_rest.push(of[0] as f32);
                    of_drums.push(of[1] as f32);
                    let is = (0..TRANSIENT_BANDS).any(|band| made.reading.open(band) > 0.0);
                    if is && !was {
                        struck.push(i);
                    }
                    was = is;
                }
                let (from, to) = (12_000, n - late);
                let hits: Vec<usize> = starts
                    .iter()
                    .copied()
                    .filter(|at| *at >= from && *at + 480 < to)
                    .collect();
                let heard = hits
                    .iter()
                    .filter(|at| struck.iter().any(|s| *s + 96 >= **at && *s <= **at + 720))
                    .count();
                let mut left: Vec<f64> = hits
                    .iter()
                    .map(|at| left_db(&of_drums, &drums, late, *at, *at + 480))
                    .collect();
                let mut come: Vec<f64> = hits
                    .iter()
                    .map(|at| share_db(&of_rest, &rest, late, *at, *at + 480))
                    .collect();
                // And every hit's first 10 ms together, where the
                // loud hits count for what they are.
                let together = |part: &[f32], whole: &[f32], left: bool| {
                    let (mut over, mut under) = (0.0, 0.0);
                    for at in &hits {
                        over += if left {
                            energy(&off(part, whole, late, *at, *at + 480))
                        } else {
                            energy(&part[*at + late..*at + late + 480])
                        };
                        under += energy(&whole[*at..*at + 480]);
                    }
                    db(over / under)
                };
                row.extend([
                    100.0 * heard as f64 / hits.len().max(1) as f64,
                    middle(&mut left),
                    middle(&mut come),
                    together(&of_drums, &drums, true),
                    together(&of_rest, &rest, false),
                    share_db(&of_rest, &rest, late, from, to),
                ]);
            }
            let name = folder.file_name().map(|n| n.to_string_lossy().to_string());
            println!("  {:12} {}", name.unwrap_or_default(), line(&row));
            for (i, value) in row.iter().enumerate() {
                if value.is_finite() {
                    all[i].push(*value);
                }
            }
        }
        let mid: Vec<f64> = all.iter_mut().map(|v| middle(v)).collect();
        println!("  {:12} {}", "the middle", line(&mid));
    }

    // What it does, beyond what the tests hold it to: the table in
    // `docs/transients.md`.
    // `cargo test --release -p kit-dsp what_the_split_does -- --ignored --nocapture`
    #[test]
    #[ignore]
    fn what_the_split_does() {
        for rate in [44_100.0, 48_000.0, 96_000.0, 192_000.0] {
            for within in [1.0, 2.0, 5.0] {
                let made = TransientSplit::new(rate, within);
                println!(
                    "at {rate} within {within} ms: {} samples late ({:.2} ms), {} bands",
                    made.latency(),
                    made.latency() as f32 * 1000.0 / rate,
                    made.bands()
                );
            }
        }
        let lengths = [15.0f32, 30.0, 60.0];
        let shape = |length_ms: f32| TransientShape {
            length_ms,
            ..TransientShape::default()
        };
        let at = 20_000;
        println!(
            "a click on a 440 Hz tone, 5 ms either side: left in the rest, tone come with it (dB)"
        );
        let bed = sine(440.0, 0.25, 30_000);
        let mut one = vec![0.0f32; 4];
        one[0] = 0.8;
        for (name, click) in [
            ("a burst at 6 kHz", hit(3, 6000.0, 2.0, 0.6, 2_000)),
            ("a burst at 1.5 kHz", hit(3, 1500.0, 4.0, 1.5, 2_000)),
            ("one sample", one),
        ] {
            let click = lone(&click, at, 30_000);
            let (of_bed, of_click, late) = followed(&bed, &click, &shape(15.0));
            let (from, to) = (at - 240, at + 240);
            println!(
                "  {name}: {:.1}, {:.1}",
                left_db(&of_click, &click, late, from, to),
                share_db(&of_bed, &bed, late, from, to)
            );
        }
        println!(
            "a burst at 6 kHz, and at 300 Hz, on other beds: left of it, bed come with it (dB)"
        );
        let n = 48_000;
        let glide = |f: &dyn Fn(f64) -> f64, level: &dyn Fn(f64) -> f64| -> Vec<f32> {
            let mut turn = 0.0f64;
            (0..n)
                .map(|i| {
                    let t = i as f64 / RATE as f64;
                    turn += 2.0 * PI * f(t) / RATE as f64;
                    (level(t) * turn.sin()) as f32
                })
                .collect()
        };
        let mut hiss = Noise(17);
        let beds: Vec<(&str, Vec<f32>)> = vec![
            ("a steady tone at 440 Hz", glide(&|_| 440.0, &|_| 0.25)),
            (
                "the same with vibrato, 6 Hz, half a semitone",
                glide(
                    &|t| 440.0 * 2f64.powf(0.5 / 12.0 * (2.0 * PI * 6.0 * t).sin()),
                    &|_| 0.25,
                ),
            ),
            (
                "the same with tremolo, 6 Hz, 6 dB",
                glide(&|_| 440.0, &|t| {
                    0.25 * 10f64.powf(-3.0 / 20.0 * (1.0 + (2.0 * PI * 6.0 * t).sin()))
                }),
            ),
            (
                "a note dying away, a third in 200 ms",
                glide(&|_| 440.0, &|t| 0.5 * (-t / 0.2).exp()),
            ),
            (
                "a tone gliding an octave a second",
                glide(&|t| 220.0 * 2f64.powf(t), &|_| 0.25),
            ),
            (
                "a chord of twelve notes",
                (0..n)
                    .map(|i| {
                        let t = i as f64 / RATE as f64;
                        (0..12)
                            .map(|k| {
                                let hz =
                                    110.0 * 2f64.powf((k * 7 % 24) as f64 / 12.0 + k as f64 / 5.0);
                                0.04 * (2.0 * PI * hz * t + k as f64).sin()
                            })
                            .sum::<f64>() as f32
                    })
                    .collect(),
            ),
            ("steady noise", (0..n).map(|_| 0.1 * hiss.next()).collect()),
        ];
        for (name, bed) in &beds {
            let mut row = format!("  {name}:");
            for (hz, ms, level) in [(6000.0, 2.0, 0.6), (300.0, 20.0, 6.0)] {
                let click = lone(&hit(3, hz, ms, level, 4_000), 24_000, n);
                let (of_bed, of_click, late) = followed(bed, &click, &shape(15.0));
                let (from, to) = (24_000 - 240, 24_000 + 480);
                row += &format!(
                    " {:.1}, {:.1} |",
                    left_db(&of_click, &click, late, from, to),
                    share_db(&of_bed, bed, late, from, to)
                );
            }
            println!("{row}");
        }
        // One stretch of noise says little: twelve of them.
        let mut sums = [0.0f64; 4];
        for seed in 0..12u64 {
            let mut hiss = Noise(100 + seed);
            let bed: Vec<f32> = (0..n).map(|_| 0.1 * hiss.next()).collect();
            for (j, (hz, ms, level)) in [(6000.0, 2.0, 0.6), (300.0, 20.0, 6.0)]
                .into_iter()
                .enumerate()
            {
                let click = lone(&hit(3 + seed, hz, ms, level, 4_000), 24_000, n);
                let (of_bed, of_click, late) = followed(&bed, &click, &shape(15.0));
                let (from, to) = (24_000 - 240, 24_000 + 480);
                sums[2 * j] += left_db(&of_click, &click, late, from, to) / 12.0;
                sums[2 * j + 1] += share_db(&of_bed, &bed, late, from, to) / 12.0;
            }
        }
        println!(
            "  steady noise, twelve times over: {:.1}, {:.1} | {:.1}, {:.1} |",
            sums[0], sums[1], sums[2], sums[3]
        );
        println!(
            "a hat 25 dB under a bass note, by length: left of its first 5 ms, of its 30 ms, bass come with it"
        );
        let bass = sine(55.0, 0.9, 30_000);
        let hat = lone(&hit(41, 9000.0, 10.0, 0.05, 3_000), at, 30_000);
        for length in lengths {
            let (of_bass, of_hat, late) = followed(&bass, &hat, &shape(length));
            println!(
                "  {length} ms: {:.1}, {:.1}, {:.1}",
                left_db(&of_hat, &hat, late, at, at + 240),
                left_db(&of_hat, &hat, late, at, at + 1_440),
                share_db(&of_bass, &bass, late, at, at + 960)
            );
        }
        println!("a kick alone, by length: how much of its power is in the strikes");
        let sound = lone(&kick(0.9, 12_000), 4_800, 24_000);
        for length in lengths {
            let (strikes, _, late) = split_with(&sound, &shape(length));
            let kept =
                energy(&strikes[4_800 + late..16_800 + late]) / energy(&sound[4_800..16_800]);
            println!("  {length} ms: {kept:.2}");
        }
        println!(
            "a kick over a bass note at 55 Hz, by length: kick left (first 30 ms), bass come with it"
        );
        let low = sine(55.0, 0.4, 30_000);
        let thud = lone(&kick(0.9, 9_000), at, 30_000);
        for length in lengths {
            let (of_bass, of_kick, late) = followed(&low, &thud, &shape(length));
            println!(
                "  {length} ms: {:.1}, {:.1}",
                left_db(&of_kick, &thud, late, at, at + 1_440),
                share_db(&of_bass, &low, late, at, at + 1_440)
            );
        }
        println!(
            "a note at 1 kHz swelling in over a 220 Hz one: how much of its power goes to the strikes"
        );
        for ms in [3.0, 10.0, 30.0, 100.0, 300.0] {
            let n = 48_000;
            let under: Vec<f32> = sine(220.0, 0.2, n);
            let swell: Vec<f32> = (0..n)
                .map(|i| {
                    let t = i as f64 / RATE as f64;
                    let since = (t - 0.4) * 1000.0;
                    let up = match since {
                        x if x <= 0.0 => 0.0,
                        x if x >= ms => 1.0,
                        x => 0.5 - 0.5 * (PI * x / ms).cos(),
                    };
                    (0.3 * up * (2.0 * PI * 1000.0 * (t - 0.4)).sin()) as f32
                })
                .collect();
            let (_, of_swell, late) = followed(&under, &swell, &shape(15.0));
            // The half second from where it starts.
            println!(
                "  over {ms} ms: {:.1} dB",
                share_db(&of_swell, &swell, late, 19_200, 43_200)
            );
        }
        println!("kicks, snares and hats on a chord, by length: the chord in the strikes;");
        println!("left of each kind's first 10 ms; how true the rest is to the chord and");
        println!("the strikes to the hits, with what they were before in brackets");
        let (chord, hits, starts) = chord_and_hits();
        let sound: Vec<f32> = chord.iter().zip(&hits).map(|(a, b)| a + b).collect();
        for length in lengths {
            let (of_chord, of_hits, late) = followed(&chord, &hits, &shape(length));
            let (strikes, rest, _) = split_with(&sound, &shape(length));
            let n = sound.len() - late;
            let mut left = [0.0f64; 3];
            let mut count = [0.0f64; 3];
            for (k, at) in starts.iter().enumerate() {
                left[k % 3] += left_db(&of_hits, &hits, late, *at, at + 480);
                count[k % 3] += 1.0;
            }
            println!(
                "  {length} ms: {:.1} dB | kick {:.1} snare {:.1} hat {:.1} dB | chord {:.1} ({:.1}) hits {:.1} ({:.1})",
                share_db(&of_chord, &chord, late, 9_600, n),
                left[0] / count[0],
                left[1] / count[1],
                left[2] / count[2],
                true_to(&rest, &chord, late, 9_600),
                true_to(&sound, &chord, 0, 9_600),
                true_to(&strikes, &hits, late, 9_600),
                true_to(&sound, &hits, 0, 9_600),
            );
        }
        println!("what the strikes hold from 20 to 2 ms ahead of a strike, against their most:");
        for (bed_hz, hz, ms) in [
            (440.0, 6000.0, 2.0),
            (110.0, 1800.0, 30.0),
            (880.0, 300.0, 40.0),
        ] {
            let bed = sine(bed_hz, 0.25, 30_000);
            let strike = hit(5, hz, ms, 1.0, 4_000);
            let level = (0.03 * 4_000.0 / energy(&strike)).sqrt() as f32;
            let strike: Vec<f32> = strike.iter().map(|x| x * level * 4.0).collect();
            let sound = mixed(&[(&bed, 0), (&strike, at)], 30_000);
            let (strikes, _, late) = split(&sound);
            let most = |from: usize, to: usize| {
                (from..to - 48)
                    .map(|i| energy(&strikes[i..i + 48]))
                    .fold(0.0f64, f64::max)
            };
            println!(
                "  a strike at {hz} Hz over {bed_hz}: {:.1} dB",
                db(most(at + late - 960, at + late - 96 + 48) / most(at + late, at + late + 4_000))
            );
        }
    }

    // `cargo test --release -p kit-dsp what_the_split_costs -- --ignored --nocapture`
    #[test]
    #[ignore]
    fn what_the_split_costs() {
        let mut noise = Noise(3);
        let sound: Vec<f32> = (0..RATE as usize).map(|_| 0.3 * noise.next()).collect();
        let snare = hit(11, 1800.0, 30.0, 0.8, 9_000);
        let busy: Vec<f32> = (0..RATE as usize).map(|i| snare[i % 9_000]).collect();
        for (name, sound) in [("steady noise", &sound), ("a hit every 190 ms", &busy)] {
            for within in [1.0, 5.0] {
                let mut made = TransientSplit::new(RATE, within);
                let mut sum = 0.0f32;
                let (mut best, mut worst) = (f64::MAX, f64::MAX);
                for _ in 0..20 {
                    let began = std::time::Instant::now();
                    let mut slowest = 0.0f64;
                    for block in sound.chunks(16) {
                        let at = std::time::Instant::now();
                        for x in block {
                            sum += made.next(*x, -*x * 0.5).strikes[0];
                        }
                        slowest = slowest.max(at.elapsed().as_secs_f64());
                    }
                    best = best.min(began.elapsed().as_secs_f64());
                    // The machine pauses a test now and then: the
                    // pass it paused least in is the split's own.
                    worst = worst.min(slowest);
                }
                println!(
                    "{name}, within {within} ms: {:.0} ns a sample, {:.2}% of a core at 48 kHz; the slowest 16 samples {:.1}% of their time ({sum})",
                    best * 1e9 / sound.len() as f64,
                    best * 100.0,
                    worst * 100.0 * RATE as f64 / 16.0
                );
            }
        }
    }
}
