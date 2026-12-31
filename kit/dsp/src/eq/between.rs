//! Slopes between the sixes.
//!
//! A Butterworth cut is one over one and `x` to twice its order, and there
//! is no reason but the filters it is made of for the order to be a whole
//! number. At one that is not, some of what it is made of is as ever: a pair
//! of poles for each two of the order, the nearest there are. What is left
//! is half a pair at the most, one way or the other, and is no pole at any
//! one pitch but spread over all of them past the corner, thinly. How much
//! of it is under each pitch has a form of its own (`under`), so it can be
//! said to a hair with a few poles and zeros in turn, each pair of them
//! worth what is spread between two pitches and with its middle where that
//! has its own: a ladder of small steps, as a straight tilt is.
//!
//! A shelf is two such cuts, one over the other a little apart in pitch, so
//! what is left of it lies between the two and a little either side; and a
//! flat bell is a shelf in another measure of pitch.

use super::{EQ_GAIN, EqBand, SLOPE_STEP, Shape};
use std::f64::consts::PI;

/// The most steps a slope has.
const MOST_RUNGS: usize = 9;
// How far down a cut's steps go, in dB. Past that it falls by the nearest
// slope there is without them.
const DOWN: f64 = 80.0;
// The furthest apart two steps are, in e-folds of pitch. Twice as close
// comes to half as far out, which is under a tenth of a dB as it is.
const APART: f64 = 1.3;
// How far past either end of hearing the steps of a slope under 6 go, in
// e-folds, and at how many pitches between the two it is put level.
const PAST_HEARING: f64 = 2.6;
const HEARD_AT: usize = 24;
// The points and shares of a sum over a step (Gauss's, of eight).
const POINTS: [(f64, f64); 4] = [
    (0.183_434_642_495_650, 0.362_683_783_378_362),
    (0.525_532_409_916_329, 0.313_706_645_877_887),
    (0.796_666_477_413_627, 0.222_381_034_453_374),
    (0.960_289_856_497_536, 0.101_228_536_290_376),
];

/// The steps of one slope, of a high cut or a high shelf that lifts, each
/// pitch against the corner's: where each has its pole and where its zero.
#[derive(Debug, Clone, Copy)]
pub(super) struct Rungs {
    steps: [[f64; 2]; MOST_RUNGS],
    count: usize,
    // How many times up all of it goes, as a power: for a slope so gentle
    // that it is still under way at the end of hearing.
    up: f64,
}

/// How many pairs of poles a slope of `order` sixes has. One of an odd
/// number of them has a pole over, and one of less than a six has none.
pub(super) fn pairs(order: f64) -> usize {
    (0.5 * (order - 1.0)).ceil().max(0.0) as usize
}

// How much is left, in poles, or in zeros where there is a pair too many.
fn left_of(order: f64) -> f64 {
    order - 2.0 * pairs(order) as f64
}

// How many poles, less zeros, there are under a pitch of e to the `at`
// against the corner's, of those that are in no pair. It is how far round
// the inside of the cut's power has turned on that side of it, where a pole
// is worth half a turn.
fn under(at: f64, order: f64, left: f64) -> f64 {
    let v = (2.0 * order * at).clamp(-300.0, 300.0).exp();
    let (sin, cos) = (PI * left).sin_cos();
    (v * sin).atan2(1.0 + v * cos) / PI
}

impl Rungs {
    pub(super) const NONE: Self = Self {
        steps: [[1.0; 2]; MOST_RUNGS],
        count: 0,
        up: 1.0,
    };

    // One for what `under` has between two pitches: worth as much, and as
    // far along.
    fn step(&mut self, from: f64, to: f64, under: impl Fn(f64) -> f64) {
        let (middle, half) = (0.5 * (from + to), 0.5 * (to - from));
        let (much, along) = POINTS
            .iter()
            .fold((0.0, 0.0), |(much, along), (at, share)| {
                let (one, two) = (under(middle - at * half), under(middle + at * half));
                (much + share * (one + two), along + share * at * (two - one))
            });
        // What is there, and how far past the middle it lies.
        let worth = much * half;
        if worth.abs() < 1e-9 || self.count == MOST_RUNGS {
            return;
        }
        let at = middle + along / much * half;
        self.steps[self.count] = [(at - 0.5 * worth).exp(), (at + 0.5 * worth).exp()];
        self.count += 1;
    }

    fn cut(order: f64) -> Self {
        let left = left_of(order);
        let mut all = Self::NONE;
        let under = |at: f64| under(at, order, left);
        // From where there is something to where the cut is all the way down,
        // in steps that are closest at the corner, where it turns.
        let (from, to) = (
            -(2.5 / order).min(1.5),
            DOWN / (20.0 * order * std::f64::consts::LOG10_2) * std::f64::consts::LN_2,
        );
        let widths = |k: usize| match k {
            0 => 3.0 / order,
            _ => (7.5 / order).min(APART),
        };
        let mut ends = [0.0; MOST_RUNGS];
        let mut count = 0;
        while count + 1 < MOST_RUNGS && (count == 0 || ends[count - 1] < to - from) {
            ends[count] = widths(count) + if count > 0 { ends[count - 1] } else { 0.0 };
            count += 1;
        }
        let fit = (to - from) / ends[count - 1];
        let mut last = from;
        for end in &ends[..count] {
            let next = from + end * fit;
            all.step(last, next, under);
            last = next;
        }
        // All that is spread past there is, from here, one of a whole pole's
        // worth further up. Its other end is out of the way.
        let far = to - 0.5 * left.abs().ln();
        let ends = [far.exp(), (far + 3.0).exp()];
        all.steps[all.count] = if left > 0.0 { ends } else { [ends[1], ends[0]] };
        all.count += 1;
        all
    }

    // One of less than 6 dB an octave, for which there is no pair of poles
    // and no end either: it is still turning far past hearing, so its steps
    // go evenly over what is heard and a little more, from `ends` e-folds
    // under and over its pitch. They come to what they come to at the far
    // end, so all of it is put level with what it is to be, `law`, a power
    // at a pitch, over what is heard.
    fn gentle(ends: [f64; 2], under: impl Fn(f64) -> f64, law: impl Fn(f64) -> f64) -> Self {
        let mut all = Self::NONE;
        let [from, to] = ends;
        let wide = (to - from) / MOST_RUNGS as f64;
        for k in 0..MOST_RUNGS {
            let from = from + wide * k as f64;
            all.step(from, from + wide, &under);
        }
        let (first, last) = (from + PAST_HEARING, to - PAST_HEARING);
        let off: f64 = (0..=HEARD_AT)
            .map(|k| {
                let at = first + (last - first) * k as f64 / HEARD_AT as f64;
                law(at).ln() - all.power(at.exp()).ln()
            })
            .sum();
        all.up = (off / (HEARD_AT + 1) as f64).exp();
        all
    }

    // What it does as a power at `x` times the corner's pitch.
    fn power(&self, x: f64) -> f64 {
        self.iter()
            .map(|[pole, zero]| {
                (pole / zero).powi(2) * (x * x + zero * zero) / (x * x + pole * pole)
            })
            .product()
    }

    // A high shelf's, whose corners are each `half` from its pitch, in as
    // many steps as one whose are `far` from it needs.
    fn shelf(order: f64, half: f64, far: f64) -> Self {
        let left = left_of(order);
        let mut all = Self::NONE;
        let to = half + 2.5 / order;
        let count = (2.0 * (far + 2.5 / order) / APART.min(5.0 / order))
            .ceil()
            .clamp(1.0, MOST_RUNGS as f64);
        let wide = 2.0 * to / count;
        for k in 0..count as usize {
            let from = -to + wide * k as f64;
            all.step(from, from + wide, |at| {
                under(at - half, order, left) - under(at + half, order, left)
            });
            if all.count == k {
                // One that comes to nothing at this gain keeps its place.
                all.steps[k] = [(from + 0.5 * wide).exp(); 2];
                all.count += 1;
            }
        }
        all
    }

    /// Those of a band as it is held, or none where its slope is one of the
    /// sixes: of the cut a low cut is turned over, and of the lift a cut
    /// undoes.
    pub(super) fn of(band: &EqBand) -> Self {
        let Some(order) = band.between() else {
            return Self::NONE;
        };
        let half_of = |db: f32| 0.5 * db.abs() as f64 / 20.0 * std::f64::consts::LN_10 / order;
        let half = half_of(band.gain_db);
        // One that follows the level is made of as many wherever it is, so
        // that it can be mixed from what it is at two gains.
        let range = band.dynamic.map_or(0.0, |set| set.range_db);
        let end = half_of((band.gain_db + range).clamp(-EQ_GAIN, EQ_GAIN));
        // From its pitch to either end of what is heard, and a little past.
        let ends = [20.0, 20_000.0].map(|end| (end / band.hz as f64).ln());
        let ends = [ends[0] - PAST_HEARING, ends[1] + PAST_HEARING];
        let raised = |at: f64| (2.0 * order * at).exp();
        let cut = |at| under(at, order, order);
        match band.shape {
            Shape::LowCut if order < 1.0 => {
                Self::gentle([-ends[1], -ends[0]], cut, |at| 1.0 / (1.0 + raised(at)))
            }
            Shape::HighCut if order < 1.0 => Self::gentle(ends, cut, |at| 1.0 / (1.0 + raised(at))),
            Shape::LowCut | Shape::HighCut => Self::cut(order),
            _ if order < 1.0 => Self::gentle(
                ends,
                |at| cut(at - half) - cut(at + half),
                |at| (1.0 + raised(at + half)) / (1.0 + raised(at - half)),
            ),
            _ => Self::shelf(order, half, half.max(end)),
        }
    }

    /// How many times up all of it goes.
    pub(super) fn up(&self) -> f64 {
        self.up.sqrt()
    }

    /// Each step's pole and zero.
    pub(super) fn iter(&self) -> impl Iterator<Item = [f64; 2]> + '_ {
        self.steps[..self.count].iter().copied()
    }

    /// The same for a low cut, whose pitches are turned over, and where its
    /// last step is a zero with no pole near it, that zero by itself. Its
    /// pole would be all but at nothing, where a sound that has stopped goes
    /// on for seconds, and what it lifts there is all under the cut: so it
    /// is not a step but one of the zeros the cut has at nothing, put here.
    pub(super) fn low(mut self) -> (Self, Option<f64>) {
        for step in &mut self.steps[..self.count] {
            *step = step.map(|at| 1.0 / at);
        }
        let last = self.steps[self.count.saturating_sub(1)];
        if self.count == 0 || last[0] > last[1] {
            return (self, None);
        }
        self.count -= 1;
        (self, Some(last[1]))
    }

    /// How far round they turn what is `x` times the corner's pitch.
    pub(super) fn turn(&self, x: f64) -> f64 {
        self.iter()
            .map(|[pole, zero]| (x / zero).atan() - (x / pole).atan())
            .sum()
    }
}

/// `slope` in sixes, where it is not a whole number of them.
pub(super) fn order(slope: u32) -> Option<f64> {
    (!slope.is_multiple_of(SLOPE_STEP)).then(|| slope as f64 / SLOPE_STEP as f64)
}
