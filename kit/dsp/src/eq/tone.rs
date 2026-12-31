//! The first tone control in an amplifier's feedback, as its inventor drew
//! it in 1952 (`docs/eq.md`, "Old units' curves"). `EqCurve::Feedback` is
//! what later ones came down to, with one capacitor to a knob. This one has
//! two at its bass knob, so a part turn does not only do less: it crosses
//! over the middle, and comes back. And its treble knob has no far end to
//! speak of: turned down, its lift is the same shape and further up.

use super::{EqBand, Shape};

/// Top and bottom, each so much without s, with it and with its square.
type Plain = [[f64; 3]; 2];

// What is at each end of the bass knob, against the knob: 100k and 1M.
const ENDS: f64 = 0.1;
// What the treble's capacitor has beside it, 100k and twice 470k, against
// half its knob, 250k, whose middle is earthed.
const BESIDE: f64 = 4.16;
// And what is before it all, 10k at the most as he says, against the same.
const BEFORE: f64 = 0.0096;
// How far over where its treble turns a shelf's pitch is: 15.3 kHz with his
// parts, which is as far as he drew it.
const OVER: f64 = 10.0;

/// A shelf that lifts `gain` times, or takes that off the other way up: at
/// its far end for a low one, and at its own pitch for a high one, which
/// goes on from there.
pub(super) fn shelf(band: &EqBand, gain: f64) -> Plain {
    match band.shape {
        Shape::LowShelf => low(gain),
        _ => high(gain),
    }
}

// Its pitch is where it has half its gain with the knob all the way round.
fn low(gain: f64) -> Plain {
    // Past what its ends leave it, they are smaller.
    let ends = ENDS.min(1.0 / (gain - 1.0).max(1e-9));
    let near = ((1.0 + ends - ends * gain) / (1.0 + gain)).max(0.0);
    let far = 1.0 - near;
    let at = ((1.0 + ends) / ends).sqrt();
    // An end and its side of the knob, which has a capacitor across it, by
    // what is across the other's.
    let side = |this: f64, other: f64| {
        let (still, turns) = (ends + this, ends * this);
        [still, at * (turns + still * other), at * at * turns * other]
    };
    [side(far, near), side(near, far)]
}

fn high(gain: f64) -> Plain {
    // What holds the capacitor back at so much of the knob, and what then
    // comes through it at the shelf's pitch, over the sound itself.
    let held = |knob: f64| BEFORE + knob * (1.0 - knob) / BESIDE;
    let through = |held: f64| {
        let turns = OVER * held;
        let size = 1.0 + turns * turns;
        (OVER * turns / size, OVER / size)
    };
    let gives = |knob: f64| {
        let (still, turns) = through(held(knob));
        (1.0 + knob * still).hypot(knob * turns)
    };
    let (mut least, mut most) = (0.0, 1.0);
    for _ in 0..48 {
        let mid = 0.5 * (least + most);
        match gives(mid) < gain {
            true => least = mid,
            false => most = mid,
        }
    }
    // Past the end of the knob, what is beside the capacitor is larger.
    let more = match gives(1.0) < gain {
        true => {
            let (still, turns) = through(held(1.0));
            let size = still * still + turns * turns;
            let over = gain * gain - 1.0;
            ((still * still + size * over).sqrt() - still) / size
        }
        false => most,
    };
    let held = held(most);
    [[1.0, OVER * (held + more), 0.0], [1.0, OVER * held, 0.0]]
}

#[cfg(test)]
mod tests {
    use super::super::old::tests::{C, Net, WIRE, db};
    use super::super::{Eq, EqCurve, EqDynamic, Place, eq_analog_db};
    use super::*;

    fn band(shape: Shape, hz: f32, gain_db: f32) -> EqBand {
        EqBand {
            on: true,
            shape,
            hz,
            gain_db,
            ..EqBand::default()
        }
        .curved(EqCurve::Sliding, 0.71)
    }

    // The whole circuit at `hz`, in thousands of ohms and millionths of a
    // farad, each knob by how far it is from its middle to one end: what
    // each end sends to the grid, which the amplifier holds at nought. The
    // treble's middle is earthed. What is before the capacitor is put in a
    // row with it.
    fn board(hz: f64, bass: f64, treble: f64) -> f64 {
        let turns = |micro: f64| (0.0, 2.0 * std::f64::consts::PI * hz * micro * 1e-3);
        let from = [0, 1].map(|end| {
            let mut net = Net::new(6);
            let [near, far, left, right, slider, wiper] = [0, 1, 2, 3, 4, 5];
            for at in [near, far] {
                net.fed_if(at, WIRE, at == end);
            }
            net.ohms(near, left, 100.0);
            net.ohms(far, right, 100.0);
            net.ohms(left, slider, 500.0 * (1.0 - bass));
            net.ohms(right, slider, 500.0 * (1.0 + bass));
            net.lets(left, slider, turns(0.0047));
            net.lets(right, slider, turns(0.0047));
            net.ground(slider, (1.0 / 470.0, 0.0));
            let (side, much) = (if treble < 0.0 { far } else { near }, treble.abs());
            net.ohms(side, wiper, 250.0 * (1.0 - much));
            net.ground(wiper, (1.0 / (250.0 * much).max(WIRE), 0.0));
            // Through 10k and the capacitor to the grid.
            let c = turns(0.0001).1;
            let size = 1.0 + 100.0 * c * c;
            let by: C = (10.0 * c * c / size, c / size);
            net.ground(wiper, by);
            let at = net.solve();
            let (v, w) = (at[slider], at[wiper]);
            (
                v.0 / 470.0 + w.0 * by.0 - w.1 * by.1,
                v.1 / 470.0 + w.0 * by.1 + w.1 * by.0,
            )
        });
        db(from[0]) - db(from[1])
    }

    const PLACES: [f64; 9] = [1.0, 0.8, 0.5, 0.148, 0.02, -0.148, -0.5, -0.8, -1.0];
    // The two pitches his parts come to.
    const LOW_HZ: f32 = 112.31;
    const HIGH_HZ: f32 = 15_303.0;

    #[test]
    fn the_first_tone_controls_shelves_are_what_the_whole_circuit_does() {
        for place in PLACES {
            let low = band(Shape::LowShelf, LOW_HZ, board(1e-4, place, 0.0) as f32);
            for hz in [12.0, 40.0, 90.0, 180.0, 300.0, 700.0, 2000.0] {
                let (is, was) = (
                    eq_analog_db(&low, 192_000.0, hz),
                    board(hz as f64, place, 0.0),
                );
                assert!(
                    (is as f64 - was).abs() < 0.001,
                    "bass {place} {hz}: {is} {was}"
                );
            }
            // The bass half has a hand in the treble's lowest octaves still.
            let mid = |hz: f64| board(hz, 0.0, place);
            let high = band(Shape::HighShelf, HIGH_HZ, mid(HIGH_HZ as f64) as f32);
            for hz in [1500.0, 3000.0, 7000.0, 12_000.0, 19_000.0, 40_000.0] {
                let (is, was) = (eq_analog_db(&high, 192_000.0, hz), mid(hz as f64));
                assert!(
                    (is as f64 - was).abs() < 0.12,
                    "treble {place} {hz}: {is} {was}"
                );
            }
        }
    }

    // His own chart of it as measured, off a scan of the article, to a half
    // of a dB or so. It says how far each knob is from its middle.
    const BASS_HZ: [f32; 5] = [35.0, 55.0, 75.0, 110.0, 170.0];
    const BASS: [(f64, [f32; 5]); 6] = [
        (1.0, [17.0, 14.8, 13.0, 10.2, 7.2]),
        (0.8, [10.8, 8.6, 6.9, 4.6, 1.8]),
        (0.4, [4.1, 2.9, 1.9, 0.8, 0.0]),
        (-0.4, [-4.6, -3.3, -2.3, -1.2, 0.0]),
        (-0.8, [-10.9, -8.8, -7.2, -4.9, -2.0]),
        (-1.0, [-17.3, -15.0, -13.0, -10.5, -7.3]),
    ];
    const TREBLE_HZ: [f32; 5] = [2500.0, 5500.0, 7500.0, 12_500.0, 14_500.0];
    const TREBLE: [(f64, [f32; 5]); 6] = [
        (1.0, [5.9, 11.7, 13.4, 17.8, 19.2]),
        (0.5, [2.3, 6.4, 8.9, 12.6, 13.8]),
        (0.148, [0.2, 1.3, 2.0, 4.6, 5.0]),
        (-0.148, [-0.2, -0.8, -2.9, -4.2, -4.8]),
        (-0.5, [-2.4, -6.4, -8.5, -11.9, -13.6]),
        (-1.0, [-5.0, -10.6, -13.6, -17.2, -19.0]),
    ];

    #[test]
    fn the_first_tone_controls_shelves_are_what_he_measured() {
        let (mut most, mut sum) = (0.0f32, 0.0);
        let mut held = |band: EqBand, at: &[f32], seen: &[f32]| {
            for (hz, was) in at.iter().zip(seen) {
                let off = (eq_analog_db(&band, 192_000.0, *hz) - was).abs();
                most = most.max(off);
                sum += off * off / 60.0;
            }
        };
        for (place, seen) in BASS {
            let gain = board(1e-4, place, 0.0) as f32;
            held(band(Shape::LowShelf, LOW_HZ, gain), &BASS_HZ, &seen);
        }
        for (place, seen) in TREBLE {
            let gain = board(HIGH_HZ as f64, 0.0, place) as f32;
            held(band(Shape::HighShelf, HIGH_HZ, gain), &TREBLE_HZ, &seen);
        }
        println!(
            "EQ sliding: {:.2} dB rms from his chart, {most:.2} at most",
            sum.sqrt()
        );
        assert!(most < 1.2 && sum.sqrt() < 0.6, "{most} {sum}");
    }

    #[test]
    fn a_part_turn_crosses_over_and_less_treble_is_further_up() {
        let at = |shape, hz, gain, to| eq_analog_db(&band(shape, hz, gain), 192_000.0, to);
        // All the way round it only ever lifts, and part of the way it takes
        // a little off past where it crosses.
        let least = |gain| {
            (0..80)
                .map(|k| {
                    at(
                        Shape::LowShelf,
                        112.0,
                        gain,
                        60.0 * 2f32.powf(k as f32 / 10.0),
                    )
                })
                .fold(f32::INFINITY, f32::min)
        };
        assert!(least(21.0) > 0.0, "{}", least(21.0));
        assert!((-1.1..-0.7).contains(&least(13.0)), "{}", least(13.0));
        assert!((-0.6..-0.3).contains(&least(5.0)), "{}", least(5.0));
        // A lift of 3 dB at its pitch is a lift of 6 the same shape, further
        // up: slid to where it lifts 6 it is as steep.
        let steep = |gain: f32, hz: f32| {
            at(Shape::HighShelf, 15_000.0, gain, hz)
                - at(Shape::HighShelf, 15_000.0, gain, hz / 2.0)
        };
        let to = |gain: f32| {
            (0..400)
                .map(|k| 4000.0 * 2f32.powf(k as f32 / 100.0))
                .find(|hz| at(Shape::HighShelf, 15_000.0, gain, *hz) >= 6.0)
                .unwrap()
        };
        let (one, two) = (to(6.0), to(3.0));
        assert!((1.5..2.2).contains(&(two / one)), "{one} {two}");
        assert!((steep(6.0, one) - steep(3.0, two)).abs() < 0.3);
        // And what each says it does it does, over what the knobs give too.
        for gain in [-30.0, -21.0, -9.0, 0.5, 12.0, 20.5, 30.0] {
            assert!((at(Shape::HighShelf, 900.0, gain, 900.0) - gain).abs() < 0.001);
            assert!((at(Shape::LowShelf, 900.0, gain, 0.01) - gain).abs() < 0.001);
        }
    }

    #[test]
    fn the_first_tone_controls_filters_are_near_what_they_were_asked_to_be() {
        // Gains to 12 dB, to 20 and to 30, to 5, 12 and 18 kHz.
        for rate in [44_100.0, 48_000.0, 96_000.0] {
            let mut worst = [[0.0f32; 3]; 3];
            for shape in [Shape::LowShelf, Shape::HighShelf] {
                for hz in [30.0, 112.0, 400.0, 1500.0, 5000.0, 10_000.0, 15_300.0] {
                    for gain in [-30.0, -20.0, -12.0, -6.0, -2.0, 2.0, 6.0, 12.0, 20.0, 30.0] {
                        let band = band(shape, hz, gain);
                        let mut eq = Eq::new(rate);
                        eq.set(0, &band);
                        eq.settle();
                        for k in 0..120 {
                            let to = 10.0 * 2f32.powf(k as f32 / 11.0);
                            if to > 18_000.0 {
                                break;
                            }
                            let off =
                                eq.response(to, Place::Left).0 - eq_analog_db(&band, rate, to);
                            assert!(off.is_finite());
                            let part = (to > 5000.0) as usize + (to > 12_000.0) as usize;
                            let far = (gain.abs() > 12.0) as usize + (gain.abs() > 20.0) as usize;
                            let most = &mut worst[far][part];
                            *most = most.max(off.abs());
                        }
                    }
                }
            }
            println!("EQ {rate} sliding {worst:.2?}");
            for (far, least) in worst.iter().zip([0.35, 0.5, 0.9]) {
                assert!(far.iter().all(|off| *off < least), "{rate}: {worst:?}");
            }
        }
    }

    #[test]
    fn the_first_tone_controls_play_alike_in_every_phase_and_follow() {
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
        for (shape, hz) in [(Shape::LowShelf, 300.0), (Shape::HighShelf, 5000.0)] {
            let set = band(shape, hz, 8.0);
            for mut eq in [Eq::new(RATE), Eq::analog(RATE), Eq::linear(RATE, 170)] {
                eq.set(0, &set);
                eq.settle();
                eq.reset();
                for to in [100.0, 900.0, 6000.0] {
                    let (is, was) = (level(&mut eq, to), eq_analog_db(&set, RATE, to));
                    assert!((is - was).abs() < 0.12, "{shape:?} {to}: {is}, was {was}");
                }
            }
            // As loud as it gets, it is the band set to where it moved to.
            let mut eq = Eq::new(RATE);
            let dynamic = EqDynamic {
                threshold_db: -50.0,
                range_db: -12.0,
                reach_db: 3.0,
                ..EqDynamic::default()
            };
            eq.set(
                0,
                &EqBand {
                    dynamic: Some(dynamic),
                    ..set
                },
            );
            eq.settle();
            let moved = EqBand {
                gain_db: -4.0,
                ..set
            };
            let to = if shape == Shape::LowShelf {
                200.0
            } else {
                6000.0
            };
            let (is, was) = (level(&mut eq, to), eq_analog_db(&moved, RATE, to));
            assert!(
                (is - was).abs() < 0.15,
                "{shape:?} follows: {is}, was {was}"
            );
        }
    }

    #[test]
    fn the_first_tone_control_has_shelves_and_nothing_else() {
        for shape in [Shape::Bell, Shape::LowCut, Shape::HighCut, Shape::Tilt] {
            let plain = EqBand {
                on: true,
                shape,
                gain_db: 6.0,
                ..EqBand::default()
            };
            assert_eq!(plain.curved(EqCurve::Sliding, 0.71), plain);
        }
    }

    // A stepped mastering equaliser, its maker's own chart of it turned all
    // the way each way at ten of its places, and its high cut at two of
    // them, less what it reads where the band does nothing. There is nothing
    // of an old circuit in it: each is a clean band of 6 dB an octave, and
    // the cut one of 12.
    #[test]
    fn a_stepped_mastering_units_bands_are_clean_ones() {
        let lows = [50.0, 100.0, 200.0, 400.0, 800.0, 1600.0];
        let highs = [500.0, 1000.0, 2000.0, 4000.0, 8000.0, 16000.0];
        let shelves: [(Shape, f32, [f32; 6]); 10] = [
            (Shape::LowShelf, 158.0, [5.59, 4.39, 2.41, 0.9, 0.26, 0.04]),
            (Shape::LowShelf, 280.0, [5.98, 5.45, 4.05, 2.07, 0.72, 0.16]),
            (Shape::LowShelf, 779.0, [6.24, 6.15, 5.85, 4.92, 3.08, 1.19]),
            (
                Shape::LowShelf,
                158.0,
                [-5.63, -4.4, -2.4, -0.9, -0.26, -0.04],
            ),
            (
                Shape::LowShelf,
                773.0,
                [-6.24, -6.15, -5.85, -4.92, -3.04, -1.19],
            ),
            (
                Shape::HighShelf,
                6906.0,
                [0.04, 0.14, 0.51, 1.54, 3.39, 4.95],
            ),
            (
                Shape::HighShelf,
                2608.0,
                [0.29, 0.87, 2.26, 4.17, 5.41, 5.87],
            ),
            (
                Shape::HighShelf,
                1580.0,
                [0.72, 1.86, 3.72, 5.19, 5.83, 6.05],
            ),
            (
                Shape::HighShelf,
                6735.0,
                [-0.06, -0.16, -0.47, -1.5, -3.21, -4.66],
            ),
            (
                Shape::HighShelf,
                1553.0,
                [-0.61, -1.66, -3.35, -4.7, -5.25, -5.43],
            ),
        ];
        let clean = |shape, hz, gain_db, q, slope| EqBand {
            on: true,
            shape,
            hz,
            gain_db,
            q,
            slope,
            ..EqBand::default()
        };
        let mut most = 0.0f32;
        for (shape, hz, seen) in shelves {
            let low = shape == Shape::LowShelf;
            let gain = match (low, seen[2] > 0.0) {
                (true, up) => {
                    if up {
                        6.22
                    } else {
                        -6.25
                    }
                }
                (false, up) => {
                    if up {
                        6.02
                    } else {
                        -5.5
                    }
                }
            };
            let band = clean(shape, hz, gain, 0.71, 6);
            for (to, was) in if low { lows } else { highs }.iter().zip(seen) {
                most = most.max((eq_analog_db(&band, 192_000.0, *to) - was).abs());
            }
        }
        println!("EQ a mastering unit's shelves: {most:.2} dB from a clean band");
        assert!(most < 0.2, "{most}");
        let mut most = 0.0f32;
        let cuts = [
            (16775.0, [0.0, -0.29, -1.16, -2.79, -4.88]),
            (7359.0, [-0.34, -3.84, -9.17, -13.73, -17.48]),
        ];
        for (hz, seen) in cuts {
            let band = clean(Shape::HighCut, hz, 0.0, 0.7, 12);
            for (to, was) in [4e3, 8e3, 12e3, 16e3, 20e3].into_iter().zip(seen) {
                most = most.max((eq_analog_db(&band, 192_000.0, to) - was).abs());
            }
        }
        println!("EQ a mastering unit's cuts: {most:.2} dB from a clean one");
        assert!(most < 0.25, "{most}");
    }
}
