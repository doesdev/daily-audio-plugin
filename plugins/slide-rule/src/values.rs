//! What the equaliser is made of, and how its two slides wire it.
//!
//! It is one bridged T, of 560 ohms a side: an arm over the top from the
//! way in to the way out, and one down from the middle to ground. With
//! nothing in the first and a short resistance in the second it takes
//! 14 dB off everything. A lift lets more over the top at some pitches
//! and, by a second part that is the first turned inside out, lets less
//! down at the same ones; a cut the other way about. Since each arm's
//! part answers the other's, what the source has to drive stays near its
//! own 600 ohms wherever the slides are, and at most settings to a
//! twentieth.
//!
//! The parts are those of a real unit of the fifties, from a drawing
//! made of one by hand with its coils measured: five of them, their
//! inductance and what their wire resists. Two of its capacitors have
//! no value on that drawing, and are worked back from what they have to
//! answer. Every coil comes to about 186 ohms a henry with all its
//! turns in use, which is what fine wire filling a permalloy dust ring
//! of eight tenths of an inch comes to; that they were wound on one is
//! a reading of that, and nobody has looked.

use kit_dsp::{Core, DUST, Metal, NICKEL, STEEL, Wiring, Wound};

/// How far each slide goes, in dB, and how far apart its notches are.
pub const LIFTS: f64 = 12.0;
pub const CUTS: f64 = 16.0;
pub const NOTCH: f64 = 2.0;

pub const LOW_HZ: [&str; 2] = ["40 Hz", "100 Hz"];
pub const HIGH_HZ: [&str; 4] = ["3 kHz", "5 kHz", "10 kHz", "15 kHz"];
pub const CORES: [&str; 3] = ["Dust", "Nickel", "Steel"];

/// What it is driven from and what it drives, in ohms.
pub const LINE: f64 = 600.0;
/// Full scale at its way in, in volts: 24 dB over the 0.775 a line is
/// counted from.
pub const FULL_SCALE_VOLTS: f64 = 17.36;
// Each side of the T.
const SIDE: f64 = 560.0;

// The slides' resistors, from their middle out. Over the top, for a
// cut; down the middle, for a cut; over the top, for a lift; and down
// the middle, for a lift.
const HIGH_CUT: [f64; 7] = [910.0, 1000.0, 1500.0, 1800.0, 3000.0, 4300.0, 9100.0];
const LOW_CUT: [f64; 7] = [1000.0, 1000.0, 1500.0, 1800.0, 3000.0, 4300.0, 9100.0];
const DOWN_CUT: [f64; 8] = [39.0, 27.0, 20.0, 15.0, 13.0, 10.0, 10.0, 15.0];
const HIGH_OVER: [f64; 6] = [4300.0, 1300.0, 680.0, 390.0, 240.0, 160.0];
const HIGH_DOWN: [f64; 6] = [75.0, 75.0, 120.0, 200.0, 430.0, 1300.0];
const LOW_OVER: [f64; 6] = [680.0, 560.0, 390.0, 330.0, 270.0, 220.0];
const LOW_DOWN: [f64; 5] = [56.0, 91.0, 150.0, 300.0, 910.0];

// Coils, in henries and ohms, and capacitors, for each pitch.
const LOW_LIFT_COIL: [(f64, f64); 2] = [(1.3, 233.0), (0.525, 130.0)];
const LOW_LIFT_CAP: [f64; 2] = [3.6e-6, 1.5e-6];
const LOW_CUT_COIL: (f64, f64) = (0.0288, 5.37);
const LOW_CUT_CAP: f64 = 0.089e-6;
const HIGH_CUT_COIL: (f64, f64) = (0.2763, 51.7);
const HIGH_CUT_CAP: f64 = 0.83e-6;
// They ring at no pitch heard; where the rule they are worked by is put
// right instead.
const HIGH_CUT_RIGHT: f64 = 13_000.0;
const OVER_COIL: [(f64, f64); 4] = [
    (0.0321, 6.61),
    (0.0208, 5.05),
    (0.0101, 3.5),
    (0.0061, 2.75),
];
const OVER_CAP: [f64; 4] = [0.088e-6, 0.056e-6, 0.026e-6, 0.017e-6];
const DOWN_COIL: [(f64, f64); 4] = [
    (0.0281, 6.6),
    (0.0186, 4.93),
    (0.0091, 3.39),
    (0.0057, 2.71),
];
const DOWN_CAP: [f64; 4] = [0.087e-6, 0.055e-6, 0.025e-6, 0.017e-6];

/// The place each coil has in the kit's circuit.
pub const LOW_LIFT: usize = 0;
pub const LOW_DROP: usize = 1;
pub const HIGH_DROP: usize = 2;
pub const HIGH_TOP: usize = 3;
pub const HIGH_FOOT: usize = 4;

// The ring, in cubic metres: 0.221 square centimetres round 5.09.
const RING: f64 = 1.125e-6;

/// One of the three cores, and what each henry on it has beside it for
/// what the metal's own currents lose: Legg's 13 thousand millionths
/// for dust, and for the rolled two what a sheet of a tenth of a
/// millimetre comes to.
pub fn core(at: usize) -> (Core, f64) {
    let (metal, beside): (Metal, f64) = match at {
        0 => (DUST, 2.4e7),
        1 => (NICKEL, 5.4e5),
        _ => (STEEL, 9.2e5),
    };
    (Core::of(metal, RING), beside)
}

/// Where the two slides are, in dB, and which pitch each lifts at.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Slides {
    pub low: f64,
    pub low_at: usize,
    pub high: f64,
    pub high_at: usize,
}

// The first `to` of these added up, with the last a part of one.
fn upto(all: &[f64], to: f64) -> f64 {
    let whole = (to.max(0.0) as usize).min(all.len());
    let part = all
        .get(whole)
        .map_or(0.0, |ohms| ohms * (to - whole as f64));
    all[..whole].iter().sum::<f64>() + part
}

// A resistance that ends in none at all: at each notch the ones before
// it added up, and from the last of them to the end open, evenly as
// what it lets through.
fn opens(all: &[f64], to: f64) -> f64 {
    let last = all.len() as f64;
    match to > last {
        true => all.iter().sum::<f64>() / (1.0 - (to - last)).max(0.0),
        false => upto(all, to),
    }
}

/// Everything joined up as the slides stand, with `beside` as `core`
/// gives it. Ground is nought, the way in 1, the way out 2.
pub fn wiring(slides: &Slides, beside: f64) -> Wiring {
    heard_at(slides, beside, 2)
}

/// The same, heard where it is fed: what the source sees of it.
pub fn load(slides: &Slides, beside: f64) -> Wiring {
    heard_at(slides, beside, 1)
}

fn heard_at(slides: &Slides, beside: f64, heard: usize) -> Wiring {
    const GROUND: usize = 0;
    const IN: usize = 1;
    const OUT: usize = 2;
    const MIDDLE: usize = 3;
    let wound = |(henries, ohms): (f64, f64), more: f64| Wound {
        henries,
        ohms: ohms + more,
        beside: beside * henries,
    };
    let low = slides.low.clamp(-CUTS, LIFTS) / NOTCH;
    let high = slides.high.clamp(-CUTS, LIFTS) / NOTCH;
    let (low_at, high_at) = (slides.low_at.min(1), slides.high_at.min(3));
    let mut last = MIDDLE;
    let mut point = || {
        last += 1;
        last
    };
    let mut wires = Wiring::new(IN, LINE, heard)
        .resistor(OUT, GROUND, LINE)
        .resistor(IN, MIDDLE, SIDE)
        .resistor(MIDDLE, OUT, SIDE);

    // Over the top, from the way in: what cuts the high, then what cuts
    // the low, and then either lift between there and the way out. A
    // slide on its other side leaves a wire.
    let mut over = IN;
    if high < 0.0 {
        let to = point();
        wires = wires
            .coil(
                HIGH_DROP,
                over,
                to,
                wound(HIGH_CUT_COIL, 0.0),
                HIGH_CUT_RIGHT,
            )
            .resistor(over, to, opens(&HIGH_CUT, -high));
        over = to;
    }
    if low < 0.0 {
        let to = point();
        wires = wires.cap(LOW_DROP, over, to, LOW_CUT_CAP, 0.0).resistor(
            over,
            to,
            opens(&LOW_CUT, -low),
        );
        over = to;
    }
    let all: f64 = LOW_OVER.iter().sum();
    if low > 0.0 {
        // The coil lies across more of the row as the slide goes up.
        let across = upto(&LOW_OVER, low);
        let tap = match across < all {
            true => point(),
            false => OUT,
        };
        wires = wires
            .resistor(OUT, tap, all - across)
            .resistor(tap, over, across)
            .coil(LOW_LIFT, tap, over, wound(LOW_LIFT_COIL[low_at], 0.0), 0.0);
    } else {
        wires = wires.resistor(OUT, over, all);
    }
    let mut row = HIGH_OVER;
    row.reverse();
    let hz = |(henries, _): (f64, f64), farads: f64| {
        1.0 / (std::f64::consts::TAU * (henries * farads).sqrt())
    };
    if high > 0.0 {
        let (coil, cap) = (OVER_COIL[high_at], OVER_CAP[high_at]);
        // Under its first notch it lets through that much less.
        let more = match high < 1.0 {
            true => row.iter().sum::<f64>() / high,
            false => upto(&row, 7.0 - high),
        };
        let (between, own) = (point(), hz(coil, cap));
        wires = wires
            .coil(HIGH_TOP, OUT, between, wound(coil, more), own)
            .cap(HIGH_TOP, between, over, cap, own);
    }

    // Down the middle: the high lift's answer, the row both cuts take
    // out of, and the low lift's answer.
    let mut down = MIDDLE;
    if high > 0.0 {
        let to = point();
        let (coil, cap) = (DOWN_COIL[high_at], DOWN_CAP[high_at]);
        let own = hz(coil, cap);
        wires = wires
            .resistor(down, to, upto(&HIGH_DOWN, high))
            .coil(HIGH_FOOT, down, to, wound(coil, 0.0), own)
            .cap(HIGH_FOOT, down, to, cap, own);
        down = to;
    }
    let foot = match low > 0.0 {
        true => point(),
        false => GROUND,
    };
    let (mut low_cut, mut high_cut) = (upto(&DOWN_CUT, -low), upto(&DOWN_CUT, -high));
    let whole: f64 = DOWN_CUT.iter().sum();
    let (mut at, mut from) = (0.0, down);
    let (mut low_to, mut high_to) = (down, down);
    while low_cut > at || high_cut > at {
        // The nearer of the two taps, and then the other.
        let next = match (low_cut > at, high_cut > at) {
            (true, true) => low_cut.min(high_cut),
            (true, false) => low_cut,
            _ => high_cut,
        };
        let to = match next < whole {
            true => point(),
            false => foot,
        };
        wires = wires.resistor(from, to, next - at);
        if low_cut == next {
            (low_to, low_cut) = (to, 0.0);
        }
        if high_cut == next {
            (high_to, high_cut) = (to, 0.0);
        }
        (at, from) = (next, to);
    }
    if at < whole {
        wires = wires.resistor(from, foot, whole - at);
    }
    if high < 0.0 {
        wires = wires.cap(HIGH_DROP, down, high_to, HIGH_CUT_CAP, HIGH_CUT_RIGHT);
    }
    if low < 0.0 {
        wires = wires.coil(LOW_DROP, down, low_to, wound(LOW_CUT_COIL, 0.0), 0.0);
    }
    if low > 0.0 {
        wires = wires.resistor(foot, GROUND, opens(&LOW_DOWN, low)).cap(
            LOW_LIFT,
            foot,
            GROUND,
            LOW_LIFT_CAP[low_at],
            0.0,
        );
    }
    wires
}

/// What it lets through with both slides in the middle, of what the
/// source has: what is put back after it.
pub fn flat() -> f64 {
    let [re, im] = wiring(&Slides::default(), f64::INFINITY).at(1000.0);
    re.hypot(im)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn db(slides: &Slides, hz: f64) -> f64 {
        let [re, im] = wiring(slides, core(0).1).at(hz);
        20.0 * (re.hypot(im) / flat()).log10()
    }

    fn low(low: f64, low_at: usize) -> Slides {
        Slides {
            low,
            low_at,
            ..Slides::default()
        }
    }

    fn high(high: f64, high_at: usize) -> Slides {
        Slides {
            high,
            high_at,
            ..Slides::default()
        }
    }

    #[test]
    fn it_takes_fourteen_decibels_off_everything() {
        // Against the half a matched line would have had.
        let lost = 20.0 * (2.0 * flat()).log10();
        assert!((lost + 14.06).abs() < 0.02, "{lost}");
    }

    #[test]
    fn every_notch_is_two_decibels_from_the_last() {
        // At the pitch each is marked for: a unit's own drawing gives
        // resistors of the sizes sold, so none is out by more than half.
        for n in 1..=6 {
            let want = n as f64 * NOTCH;
            for (at, hz) in [40.0, 100.0].into_iter().enumerate() {
                let got = db(&low(want, at), hz);
                assert!((got - want).abs() < 0.5, "{hz} at {want}: {got}");
            }
            for (at, hz) in [3000.0, 5000.0, 10_000.0, 15_000.0].into_iter().enumerate() {
                let near = (0..60).map(|i| hz * 0.8 * 1.6f64.powf(i as f64 / 59.0));
                let got = near.map(|hz| db(&high(want, at), hz)).fold(0.0, f64::max);
                assert!((got - want).abs() < 0.5, "{hz} at {want}: {got}");
            }
        }
        for n in 1..=8 {
            let want = n as f64 * -NOTCH;
            let got = [db(&low(want, 0), 100.0), db(&high(want, 0), 10_000.0)];
            for got in got {
                assert!((got - want).abs() < 0.5, "at {want}: {got}");
            }
        }
    }

    #[test]
    fn between_two_notches_it_is_between_them() {
        type Slide = fn(f64, usize) -> Slides;
        let sides: [(Slide, f64, f64); 2] = [(low, 50.0, 50.0), (high, 10_000.0, 3000.0)];
        for (slides, cuts, lifts) in sides {
            for (from, hz) in [(-16.0, cuts), (0.0, lifts)] {
                let mut was = db(&slides(from, 0), hz);
                let steps = if from < 0.0 { 160 } else { 120 };
                for step in 1..=steps {
                    let gain = from + step as f64 * 0.1;
                    let got = db(&slides(gain, 0), hz);
                    let by = got - was;
                    // The last of a cut hardly moves: a resistor there
                    // is taken away and not made larger.
                    assert!(by > -0.01 && by < 0.45, "{gain} at {hz}: {by}");
                    was = got;
                }
            }
        }
    }

    #[test]
    fn what_the_source_sees_stays_within_two_fifths_wherever_the_slides_are() {
        let (mut least, mut most) = (f64::INFINITY, 0.0f64);
        for l in [-16.0, -8.0, 0.0, 6.0, 12.0] {
            for h in [-16.0, -8.0, 0.0, 6.0, 12.0] {
                let slides = Slides {
                    low: l,
                    high: h,
                    ..Slides::default()
                };
                for hz in [20.0, 60.0, 200.0, 1000.0, 3000.0, 12_000.0] {
                    // As a share of the source, and so as ohms.
                    let [re, im] = load(&slides, core(0).1).at(hz);
                    let size = (1.0 - re) * (1.0 - re) + im * im;
                    let ohms = LINE * re.hypot(im) / size.sqrt();
                    (least, most) = (least.min(ohms), most.max(ohms));
                }
            }
        }
        assert!(least > 550.0 && most < 805.0, "{least} to {most}");
    }

    #[test]
    fn a_cut_has_one_pitch_whatever_the_switch_says() {
        for hz in [50.0, 5000.0] {
            assert_eq!(db(&low(-8.0, 0), hz), db(&low(-8.0, 1), hz));
            assert_eq!(db(&high(-8.0, 0), hz), db(&high(-8.0, 3), hz));
        }
    }
}
