//! A console channel of 1972, the one after the first console's: two
//! shelves, each with a switch that makes a peak of it, bells with a switch
//! for how wide they are, and a cut at each end (`docs/eq.md`, "Old units'
//! curves"). Every part is off the maker's own drawings and parts list, and
//! what is here is those drawings solved.
//!
//! Each band is one amplifier that holds a point at nought. What goes in and
//! what comes out both reach that point through a resistor, and a knob
//! between the two says which of them reaches it through the band's own
//! parts as well.

use super::old::{Powers, Ratio, UNTURNED, between_places, knob, of, sum, times};
use super::{
    Coefs, EQ_SHELF_Q, EqBand, LOW, LOW_CUT_MEND, Shape, first, high_cut, low_cut, low_cut_6, plain,
};
use std::f64::consts::PI;

// The shelves' board, in thousands of ohms: what goes in and what comes out
// each reach the held point through the first, and the band's own parts
// through the second, with the knob between those.
const LEVEL: f64 = 15.0;
const ENDS: f64 = 0.62;
const KNOB: f64 = 10.0;
// Each place of the two switches, in nanofarads: what it says, the capacitor
// at each end of the knob, and the one its peak has: between the two ends
// for a treble one, and before the slider for a bass one. A place adds to
// what the one before it has, and these are what each comes to.
const HIGHS: [(f64, f64, f64); 5] = [
    (3300.0, 72.0, 7.18),
    (4700.0, 50.0, 4.98),
    (6800.0, 35.0, 3.48),
    (10_000.0, 25.0, 2.48),
    (15_000.0, 15.0, 1.8),
];
const LOWS: [(f64, f64, f64); 5] = [
    (33.0, 775.0, 3200.0),
    (56.0, 445.0, 1700.0),
    (100.0, 225.0, 1020.0),
    (180.0, 125.0, 550.0),
    (330.0, 68.0, 330.0),
];

// How far round a thousand ohms turns those two at `hz`: as at each place,
// evenly between them, and past them as at the last.
fn turns(places: &[(f64, f64, f64); 5], hz: f64) -> (f64, f64) {
    let at = |of: fn(&(f64, f64, f64)) -> f64| {
        let come = places.iter().map(|p| (p.0, p.0 * of(p)));
        2.0 * PI * 1e-6 * between_places(come, hz)
    };
    (at(|p| p.1), at(|p| p.2))
}

// What the nearer end of the knob has in its way for a shelf that gives
// `gain` times, and the further, both with what is before the knob, which is
// said last. Past what that leaves the knob to give, it is less.
fn turned(gain: f64) -> (f64, f64, f64) {
    let over = (gain - 1.0).max(1e-9);
    let all = KNOB + 2.0 * ENDS;
    let b = all * over + LEVEL * (gain + 1.0);
    let c = all * LEVEL;
    let near = 2.0 * c / (b + (b * b - 4.0 * over * c).max(0.0).sqrt());
    if near >= ENDS {
        return (near, all - near, ENDS);
    }
    let half = 0.5 * (KNOB + LEVEL);
    let ends = (half * half + KNOB * LEVEL / over).sqrt() - half;
    (ends, KNOB + ends, ends)
}

// How much of a peak a shelf's width makes of it: none where that starts and
// all the switch does where it ends. A little of it does most of the work,
// so it goes by its square.
fn peaks(q: f32) -> f64 {
    ((q as f64 - UNTURNED) / (EQ_SHELF_Q.1 as f64 - UNTURNED))
        .clamp(0.0, 1.0)
        .powi(2)
}

/// A shelf that lifts `gain` times at its far end, or takes that off the
/// other way up. Its width is how much its switch puts in: with all of it
/// the shelf comes back to nothing past its top.
pub(super) fn shelf(band: &EqBand, gain: f64) -> Ratio {
    let (near, far, ends) = turned(gain);
    let peak = peaks(band.q);
    match band.shape {
        Shape::LowShelf => low_shelf((near, far, ends), turns(&LOWS, band.hz as f64), peak),
        _ => high_shelf((near, far, ends), turns(&HIGHS, band.hz as f64), peak),
    }
}

// Each end is `ENDS`, a capacitor and what is left of the knob in a row, and
// `peak` of one more joins the two before theirs.
fn high_shelf((near, far, ends): (f64, f64, f64), (turns, more): (f64, f64), peak: f64) -> Ratio {
    let across = peak * more / turns;
    let row = |k: f64| of(1.0, k * turns);
    let (one, other) = (row(near), row(far));
    let (knob_one, knob_other) = (row(near - ends), row(far - ends));
    let shared = sum([
        (1.0, times(&one, &other)),
        (
            across * ends,
            times(
                &of(0.0, turns),
                &sum([
                    (1.0, times(&one, &knob_other)),
                    (1.0, times(&other, &knob_one)),
                ]),
            ),
        ),
    ]);
    let crosses = times(
        &times(&of(0.0, turns), &of(0.0, turns)),
        &sum([(1.0, knob_one), (1.0, knob_other)]),
    );
    let side = |own: &Powers| {
        sum([
            (1.0 / LEVEL, shared),
            (1.0, times(&of(0.0, turns), own)),
            (across * ends, crosses),
        ])
    };
    [side(&other), side(&one)]
}

// Each end is `ENDS` and what is left of the knob with a capacitor across
// it, and the slider they meet at reaches the held point through one more, of
// which there is `peak`.
fn low_shelf((near, far, ends): (f64, f64, f64), (turns, more): (f64, f64), peak: f64) -> Ratio {
    // What it lets by is the first of these over the second.
    let end = |all: f64| {
        let knob = all - ends;
        (of(1.0, knob * turns), of(all, ends * knob * turns))
    };
    let ((lets, holds), (lets_other, holds_other)) = (end(near), end(far));
    let own = [times(&lets, &holds_other), times(&lets_other, &holds)];
    let both = times(&holds, &holds_other);
    // Without it the slider is on the held point.
    if peak <= 0.0 {
        return own.map(|own| sum([(1.0 / LEVEL, both), (1.0, own)]));
    }
    let slider = of(0.0, more);
    let through = sum([(1.0, times(&slider, &both)), (peak, own[0]), (peak, own[1])]);
    own.map(|own| sum([(1.0 / LEVEL, through), (1.0, times(&slider, &own))]))
}

// The bells' board: what each side reaches the held point through, and what
// is in a row with the coil at each place of the switch, narrow and broad.
const BELL_LEVEL: f64 = 30.0;
const STILL: (f64, f64) = (4.3, 10.5);
// What the coil holds back at its own pitch: the mean of the twenty places
// of both switches, each by its capacitor, which are 7.1 to 12.9.
const RINGS: f64 = 9.54;

/// How narrow a bell is as an ordinary bell's Q, `q` being what it is with
/// its knob all the way round. That is the switch, and all between its two
/// places: more in a row with the coil, which leaves the knob less to give.
/// Past either end it is another coil.
pub(super) fn narrow(q: f64, gain_db: f64) -> f64 {
    let over = (10f64.powf(gain_db.abs() / 20.0) - 1.0).max(1e-9);
    let half = 0.5 * BELL_LEVEL;
    let still = ((half * half + (RINGS / q).powi(2)).sqrt() - half).clamp(STILL.0, STILL.1);
    let rings = q * (still * (still + BELL_LEVEL)).sqrt();
    // Past what that leaves the knob to give, it is less.
    let still = still.min(BELL_LEVEL / over);
    let turned = knob(
        KNOB * over,
        KNOB * over + BELL_LEVEL * (over + 2.0),
        BELL_LEVEL - over * still,
    );
    let held = still + KNOB * turned * (1.0 - turned);
    rings / ((held + BELL_LEVEL * turned) * (held + BELL_LEVEL * (1.0 - turned))).sqrt()
}

// Each place of its cuts: what the switch says, and the resistor of each of
// the three it has there, each with what the board has in a row with it: the
// two of a pair round a follower, the one from its output first, and the
// pole's after it.
type Way = (f64, [f64; 3]);
const LOW_WAYS: [Way; 5] = [
    (27.0, [27.6, 76.7, 43.7]),
    (47.0, [15.6, 43.7, 25.7]),
    (82.0, [8.8, 25.7, 14.7]),
    (150.0, [4.9, 13.7, 7.9]),
    (270.0, [2.7, 7.5, 4.3]),
];
const HIGH_WAYS: [Way; 5] = [
    (3900.0, [5.79, 8.67, 7.94]),
    (5600.0, [3.99, 5.97, 5.54]),
    (8200.0, [2.69, 3.97, 3.74]),
    (12_000.0, [1.87, 2.77, 2.54]),
    (18_000.0, [1.25, 1.67, 1.72]),
];
// The capacitors, in nanofarads: the low one's three are alike, and the high
// one's are the pair's from its output, and the pair's to earth and the
// pole's.
const LOW_CAP: f64 = 150.0;
// The resistor to earth at each follower's input. It is across two of the
// low one's, and moves its lowest place by 3 in a hundred.
const FOLLOWER: f64 = 1000.0;
const HIGH_CAPS: (f64, f64) = (10.0, 3.3);

// A cut as a pair with a Q and a pole, each so many times the pitch it is
// set to. Between two places it is evenly between their resistors.
struct Cut {
    ring: f64,
    q: f64,
    pole: f64,
}

impl Cut {
    fn of(band: &EqBand) -> Self {
        let low = band.shape == Shape::LowCut;
        let ways = if low { &LOW_WAYS } else { &HIGH_WAYS };
        let [one, two, last] = [0, 1, 2].map(|k| {
            let come = ways.iter().map(|(hz, way)| {
                let taken = if low && k > 0 { way[k] / FOLLOWER } else { 0.0 };
                (*hz, hz * way[k] / (1.0 + taken))
            });
            2.0 * PI * 1e-6 * between_places(come, band.hz as f64)
        });
        let both = (one * two).sqrt();
        if low {
            return Self {
                ring: 1.0 / (LOW_CAP * both),
                q: 0.5 * (two / one).sqrt(),
                pole: 1.0 / (LOW_CAP * last),
            };
        }
        let (back, earth) = HIGH_CAPS;
        Self {
            ring: 1.0 / (both * (back * earth).sqrt()),
            q: both * (back / earth).sqrt() / (one + two),
            pole: 1.0 / (last * earth),
        }
    }
}

/// A cut, all it lets by being one.
pub(super) fn cut(band: &EqBand) -> Ratio {
    let low = band.shape == Shape::LowCut;
    let Cut { ring, q, pole } = Cut::of(band);
    let mut pair = of(1.0, 1.0 / (q * ring));
    pair[2] = 1.0 / (ring * ring);
    let under = times(&pair, &of(1.0, 1.0 / pole));
    let mut top = of(0.0, 0.0);
    match low {
        true => top[3] = under[3],
        false => top[0] = 1.0,
    }
    [top, under]
}

/// The two sections a cut is, its pitch at `w` radians a sample.
pub(super) fn cut_sections(band: &EqBand, w: f64) -> [Coefs; 2] {
    let low = band.shape == Shape::LowCut;
    let Cut { ring, q, pole } = Cut::of(band);
    // Nearer the top than that, `high_cut` has no room for its third pitch.
    let (at, far) = ((w * ring).min(0.9 * PI), w * pole);
    let pair = match (at < LOW, low) {
        (true, true) => plain(at, q, [1.0, -1.0 / q, -1.0]),
        (true, false) => plain(at, q, [0.0, 0.0, 1.0]),
        (false, true) => low_cut(at, q, at >= LOW_CUT_MEND).svf(),
        (false, false) => high_cut(at, q).svf(),
    };
    let single = match low {
        true => low_cut_6(far),
        // Right at its corner, or near the top where that is past it.
        false => {
            let mid = far.min(0.7 * PI);
            first(mid, |x| 1.0 / (1.0 + (x * mid / far).powi(2)))
        }
    };
    [pair, single.svf()]
}

#[cfg(test)]
mod tests {
    use super::super::old::tests::{C, Net, WIRE, db, part, times};
    use super::super::{EQ_Q_FLAT, Eq, EqCurve, Place, eq_analog_db};
    use super::*;

    fn band(shape: Shape, hz: f64, gain_db: f64, q: f32) -> EqBand {
        EqBand {
            on: true,
            shape,
            hz: hz as f32,
            gain_db: gain_db as f32,
            q,
            ..EqBand::default()
        }
        .curved(EqCurve::Channel, q)
    }

    // What a capacitor of so many nanofarads lets by, against a thousand
    // ohms.
    fn cap(hz: f64, nano: f64) -> C {
        (0.0, 2.0 * PI * hz * nano * 1e-6)
    }

    const X: usize = 0;
    const OUT: usize = 1;
    const HELD: usize = 2;

    // What comes out of a band for what goes in: what each of the two sends
    // into the point the amplifier holds, the one against the other.
    fn held(points: usize, parts: impl Fn(&mut Net)) -> f64 {
        let sent = [X, OUT].map(|from| {
            let mut net = Net::new(points);
            net.fed_if(X, WIRE, from == X);
            net.fed_if(OUT, WIRE, from == OUT);
            net.ground(HELD, (1.0 / WIRE, 0.0));
            parts(&mut net);
            db(net.solve()[HELD])
        });
        sent[0] - sent[1]
    }

    // The treble board: `knob` of its 10k on the side that goes in.
    fn treble(hz: f64, (each, across): (f64, f64), peak: bool, knob: f64) -> f64 {
        held(7, |net| {
            for (end, at) in [(X, 3), (OUT, 4)] {
                net.ohms(end, HELD, 15.0);
                net.ohms(end, at, 0.62);
                net.lets(at, at + 2, cap(hz, each));
            }
            net.ohms(5, HELD, 10.0 * knob);
            net.ohms(6, HELD, 10.0 * (1.0 - knob));
            if peak {
                net.lets(3, 4, cap(hz, across));
            }
        })
    }

    // And the bass one, whose slider is on the held point, or has a
    // capacitor before it.
    fn bass(hz: f64, (each, slider): (f64, f64), peak: bool, knob: f64) -> f64 {
        held(6, |net| {
            for (end, at, turned) in [(X, 3, knob), (OUT, 4, 1.0 - knob)] {
                net.ohms(end, HELD, 15.0);
                net.ohms(end, at, 0.62);
                net.ohms(at, 5, 10.0 * turned);
                net.lets(at, 5, cap(hz, each));
            }
            match peak {
                true => net.lets(5, HELD, cap(hz, slider)),
                false => net.ohms(5, HELD, WIRE),
            }
        })
    }

    // Each place of the two switches as the parts list has it, one after
    // another in the order a turn puts them in: what it says, the capacitor
    // it adds at each end of the knob, and the one it adds to the peak's.
    const TREBLE: [(f64, f64, f64); 5] = [
        (15_000.0, 15.0, 1.8),
        (10_000.0, 10.0, 0.68),
        (6800.0, 10.0, 1.0),
        (4700.0, 15.0, 1.5),
        (3300.0, 22.0, 2.2),
    ];
    const BASS: [(f64, f64, f64); 5] = [
        (330.0, 68.0, 330.0),
        (180.0, 47.0 + 10.0, 220.0),
        (100.0, 100.0, 470.0),
        (56.0, 220.0, 680.0),
        (33.0, 330.0, 1500.0),
    ];
    const KNOBS: [f64; 7] = [0.0, 0.05, 0.2, 0.45, 0.6, 0.9, 1.0];

    // What a knob is worth as a gain: what the shelf comes to at its far
    // end.
    fn worth(knob: f64) -> f64 {
        treble(1e9, (50.0, 0.0), false, knob)
    }

    type Solved = fn(f64, (f64, f64), bool, f64) -> f64;

    #[test]
    fn the_second_consoles_shelves_and_peaks_are_its_drawing_solved() {
        let all: [(&str, Shape, Solved, _); 2] = [
            ("high", Shape::HighShelf, treble, TREBLE),
            ("low", Shape::LowShelf, bass, BASS),
        ];
        for (says, shape, board, places) in all {
            let (mut each, mut more) = (0.0, 0.0);
            for (hz, adds, adds_more) in places {
                (each, more) = (each + adds, more + adds_more);
                for peak in [false, true] {
                    let mut far = 0.0f64;
                    for knob in KNOBS {
                        let q = if peak { EQ_SHELF_Q.1 } else { EQ_Q_FLAT };
                        let ours = band(shape, hz, worth(knob), q);
                        for k in 0..60 {
                            let at = 10.0 * 2f64.powf(k as f64 / 5.0);
                            let want = board(at, (each, more), peak, knob);
                            let got = eq_analog_db(&ours, 192_000.0, at as f32) as f64;
                            far = far.max((got - want).abs());
                        }
                    }
                    println!("EQ second console {says} {hz} peak {peak}: {far:.3}");
                    assert!(far < 0.02, "{says} {hz} {peak}: {far}");
                }
            }
        }
    }

    #[test]
    fn a_peak_comes_back_down_past_its_top_and_a_shelf_does_not() {
        let at = |shape, q, hz: f64| {
            let ours = band(shape, 1000.0, 12.0, q);
            eq_analog_db(&ours, 384_000.0, hz as f32)
        };
        for (shape, far) in [(Shape::HighShelf, 60_000.0), (Shape::LowShelf, 15.0)] {
            assert!(at(shape, EQ_Q_FLAT, far) > 11.5, "{shape:?}");
            assert!(at(shape, 2.0, far) < 2.0, "{shape:?}");
            // Some of it is some of that.
            let some = at(shape, 1.0, far);
            assert!((2.0..11.0).contains(&some), "{shape:?} {some}");
        }
        // Both go under nought on their way up, as the drawing does.
        for (shape, before) in [(Shape::HighShelf, 40.0), (Shape::LowShelf, 14_000.0)] {
            for q in [EQ_Q_FLAT, 2.0] {
                let is = at(shape, q, before);
                assert!((-1.0..-0.6).contains(&is), "{shape:?} {q}: {is}");
            }
        }
    }

    // A bell's board: a coil and a capacitor from the knob's slider, by how
    // much each holds back at the pitch, and `still` in a row with them.
    fn bell(x: f64, rings: f64, still: f64, knob: f64) -> f64 {
        held(4, |net| {
            net.ohms(X, HELD, 30.0);
            net.ohms(OUT, HELD, 30.0);
            net.ohms(X, 3, 10.0 * knob);
            net.ohms(OUT, 3, 10.0 * (1.0 - knob));
            net.lets(3, HELD, part((1.0, 0.0), (still, rings * (x - 1.0 / x))));
        })
    }

    #[test]
    fn the_second_consoles_bells_are_its_drawing_at_both_ends_of_the_switch() {
        for (says, still, q, most) in [("narrow", 4.3, 0.786, 18.0), ("broad", 10.5, 0.463, 11.7)] {
            // With the knob all the way round it has this and no more.
            let full = bell(1.0, 9.54, still, 0.0);
            assert!((full - most).abs() < 0.05, "{says}: {full}");
            let mut far = 0.0f64;
            for knob in [0.0, 0.03, 0.1, 0.25, 0.4, 0.7, 1.0] {
                let gain = bell(1.0, 9.54, still, knob);
                let ours = band(Shape::Bell, 1000.0, gain, q);
                for k in 0..40 {
                    let x = 0.03 * 2f64.powf(k as f64 / 4.0);
                    let got = eq_analog_db(&ours, 384_000.0, (1000.0 * x) as f32) as f64;
                    far = far.max((got - bell(x, 9.54, still, knob)).abs());
                }
            }
            println!("EQ second console bell {says}: {far:.3}");
            assert!(far < 0.02, "{says}: {far}");
        }
    }

    #[test]
    fn a_bell_of_the_second_console_is_broader_turned_part_of_the_way() {
        let q = |q: f32, gain: f64| band(Shape::Bell, 1000.0, gain, q).narrow();
        for (width, part, all) in [(0.786, 0.44, 0.786), (3.0, 1.68, 3.0)] {
            assert!(
                (q(width, 2.4) / part - 1.0).abs() < 0.02,
                "{}",
                q(width, 2.4)
            );
            assert!((q(width, 18.0) / all - 1.0).abs() < 0.01);
            assert_eq!(q(width, -9.0), q(width, 9.0));
        }
        // A broad one can lift 11.7 dB, and past that it is narrower than
        // it is set to.
        assert!((q(0.463, 11.7) / 0.463 - 1.0).abs() < 0.01);
        assert!((q(0.463, 18.0) / 0.786 - 1.0).abs() < 0.02);
        // And it never stops getting narrower as its Width goes up.
        let widths = [0.1f32, 0.3, 0.46, 0.5, 0.7, 0.8, 1.5, 6.0, 40.0];
        for gain in [0.5, 6.0, 12.0, 30.0] {
            assert!(
                widths
                    .windows(2)
                    .all(|w| q(w[1], gain) > q(w[0], gain) - 1e-9)
            );
        }
    }

    // What a follower with parts from its own output back to its input lets
    // by: the output is what comes to it from what goes in, over what is
    // left of one by what comes to it from itself.
    fn follows(points: usize, at: usize, parts: impl Fn(&mut Net)) -> C {
        let [from, back] = [X, OUT].map(|from| {
            let mut net = Net::new(points);
            net.fed_if(X, WIRE, from == X);
            net.fed_if(OUT, WIRE, from == OUT);
            parts(&mut net);
            net.solve()[at]
        });
        part(from, (1.0 - back.0, -back.1))
    }

    // Both of its cuts whole, every follower's own resistors and the
    // capacitors between them with them: the three resistors of each cut in
    // the way, in thousands of ohms.
    fn cuts(hz: f64, [a, b, c]: [f64; 3], [d, e, f]: [f64; 3]) -> f64 {
        let low = follows(5, 4, |net| {
            net.lets(X, 2, cap(hz, 150.0));
            net.ohms(2, OUT, 2.7 + b);
            net.lets(2, 3, cap(hz, 150.0));
            net.ground(3, (1.0 / (7.5 + a), 0.0));
            net.lets(3, 4, cap(hz, 150.0));
            net.ohms(4, OUT, 47.0);
            net.ground(4, (1e-3, 0.0));
        });
        let high = follows(4, 3, |net| {
            net.ohms(X, 2, 0.43 + d);
            net.lets(2, OUT, cap(hz, 10.0));
            net.ohms(2, 3, 0.47 + e);
            net.ground(3, cap(hz, 3.3));
        });
        let pole = follows(4, 3, |net| {
            net.lets(X, 2, cap(hz, 150.0));
            net.ground(2, (1.0 / (4.3 + c), 0.0));
            net.lets(2, 3, cap(hz, 150.0));
            net.ohms(3, OUT, 47.0);
            net.ground(3, (1e-3, 0.0));
        });
        let last = part((1.0, 0.0), (1.0, (0.62 + f) * cap(hz, 3.3).1));
        db(times(times(low, high), times(pole, last)))
    }

    // Each place of the two switches: what it says, and what its three
    // wafers leave in the way.
    const LOW_CUTS: [(f64, [f64; 3]); 5] = [
        (27.0, [69.2, 24.9, 39.4]),
        (47.0, [36.2, 12.9, 21.4]),
        (82.0, [18.2, 6.1, 10.4]),
        (150.0, [6.2, 2.2, 3.6]),
        (270.0, [0.0, 0.0, 0.0]),
    ];
    const HIGH_CUTS: [(f64, [f64; 3]); 5] = [
        (3900.0, [5.36, 8.2, 7.32]),
        (5600.0, [3.56, 5.5, 4.92]),
        (8200.0, [2.26, 3.5, 3.12]),
        (12_000.0, [1.44, 2.3, 1.92]),
        (18_000.0, [0.82, 1.2, 1.1]),
    ];
    const LOW_OFF: [f64; 3] = [289.2, 71.9, 159.4];
    const HIGH_OFF: [f64; 3] = [0.0; 3];

    #[test]
    fn the_second_consoles_cuts_are_its_drawing_at_every_place() {
        for (shape, places) in [(Shape::LowCut, LOW_CUTS), (Shape::HighCut, HIGH_CUTS)] {
            let low = shape == Shape::LowCut;
            for (hz, way) in places {
                let board = |at: f64| match low {
                    true => cuts(at, way, HIGH_OFF) - cuts(at, LOW_OFF, HIGH_OFF),
                    false => cuts(at, LOW_OFF, way) - cuts(at, LOW_OFF, HIGH_OFF),
                };
                let ours = band(shape, hz, 0.0, EQ_Q_FLAT);
                // How far it is off down to so many dB.
                let far = |down: f64| {
                    (0..80)
                        .map(|k| 20.0 * 2f64.powf(k as f64 / 8.0))
                        .filter(|at| board(*at) > down)
                        .map(|at| {
                            let got = eq_analog_db(&ours, 384_000.0, at as f32) as f64;
                            (got - board(at)).abs()
                        })
                        .fold(0.0, f64::max)
                };
                let (near, all) = (far(-3.0), far(-40.0));
                println!("EQ second console {shape:?} {hz}: {near:.3}, far down {all:.3}");
                // What is left is what the capacitors between its
                // amplifiers do of their own under all of it, which is no
                // part of a cut.
                assert!(near < 0.15 && all < 0.4, "{shape:?} {hz}: {near} {all}");
            }
        }
    }

    #[test]
    fn a_band_of_the_second_console_is_a_filter_near_what_it_was_asked_to_be() {
        for rate in [44_100.0f32, 48_000.0, 96_000.0] {
            // Low, high, and high at more than its knob has to give.
            let mut worst = [0.0f32; 3];
            for shape in [
                Shape::Bell,
                Shape::LowShelf,
                Shape::HighShelf,
                Shape::LowCut,
                Shape::HighCut,
            ] {
                for hz in [20.0, 60.0, 300.0, 1000.0, 4000.0, 12_000.0, 18_000.0] {
                    for gain in [-30.0, -12.0, -3.0, 0.5, 6.0, 16.0, 30.0] {
                        for q in [0.1, 0.7, 0.9, 1.4, 2.0] {
                            let band = band(shape, hz, gain, q);
                            let mut eq = Eq::new(rate);
                            eq.set(0, &band);
                            eq.settle();
                            for at in 0..59 {
                                let at = 20.0 * 2f32.powf(at as f32 / 6.0);
                                let want = eq_analog_db(&band, rate, at);
                                if want < -40.0 {
                                    continue;
                                }
                                let off = (eq.response(at, Place::Left).0 - want).abs();
                                assert!(off.is_finite());
                                let high = (hz > 300.0) as usize;
                                let most = &mut worst[high * (1 + (gain.abs() > 20.0) as usize)];
                                *most = most.max(off);
                            }
                        }
                    }
                }
            }
            println!("EQ {rate} second console {worst:.2?}");
            let [low, high, past] = worst;
            // A whole peak at 12 kHz is the furthest, half way up its side.
            assert!(low < 0.2 && high < 0.6 && past < 0.75, "{rate}: {worst:?}");
        }
    }

    #[test]
    fn a_band_of_the_second_console_plays_alike_in_every_phase() {
        const RATE: f32 = 48_000.0;
        let sets = [
            band(Shape::HighShelf, 4700.0, 9.0, 2.0),
            band(Shape::LowShelf, 180.0, -9.0, 1.4),
            band(Shape::Bell, 1200.0, 9.0, 0.6),
            band(Shape::LowCut, 150.0, 0.0, 1.0),
            band(Shape::HighCut, 5600.0, 0.0, 1.0),
        ];
        for set in sets {
            for mut eq in [Eq::new(RATE), Eq::analog(RATE), Eq::linear(RATE, 170)] {
                eq.set(0, &set);
                eq.settle();
                eq.reset();
                for hz in [90.0f32, 200.0, 1500.0, 7000.0] {
                    let (mut came, mut went) = (0.0f64, 0.0f64);
                    for k in 0..60_000 {
                        let x = (2.0 * PI * hz as f64 * k as f64 / RATE as f64).sin();
                        let y = eq.next(x as f32, x as f32).0 as f64;
                        if k >= 24_000 {
                            (came, went) = (came + x * x, went + y * y);
                        }
                    }
                    let is = 10.0 * (went / came).log10();
                    let was = eq_analog_db(&set, RATE, hz) as f64;
                    assert!((is - was).abs() < 0.3, "{set:?} {hz}: {is}, was {was}");
                }
            }
        }
    }
}
