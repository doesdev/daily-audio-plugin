//! The passive equalisers' bells (`docs/eq.md`, "Old units' curves"). Each
//! is a coil and a capacitor that hang from a knob's slider. Where the knob
//! is what the sound goes through, the two are a way past it: they lift.
//! Where it is across the sound they let some of it away: they cut. The
//! first unit lifts from 3 kHz up; the second, made for the middle, lifts to
//! 1 kHz by a smaller knob, and cuts. So a band that cuts is the second's,
//! and one that lifts is the one that has its pitch.
//!
//! All are plain bells, exactly. What is theirs is how wide one is as its
//! knob turns: how much of the knob is in the coil's way is least at either
//! end, so a little is narrow, some is broad and all of it narrow again.

use super::old::between_places;

// What is round a knob the sound goes through, in thousands of ohms: the
// knob, all that is before and after it, and what the coil always has in its
// way.
struct Lifts {
    knob: f64,
    round: f64,
    always: f64,
}

// The first unit's: what comes after is a thousand ohms with eleven across
// them. What its Bandwidth knob puts in the coil's way comes on top.
const FIRST: Lifts = Lifts {
    knob: 10.0,
    round: 11.0 / 12.0,
    always: 0.215,
};
const BANDWIDTH: f64 = 2.545;
// How much its coil and its capacitor each hold back where they ring, by
// that pitch, which is up to 2% over what its switch says. With the wire and
// the Bandwidth these are what fits a unit as measured, all fourteen of its
// curves at once.
const HOLDS: [(f64, f64); 7] = [
    (3026.0, 2.926),
    (4005.0, 2.219),
    (5015.0, 3.268),
    (8130.0, 2.72),
    (10_143.0, 1.83),
    (12_266.0, 2.696),
    (16_368.0, 5.943),
];

// The second's, off its drawing, with enough wire in the coil that all of
// the knob is the 10 dB its panel says. It has no Bandwidth.
const SECOND: Lifts = Lifts {
    knob: 2.5,
    round: 1.032,
    always: 0.089,
};
// Where the second's last place is and the first's begin: between them a
// lift goes from the one to the other.
const HANDS_OVER: (f64, f64) = (1000.0, 3026.0);

// The second's cut: the knob across the sound, what the sound comes through
// to it with all else that is there, and what the coil always has in its
// way, which is the drawing's 270 ohms and wire enough for 10 dB again.
const ACROSS: f64 = 2.5;
const THROUGH: f64 = 1.152;
const ALWAYS: f64 = 0.365;

// Of a sum with a square in it, `a` x x = `b` x + `c`, the x over nought.
fn root(a: f64, b: f64, c: f64) -> f64 {
    (b + (b * b + 4.0 * a * c).sqrt()) / (2.0 * a)
}

impl Lifts {
    // What is in the coil's way at the foot of the bell with the knob all
    // the way round, but for what always is.
    fn rest(&self) -> f64 {
        self.knob * self.round / (self.knob + self.round)
    }

    // And in all, with `r` always there: the middle of what it is at the top
    // of the bell and at the foot of it.
    fn whole(&self, r: f64) -> f64 {
        ((self.knob + r) * (r + self.rest())).sqrt()
    }

    // How many times as narrow a bell that lifts `gain` times is as with the
    // knob all the way round.
    fn narrows(&self, r: f64, gain: f64) -> f64 {
        let over = gain - 1.0;
        let turned = root(gain / (self.knob + self.round), over, over * r);
        let turned = match turned <= self.knob {
            true => turned,
            // Past what the knob has to give there is more of it.
            false => root(1.0, over * (r + self.round), over * r * self.round),
        };
        self.whole(r) * gain.sqrt() / (r + turned)
    }
}

// How much is always in the way of the first one's coil for a bell as narrow
// as `q` with the knob all the way round, as far as the Bandwidth goes. Past
// that the coil is another one.
fn bandwidth(hz: f64, q: f64) -> f64 {
    let whole = between_places(HOLDS.iter().copied(), hz) / q;
    let (knob, rest) = (FIRST.knob, FIRST.rest());
    let r = 0.5 * (((knob - rest).powi(2) + 4.0 * whole * whole).sqrt() - knob - rest);
    r.clamp(FIRST.always, FIRST.always + BANDWIDTH)
}

fn cut_narrows(gain: f64) -> f64 {
    let over = gain - 1.0;
    let rest = ACROSS * THROUGH / (ACROSS + THROUGH);
    let square = gain / ACROSS - 1.0 / (ACROSS + THROUGH);
    let turned = root(square, over, over * ALWAYS);
    let at_the_foot = match turned <= ACROSS {
        true => gain * (ALWAYS + turned * (1.0 - turned / ACROSS)),
        // Past it there is less that is always in the way.
        false => gain * rest / over,
    };
    (ALWAYS * (ALWAYS + rest) * gain).sqrt() / at_the_foot
}

/// How narrow a bell is as an ordinary bell's Q, `q` being what it is with
/// the knob all the way round.
pub(super) fn narrow(hz: f64, q: f64, gain_db: f64) -> f64 {
    let gain = 10f64.powf(gain_db.abs().max(1e-4) / 20.0);
    if gain_db < 0.0 {
        return q * cut_narrows(gain);
    }
    let (from, to) = HANDS_OVER;
    let first = ((hz / from).ln() / (to / from).ln()).clamp(0.0, 1.0);
    let second = SECOND.narrows(SECOND.always, gain);
    let first_is = FIRST.narrows(bandwidth(hz, q), gain);
    q * second * (first_is / second).powf(first)
}

#[cfg(test)]
mod tests {
    use super::super::old::tests::{C, Net, db, part};
    use super::super::{EQ_Q_FLAT, Eq, EqBand, EqCurve, Place, Shape, eq_analog_db};
    use super::*;

    fn bell(hz: f32, gain_db: f32, q: f32) -> EqBand {
        EqBand {
            on: true,
            shape: Shape::Bell,
            hz,
            gain_db,
            q,
            ..EqBand::default()
        }
        .curved(EqCurve::Passive, EQ_Q_FLAT)
    }

    // The coil, its capacitor and what is in their way, at `x` times where
    // they ring.
    fn coil(x: f64, holds: f64, r: f64) -> C {
        part((1.0, 0.0), (r, holds * (x - 1.0 / x)))
    }

    // The first unit's network with its other knobs down: what comes out.
    fn lifts(x: f64, holds: f64, r: f64, knob: f64) -> f64 {
        let mut net = Net::new(3);
        net.fed_if(0, 10.0 * (1.0 - knob), true);
        net.ohms(0, 1, 10.0 * knob);
        net.lets(0, 1, coil(x, holds, r));
        net.ground(1, (1.0, 0.0));
        net.ohms(1, 2, 1.0);
        net.ground(2, (0.1, 0.0));
        db(net.solve()[2])
    }

    // The second's low lift: 305 ohms of what feeds it, the knob, 1k across,
    // 510 ohms, the cut's knob across, the high one's 10k and 5.1k across.
    fn low_lifts(x: f64, holds: f64, r: f64, knob: f64) -> f64 {
        let mut net = Net::new(4);
        net.fed_if(0, 0.305 + 2.5 * (1.0 - knob), true);
        net.ohms(0, 1, 2.5 * knob);
        net.lets(0, 1, coil(x, holds, r));
        net.ground(1, (1.0, 0.0));
        net.ohms(1, 2, 0.51);
        net.ground(2, (0.4, 0.0));
        net.ohms(2, 3, 10.0);
        net.ground(3, (1.0 / 5.1, 0.0));
        db(net.solve()[3])
    }

    // And its cut, the other two knobs down.
    fn cuts(x: f64, holds: f64, r: f64, knob: f64) -> f64 {
        let mut net = Net::new(4);
        net.fed_if(0, 2.805, true);
        net.ground(0, (1.0, 0.0));
        net.ohms(0, 1, 0.51);
        net.ohms(1, 2, 2.5 * (1.0 - knob));
        net.ground(2, (1.0 / (2.5 * knob).max(1e-7), 0.0));
        net.ground(2, coil(x, holds, r));
        net.ohms(1, 3, 10.0);
        net.ground(3, (1.0 / 5.1, 0.0));
        db(net.solve()[3])
    }

    const X: [f64; 9] = [0.05, 0.3, 0.6, 0.9, 1.0, 1.2, 2.0, 5.0, 30.0];
    const KNOBS: [f64; 7] = [0.05, 0.2, 0.4, 0.6, 0.8, 0.95, 1.0];

    #[test]
    fn a_passive_bell_is_what_the_whole_circuit_does() {
        for (hz, holds) in HOLDS {
            for r in [FIRST.always, 0.8, FIRST.always + BANDWIDTH] {
                let q = holds / FIRST.whole(r);
                for knob in KNOBS {
                    let at = |x| lifts(x, holds, r, knob) - lifts(x, holds, r, 0.0);
                    let band = bell(hz as f32, at(1.0) as f32, q as f32);
                    for x in X {
                        let ours = eq_analog_db(&band, 1e9, (hz * x) as f32) as f64;
                        let is = at(x);
                        assert!(
                            (ours - is).abs() < 0.02,
                            "{hz} Hz, {r}, {knob} at {x}: {is} and {ours}"
                        );
                    }
                }
            }
        }
        // The second's lift and its cut, whatever their coils.
        for holds in [0.5, 0.8, 1.2] {
            let q = holds / SECOND.whole(SECOND.always);
            for knob in KNOBS {
                let r = SECOND.always;
                let at = |x| low_lifts(x, holds, r, knob) - low_lifts(x, holds, r, 0.0);
                let band = bell(500.0, at(1.0) as f32, q as f32);
                for x in X {
                    let ours = eq_analog_db(&band, 1e9, (500.0 * x) as f32) as f64;
                    let is = at(x);
                    assert!(
                        (ours - is).abs() < 0.02,
                        "{holds}, {knob} at {x}: {is} and {ours}"
                    );
                }
            }
        }
        let rest = 0.789;
        for holds in [0.45, 0.6, 1.5] {
            let q = holds / (ALWAYS * (ALWAYS + rest)).sqrt();
            for knob in KNOBS {
                let at = |x| cuts(x, holds, ALWAYS, knob) - cuts(x, holds, ALWAYS, 0.0);
                let band = bell(500.0, at(1.0) as f32, q as f32);
                for x in X {
                    let ours = eq_analog_db(&band, 1e9, (500.0 * x) as f32) as f64;
                    let is = at(x);
                    assert!(
                        (ours - is).abs() < 0.02,
                        "{holds}, {knob} at {x}: {is} and {ours}"
                    );
                }
            }
        }
        // All of either knob is what its panel says.
        let most = low_lifts(1.0, 0.8, 0.089, 1.0) - low_lifts(1.0, 0.8, 0.089, 0.0);
        assert!((most - 10.0).abs() < 0.03, "{most}");
        let most = cuts(1.0, 0.6, ALWAYS, 1.0) - cuts(1.0, 0.6, ALWAYS, 0.0);
        assert!((most + 10.0).abs() < 0.02, "{most}");
    }

    // Where a bell is, how narrow, and what was read there: (Hz, dB).
    type Read = (f32, f32, &'static [(f32, f32)]);

    // One of the readings is 3.14 dB, which is no pi.
    #[test]
    #[allow(clippy::approx_constant)]
    fn a_passive_bell_is_what_was_measured_of_a_real_one() {
        // Read off published curves of a unit with its high lift all the way
        // up, over what it does at the bottom, by where its bell is: the
        // Bandwidth all the way to Sharp, and to Broad.
        let sharp: [Read; 7] = [
            (
                3026.0,
                0.891,
                &[
                    (910.0, 3.63),
                    (2120.0, 12.85),
                    (2570.0, 17.11),
                    (3480.0, 17.65),
                    (4240.0, 13.23),
                ],
            ),
            (
                4005.0,
                0.676,
                &[
                    (2000.0, 9.7),
                    (3400.0, 17.89),
                    (4610.0, 18.77),
                    (5610.0, 15.28),
                    (7210.0, 11.3),
                    (10_410.0, 7.09),
                ],
            ),
            (
                5015.0,
                0.996,
                &[
                    (1500.0, 3.14),
                    (2510.0, 7.08),
                    (3510.0, 12.05),
                    (4260.0, 16.49),
                    (5770.0, 17.55),
                    (7020.0, 12.67),
                    (9030.0, 8.45),
                ],
            ),
            (
                8130.0,
                0.828,
                &[
                    (2440.0, 3.98),
                    (4070.0, 8.31),
                    (5690.0, 13.25),
                    (6910.0, 17.35),
                    (9350.0, 18.01),
                    (11_380.0, 13.52),
                ],
            ),
            (10_143.0, 0.557, &[(11_660.0, 18.85), (18_260.0, 12.18)]),
            (
                12_266.0,
                0.821,
                &[(10_430.0, 17.41), (14_110.0, 17.97), (17_170.0, 13.4)],
            ),
            (
                16_368.0,
                1.81,
                &[
                    (11_460.0, 7.8),
                    (13_910.0, 13.21),
                    (16_370.0, 19.46),
                    (18_820.0, 13.82),
                ],
            ),
        ];
        let broad: [Read; 6] = [
            (3026.0, 0.432, &[(3480.0, 10.72), (5450.0, 8.22)]),
            (
                4005.0,
                0.327,
                &[
                    (4010.0, 10.93),
                    (5610.0, 10.38),
                    (7210.0, 9.21),
                    (10_410.0, 6.82),
                ],
            ),
            (5015.0, 0.482, &[(13_040.0, 5.19)]),
            (10_143.0, 0.27, &[(10_140.0, 11.09), (11_660.0, 10.99)]),
            (
                12_266.0,
                0.398,
                &[(10_430.0, 10.79), (12_270.0, 11.09), (14_110.0, 10.98)],
            ),
            (16_368.0, 0.877, &[(13_910.0, 10.03), (18_820.0, 10.13)]),
        ];
        let mut worst = 0.0f32;
        for (gain, curves) in [(19.72, &sharp[..]), (11.0, &broad[..])] {
            for (hz, q, seen) in curves {
                let band = bell(*hz, gain, *q);
                for (at, was) in *seen {
                    let off = eq_analog_db(&band, 192_000.0, *at) - was;
                    worst = worst.max(off.abs());
                    assert!(off.abs() < 0.6, "{hz} Hz at {at}: {off} off {was}");
                }
            }
        }
        println!("EQ a passive bell is {worst:.2} dB off a unit's at most");
    }

    #[test]
    fn a_passive_bell_is_narrow_broad_and_narrow_again() {
        let near = |is: f64, was: f64| assert!((is / was - 1.0).abs() < 0.03, "{is}, {was}");
        // At so many dB, by what it is all the way round: a lift at 5 kHz
        // with the Bandwidth all the way to Sharp, and a cut.
        for (gain, is) in [(1.0, 2.189), (3.0, 1.082), (8.0, 0.743), (19.72, 1.0)] {
            near(narrow(5000.0, 1.0, gain), is);
        }
        // The second's lift starts narrower still.
        for (gain, is) in [(1.0, 2.81), (3.0, 1.44), (6.0, 1.06), (10.0, 1.0)] {
            near(narrow(500.0, 1.0, gain), is);
        }
        for (gain, is) in [(-0.5, 0.756), (-2.0, 0.591), (-6.0, 0.741), (-10.0, 1.0)] {
            near(narrow(500.0, 1.0, gain), is);
        }
        // Never a corner where the knob ends.
        for q in [0.2, 0.7, 1.0, 3.0, 12.0] {
            for hz in [60.0, 900.0, 5000.0, 15_000.0] {
                for k in -299i32..299 {
                    let [a, b] = [k, k + 1].map(|k| narrow(hz, q, k as f64 * 0.1 + 0.05));
                    let crossed = k == -1;
                    assert!(a.is_finite() && a > 0.0);
                    assert!(
                        crossed || k.abs() < 30 || (a / b - 1.0).abs() < 0.05,
                        "{q} {hz} {k}"
                    );
                }
            }
        }
    }

    #[test]
    fn a_passive_bell_is_near_what_it_was_asked_to_be() {
        for rate in [44_100.0f32, 48_000.0, 96_000.0] {
            let mut worst = 0.0f32;
            for hz in [30.0, 300.0, 1000.0, 5000.0, 12_000.0, 16_000.0] {
                for gain in [-30.0, -10.0, -2.0, 0.5, 4.0, 11.0, 19.0, 30.0] {
                    for q in [0.3, 0.7, 1.0, 2.5] {
                        let band = bell(hz, gain, q);
                        let mut eq = Eq::new(rate);
                        eq.set(0, &band);
                        eq.settle();
                        for k in 0..59 {
                            let at = 20.0 * 2f32.powf(k as f32 / 6.0);
                            let is = eq.response(at, Place::Left).0;
                            worst = worst.max((is - eq_analog_db(&band, rate, at)).abs());
                        }
                    }
                }
            }
            println!("EQ {rate} a passive bell {worst:.2}");
            assert!(worst < 0.4, "{rate}: {worst}");
        }
    }

    #[test]
    fn a_passive_bell_is_as_wide_as_another_makers_of_the_same_units() {
        // Measured of an equaliser that has models of both units: at so many
        // dB, how narrow over what it is at the last of them. Its lift at
        // 5 kHz has 16.1 dB to give, which is where a Q of 0.76 is.
        type Seen = &'static [(f64, f64)];
        let all: [(f64, f64, Seen); 3] = [
            (
                5000.0,
                0.76,
                &[
                    (1.0, 1.501),
                    (3.0, 0.898),
                    (6.0, 0.708),
                    (10.0, 0.685),
                    (16.1, 0.812),
                ],
            ),
            (
                500.0,
                0.6,
                &[(1.0, 2.173), (3.0, 0.909), (6.0, 0.633), (10.0, 0.581)],
            ),
            (
                500.0,
                1.0,
                &[(-1.0, 0.758), (-3.0, 0.627), (-6.0, 0.736), (-10.0, 0.978)],
            ),
        ];
        for (hz, q, seen) in all {
            let (last, was) = seen[seen.len() - 1];
            for (gain, is) in seen {
                let ours = narrow(hz, q, *gain) / narrow(hz, q, last);
                let theirs = is / was;
                println!("EQ {hz} Hz {gain} dB: {ours:.2} times as narrow, theirs {theirs:.2}");
                assert!((ours / theirs - 1.0).abs() < 0.3, "{hz} {gain}");
            }
        }
    }
}
