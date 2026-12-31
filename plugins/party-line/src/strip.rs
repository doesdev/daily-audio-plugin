//! The sound's way through the module: the pad, the transformer on the
//! mic side, the first amplifier and its gain, the point three bands
//! meet at, and the amplifier that makes up what is lost there.
//!
//! Of the way things stand round: the line side goes into the first
//! amplifier upside down and the mic side's transformer turns it over,
//! and the last amplifier turns either back, so both come out the way
//! they went in.

use crate::values::{self, FULL_SCALE_VOLTS, KNEE, RAIL_VOLTS};
use kit_dsp::{Arm, Arms, Bend, CoilShape, Coupling, IronShape, Reach, Transformer};
use std::f64::consts::PI;

/// Where an amplifier stops, with full scale as one.
const RAIL: f64 = RAIL_VOLTS / FULL_SCALE_VOLTS;
// Under this much of it, what is bent is under the least the kit's
// oversampler counts (`kit_dsp::FLOOR`): it is a straight wire.
const STRAIGHT: f64 = 0.23;

// Up to where the series is the roots to a part in 10^11, which is a
// sample at just over half the supply, and its terms.
const NEAR: f64 = 0.01;
const SERIES: [f64; 5] = {
    let mut terms = [1.0; 5];
    let mut n = 1;
    while n < 5 {
        terms[n] = -terms[n - 1] * (n as f64 - 1.0 + 0.125) / n as f64;
        n += 1;
    }
    terms
};

/// An amplifier with so much feedback round it that it is a straight
/// wire until its supply runs out, and then very soon is not.
#[inline]
pub fn amp(x: f64) -> f64 {
    let up = x / RAIL;
    let (two, four) = (up * up, up * up * up * up);
    const { assert!(KNEE.is == 8.0) };
    let eight = two * two * four;
    if eight > NEAR {
        return x / (1.0 + eight).sqrt().sqrt().sqrt();
    }
    // Well under the supply, where nearly every sample is: the same
    // eighth root by its series, taken in pairs so that no term waits
    // for all those before it.
    let [a, b, c, d, e] = SERIES;
    let square = eight * eight;
    x * ((a + b * eight) + square * ((c + d * eight) + square * e))
}

// How far up a `tanh` would have to be driven for its harmonics to fall
// as slowly as this one's do: what `Need` works a rate out from. The
// curve is smooth as far off the line as its nearest root of minus one,
// and a sine reaching `up` it is smooth inside the ellipse through that.
fn reach(up: f64) -> f32 {
    if up < STRAIGHT {
        return 0.0;
    }
    // That ellipse's shorter half, squared, from the root's distance
    // and its angle, an eighth of half a turn: `ANGLE` is four times
    // the square of that one's cosine.
    const ANGLE: f64 = 2.0 + std::f64::consts::SQRT_2;
    let far = 1.0 / (up * up);
    let short = 0.5 * (far - 1.0 + ((far + 1.0) * (far + 1.0) - ANGLE * far).sqrt());
    (0.5 * PI / short.max(1e-9).sqrt()) as f32
}

/// One side's sound through the module.
#[derive(Debug, Clone, Copy)]
pub struct Strip {
    iron: Transformer,
    arms: Arms<3>,
    offset: Coupling,
    // How much of the mic side is heard, nought to one, and what the
    // pad and the gain let through.
    mic: f32,
    pad: f32,
    gain: f32,
    // From the first amplifier's output to the last one's.
    between: f64,
    // How far up its supply each amplifier was at the last sample.
    first: f64,
    last: f64,
}

impl Strip {
    pub fn new(rate: f32) -> Self {
        Self {
            iron: Transformer::new(rate),
            arms: Arms::new(rate, values::node()),
            offset: Coupling::new(rate),
            mic: 0.0,
            pad: 1.0,
            gain: 1.0,
            between: values::between(),
            first: 0.0,
            last: 0.0,
        }
    }

    pub fn reset(&mut self) {
        self.iron.reset();
        self.arms.reset();
        self.offset.reset();
        (self.first, self.last) = (0.0, 0.0);
    }

    /// What the cores are made of: the transformer's and the coils'.
    pub fn wind(&mut self, iron: IronShape, coil: &CoilShape) {
        self.iron.set(iron);
        self.arms.wind(coil);
    }

    /// Band `n` as it now is.
    pub fn turn(&mut self, n: usize, arm: Option<Arm>) {
        self.arms.set(n, arm);
    }

    /// What lets the sound in: how far over to the mic side, the pad
    /// and the gain, the last two as what they multiply by.
    #[inline]
    pub fn lets_in(&mut self, mic: f32, pad: f32, gain: f32) {
        if mic <= 0.0 && self.mic > 0.0 {
            self.iron.reset();
        }
        (self.mic, self.pad, self.gain) = (mic, pad, gain);
    }

    #[inline]
    pub fn next(&mut self, x: f32) -> f32 {
        let x = x * self.pad;
        let came = match self.mic > 0.0 {
            true => x + (self.iron.next(x) - x) * self.mic,
            false => x,
        };
        // The gain is told from where the whole module gives back what
        // it is given, so the first amplifier stands under that by what
        // comes after it.
        let first = came as f64 * self.gain as f64 / self.between;
        // The bands lose what the last amplifier gives back, and the two
        // are taken together here, so that a full level in a coil is a
        // full level through the module.
        let last = self.arms.next(amp(first) * self.between);
        let out = amp(last);
        (self.first, self.last) = (first.abs() / RAIL, last.abs() / RAIL);
        // A capacitor stands before the way out.
        (out - self.offset.standing(first * self.between, out)) as f32
    }

    /// How far up its supply each amplifier was: at one it has run out.
    pub fn amps(&self) -> [f32; 2] {
        [self.first as f32, self.last as f32]
    }

    pub fn coil(&self, n: usize) -> f32 {
        self.arms.full(n)
    }

    /// How far up its curve the transformer's core stood, with one
    /// where it gives way.
    pub fn core(&self) -> f32 {
        match self.mic > 0.0 {
            true => self.iron.reach().up,
            false => 0.0,
        }
    }

    pub fn reach(&self) -> Reach {
        let amps = Reach::from(reach(self.first.max(self.last)));
        let all = amps.with(self.arms.reach());
        match self.mic > 0.0 {
            true => all.with(self.iron.reach()),
            false => all,
        }
    }
}

impl Bend for Strip {
    fn retune(&mut self, rate: f32) {
        self.iron.retune(rate);
        self.arms.retune(rate);
        self.offset.retune(rate);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_amplifier_is_a_straight_wire_until_its_supply_runs_out() {
        for x in [0.0, 0.05, 0.2] {
            assert!((amp(x) - x).abs() <= 1e-5 * x, "{x}");
        }
        assert!((amp(0.5 * RAIL) / RAIL - 0.5).abs() < 0.0003);
        assert!(amp(100.0) <= RAIL && amp(-100.0) >= -RAIL);
        assert!(amp(1.5 * RAIL) > 0.98 * RAIL);
    }

    #[test]
    fn an_amplifier_is_the_same_curve_by_its_series_as_by_its_roots() {
        for up in [0.01, 0.2, 0.4, 0.5, 0.56, 0.5623, 0.5624, 0.6, 1.0, 4.0] {
            let roots = up * RAIL * (1.0 + f64::powi(up, 8)).powf(-0.125);
            for way in [1.0, -1.0] {
                let out = by(amp(way * up * RAIL), way * roots);
                assert!(out < 1e-11, "{up}: out by {out} of it");
            }
        }
    }

    fn by(a: f64, b: f64) -> f64 {
        (a / b - 1.0).abs()
    }

    #[test]
    fn nothing_leaves_it_past_the_supply_however_hard_it_is_driven() {
        let mut strip = Strip::new(384_000.0);
        for n in 0..3 {
            strip.turn(n, values::arm(n, 1, 16.0));
        }
        strip.lets_in(0.0, 1.0, 16.0);
        let mut most = 0.0f64;
        for i in 0..384_000 {
            let t = 2.0 * PI * i as f64 / 384_000.0;
            let x = 0.5 * ((61.0 * t).sin() + (4998.0 * t).sin());
            most = most.max(strip.next(x as f32).abs() as f64);
        }
        // An evenly bent sound leaves next to nothing standing.
        assert!(most > 0.99 * RAIL && most < 1.02 * RAIL, "{most}");
    }

    #[test]
    fn how_far_it_says_it_reaches_is_how_slowly_its_harmonics_fall() {
        // From the ninth harmonic to the twenty first and on, of a sine
        // that reaches this far up: they fall by at least the rate said.
        for up in [0.4, 0.8, 1.5, 3.0] {
            const N: usize = 8192;
            let harmonic = |h: usize| {
                let sum: f64 = (0..N)
                    .map(|i| {
                        let at = 2.0 * PI * i as f64 / N as f64;
                        amp(up * RAIL * at.sin()) * (h as f64 * at).sin()
                    })
                    .sum();
                (2.0 * sum / N as f64).abs()
            };
            let falls = (PI / (2.0 * reach(up) as f64)).asinh();
            let most = |from: usize| {
                (from..from + 16)
                    .step_by(2)
                    .map(harmonic)
                    .fold(1e-15, f64::max)
            };
            let (near, far) = (most(9), most(41));
            if far > 1e-13 {
                let fell = (near / far).ln() / 32.0;
                assert!(fell > 0.85 * falls, "{up}: {fell}, said {falls}");
            }
        }
    }

    #[test]
    fn with_no_band_turned_the_last_amplifier_is_six_decibels_nearer_its_limit() {
        let nearer = 20.0 * values::between().log10();
        assert!((nearer - 5.96).abs() < 0.02, "{nearer}");
    }
}
