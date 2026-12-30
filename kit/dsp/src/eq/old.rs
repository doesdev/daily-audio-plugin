//! Shelves as two old circuits have them, worked out from their parts
//! (`docs/eq.md`, "Old units' curves"). Nothing in here bends: it is the
//! linear half of each and no more.
//!
//! What sets one apart is what moves when its gain does. A clean shelf is
//! half its gain at its pitch whatever that is. A knob in a circuit is a
//! part of a filter, so turning it moves the pitch as well, each circuit
//! its own way.

use super::{
    Analog, Coefs, EQ_SHELF_Q, EqBand, Fitted, LOW, Shape, TOP_HZ, dot, first, numerator, phi,
    second,
};
use std::f64::consts::PI;

/// Which circuit a shelf is one of, in the order `kit::EQ_CURVES` has
/// them. Nothing to a band that is no shelf.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EqCurve {
    /// No circuit: half its gain at its pitch, always.
    Clean,
    /// A passive one: resistors and capacitors with a loss, made up for
    /// after. Its pitch is where most of the gain is there already, and a
    /// little gain reaches further than a lot. A low shelf that lifts can
    /// have its own cut turned up with it, which leaves a dip past it.
    Passive,
    /// A tone control in the feedback of an amplifier: the side of the turn
    /// nearest the middle stays about where it is, and more gain is found
    /// further out.
    Feedback,
}

impl EqCurve {
    /// From a setting's place in `kit::EQ_CURVES`.
    pub fn of(setting: f32) -> Self {
        match setting.round().max(0.0) as usize {
            1 => Self::Passive,
            2 => Self::Feedback,
            _ => Self::Clean,
        }
    }
}

// The passive one's parts, in thousands of ohms: what is before it, what
// is across it, and the two its sound is taken between.
const BEFORE: f64 = 10.0;
const ACROSS: f64 = 1.0;
const TAKEN: (f64, f64) = (1.0, 10.0);
// Its capacitors, as how far round a thousand ohms turns each at the
// pitch it is set to: the lift's, the cut's, and the high cut's. Each is
// the mean of what fits a unit as measured at its dial's places, which
// agree.
const LIFTS: f64 = 0.206;
const CUTS: f64 = 0.0066;
const HIGH: f64 = 8.44;
// What is left before the high cut's when it is all the way up.
const LEAST: f64 = 0.075;
// The cut's whole knob, and the lift it goes with.
const CUT_KNOB: f64 = 100.0;
const LIFT_KNOB_DB: f64 = 16.0;
// The width a shelf's setting starts at is a hair over the flat one, and
// is the cut not turned at all.
const UNTURNED: f64 = 0.712;
// The tone control's treble knob against what its bass half puts beside
// it: 100k against twice 58k. No unit's: half or twice that is within a
// quarter of a dB at a gain of 6.
const BESIDE: f64 = 0.86;
// So little gain that its pitch is nowhere is held to this many times.
const FURTHEST: f64 = 200.0;

/// Top and bottom of what an analog one is: so much without s, with it,
/// and with its square, s in units of the band's pitch.
pub(super) type Ratio = [[f64; 3]; 2];

// A shelf of 6 dB an octave, `gain` times up on its own side of `at` times
// the pitch.
fn shelf(low: bool, gain: f64, at: f64) -> Ratio {
    let (root, at) = (gain.sqrt(), at.clamp(1.0 / FURTHEST, FURTHEST));
    match low {
        true => [[root * at, 1.0, 0.0], [at / root, 1.0, 0.0]],
        false => [[at, root, 0.0], [at, 1.0 / root, 0.0]],
    }
}

fn upside_down([top, under]: Ratio) -> Ratio {
    [under, top]
}

// The passive one's lift, `gain` times at the bottom, with so much of its
// cut turned up as well.
fn passive_lift(gain: f64, cut: f64) -> Ratio {
    let taken = TAKEN.0 + TAKEN.1;
    let whole = ACROSS + taken;
    // Past what there is to give back, what is before it is larger.
    let at_rest = |before: f64| TAKEN.1 * ACROSS / (whole * before + ACROSS * taken);
    let before = BEFORE.max(1.4 * gain * TAKEN.1 * ACROSS / whole - ACROSS * taken / whole);
    let rest = at_rest(before);
    // The knob that gives that much at the bottom, given the cut.
    let across = ACROSS * (cut + taken) / (cut + whole);
    let share = TAKEN.1 * ACROSS / (cut + whole);
    let level = gain * rest;
    let lift = (level * (before + across) - share) / (1.0 - level);
    let (b, c) = (LIFTS * lift, CUTS * cut);
    // Each with s times a capacitor's turn: `u` is 1 + c s, `v` 1 + b s.
    let uv = [1.0, b + c, b * c];
    let top = [
        lift * (cut + whole) + TAKEN.1 * ACROSS * uv[0],
        lift * whole * c + TAKEN.1 * ACROSS * uv[1],
        TAKEN.1 * ACROSS * uv[2],
    ];
    // v (before (cut + whole u) + across (cut + taken u)) + lift (cut + whole u)
    let (still, turns) = ((before + ACROSS) * cut, before * whole + ACROSS * taken);
    let under = [
        still + turns * uv[0] + lift * (cut + whole),
        still * b + turns * uv[1] + lift * whole * c,
        turns * uv[2],
    ];
    [top.map(|part| part / rest), under]
}

// The passive one's cut, the other way up: `gain` times is how far down.
fn passive_cut(gain: f64) -> Ratio {
    let taken = TAKEN.0 + TAKEN.1;
    let whole = (ACROSS + taken) * BEFORE + ACROSS * taken;
    let cut = whole * (gain - 1.0) / (BEFORE + ACROSS);
    let zero = 1.0 / (CUTS * cut);
    shelf(true, gain, zero * gain.sqrt())
}

// Its high cut, the same.
fn passive_high(gain: f64) -> Ratio {
    let taken = TAKEN.0 + TAKEN.1;
    // What is across it at the very top, against what is at the bottom.
    let (fixed, moves) = (BEFORE * taken, BEFORE + taken);
    let left = fixed / (gain * (fixed + moves) - moves);
    let gone = 1.0 - left;
    let knob = 0.5 * (gone + (gone * gone + 4.0 * gone * LEAST).sqrt());
    let (knob, least) = match knob <= 1.0 {
        true => (knob, LEAST),
        false => (1.0, left / gone),
    };
    let zero = 1.0 / (HIGH * (knob - knob * knob + least));
    let pole = 1.0 / (HIGH * (knob + least));
    let pole = (fixed + moves) / (fixed / pole + moves / zero);
    shelf(false, gain, pole * gain.sqrt())
}

// Where the tone control's treble turns, which its bass half has a hand in.
fn feedback_high(gain: f64) -> f64 {
    let b = gain * (1.0 + BESIDE) + 1.0 - BESIDE;
    let knob = 2.0 / (b + (b * b - 4.0 * BESIDE * (gain - 1.0)).sqrt());
    let still = 0.5 * (1.0 + 0.5 * BESIDE);
    still / ((1.0 - knob) * (1.0 + BESIDE * knob)) * gain.sqrt()
}

/// What the band is as its circuit has it, or none for a clean one. It is
/// worked out for how far it goes and turned over for the other way, as
/// far as the circuit is the same both ways; the passive one's low shelf is
/// not, and has a knob for each.
pub(super) fn ratio(band: &EqBand) -> Option<Ratio> {
    let low = match band.shape {
        Shape::LowShelf => true,
        Shape::HighShelf => false,
        _ => return None,
    };
    let curve = band.curve();
    if curve == EqCurve::Clean {
        return None;
    }
    let far = 10f64.powf((band.gain_db as f64).abs().max(1e-4) / 20.0);
    let up = band.gain_db >= 0.0;
    let lifted = match (curve, low) {
        (EqCurve::Feedback, true) => shelf(true, far, 2.0 * far.sqrt() / (1.0 + far)),
        (EqCurve::Feedback, false) => shelf(false, far, feedback_high(far)),
        (_, false) => passive_high(far),
        (_, true) if !up => passive_cut(far),
        (_, true) => {
            let flat = UNTURNED;
            let turned = ((band.q as f64 - flat) / (EQ_SHELF_Q.1 as f64 - flat)).clamp(0.0, 1.0);
            // Most of what it does is in the first tenth of it, so it goes
            // by its square, as such a knob is made to.
            let cut = CUT_KNOB * turned * turned;
            passive_lift(far, cut * band.gain_db as f64 / LIFT_KNOB_DB)
        }
    };
    Some(if up { lifted } else { upside_down(lifted) })
}

/// How much that is at `x` times the band's pitch, as a ratio of powers.
pub(super) fn power([top, under]: &Ratio, x: f64) -> f64 {
    let of = |c: &[f64; 3]| (c[0] - c[2] * x * x).powi(2) + (c[1] * x).powi(2);
    of(top) / of(under)
}

/// And how far round, in radians.
pub(super) fn turn([top, under]: &Ratio, x: f64) -> f64 {
    let of = |c: &[f64; 3]| (c[1] * x).atan2(c[0] - c[2] * x * x);
    of(top) - of(under)
}

/// The section that does it, the band's pitch at `w` radians a sample.
pub(super) fn section(ratio: &Ratio, w: f64, rate: f64) -> Coefs {
    let [top, under] = ratio;
    // Nothing with s squared in it, or so little that it is past all
    // there is to hear.
    if under[2] < 1e-12 * under[0] {
        // Right at the bottom, at the top and between them, wherever the
        // turn itself is.
        let mid = (w * (under[0] * top[0] / (under[1] * top[1])).sqrt()).min(0.45 * PI);
        return first(mid, |x| power(ratio, x * mid / w)).svf();
    }
    let parts = |c: &[f64; 3]| -> Analog { [c[1] / c[2], c[0] / c[2]] };
    // Resistors and capacitors alone never ring: its poles are two of the
    // first order, and may be as far apart as can be.
    let half = 0.5 * under[1] / under[2];
    let far = half + (half * half - under[0] / under[2]).max(0.0).sqrt();
    let near = under[0] / under[2] / far;
    if w * far < LOW {
        return second(w, &parts(top), &parts(under), false, rate);
    }
    two_poles(ratio, w, [near, far], rate).svf()
}

// Its poles where the analog ones are, and its top right at the bottom of
// hearing and at two pitches more, whichever two leave it nearest between.
fn two_poles(ratio: &Ratio, w: f64, at: [f64; 2], rate: f64) -> Fitted {
    let heard = (2.0 * PI * TOP_HZ / rate).min(0.95 * PI);
    // What each has gone down by in a sample, and what is left.
    let gone = at.map(|x| -(-w * x).exp_m1());
    let a = [gone[0] + gone[1] - 2.0, (1.0 - gone[0]) * (1.0 - gone[1])];
    let pa = [
        (gone[0] * gone[1]).powi(2),
        ((2.0 - gone[0]) * (2.0 - gone[1])).powi(2),
        -4.0 * a[1],
    ];
    let asked = |turn: f64| power(ratio, turn / w);
    let none = pa[0] * asked(0.0);
    let fit = |one: f64, two: f64| {
        let (p, r) = (phi(one), phi(two));
        let to = |turn: f64, p: &[f64; 3]| dot(pa, *p) * asked(turn) - none * p[0];
        let (up, over) = (to(one, &p), to(two, &r));
        let det = p[1] * r[2] - p[2] * r[1];
        let made = [
            none,
            (up * r[2] - p[2] * over) / det,
            (p[1] * over - up * r[1]) / det,
        ];
        // One that is the power of no filter at some pitch is no use.
        let half = 0.5 * (made[0].max(0.0).sqrt() + made[1].max(0.0).sqrt());
        (made[1] > 0.0 && half * half + made[2] > 0.0).then_some(made)
    };
    // Pitches evenly apart to the ear, to the top of what is heard.
    const LOOKS: usize = 17;
    let looks: [f64; LOOKS] =
        std::array::from_fn(|k| heard * 2f64.powf(-0.6 * (LOOKS - 1 - k) as f64));
    let wants = looks.map(asked);
    let worst = |made: [f64; 3]| {
        looks
            .iter()
            .zip(&wants)
            .fold(0.0f64, |worst, (turn, want)| {
                let p = phi(*turn);
                worst.max((dot(made, p) / dot(pa, p) / want).max(1e-30).ln().abs())
            })
    };
    // As near as nothing is where both the poles are past the top.
    let mut best = (
        f64::INFINITY,
        [none, pa[1] * asked(heard), pa[2] * asked(heard)],
    );
    for (k, one) in looks.iter().enumerate().step_by(2) {
        for two in looks[k + 1..].iter().step_by(3) {
            if let Some(made) = fit(*one, *two) {
                let off = worst(made);
                if off < best.0 {
                    best = (off, made);
                }
            }
        }
    }
    Fitted {
        b: numerator(best.1),
        a,
    }
}

#[cfg(test)]
mod tests {
    use super::super::{EQ_Q_FLAT, Eq, Place, eq_analog_db};
    use super::*;

    type C = (f64, f64);
    const NONE: C = (0.0, 0.0);
    // As good as a wire, in thousands of ohms.
    const WIRE: f64 = 1e-7;

    fn times(a: C, b: C) -> C {
        (a.0 * b.0 - a.1 * b.1, a.0 * b.1 + a.1 * b.0)
    }

    fn part(a: C, b: C) -> C {
        let size = b.0 * b.0 + b.1 * b.1;
        let (re, im) = times(a, (b.0, -b.1));
        (re / size, im / size)
    }

    // A circuit as what is let through between its points, solved as it
    // stands: nothing in `ratio` is used here, so the one is a check of the
    // other.
    struct Net {
        rows: Vec<Vec<C>>,
        into: Vec<C>,
    }

    impl Net {
        fn new(points: usize) -> Self {
            Self {
                rows: vec![vec![NONE; points]; points],
                into: vec![NONE; points],
            }
        }

        fn lets(&mut self, a: usize, b: usize, by: C) {
            for (i, j) in [(a, b), (b, a)] {
                self.rows[i][i].0 += by.0;
                self.rows[i][i].1 += by.1;
                self.rows[i][j].0 -= by.0;
                self.rows[i][j].1 -= by.1;
            }
        }

        fn ohms(&mut self, a: usize, b: usize, k: f64) {
            self.lets(a, b, (1.0 / k.max(WIRE), 0.0));
        }

        // To nought, or from the one volt that goes in.
        fn ground(&mut self, a: usize, by: C) {
            self.rows[a][a].0 += by.0;
            self.rows[a][a].1 += by.1;
        }

        fn fed(&mut self, a: usize, k: f64) {
            let by = 1.0 / k.max(WIRE);
            self.ground(a, (by, 0.0));
            self.into[a].0 += by;
        }

        fn solve(mut self) -> Vec<C> {
            let many = self.into.len();
            let size = |c: C| c.0.hypot(c.1);
            for col in 0..many {
                let most = (col..many)
                    .max_by(|a, b| size(self.rows[*a][col]).total_cmp(&size(self.rows[*b][col])))
                    .unwrap();
                self.rows.swap(col, most);
                self.into.swap(col, most);
                for row in (0..many).filter(|row| *row != col) {
                    let by = part(self.rows[row][col], self.rows[col][col]);
                    for k in col..many {
                        let off = times(by, self.rows[col][k]);
                        self.rows[row][k].0 -= off.0;
                        self.rows[row][k].1 -= off.1;
                    }
                    let off = times(by, self.into[col]);
                    self.into[row].0 -= off.0;
                    self.into[row].1 -= off.1;
                }
            }
            (0..many)
                .map(|k| part(self.into[k], self.rows[k][k]))
                .collect()
        }
    }

    // The whole passive circuit at `x` times its pitch, its three knobs in
    // thousands of ohms or as a share: what comes out for one volt in.
    fn passive(x: f64, lift: f64, cut: f64, high: f64) -> C {
        let mut net = Net::new(6);
        let turns = |c: f64| (0.0, c * x);
        net.fed(0, 10.0);
        net.ohms(0, 1, (1.0 - high) * 1.0);
        net.ohms(1, 2, high * 1.0);
        // The high cut's capacitor and what is before it, in a row.
        let c = turns(HIGH);
        net.lets(1, 2, part(c, (1.0, c.1 * LEAST)));
        net.ohms(0, 3, cut);
        net.lets(0, 3, turns(CUTS));
        net.ohms(3, 4, 1.0);
        net.ohms(4, 2, 10.0);
        net.ohms(2, 5, lift);
        net.lets(2, 5, turns(LIFTS));
        net.ground(5, (1.0 / WIRE, 0.0));
        net.solve()[4]
    }

    fn db(c: C) -> f64 {
        20.0 * c.0.hypot(c.1).log10()
    }

    fn shelf_of(shape: Shape, curve: EqCurve, hz: f32, gain_db: f32, q: f32) -> EqBand {
        EqBand {
            on: true,
            shape,
            hz,
            gain_db,
            ..EqBand::default()
        }
        .curved(curve, q)
    }

    const X: [f64; 9] = [0.05, 0.3, 1.0, 2.0, 5.0, 10.0, 30.0, 100.0, 400.0];

    #[test]
    fn a_passive_shelf_is_what_the_whole_circuit_does() {
        let near = |gain: f32, shape, knobs: (f64, f64, f64), q: f32| {
            let band = shelf_of(shape, EqCurve::Passive, 100.0, gain, q);
            let ratio = ratio(&band).unwrap();
            for x in X {
                let (is, rest) = (
                    passive(x, knobs.0, knobs.1, knobs.2),
                    passive(x, 0.0, 0.0, 0.0),
                );
                let is = db(is) - db(rest);
                let ours = 10.0 * power(&ratio, x).log10();
                assert!(
                    (is - ours).abs() < 0.01,
                    "{gain} dB at {x}: {is} and {ours}"
                );
            }
        };
        // What each knob gives at its far end, from the circuit itself.
        let far = |x: f64, lift, cut, high| {
            (db(passive(x, lift, cut, high)) - db(passive(x, 0.0, 0.0, 0.0))) as f32
        };
        for lift in [0.3, 2.0, 10.0] {
            near(
                far(1e-9, lift, 0.0, 0.0),
                Shape::LowShelf,
                (lift, 0.0, 0.0),
                EQ_Q_FLAT,
            );
        }
        for cut in [3.0, 30.0, 100.0] {
            near(
                far(1e-9, 0.0, cut, 0.0),
                Shape::LowShelf,
                (0.0, cut, 0.0),
                EQ_Q_FLAT,
            );
        }
        for high in [0.2, 0.6, 1.0] {
            near(
                far(1e9, 0.0, 0.0, high),
                Shape::HighShelf,
                (0.0, 0.0, high),
                EQ_Q_FLAT,
            );
        }
        // Both low knobs at once: the cut goes up with the lift.
        for (lift, turned) in [(10.0, 1.0), (4.0, 0.5)] {
            let mut cut = 50.0;
            for _ in 0..60 {
                cut = CUT_KNOB * turned * far(1e-9, lift, cut, 0.0) as f64 / LIFT_KNOB_DB;
            }
            let q = UNTURNED as f32 + (turned as f32).sqrt() * (EQ_SHELF_Q.1 - UNTURNED as f32);
            near(
                far(1e-9, lift, cut, 0.0),
                Shape::LowShelf,
                (lift, cut, 0.0),
                q,
            );
        }
    }

    #[test]
    fn a_passive_shelf_is_what_was_measured_of_a_real_one() {
        // Read off curves published of a unit with one knob all the way up,
        // by the pitch its dial says, to a few tenths of a dB.
        let lifts: [(f32, &[(f32, f32)]); 3] = [
            (
                30.0,
                &[(20.0, 14.8), (50.0, 10.8), (100.0, 6.4), (200.0, 2.7)],
            ),
            (
                60.0,
                &[
                    (20.0, 15.9),
                    (50.0, 14.1),
                    (100.0, 10.6),
                    (200.0, 6.2),
                    (500.0, 1.8),
                ],
            ),
            (
                100.0,
                &[
                    (20.0, 16.2),
                    (100.0, 13.4),
                    (200.0, 9.6),
                    (500.0, 4.0),
                    (1000.0, 1.3),
                ],
            ),
        ];
        let cuts: [(f32, &[(f32, f32)]); 3] = [
            (
                30.0,
                &[
                    (20.0, -19.1),
                    (50.0, -16.2),
                    (100.0, -11.8),
                    (200.0, -6.8),
                    (500.0, -1.9),
                ],
            ),
            (
                60.0,
                &[
                    (20.0, -19.8),
                    (100.0, -16.2),
                    (200.0, -11.8),
                    (500.0, -5.5),
                    (1000.0, -2.1),
                ],
            ),
            (
                100.0,
                &[
                    (50.0, -19.4),
                    (100.0, -18.3),
                    (500.0, -9.3),
                    (1000.0, -4.9),
                    (2000.0, -2.0),
                ],
            ),
        ];
        let highs: [(f32, &[(f32, f32)]); 3] = [
            (
                5e3,
                &[
                    (1e3, -4.8),
                    (2e3, -9.4),
                    (5e3, -15.8),
                    (1e4, -19.2),
                    (2e4, -20.5),
                ],
            ),
            (
                1e4,
                &[
                    (1e3, -2.3),
                    (2e3, -5.7),
                    (5e3, -12.0),
                    (1e4, -16.7),
                    (2e4, -19.4),
                ],
            ),
            (
                2e4,
                &[
                    (1e3, -0.9),
                    (2e3, -2.3),
                    (5e3, -7.0),
                    (1e4, -12.1),
                    (2e4, -16.4),
                ],
            ),
        ];
        for (shape, gain, dials) in [
            (Shape::LowShelf, 16.3, lifts),
            (Shape::LowShelf, -20.3, cuts),
            (Shape::HighShelf, -21.0, highs),
        ] {
            for (dial, seen) in dials {
                let band = shelf_of(shape, EqCurve::Passive, dial, gain, EQ_Q_FLAT);
                for (hz, was) in seen {
                    let is = eq_analog_db(&band, 192_000.0, *hz);
                    assert!(
                        (is - was).abs() < 0.8,
                        "{gain} dB at {dial}: {hz} Hz is {is}, was {was}"
                    );
                }
            }
        }
    }

    #[test]
    fn a_feedback_shelf_is_what_the_whole_circuit_does() {
        // 22k either side of a 100k bass knob with a capacitor across it, 22k
        // from its slider, and a 100k treble knob with a capacitor from its
        // own. The amplifier holds the last point at nought by what it puts
        // out, so what it puts out is found from two volts: one in, one out.
        let into = |x: f64, bass: f64, treble: f64, (cb, ct): (f64, f64), end: usize| -> C {
            let mut net = Net::new(6);
            for (side, at) in [(0, 0), (1, 5)] {
                let by = 1.0 / WIRE;
                net.ground(at, (by, 0.0));
                net.into[at].0 += if side == end { by } else { 0.0 };
            }
            net.ohms(0, 1, 22.0);
            net.ohms(1, 2, bass * 100.0);
            net.ohms(2, 3, (1.0 - bass) * 100.0);
            net.lets(1, 3, (0.0, cb * x));
            net.ohms(3, 5, 22.0);
            net.ground(2, (1.0 / 22.0, 0.0));
            net.ohms(0, 4, treble * 100.0);
            net.ohms(4, 5, (1.0 - treble) * 100.0);
            net.ground(4, (0.0, ct * x));
            let at = net.solve();
            let (a, b) = (at[2], times(at[4], (0.0, ct * x)));
            (a.0 / 22.0 + b.0, a.1 / 22.0 + b.1)
        };
        let whole = |x: f64, bass: f64, treble: f64, caps: (f64, f64)| {
            db(into(x, bass, treble, caps, 0)) - db(into(x, bass, treble, caps, 1))
        };
        // Each half by itself, turning where the knob in the middle turns.
        let caps = (144.0 / 2.0 / (22.0 * 100.0) * 2.0, 0.0);
        let g = 1.0 / 116.0;
        let treble = g * 0.04 / (g + 0.02);
        for knob in [0.02, 0.2, 0.4, 0.7, 0.95] {
            for (shape, bass, high, caps, end) in [
                (Shape::LowShelf, knob, 0.5, (caps.0 * 0.5, 0.0), 1e-9),
                (Shape::HighShelf, 0.5, knob, (0.0, treble), 1e9),
            ] {
                let gain = whole(end, bass, high, caps);
                let band = shelf_of(shape, EqCurve::Feedback, 1000.0, gain as f32, EQ_Q_FLAT);
                let ratio = ratio(&band).unwrap();
                for x in X {
                    let is = whole(x, bass, high, caps);
                    let ours = 10.0 * power(&ratio, x).log10();
                    assert!(
                        (is - ours).abs() < 0.03,
                        "{shape:?} {gain} dB at {x}: {is} and {ours}"
                    );
                }
            }
        }
    }

    #[test]
    fn a_shelf_of_a_circuit_is_near_what_it_was_asked_to_be() {
        // To 5 kHz, 12 and 18, with what puts the top right after every
        // band: one at 1 kHz or under, and one over it, to 30 dB. A clean
        // one of 6 dB an octave is 0.61, 0.55 and 0.20.
        const MOST: [[f32; 3]; 2] = [[0.2, 0.25, 0.25], [0.4, 0.4, 0.25]];
        for rate in [44_100.0f32, 48_000.0, 96_000.0] {
            let mut worst = [[0.0f32; 3]; 2];
            for curve in [EqCurve::Passive, EqCurve::Feedback] {
                for shape in [Shape::LowShelf, Shape::HighShelf] {
                    for hz in [20.0, 60.0, 300.0, 1000.0, 4000.0, 12_000.0] {
                        for gain in [-30.0, -12.0, -3.0, 0.5, 6.0, 16.0, 30.0] {
                            for q in [EQ_Q_FLAT, 0.708, 0.71, 0.73, 0.8, 1.0, 1.3, 2.0] {
                                let band = shelf_of(shape, curve, hz, gain, q);
                                let mut eq = Eq::new(rate);
                                eq.set(0, &band);
                                eq.settle();
                                for at in 0..59 {
                                    let at_hz = 20.0 * 2f32.powf(at as f32 / 6.0);
                                    let off = eq.response(at_hz, Place::Left).0
                                        - eq_analog_db(&band, rate, at_hz);
                                    assert!(off.is_finite());
                                    let part = [5000.0, 12_000.0].map(|top| at_hz > top);
                                    let part = part.into_iter().filter(|over| *over).count();
                                    let most = &mut worst[(hz > 1000.0) as usize][part];
                                    *most = most.max(off.abs());
                                }
                            }
                        }
                    }
                }
            }
            println!("EQ {rate} a circuit's shelf {worst:.2?}");
            assert!(
                (0..6).all(|k| worst[k / 3][k % 3] < MOST[k / 3][k % 3]),
                "{worst:?}"
            );
        }
    }

    #[test]
    #[ignore = "a measurement, run by itself"]
    fn what_making_a_circuits_shelf_costs() {
        for (curve, q) in [
            (EqCurve::Clean, 0.71),
            (EqCurve::Passive, 0.71),
            (EqCurve::Passive, 1.3),
        ] {
            let band = shelf_of(Shape::LowShelf, curve, 300.0, 9.0, q);
            let from = std::time::Instant::now();
            for k in 0..2000 {
                let hz = 300.0 + k as f32 * 0.01;
                std::hint::black_box(super::super::sections(&EqBand { hz, ..band }, 48_000.0));
            }
            println!(
                "EQ {curve:?} {q}: {:.2} us to make",
                from.elapsed().as_secs_f64() * 500.0
            );
        }
    }

    #[test]
    fn a_shelf_of_a_circuit_can_follow_the_level() {
        use super::super::{EqDynamic, STEPS, steps, swings};
        for curve in [EqCurve::Passive, EqCurve::Feedback] {
            for shape in [Shape::LowShelf, Shape::HighShelf] {
                let band = EqBand {
                    dynamic: Some(EqDynamic {
                        range_db: -16.0,
                        ..EqDynamic::default()
                    }),
                    ..shelf_of(shape, curve, 300.0, 8.0, 1.1)
                };
                assert!(swings(&band));
                // At each step it is the shelf it would be set to that gain.
                for (k, made) in steps(&band, 48_000.0).iter().enumerate() {
                    let gain_db = 8.0 - 16.0 * k as f32 / (STEPS - 1) as f32;
                    let set = EqBand { gain_db, ..band };
                    for hz in [40.0f32, 300.0, 2000.0] {
                        let at = 2.0 * PI * hz as f64 / 48_000.0;
                        let is = 20.0 * super::super::section_at(made, at).0.log10();
                        let asked = eq_analog_db(&set, 48_000.0, hz) as f64;
                        assert!((is - asked).abs() < 0.12, "{set:?} {hz}: {is}, {asked}");
                    }
                }
            }
        }
    }

    #[test]
    fn both_low_knobs_of_a_passive_one_leave_a_dip_past_the_lift() {
        let at = |q: f32, hz: f32| {
            let band = shelf_of(Shape::LowShelf, EqCurve::Passive, 60.0, 12.0, q);
            eq_analog_db(&band, 48_000.0, hz)
        };
        let least = |q: f32| {
            (0..80)
                .map(|k| at(q, 40.0 * 2f32.powf(k as f32 / 10.0)))
                .fold(0.0, f32::min)
        };
        assert!(least(EQ_Q_FLAT) > -0.01, "one knob dips");
        assert!((-3.0..-2.0).contains(&least(1.1)), "{}", least(1.1));
        assert!((-6.3..-5.8).contains(&least(2.0)), "{}", least(2.0));
        for q in [EQ_Q_FLAT, 1.1, 2.0] {
            assert!(
                (at(q, 0.05) - 12.0).abs() < 0.05,
                "and the bottom is as set"
            );
        }
    }

    #[test]
    fn a_circuit_is_nothing_to_a_band_that_is_no_shelf() {
        for shape in [
            Shape::Bell,
            Shape::LowCut,
            Shape::HighCut,
            Shape::Notch,
            Shape::BandPass,
            Shape::Tilt,
            Shape::AllPass,
        ] {
            let plain = EqBand {
                on: true,
                shape,
                gain_db: 6.0,
                ..EqBand::default()
            };
            assert_eq!(plain.curved(EqCurve::Passive, 2.0), plain);
            assert_eq!(plain.curved(EqCurve::Feedback, 2.0), plain);
        }
    }
}
