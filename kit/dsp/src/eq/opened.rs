//! The first equaliser with a pitch, a width and a gain for every band, of
//! the early 1970s (`docs/eq.md`, "Old units' curves"). A band is a filter
//! of two resistors and two capacitors turned inside out by an amplifier, as
//! a bell. It has no filter for a shelf: with the width all the way round a
//! switch moves one of the two resistors far from the other, which takes one
//! side of the bell to where nobody hears it, under 5 Hz or over 36 kHz. So
//! a shelf turns once, 6 dB an octave, at a place its gain does not move.
//! Worked out from the drawing and the parts list, and held to the maker's
//! own chart.

use super::{EqBand, Shape};
use std::f64::consts::PI;

/// Top and bottom, each so much without s, with it and with its square.
type Plain = [[f64; 3]; 2];

// How much of the filter goes round again with the width at its broadest,
// where the switch is. The chart's three edges have this between them.
const BROAD: f64 = 0.0345;

// A band's parts: the two knobs that set its pitch and what is in a row
// with each, in ohms, and the capacitor across the filter and the one to
// earth, in farads. The two to earth are chosen as each unit is tested, and
// these are what the chart has.
struct Parts {
    knob: f64,
    row: f64,
    across: f64,
    earth: f64,
}
const LOW: Parts = Parts {
    knob: 100e3,
    row: 1600.0,
    across: 3300e-12,
    earth: 3.567e-6,
};
const HIGH: Parts = Parts {
    knob: 100e3,
    row: 1500.0,
    across: 100e-12,
    earth: 0.1587e-6,
};
// What the low band's switch puts in a row with the resistor on the
// amplifier's side. The high band's takes the other one's knob out.
const PUT_IN: f64 = 220e3;

impl Parts {
    // The lowest pitch its bell can have.
    fn lowest(&self) -> f64 {
        1.0 / (2.0 * PI * (self.knob + self.row) * (self.across * self.earth).sqrt())
    }

    // The two resistors at `hz`, the amplifier's side first.
    fn shelf(&self, low: bool, hz: f64) -> (f64, f64) {
        let both = (self.knob + self.row) * self.lowest() / hz;
        match low {
            true => (both + PUT_IN, both),
            false => (both, self.row.min(both)),
        }
    }

    // What is under the band's bell with those two, s in units of `hz`.
    fn under(&self, (near, far): (f64, f64), hz: f64) -> [f64; 3] {
        let w = 2.0 * PI * hz;
        let loses = self.across * (near + far);
        let peaks = self.earth * near;
        [
            1.0,
            w * (loses + BROAD * (loses + peaks)) / (1.0 + BROAD),
            w * w * near * far * self.across * self.earth,
        ]
    }
}

/// A shelf that lifts `gain` times where it does the most, or takes that off
/// the other way up. What the unit has left at its flat end, 0.9 dB of its
/// 12, is level and is left out.
pub(super) fn shelf(band: &EqBand, gain: f64) -> Plain {
    let low = band.shape == Shape::LowShelf;
    let (parts, hz) = (if low { &LOW } else { &HIGH }, band.hz as f64);
    let [still, turns, twice] = parts.under(parts.shelf(low, hz), hz);
    [[still, gain * turns, twice], [still, turns, twice]]
}

/// How narrow a bell is as an ordinary bell's Q, `q` being its filter's: the
/// knob is outside the filter, so its width is the same at any gain.
pub(super) fn narrow(q: f64, gain_db: f64) -> f64 {
    q * 10f64.powf(-gain_db.abs() / 40.0)
}

#[cfg(test)]
mod tests {
    use super::super::old::tests::{C, Net, WIRE, db, part, times};
    use super::super::{Eq, EqCurve, Place, eq_analog_db};
    use super::*;

    fn band(shape: Shape, hz: f32, gain_db: f32, q: f32) -> EqBand {
        EqBand {
            on: true,
            shape,
            hz,
            gain_db,
            q,
            ..EqBand::default()
        }
        .curved(EqCurve::Opened, q)
    }

    // The whole of a band at `hz`, solved as it stands: the filter fed by
    // the amplifier, how much more that gives than it is sent, how much of
    // it goes round again, and what is added to the sound itself.
    fn board(parts: &Parts, (near, far): (f64, f64), adds: f64, hz: f64) -> f64 {
        let turns = |farads: f64| (0.0, 2.0 * PI * hz * farads * 1e3);
        let mut net = Net::new(3);
        net.fed_if(0, WIRE, true);
        net.ohms(0, 1, near / 1e3);
        net.ohms(1, 2, far / 1e3);
        net.lets(0, 2, turns(parts.across));
        net.ground(1, turns(parts.earth));
        let gives = part((BROAD, 0.0), net.solve()[2]);
        let comes = part(gives, (1.0 + gives.0, gives.1));
        let out: C = times((adds, 0.0), comes);
        db((1.0 + out.0, out.1))
    }

    const ADDS: f64 = 3.438;

    // The maker's own chart of its shelves, all the way up: the dashes of
    // it that a scan has kept, for each of the ends of each dial.
    const LOWEST: [(f64, f64); 10] = [
        (11.0, 12.4),
        (12.7, 11.8),
        (14.2, 11.6),
        (15.4, 11.2),
        (16.1, 11.0),
        (21.0, 9.6),
        (22.2, 9.4),
        (24.0, 8.8),
        (25.9, 8.5),
        (34.0, 6.7),
    ];
    const LOW_HIGHEST: [(f64, f64); 5] = [
        (1736.0, 7.7),
        (1815.0, 7.4),
        (2102.0, 6.7),
        (2201.0, 6.5),
        (2766.0, 5.2),
    ];
    const HIGHEST: [(f64, f64); 6] = [
        (1416.0, 1.3),
        (1500.0, 1.3),
        (1661.0, 1.4),
        (1832.0, 1.4),
        (2205.0, 1.7),
        (2324.0, 1.7),
    ];

    #[test]
    fn the_first_parametrics_shelves_are_its_makers_chart() {
        let low = |knob: f64| (knob + LOW.row + PUT_IN, knob + LOW.row);
        let high = |knob: f64| (knob + HIGH.row, HIGH.row);
        for (says, parts, two, seen) in [
            ("low at its lowest", &LOW, low(LOW.knob), &LOWEST[..]),
            ("low at its highest", &LOW, low(0.0), &LOW_HIGHEST[..]),
            ("high at its highest", &HIGH, high(0.0), &HIGHEST[..]),
        ] {
            let far = seen.iter().fold(0.0f64, |far, (hz, was)| {
                far.max((board(parts, two, ADDS, *hz) - was).abs())
            });
            println!("EQ opened {says}: {far:.2} dB from the chart");
            assert!(far < 0.2, "{says}: {far}");
        }
        // And what it is level at: 12.9 where it lifts and 0.9 where not.
        let flat = board(&LOW, low(0.0), ADDS, 60_000.0);
        assert!((flat - 0.9).abs() < 0.1, "{flat}");
        let top = board(&LOW, low(0.0), ADDS, 160.0);
        assert!((top - 12.9).abs() < 0.2, "{top}");
    }

    #[test]
    fn the_first_parametrics_dials_end_where_its_drawing_says() {
        for (parts, from, to) in [(&LOW, 15.0, 800.0), (&HIGH, 420.0, 25_600.0)] {
            let lowest = parts.lowest();
            let highest = lowest * (parts.knob + parts.row) / parts.row;
            println!("EQ opened dial {lowest:.1} to {highest:.0}");
            assert!((lowest / from - 1.0f64).abs() < 0.1, "{lowest}");
            assert!((highest / to - 1.0f64).abs() < 0.16, "{highest}");
        }
    }

    #[test]
    fn an_opened_shelf_is_the_circuit_with_its_level_left_out() {
        for (shape, parts, hz) in [
            (Shape::LowShelf, &LOW, 30.0),
            (Shape::LowShelf, &LOW, 200.0),
            (Shape::HighShelf, &HIGH, 1000.0),
            (Shape::HighShelf, &HIGH, 9000.0),
        ] {
            let two = parts.shelf(shape == Shape::LowShelf, hz);
            let flat = db((1.0 + ADDS * BROAD / (1.0 + BROAD), 0.0));
            let most = (0..4000)
                .map(|k| board(parts, two, ADDS, 0.5 * 2f64.powf(k as f64 / 200.0)))
                .fold(0.0, f64::max);
            let band = band(shape, hz as f32, (most - flat) as f32, 0.7);
            for k in 0..40 {
                let at = 10.0 * 2f64.powf(k as f64 / 3.5);
                let off = eq_analog_db(&band, 192_000.0, at as f32) as f64
                    - (board(parts, two, ADDS, at) - flat);
                assert!(off.abs() < 0.01, "{shape:?} {hz} at {at}: {off}");
            }
        }
    }

    #[test]
    fn a_shelf_of_the_first_parametrics_is_level_as_far_as_can_be_heard() {
        let at = |shape, hz, gain, at| eq_analog_db(&band(shape, hz, gain, 0.7), 384_000.0, at);
        for (shape, hz, heard, past) in [
            (Shape::LowShelf, 400.0, 20.0, 1.5),
            (Shape::LowShelf, 60.0, 20.0, 1.5),
            (Shape::HighShelf, 1000.0, 15_000.0, 150_000.0),
            (Shape::HighShelf, 5000.0, 20_000.0, 150_000.0),
        ] {
            let is = at(shape, hz, 12.0, heard);
            assert!(is > 11.4, "{shape:?} {hz}: {is}");
            // And there its other side is.
            assert!(at(shape, hz, 12.0, past) < 7.0, "{shape:?} {hz}");
        }
        // More of it reaches further, and one that cuts is one that lifts
        // the other way up.
        let share = |gain: f32| at(Shape::HighShelf, 4000.0, gain, 1500.0) / gain;
        assert!(share(18.0) > 1.5 * share(3.0));
        for hz in [20.0, 300.0, 5000.0] {
            for shape in [Shape::LowShelf, Shape::HighShelf] {
                let sum = at(shape, 700.0, 9.0, hz) + at(shape, 700.0, -9.0, hz);
                assert!(sum.abs() < 1e-3);
            }
        }
    }

    #[test]
    fn a_bell_of_the_first_parametrics_has_one_filter_at_any_gain() {
        // How far either side what it adds is down by 3 dB is all its Q.
        for gain in [3.0f32, 9.0, 18.0] {
            let q = 2.0f32;
            let bell = band(Shape::Bell, 1000.0, gain, q);
            let over = 10f64.powf(gain as f64 / 20.0) - 1.0;
            // Where the filter is half its power, its two parts are alike.
            let x = 1.0 / (2.0 * q as f64) + (1.0 + 1.0 / (4.0 * (q * q) as f64)).sqrt();
            let is = eq_analog_db(&bell, 192_000.0, (1000.0 * x) as f32) as f64;
            let want = db((1.0 + 0.5 * over, 0.5 * over));
            assert!((is - want).abs() < 0.01, "{gain}: {is} {want}");
        }
    }

    #[test]
    fn an_opened_band_is_a_filter_near_what_it_was_asked_to_be() {
        for rate in [44_100.0f32, 48_000.0, 96_000.0] {
            let mut worst = [0.0f32; 2];
            for shape in [Shape::Bell, Shape::LowShelf, Shape::HighShelf] {
                for hz in [20.0, 60.0, 300.0, 1000.0, 4000.0, 12_000.0] {
                    for gain in [-30.0, -12.0, -3.0, 0.5, 6.0, 16.0, 30.0] {
                        for q in [0.1, 0.7, 2.5, 12.0] {
                            let band = band(shape, hz, gain, q);
                            let mut eq = Eq::new(rate);
                            eq.set(0, &band);
                            eq.settle();
                            for at in 0..59 {
                                let at = 20.0 * 2f32.powf(at as f32 / 6.0);
                                let off =
                                    eq.response(at, Place::Left).0 - eq_analog_db(&band, rate, at);
                                assert!(off.is_finite());
                                let most = &mut worst[(hz > 1000.0) as usize];
                                *most = most.max(off.abs());
                            }
                        }
                    }
                }
            }
            println!("EQ {rate} opened {worst:.2?}");
            assert!(worst[0] < 0.2 && worst[1] < 0.45, "{rate}: {worst:?}");
        }
    }
}
