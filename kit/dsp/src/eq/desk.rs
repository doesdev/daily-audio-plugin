//! A later console's bells and shelves (`docs/eq.md`, "Old units'
//! curves"). It has one gain knob, from what goes in to what comes out, and
//! what its slider picks up goes through the band's filter and back to the
//! amplifier the two meet at. A switch puts a load on that slider, and that
//! is all there is between a bell that keeps its width and one that is
//! broad until it is turned a long way.

use super::EqBand;
use super::EqCurve;
use super::Shape;

/// Top and bottom, each so much without s, with it and with its square.
type Plain = [[f64; 3]; 2];

// How many times over the sound itself what comes through the filter is,
// with a knob all the way round: the bells' 21.4 dB and the shelves' 20.1.
const BELL_KNOB: f64 = 10.8;
const SHELF_KNOB: f64 = 9.1;
// The knob against what its slider is loaded by.
const LOADED: f64 = 11.9;
// The two turns of the shelf that dips before it rises, by the one of the
// shelf that does not.
const TURNS: (f64, f64) = (1.96, 0.103);

// What the slider sends to each side of the amplifier, over the sound
// itself: to the side that lifts and to the one that cuts, the knob where it
// gives `gain` times, one or over. Past what the knob has to give the filter
// gives more.
fn sends(gain: f64, knob: f64, loaded: f64) -> (f64, f64) {
    let over = gain - 1.0;
    let knob = knob.max(over);
    // How far it is from its end, the nearer of the two places that do.
    let (a, c) = (over * loaded, knob - over);
    let b = a + knob * (gain + 1.0);
    let left = (2.0 * c / (b + (b * b - 4.0 * a * c).sqrt())).clamp(0.0, 0.5);
    let held = 1.0 + loaded * left * (1.0 - left);
    (knob * (1.0 - left) / held, knob * left / held)
}

const fn loaded(curve: EqCurve) -> f64 {
    match curve {
        EqCurve::Steady => LOADED,
        _ => 0.0,
    }
}

/// How narrow a bell is as an ordinary bell's Q, `q` being its own filter's:
/// what the bell is as narrow as with the knob all the way round.
pub(super) fn narrow(curve: EqCurve, q: f64, gain_db: f64) -> f64 {
    let gain = 10f64.powf(gain_db.abs() / 20.0);
    let (up, down) = sends(gain, BELL_KNOB, loaded(curve));
    q / ((1.0 + up) * (1.0 + down)).sqrt()
}

/// A shelf that lifts `gain` times, or takes that off the other way up. The
/// knob is taken to be loaded for both kinds, since what the shelves' own
/// switch is seen to change is the filter.
pub(super) fn shelf(band: &EqBand, gain: f64) -> Plain {
    let (up, down) = sends(gain, SHELF_KNOB, LOADED);
    let low = band.shape == Shape::LowShelf;
    let side = |sent: f64| match (band.curve(), low) {
        (EqCurve::Broad, false) => {
            let (quick, slow) = TURNS;
            [quick * slow, quick + slow, 1.0 + sent]
        }
        (EqCurve::Broad, true) => {
            let (quick, slow) = (1.0 / TURNS.0, 1.0 / TURNS.1);
            [(1.0 + sent) * quick * slow, quick + slow, 1.0]
        }
        (_, false) => [1.0, 1.0 + sent, 0.0],
        (_, true) => [1.0 + sent, 1.0, 0.0],
    };
    [side(up), side(down)]
}

#[cfg(test)]
mod tests {
    use super::super::old::tests::{C, Net, WIRE, db, part, times};
    use super::super::{EQ_Q_FLAT, Eq, EqDynamic, Place, eq_analog_db, eq_band_db};
    use super::*;

    fn band(shape: Shape, curve: EqCurve, hz: f32, gain_db: f32, q: f32) -> EqBand {
        EqBand {
            on: true,
            shape,
            hz,
            gain_db,
            q,
            ..EqBand::default()
        }
        .curved(curve, q)
    }

    // What each filter lets by at `x` times its pitch.
    fn lets(shape: Shape, curve: EqCurve, q: f64, x: f64) -> C {
        let first = |low: bool, at: f64| match low {
            true => part((1.0, 0.0), (1.0, x * at)),
            false => part((0.0, x / at), (1.0, x / at)),
        };
        let low = shape == Shape::LowShelf;
        match (shape, curve) {
            (Shape::Bell, _) => part((0.0, x / q), (1.0 - x * x, x / q)),
            (_, EqCurve::Broad) => times(first(low, 1.96), first(low, 0.103)),
            _ => first(low, 1.0),
        }
    }

    // The whole of a band, solved as it stands: 10k of knob from what goes
    // in to what comes out, its slider loaded, a filter that takes nothing
    // from the slider, and what it sends through its own resistor to where
    // 10k from each end meet, which the amplifier holds at nought.
    fn board(knob: f64, sends: f64, loaded: f64, filter: C) -> f64 {
        let from = [0, 1].map(|end| {
            let mut net = Net::new(3);
            for at in 0..2 {
                net.fed_if(at, WIRE, at == end);
            }
            net.ohms(0, 2, 10.0 * (1.0 - knob));
            net.ohms(2, 1, 10.0 * knob);
            net.ground(2, (loaded / 10.0, 0.0));
            let came = times(net.solve()[2], filter);
            (0.1 + came.0 * sends / 10.0, came.1 * sends / 10.0)
        });
        db(from[0]) - db(from[1])
    }

    const CURVES: [EqCurve; 2] = [EqCurve::Steady, EqCurve::Broad];
    const X: [f64; 9] = [0.02, 0.1, 0.3, 0.7, 1.0, 1.6, 4.0, 12.0, 60.0];

    #[test]
    fn a_later_consoles_bands_are_what_the_whole_circuit_does() {
        for curve in CURVES {
            for shape in [Shape::Bell, Shape::LowShelf, Shape::HighShelf] {
                for knob in [1.0, 0.95, 0.8, 0.6, 0.5, 0.3, 0.1, 0.0] {
                    let bell = shape == Shape::Bell;
                    let sends = if bell { 10.8 } else { 9.1 };
                    let loaded = match (bell, curve) {
                        (true, EqCurve::Broad) => 0.0,
                        _ => 11.9,
                    };
                    let whole = |x: f64| board(knob, sends, loaded, lets(shape, curve, 1.4, x));
                    // All it does: at a bell's pitch, and at a shelf's far end.
                    let far = match shape {
                        Shape::Bell => 1.0,
                        Shape::LowShelf => 1e-7,
                        _ => 1e7,
                    };
                    let ours = band(shape, curve, 1000.0, whole(far) as f32, 1.4);
                    for x in X {
                        let is = eq_analog_db(&ours, 192_000.0, 1000.0 * x as f32) as f64;
                        assert!(
                            (is - whole(x)).abs() < 0.001,
                            "{curve:?} {shape:?} {knob} at {x}: {is}, not {}",
                            whole(x)
                        );
                    }
                }
            }
        }
    }

    // Read off the maker's own chart of the two, which is drawn as lines and
    // so read to a hundredth: less what each reads far from its band.
    type Read = (EqCurve, f32, &'static [(f32, f32)]);
    const BELLS: [Read; 10] = [
        (
            EqCurve::Steady,
            21.4,
            &[
                (150.0, 3.6),
                (300.0, 9.2),
                (450.0, 14.9),
                (640.0, 21.1),
                (900.0, 15.7),
                (1500.0, 8.3),
                (3000.0, 3.2),
            ],
        ),
        (
            EqCurve::Steady,
            13.9,
            &[
                (150.0, 1.5),
                (300.0, 5.2),
                (450.0, 9.9),
                (640.0, 13.8),
                (900.0, 10.1),
                (1500.0, 4.5),
                (3000.0, 1.2),
            ],
        ),
        (
            EqCurve::Steady,
            7.3,
            &[
                (150.0, 0.5),
                (300.0, 2.3),
                (450.0, 4.9),
                (640.0, 7.2),
                (900.0, 5.2),
                (1500.0, 1.8),
                (3000.0, 0.4),
            ],
        ),
        (
            EqCurve::Steady,
            -6.2,
            &[
                (150.0, -0.4),
                (300.0, -1.9),
                (450.0, -4.2),
                (640.0, -6.1),
                (900.0, -4.2),
                (1500.0, -1.4),
                (3000.0, -0.3),
            ],
        ),
        (
            EqCurve::Steady,
            -15.6,
            &[
                (150.0, -1.9),
                (300.0, -6.1),
                (450.0, -11.0),
                (640.0, -15.6),
                (900.0, -11.4),
                (1500.0, -5.1),
                (3000.0, -1.6),
            ],
        ),
        (
            EqCurve::Broad,
            14.1,
            &[
                (150.0, 3.0),
                (300.0, 7.9),
                (450.0, 11.9),
                (640.0, 14.0),
                (900.0, 11.9),
                (1500.0, 6.8),
                (3000.0, 2.7),
            ],
        ),
        (
            EqCurve::Broad,
            7.2,
            &[
                (150.0, 1.8),
                (300.0, 4.8),
                (450.0, 6.6),
                (640.0, 7.2),
                (900.0, 6.5),
                (1500.0, 4.1),
                (3000.0, 1.6),
            ],
        ),
        (
            EqCurve::Broad,
            -6.2,
            &[
                (150.0, -1.7),
                (300.0, -4.2),
                (450.0, -5.8),
                (640.0, -6.2),
                (900.0, -5.6),
                (1500.0, -3.6),
                (3000.0, -1.2),
            ],
        ),
        (
            EqCurve::Broad,
            -15.6,
            &[
                (150.0, -3.2),
                (300.0, -8.4),
                (450.0, -12.8),
                (640.0, -15.6),
                (900.0, -12.8),
                (1500.0, -7.2),
                (3000.0, -2.7),
            ],
        ),
        (
            EqCurve::Broad,
            -21.4,
            &[
                (150.0, -3.7),
                (300.0, -9.3),
                (450.0, -15.0),
                (640.0, -21.2),
                (900.0, -15.7),
                (1500.0, -8.3),
                (3000.0, -3.2),
            ],
        ),
    ];
    // Its high shelf all the way up and down, at two places of its pitch.
    const SHELVES: [Read; 8] = [
        (
            EqCurve::Steady,
            20.1,
            &[
                (100.0, 2.2),
                (200.0, 5.6),
                (400.0, 10.3),
                (800.0, 14.9),
                (1500.0, 17.9),
                (3000.0, 19.5),
                (8000.0, 20.1),
            ],
        ),
        (
            EqCurve::Steady,
            -20.0,
            &[
                (100.0, -2.3),
                (200.0, -5.6),
                (400.0, -10.2),
                (800.0, -14.7),
                (1500.0, -17.7),
                (3000.0, -19.2),
                (8000.0, -19.8),
            ],
        ),
        (
            EqCurve::Broad,
            20.2,
            &[
                (100.0, -1.6),
                (200.0, -0.9),
                (400.0, 4.3),
                (800.0, 10.0),
                (1500.0, 14.5),
                (3000.0, 18.0),
                (8000.0, 19.9),
            ],
        ),
        (
            EqCurve::Broad,
            -19.9,
            &[
                (100.0, 1.5),
                (200.0, 0.9),
                (400.0, -4.2),
                (800.0, -10.0),
                (1500.0, -14.4),
                (3000.0, -17.7),
                (8000.0, -19.5),
            ],
        ),
        (
            EqCurve::Steady,
            20.6,
            &[
                (500.0, 0.8),
                (1000.0, 2.4),
                (2000.0, 5.9),
                (4000.0, 10.6),
                (8000.0, 15.5),
                (14000.0, 18.2),
                (19000.0, 19.3),
            ],
        ),
        (
            EqCurve::Steady,
            -19.7,
            &[
                (500.0, -0.8),
                (1000.0, -2.3),
                (2000.0, -5.9),
                (4000.0, -10.6),
                (8000.0, -15.0),
                (14000.0, -17.5),
                (19000.0, -18.4),
            ],
        ),
        (
            EqCurve::Broad,
            21.0,
            &[
                (500.0, -0.7),
                (1000.0, -1.6),
                (2000.0, -0.8),
                (4000.0, 4.7),
                (8000.0, 10.6),
                (14000.0, 14.9),
                (19000.0, 16.9),
            ],
        ),
        (
            EqCurve::Broad,
            -19.4,
            &[
                (500.0, 0.6),
                (1000.0, 1.6),
                (2000.0, 0.7),
                (4000.0, -4.6),
                (8000.0, -10.2),
                (14000.0, -14.1),
                (19000.0, -15.9),
            ],
        ),
    ];

    fn furthest(band: &EqBand, seen: &[(f32, f32)]) -> f32 {
        seen.iter().fold(0.0, |far, (hz, was)| {
            far.max((eq_analog_db(band, 192_000.0, *hz) - was).abs())
        })
    }

    #[test]
    fn a_later_consoles_bells_are_the_makers_own_chart() {
        // One width of the filter for all ten, and one pitch.
        for (curve, gain, seen) in BELLS {
            let far = furthest(&band(Shape::Bell, curve, 640.0, gain, 2.55), seen);
            println!("EQ {curve:?} bell {gain}: {far:.2} dB from the chart");
            assert!(far < 0.4, "{curve:?} at {gain}: {far}");
        }
    }

    #[test]
    fn a_later_consoles_shelves_are_the_makers_own_chart() {
        for (k, (curve, gain, seen)) in SHELVES.into_iter().enumerate() {
            // The same two places of the dial for both kinds.
            let hz = if k < 4 { 1235.0 } else { 12_000.0 };
            let far = furthest(&band(Shape::HighShelf, curve, hz, gain, 0.7), seen);
            println!("EQ {curve:?} shelf {gain} at {hz}: {far:.2} dB from the chart");
            assert!(far < 0.7, "{curve:?} at {gain}: {far}");
        }
    }

    // How many octaves apart it is half its gain.
    fn wide(curve: EqCurve, gain: f32) -> f32 {
        let bell = band(Shape::Bell, curve, 1000.0, gain, 2.5);
        let (mut under, mut over) = (1.0f32, 64.0f32);
        for _ in 0..40 {
            let x = (under * over).sqrt();
            match eq_analog_db(&bell, 192_000.0, 1000.0 * x).abs() > 0.5 * gain.abs() {
                true => under = x,
                false => over = x,
            }
        }
        2.0 * under.log2()
    }

    #[test]
    fn one_kind_of_bell_keeps_its_width_and_the_other_does_not() {
        for (gain, steady, broad) in [
            (3.0, 1.34, 3.04),
            (6.0, 1.42, 2.94),
            (12.0, 1.63, 2.59),
            (21.0, 1.85, 1.89),
            (-6.0, 1.42, 2.94),
        ] {
            let is = CURVES.map(|curve| wide(curve, gain));
            println!("EQ {gain}: {is:.2?} octaves");
            assert!((is[0] - steady).abs() < 0.03, "{gain}: {is:?}");
            assert!((is[1] - broad).abs() < 0.03, "{gain}: {is:?}");
        }
    }

    #[test]
    fn a_later_consoles_shelves_are_each_others_other_way_up() {
        for curve in CURVES {
            for gain in [-24.0, -9.0, -1.0, 4.0, 15.0] {
                let low = band(Shape::LowShelf, curve, 1000.0, gain, 0.7);
                let high = band(Shape::HighShelf, curve, 1000.0, gain, 0.7);
                for x in [0.03f32, 0.4, 1.0, 5.0, 30.0] {
                    let a = eq_analog_db(&low, 192_000.0, 1000.0 / x);
                    let b = eq_analog_db(&high, 192_000.0, 1000.0 * x);
                    assert!((a - b).abs() < 0.001, "{curve:?} {gain} {x}: {a}, {b}");
                }
            }
        }
        // Three dB short of all it does at its pitch, all the way round, and
        // the other kind dips before it rises.
        let at = |curve, gain, hz| {
            let high = band(Shape::HighShelf, curve, 1000.0, gain, 0.7);
            eq_analog_db(&high, 192_000.0, hz)
        };
        assert!((at(EqCurve::Steady, 20.0, 1000.0) - 17.0).abs() < 0.1);
        let dip = |gain: f32| {
            (0..60)
                .map(|k| at(EqCurve::Broad, gain, 10.0 * 2f32.powf(k as f32 / 10.0)))
                .fold(0.0, f32::min)
        };
        println!("EQ dips {:.2} {:.2} {:.2}", dip(3.0), dip(9.0), dip(20.0));
        assert!((dip(20.0) + 1.8).abs() < 0.15, "{}", dip(20.0));
    }

    #[test]
    fn a_later_consoles_bands_are_filters_near_what_they_were_asked_to_be() {
        for rate in [44_100.0f32, 48_000.0, 96_000.0] {
            let mut worst = [0.0f32; 2];
            for curve in CURVES {
                for shape in [Shape::Bell, Shape::LowShelf, Shape::HighShelf] {
                    for hz in [20.0, 60.0, 300.0, 1000.0, 4000.0, 12_000.0] {
                        for gain in [-30.0, -12.0, -3.0, 0.5, 6.0, 16.0, 30.0] {
                            for q in [0.1, 0.7, 2.5, 12.0] {
                                let band = band(shape, curve, hz, gain, q);
                                let mut eq = Eq::new(rate);
                                eq.set(0, &band);
                                eq.settle();
                                for at in 0..59 {
                                    let at = 20.0 * 2f32.powf(at as f32 / 6.0);
                                    let off = eq.response(at, Place::Left).0
                                        - eq_analog_db(&band, rate, at);
                                    assert!(off.is_finite());
                                    let most = &mut worst[(hz > 1000.0) as usize];
                                    *most = most.max(off.abs());
                                }
                            }
                        }
                    }
                }
            }
            println!("EQ {rate} a later console's {worst:.2?}");
            assert!(worst[0] < 0.2 && worst[1] < 0.45, "{rate}: {worst:?}");
        }
    }

    #[test]
    fn a_later_consoles_bands_play_alike_in_every_phase_and_follow() {
        const RATE: f32 = 48_000.0;
        let level = |eq: &mut Eq, hz: f32| {
            let (mut came, mut went) = (0.0f64, 0.0f64);
            for k in 0..72_000 {
                let turn = 2.0 * std::f64::consts::PI * hz as f64 * k as f64 / RATE as f64;
                let x = 0.5 * turn.sin();
                let y = eq.next(x as f32, x as f32).0 as f64;
                if k >= 36_000 {
                    (came, went) = (came + x * x, went + y * y);
                }
            }
            10.0 * (went / came).log10() as f32
        };
        for curve in CURVES {
            for shape in [Shape::Bell, Shape::LowShelf, Shape::HighShelf] {
                let set = band(shape, curve, 900.0, 8.0, 2.0);
                for mut eq in [Eq::new(RATE), Eq::analog(RATE), Eq::linear(RATE, 170)] {
                    eq.set(0, &set);
                    eq.settle();
                    eq.reset();
                    for hz in [300.0, 900.0, 2500.0] {
                        let (is, was) = (level(&mut eq, hz), eq_analog_db(&set, RATE, hz));
                        assert!((is - was).abs() < 0.1, "{set:?} {hz}: {is}, was {was}");
                    }
                }
                // As loud as it gets, it is the band set to where it moved to.
                let mut eq = Eq::new(RATE);
                eq.set(
                    0,
                    &EqBand {
                        dynamic: Some(EqDynamic {
                            threshold_db: -40.0,
                            range_db: -12.0,
                            reach_db: 3.0,
                            ..EqDynamic::default()
                        }),
                        ..set
                    },
                );
                eq.settle();
                let hz = match shape {
                    Shape::LowShelf => 700.0,
                    Shape::HighShelf => 1200.0,
                    _ => 900.0,
                };
                let moved = EqBand {
                    gain_db: -4.0,
                    ..set
                };
                let (is, was) = (level(&mut eq, hz), eq_analog_db(&moved, RATE, hz));
                assert!((is - was).abs() < 0.15, "{set:?} follows: {is}, was {was}");
            }
        }
    }

    #[test]
    fn a_later_console_has_bells_and_shelves_and_nothing_else() {
        for curve in CURVES {
            for shape in [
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
                assert_eq!(plain.curved(curve, 2.0), plain);
            }
            let bell = band(Shape::Bell, curve, 1e3, 6.0, 3.0);
            assert_eq!((bell.q, bell.place), (3.0, Place::Stereo), "as it was set");
            let none = band(Shape::Bell, curve, 1e3, 0.0, EQ_Q_FLAT);
            assert_eq!(eq_band_db(&none, 48e3, 1e3), 0.0);
        }
    }
}
