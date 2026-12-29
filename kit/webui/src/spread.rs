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
//!
//! From the same two transforms, for each of `WIDE` bands, how alike
//! the left and the right are and which is the louder.

use crate::fft::Fft;
use kit::{LONG, MOST_LEANS};

/// How many steps of pitch, each the same ratio wide: sixteen to a
/// tenfold, which is about a fifth of an octave each.
pub const BANDS: usize = 48;
/// How many bands the two sides are told apart in: the same pitches in
/// five equal parts, with borders near 80, 320, 1,260 and 5,020 Hz,
/// until the page moves them (`kit::Scope::part`). A step is too narrow for it: in the lowest there is one line of the
/// transform, and any one line of two sounds is alike or is not.
pub const WIDE: usize = 5;
const LOWEST_HZ: f64 = 20.0;
const SPAN: f64 = 1000.0;
// Under this there is nothing to share out: 80 dB down, which is
// also above what a loud note spills into the steps far from it.
const FLOOR: f64 = 1e-8;
/// What one of those bands says: how alike the left and the right are,
/// as `Scope::alike` has it, and how much louder the right is in dB, as
/// `Scope::leans` has it. None where there is no sound to say it of.
pub type Band = Option<[f32; 2]>;
/// What a step with nothing in it is given.
pub const NOTHING: i32 = -1;

/// What a step too quiet to draw is given by `levels`, in dB.
pub const SILENT: i32 = -120;

pub struct Spread {
    window: Vec<f32>,
    fft: Fft,
    re: Vec<f32>,
    im: Vec<f32>,
    // The middle's transform, kept while the sides' is worked out.
    mid: Vec<[f64; 2]>,
    bands: [Band; WIDE],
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
            fft: Fft::new(LONG),
            re: vec![0.0; LONG],
            im: vec![0.0; LONG],
            mid: vec![[0.0; 2]; LONG / 2],
            bands: [None; WIDE],
        }
    }
}

impl Spread {
    /// The sides' share at each step of pitch, in thousandths, into
    /// `shares`: `NOTHING` where there is no sound to share out or
    /// the step is above what the rate can carry. All `NOTHING` until
    /// `LONG` samples have been heard. `output` is the mean of the
    /// two channels and `apart` half their difference.
    ///
    /// `parted` is where the bands of `bands` part, where they have been
    /// moved.
    pub fn of(
        &mut self,
        rate: f32,
        output: &[f32],
        apart: &[f32],
        parted: Option<[f32; WIDE - 1]>,
        shares: &mut Vec<i32>,
    ) {
        self.bands = [None; WIDE];
        if self.shares(rate, output, apart, shares) {
            self.tell_apart(rate, parted);
        }
    }

    /// The shares alone, of any middle and sides, and whether there was
    /// enough sound to say.
    pub fn shares(
        &mut self,
        rate: f32,
        output: &[f32],
        apart: &[f32],
        shares: &mut Vec<i32>,
    ) -> bool {
        shares.clear();
        if output.len() < LONG || apart.len() < LONG || rate <= 0.0 {
            shares.resize(BANDS, NOTHING);
            return false;
        }
        self.power(&output[output.len() - LONG..]);
        for (kept, (re, im)) in self.mid.iter_mut().zip(self.re.iter().zip(&self.im)) {
            *kept = [*re as f64, *im as f64];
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
                mid += self.mid[k][0].powi(2) + self.mid[k][1].powi(2);
                side += (self.re[k] as f64).powi(2) + (self.im[k] as f64).powi(2);
            }
            match (mid + side) / whole > FLOOR {
                true => (1000.0 * side / (mid + side)).round() as i32,
                false => NOTHING,
            }
        }));
        true
    }

    // How alike the two sides are in each band and which is the louder,
    // from the two transforms as they stand.
    fn tell_apart(&mut self, rate: f32, parted: Option<[f32; WIDE - 1]>) {
        let whole = (LONG as f64 * 0.25).powi(2);
        let step = rate as f64 / LONG as f64;
        self.bands = std::array::from_fn(|band| {
            let edge = |k: usize| {
                let hz = match parted {
                    Some(borders) if (1..WIDE).contains(&k) => borders[k - 1] as f64,
                    _ => LOWEST_HZ * SPAN.powf(k as f64 / WIDE as f64),
                };
                ((hz / step).round() as usize).min(LONG / 2)
            };
            let (mut mid, mut side, mut both) = (0.0, 0.0, 0.0);
            for k in edge(band)..edge(band + 1) {
                let ([a, b], c, d) = (self.mid[k], self.re[k] as f64, self.im[k] as f64);
                mid += a * a + b * b;
                side += c * c + d * d;
                both += a * c + b * d;
            }
            ((mid + side) / whole > FLOOR).then(|| {
                // The left is the middle and the sides, the right the
                // middle less them. What is less than this of the
                // other is one side alone.
                let least = (mid + side) * 1e-10;
                let left = mid + side + 2.0 * both;
                let right = mid + side - 2.0 * both;
                let alike = match left.min(right) > least {
                    true => (mid - side) / (left * right).sqrt(),
                    false => 0.0,
                };
                let leans = 10.0 * (right.max(least) / left.max(least)).log10();
                [
                    alike.clamp(-1.0, 1.0) as f32,
                    (leans as f32).clamp(-MOST_LEANS, MOST_LEANS),
                ]
            })
        });
    }

    /// What each of the `WIDE` bands says of the sound last given to
    /// `of`.
    pub fn bands(&self) -> &[Band] {
        &self.bands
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
        for (k, (x, w)) in sound.iter().zip(&self.window).enumerate() {
            self.re[self.fft.place(k)] = x * w;
        }
        self.im.fill(0.0);
        self.fft.run(&mut self.re, &mut self.im);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // Which step of pitch a note falls in.
    fn band(hz: f64) -> usize {
        ((hz / LOWEST_HZ).ln() / SPAN.ln() * BANDS as f64) as usize
    }

    // The phase is worked out in doubles: in singles it is rounded
    // by as much as a ten-thousandth of a turn late in the third of a
    // second, which spreads every note as a hiss some 90 dB under it,
    // and a side with nothing on it is then not silent but holds the
    // hiss of the other notes: how much of it reads as alike went past
    // what the test allows on Linux and not on Windows.
    fn tone(hz: f32, level: f32, rate: f32) -> Vec<f32> {
        let turn = std::f64::consts::TAU * hz as f64 / rate as f64;
        (0..LONG)
            .map(|i| level * (turn * i as f64).sin() as f32)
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
            Spread::default().of(rate, &mid, &side, None, &mut shares);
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
    fn each_band_says_how_alike_the_sides_are_and_which_is_louder() {
        for rate in [44_100.0, 48_000.0, 192_000.0] {
            // A note a band, each as [left, right]: the same on both;
            // half as loud on the right; the right upside down; the
            // left alone; and nothing at all in the last.
            let notes = [
                (45.0, [0.2, 0.2], [1.0, 0.0]),
                (150.0, [0.2, 0.1], [1.0, -6.02]),
                (700.0, [0.1, -0.1], [-1.0, 0.0]),
                (2500.0, [0.2, 0.0], [0.0, -60.0]),
            ];
            let mut both = [vec![0.0; LONG], vec![0.0; LONG]];
            for (hz, levels, _) in notes {
                for (side, level) in both.iter_mut().zip(levels) {
                    *side = add(side, &tone(hz, level, rate));
                }
            }
            let [left, right] = &both;
            let half = |sign: f32| -> Vec<f32> {
                let pairs = left.iter().zip(right);
                pairs.map(|(l, r)| (l + sign * r) * 0.5).collect()
            };
            let mut spread = Spread::default();
            spread.of(rate, &half(1.0), &half(-1.0), None, &mut Vec::new());
            let got = spread.bands();
            assert_eq!(got.len(), WIDE);
            for ((hz, _, [alike, leans]), got) in notes.iter().zip(got) {
                let [a, l] = got.expect("there is a note in it");
                assert!(
                    (a - alike).abs() < 0.01 && (l - leans).abs() < 0.05,
                    "{rate}, {hz} Hz: {a} alike, leaning {l}"
                );
            }
            assert_eq!(got[4], None, "{rate}: nothing in it to say it of");
        }
        // The notes at 45 and 150 Hz fall in one band once its border is
        // moved over them, and the one at 700 in one of its own.
        let rate = 48_000.0;
        let left = add(&tone(45.0, 0.2, rate), &tone(700.0, 0.1, rate));
        let right = add(&tone(150.0, 0.2, rate), &tone(700.0, 0.1, rate));
        let half = |sign: f32| -> Vec<f32> {
            let pairs = left.iter().zip(&right);
            pairs.map(|(l, r)| (l + sign * r) * 0.5).collect()
        };
        let mut spread = Spread::default();
        let borders = Some([250.0, 1_000.0, 4_000.0, 9_000.0]);
        spread.of(rate, &half(1.0), &half(-1.0), borders, &mut Vec::new());
        let got = spread.bands();
        let [alike, leans] = got[0].expect("both low notes");
        assert!(alike.abs() < 0.01 && leans.abs() < 0.05, "{alike} {leans}");
        let [alike, _] = got[1].expect("the note at 700 Hz");
        assert!(alike > 0.99 && got[2..] == [None; 3], "{alike}");
        // Two sounds with nothing in common are neither.
        let hiss = |mut seed: u32| -> Vec<f32> {
            (0..LONG)
                .map(|_| {
                    seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
                    seed as f32 / u32::MAX as f32 - 0.5
                })
                .collect()
        };
        let mut spread = Spread::default();
        spread.of(48_000.0, &hiss(1), &hiss(99), None, &mut Vec::new());
        for band in &spread.bands()[1..] {
            let [alike, leans] = band.expect("hiss is in all of them");
            assert!(alike.abs() < 0.25 && leans.abs() < 2.5, "{alike} {leans}");
        }
        // And nothing is said of too little sound.
        spread.of(48_000.0, &[0.5; 100], &[0.0; 100], None, &mut Vec::new());
        assert_eq!(spread.bands(), [None; WIDE]);
    }

    #[test]
    fn low_notes_a_few_hertz_apart_are_told_apart() {
        // 40 Hz in the middle and 50 Hz on the sides: two steps of
        // pitch apart, and each is seen for what it is. This is what
        // the third of a second is kept for.
        let rate = 48_000.0;
        let mut shares = Vec::new();
        let (mid, side) = (tone(40.0, 0.5, rate), tone(50.0, 0.5, rate));
        Spread::default().of(rate, &mid, &side, None, &mut shares);
        assert!(band(40.0) != band(50.0));
        assert!(shares[band(40.0)] < 20, "{shares:?}");
        assert!(shares[band(50.0)] > 980, "{shares:?}");
    }

    #[test]
    fn nothing_is_said_of_silence_or_of_too_little_sound_or_past_the_rate() {
        let mut shares = Vec::new();
        let mut spread = Spread::default();
        spread.of(
            48_000.0,
            &vec![0.0; LONG],
            &vec![0.0; LONG],
            None,
            &mut shares,
        );
        assert_eq!(shares, [NOTHING; BANDS]);
        let short = tone(1000.0, 0.5, 48_000.0)[..LONG - 1].to_vec();
        spread.of(48_000.0, &short, &short, None, &mut shares);
        assert_eq!(shares, [NOTHING; BANDS]);
        // At 22.05 kHz a rate of 44.1 carries nothing above 11 kHz or
        // so in these terms: the top steps are left out, not guessed.
        let hiss: Vec<f32> = (0..LONG)
            .map(|i| ((i * 7919) % 1000) as f32 / 1000.0 - 0.5)
            .collect();
        spread.of(22_050.0, &hiss, &hiss, None, &mut shares);
        assert_eq!(shares[BANDS - 1], NOTHING);
        assert!(shares[band(1000.0)] >= 0);
    }
}
