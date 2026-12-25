//! What stands between a bent sound and the next thing: a lopsided
//! curve leaves the sound standing off nought, by an amount that
//! moves with how loud it is, and a circuit has a capacitor there
//! that lets only the sound through.
//!
//! A capacitor is also a high-pass, and turns the lowest notes a
//! little: at 2 Hz, 20 Hz by six degrees. Beside a dry sound, or a
//! half that is not bent, that would be heard as a difference that
//! has nothing to do with the bend. So only what the bend put there
//! is taken off. How much of the sound itself comes through is
//! followed, that much of it is left out of the sum, and the low
//! notes stay where they were (`docs/tone.md`, "The offset").

/// The pitch under which what the bend adds is an offset and not a
/// sound. An offset is gone in about a fifth of a second.
const UNDER_HZ: f32 = 2.0;

// Both sums start as if the sound came through whole, by this little,
// so that silence is not nought over nought. 120 dB under full level.
const WHOLE: f64 = 1e-12;

// Added to what is followed, so that none of it runs down into the
// numbers a processor is slow at.
const NEVER_SLOW: f64 = 1e-30;

/// Takes off the offset a bend has put on a sound, given both. In
/// doubles: at a high rate it moves by less than a single can say.
#[derive(Debug, Clone, Copy)]
pub struct Coupling {
    follow: f64,
    // Where the sound and what was made of it stand.
    came: f64,
    made: f64,
    // One against the other, and the sound against itself: the first
    // over the second is how much of the sound came through.
    both: f64,
    size: f64,
}

impl Coupling {
    pub fn new(rate: f32) -> Self {
        let mut new = Self {
            follow: 0.0,
            came: 0.0,
            made: 0.0,
            both: 0.0,
            size: 0.0,
        };
        new.retune(rate);
        new
    }

    /// Runs at `rate` from here on, and keeps what it has followed.
    pub fn retune(&mut self, rate: f32) {
        self.follow = 1.0 - (-std::f64::consts::TAU * UNDER_HZ as f64 / rate as f64).exp();
    }

    pub fn reset(&mut self) {
        (self.came, self.made, self.both, self.size) = (0.0, 0.0, 0.0, 0.0);
    }

    /// `made`, which a bend made of `came`, without the offset the
    /// bend put there. What was standing in `came` already comes
    /// through as any other sound does.
    #[inline]
    pub fn next(&mut self, came: f32, made: f32) -> f32 {
        let (x, y) = (came as f64, made as f64);
        (y - self.standing(x, y)) as f32
    }

    /// The offset `next` takes off, for a bend worked in doubles.
    #[inline]
    pub fn standing(&mut self, x: f64, y: f64) -> f64 {
        self.came += (x + NEVER_SLOW - self.came) * self.follow;
        self.made += (y + NEVER_SLOW - self.made) * self.follow;
        self.both += (x * y + NEVER_SLOW - self.both) * self.follow;
        self.size += (x * x + NEVER_SLOW - self.size) * self.follow;
        let through = (self.both + WHOLE) / (self.size + WHOLE);
        self.made - through * self.came
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const RATE: f32 = 48_000.0;

    fn note(hz: f64, level: f64, n: usize) -> Vec<f32> {
        (0..n)
            .map(|i| (level * (std::f64::consts::TAU * hz * i as f64 / RATE as f64).sin()) as f32)
            .collect()
    }

    fn run(bend: impl Fn(f32) -> f32, input: &[f32]) -> Vec<f32> {
        let mut coupling = Coupling::new(RATE);
        input.iter().map(|x| coupling.next(*x, bend(*x))).collect()
    }

    fn mean(x: &[f32]) -> f64 {
        x.iter().map(|v| *v as f64).sum::<f64>() / x.len() as f64
    }

    #[test]
    fn a_sound_that_was_not_bent_is_left_as_it_was() {
        // Turned down or upside down is not bent.
        for gain in [1.0, 0.25, -0.5] {
            for hz in [5.0, 20.0, 1000.0] {
                let input = note(hz, 0.5, 96_000);
                let out = run(|x| x * gain, &input);
                let off = out
                    .iter()
                    .zip(&input)
                    .map(|(a, b)| (a - b * gain).abs())
                    .fold(0.0f32, f32::max);
                assert!(off < 1e-6, "{hz} Hz at {gain}: off by {off}");
            }
        }
    }

    #[test]
    fn what_a_bend_leaves_standing_is_gone_and_what_came_standing_is_not() {
        let input = note(100.0, 0.5, 96_000);
        let out = run(|x| x + 0.4 * x * x, &input);
        // The bend leaves 0.05 standing: 60 dB of it is taken off.
        let left = mean(&out[48_000..]);
        assert!(left.abs() < 5e-5, "{left}");

        let standing: Vec<f32> = input.iter().map(|x| x + 0.1).collect();
        let out = run(|x| x * 0.5, &standing);
        assert!((mean(&out[48_000..]) - 0.05).abs() < 1e-5);
    }

    #[test]
    fn after_a_loud_sound_it_comes_back_to_nought_and_stays() {
        let mut coupling = Coupling::new(RATE);
        note(100.0, 1.0, 48_000).iter().for_each(|x| {
            coupling.next(*x, x + 0.5 * x * x);
        });
        let after: Vec<f32> = (0..96_000).map(|_| coupling.next(0.0, 0.0)).collect();
        // What it leaves behind is what it had been taking off, dying
        // away: never more, and 60 dB down in half a second or so.
        assert!(after.iter().all(|y| y.abs() < 0.27));
        assert!(after[28_800..].iter().all(|y| y.abs() < 2e-4));
        assert!(after[95_000..].iter().all(|y| y.abs() < 1e-6));
    }

    #[test]
    fn silence_in_is_silence_out_from_the_start() {
        let out = run(|x| x, &[0.0; 1000]);
        assert!(out.iter().all(|y| y.abs() < 1e-20));
    }

    #[test]
    fn it_does_the_same_at_every_rate() {
        // The offset left a fifth of a second in, at the rates an
        // oversampled bend runs at.
        let left = |rate: f32| {
            let mut coupling = Coupling::new(48_000.0);
            coupling.retune(rate);
            let n = (rate * 0.2) as usize;
            (0..n)
                .map(|i| {
                    let x = (std::f32::consts::TAU * 1000.0 * i as f32 / rate).sin();
                    coupling.next(x, x + 0.3) - x
                })
                .last()
                .unwrap()
        };
        let here = left(48_000.0);
        for rate in [96_000.0, 384_000.0, 768_000.0] {
            assert!((left(rate) - here).abs() < 1e-3, "{rate}: {}", left(rate));
        }
    }
}
