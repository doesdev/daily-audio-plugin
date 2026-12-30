//! Shelves, and a bell, as three old circuits have them, worked out from their parts
//! (`docs/eq.md`, "Old units' curves"). Nothing in here bends: it is the
//! linear half of each and no more.
//!
//! What sets one apart is what moves when its gain does. A clean shelf is
//! half its gain at its pitch whatever that is. A knob in a circuit is a
//! part of a filter, so turning it moves the pitch as well, each circuit
//! its own way.

use super::{
    Analog, Coefs, EQ_SHELF_Q, EqBand, Fitted, LOW, Shape, TOP_HZ, dot, first, numerator, phi,
    poles, powers, second,
};
use std::f64::consts::PI;

/// Which circuit a shelf is one of, in the order `kit::EQ_CURVES` has
/// them. Nothing to a band that is no shelf, but for the console's, which
/// has a bell too.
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
    /// A mixing console's: a high shelf whose pitch moves with its gain, a
    /// low one that swells before it turns and dips past it, and a coil's
    /// bell, wide when it does little and narrower the more it does.
    Console,
}

impl EqCurve {
    /// From a setting's place in `kit::EQ_CURVES`.
    pub fn of(setting: f32) -> Self {
        match setting.round().max(0.0) as usize {
            1 => Self::Passive,
            2 => Self::Feedback,
            3 => Self::Console,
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

// The console's parts, in thousands of ohms and billionths of a farad. Its
// high shelf: what is at each end of the knob, the knob, the capacitor at
// each end and the one its slider has. The low one's two ends and its
// slider are beside it when it is switched out, with the 12 its slider
// then has to earth through the capacitor between.
const HIGH_ENDS: f64 = 0.62;
const CONSOLE_KNOB: f64 = 10.0;
const HIGH_CAPS: (f64, f64) = (22.0, 15.0);
const BESIDE_HIGH: f64 = 2.0 * 6.2 + 2.0 * 12.0;
const HIGH_HZ: f64 = 12_000.0;
// That capacitor lets go of its 12 well under where this one turns. Were
// it followed there the shelf would be two filters: this much more at the
// very bottom, top and under alike, is the same to a twentieth of a dB.
const LETS_GO: f64 = 1.2;
// Its low shelf: what is at each end, the knob, what the slider goes
// through and what is under the capacitors, and the capacitor between.
const LOW_ENDS: f64 = 6.2;
const LOW_KNOB: f64 = 50.0;
const LOW_SLIDER: f64 = 12.0;
const LOW_UNDER: f64 = 12.0;
const LOW_BETWEEN: f64 = 10.0;
// What its switch has either side, by the pitch it says.
const LOW_CAPS: [(f64, f64); 4] = [(35.0, 200.0), (60.0, 100.0), (110.0, 47.0), (220.0, 15.0)];
// Its middle band: what its slider goes through before the coil, and what
// the two ends and the amplifier have between them (6.8, 6.8 and 8.2).
const MIDDLE_SLIDER: f64 = 2.7;
const MIDDLE_FLAT: f64 = 6.8 + 2.0 * 8.2;
// By the pitch its switch says: how much the coil and its capacitor each
// hold back where they ring, and the coil's own wire.
const COILS: [(f64, f64, f64); 6] = [
    (360.0, 4.42, 0.3),
    (700.0, 4.838, 0.225),
    (1600.0, 4.523, 0.144),
    (3200.0, 4.149, 0.04),
    (4800.0, 6.684, 0.04),
    (7200.0, 9.315, 0.04),
];

/// Top and bottom of what an analog one is: so much without s, with it,
/// with its square and so on, s in units of the band's pitch.
pub(super) type Ratio = [[f64; 5]; 2];

// One with nothing past the square.
type Plain = [[f64; 3]; 2];

// A shelf of 6 dB an octave, `gain` times up on its own side of `at` times
// the pitch.
fn shelf(low: bool, gain: f64, at: f64) -> Plain {
    let (root, at) = (gain.sqrt(), at.clamp(1.0 / FURTHEST, FURTHEST));
    match low {
        true => [[root * at, 1.0, 0.0], [at / root, 1.0, 0.0]],
        false => [[at, root, 0.0], [at, 1.0 / root, 0.0]],
    }
}

// The passive one's lift, `gain` times at the bottom, with so much of its
// cut turned up as well.
fn passive_lift(gain: f64, cut: f64) -> Plain {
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
fn passive_cut(gain: f64) -> Plain {
    let taken = TAKEN.0 + TAKEN.1;
    let whole = (ACROSS + taken) * BEFORE + ACROSS * taken;
    let cut = whole * (gain - 1.0) / (BEFORE + ACROSS);
    let zero = 1.0 / (CUTS * cut);
    shelf(true, gain, zero * gain.sqrt())
}

// Its high cut, the same.
fn passive_high(gain: f64) -> Plain {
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

// The value at `hz` of what a switch has at each of its places, evenly
// between them to the ear, and that of the nearest past its ends.
fn between_places(places: impl Iterator<Item = (f64, f64)>, hz: f64) -> f64 {
    let mut last: Option<(f64, f64)> = None;
    for (at, is) in places {
        if hz <= at {
            return last.map_or(is, |(from, was)| {
                was * (is / was).powf((hz / from).ln() / (at / from).ln())
            });
        }
        last = Some((at, is));
    }
    last.map_or(0.0, |(_, is)| is)
}

// Where on its way from one end a knob is: the nearer of the two where
// `a t^2 - b t + c` is nothing.
fn knob(a: f64, b: f64, c: f64) -> f64 {
    (2.0 * c / (b + (b * b - 4.0 * a * c).max(0.0).sqrt())).clamp(0.0, 0.5)
}

// The console's high shelf, `gain` times up at the very top.
fn console_high(gain: f64) -> Plain {
    let (r, flat, over) = (CONSOLE_KNOB, BESIDE_HIGH, gain - 1.0);
    // Past what its ends leave it, they are smaller.
    let half = 0.5 * (flat + r);
    let ends = HIGH_ENDS.min((half * half + r * flat / over).sqrt() - half);
    let turned = knob(
        over * r * r,
        r * (over * r + flat * (gain + 1.0)),
        flat * (ends + r - gain * ends) - over * ends * (ends + r),
    );
    let (near, far) = (ends + r * turned, ends + r * (1.0 - turned));
    let (each, slider) = (1.0 / HIGH_CAPS.0, 1.0 / HIGH_CAPS.1);
    let per = 2.0 * PI * HIGH_HZ * 1e-6;
    // Each end is a resistor and a capacitor in a row, and what is let
    // through goes by the other one's against both and the slider's.
    let side = |other: f64| {
        [
            LETS_GO * each * (each + 2.0 * slider),
            per * ((near + far) * (each + slider) + flat * each),
            per * per * (near * far + flat * other),
        ]
    };
    [side(far), side(near)]
}

// Sums and products of what goes by s and its powers.
type Powers = [f64; 6];

fn times(a: &Powers, b: &Powers) -> Powers {
    let mut out = [0.0; 6];
    for (i, a) in a.iter().enumerate() {
        for (j, b) in b.iter().enumerate().take(6 - i) {
            out[i + j] += a * b;
        }
    }
    out
}

fn sum<const N: usize>(parts: [(f64, Powers); N]) -> Powers {
    std::array::from_fn(|k| parts.iter().map(|(by, part)| by * part[k]).sum())
}

// The console's low shelf, `gain` times up at the very bottom, set to `hz`,
// with the high one's knob in the middle: that is on the same amplifier and
// has no switch to take it out, and it is what brings the shelf back to
// nothing. The two knobs' ends and what is between them are solved as they
// stand.
fn console_low(gain: f64, hz: f64) -> Ratio {
    let ends = LOW_ENDS.min(LOW_KNOB / (gain - 1.0));
    let turned = (ends + LOW_KNOB - gain * ends) / (LOW_KNOB * (1.0 + gain));
    // A hair off its end, or it is one capacitor fewer.
    let turned = turned.clamp(1e-5, 0.5);
    let (near, far) = (LOW_KNOB * turned, LOW_KNOB * (1.0 - turned));
    let of = |still: f64, turns: f64| -> Powers { [still, turns, 0.0, 0.0, 0.0, 0.0] };
    // What the switch's capacitors let through, the one between, all there
    // is at an end but the knob, at the slider and under the capacitors.
    let y = of(0.0, between_places(LOW_CAPS.into_iter(), hz));
    let q = of(0.0, LOW_BETWEEN);
    let x = of(1.0 / ends, y[1]);
    let slider = of(1.0 / LOW_SLIDER, LOW_BETWEEN);
    let under = of(1.0 / LOW_UNDER, 2.0 * y[1] + LOW_BETWEEN);
    let (yy, qq, qy) = (times(&y, &y), times(&q, &q), times(&q, &y));
    let u = sum([(1.0, times(&x, &under)), (-1.0, yy)]);
    let v = times(&x, &sum([(1.0, times(&x, &under)), (-2.0, yy)]));
    let whole = sum([
        (2.0, u),
        (1.0, times(&slider, &under)),
        (-1.0, qq),
        (-2.0, yy),
        (-4.0, qy),
        (LOW_KNOB, v),
        (LOW_KNOB, times(&slider, &u)),
        (-LOW_KNOB, times(&qq, &x)),
        (-2.0 * LOW_KNOB, times(&qy, &x)),
        (near * far, times(&slider, &v)),
        (-near * far, times(&qq, &times(&x, &x))),
    ]);
    // The high one in the middle: so much, and a capacitor in a row.
    let beside = HIGH_ENDS + 0.5 * CONSOLE_KNOB;
    let beside = of(1.0 / HIGH_CAPS.0 + 2.0 / HIGH_CAPS.1, beside);
    let side = |near: f64, far: f64| {
        let end = of(1.0 + far / ends, far * y[1]);
        let sent = sum([
            (1.0, times(&end, &under)),
            (near - far, yy),
            (near, times(&qy, &end)),
        ]);
        sum([
            (1.0 / (ends * LOW_SLIDER), times(&sent, &beside)),
            (1.0, times(&of(0.0, 1.0), &whole)),
        ])
    };
    // Past the ends of the switch it is the shape it has there, moved.
    let per = 2.0 * PI * 1e-6 * hz.clamp(LOW_CAPS[0].0, LOW_CAPS[3].0);
    [side(near, far), side(far, near)]
        .map(|side| std::array::from_fn(|k| side[k] * per.powi(k as i32)))
}

/// How narrow the console's middle band is at `hz` and `gain_db`, as a
/// bell's Q: what the coil and its capacitor hold back against all there is
/// in their way, some of which is the knob.
pub(super) fn console_q(hz: f64, gain_db: f64) -> f64 {
    let gain = 10f64.powf(gain_db.abs() / 20.0);
    let rings = between_places(COILS.iter().map(|c| (c.0, c.1)), hz);
    let wire = between_places(COILS.iter().map(|c| (c.0, c.2)), hz);
    let (still, r, over) = (MIDDLE_SLIDER + wire, CONSOLE_KNOB, gain - 1.0);
    // Past what the amplifier has to give, it has more.
    let flat = MIDDLE_FLAT.max(still * over);
    let turned = knob(
        over * r,
        over * r + flat * (gain + 1.0),
        flat - over * still,
    );
    let in_the_way = still + r * turned * (1.0 - turned) + turned * flat;
    rings / (in_the_way * gain.sqrt())
}

/// What the band is as its circuit has it, or none for a clean one. It is
/// worked out for how far it goes and turned over for the other way, as
/// far as the circuit is the same both ways; the passive one's low shelf is
/// not, and has a knob for each.
pub(super) fn ratio(band: &EqBand) -> Option<Ratio> {
    let curve = band.curve();
    if curve == EqCurve::Clean {
        return None;
    }
    let low = band.shape == Shape::LowShelf;
    let far = 10f64.powf((band.gain_db as f64).abs().max(1e-4) / 20.0);
    let up = band.gain_db >= 0.0;
    let plain = |plain: Plain| plain.map(|[a, b, c]| [a, b, c, 0.0, 0.0]);
    let lifted = match (curve, low) {
        (EqCurve::Console, _) if band.shape == Shape::Bell => {
            let (q, root) = (console_q(band.hz as f64, band.gain_db as f64), far.sqrt());
            plain([[1.0, root / q, 1.0], [1.0, 1.0 / (root * q), 1.0]])
        }
        (EqCurve::Console, true) => console_low(far, band.hz as f64),
        (EqCurve::Console, false) => plain(console_high(far)),
        (EqCurve::Feedback, true) => plain(shelf(true, far, 2.0 * far.sqrt() / (1.0 + far))),
        (EqCurve::Feedback, false) => plain(shelf(false, far, feedback_high(far))),
        (_, false) => plain(passive_high(far)),
        (_, true) if !up => plain(passive_cut(far)),
        (_, true) => {
            let flat = UNTURNED;
            let turned = ((band.q as f64 - flat) / (EQ_SHELF_Q.1 as f64 - flat)).clamp(0.0, 1.0);
            // Most of what it does is in the first tenth of it, so it goes
            // by its square, as such a knob is made to.
            let cut = CUT_KNOB * turned * turned;
            plain(passive_lift(far, cut * band.gain_db as f64 / LIFT_KNOB_DB))
        }
    };
    Some(if up { lifted } else { [lifted[1], lifted[0]] })
}

/// Whether the band's circuit is one filter: all are but the console's low
/// shelf, which is two in a row.
pub(super) fn is_one(band: &EqBand) -> bool {
    band.curve() != EqCurve::Console || band.shape != Shape::LowShelf
}

/// How much that is at `x` times the band's pitch, as a ratio of powers.
pub(super) fn power([top, under]: &Ratio, x: f64) -> f64 {
    let of = |c: &[f64; 5]| {
        let xx = x * x;
        (c[0] - xx * (c[2] - c[4] * xx)).powi(2) + (x * (c[1] - c[3] * xx)).powi(2)
    };
    of(top) / of(under)
}

/// And how far round, in radians.
pub(super) fn turn([top, under]: &Ratio, x: f64) -> f64 {
    let of = |c: &[f64; 5]| {
        let xx = x * x;
        let round = (x * (c[1] - c[3] * xx)).atan2(c[0] - xx * (c[2] - c[4] * xx));
        // Past half way round it goes on, and does not start again.
        match round < 0.0 {
            true => round + 2.0 * PI,
            false => round,
        }
    };
    of(top) - of(under)
}

/// The sections that do it, one or two, the band's pitch at `w` radians a
/// sample.
pub(super) fn sections(band: &EqBand, w: f64, rate: f64) -> ([Coefs; 2], usize) {
    let Some(ratio) = ratio(band) else {
        return ([super::THROUGH; 2], 0);
    };
    let [top, under] = &ratio;
    if under[4] > 0.0 {
        return (two(&ratio, band.gain_db < 0.0, w, rate), 2);
    }
    let none = super::THROUGH;
    // Nothing with s squared in it, or so little that it is past all
    // there is to hear.
    if under[2] < 1e-12 * under[0] {
        // Right at the bottom, at the top and between them, wherever the
        // turn itself is.
        let mid = (w * (under[0] * top[0] / (under[1] * top[1])).sqrt()).min(0.45 * PI);
        return ([first(mid, |x| power(&ratio, x * mid / w)).svf(), none], 1);
    }
    let parts = |c: &[f64; 5]| -> Analog { [c[1] / c[2], c[0] / c[2]] };
    let whole = top[2] / under[2];
    let (top, under) = (parts(top), parts(under));
    // The console's is fitted as a cut whichever it is, and turned over for
    // a lift: its poles are the nearer of the two then, and the lift is
    // exactly what undoes the cut.
    let over = band.curve() == EqCurve::Console && band.gain_db > 0.0;
    let at = Rings::of(if over { top } else { under });
    let furthest = match at {
        Rings::Apart([_, far]) => far,
        Rings::Round(ring, _) => ring,
    };
    if w * furthest < LOW {
        let mut one = second(w, &top, &under, false, rate);
        one[2..].iter_mut().for_each(|by| *by *= whole);
        return ([one, none], 1);
    }
    let asked = |turn: f64| {
        let is = power(&ratio, turn / w);
        if over { 1.0 / is } else { is }
    };
    let one = nearest(at.sampled(w), asked, rate);
    let one = if over { one.inverse() } else { one };
    ([one.svf(), none], 1)
}

// Where the two poles of a second order bottom are: one and the other, or
// a ring and how sharp it is.
enum Rings {
    Apart([f64; 2]),
    Round(f64, f64),
}

impl Rings {
    fn of([turns, still]: Analog) -> Self {
        let half = 0.5 * turns;
        let apart = half * half - still;
        if apart < 0.0 {
            return Self::Round(still.sqrt(), still.sqrt() / turns);
        }
        // They may be as far apart as can be.
        let far = half + apart.sqrt();
        Self::Apart([still / far, far])
    }

    // The same ones sampled, and their power as `phi` has it.
    fn sampled(&self, w: f64) -> ([f64; 2], [f64; 3]) {
        match *self {
            Self::Round(ring, q) => {
                let a = poles((w * ring).min(0.95 * PI), q);
                (a, powers(a))
            }
            Self::Apart(at) => {
                // What each has gone down by in a sample, and what is left.
                let gone = at.map(|x| -(-w * x).exp_m1());
                let a = [gone[0] + gone[1] - 2.0, (1.0 - gone[0]) * (1.0 - gone[1])];
                let pa = [
                    (gone[0] * gone[1]).powi(2),
                    ((2.0 - gone[0]) * (2.0 - gone[1])).powi(2),
                    -4.0 * a[1],
                ];
                (a, pa)
            }
        }
    }
}

// Under this many radians a sample (300 Hz at 44.1 kHz) the console's low
// shelf is made the usual way, both of its sections turning alike.
const USUAL: f64 = 0.043;

// The one that is two in a row. The slower poles go with the slower zeros,
// but where that would part two that are one ring. A cut is fitted as the
// lift it undoes, and turned over.
fn two(ratio: &Ratio, cut: bool, w: f64, rate: f64) -> [Coefs; 2] {
    let ratio = if cut { [ratio[1], ratio[0]] } else { *ratio };
    let [tops, unders] = ratio.map(|side| pairs(&side));
    if w < USUAL {
        let (tops, unders) = if cut { (unders, tops) } else { (tops, unders) };
        let turn = (0.5 * w).tan();
        return std::array::from_fn(|k| {
            let ([top, still], [damps, rings]) = (tops[k], unders[k]);
            let ring = rings.sqrt();
            let damped = damps / ring;
            [
                turn * ring,
                damped,
                1.0,
                top / ring - damped,
                still / rings - 1.0,
            ]
        });
    }
    // The faster first, and the slower for what that leaves.
    let fast = nearest(
        Rings::of(unders[1]).sampled(w),
        |turn| super::parts_power(&tops[1], &unders[1], turn / w),
        rate,
    );
    let is = |turn: f64| {
        let p = phi(turn);
        let b = [
            (fast.b[0] + fast.b[1] + fast.b[2]).powi(2),
            (fast.b[0] - fast.b[1] + fast.b[2]).powi(2),
            -4.0 * fast.b[0] * fast.b[2],
        ];
        dot(b, p) / dot(powers(fast.a), p)
    };
    let slow = nearest(
        Rings::of(unders[0]).sampled(w),
        |turn| power(&ratio, turn / w) / is(turn),
        rate,
    );
    [slow, fast].map(|fit| if cut { fit.inverse() } else { fit }.svf())
}

// The four roots of one side as two pairs, the slower first, each as what
// goes with s and what is without it.
fn pairs(side: &[f64; 5]) -> [Analog; 2] {
    // Each starts as far out as its neighbours say, and all of them close in
    // at once.
    let mut roots: [(f64, f64); 4] = std::array::from_fn(|k| {
        let far = side[k] / side[k + 1];
        let round = 2.6 + 0.3 * k as f64;
        (far * round.cos(), far * round.sin())
    });
    let mul = |a: (f64, f64), b: (f64, f64)| (a.0 * b.0 - a.1 * b.1, a.0 * b.1 + a.1 * b.0);
    for _ in 0..80 {
        let mut moved = 0.0f64;
        for k in 0..4 {
            let at = roots[k];
            let mut value = (side[4], 0.0);
            for c in side[..4].iter().rev() {
                value = mul(value, at);
                value.0 += c;
            }
            let mut by = (side[4], 0.0);
            for (j, other) in roots.iter().enumerate() {
                if j != k {
                    by = mul(by, (at.0 - other.0, at.1 - other.1));
                }
            }
            let size = (by.0 * by.0 + by.1 * by.1).max(1e-300);
            let step = mul(value, (by.0 / size, -by.1 / size));
            roots[k] = (at.0 - step.0, at.1 - step.1);
            moved = moved.max(step.0.hypot(step.1) / at.0.hypot(at.1));
        }
        if moved < 1e-13 {
            break;
        }
    }
    roots.sort_by(|a, b| a.0.hypot(a.1).total_cmp(&b.0.hypot(b.1)));
    let turns = |k: usize| roots[k].1.abs() > 1e-6 * roots[k].0.abs();
    let order = match turns(1) && !turns(0) {
        true => [(1, 2), (0, 3)],
        false => [(0, 1), (2, 3)],
    };
    order.map(|(a, b)| {
        let (a, b) = (roots[a], roots[b]);
        [-(a.0 + b.0), mul(a, b).0]
    })
}

// The section with its poles where they are asked for, and its top right at
// the bottom of hearing and at two pitches more, whichever two leave it
// nearest what is asked between.
fn nearest((a, pa): ([f64; 2], [f64; 3]), asked: impl Fn(f64) -> f64, rate: f64) -> Fitted {
    let heard = (2.0 * PI * TOP_HZ / rate).min(0.95 * PI);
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
    let wants = looks.map(&asked);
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

    // What a board of the console's comes to at `hz`, for one volt in: its
    // amplifier holds a point at nought by what it puts out, so that is
    // found from what each end sends there with the other still. `sends` is
    // the current that end sends, 0 for in and 1 for out.
    fn held_at_nought(sends: impl Fn(usize) -> C) -> f64 {
        db(sends(0)) - db(sends(1))
    }

    // In thousandths of what a thousand ohms lets through.
    fn farads(hz: f64, nano: f64) -> C {
        (0.0, 2.0 * PI * hz * nano * 1e-6)
    }

    // Both its shelves, on the one amplifier they share: the low one's knob
    // as a share and its switch in billionths of a farad, or none where it
    // is switched out, and the high one's knob.
    fn shelves(hz: f64, low: f64, switch: Option<f64>, high: f64) -> f64 {
        held_at_nought(|end| {
            let mut net = Net::new(11);
            for at in 0..2 {
                net.ground(at, (1.0 / WIRE, 0.0));
                net.into[at].0 += if at == end { 1.0 / WIRE } else { 0.0 };
            }
            net.ohms(0, 2, 6.2);
            net.ohms(3, 1, 6.2);
            match switch {
                Some(nano) => {
                    net.ohms(2, 4, 50.0 * low);
                    net.ohms(4, 3, 50.0 * (1.0 - low));
                    net.lets(2, 5, farads(hz, nano));
                    net.lets(3, 5, farads(hz, nano));
                }
                None => {
                    net.ohms(2, 4, 0.0);
                    net.ohms(4, 3, 0.0);
                }
            }
            net.lets(5, 4, farads(hz, 10.0));
            net.ground(5, (1.0 / 12.0, 0.0));
            net.ground(4, (1.0 / 12.0, 0.0));
            net.ohms(0, 6, 0.62);
            net.lets(6, 7, farads(hz, 22.0));
            net.ohms(7, 8, 10.0 * high);
            net.ohms(8, 9, 10.0 * (1.0 - high));
            net.lets(9, 10, farads(hz, 22.0));
            net.ohms(10, 1, 0.62);
            net.ground(8, farads(hz, 15.0));
            let at = net.solve();
            let up = times(at[8], farads(hz, 15.0));
            (at[4].0 / 12.0 + up.0, at[4].1 / 12.0 + up.1)
        })
    }

    // Its middle band: the coil in henries, the capacitor in billionths,
    // and the coil's own wire.
    fn middle(hz: f64, knob: f64, (henries, nano, wire): (f64, f64, f64)) -> f64 {
        let turn = 2.0 * PI * hz * henries * 1e-3 - 1.0 / farads(hz, nano).1;
        let coil = part((1.0, 0.0), (2.7 + wire, turn));
        held_at_nought(|end| {
            let mut net = Net::new(4);
            for at in 0..2 {
                net.ground(at, (1.0 / WIRE, 0.0));
                net.into[at].0 += if at == end { 1.0 / WIRE } else { 0.0 };
            }
            net.ohms(0, 2, 10.0 * knob);
            net.ohms(2, 1, 10.0 * (1.0 - knob));
            net.ground(2, coil);
            net.ohms(0, 3, 6.8);
            net.ohms(1, 3, 6.8);
            net.ground(3, (1.0 / 8.2, 0.0));
            let at = net.solve();
            let by = times(at[2], coil);
            (by.0 + at[3].0 / 8.2, by.1)
        })
    }

    // What its switches say, and what is behind each.
    const LOWS: [(f32, f64); 4] = [(35.0, 200.0), (60.0, 100.0), (110.0, 47.0), (220.0, 15.0)];
    const MIDDLES: [(f32, (f64, f64, f64)); 6] = [
        (360.0, (1.954, 100.0, 0.3)),
        (700.0, (1.1, 47.0, 0.225)),
        (1600.0, (0.45, 22.0, 0.144)),
        (3200.0, (0.21, 12.2, 0.04)),
        (4800.0, (0.21, 4.7, 0.04)),
        (7200.0, (0.21, 2.42, 0.04)),
    ];
    const HEARD: [f64; 12] = [
        10.0, 25.0, 60.0, 120.0, 250.0, 500.0, 900.0, 1500.0, 3000.0, 6000.0, 12_000.0, 20_000.0,
    ];

    #[test]
    fn a_consoles_shelf_is_what_the_whole_circuit_does() {
        let near = |shape, dial: f32, whole: &dyn Fn(f64) -> f64, end: f64| {
            let gain = whole(end);
            let band = shelf_of(shape, EqCurve::Console, dial, gain as f32, EQ_Q_FLAT);
            let ratio = ratio(&band).unwrap();
            let most = if shape == Shape::LowShelf {
                0.001
            } else {
                0.05
            };
            for hz in HEARD {
                let is = whole(hz);
                let ours = 10.0 * power(&ratio, hz / dial as f64).log10();
                assert!(
                    (is - ours).abs() < most,
                    "{shape:?} {gain} dB at {dial}: {hz} Hz is {is}, ours {ours}"
                );
            }
        };
        for knob in [1e-6, 0.05, 0.2, 0.4, 0.49, 0.6, 0.9] {
            // The low one with the high one's knob in the middle, since that
            // has no switch to take it out.
            for (dial, nano) in LOWS {
                let whole = |hz: f64| shelves(hz, knob, Some(nano), 0.5);
                near(Shape::LowShelf, dial, &whole, 1e-6);
            }
            let whole = |hz: f64| shelves(hz, 0.5, None, knob);
            near(Shape::HighShelf, 12_000.0, &whole, 1e10);
        }
    }

    #[test]
    fn a_consoles_middle_band_is_what_the_whole_circuit_does() {
        for (dial, parts) in MIDDLES {
            // It rings within 6 in a hundred of what its switch says.
            let rings = 1e6 / (2.0 * PI * (parts.0 * parts.1 * 1e3).sqrt());
            for knob in [1e-6, 0.05, 0.2, 0.4, 0.49, 0.6, 0.9] {
                let gain = middle(rings, knob, parts);
                let band = shelf_of(Shape::Bell, EqCurve::Console, dial, gain as f32, 9.0);
                let ratio = ratio(&band).unwrap();
                for x in X {
                    let is = middle(rings * x, knob, parts);
                    let ours = 10.0 * power(&ratio, x).log10();
                    assert!(
                        (is - ours).abs() < 0.02,
                        "{gain} dB at {dial}: {x} times is {is}, ours {ours}"
                    );
                }
            }
        }
    }

    #[test]
    fn a_consoles_curves_agree_with_anothers_working_from_its_drawings() {
        // Theirs, with a knob all the way up and a little left at its end.
        for (shape, dial, gain, at, was) in [
            (Shape::LowShelf, 60.0, 19.1, 35.0, 21.27),
            (Shape::HighShelf, 12_000.0, 22.37, 12_000.0, 18.27),
            (Shape::Bell, 1600.0, 19.03, 1600.0, 19.03),
        ] {
            let band = shelf_of(shape, EqCurve::Console, dial, gain, EQ_Q_FLAT);
            let is = eq_analog_db(&band, 192_000.0, at);
            assert!((is - was).abs() < 0.1, "{shape:?}: {is}, was {was}");
        }
    }

    #[test]
    fn a_consoles_middle_band_is_narrower_the_further_it_goes() {
        // How many octaves apart it is half its gain, at 4.8 kHz.
        let wide = |gain: f32| {
            let band = shelf_of(Shape::Bell, EqCurve::Console, 4800.0, gain, EQ_Q_FLAT);
            let ratio = ratio(&band).unwrap();
            let (mut under, mut over) = (1.0f64, 10.0f64);
            for _ in 0..50 {
                let x = 0.5 * (under + over);
                match (10.0 * power(&ratio, x).log10()).abs() > 0.5 * gain.abs() as f64 {
                    true => under = x,
                    false => over = x,
                }
            }
            2.0 * under.log2()
        };
        for (gain, is) in [(3.0, 2.9), (9.0, 2.6), (18.0, 1.8), (-9.0, 2.6)] {
            assert!((wide(gain) - is).abs() < 0.1, "{gain}: {}", wide(gain));
        }
    }

    #[test]
    fn a_consoles_low_shelf_leaves_a_dip_past_it_and_a_swell_before() {
        let band = shelf_of(Shape::LowShelf, EqCurve::Console, 60.0, 10.0, EQ_Q_FLAT);
        let all: Vec<f32> = (0..100)
            .map(|k| eq_analog_db(&band, 192_000.0, 10.0 * 2f32.powf(k as f32 / 10.0)))
            .collect();
        let (most, least) = all
            .iter()
            .fold((0.0f32, 0.0f32), |(a, b), v| (a.max(*v), b.min(*v)));
        assert!((most - 11.1).abs() < 0.1, "{most}");
        assert!((least + 1.45).abs() < 0.1, "{least}");
    }

    #[test]
    fn a_shelf_of_a_circuit_is_near_what_it_was_asked_to_be() {
        // To 5 kHz, 12 and 18, with what puts the top right after every
        // band: one at 1 kHz or under, and one over it, to 30 dB. A clean
        // one of 6 dB an octave is 0.61, 0.55 and 0.20.
        const MOST: [[f32; 3]; 2] = [[0.2, 0.25, 0.25], [0.4, 0.4, 0.25]];
        for rate in [44_100.0f32, 48_000.0, 96_000.0] {
            let mut worst = [[0.0f32; 3]; 2];
            for curve in [EqCurve::Passive, EqCurve::Feedback, EqCurve::Console] {
                for shape in [Shape::LowShelf, Shape::HighShelf, Shape::Bell] {
                    for hz in [20.0, 60.0, 300.0, 1000.0, 4000.0, 12_000.0] {
                        for gain in [-30.0, -12.0, -3.0, 0.5, 6.0, 16.0, 30.0] {
                            for q in [EQ_Q_FLAT, 0.708, 0.71, 0.73, 0.8, 1.0, 1.3, 2.0] {
                                let band = shelf_of(shape, curve, hz, gain, q);
                                if band.curve() != curve || (curve == EqCurve::Console && q != 1.0)
                                {
                                    continue;
                                }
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
        for (shape, curve, q) in [
            (Shape::LowShelf, EqCurve::Clean, 0.71),
            (Shape::LowShelf, EqCurve::Passive, 0.71),
            (Shape::LowShelf, EqCurve::Passive, 1.3),
            (Shape::LowShelf, EqCurve::Console, 0.71),
            (Shape::HighShelf, EqCurve::Console, 0.71),
            (Shape::Bell, EqCurve::Console, 0.71),
        ] {
            for at in [300.0, 3000.0] {
                let band = shelf_of(shape, curve, at, 9.0, q);
                let from = std::time::Instant::now();
                for k in 0..2000 {
                    let hz = at + k as f32 * 0.01;
                    std::hint::black_box(super::super::sections(&EqBand { hz, ..band }, 48_000.0));
                }
                println!(
                    "EQ {shape:?} {curve:?} {q} at {at}: {:.2} us to make",
                    from.elapsed().as_secs_f64() * 500.0
                );
            }
        }
    }

    #[test]
    fn a_shelf_of_a_circuit_can_follow_the_level() {
        use super::super::{EqDynamic, STEPS, steps, swings};
        for curve in [EqCurve::Passive, EqCurve::Feedback, EqCurve::Console] {
            for shape in [Shape::LowShelf, Shape::HighShelf, Shape::Bell] {
                let band = EqBand {
                    dynamic: Some(EqDynamic {
                        range_db: -16.0,
                        ..EqDynamic::default()
                    }),
                    ..shelf_of(shape, curve, 300.0, 8.0, 1.1)
                };
                // The console's low shelf is two filters, and stays put; and
                // only the console has a bell.
                let two = curve == EqCurve::Console && shape == Shape::LowShelf;
                assert_eq!(swings(&band), !two);
                if two || band.curve() != curve {
                    continue;
                }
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
            let console = plain.curved(EqCurve::Console, 2.0);
            assert_eq!(console == plain, shape != Shape::Bell);
        }
    }
}
