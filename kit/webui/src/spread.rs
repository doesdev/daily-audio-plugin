//! How much of what goes out is on the sides, pitch by pitch: what
//! the Stereo sheet draws under its picture, so bass on the sides is
//! seen where it is and the guard can be put there.
//!
//! Worked out here, off the audio thread, from the last third of a
//! second the scope keeps (`kit::LONG`): a transform of the middle
//! and one of the sides, and for each of `BANDS` steps of pitch from
//! 20 Hz to 20 kHz what share of the sound in it is the sides'. A
//! sound all in the middle is nought, one side alone is a half, and
//! the same sound upside down on one side is all.

use kit::LONG;

/// How many steps of pitch, each the same ratio wide: sixteen to a
/// tenfold, which is about a fifth of an octave each.
pub const BANDS: usize = 48;
const LOWEST_HZ: f64 = 20.0;
const SPAN: f64 = 1000.0;
// Under this there is nothing to share out: 80 dB down, which is
// also above what a loud note spills into the steps far from it.
const FLOOR: f64 = 1e-8;
/// What a step with nothing in it is given.
pub const NOTHING: i32 = -1;

/// What a step too quiet to draw is given by `levels`, in dB.
pub const SILENT: i32 = -120;

pub struct Spread {
    window: Vec<f32>,
    // One turn of the circle in `LONG` steps, for the transform.
    cos: Vec<f32>,
    sin: Vec<f32>,
    re: Vec<f32>,
    im: Vec<f32>,
    mid: Vec<f64>,
}

impl Default for Spread {
    fn default() -> Self {
        let turn = |k: usize| std::f64::consts::TAU * k as f64 / LONG as f64;
        Self {
            // Hann: a note between two steps of the transform does
            // not spill far.
            window: (0..LONG)
                .map(|k| (0.5 - 0.5 * turn(k).cos()) as f32)
                .collect(),
            cos: (0..LONG / 2).map(|k| turn(k).cos() as f32).collect(),
            sin: (0..LONG / 2).map(|k| turn(k).sin() as f32).collect(),
            re: vec![0.0; LONG],
            im: vec![0.0; LONG],
            mid: vec![0.0; LONG / 2],
        }
    }
}

impl Spread {
    /// The sides' share at each step of pitch, in thousandths, into
    /// `shares`: `NOTHING` where there is no sound to share out or
    /// the step is above what the rate can carry. All `NOTHING` until
    /// `LONG` samples have been heard. `output` is the mean of the
    /// two channels and `apart` half their difference.
    pub fn of(&mut self, rate: f32, output: &[f32], apart: &[f32], shares: &mut Vec<i32>) {
        shares.clear();
        if output.len() < LONG || apart.len() < LONG || rate <= 0.0 {
            shares.resize(BANDS, NOTHING);
            return;
        }
        self.power(&output[output.len() - LONG..]);
        for (kept, (re, im)) in self.mid.iter_mut().zip(self.re.iter().zip(&self.im)) {
            *kept = (*re as f64).powi(2) + (*im as f64).powi(2);
        }
        self.power(&apart[apart.len() - LONG..]);
        // A full-scale note comes out of the windowed transform as a
        // quarter of the window's sum, squared.
        let whole = (LONG as f64 * 0.25).powi(2);
        let step = rate as f64 / LONG as f64;
        shares.extend((0..BANDS).map(|band| {
            let edge = |k: usize| LOWEST_HZ * SPAN.powf(k as f64 / BANDS as f64);
            let from = (edge(band) / step).round() as usize;
            let to = ((edge(band + 1) / step).round() as usize).max(from + 1);
            if to > LONG / 2 {
                return NOTHING;
            }
            let (mut mid, mut side) = (0.0, 0.0);
            for k in from..to {
                mid += self.mid[k];
                side += (self.re[k] as f64).powi(2) + (self.im[k] as f64).powi(2);
            }
            match (mid + side) / whole > FLOOR {
                true => (1000.0 * side / (mid + side)).round() as i32,
                false => NOTHING,
            }
        }));
    }

    /// How loud `sound` is at each step of pitch, in whole dB under
    /// full scale, into `levels`: a full note alone in its step is
    /// nought. `SILENT` where there is nothing, the step is above
    /// what the rate can carry, or `LONG` samples have not been
    /// heard. For the Sidechain sheet's picture of what is followed.
    pub fn levels(&mut self, rate: f32, sound: &[f32], levels: &mut Vec<i32>) {
        levels.clear();
        if sound.len() < LONG || rate <= 0.0 {
            levels.resize(BANDS, SILENT);
            return;
        }
        self.power(&sound[sound.len() - LONG..]);
        // A note's power is spread over the steps of the transform
        // beside it, half as much again as at its peak, by the window.
        let whole = (LONG as f64 * 0.25).powi(2) * 1.5;
        let step = rate as f64 / LONG as f64;
        levels.extend((0..BANDS).map(|band| {
            let edge = |k: usize| LOWEST_HZ * SPAN.powf(k as f64 / BANDS as f64);
            let from = (edge(band) / step).round() as usize;
            let to = ((edge(band + 1) / step).round() as usize).max(from + 1);
            if to > LONG / 2 {
                return SILENT;
            }
            let power: f64 = (from..to)
                .map(|k| (self.re[k] as f64).powi(2) + (self.im[k] as f64).powi(2))
                .sum();
            let db = 10.0 * (power / whole).max(1e-30).log10();
            (db.round() as i32).max(SILENT)
        }));
    }

    // The windowed transform of `sound` into `re` and `im`.
    fn power(&mut self, sound: &[f32]) {
        let bits = LONG.trailing_zeros();
        for (k, (x, w)) in sound.iter().zip(&self.window).enumerate() {
            self.re[k.reverse_bits() >> (usize::BITS - bits)] = x * w;
        }
        self.im.fill(0.0);
        let mut half = 1;
        while half < LONG {
            let stride = LONG / (2 * half);
            for start in (0..LONG).step_by(2 * half) {
                for k in 0..half {
                    let (cos, sin) = (self.cos[k * stride], -self.sin[k * stride]);
                    let (a, b) = (start + k, start + k + half);
                    let x = self.re[b] * cos - self.im[b] * sin;
                    let y = self.re[b] * sin + self.im[b] * cos;
                    (self.re[b], self.im[b]) = (self.re[a] - x, self.im[a] - y);
                    (self.re[a], self.im[a]) = (self.re[a] + x, self.im[a] + y);
                }
            }
            half *= 2;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // Which step of pitch a note falls in.
    fn band(hz: f64) -> usize {
        ((hz / LOWEST_HZ).ln() / SPAN.ln() * BANDS as f64) as usize
    }

    fn tone(hz: f32, level: f32, rate: f32) -> Vec<f32> {
        (0..LONG)
            .map(|i| level * (std::f32::consts::TAU * hz * i as f32 / rate).sin())
            .collect()
    }

    fn add(a: &[f32], b: &[f32]) -> Vec<f32> {
        a.iter().zip(b).map(|(a, b)| a + b).collect()
    }

    #[test]
    fn a_note_is_as_loud_as_it_is_in_its_own_step_and_silent_elsewhere() {
        let mut spread = Spread::default();
        let mut levels = Vec::new();
        for rate in [44_100.0, 48_000.0, 96_000.0] {
            let sound = add(&tone(100.0, 0.5, rate), &tone(3000.0, 0.05, rate));
            spread.levels(rate, &sound, &mut levels);
            assert_eq!(levels.len(), BANDS);
            // Half of full scale is 6 dB under, a twentieth 26.
            assert!((levels[band(100.0)] + 6).abs() <= 1, "{rate}: {levels:?}");
            assert!((levels[band(3000.0)] + 26).abs() <= 1, "{rate}: {levels:?}");
            assert!(levels[band(700.0)] < -90, "{rate}: {levels:?}");
        }
        // Too little heard to say, and the steps a rate cannot carry.
        spread.levels(48_000.0, &[0.5; 100], &mut levels);
        assert!(levels.iter().all(|v| *v == SILENT));
        spread.levels(22_050.0, &tone(100.0, 0.5, 22_050.0), &mut levels);
        assert_eq!(levels[BANDS - 1], SILENT);
    }

    #[test]
    fn each_pitch_is_shared_between_the_middle_and_the_sides() {
        for rate in [44_100.0, 48_000.0, 192_000.0] {
            // Bass in the middle, a note at 1 kHz on the sides alone,
            // and one at 5 kHz three parts middle to one part sides
            // by level, which is nine to one by power.
            let mid = add(&tone(60.0, 0.5, rate), &tone(5000.0, 0.3, rate));
            let side = add(&tone(1000.0, 0.2, rate), &tone(5000.0, 0.1, rate));
            let mut shares = Vec::new();
            Spread::default().of(rate, &mid, &side, &mut shares);
            assert_eq!(shares.len(), BANDS);
            assert!(shares[band(60.0)] <= 1, "{rate}: {shares:?}");
            assert!(shares[band(1000.0)] >= 999, "{rate}: {shares:?}");
            assert!(
                (shares[band(5000.0)] - 100).abs() <= 2,
                "{rate}: {shares:?}"
            );
            // Where nothing sounds there is nothing to share out.
            assert_eq!(shares[band(300.0)], NOTHING, "{rate}");
            assert_eq!(shares[band(15_000.0)], NOTHING, "{rate}");
        }
    }

    #[test]
    fn low_notes_a_few_hertz_apart_are_told_apart() {
        // 40 Hz in the middle and 50 Hz on the sides: two steps of
        // pitch apart, and each is seen for what it is. This is what
        // the third of a second is kept for.
        let rate = 48_000.0;
        let mut shares = Vec::new();
        let (mid, side) = (tone(40.0, 0.5, rate), tone(50.0, 0.5, rate));
        Spread::default().of(rate, &mid, &side, &mut shares);
        assert!(band(40.0) != band(50.0));
        assert!(shares[band(40.0)] < 20, "{shares:?}");
        assert!(shares[band(50.0)] > 980, "{shares:?}");
    }

    #[test]
    fn nothing_is_said_of_silence_or_of_too_little_sound_or_past_the_rate() {
        let mut shares = Vec::new();
        let mut spread = Spread::default();
        spread.of(48_000.0, &vec![0.0; LONG], &vec![0.0; LONG], &mut shares);
        assert_eq!(shares, [NOTHING; BANDS]);
        let short = tone(1000.0, 0.5, 48_000.0)[..LONG - 1].to_vec();
        spread.of(48_000.0, &short, &short, &mut shares);
        assert_eq!(shares, [NOTHING; BANDS]);
        // At 22.05 kHz a rate of 44.1 carries nothing above 11 kHz or
        // so in these terms: the top steps are left out, not guessed.
        let hiss: Vec<f32> = (0..LONG)
            .map(|i| ((i * 7919) % 1000) as f32 / 1000.0 - 0.5)
            .collect();
        spread.of(22_050.0, &hiss, &hiss, &mut shares);
        assert_eq!(shares[BANDS - 1], NOTHING);
        assert!(shares[band(1000.0)] >= 0);
    }
}
