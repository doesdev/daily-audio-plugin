//! A state variable filter (the trapezoidal form, after Zavalishin and
//! Simper): low, band and high outputs at once from one pass, stable
//! while its cutoff is moved every sample.
//!
//! What it keeps between samples it keeps in doubles. With a low
//! corner at a high rate each step adds very little to a memory that
//! is large beside it, and in singles the rounding of that was 111 dB
//! under the sound at its worst (a 100 Hz corner at 192 kHz). In
//! doubles it is under what a sample going out can hold
//! (`docs/quality.md`, "Doubles").

use crate::TINY;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SvfOut {
    pub low: f32,
    pub band: f32,
    pub high: f32,
}

#[derive(Debug, Clone, Copy)]
pub struct Svf {
    rate: f32,
    g: f64,
    k: f64,
    ic1: f64,
    ic2: f64,
}

impl Svf {
    pub fn new(rate: f32) -> Self {
        let mut svf = Self {
            rate,
            g: 0.0,
            k: 0.0,
            ic1: 0.0,
            ic2: 0.0,
        };
        svf.set(1000.0, 0.707);
        svf
    }

    /// Cutoff in Hz, held under Nyquist, and resonance as Q.
    pub fn set(&mut self, hz: f32, q: f32) {
        let hz = hz.clamp(10.0, self.rate * 0.49);
        self.g = (std::f64::consts::PI * hz as f64 / self.rate as f64).tan();
        self.k = 1.0 / q.max(0.05) as f64;
    }

    /// Tells it a new rate. What it holds is kept; `set` it again
    /// for the cutoff to be right there.
    pub fn retune(&mut self, rate: f32) {
        self.rate = rate;
    }

    pub fn reset(&mut self) {
        self.ic1 = 0.0;
        self.ic2 = 0.0;
    }

    #[inline]
    pub fn next(&mut self, x: f32) -> SvfOut {
        let x = x as f64;
        let a1 = 1.0 / (1.0 + self.g * (self.g + self.k));
        let a2 = self.g * a1;
        let a3 = self.g * a2;
        let v3 = x - self.ic2;
        let v1 = a1 * self.ic1 + a2 * v3;
        let v2 = self.ic2 + a2 * self.ic1 + a3 * v3;
        self.ic1 = 2.0 * v1 - self.ic1 + TINY as f64;
        self.ic2 = 2.0 * v2 - self.ic2 + TINY as f64;
        SvfOut {
            low: v2 as f32,
            band: v1 as f32,
            high: (x - self.k * v1 - v2) as f32,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::f32::consts::PI;

    // The steady level of each output for a sine at `hz`.
    fn levels(cutoff: f32, hz: f32) -> SvfOut {
        let rate = 48_000.0;
        let mut svf = Svf::new(rate);
        svf.set(cutoff, 0.707);
        let mut peak = SvfOut {
            low: 0.0,
            band: 0.0,
            high: 0.0,
        };
        for i in 0..rate as usize {
            let out = svf.next((2.0 * PI * hz * i as f32 / rate).sin());
            if i > rate as usize / 2 {
                peak.low = peak.low.max(out.low.abs());
                peak.band = peak.band.max(out.band.abs());
                peak.high = peak.high.max(out.high.abs());
            }
        }
        peak
    }

    #[test]
    fn each_output_passes_its_own_side_of_the_cutoff() {
        let below = levels(1000.0, 100.0);
        let above = levels(1000.0, 10_000.0);
        let at = levels(1000.0, 1000.0);

        assert!(below.low > 0.98 && below.high < 0.02, "{below:?}");
        assert!(above.high > 0.98 && above.low < 0.02, "{above:?}");
        // Butterworth: 3 dB down at the cutoff, either way.
        assert!((at.low - 0.707).abs() < 0.01, "{at:?}");
        assert!((at.high - 0.707).abs() < 0.01, "{at:?}");
        assert!(at.band > below.band && at.band > above.band);
    }

    #[test]
    fn stays_finite_swept_hard_with_high_resonance() {
        let mut svf = Svf::new(44_100.0);
        let mut seed = 1u32;
        let mut worst = 0.0f32;
        for i in 0..44_100 {
            seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            let x = seed as f32 / u32::MAX as f32 - 0.5;
            svf.set(20.0 + 20_000.0 * ((i % 97) as f32 / 97.0), 20.0);
            let out = svf.next(x);
            worst = worst.max(out.low.abs()).max(out.high.abs());
        }

        assert!(worst.is_finite() && worst < 100.0, "{worst}");
        svf.reset();
        assert!(svf.next(0.0).low.abs() < 1e-12);
    }
}

#[cfg(test)]
mod floor {
    use super::*;

    // The same sums with nothing rounded on the way, to measure the
    // filter against.
    fn twin(rate: f64, hz: f64, q: f64, xs: &[f32]) -> Vec<(f64, f64)> {
        let g = (std::f64::consts::PI * hz / rate).tan();
        let k = 1.0 / q;
        let (mut ic1, mut ic2) = (0.0f64, 0.0f64);
        xs.iter()
            .map(|x| {
                let x = *x as f64;
                let a1 = 1.0 / (1.0 + g * (g + k));
                let a2 = g * a1;
                let a3 = g * a2;
                let v3 = x - ic2;
                let v1 = a1 * ic1 + a2 * v3;
                let v2 = ic2 + a2 * ic1 + a3 * v3;
                ic1 = 2.0 * v1 - ic1;
                ic2 = 2.0 * v2 - ic2;
                (v2, x - k * v1 - v2)
            })
            .collect()
    }

    #[test]
    fn a_low_corner_at_a_high_rate_is_still_the_filter_to_what_a_sample_holds() {
        // Kept in singles this was off by as much as -111 dB (a
        // 100 Hz corner at 192 kHz), and by -103 dB once the corner
        // itself was rounded to a single.
        for rate in [48_000.0f32, 192_000.0, 768_000.0] {
            for hz in [20.0f32, 100.0, 1000.0, 8000.0] {
                let n = (rate * 2.0) as usize;
                let xs: Vec<f32> = (0..n)
                    .map(|i| {
                        let t = i as f32 / rate;
                        0.4 * (std::f32::consts::TAU * 55.0 * t).sin()
                            + 0.4 * (std::f32::consts::TAU * 1234.0 * t).sin()
                    })
                    .collect();
                let mut svf = Svf::new(rate);
                svf.set(hz, 0.707);
                let want = twin(rate as f64, hz as f64, 0.707, &xs);
                let mut off = 0.0f64;
                for (i, (x, (low, high))) in xs.iter().zip(&want).enumerate() {
                    let out = svf.next(*x);
                    if i > n / 2 {
                        off = off
                            .max((out.low as f64 - low).abs())
                            .max((out.high as f64 - high).abs());
                    }
                }
                let db = 20.0 * (off / 0.8).max(1e-12).log10();
                assert!(db < -140.0, "{rate} Hz, corner {hz}: off by {db:.0} dB");
            }
        }
    }
}
