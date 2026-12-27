//! Tones that ring down: what is left of a struck thing once it is
//! only its overtones. Each is a turn and a fall a sample, so twenty-four
//! of them cost less than one of the kit's coils. They can be bent
//! together while they ring, and what is bent out of hearing fades and
//! does not fold.

use crate::BODY_MODES;
use std::f32::consts::TAU;

/// The most that ring at once: as many as a body has modes.
pub const RINGS: usize = BODY_MODES;

// A ring's fall of 60 dB, as a power of e.
const SIXTY_DB: f32 = 6.907_755;
// Where one bent past the highest that is kept fades out, over that:
// from a little above it to just short of half the host's rate where the
// highest is 0.4 of it, whatever rate they are run at, so that it is
// heard the same at any and none of it folds.
const FADES: f32 = 1.05;
const GONE: f32 = 1.18;
// Under this, squared, one is under hearing, and under the next it is
// nothing at all.
const SPENT: f32 = 1e-12;
const NOTHING: f32 = 1e-30;

/// Up to `RINGS` tones ringing down, each at a pitch, a loudness and a
/// length of its own. Kept a row a quantity, so that a processor runs
/// several abreast.
#[derive(Clone, Copy)]
pub struct Ringing {
    re: [f32; RINGS],
    im: [f32; RINGS],
    // What a sample turns each by, less one along the real, so that a
    // long ring is as true at sixteen times the rate as at one.
    along: [f32; RINGS],
    across: [f32; RINGS],
    // How much of each is let through near the top.
    through: [f32; RINGS],
    hz: [f32; RINGS],
    gain: [f32; RINGS],
    // How fast each falls, in powers of e a second.
    falls: [f32; RINGS],
    // That in one sample, less one, and the rate it was worked out at.
    fell: [f32; RINGS],
    fell_at: f32,
    highest: f32,
    // The pitch they were last turned to, over their own.
    bent: f32,
    // Whether any is still to be heard.
    live: bool,
}

impl Ringing {
    /// Tuned to nothing.
    pub const NONE: Self = Self {
        re: [0.0; RINGS],
        im: [0.0; RINGS],
        along: [0.0; RINGS],
        across: [0.0; RINGS],
        through: [0.0; RINGS],
        hz: [0.0; RINGS],
        gain: [0.0; RINGS],
        falls: [0.0; RINGS],
        fell: [0.0; RINGS],
        fell_at: 0.0,
        highest: f32::MAX,
        bent: 1.0,
        live: false,
    };

    /// All of them stilled, and tuned as they were.
    pub fn reset(&mut self) {
        self.re = [0.0; RINGS];
        self.im = [0.0; RINGS];
        self.live = false;
    }

    /// Tuned to `tones`, each its pitch in hertz, how loud, and how many
    /// seconds it takes to fall 60 dB. What rings goes on ringing, as
    /// that. None at `highest` hertz or over it is kept.
    pub fn tune(&mut self, tones: impl IntoIterator<Item = (f32, f32, f32)>, highest: f32) {
        self.highest = highest;
        self.fell_at = 0.0;
        (self.hz, self.gain, self.falls) = ([0.0; RINGS], [0.0; RINGS], [0.0; RINGS]);
        for (k, (hz, gain, seconds)) in tones.into_iter().take(RINGS).enumerate() {
            let kept = gain > 0.0 && hz < highest;
            self.hz[k] = if kept { hz } else { 0.0 };
            self.gain[k] = if kept { gain } else { 0.0 };
            self.falls[k] = SIXTY_DB / seconds;
        }
    }

    /// Struck: `level` says how hard at a pitch. Each sets off from
    /// nought, so that nothing clicks, and every other one the other
    /// way, so that those of a string do not all rise as one.
    pub fn strike(&mut self, level: impl Fn(f32) -> f32) {
        for k in 0..RINGS {
            let tall = self.gain[k] * level(self.hz[k]);
            self.im[k] -= if k % 2 == 0 { tall } else { -tall };
            self.live |= tall != 0.0;
        }
    }

    /// Whether any is still to be heard.
    pub fn is_live(&self) -> bool {
        self.live
    }

    /// Where they were last bent to, at a new rate or newly tuned.
    pub fn turn_again(&mut self, rate: f32) {
        self.turn(self.bent, rate);
    }

    /// Bent to `bent` times their own pitches.
    pub fn turn(&mut self, bent: f32, rate: f32) {
        self.bent = bent;
        if self.fell_at != rate {
            self.fell_at = rate;
            self.fell = self.falls.map(|f| (-f / rate).exp_m1());
        }
        for k in 0..RINGS {
            // The cosine less one is worked out small, from half the
            // turn, and not as what is left of one.
            let (half, along) = (0.5 * TAU * self.hz[k] * bent / rate).sin_cos();
            let (less, across) = (-2.0 * half * half, 2.0 * half * along);
            self.along[k] = less + self.fell[k] * (1.0 + less);
            self.across[k] = across + self.fell[k] * across;
            self.through[k] =
                ((GONE - self.hz[k] * bent / self.highest) / (GONE - FADES)).clamp(0.0, 1.0);
        }
    }

    /// Lets go of those that have rung down under hearing, and of all
    /// of them once every one has; with `whole`, only of what is
    /// nothing at all.
    pub fn settle(&mut self, whole: bool) {
        let mut most = 0.0f32;
        for (re, im) in self.re.iter_mut().zip(&mut self.im) {
            let power = *re * *re + *im * *im;
            if power < NOTHING {
                (*re, *im) = (0.0, 0.0);
            }
            most = most.max(power);
        }
        if most < NOTHING || (!whole && most < SPENT) {
            self.reset();
        }
    }

    /// One sample.
    #[inline]
    pub fn ring(&mut self) -> f32 {
        let mut out = [0.0f32; RINGS];
        for k in 0..RINGS {
            let (re, im) = (self.re[k], self.im[k]);
            self.re[k] = re + (re * self.along[k] - im * self.across[k]);
            self.im[k] = im + (re * self.across[k] + im * self.along[k]);
            out[k] = self.re[k] * self.through[k];
        }
        // Added in fours, which a processor does at once.
        let mut four = [0.0f32; 4];
        for run in out.as_chunks::<4>().0 {
            for (sum, x) in four.iter_mut().zip(run) {
                *sum += x;
            }
        }
        four[0] + four[1] + (four[2] + four[3])
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const RATE: f32 = 48_000.0;
    const HIGHEST: f32 = 0.4 * RATE;

    fn struck(tones: &[(f32, f32, f32)], bent: f32, rate: f32, seconds: f32) -> Vec<f32> {
        let mut ringing = Ringing::NONE;
        ringing.tune(tones.iter().copied(), HIGHEST);
        ringing.turn(bent, rate);
        ringing.strike(|_| 1.0);
        (0..(seconds * rate) as usize)
            .map(|_| ringing.ring())
            .collect()
    }

    // How tall the tone at `hz` stands in `x`.
    fn at_hz(x: &[f32], hz: f32, rate: f32) -> f64 {
        let (re, im) = x.iter().enumerate().fold((0.0, 0.0), |(re, im), (i, &s)| {
            let turn = std::f64::consts::TAU * hz as f64 * i as f64 / rate as f64;
            (re + s as f64 * turn.cos(), im + s as f64 * turn.sin())
        });
        2.0 * f64::hypot(re, im) / x.len() as f64
    }

    #[test]
    fn a_tone_rings_at_its_pitch_and_falls_60_db_in_its_time() {
        for rate in [RATE, 16.0 * RATE] {
            let x = struck(&[(1000.0, 0.5, 1.0)], 1.0, rate, 1.05);
            let tenth = (0.05 * rate) as usize;
            let (first, last) = (&x[..tenth], &x[x.len() - tenth..]);
            let fell = 20.0 * (at_hz(last, 1000.0, rate) / at_hz(first, 1000.0, rate)).log10();

            assert!(
                (at_hz(first, 1000.0, rate) - 0.42).abs() < 0.02,
                "at {rate}"
            );
            assert!((fell + 60.0).abs() < 0.2, "fell {fell} dB at {rate}");
        }
    }

    #[test]
    fn bent_they_ring_that_much_higher() {
        let x = struck(&[(1000.0, 1.0, 5.0)], 1.5, RATE, 0.2);
        assert!(at_hz(&x, 1500.0, RATE) > 0.8);
        assert!(at_hz(&x, 1000.0, RATE) < 0.02);
    }

    #[test]
    fn what_is_too_high_to_be_heard_is_not_rung() {
        let cases = [
            ("tuned too high", 1.05 * HIGHEST, 1.0),
            ("bent too high", 0.9 * HIGHEST, 1.4),
        ];
        for (name, hz, bent) in cases {
            let x = struck(&[(hz, 1.0, 1.0)], bent, RATE, 0.1);
            assert!(x.iter().all(|&s| s == 0.0), "{name}");
        }
    }

    #[test]
    fn it_is_let_go_of_once_it_is_under_hearing() {
        let mut ringing = Ringing::NONE;
        ringing.tune([(500.0, 1.0, 0.1)], HIGHEST);
        ringing.turn(1.0, RATE);
        assert!(!ringing.is_live(), "before it is struck");
        ringing.strike(|_| -0.5);
        ringing.settle(false);
        assert!(ringing.is_live(), "struck, either way");
        (0..RATE as usize / 2).for_each(|_| {
            ringing.ring();
        });
        ringing.settle(false);
        assert!(!ringing.is_live(), "half a second on");
    }

    #[test]
    fn struck_it_starts_from_nought() {
        let tones: Vec<_> = (1..=24).map(|k| (110.0 * k as f32, 1.0, 1.0)).collect();
        let x = struck(&tones, 1.0, RATE, 0.5);
        let peak = x.iter().fold(0.0f32, |most, s| most.max(s.abs()));
        assert!(x[0].abs() < 0.02 * 24.0, "{}", x[0]);
        assert!(peak < 0.75 * 24.0, "they do not all rise as one: {peak}");
    }
}
