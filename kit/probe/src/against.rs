//! What went in against what came out, while anything at all plays.
//!
//! The two are cut into long overlapping pieces, and for each pitch
//! three things are kept, the older the fainter: how strong it was
//! going in, how strong coming out, and how much the two move together.
//! From those come the gain and the phase; how sure they are (how much
//! of what comes out follows from what went in); and the rest, which is
//! what was added: harmonics, noise, a neighbour's echo, a level that
//! moved.

use crate::{POINTS, bins, point_hz, power_db, wrapped};
use kit_dsp::Fft;
use std::sync::Arc;

/// A piece, in frames: a third of a second at 48 kHz, for a bin every
/// 3 Hz.
const SIZE: usize = 16_384;
const STEP: usize = SIZE / 4;
// Under this going in there is nothing to compare with.
const QUIET: f64 = 1e-11;

/// One side of it, at each of the kit's points.
#[derive(Debug, Clone, PartialEq)]
pub struct Curve {
    /// How much louder each pitch comes out, in dB.
    pub gain_db: Vec<f32>,
    /// How far it is turned, in degrees, with the lateness taken out.
    pub phase: Vec<f32>,
    /// From 0 to 1: how much of what came out follows from what went
    /// in, as the same thing done to it all along.
    pub sure: Vec<f32>,
    pub before_db: Vec<f32>,
    pub after_db: Vec<f32>,
    /// What came out and does not follow, in dB.
    pub added_db: Vec<f32>,
}

#[derive(Clone)]
struct Kept {
    before: Vec<f64>,
    after: Vec<f64>,
    // The two together, as a complex number.
    re: Vec<f64>,
    im: Vec<f64>,
}

/// Two pairs of sounds held against each other: left and right, or
/// middle and sides.
pub struct Against {
    rate: f64,
    fft: Arc<Fft>,
    window: Vec<f64>,
    // The last of each: before and after of the first pair, then of
    // the second.
    held: [Vec<f64>; 4],
    at: usize,
    due: usize,
    kept: [Kept; 2],
    // How much of the average there is yet, and how much is kept of it
    // from one piece to the next.
    weight: f64,
    fades: f64,
}

impl Against {
    /// `seconds` is about how far back it looks.
    pub fn new(rate: f64, seconds: f64) -> Self {
        let none = || vec![0.0; SIZE / 2 + 1];
        let kept = Kept {
            before: none(),
            after: none(),
            re: none(),
            im: none(),
        };
        let mut out = Self {
            rate,
            fft: Arc::new(Fft::new(SIZE)),
            window: (0..SIZE)
                .map(|i| 0.5 - 0.5 * (i as f64 * std::f64::consts::TAU / SIZE as f64).cos())
                .collect(),
            held: std::array::from_fn(|_| vec![0.0; SIZE]),
            at: 0,
            due: SIZE,
            kept: [kept.clone(), kept],
            weight: 0.0,
            fades: 0.0,
        };
        out.look_back(seconds);
        out
    }

    pub fn look_back(&mut self, seconds: f64) {
        self.fades = (-(STEP as f64) / (self.rate * seconds.max(0.05))).exp();
    }

    /// Starts again from nothing.
    pub fn reset(&mut self) {
        self.at = 0;
        self.due = SIZE;
        self.weight = 0.0;
        for kept in &mut self.kept {
            for of in [
                &mut kept.before,
                &mut kept.after,
                &mut kept.re,
                &mut kept.im,
            ] {
                of.fill(0.0);
            }
        }
    }

    /// How many pieces the average is worth: under two there is no
    /// telling what is sure from what is not.
    pub fn pieces(&self) -> f64 {
        self.weight
    }

    /// One frame: what went in, and what came of that same frame.
    pub fn next(&mut self, before: [f32; 2], after: [f32; 2]) {
        let frame = [before[0], after[0], before[1], after[1]];
        for (held, x) in self.held.iter_mut().zip(frame) {
            held[self.at] = x as f64;
        }
        self.at = (self.at + 1) % SIZE;
        self.due -= 1;
        if self.due == 0 {
            self.due = STEP;
            self.turn();
        }
    }

    fn turn(&mut self) {
        self.weight = self.weight * self.fades + 1.0;
        for (pair, kept) in self.kept.iter_mut().enumerate() {
            // Before and after through one transform, as the two parts
            // of a complex sound, and told apart afterwards.
            let piece = |k: usize| -> Vec<f64> {
                (0..SIZE)
                    .map(|i| self.held[2 * pair + k][(self.at + i) % SIZE] * self.window[i])
                    .collect()
            };
            let (mut re, mut im) = (piece(0), piece(1));
            self.fft.run(&mut re, &mut im, false);
            for k in 0..=SIZE / 2 {
                let m = (SIZE - k) % SIZE;
                let (xr, xi) = ((re[k] + re[m]) * 0.5, (im[k] - im[m]) * 0.5);
                let (yr, yi) = ((im[k] + im[m]) * 0.5, (re[m] - re[k]) * 0.5);
                let keep = |to: &mut f64, x: f64| *to = *to * self.fades + x;
                keep(&mut kept.before[k], xr * xr + xi * xi);
                keep(&mut kept.after[k], yr * yr + yi * yi);
                keep(&mut kept.re[k], yr * xr + yi * xi);
                keep(&mut kept.im[k], yi * xr - yr * xi);
            }
        }
    }

    /// Where it stands. `late` is by how much of a frame what came out
    /// is behind the frames it was given beside.
    pub fn read(&self, late: f64) -> [Curve; 2] {
        let hz_per_bin = self.rate / SIZE as f64;
        // A full scale sine is nought dB: Hann passes 3/8 of a power.
        let scale = 1.0 / (self.weight.max(1.0) * (SIZE as f64 / 4.0).powi(2));
        let pieces = self.weight.max(1.0);
        std::array::from_fn(|pair| {
            let kept = &self.kept[pair];
            let mut curve = Curve {
                gain_db: Vec::with_capacity(POINTS),
                phase: Vec::with_capacity(POINTS),
                sure: Vec::with_capacity(POINTS),
                before_db: Vec::with_capacity(POINTS),
                after_db: Vec::with_capacity(POINTS),
                added_db: Vec::with_capacity(POINTS),
            };
            for k in 0..POINTS {
                let (from, to) = bins(k, hz_per_bin, SIZE / 2);
                let count = (to - from + 1) as f64;
                let sum = |of: &[f64]| of[from..=to].iter().sum::<f64>();
                let (before, after) = (sum(&kept.before), sum(&kept.after));
                // Turned back by the part of a frame it is late, so
                // that bins side by side add up and do not cancel.
                let (mut re, mut im) = (0.0, 0.0);
                let mut alike = 0.0;
                for b in from..=to {
                    let turn = std::f64::consts::TAU * b as f64 / SIZE as f64 * late;
                    let (sin, cos) = turn.sin_cos();
                    re += kept.re[b] * cos - kept.im[b] * sin;
                    im += kept.re[b] * sin + kept.im[b] * cos;
                    let both = kept.re[b].powi(2) + kept.im[b].powi(2);
                    alike += both / kept.before[b].max(1e-30);
                }
                let heard = before * scale / count > QUIET;
                // What follows from what went in, bin by bin. A few
                // pieces of anything look alike by chance: that much is
                // taken off.
                let raw = (alike / after.max(1e-30)).min(1.0);
                let by_chance = 1.0 / pieces;
                let sure = match pieces >= 2.0 && heard {
                    true => ((raw - by_chance) / (1.0 - by_chance)).clamp(0.0, 1.0),
                    false => 0.0,
                };
                let gain = (re * re + im * im) / (before * before).max(1e-60);
                curve.gain_db.push(match heard {
                    true => power_db(gain) as f32,
                    false => 0.0,
                });
                curve.phase.push(wrapped(im.atan2(re).to_degrees()) as f32);
                curve.sure.push(sure as f32);
                curve.before_db.push(power_db(before * scale) as f32);
                curve.after_db.push(power_db(after * scale) as f32);
                let added = match heard {
                    true => after * (1.0 - sure),
                    false => after,
                };
                curve.added_db.push(power_db(added * scale) as f32);
            }
            curve
        })
    }

    /// The pitch each place in a curve is at.
    pub fn hz(k: usize) -> f64 {
        point_hz(k)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{made, point_of};

    const RATE: f64 = 48_000.0;

    // Seconds of noise through something, held against itself.
    fn through(seconds: f64, mut with: impl FnMut(f64, f64) -> [f64; 2]) -> Against {
        let mut against = Against::new(RATE, 2.0);
        let mut noise = made::noise(11);
        for _ in 0..(seconds * RATE) as usize {
            let (l, r) = (noise() * 0.3, noise() * 0.3);
            let [a, b] = with(l, r);
            against.next([l as f32, r as f32], [a as f32, b as f32]);
        }
        against
    }

    #[test]
    fn a_filter_is_read_from_noise_as_it_is_on_paper() {
        let mut dark = made::lowpass(1000.0, RATE);
        let against = through(6.0, |l, r| [dark(l), r * 0.5]);
        let [left, right] = against.read(0.0);
        for hz in [40.0, 100.0, 400.0, 1000.0, 3000.0, 10_000.0] {
            let k = point_of(hz);
            let (db, phase) = made::lowpass_says(1000.0, RATE, point_hz(k));
            assert!((left.gain_db[k] as f64 - db).abs() < 0.3, "{hz}: {db}");
            assert!((left.phase[k] as f64 - phase).abs() < 2.0, "{hz}: {phase}");
            assert!(left.sure[k] > 0.98, "{hz}: {}", left.sure[k]);
            assert!((right.gain_db[k] + 6.02).abs() < 0.05, "{hz}");
            assert!(right.phase[k].abs() < 0.5);
        }
    }

    #[test]
    fn what_was_added_is_told_from_what_was_changed() {
        // The same noise and, 20 dB under it, another.
        let mut other = made::noise(999);
        let against = through(8.0, |l, r| [l + other() * 0.03, r]);
        let [left, right] = against.read(0.0);
        for hz in [100.0, 1000.0, 8000.0] {
            let k = point_of(hz);
            let under = left.added_db[k] - left.after_db[k];
            assert!((under + 20.0).abs() < 3.0, "{hz}: {under}");
            assert!(left.sure[k] > 0.97 && left.gain_db[k].abs() < 0.4);
            assert!(right.added_db[k] < right.after_db[k] - 60.0);
        }
    }

    #[test]
    fn part_of_a_frame_late_is_not_taken_for_a_turn() {
        // Half way between each frame and the last.
        let mut last = 0.0;
        let against = through(6.0, |l, r| {
            let half = (l + last) * 0.5;
            last = l;
            [half, r]
        });
        let k = point_of(8000.0);
        assert!((against.read(0.0)[0].phase[k] + 30.0).abs() < 1.0);
        assert!(against.read(0.5)[0].phase[k].abs() < 1.0);
    }

    #[test]
    fn where_nothing_went_in_nothing_is_sure() {
        let mut against = Against::new(RATE, 1.0);
        assert!(against.read(0.0)[0].sure.iter().all(|s| *s == 0.0));
        for i in 0..96_000 {
            let x = (i as f64 * 1000.0 * std::f64::consts::TAU / RATE).sin() as f32;
            against.next([x, 0.0], [x, x]);
        }
        let [left, right] = against.read(0.0);
        assert!(left.sure[point_of(1000.0)] > 0.99);
        assert!((left.before_db[point_of(1000.0)]).abs() < 2.0, "full scale");
        assert_eq!(left.sure[point_of(5000.0)], 0.0);
        assert!(right.sure.iter().all(|s| *s == 0.0));
        against.reset();
        assert_eq!(against.pieces(), 0.0);
    }
}
