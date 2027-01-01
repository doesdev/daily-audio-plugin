//! An equaliser whose top shelf only lifts, and its bells (`docs/eq.md`,
//! "Old units' curves"). What it adds comes through one capacitor and meets
//! the sound in an amplifier, so the turn of it stays where it is whatever
//! the knob says: more of it reaches further down, and nothing of it is
//! ever steep. Held to a unit as measured. What the whole unit lifts
//! everything by as its knobs go up is level and no curve, and is left out.

/// Top and bottom, each so much without s, with it and with its square.
type Plain = [[f64; 3]; 2];

// Where that shelf turns, against what its switch says: the mean of the
// first four places, which are within two in a hundred of each other. The
// last two are 9 and 13 in a hundred higher.
const TURNS: f64 = 0.765;
// It has no way down. The unit's other high shelf has, and that is what a
// cut is: what comes through the capacitor is taken from what goes in.
const CUTS: f64 = 1.012;
// Every bell's own filter, two resistors and two capacitors.
const BELL: f64 = 0.49;

/// The high shelf that lifts `gain` times, or one that takes that off, the
/// other way up.
pub(super) fn shelf(gain: f64, up: bool) -> Plain {
    let at = if up { TURNS } else { CUTS };
    [[1.0, gain / at, 0.0], [1.0, 1.0 / at, 0.0]]
}

/// How narrow a bell is as an ordinary bell's Q. Its filter is the same
/// whichever way the knob goes, so one that cuts is narrower.
pub(super) fn narrow(gain_db: f64) -> f64 {
    BELL * 10f64.powf(-gain_db / 40.0)
}

#[cfg(test)]
mod tests {
    use super::super::{EQ_Q_FLAT, Eq, EqBand, EqCurve, Place, Shape, eq_analog_db};
    use super::*;

    fn band(shape: Shape, hz: f32, gain_db: f32) -> EqBand {
        EqBand {
            on: true,
            shape,
            hz,
            gain_db,
            ..EqBand::default()
        }
        .curved(EqCurve::Lifting, EQ_Q_FLAT)
    }

    // The unit as measured, read off two published charts: how much over a
    // knob at nought at a pitch, for each place of the switch. First what it
    // lifts everything by, and what it lifts the top by over that.
    type Chart = ((f32, f32), &'static [(f32, [f32; 6])]);
    const SWITCH: [f32; 6] = [2500.0, 5000.0, 10_000.0, 15_000.0, 20_000.0, 40_000.0];
    const CHARTS: [Chart; 2] = [
        (
            (3.765, 12.807),
            &[
                (1004.0, [10.59, 6.97, 4.90, 4.31, 4.02, 3.81]),
                (2010.0, [14.11, 10.66, 7.25, 5.77, 4.85, 4.12]),
                (3978.0, [15.78, 13.90, 10.70, 8.58, 6.76, 4.72]),
                (7966.0, [16.33, 15.67, 13.93, 12.21, 10.12, 6.57]),
                (15_953.0, [16.51, 16.30, 15.73, 14.90, 13.54, 9.96]),
            ],
        ),
        (
            (0.522, 3.27),
            &[
                (3978.0, [3.37, 2.49, 1.48, 1.03, 0.78, 0.57]),
                (7966.0, [3.67, 3.32, 2.52, 1.90, 1.32, 0.75]),
                (15_953.0, [3.75, 3.66, 3.34, 2.95, 2.38, 1.30]),
            ],
        ),
    ];
    // Where each place really turns, over what it says.
    const REALLY: [f32; 6] = [0.764, 0.778, 0.757, 0.752, 0.833, 0.864];

    #[test]
    fn a_shelf_that_only_lifts_is_a_unit_as_measured() {
        let (mut as_it_is, mut as_it_says) = (0.0f32, 0.0f32);
        for ((whole, lifts), seen) in CHARTS {
            for (hz, was) in seen {
                for (k, was) in was.iter().enumerate() {
                    let at = |by: f32| {
                        let band = band(Shape::HighShelf, SWITCH[k] * by, lifts);
                        whole + eq_analog_db(&band, 384_000.0, *hz) - was
                    };
                    as_it_is = as_it_is.max(at(REALLY[k] / TURNS as f32).abs());
                    if k < 4 {
                        as_it_says = as_it_says.max(at(1.0).abs());
                    }
                }
            }
        }
        println!("EQ lifting: {as_it_is:.2} dB from the charts, {as_it_says:.2} by its dial");
        assert!(as_it_is < 0.16, "{as_it_is}");
        assert!(as_it_says < 0.25, "{as_it_says}");
    }

    // Its bell at 160 the same way: what the whole is lifted by, the bell's
    // own gain over that, and how much over a knob at nought at each pitch.
    type Bell = (f32, f32, &'static [(f32, f32)]);
    const BELLS: [Bell; 4] = [
        (
            3.63,
            8.68,
            &[(40.0, 7.64), (160.0, 12.22), (500.0, 8.40), (2000.0, 4.31)],
        ),
        (
            1.72,
            5.51,
            &[(40.0, 3.78), (160.0, 7.16), (500.0, 4.25), (2000.0, 1.99)],
        ),
        (
            0.29,
            1.17,
            &[(40.0, 0.60), (160.0, 1.45), (500.0, 0.65), (2000.0, 0.32)],
        ),
        (
            -0.71,
            -4.61,
            &[
                (40.0, -1.46),
                (160.0, -5.26),
                (500.0, -1.75),
                (2000.0, -0.83),
            ],
        ),
    ];

    #[test]
    fn a_bell_of_the_one_that_only_lifts_is_the_unit_as_measured() {
        for (whole, gain, seen) in BELLS {
            // It says 160 and is at 154.
            let band = band(Shape::Bell, 154.0, gain);
            for (hz, was) in seen {
                let off = whole + eq_analog_db(&band, 192_000.0, *hz) - was;
                assert!(off.abs() < 0.2, "{gain} at {hz}: {off}");
            }
        }
    }

    #[test]
    fn a_cut_is_the_units_other_high_shelf_all_the_way_down() {
        // Over what it takes from everything, and over a knob at nought.
        let band = band(Shape::HighShelf, 2500.0, -9.14);
        for (hz, was) in [
            (2000.0, -4.87),
            (3500.0, -6.68),
            (5000.0, -7.38),
            (8000.0, -7.90),
            (12_000.0, -8.09),
        ] {
            let off = 0.89 + eq_analog_db(&band, 192_000.0, hz) - was;
            assert!(off.abs() < 0.1, "{hz}: {off}");
        }
    }

    #[test]
    fn more_of_a_lifting_shelf_reaches_further_down_and_is_never_steep() {
        let at = |gain: f32, hz: f32| {
            eq_analog_db(&band(Shape::HighShelf, 20_000.0, gain), 384_000.0, hz)
        };
        let half = |gain: f32| {
            (0..200)
                .map(|k| 100.0 * 2f32.powf(k as f32 / 20.0))
                .find(|hz| at(gain, *hz) > 0.5 * gain)
                .unwrap()
        };
        println!("EQ lifting: half way at {} and {}", half(3.0), half(18.0));
        assert!(half(18.0) < 0.5 * half(3.0));
        for k in 0..60 {
            let hz = 100.0 * 2f32.powf(k as f32 / 8.0);
            assert!(at(30.0, 2.0 * hz) - at(30.0, hz) < 6.03);
        }
    }

    #[test]
    fn a_low_shelf_is_none_of_the_one_that_only_lifts() {
        let plain = EqBand {
            on: true,
            shape: Shape::LowShelf,
            gain_db: 6.0,
            ..EqBand::default()
        };
        assert_eq!(plain.curved(EqCurve::Lifting, 0.71), plain);
        assert!(!EqCurve::Lifting.has(Shape::LowShelf));
    }

    #[test]
    fn a_lifting_band_is_a_filter_near_what_it_was_asked_to_be() {
        for rate in [44_100.0f32, 48_000.0, 96_000.0] {
            let mut worst = [0.0f32; 2];
            for shape in [Shape::Bell, Shape::HighShelf] {
                for hz in [20.0, 60.0, 300.0, 1000.0, 4000.0, 12_000.0, 20_000.0] {
                    for gain in [-30.0, -12.0, -3.0, 0.5, 6.0, 16.0, 30.0] {
                        let band = band(shape, hz, gain);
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
            println!("EQ {rate} lifting {worst:.2?}");
            assert!(worst[0] < 0.2 && worst[1] < 0.45, "{rate}: {worst:?}");
        }
    }
}
