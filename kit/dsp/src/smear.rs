//! The middle made into sides: what a widener puts on the sides so
//! that a sound with nothing on them is heard wide, and is still the
//! sound as it came in once the two are summed to mono. Stillwide's
//! first, the kit's since Out Wide needed the same.

// How fast a moved Spread is followed, in ms.
pub(crate) const EASE_MS: f32 = 20.0;

/// The four stages the sides are made through, as fractions of
/// Spread: no two a whole ratio of another, so their echoes do not
/// pile up on one pitch.
pub const STAGES: [f64; 4] = [1.0, 0.732, 0.531, 0.377];
// How much each stage sends round again. An all-pass keeps every
// pitch at its level whatever this is; higher smears longer.
const ROUND: f64 = 0.6;
// Which way over each stage is. With all four one way some of the sound
// comes straight through the right way up, and what is broad leans to
// the left by as much as 1.5 dB. With three of them the other way, and
// one short all-pass at `EVENS_HZ` after them, a sound as even over the
// octaves as music is leans by less than 0.4 at any Spread.
const WAYS: [f64; 4] = [-ROUND, -ROUND, -ROUND, ROUND];
const EVENS_HZ: f64 = 369.0;
/// The longest Spread, in ms.
pub const SPREAD_MOST_MS: f32 = 40.0;

/// The middle made into sides: four all-passes one after another, so
/// what comes out has every pitch of the middle at its own level but
/// in a different order in time, and is heard apart from it. Kept in
/// doubles, as anything a plugin keeps between samples is.
///
/// Each stage comes to rest on a whole number of samples: read
/// between two samples, an all-pass loses a little of the top (a
/// sixth of a dB at 3 kHz), so it only does that while Spread is
/// moving, and is exact again once it has arrived.
pub struct Smear {
    lines: [Vec<f64>; 4],
    at: usize,
    // How far back each stage reads now, in samples, and how much of
    // the way to where it is going it goes in a sample.
    lengths: Option<[f64; 4]>,
    ease: f64,
    evens: f64,
    evened: f64,
}

// How far the short one after them turns.
fn evens(rate: f32) -> f64 {
    let t = (std::f64::consts::PI * EVENS_HZ / rate as f64).tan();
    (t - 1.0) / (t + 1.0)
}

impl Smear {
    /// Room for the longest Spread at `rate`. Allocates.
    pub fn new(rate: f32) -> Self {
        let most = (SPREAD_MOST_MS * 0.001 * rate) as usize + 4;
        Self {
            lines: std::array::from_fn(|_| vec![0.0; most]),
            at: 0,
            lengths: None,
            ease: 1.0 - (-1.0 / (EASE_MS as f64 * 0.001 * rate as f64)).exp(),
            evens: evens(rate),
            evened: 0.0,
        }
    }

    pub fn reset(&mut self) {
        self.lines.iter_mut().for_each(|l| l.fill(0.0));
        self.evened = 0.0;
    }

    // Empty, and at whatever length it is next asked for at once.
    pub(crate) fn begin(&mut self) {
        self.reset();
        self.lengths = None;
    }

    /// One sample of the middle through the four, the first stage
    /// going to `spread` samples long and the others to their share
    /// of it.
    #[inline]
    pub fn next(&mut self, x: f64, spread: f64) -> f64 {
        let n = self.lines[0].len();
        let longest = (n - 2) as f64;
        let want = STAGES.map(|k| (spread * k).round().clamp(1.0, longest));
        let ease = self.ease;
        let lengths = self.lengths.get_or_insert(want);
        for (now, want) in lengths.iter_mut().zip(want) {
            // Eased, and then exactly there.
            *now += (want - *now) * ease;
            if (want - *now).abs() < 1e-3 {
                *now = want;
            }
        }
        let at = self.at;
        let out =
            self.lines
                .iter_mut()
                .zip(*lengths)
                .zip(WAYS)
                .fold(x, |x, ((line, back), round)| {
                    let whole = back as usize;
                    let part = back - whole as f64;
                    let a = line[(at + n - whole) % n];
                    let late = match part > 0.0 {
                        true => a + (line[(at + n - whole - 1) % n] - a) * part,
                        false => a,
                    };
                    let v = x + round * late;
                    line[at] = v;
                    late - round * v
                });
        self.at = (at + 1) % n;
        let v = out - self.evens * self.evened;
        let even = self.evens * v + self.evened;
        self.evened = v;
        even
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const RATE: f32 = 48_000.0;

    fn rms(x: &[f64]) -> f64 {
        (x.iter().map(|v| v * v).sum::<f64>() / x.len() as f64).sqrt()
    }

    #[test]
    fn every_pitch_comes_out_as_loud_as_it_went_in() {
        for hz in [60.0, 440.0, 3000.0, 15_000.0] {
            let mut smear = Smear::new(RATE);
            let out: Vec<f64> = (0..48_000)
                .map(|i| {
                    let x = (std::f64::consts::TAU * hz * i as f64 / RATE as f64).sin();
                    smear.next(x, 0.009 * RATE as f64)
                })
                .collect();
            let db = 20.0 * (rms(&out[24_000..]) / std::f64::consts::FRAC_1_SQRT_2).log10();
            assert!(db.abs() < 0.05, "{hz} Hz came out {db} dB");
        }
    }

    #[test]
    fn what_comes_out_is_heard_apart_from_what_went_in() {
        // Noise through it is hardly like the noise itself, which is
        // what makes the sides it is put on sound wide.
        let mut seed = 1u32;
        let noise: Vec<f64> = (0..48_000)
            .map(|_| {
                seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
                seed as f64 / u32::MAX as f64 - 0.5
            })
            .collect();
        let mut smear = Smear::new(RATE);
        let out: Vec<f64> = noise
            .iter()
            .map(|x| smear.next(*x, 0.009 * RATE as f64))
            .collect();
        let (a, b) = (&noise[4_800..], &out[4_800..]);
        let dot: f64 = a.iter().zip(b).map(|(x, y)| x * y).sum();
        let alike = dot / (rms(a) * rms(b) * a.len() as f64);
        assert!(alike.abs() < 0.3, "alike {alike}");
    }

    #[test]
    fn it_comes_to_rest_on_whole_samples_and_is_exact_there() {
        // Once arrived, every stage reads a whole number of samples
        // back, so nothing is lost off the top.
        let mut smear = Smear::new(RATE);
        for _ in 0..48_000 {
            smear.next(0.0, 431.3);
        }
        let lengths = smear.lengths.expect("it has run");
        for (k, got) in STAGES.iter().zip(lengths) {
            assert_eq!(got, (431.3 * k).round(), "stage {k}");
        }
    }

    #[test]
    fn a_reset_leaves_nothing_ringing() {
        let mut smear = Smear::new(RATE);
        for i in 0..4_800 {
            smear.next((i as f64 * 0.1).sin(), 400.0);
        }
        smear.reset();
        let left: f64 = (0..4_800).map(|_| smear.next(0.0, 400.0).abs()).sum();
        assert_eq!(left, 0.0);
    }
}
