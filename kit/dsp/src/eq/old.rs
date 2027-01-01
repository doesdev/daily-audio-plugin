//! Shelves, and a bell, as three old circuits have them, worked out from
//! their parts (`docs/eq.md`, "Old units' curves"). Nothing in here bends:
//! it is the linear half of each and no more. A later console's are in
//! `desk`, the first tone control's in `tone`, one that only lifts in
//! `lifting`, the first parametric's in `opened` and a second console's in
//! `channel`.
//!
//! What sets one apart is what moves when its gain does. A clean shelf is
//! half its gain at its pitch whatever that is. A knob in a circuit is a
//! part of a filter, so turning it moves the pitch as well, each circuit
//! its own way.

use super::{
    Analog, Coefs, EQ_GAIN, EQ_SHELF_Q, EqBand, EqBeside, Fitted, LOW, Shape, TOP_HZ, channel,
    desk, dot, first, lifting, numerator, opened, phi, poles, powers, second, tone,
};
use std::f64::consts::PI;

/// Which circuit a shelf is one of, in the order `kit::EQ_CURVES` has
/// them, and then `kit::EQ_UNITS` and `kit::EQ_FURTHER`. Each has the shapes
/// `has` says and is nothing to a band of another.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EqCurve {
    /// No circuit: half its gain at its pitch, always.
    Clean,
    /// A passive one: resistors and capacitors with a loss, made up for
    /// after. Its pitch is where most of the gain is there already, and a
    /// little gain reaches further than a lot. A low shelf that lifts can
    /// have its own cut turned up with it, which leaves a dip past it. Its
    /// bell is a coil's, narrow for a little, broad for some and narrow again
    /// for all it has: see `coils`.
    Passive,
    /// A tone control in the feedback of an amplifier: the side of the turn
    /// nearest the middle stays about where it is, and more gain is found
    /// further out.
    Feedback,
    /// A mixing console's: a high shelf whose pitch moves with its gain, a
    /// low one that swells before it turns and dips past it, a coil's
    /// bell, wide when it does little and narrower the more it does, and a
    /// low cut that is a coil between two capacitors.
    Console,
    /// A later console's: a bell as wide as it was at any gain, and shelves
    /// that only turn. See `desk`.
    Steady,
    /// The same one switched over: a bell broad until it is turned a long
    /// way, and shelves that dip before they rise.
    Broad,
    /// The first tone control's in an amplifier's feedback, of 1952: a bass
    /// that crosses over the middle at a part turn, and a treble that slides
    /// up as it is turned down. See `tone`.
    Sliding,
    /// One whose high shelf only lifts, and its broad bells: the turn stays
    /// where it is and more gain reaches further down. See `lifting`.
    Lifting,
    /// The first with a pitch, a width and a gain for every band: a bell of
    /// one width at any gain, and shelves that are bells opened out on one
    /// side: never steep, and their turn stays where it is. See `opened`.
    Opened,
    /// The console after the first: shelves that dip before they rise and can
    /// be made peaks, a coil's bell that can lift less the broader it is, and
    /// a cut at each end. See `channel`.
    Channel,
}

impl EqCurve {
    /// From three settings' places: in `kit::EQ_CURVES`, in
    /// `kit::EQ_UNITS`, which goes before it where it says one, and in
    /// `kit::EQ_FURTHER`, which goes before both. A place kept there for a
    /// later one is none.
    pub fn chosen(curve: f32, unit: f32, further: f32) -> Self {
        let further = further.round();
        if (1.0..=3.0).contains(&further) {
            return Self::of(6.0 + further);
        }
        match unit.round() > 0.0 {
            true => Self::of(3.0 + unit.min(3.0)),
            false => Self::of(curve.min(3.0)),
        }
    }

    /// Whether it has a band of that shape.
    pub fn has(self, shape: Shape) -> bool {
        match shape {
            Shape::HighShelf => self != Self::Clean,
            Shape::LowShelf => !matches!(self, Self::Clean | Self::Lifting),
            Shape::Bell => !matches!(self, Self::Clean | Self::Feedback | Self::Sliding),
            Shape::LowCut => matches!(self, Self::Console | Self::Channel),
            Shape::HighCut => self == Self::Channel,
            _ => false,
        }
    }

    /// Whether its bell has a width to set.
    pub(super) fn sets_its_width(self) -> bool {
        matches!(
            self,
            Self::Passive | Self::Steady | Self::Broad | Self::Opened | Self::Channel
        )
    }

    /// From a place in the order they are in here.
    pub fn of(setting: f32) -> Self {
        match setting.round().max(0.0) as usize {
            1 => Self::Passive,
            2 => Self::Feedback,
            3 => Self::Console,
            4 => Self::Steady,
            5 => Self::Broad,
            6 => Self::Sliding,
            7 => Self::Lifting,
            8 => Self::Opened,
            9 => Self::Channel,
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
pub(super) const UNTURNED: f64 = 0.712;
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
// How much of what each end of its knob sends is lost in the amplifier,
// which has only so much to give: with it a knob all the way up is 15 dB and
// one all the way down 18, as one was measured, where the parts alone say 19
// both ways. That one's high shelf wants none.
const LOW_SHORT: f64 = 0.084;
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

// Its low cut, by the pitch its switch says: the capacitor either side of
// the coil and how much of the coil there is, in henries. These are the
// drawing's.
const LOW_CUTS: [(f64, f64, f64); 4] = [
    (50.0, 1000.0, 10.0),
    (80.0, 470.0, 7.0),
    (160.0, 220.0, 3.0),
    (300.0, 122.0, 1.3),
];
// What it is fed through, what it is loaded by, and the coil's own wire for
// one henry, which goes by its turns and so by the root of how much of it
// there is. The drawing has 1.2 and 5.1 for the first two and nothing for
// the wire: these are what one as measured has, at all four places at once.
const LOW_CUT_FED: f64 = 1.44;
const LOW_CUT_LOADED: f64 = 4.62;
const LOW_CUT_WIRE: f64 = 0.27;

/// Top and bottom of what an analog one is: so much without s, with it,
/// with its square and so on, s in units of the band's pitch.
pub(super) type Ratio = [[f64; 8]; 2];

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
pub(super) fn between_places(places: impl Iterator<Item = (f64, f64)>, hz: f64) -> f64 {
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
pub(super) fn knob(a: f64, b: f64, c: f64) -> f64 {
    (2.0 * c / (b + (b * b - 4.0 * a * c).max(0.0).sqrt())).clamp(0.0, 0.5)
}

// What is either side of the console's high knob's slider, the nearer first,
// where it gives `gain` times at the very top.
fn high_knob(gain: f64) -> [f64; 2] {
    let (r, flat, over) = (CONSOLE_KNOB, BESIDE_HIGH, gain - 1.0);
    // Past what its ends leave it, they are smaller.
    let half = 0.5 * (flat + r);
    let ends = HIGH_ENDS.min((half * half + r * flat / over).sqrt() - half);
    let turned = knob(
        over * r * r,
        r * (over * r + flat * (gain + 1.0)),
        flat * (ends + r - gain * ends) - over * ends * (ends + r),
    );
    [ends + r * turned, ends + r * (1.0 - turned)]
}

// The console's high shelf, `gain` times up at the very top.
fn console_high(gain: f64) -> Plain {
    let ([near, far], flat) = (high_knob(gain), BESIDE_HIGH);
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
pub(super) type Powers = [f64; 8];

pub(super) fn times(a: &Powers, b: &Powers) -> Powers {
    let mut out = [0.0; 8];
    for (i, a) in a.iter().enumerate() {
        for (j, b) in b.iter().enumerate().take(8 - i) {
            out[i + j] += a * b;
        }
    }
    out
}

pub(super) fn sum<const N: usize>(parts: [(f64, Powers); N]) -> Powers {
    std::array::from_fn(|k| parts.iter().map(|(by, part)| by * part[k]).sum())
}

pub(super) const fn of(still: f64, turns: f64) -> Powers {
    [still, turns, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0]
}

// What the low one's parts are to come to for `gain` times once its
// amplifier has lost its share, and that share. Past what they have to give
// the amplifier has more.
fn low_from(gain: f64) -> (f64, f64) {
    let short = LOW_SHORT;
    let most = (LOW_KNOB + LOW_ENDS) / LOW_ENDS;
    let end = (1.0 + 2.0 * short) * most / (1.0 + short + short * most);
    if gain > end {
        let parts = gain * most / end;
        return (parts, (parts - gain) / (gain * (1.0 + parts) - 2.0 * parts));
    }
    let parts = gain * (1.0 + short) / (1.0 + 2.0 * short - gain * short);
    (parts, short)
}

// The console's low shelf, `gain` times up at the very bottom, set to `hz`.
// The high one is on the same amplifier and has no switch to take it out,
// and it is what brings this one back to nothing: its knob is in the middle,
// or where the band `beside` this has it. The two knobs' ends and what is
// between them are solved as they stand.
fn console_low(gain: f64, hz: f64, beside: Option<EqBeside>) -> Ratio {
    let (parts, short) = low_from(gain);
    let lifts = parts >= 1.0;
    let gain = parts.max(1.0 / parts).max(1.0 + 1e-5);
    let ends = LOW_ENDS.min(LOW_KNOB / (gain - 1.0));
    let turned = (ends + LOW_KNOB - gain * ends) / (LOW_KNOB * (1.0 + gain));
    // A hair off its end, or it is one capacitor fewer.
    let turned = turned.clamp(1e-5, 0.5);
    let (near, far) = (LOW_KNOB * turned, LOW_KNOB * (1.0 - turned));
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
    let side = |near: f64, far: f64| {
        let end = of(1.0 + far / ends, far * y[1]);
        let sent = sum([
            (1.0, times(&end, &under)),
            (near - far, yy),
            (near, times(&qy, &end)),
        ]);
        sent.map(|part| part / (ends * LOW_SLIDER))
    };
    let sent = match lifts {
        true => [side(near, far), side(far, near)],
        false => [side(far, near), side(near, far)],
    };
    // The amplifier's share, as much of it at both ends when it does nothing.
    let sent = [
        sent[0].map(|part| part * (1.0 + 2.0 * short)),
        sum([(1.0 + short, sent[1]), (short, sent[0])]),
    ];
    // Past the ends of the switch it is the shape it has there, moved.
    let per = 2.0 * PI * 1e-6 * hz.clamp(LOW_CAPS[0].0, LOW_CAPS[3].0);
    // What both send there, all over all that is under the two.
    let both = |low: &Powers, high: &Powers, under: &Powers| {
        sum([(1.0, times(low, under)), (1.0, times(high, &whole))])
    };
    let made = match beside {
        // So much, and a capacitor in a row.
        None => {
            let ends = HIGH_ENDS + 0.5 * CONSOLE_KNOB;
            let under = of(1.0 / HIGH_CAPS.0 + 2.0 / HIGH_CAPS.1, ends);
            sent.map(|low| both(&low, &of(0.0, 1.0), &under))
        }
        // And without what the high one does by itself, which is its own.
        Some(other) => {
            let most = EQ_GAIN as f64;
            let gain = 10f64.powf((other.gain_db as f64).clamp(-most, most) / 20.0);
            let up = gain >= 1.0;
            let far = gain.max(1.0 / gain).max(1.0 + 1e-5);
            let turned = |both: [f64; 2]| if up { both } else { [both[1], both[0]] };
            let [near, far_side] = turned(high_knob(far));
            // Its own pitch in this one's terms.
            let moved = HIGH_HZ * hz / other.hz.max(10.0) as f64 * 2.0 * PI * 1e-6 / per;
            let (each, slider) = (1.0 / HIGH_CAPS.0, 1.0 / HIGH_CAPS.1);
            let under = [
                each * (each + 2.0 * slider),
                moved * (near + far_side) * (each + slider),
                moved * moved * near * far_side,
            ];
            let under = std::array::from_fn(|k| *under.get(k).unwrap_or(&0.0));
            let high = |to: f64| -> Powers {
                [
                    0.0,
                    moved * each,
                    moved * moved * to,
                    0.0,
                    0.0,
                    0.0,
                    0.0,
                    0.0,
                ]
            };
            let own = console_high(far);
            let own = if up { own } else { [own[1], own[0]] };
            let own = own.map(|side| -> Powers {
                let by = moved / (HIGH_HZ * 2.0 * PI * 1e-6);
                std::array::from_fn(|k| side.get(k).map_or(0.0, |part| part * by.powi(k as i32)))
            });
            [
                times(&both(&sent[0], &high(far_side), &under), &own[1]),
                times(&both(&sent[1], &high(near), &under), &own[0]),
            ]
        }
    };
    made.map(|side| std::array::from_fn(|k| side[k] * per.powi(k as i32)))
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

// The console's low cut set to `hz`, all it lets by far up being one.
fn console_low_cut(hz: f64) -> Ratio {
    let cap = between_places(LOW_CUTS.iter().map(|c| (c.0, c.1)), hz);
    let coil = between_places(LOW_CUTS.iter().map(|c| (c.0, c.2)), hz);
    let (fed, loaded) = (LOW_CUT_FED, LOW_CUT_LOADED);
    let c = of(0.0, cap);
    let coil = of(LOW_CUT_WIRE * coil.sqrt(), 1e3 * coil);
    let (before, after) = (of(1.0, fed * cap), of(1.0, loaded * cap));
    let through = times(&c, &coil);
    let under = sum([
        (1.0, times(&before, &through)),
        (1.0, times(&before, &after)),
        (1.0, times(&after, &through)),
    ]);
    let top = times(&c, &through).map(|part| part * (fed + loaded));
    let per = 2.0 * PI * 1e-6 * hz.clamp(LOW_CUTS[0].0, LOW_CUTS[3].0);
    [top, under].map(|side| std::array::from_fn(|k| side[k] * per.powi(k as i32)))
}

/// The two sections that one is: its ring, and the pole that is left with
/// what the coil's wire lets by. The second console's are its own.
pub(super) fn cut_sections(band: &EqBand, w: f64) -> [Coefs; 2] {
    if band.curve() == EqCurve::Channel {
        return channel::cut_sections(band, w);
    }
    let [top, under] = console_low_cut(band.hz as f64);
    // Over s to the third, the one root with no turn to it.
    let [c, b, a] = [0, 1, 2].map(|k| under[k] / under[3]);
    let (mut near, mut far) = (0.0, a);
    for _ in 0..60 {
        let mid = 0.5 * (near + far);
        match ((a - mid) * mid - b) * mid + c > 0.0 {
            true => near = mid,
            false => far = mid,
        }
    }
    let pole = 0.5 * (near + far);
    let (turns, ring) = (a - pole, (c / pole).sqrt());
    let zero = top[2] / top[3];
    let (at, q) = (w * ring, ring / turns);
    let mid = (w * (zero * pole).sqrt()).min(0.45 * PI);
    let over = |x: f64| {
        let x = x * mid / w;
        (zero * zero + x * x) / (pole * pole + x * x)
    };
    let rings = match at < LOW {
        true => super::plain(at, q, [1.0, -1.0 / q, -1.0]),
        false => super::low_cut(at.min(0.95 * PI), q, at >= super::LOW_CUT_MEND).svf(),
    };
    [rings, first(mid, over).svf()]
}

/// What the band is as its circuit has it, or none for a clean one. It is
/// worked out for how far it goes and turned over for the other way, as
/// far as the circuit is the same both ways; the passive one's low shelf is
/// not, and has a knob for each, and nor is the console's.
pub(super) fn ratio(band: &EqBand) -> Option<Ratio> {
    let curve = band.curve();
    if curve == EqCurve::Clean {
        return None;
    }
    if matches!(band.shape, Shape::LowCut | Shape::HighCut) {
        return Some(match curve {
            EqCurve::Channel => channel::cut(band),
            _ => console_low_cut(band.hz as f64),
        });
    }
    let low = band.shape == Shape::LowShelf;
    let far = 10f64.powf((band.gain_db as f64).abs().max(1e-4) / 20.0);
    let up = band.gain_db >= 0.0;
    let plain = |plain: Plain| plain.map(|[a, b, c]| [a, b, c, 0.0, 0.0, 0.0, 0.0, 0.0]);
    let lifted = match (curve, low) {
        _ if band.shape == Shape::Bell => {
            let (q, root) = (band.narrow(), far.sqrt());
            plain([[1.0, root / q, 1.0], [1.0, 1.0 / (root * q), 1.0]])
        }
        (EqCurve::Steady | EqCurve::Broad, _) => plain(desk::shelf(band, far)),
        (EqCurve::Sliding, _) => plain(tone::shelf(band, far)),
        (EqCurve::Lifting, _) => plain(lifting::shelf(far, up)),
        (EqCurve::Opened, _) => plain(opened::shelf(band, far)),
        (EqCurve::Channel, _) => channel::shelf(band, far),
        // Its amplifier is not the same both ways.
        (EqCurve::Console, true) => {
            let gain = if up { far } else { 1.0 / far };
            return Some(console_low(gain, band.hz as f64, band.beside));
        }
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

/// Whether the band's circuit is one filter, or is made without the first
/// console's: its low shelf and its low cut are several in a row.
pub(super) fn is_one(band: &EqBand) -> bool {
    band.curve() != EqCurve::Console || !matches!(band.shape, Shape::LowShelf | Shape::LowCut)
}

// One side at `x` times the band's pitch: what is in step and what is a
// quarter turn from it.
fn at(side: &[f64; 8], x: f64) -> (f64, f64) {
    let xx = -x * x;
    let every = |first: usize| {
        side[first..]
            .iter()
            .step_by(2)
            .rev()
            .fold(0.0, |sum, part| sum * xx + part)
    };
    (every(0), x * every(1))
}

/// How much that is at `x` times the band's pitch, as a ratio of powers.
pub(super) fn power([top, under]: &Ratio, x: f64) -> f64 {
    let of = |side| {
        let (still, turns) = at(side, x);
        still * still + turns * turns
    };
    of(top) / of(under)
}

/// And how far round, in radians: never half way, whatever each side is.
pub(super) fn turn([top, under]: &Ratio, x: f64) -> f64 {
    let ((a, b), (c, d)) = (at(top, x), at(under, x));
    (b * c - a * d).atan2(a * c + b * d)
}

/// The sections that do it and how many, the band's pitch at `w` radians a
/// sample.
pub(super) fn sections(band: &EqBand, w: f64, rate: f64) -> ([Coefs; ROW], usize) {
    let mut out = [super::THROUGH; ROW];
    let Some(ratio) = ratio(band) else {
        return (out, 0);
    };
    let [top, under] = &ratio;
    if under[3] > 0.0 {
        return in_a_row(&ratio, band.gain_db < 0.0, w, rate);
    }
    // Nothing with s squared in it, or so little that it is past all
    // there is to hear.
    if under[2] < 1e-12 * under[0] {
        // Right at the bottom, at the top and between them, wherever the
        // turn itself is.
        let mid = (w * (under[0] * top[0] / (under[1] * top[1])).sqrt()).min(0.45 * PI);
        out[0] = first(mid, |x| power(&ratio, x * mid / w)).svf();
        return (out, 1);
    }
    let parts = |c: &[f64; 8]| -> Analog { [c[1] / c[2], c[0] / c[2]] };
    let whole = top[2] / under[2];
    let (top, under) = (parts(top), parts(under));
    // The console's is fitted as a cut whichever it is, and turned over for
    // a lift: its poles are the nearer of the two then, and the lift is
    // exactly what undoes the cut.
    let furthest = |at: &Rings| match *at {
        Rings::Apart([_, far]) => far,
        Rings::Round(ring, _) => ring,
    };
    let [tops, unders] = [top, under].map(Rings::of);
    // Where the two sides differ it is by whichever has its poles the nearer.
    let over = match band.curve() {
        EqCurve::Broad | EqCurve::Opened | EqCurve::Channel => furthest(&tops) < furthest(&unders),
        curve => curve == EqCurve::Console && band.gain_db > 0.0,
    };
    let at = if over { tops } else { unders };
    let furthest = furthest(&at);
    if w * furthest < LOW {
        out[0] = second(w, &top, &under, false, rate);
        out[0][2..].iter_mut().for_each(|by| *by *= whole);
        return (out, 1);
    }
    let asked = |turn: f64| {
        let is = power(&ratio, turn / w);
        if over { 1.0 / is } else { is }
    };
    let one = nearest(at.sampled(w), asked, rate);
    let one = if over { one.inverse() } else { one };
    out[0] = one.svf();
    (out, 1)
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

// The most sections one of these has: the console's low shelf's, with the
// high one it leans on.
const ROW: usize = 4;
// Under this many radians a sample (300 Hz at 44.1 kHz) one of several in a
// row is made the usual way.
const USUAL: f64 = 0.043;

// One that is several in a row. The slower poles go with the slower zeros,
// but where that would part two that are one ring. A cut is fitted as the
// lift it undoes, and turned over.
fn in_a_row(ratio: &Ratio, cut: bool, w: f64, rate: f64) -> ([Coefs; ROW], usize) {
    let ratio = held(if cut { [ratio[1], ratio[0]] } else { *ratio });
    // One more root for both sides where they are odd, past all the rest.
    let past = {
        let under = &ratio[1];
        let order = order(under);
        let far = under[order - 1] / under[order];
        (order % 2 == 1).then_some(far)
    };
    let [(tops, count), (unders, _)] = ratio.map(|side| pairs(&side, past));
    let mut out = [super::THROUGH; ROW];
    // The slow ones the usual way.
    let usual = |k: usize| w * unders[k][1].max(tops[k][1]).sqrt() < USUAL;
    let mut fits: [Option<Fitted>; ROW] = [None; ROW];
    let slow = (0..count).take_while(|k| usual(*k)).count();
    for k in 0..slow {
        let (top, under) = if cut {
            (unders[k], tops[k])
        } else {
            (tops[k], unders[k])
        };
        let ring = under[1].sqrt();
        let damped = under[0] / ring;
        let whole = under[1] / top[1];
        out[k] = [
            (0.5 * w * ring).tan(),
            damped,
            whole,
            whole * (top[0] / ring - damped),
            1.0 - whole,
        ];
    }
    // The fastest first, each for what those before it leave. With the one
    // more root, each goes again for what all the others do, and is up to
    // 0.8 dB nearer for it. Without, none is any nearer for that.
    let turns = if past.is_some() && count > slow + 1 {
        2
    } else {
        1
    };
    for (turn, k) in (0..turns).flat_map(|turn| (slow..count).rev().map(move |k| (turn, k))) {
        fits[k] = None;
        let from = if turn > 0 { slow } else { k };
        let asked = |turn: f64| {
            let p = phi(turn);
            let (own, left) = (from..count).fold((1.0, 1.0), |(own, left), j| {
                let level = unders[j][1] / tops[j][1];
                let is = super::parts_power(&tops[j], &unders[j], turn / w) * level * level;
                let made = fits[j].map_or(1.0, |fit| fit.power(p));
                (own * is, left * made)
            });
            own / left
        };
        fits[k] = Some(nearest(Rings::of(unders[k]).sampled(w), asked, rate));
    }
    for (k, fit) in fits.iter().enumerate() {
        if let Some(fit) = fit {
            out[k] = if cut { fit.inverse() } else { *fit }.svf();
        }
    }
    // What is so at the very bottom.
    let whole = ratio[0][0] / ratio[1][0];
    let whole = if cut { 1.0 / whole } else { whole };
    out[0][2..].iter_mut().for_each(|by| *by *= whole);
    (out, count)
}

// The two sides without what is only what rounding left of nothing: a
// highest power so small that its root is a thousand million times past the
// pitch. Read as a root it is further out than any sum can hold.
fn held(mut ratio: Ratio) -> Ratio {
    for k in (1..ratio[0].len()).rev() {
        let least = |side: &[f64; 8]| (side[k] * PAST_ALL).abs() < side[k - 1].abs();
        if ratio.iter().any(|side| side[k] != 0.0 && !least(side)) {
            break;
        }
        ratio.iter_mut().for_each(|side| side[k] = 0.0);
    }
    ratio
}
const PAST_ALL: f64 = 1e9;

// The highest power of s there is.
fn order(side: &[f64; 8]) -> usize {
    side.iter().rposition(|part| *part != 0.0).unwrap_or(0)
}

// The roots of one side, and `past` as one more, as pairs, the slowest
// first: each what goes with s and what is without it.
fn pairs(side: &[f64; 8], past: Option<f64>) -> ([Analog; ROW], usize) {
    let order = order(side);
    // Each starts as far out as its neighbours say, and all of them close in
    // at once.
    let mut roots: [(f64, f64); 8] = std::array::from_fn(|k| {
        if k >= order {
            return (-past.unwrap_or(0.0), 0.0);
        }
        let far = side[k] / side[k + 1];
        let round = 2.6 + 0.3 * k as f64;
        (far * round.cos(), far * round.sin())
    });
    let mul = |a: (f64, f64), b: (f64, f64)| (a.0 * b.0 - a.1 * b.1, a.0 * b.1 + a.1 * b.0);
    for _ in 0..80 {
        let mut moved = 0.0f64;
        for k in 0..order {
            let at = roots[k];
            let mut value = (side[order], 0.0);
            for c in side[..order].iter().rev() {
                value = mul(value, at);
                value.0 += c;
            }
            let mut by = (side[order], 0.0);
            for (j, other) in roots[..order].iter().enumerate() {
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
    let all = order + past.is_some() as usize;
    let roots = &mut roots[..all];
    roots.sort_by(|a, b| a.0.hypot(a.1).total_cmp(&b.0.hypot(b.1)));
    let mut out = [[0.0; 2]; ROW];
    let (mut count, mut waits) = (0, None);
    let mut k = 0;
    while k < all {
        let one = roots[k];
        let other = if one.1.abs() > 1e-6 * one.0.abs() {
            // The other half of its ring is next.
            k += 1;
            (one.0, -one.1)
        } else if let Some(before) = waits.take() {
            before
        } else {
            waits = Some(one);
            k += 1;
            continue;
        };
        out[count] = [-(one.0 + other.0), mul(one, other).0];
        (count, k) = (count + 1, k + 1);
    }
    out[..count].sort_by(|a, b| a[1].total_cmp(&b[1]));
    (out, count)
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
    // As near as nothing is where both the poles are past the top, as much
    // of it as is still the power of a filter.
    let (top, bend) = (pa[1] * asked(heard), pa[2] * asked(heard));
    let half = 0.5 * (none.max(0.0).sqrt() + top.max(0.0).sqrt());
    let mut best = (f64::INFINITY, [none, top, bend.max(-0.999 * half * half)]);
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
pub(super) mod tests {
    use super::super::{EQ_Q_FLAT, Eq, EqDynamic, Place, eq_analog_db, eq_band_db, eq_lean};
    use super::*;

    pub(in super::super) type C = (f64, f64);
    const NONE: C = (0.0, 0.0);
    // As good as a wire, in thousands of ohms.
    pub(in super::super) const WIRE: f64 = 1e-7;

    pub(in super::super) fn times(a: C, b: C) -> C {
        (a.0 * b.0 - a.1 * b.1, a.0 * b.1 + a.1 * b.0)
    }

    pub(in super::super) fn part(a: C, b: C) -> C {
        let size = b.0 * b.0 + b.1 * b.1;
        let (re, im) = times(a, (b.0, -b.1));
        (re / size, im / size)
    }

    // A circuit as what is let through between its points, solved as it
    // stands: nothing in `ratio` is used here, so the one is a check of the
    // other.
    pub(in super::super) struct Net {
        rows: Vec<Vec<C>>,
        into: Vec<C>,
    }

    impl Net {
        pub(in super::super) fn new(points: usize) -> Self {
            Self {
                rows: vec![vec![NONE; points]; points],
                into: vec![NONE; points],
            }
        }

        pub(in super::super) fn lets(&mut self, a: usize, b: usize, by: C) {
            for (i, j) in [(a, b), (b, a)] {
                self.rows[i][i].0 += by.0;
                self.rows[i][i].1 += by.1;
                self.rows[i][j].0 -= by.0;
                self.rows[i][j].1 -= by.1;
            }
        }

        pub(in super::super) fn ohms(&mut self, a: usize, b: usize, k: f64) {
            self.lets(a, b, (1.0 / k.max(WIRE), 0.0));
        }

        // To nought, or from the one volt that goes in.
        pub(in super::super) fn ground(&mut self, a: usize, by: C) {
            self.rows[a][a].0 += by.0;
            self.rows[a][a].1 += by.1;
        }

        fn fed(&mut self, a: usize, k: f64) {
            let by = 1.0 / k.max(WIRE);
            self.ground(a, (by, 0.0));
            self.into[a].0 += by;
        }

        // Held at one volt, or at nought.
        pub(in super::super) fn fed_if(&mut self, a: usize, k: f64, one: bool) {
            match one {
                true => self.fed(a, k),
                false => self.ground(a, (1.0 / k, 0.0)),
            }
        }

        pub(in super::super) fn solve(mut self) -> Vec<C> {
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

    pub(in super::super) fn db(c: C) -> f64 {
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
        let short = if switch.is_some() { 0.084 } else { 0.0 };
        shelves_short(hz, low, switch, high, short)
    }

    // The same with so much of what the low one sends lost.
    fn shelves_short(hz: f64, low: f64, switch: Option<f64>, high: f64, short: f64) -> f64 {
        let sends = [0, 1].map(|end| {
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
            [
                (at[4].0 / 12.0, at[4].1 / 12.0),
                times(at[8], farads(hz, 15.0)),
            ]
        });
        held_at_nought(|end| {
            let [[a, up], [b, down]] = sends;
            match end {
                0 => {
                    let by = 1.0 + 2.0 * short;
                    (by * a.0 + up.0, by * a.1 + up.1)
                }
                _ => {
                    let of = |a: f64, b: f64| (1.0 + short) * b + short * a;
                    (of(a.0, b.0) + down.0, of(a.1, b.1) + down.1)
                }
            }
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

    // The two of them as bands, by what each knob gives with the other as it
    // is when it is alone.
    fn pair(dial: f32, nano: f64, low: f64, high: f64) -> [EqBand; 2] {
        let low = shelves(1e-6, low, Some(nano), 0.5) as f32;
        let high = shelves(1e10, 0.5, None, high) as f32;
        let mut both = [
            shelf_of(Shape::LowShelf, EqCurve::Console, dial, low, EQ_Q_FLAT),
            shelf_of(
                Shape::HighShelf,
                EqCurve::Console,
                12_000.0,
                high,
                EQ_Q_FLAT,
            ),
        ];
        eq_lean(&mut both);
        both
    }

    const KNOBS: [f64; 7] = [1e-6, 0.05, 0.2, 0.499_999, 0.6, 0.9, 1.0 - 1e-6];

    #[test]
    fn a_consoles_two_shelves_lean_on_each_other_as_on_the_desk() {
        let mut most = 0.0f64;
        for (dial, nano) in LOWS {
            for low in KNOBS {
                for high in KNOBS {
                    let both = pair(dial, nano, low, high);
                    let of = |band: &EqBand, hz: f64| {
                        10.0 * power(&ratio(band).unwrap(), hz / band.hz as f64).log10()
                    };
                    for hz in HEARD {
                        let is = shelves(hz, low, Some(nano), high);
                        let ours: f64 = both.iter().map(|band| of(band, hz)).sum();
                        assert!(
                            (is - ours).abs() < 0.002,
                            "{dial} at {low}, {high}: {hz} Hz is {is}, ours {ours}"
                        );
                        let mut alone = both[0];
                        alone.beside = None;
                        most = most.max((of(&both[0], hz) - of(&alone, hz)).abs());
                    }
                }
            }
        }
        assert!((2.0..3.0).contains(&most), "they lean by {most}");
    }

    #[test]
    fn two_shelves_that_lean_are_filters_near_what_they_lean_to() {
        for (rate, most) in [(44_100.0, 0.4), (48_000.0, 0.4), (96_000.0, 0.2)] {
            for (dial, nano) in LOWS {
                for low in KNOBS {
                    for high in KNOBS {
                        let both = pair(dial, nano, low, high);
                        for hz in HEARD {
                            let off = eq_band_db(&both[0], rate, hz as f32)
                                - eq_analog_db(&both[0], rate, hz as f32);
                            assert!(
                                off.abs() < most,
                                "{dial} at {low}, {high}, rate {rate}: {hz} Hz is out by {off}"
                            );
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn two_shelves_that_lean_are_filters_wherever_they_are_put() {
        // Far from any desk's, and with all the gain there is.
        for (rate, most) in [(44_100.0, 1.25), (96_000.0, 0.3)] {
            for low in [10.0, 60.0, 400.0, 3e3, 12e3, 21e3] {
                for high in [10.0, 200.0, 2e3, 12e3, 21e3] {
                    for (up, over) in [(-30.0, 30.0), (-9.0, 0.0), (0.0, -6.0), (30.0, 9.0)] {
                        let of = |shape, hz, gain| {
                            shelf_of(shape, EqCurve::Console, hz, gain, EQ_Q_FLAT)
                        };
                        let mut both = [
                            of(Shape::LowShelf, low, up),
                            of(Shape::HighShelf, high, over),
                        ];
                        eq_lean(&mut both);
                        for hz in HEARD {
                            let off = eq_band_db(&both[0], rate, hz as f32)
                                - eq_analog_db(&both[0], rate, hz as f32);
                            assert!(
                                off.abs() < most,
                                "{low} at {up}, {high} at {over}, rate {rate}: {hz} Hz is out by {off}"
                            );
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn a_sound_through_both_shelves_is_as_on_the_desk_in_every_phase() {
        const RATE: f32 = 48_000.0;
        for (name, make) in [
            ("as filters", (|| Eq::new(RATE)) as fn() -> Eq),
            ("with an analog phase", || Eq::analog(RATE)),
            ("in linear phase", || Eq::linear(RATE, 80)),
        ] {
            // The low one lifted, and only switched in.
            for low in [0.1, 0.499_999] {
                let mut eq = make();
                for (n, band) in pair(60.0, 100.0, low, 0.1).iter().enumerate() {
                    eq.set(n, band);
                }
                eq.settle();
                eq.reset();
                for hz in [200.0f32, 800.0, 1500.0, 6000.0] {
                    let (mut came, mut went) = (0.0f64, 0.0f64);
                    for k in 0..72_000 {
                        let x = (2.0 * PI * hz as f64 * k as f64 / RATE as f64).sin();
                        let y = eq.next(x as f32, x as f32).0 as f64;
                        if k >= 24_000 {
                            (came, went) = (came + x * x, went + y * y);
                        }
                    }
                    let is = 10.0 * (went / came).log10();
                    let was = shelves(hz as f64, low, Some(100.0), 0.1);
                    assert!((is - was).abs() < 0.1, "{name}, {hz} Hz: {is}, was {was}");
                }
            }
        }
    }

    #[test]
    fn a_consoles_low_cut_is_the_circuits_in_every_phase() {
        const RATE: f32 = 48_000.0;
        let band = shelf_of(Shape::LowCut, EqCurve::Console, 160.0, 0.0, EQ_Q_FLAT);
        for (name, mut eq) in [
            ("as filters", Eq::new(RATE)),
            ("with an analog phase", Eq::analog(RATE)),
            ("in linear phase", Eq::linear(RATE, 170)),
        ] {
            eq.set(0, &band);
            eq.settle();
            eq.reset();
            for hz in [80.0f32, 140.0, 250.0, 1500.0] {
                let (mut came, mut went) = (0.0f64, 0.0f64);
                for k in 0..72_000 {
                    let x = (2.0 * PI * hz as f64 * k as f64 / RATE as f64).sin();
                    let y = eq.next(x as f32, x as f32).0 as f64;
                    if k >= 24_000 {
                        (came, went) = (came + x * x, went + y * y);
                    }
                }
                let is = 10.0 * (went / came).log10();
                let was = eq_analog_db(&band, RATE, hz) as f64;
                assert!((is - was).abs() < 0.1, "{name}, {hz} Hz: {is}, was {was}");
            }
        }
    }

    #[test]
    fn a_high_shelf_that_is_leant_on_follows_the_level_still() {
        let mut both = pair(60.0, 100.0, 0.1, 0.4);
        both[1].dynamic = Some(EqDynamic {
            threshold_db: -30.0,
            range_db: -6.0,
            reach_db: 3.0,
            ..EqDynamic::default()
        });
        let mut eq = Eq::new(48_000.0);
        both.iter()
            .enumerate()
            .for_each(|(n, band)| eq.set(n, band));
        eq.settle();
        for k in 0..48_000 {
            let x = (2.0 * PI * 9e3 * k as f64 / 48e3).sin() as f32;
            eq.next(x, x);
        }
        assert!((eq.moved_db(1) + 6.0).abs() < 0.1, "{}", eq.moved_db(1));
        assert_eq!(eq.moved_db(0), 0.0);
    }

    #[test]
    fn a_consoles_low_shelf_leans_as_the_page_draws_it() {
        // The low one's pitch and gain, the high one's, and what the low one
        // comes to where. The page's own test has the same figures (`a
        // console's low shelf leans on the high one as the engine has it`).
        let cases = [
            (60.0, 10.0, 12000.0, 15.0, 800.0, -0.5647),
            (60.0, 10.0, 12000.0, 15.0, 150.0, 7.3665),
            (60.0, 0.0, 12000.0, 12.0, 1000.0, 1.4454),
            (220.0, -8.0, 12000.0, 15.0, 700.0, 0.3225),
            (220.0, 24.0, 5000.0, -20.0, 1500.0, 3.5268),
            (35.0, -18.0, 3000.0, -6.0, 90.0, -6.0876),
            (400.0, 6.0, 900.0, 9.0, 500.0, 1.0604),
            (110.0, -30.0, 15000.0, 30.0, 2500.0, -1.4486),
        ];
        for (hz, gain, other, over, at, db) in cases {
            let mut both = [
                shelf_of(Shape::LowShelf, EqCurve::Console, hz, gain, EQ_Q_FLAT),
                shelf_of(Shape::HighShelf, EqCurve::Console, other, over, EQ_Q_FLAT),
            ];
            eq_lean(&mut both);
            let is = eq_analog_db(&both[0], 48_000.0, at);
            assert!((is - db).abs() < 0.001, "GOT {is}, not {db}");
        }
    }

    #[test]
    fn only_a_consoles_shelves_on_one_part_of_the_sound_lean() {
        let low = shelf_of(Shape::LowShelf, EqCurve::Console, 60.0, 6.0, EQ_Q_FLAT);
        let high = shelf_of(Shape::HighShelf, EqCurve::Console, 9e3, 4.0, EQ_Q_FLAT);
        let leans = |low: EqBand, high: EqBand| {
            let mut both = [low, high];
            eq_lean(&mut both);
            assert_eq!(both[1], high, "the high one is as it was");
            both[0].beside
        };
        let to = EqBeside {
            hz: 9e3,
            gain_db: 4.0,
        };
        assert_eq!(leans(low, high), Some(to));
        let side = |band: EqBand| EqBand {
            place: Place::Side,
            ..band
        };
        assert_eq!(leans(side(low), side(high)), Some(to));
        let feedback = |band: EqBand| band.curved(EqCurve::Feedback, EQ_Q_FLAT);
        for (low, high) in [
            (side(low), high),
            (low, EqBand { on: false, ..high }),
            (EqBand { on: false, ..low }, high),
            (low, feedback(high)),
            (feedback(low), high),
        ] {
            assert_eq!(leans(low, high), None, "{low:?} and {high:?}");
        }
        // Once there is nothing to lean on it stands by itself again, and one
        // desk has one of each.
        let was = EqBand {
            beside: Some(to),
            ..low
        };
        assert_eq!(leans(was, EqBand { on: false, ..high }), None);
        let mut three = [low, low, high];
        eq_lean(&mut three);
        assert_eq!(three.map(|band| band.beside), [Some(to), None, None]);
    }

    #[test]
    fn a_consoles_low_shelf_switched_in_and_not_turned_widens_the_high_one() {
        let mut both = [
            shelf_of(Shape::LowShelf, EqCurve::Console, 60.0, 0.0, EQ_Q_FLAT),
            shelf_of(Shape::HighShelf, EqCurve::Console, 12e3, 12.0, EQ_Q_FLAT),
        ];
        let at = |band: &EqBand, hz: f32| eq_band_db(band, 48e3, hz);
        assert_eq!(at(&both[0], 800.0), 0.0, "alone it is nothing");
        eq_lean(&mut both);
        let by = at(&both[0], 800.0);
        assert!((1.0..2.5).contains(&by), "it is {by}");
        // Through nothing to either side it does not jump.
        for (gain, near) in [(0.001, 0.01), (-0.001, 0.01)] {
            both[0].gain_db = gain;
            let is = at(&both[0], 800.0);
            assert!((is - by).abs() < near, "{gain}: {is} and {by}");
        }
        // And a high one not turned leaves the low one as it is alone.
        both[1].gain_db = 0.0;
        both[0].gain_db = 9.0;
        eq_lean(&mut both);
        for hz in [30.0, 200.0, 800.0, 3e3, 15e3] {
            let alone = EqBand {
                beside: None,
                ..both[0]
            };
            let off = at(&both[0], hz) - at(&alone, hz);
            assert!(off.abs() < 0.05, "{hz} Hz is out by {off}");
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

    // Its low cut, at the end of the board: a capacitor in, the coil to
    // earth, a capacitor out, with what feeds it and what it is loaded by in
    // thousands of ohms, and all it lets by far up as one.
    fn low_cut_board(
        hz: f64,
        (nano, henries): (f64, f64),
        (fed, loaded, wire): (f64, f64, f64),
    ) -> f64 {
        let mut net = Net::new(3);
        net.fed(0, fed);
        net.lets(0, 1, farads(hz, nano));
        let turn = 2.0 * PI * hz * henries * 1e-3;
        net.ground(1, part((1.0, 0.0), (wire * henries.sqrt(), turn)));
        net.lets(1, 2, farads(hz, nano));
        net.ground(2, (1.0 / loaded, 0.0));
        db(net.solve()[2]) + 20.0 * ((fed + loaded) / loaded).log10()
    }

    // By the pitch its dial says: the capacitors, in billionths, and how
    // much of the coil, in henries.
    const LOW_CUT_BOARDS: [(f32, (f64, f64)); 4] = [
        (50.0, (1000.0, 10.0)),
        (80.0, (470.0, 7.0)),
        (160.0, (220.0, 3.0)),
        (300.0, (122.0, 1.3)),
    ];

    fn console_cut(hz: f32) -> EqBand {
        shelf_of(Shape::LowCut, EqCurve::Console, hz, 0.0, EQ_Q_FLAT)
    }

    #[test]
    fn a_consoles_low_cut_is_what_the_whole_circuit_does() {
        for (dial, parts) in LOW_CUT_BOARDS {
            let ratio = ratio(&console_cut(dial)).unwrap();
            for hz in HEARD {
                let is = low_cut_board(hz, parts, (1.44, 4.62, 0.27));
                let ours = 10.0 * power(&ratio, hz / dial as f64).log10();
                assert!(
                    (is - ours).abs() < 0.001,
                    "at {dial}: {hz} Hz is {is}, ours {ours}"
                );
            }
        }
    }

    // Read off an analyser's chart of one, by the pitch its dial says, less
    // what it does with the cut switched out: to a tenth of a dB or so.
    const LOW_CUTS_SEEN: [(f32, &[(f32, f32)]); 4] = [
        (
            50.0,
            &[
                (20.5, -16.3),
                (24.8, -11.9),
                (30.0, -7.8),
                (36.4, -4.2),
                (42.0, -2.3),
                (48.4, -1.0),
            ],
        ),
        (
            80.0,
            &[
                (22.5, -29.0),
                (30.0, -21.8),
                (40.0, -14.4),
                (50.8, -8.1),
                (61.5, -3.9),
                (90.2, -0.6),
            ],
        ),
        (
            160.0,
            &[
                (53.3, -28.3),
                (71.0, -20.7),
                (90.2, -14.1),
                (109.2, -8.6),
                (126.0, -5.0),
                (138.6, -2.9),
            ],
        ),
        (
            300.0,
            &[
                (104.1, -28.9),
                (132.2, -22.5),
                (167.8, -16.1),
                (203.2, -10.8),
                (234.6, -6.9),
                (270.7, -3.7),
            ],
        ),
    ];

    #[test]
    fn a_consoles_low_cut_is_what_was_measured_of_a_real_one() {
        for (dial, seen) in LOW_CUTS_SEEN {
            let band = console_cut(dial);
            for (hz, was) in seen {
                let is = eq_analog_db(&band, 192_000.0, *hz);
                assert!(
                    (is - was).abs() < 0.4,
                    "at {dial}: {hz} Hz is {is}, was {was}"
                );
            }
        }
    }

    // Read off the same analyser's chart of the same one, each knob turned
    // all the way up or down: the pitch its dial says, which way, and what
    // it does, less what it does set flat. A high shelf's 12 kHz is its
    // only place, and a bell's is where its top was, a few in a hundred
    // from what its dial says.
    type Seen = (Shape, f32, f32, &'static [(f32, f32)]);
    const BANDS_SEEN: [Seen; 16] = [
        (
            Shape::LowShelf,
            35.0,
            1.0,
            &[
                (20.5, 15.4),
                (55.9, 13.3),
                (71.0, 11.5),
                (99.2, 8.8),
                (120.0, 7.2),
                (203.0, 3.2),
                (312.0, 0.7),
            ],
        ),
        (
            Shape::LowShelf,
            60.0,
            1.0,
            &[
                (20.5, 14.7),
                (40.0, 15.0),
                (71.0, 14.6),
                (99.2, 12.8),
                (152.0, 9.4),
                (312.0, 3.4),
                (504.0, 0.4),
            ],
        ),
        (
            Shape::LowShelf,
            110.0,
            1.0,
            &[
                (20.5, 14.4),
                (99.2, 14.4),
                (120.0, 13.9),
                (152.0, 12.8),
                (258.0, 8.7),
                (416.0, 4.5),
                (610.0, 1.7),
            ],
        ),
        (
            Shape::LowShelf,
            220.0,
            1.0,
            &[
                (40.0, 14.1),
                (152.0, 13.5),
                (203.0, 12.7),
                (312.0, 10.4),
                (504.0, 6.6),
                (640.0, 4.8),
                (984.0, 2.0),
            ],
        ),
        (
            Shape::LowShelf,
            35.0,
            -1.0,
            &[
                (20.5, -19.5),
                (30.0, -19.9),
                (44.0, -17.4),
                (61.5, -13.9),
                (120.0, -7.4),
                (203.0, -3.4),
                (312.0, -0.9),
            ],
        ),
        (
            Shape::LowShelf,
            60.0,
            -1.0,
            &[
                (20.5, -17.9),
                (40.0, -19.4),
                (61.5, -18.5),
                (81.9, -16.2),
                (152.0, -9.7),
                (258.0, -5.0),
                (416.0, -1.4),
            ],
        ),
        (
            Shape::LowShelf,
            110.0,
            -1.0,
            &[
                (40.0, -18.2),
                (81.9, -18.4),
                (99.2, -17.7),
                (152.0, -14.4),
                (258.0, -8.9),
                (312.0, -7.1),
                (504.0, -2.8),
            ],
        ),
        (
            Shape::LowShelf,
            220.0,
            -1.0,
            &[
                (40.0, -17.4),
                (152.0, -16.1),
                (203.0, -14.7),
                (312.0, -11.2),
                (504.0, -6.6),
                (640.0, -4.7),
                (984.0, -1.8),
            ],
        ),
        (
            Shape::Bell,
            360.0,
            1.0,
            &[
                (66.0, 3.4),
                (153.0, 9.6),
                (298.0, 17.7),
                (416.0, 17.8),
                (582.0, 13.5),
                (1420.0, 5.1),
                (3466.0, 1.2),
            ],
        ),
        (
            Shape::Bell,
            738.0,
            1.0,
            &[
                (103.0, 2.0),
                (252.0, 7.1),
                (465.0, 13.7),
                (727.0, 18.9),
                (1270.0, 12.8),
                (2346.0, 6.4),
                (5121.0, 2.0),
            ],
        ),
        (
            Shape::Bell,
            1545.0,
            1.0,
            &[
                (252.0, 2.8),
                (650.0, 9.4),
                (1201.0, 16.9),
                (1775.0, 18.1),
                (2098.0, 16.1),
                (3278.0, 10.3),
                (6401.0, 4.3),
            ],
        ),
        (
            Shape::Bell,
            3200.0,
            1.0,
            &[
                (492.0, 3.0),
                (1343.0, 10.2),
                (2346.0, 16.6),
                (3278.0, 19.0),
                (3875.0, 17.9),
                (5725.0, 13.1),
                (11180.0, 6.5),
            ],
        ),
        (
            Shape::Bell,
            5085.0,
            1.0,
            &[
                (1016.0, 2.3),
                (2346.0, 7.7),
                (3875.0, 14.9),
                (5121.0, 18.9),
                (5725.0, 17.9),
                (7566.0, 12.7),
                (13216.0, 5.7),
            ],
        ),
        (
            Shape::Bell,
            7200.0,
            1.0,
            &[
                (1587.0, 1.5),
                (3875.0, 7.1),
                (5121.0, 11.6),
                (6768.0, 18.3),
                (7566.0, 18.3),
                (8459.0, 15.6),
                (12499.0, 7.7),
            ],
        ),
        (
            Shape::HighShelf,
            12000.0,
            1.0,
            &[
                (298.0, -1.0),
                (769.0, -1.5),
                (1678.0, 3.2),
                (3278.0, 8.7),
                (6401.0, 13.6),
                (10000.0, 16.0),
                (19528.0, 18.4),
            ],
        ),
        (
            Shape::HighShelf,
            12000.0,
            -1.0,
            &[
                (298.0, 0.7),
                (769.0, 1.3),
                (1678.0, -3.1),
                (3278.0, -8.7),
                (6401.0, -14.0),
                (10000.0, -17.0),
                (19528.0, -19.7),
            ],
        ),
    ];

    #[test]
    fn a_consoles_curves_are_what_was_measured_of_a_real_one() {
        for (shape, dial, way, seen) in BANDS_SEEN {
            // How far its knob goes is the unit's: what it does on the way
            // is what is held.
            let far = |gain: f32| {
                let band = shelf_of(shape, EqCurve::Console, dial, way * gain, EQ_Q_FLAT);
                seen.iter().fold(0.0f32, |far, (hz, was)| {
                    far.max((eq_analog_db(&band, 192_000.0, *hz) - was).abs())
                })
            };
            let least = (120..240)
                .map(|k| far(k as f32 / 10.0))
                .fold(99.0, f32::min);
            println!("EQ {shape:?} {dial} {way}: {least:.2} dB from one");
            assert!(least < 0.6, "{shape:?} {dial} {way}: {least}");
        }
    }

    #[test]
    fn another_makers_low_cut_is_the_same_board_fed_from_less() {
        // Read off a sweep of one by another maker, which rises further past
        // each pitch: all it takes is next to nothing before it.
        let seen: [(usize, &[(f64, f64)]); 3] = [
            (0, &[(29.2, -9.1), (35.4, -4.4), (42.9, -0.9), (60.6, 0.97)]),
            (
                2,
                &[(89.0, -15.7), (107.8, -9.9), (130.6, -4.2), (184.5, 0.8)],
            ),
            (3, &[(207.0, -11.2), (260.6, -4.3), (540.4, 0.8)]),
        ];
        for (place, seen) in seen {
            let (dial, parts) = LOW_CUT_BOARDS[place];
            for (hz, was) in seen {
                let is = low_cut_board(*hz, parts, (0.075, 4.83, 0.262));
                assert!((is - was).abs() < 0.4, "at {dial}: {hz} is {is}, was {was}");
            }
        }
    }

    #[test]
    fn a_consoles_low_cut_says_its_own_slope_and_ring() {
        let plain = |q: f32, slope: u32, gain_db: f32| EqBand {
            on: true,
            shape: Shape::LowCut,
            hz: 80.0,
            gain_db,
            q,
            slope,
            ..EqBand::default()
        };
        let asked = eq_analog_db(&console_cut(80.0), 48_000.0, 60.0);
        for (q, slope, gain) in [
            (0.1, 6, 0.0),
            (9.0, 96, 12.0),
            (0.7, super::super::EQ_WALL, -9.0),
        ] {
            let band = plain(q, slope, gain).curved(EqCurve::Console, 2.0);
            assert_eq!(eq_analog_db(&band, 48_000.0, 60.0), asked);
        }
        // Down about 18 dB an octave, and less where the coil is all wire.
        let at = |hz: f32| eq_analog_db(&console_cut(300.0), 192_000.0, hz);
        assert!((at(150.0) - at(75.0) - 18.5).abs() < 0.7);
        assert!((at(20.0) - at(10.0)) < 15.5);
    }

    #[test]
    fn a_consoles_low_cut_is_a_filter_near_what_it_was_asked_to_be() {
        // Its first 30 dB, to 1 kHz and over it.
        for rate in [44_100.0f32, 48_000.0, 96_000.0] {
            let mut worst = [0.0f32; 2];
            for hz in [
                10.0, 20.0, 50.0, 80.0, 120.0, 300.0, 1000.0, 3000.0, 8000.0, 16_000.0,
            ] {
                let band = console_cut(hz);
                let mut eq = Eq::new(rate);
                eq.set(0, &band);
                eq.settle();
                for at in 0..59 {
                    let at_hz = 20.0 * 2f32.powf(at as f32 / 6.0);
                    let asked = eq_analog_db(&band, rate, at_hz);
                    let off = eq.response(at_hz, Place::Left).0 - asked;
                    assert!(off.is_finite());
                    if asked > -30.0 {
                        let most = &mut worst[(hz > 1000.0) as usize];
                        *most = most.max(off.abs());
                    }
                }
            }
            println!("EQ {rate} a console's low cut {worst:.3?}");
            assert!(worst[0] < 0.02 && worst[1] < 0.1, "{rate}: {worst:?}");
        }
    }

    #[test]
    fn a_consoles_curves_agree_with_anothers_working_from_its_drawings() {
        // Theirs, with a knob all the way up and a little left at its end.
        for (shape, dial, gain, at, was) in [
            (Shape::HighShelf, 12_000.0, 22.37, 12_000.0, 18.27),
            (Shape::Bell, 1600.0, 19.03, 1600.0, 19.03),
        ] {
            let band = shelf_of(shape, EqCurve::Console, dial, gain, EQ_Q_FLAT);
            let is = eq_analog_db(&band, 192_000.0, at);
            assert!((is - was).abs() < 0.1, "{shape:?}: {is}, was {was}");
        }
        // Theirs has an amplifier with no end to it.
        let is = shelves_short(35.0, 0.0, Some(100.0), 0.5, 0.0);
        assert!((is - 21.27).abs() < 0.1, "{is}");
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
    fn every_setting_of_a_circuit_is_a_filter() {
        // Not only the round ones: at every pitch and gain, with the other
        // shelf there and without, each filter is made of numbers and is one
        // that settles.
        use super::super::{EqBeside, SECTIONS};
        let beside = EqBeside {
            hz: 8000.0,
            gain_db: 3.0,
        };
        let curves = [
            EqCurve::Passive,
            EqCurve::Feedback,
            EqCurve::Console,
            EqCurve::Steady,
            EqCurve::Broad,
            EqCurve::Sliding,
            EqCurve::Lifting,
            EqCurve::Opened,
            EqCurve::Channel,
        ];
        let shapes = [
            Shape::Bell,
            Shape::LowShelf,
            Shape::HighShelf,
            Shape::LowCut,
            Shape::HighCut,
        ];
        // As wide as they come, and one as much of a peak as it can be.
        let widths = curves.map(|curve| (curve, EQ_Q_FLAT));
        let mut bad = 0;
        for (curve, width) in widths.into_iter().chain([(EqCurve::Channel, 2.0)]) {
            for shape in shapes {
                for (rate, step) in [(44_100.0, 0.211f32), (96_000.0, 0.277)] {
                    for h in 0..24 {
                        let hz = 20.0 * 1.35f32.powi(h) + 0.0371;
                        for k in 0..(48.0 / step) as i32 {
                            let gain_db = -24.0 + k as f32 * step;
                            for beside in [None, Some(beside)] {
                                let band = EqBand {
                                    beside: beside.filter(|_| shape == Shape::LowShelf),
                                    ..shelf_of(shape, curve, hz, gain_db, width)
                                };
                                let made: [Coefs; SECTIONS] = super::super::sections(&band, rate).0;
                                let right = made.iter().all(|c| {
                                    c.iter().all(|v| v.is_finite()) && c[0] > 0.0 && c[1] > 0.0
                                });
                                if !right && bad < 3 {
                                    println!("{curve:?} {shape:?} {hz} Hz {gain_db} dB {rate}");
                                }
                                bad += usize::from(!right);
                            }
                        }
                    }
                }
            }
        }
        assert_eq!(bad, 0);
    }

    #[test]
    fn a_shelf_of_a_circuit_can_follow_the_level() {
        use super::super::{EqDynamic, STEPS, steps, swings};
        for curve in [
            EqCurve::Passive,
            EqCurve::Feedback,
            EqCurve::Console,
            EqCurve::Channel,
        ] {
            for shape in [Shape::LowShelf, Shape::HighShelf, Shape::Bell] {
                let band = EqBand {
                    dynamic: Some(EqDynamic {
                        range_db: -16.0,
                        ..EqDynamic::default()
                    }),
                    ..shelf_of(shape, curve, 300.0, 8.0, 1.1)
                };
                assert!(swings(&band));
                // The tone control has no bell.
                if band.curve() != curve {
                    continue;
                }
                // At each step it is the shelf it would be set to that gain.
                let (made, count) = steps(&band, 48_000.0);
                for k in 0..STEPS {
                    let gain_db = 8.0 - 16.0 * k as f32 / (STEPS - 1) as f32;
                    let set = EqBand { gain_db, ..band };
                    for hz in [40.0f32, 300.0, 2000.0] {
                        let at = 2.0 * PI * hz as f64 / 48_000.0;
                        let through =
                            |filter: &[Coefs; STEPS]| super::super::section_at(&filter[k], at).0;
                        let is = 20.0 * made[..count].iter().map(through).product::<f64>().log10();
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
            let passive = plain.curved(EqCurve::Passive, 2.0);
            assert_eq!(passive == plain, shape != Shape::Bell, "{shape:?}");
            assert_eq!(plain.curved(EqCurve::Feedback, 2.0), plain);
            let console = plain.curved(EqCurve::Console, 2.0);
            let has = matches!(shape, Shape::Bell | Shape::LowCut);
            assert_eq!(console == plain, !has, "{shape:?}");
        }
    }
}
