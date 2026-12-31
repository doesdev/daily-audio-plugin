//! How much power a sound has in each third of an octave, in what its two
//! sides share and in what differs between them: what a gain worked out
//! from an equaliser's bands goes by where it goes by one sound
//! (`kit_dsp::EqMakeUp::goes_by`).
//!
//! `pitches` says how loud the loudest thing at a pitch is, which is what
//! an eye wants, and a hiss reads lower there than it is loud. This is all
//! there is in each third added up, so the thirds of a sound come to the
//! sound.

use crate::fft::Fft;

/// How many thirds of an octave, the first round 25 Hz and the last round
/// 20 kHz.
pub const THIRDS: usize = 30;
/// What a third with nothing in it is given, in tenths of a dB.
pub const NONE: i32 = -1400;

struct Plan {
    rate: f32,
    size: usize,
    fft: Fft,
    window: Vec<f32>,
    // Where each third begins, in steps of the transform, and the last ends.
    edges: Vec<f64>,
}

/// Made once and kept: its tables are for one rate and length at a time.
#[derive(Default)]
pub struct Thirds {
    plan: Option<Plan>,
    re: Vec<f32>,
    im: Vec<f32>,
}

impl Plan {
    fn new(rate: f32, size: usize) -> Self {
        let turn = std::f64::consts::TAU / size as f64;
        let per = rate as f64 / size as f64;
        let edge = |k: usize| 1000.0 * 2f64.powf((k as f64 - 16.5) / 3.0);
        Self {
            rate,
            size,
            fft: Fft::new(size),
            window: (0..size)
                .map(|i| (0.5 - 0.5 * (turn * i as f64).cos()) as f32)
                .collect(),
            // Nothing is read past what the rate can carry.
            edges: (0..=THIRDS)
                .map(|k| (edge(k) / per).min(size as f64 * 0.5))
                .collect(),
        }
    }
}

impl Thirds {
    /// The mean square of the middle and of the sides of `left` and `right`
    /// in each third, in tenths of a dB, from the newest of it as long as a
    /// power of two: a tone at full scale on both sides alike is -3 dB in
    /// the middle. `NONE` where there is nothing.
    pub fn of(&mut self, rate: f32, left: &[f32], right: &[f32]) -> [Vec<i32>; 2] {
        let heard = left.len().min(right.len());
        if heard < 2 || rate.is_nan() || rate <= 0.0 {
            return [vec![NONE; THIRDS], vec![NONE; THIRDS]];
        }
        let size = 1usize << heard.ilog2();
        let stands = |plan: &Plan| plan.rate == rate && plan.size == size;
        if !self.plan.as_ref().is_some_and(stands) {
            self.plan = Some(Plan::new(rate, size));
        }
        let Some(plan) = &self.plan else {
            return Default::default();
        };
        self.re.resize(size, 0.0);
        self.im.resize(size, 0.0);
        let newest = |sound: &[f32], i: usize| sound[sound.len() - size + i];
        for (i, w) in plan.window.iter().enumerate() {
            let (l, r) = (newest(left, i), newest(right, i));
            let at = plan.fft.place(i);
            (self.re[at], self.im[at]) = (0.5 * (l + r) * w, 0.5 * (l - r) * w);
        }
        plan.fft.run(&mut self.re, &mut self.im);
        // The two went in as one number's two parts and are taken apart
        // again. The window lets three eighths of the power through, and
        // half of it is in the steps past the middle.
        let whole = 2.0 / (0.375 * (size as f64).powi(2));
        let power = |k: usize| -> [f64; 2] {
            let (a, b) = (k % size, (size - k) % size);
            let [ar, ai, br, bi] = [self.re[a], self.im[a], self.re[b], self.im[b]].map(f64::from);
            let mid = (ar + br).powi(2) + (ai - bi).powi(2);
            let side = (ai + bi).powi(2) + (ar - br).powi(2);
            [mid * 0.25 * whole, side * 0.25 * whole]
        };
        let mut told = [Vec::with_capacity(THIRDS), Vec::with_capacity(THIRDS)];
        for edge in plan.edges.windows(2) {
            let (from, to) = (edge[0], edge[1]);
            let mut sums = [0.0; 2];
            // A step is as wide as itself, half either side: one an edge
            // goes through is shared between the thirds it parts.
            for k in from.round() as usize..=to.round() as usize {
                let share = (to.min(k as f64 + 0.5) - from.max(k as f64 - 0.5)).max(0.0);
                for (sum, power) in sums.iter_mut().zip(power(k)) {
                    *sum += share * power;
                }
            }
            for (told, sum) in told.iter_mut().zip(sums) {
                let db = 100.0 * sum.max(1e-30).log10();
                told.push((db.round() as i32).max(NONE));
            }
        }
        told
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use kit::long_for;

    fn power(levels: &[i32]) -> f64 {
        levels.iter().map(|&db| 10f64.powf(db as f64 / 100.0)).sum()
    }

    #[test]
    fn a_tone_is_all_in_its_own_third_and_its_own_half() {
        for rate in [44_100.0f32, 48_000.0, 96_000.0] {
            for (hz, third) in [(31.5, 1), (100.0, 6), (1000.0, 16), (8000.0, 25)] {
                let turn = std::f64::consts::TAU * hz / rate as f64;
                let tone: Vec<f32> = (0..long_for(rate))
                    .map(|i| (turn * i as f64).sin() as f32)
                    .collect();
                let other: Vec<f32> = tone.iter().map(|x| -x).collect();
                let mut thirds = Thirds::default();
                for (half, right) in [(0, &tone), (1, &other)] {
                    let told = thirds.of(rate, &tone, right);
                    // A sine's mean square is a half.
                    let level = told[half][third] as f64 / 10.0;
                    assert!((level + 3.01).abs() < 0.5, "{hz} at {rate}: {level}");
                    let all = 10.0 * power(&told[half]).log10();
                    assert!((all + 3.01).abs() < 0.15, "{hz} at {rate}: {all}");
                    assert!(told[1 - half].iter().all(|&db| db < -900));
                }
            }
        }
    }

    #[test]
    fn a_hiss_comes_to_as_much_as_it_is_however_long_it_is_read() {
        let mut seed = 7u32;
        let mut next = || {
            seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            (seed >> 8) as f32 / 8_388_608.0 - 1.0
        };
        let left: Vec<f32> = (0..16_384).map(|_| next() * 0.5).collect();
        let right: Vec<f32> = (0..16_384).map(|_| next() * 0.5).collect();
        let mut thirds = Thirds::default();
        for size in [4096, 16_384] {
            let told = thirds.of(48_000.0, &left[..size], &right[..size]);
            // Each side is a twelfth of its width squared, and half of that
            // is in the middle. The thirds stop at 22.4 kHz of 24.
            let want = 10.0 * (1.0f64 / 12.0 * 0.5 * 22.4 / 24.0).log10();
            for half in &told {
                let got = 10.0 * power(half).log10();
                assert!((got - want).abs() < 0.4, "{size}: {got}, not {want}");
            }
        }
    }

    #[test]
    fn nothing_heard_is_nothing_in_every_third() {
        let none = vec![NONE; THIRDS];
        let mut thirds = Thirds::default();
        assert_eq!(thirds.of(48_000.0, &[], &[]), [none.clone(), none.clone()]);
        assert_eq!(
            thirds.of(48_000.0, &[0.0; 4096], &[0.0; 4096]),
            [none.clone(), none]
        );
    }
}
