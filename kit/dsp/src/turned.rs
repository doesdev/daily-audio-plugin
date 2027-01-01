//! A sound and the same sound a quarter of a turn behind it at every
//! pitch. Put on the sides, opposite on the two, a quarter turn adds
//! as much to the left as to the right, whatever the pitch: neither
//! side is coloured and neither is louder.
//!
//! Nothing can be a quarter turn behind a sound at every pitch without
//! waiting for it, so both are turned: each goes through a row of short
//! all-passes, and it is between the rows that the quarter turn is. The
//! sound is as loud as it was at every pitch, in mono too.

use std::f64::consts::PI;

/// All-passes in each of the two rows.
const EACH: usize = 12;
/// The lowest pitch it holds from, and how far up what the rate has
/// room for.
const LOWEST_HZ: f64 = 20.0;
const HIGHEST: f64 = 0.45;
// How far past either end of that the rows go on, so that where they
// stop is not heard: in times over, as a logarithm. Further down the two
// sides would be closer yet at 20 Hz, where they are half a decibel
// apart, and what is under hearing would ring on for seconds.
const PAST: [f64; 2] = [2.5, 4.0];

// One first order all-pass, and what it holds.
#[inline]
fn turn(by: f64, held: &mut f64, x: f64) -> f64 {
    let v = x - by * *held;
    let out = by * v + *held;
    *held = v;
    out
}

#[derive(Debug, Clone, Copy)]
pub struct Turned {
    ahead: [f64; EACH],
    behind: [f64; EACH],
    sound: [[f64; EACH]; 2],
    quarter: [f64; EACH],
}

impl Turned {
    pub fn new(rate: f32) -> Self {
        // Corners evenly far apart, in the pitch an all-pass has once it
        // is worked in samples, dealt to the two rows by turns.
        let ends = [LOWEST_HZ / rate as f64, HIGHEST].map(|at| (PI * at).tan().ln());
        let (from, to) = (ends[0] - PAST[0], ends[1] + PAST[1]);
        let corner = |k: usize| {
            let along = k as f64 / (2 * EACH - 1) as f64;
            let t = (from + (to - from) * along).exp();
            (t - 1.0) / (t + 1.0)
        };
        Self {
            ahead: std::array::from_fn(|k| corner(2 * k)),
            behind: std::array::from_fn(|k| corner(2 * k + 1)),
            sound: [[0.0; EACH]; 2],
            quarter: [0.0; EACH],
        }
    }

    pub fn reset(&mut self) {
        self.sound = [[0.0; EACH]; 2];
        self.quarter = [0.0; EACH];
    }

    /// The left and the right of the sound, turned alike.
    #[inline]
    pub fn sound(&mut self, sides: [f64; 2]) -> [f64; 2] {
        let mut out = sides;
        for (x, held) in out.iter_mut().zip(&mut self.sound) {
            *x = self
                .behind
                .iter()
                .zip(held)
                .fold(*x, |x, (by, held)| turn(*by, held, x));
        }
        out
    }

    /// `x` a quarter of a turn from where `sound` has it.
    #[inline]
    pub fn quarter(&mut self, x: f64) -> f64 {
        self.ahead
            .iter()
            .zip(&mut self.quarter)
            .fold(x, |x, (by, held)| turn(*by, held, x))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::f64::consts::TAU;

    fn db(x: f64) -> f64 {
        20.0 * x.log10()
    }

    // How loud each of several sounds made from a tone is, once it has
    // settled, against the tone.
    fn levels<const N: usize>(rate: f32, hz: f64, make: impl Fn(f64, f64) -> [f64; N]) -> [f64; N] {
        let mut turned = Turned::new(rate);
        let from = rate as usize / 2;
        let n = from + (rate as f64 / hz * (0.5 * hz).ceil()).round() as usize;
        let mut sums = [0.0; N];
        for i in 0..n {
            let x = (TAU * hz * i as f64 / rate as f64).sin();
            let [sound, _] = turned.sound([x, x]);
            let out = make(sound, turned.quarter(x));
            if i >= from {
                sums.iter_mut().zip(out).for_each(|(s, y)| *s += y * y);
            }
        }
        sums.map(|s| db((2.0 * s / (n - from) as f64).sqrt()))
    }

    #[test]
    fn the_two_sides_are_as_loud_as_each_other_at_every_pitch() {
        for rate in [44_100.0, 48_000.0, 96_000.0, 192_000.0] {
            for k in 0..=29 {
                let hz = 22.0 * 2f64.powf(k as f64 / 3.0);
                let [left, right] = levels(rate, hz, |m, s| [m + s, m - s]);
                let off = left - right;
                let most = if hz < 60.0 { 0.5 } else { 0.2 };
                assert!(off.abs() < most, "{rate}, {hz:.0} Hz: {off:.3} dB apart");
                assert!((left - 3.01).abs() < most, "{rate}, {hz:.0} Hz: {left:.3}");
            }
        }
    }

    #[test]
    fn in_mono_every_pitch_is_as_loud_as_it_came() {
        for hz in [25.0, 110.0, 1_000.0, 7_000.0, 19_000.0] {
            let [mono] = levels(48_000.0, hz, |m, s| [0.5 * ((m + s) + (m - s))]);
            assert!(mono.abs() < 0.01, "{hz} Hz: {mono} dB");
        }
    }

    #[test]
    fn left_and_right_are_turned_alike() {
        let mut turned = Turned::new(48_000.0);
        for i in 0..4_800 {
            let x = (i as f64 * 0.37).sin();
            let [left, right] = turned.sound([x, -x]);
            assert_eq!(left, -right);
        }
    }
}
