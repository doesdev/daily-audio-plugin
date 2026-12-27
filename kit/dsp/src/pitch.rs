//! Following pitch: what note a voice or an instrument is on, as it
//! plays. The sound is brought down to about 24 kHz, since a note's
//! own pitch tops out near 1 kHz and the cost grows with the square
//! of the rate, and every few milliseconds the newest stretch of it
//! is read by YIN (de Cheveigné and Kawahara, 2002): the shortest
//! lag at which the sound repeats itself well enough is its period.
//!
//! This is the plain method with one fixed set of choices, and it is
//! meant to be: a steady, honest reading for an effect to follow. It
//! does not try to hear a note the instant it starts, to tell a
//! string's octave from its fundamental, to find hits, or to turn
//! readings into notes. A plugin that needs one of those builds it on
//! top; the reading and how sure it is are what there is to build on.
//!
//! Nothing here allocates after `new`. A reading costs a few tens of
//! microseconds and falls on one sample in every `HOP`.

use std::f64::consts::{FRAC_1_SQRT_2, TAU};

// The rate the reading is made at, near enough.
const TARGET_HZ: f32 = 24_000.0;
// The filter's corner as a share of that rate, under its half.
const CUTOFF: f32 = 0.4;
// A new reading every this many samples at that rate: about 5 ms.
const HOP: usize = 128;
// YIN's own: a dip under this is a period.
const THRESHOLD: f32 = 0.15;
// A stretch quieter than this, as a mean level, is silence.
const SILENT: f32 = 0.005;
// Memory this small is put to nought: numbers that small are slow.
const TINY: f64 = 1e-20;
// How many lags are summed side by side. At 8 and 16 the compiler still
// did them one at a time; at 32 it does not.
const ABREAST: usize = 32;

/// One reading of the pitch.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PitchRead {
    pub hz: f32,
    /// From 0, noise, to 1, a pure note.
    pub sure: f32,
}

// One low-pass stage, its memory in doubles.
#[derive(Debug, Clone, Copy)]
struct Stage {
    b: [f64; 3],
    a: [f64; 2],
    z: [f64; 2],
}

impl Stage {
    fn new(cutoff: f32, rate: f32) -> Self {
        let w = TAU * cutoff as f64 / rate as f64;
        let (sin, cos) = w.sin_cos();
        let alpha = sin / (2.0 * FRAC_1_SQRT_2);
        let a0 = 1.0 + alpha;
        let b1 = (1.0 - cos) / a0;
        Self {
            b: [b1 / 2.0, b1, b1 / 2.0],
            a: [-2.0 * cos / a0, (1.0 - alpha) / a0],
            z: [0.0; 2],
        }
    }

    #[inline]
    fn next(&mut self, x: f64) -> f64 {
        let y = self.b[0] * x + self.z[0];
        self.z[0] = self.b[1] * x - self.a[0] * y + self.z[1];
        self.z[1] = self.b[2] * x - self.a[1] * y;
        for z in &mut self.z {
            if z.abs() < TINY {
                *z = 0.0;
            }
        }
        y
    }
}

pub struct Pitch {
    // How many samples in make one read, and where in that count.
    factor: usize,
    phase: usize,
    stages: [Stage; 2],
    rate: f32,
    min_tau: usize,
    max_tau: usize,
    // The newest stretch, oldest first: two of the longest period.
    frame: Vec<f32>,
    filled: usize,
    since: usize,
    // YIN's measure at each lag.
    cmnd: Vec<f32>,
    read: Option<PitchRead>,
}

impl Pitch {
    /// For notes from `lowest_hz` to `highest_hz` at a host's `rate`.
    /// The lower the lowest, the longer a note must have sounded
    /// before it is read (`late`) and the more a reading costs.
    pub fn new(rate: f32, lowest_hz: f32, highest_hz: f32) -> Self {
        let factor = (rate / TARGET_HZ).round().max(1.0) as usize;
        let read_rate = rate / factor as f32;
        let max_tau = ((read_rate / lowest_hz.max(20.0)).ceil() as usize).max(4);
        let min_tau = ((read_rate / highest_hz.max(lowest_hz)).floor() as usize).clamp(2, max_tau);
        Self {
            factor,
            phase: 0,
            stages: [Stage::new(CUTOFF * read_rate, rate); 2],
            rate: read_rate,
            min_tau,
            max_tau,
            frame: vec![0.0; 2 * max_tau],
            filled: 0,
            since: 0,
            cmnd: vec![0.0; max_tau + 2],
            read: None,
        }
    }

    pub fn reset(&mut self) {
        self.phase = 0;
        self.stages.iter_mut().for_each(|s| s.z = [0.0; 2]);
        self.frame.fill(0.0);
        (self.filled, self.since, self.read) = (0, 0, None);
    }

    /// How many samples of a note, at the host's rate, must have
    /// come before it can be read: two of the longest period. The
    /// reading is of that stretch, so it is about half of this
    /// behind the sound.
    pub fn late(&self) -> usize {
        self.frame.len() * self.factor
    }

    /// One sample in; the latest reading out, or `None` while there
    /// is no note: silence, noise, or nothing heard for long enough
    /// yet. It changes about every 5 ms and stands between.
    #[inline]
    pub fn next(&mut self, x: f32) -> Option<PitchRead> {
        self.hear(x).0
    }

    /// The rate the reading is made at.
    pub(crate) fn read_rate(&self) -> f32 {
        self.rate
    }

    /// As `next`, with the sample it was given for that rate, on the one
    /// in every few that makes one.
    #[inline]
    pub(crate) fn hear(&mut self, x: f32) -> (Option<PitchRead>, Option<f32>) {
        let kept = match self.factor {
            1 => Some(x),
            _ => {
                let y = self
                    .stages
                    .iter_mut()
                    .fold(x as f64, |s, stage| stage.next(s));
                self.phase += 1;
                (self.phase >= self.factor).then(|| {
                    self.phase = 0;
                    y as f32
                })
            }
        };
        if let Some(sample) = kept {
            self.take(sample);
        }
        (self.read, kept)
    }

    fn take(&mut self, sample: f32) {
        let n = self.frame.len();
        self.frame.copy_within(1.., 0);
        self.frame[n - 1] = sample;
        self.filled = (self.filled + 1).min(n);
        self.since += 1;
        if self.since >= HOP {
            self.since = 0;
            self.read = match self.filled == n {
                true => self.detect(),
                false => None,
            };
        }
    }

    fn detect(&mut self) -> Option<PitchRead> {
        let frame = &self.frame;
        let level = (frame.iter().map(|s| s * s).sum::<f32>() / frame.len() as f32).sqrt();
        if level < SILENT {
            return None;
        }
        // The cumulative mean normalised difference at every lag, and
        // one past the last for the walk down a dip.
        let top = self.max_tau;
        let window = frame.len() - top - 1;
        let mut sum = 0.0;
        self.cmnd[0] = 1.0;
        for first in (1..top + 2).step_by(ABREAST) {
            let diffs = differences(frame, window, first);
            for (tau, diff) in (first..top + 2).zip(diffs) {
                sum += diff;
                self.cmnd[tau] = match sum > 0.0 {
                    true => diff * tau as f32 / sum,
                    false => 1.0,
                };
            }
        }
        // The first dip under the threshold, walked down to its
        // floor. Taking the first and not the deepest is what keeps
        // it from dropping an octave.
        let cmnd = &self.cmnd;
        let below = (self.min_tau..=top).find(|&tau| cmnd[tau] < THRESHOLD)?;
        let tau = (below..=top).find(|&tau| cmnd[tau + 1] >= cmnd[tau])?;
        // A parabola through the floor and its neighbours, for a lag
        // finer than a sample.
        let (a, b, c) = (cmnd[tau - 1], cmnd[tau], cmnd[tau + 1]);
        let bend = a - 2.0 * b + c;
        let fine = match bend.abs() < f32::EPSILON {
            true => tau as f32,
            false => tau as f32 + 0.5 * (a - c) / bend,
        };
        Some(PitchRead {
            hz: self.rate / fine,
            sure: 1.0 - b,
        })
    }
}

// How far the first `window` samples of `frame` are from the samples
// each of ABREAST lags later, from `first` up, as a sum of squares.
// The lags are summed side by side and not one after another: a sum of
// floats has to be added in its own order, which a processor does one
// at a time, but several sums in step it does at once. Each lag's is
// added in the order it always was, so it is the same to the last bit.
// A lag that runs past the end of the frame gives nothing of use, and
// is not asked for.
#[inline]
fn differences(frame: &[f32], window: usize, first: usize) -> [f32; ABREAST] {
    let mut sums = [0.0f32; ABREAST];
    // As far as every one of the lags is inside the frame, and then
    // the few samples on which the last of them are not.
    let whole = window.min((frame.len() + 1).saturating_sub(first + ABREAST));
    for (&x, later) in frame[..whole].iter().zip(frame[first..].windows(ABREAST)) {
        // Its length said, so that all of them are done as one.
        let Ok(later) = <&[f32; ABREAST]>::try_from(later) else {
            break;
        };
        for k in 0..ABREAST {
            let off = x - later[k];
            sums[k] += off * off;
        }
    }
    for (j, &x) in frame[..window].iter().enumerate().skip(whole) {
        for (sum, y) in sums.iter_mut().zip(&frame[(first + j).min(frame.len())..]) {
            *sum += (x - y) * (x - y);
        }
    }
    sums
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::f32::consts::TAU;

    #[test]
    fn lags_summed_side_by_side_are_each_the_plain_sum_to_the_last_bit() {
        // Frames of the sizes the plugins ask for and a few odd ones,
        // and every lag a reading looks at.
        for top in [4, 5, 16, 47, 292, 345] {
            let frame = noise(2 * top);
            let window = frame.len() - top - 1;
            for first in (1..top + 2).step_by(ABREAST) {
                let diffs = differences(&frame, window, first);
                for (tau, got) in (first..top + 2).zip(diffs) {
                    let mut want = 0.0f32;
                    for j in 0..window {
                        want += (frame[j] - frame[j + tau]) * (frame[j] - frame[j + tau]);
                    }
                    assert_eq!(got.to_bits(), want.to_bits(), "{top}, lag {tau}");
                }
            }
        }
    }

    // What one reading costs: `DAP_MEASURE=1 cargo test --release -p
    // kit-dsp what_a_reading_costs -- --ignored --nocapture`.
    #[test]
    #[ignore]
    fn what_a_reading_costs() {
        for lowest in [70.0, 82.4, 98.0] {
            let mut pitch = Pitch::new(48_000.0, lowest, 1200.0);
            readings(&mut pitch, &voice(220.0, 48_000.0, 24_000));
            let mut took: Vec<f64> = (0..200)
                .map(|_| {
                    let at = std::time::Instant::now();
                    std::hint::black_box(pitch.detect());
                    at.elapsed().as_secs_f64() * 1e6
                })
                .collect();
            took.sort_by(f64::total_cmp);
            println!("from {lowest} Hz: {:.1} microseconds", took[100]);
        }
    }

    type Wave = fn(f32, f32, usize) -> Vec<f32>;

    fn sine(hz: f32, rate: f32, len: usize) -> Vec<f32> {
        (0..len)
            .map(|i| 0.5 * (TAU * hz * i as f32 / rate).sin())
            .collect()
    }

    // Eight harmonics falling off as 1/n with scattered phases, nearer
    // a sung vowel than a sine. Partials over half the rate are left
    // out.
    fn voice(hz: f32, rate: f32, len: usize) -> Vec<f32> {
        (0..len)
            .map(|i| {
                let t = i as f32 / rate;
                (1..=8)
                    .filter(|&n| hz * (n as f32) < rate / 2.0)
                    .map(|n| {
                        let n = n as f32;
                        (TAU * hz * n * t + n * 1.3).sin() * 0.3 / n
                    })
                    .sum()
            })
            .collect()
    }

    fn noise(len: usize) -> Vec<f32> {
        (0..len)
            .scan(0x1234_5678_u32, |seed, _| {
                *seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
                Some((*seed >> 8) as f32 / (1 << 23) as f32 - 1.0)
            })
            .map(|s| s * 0.3)
            .collect()
    }

    fn cents(hz: f32, want: f32) -> f32 {
        1200.0 * (hz / want).log2()
    }

    // Every reading `sound` gives, in order.
    fn readings(pitch: &mut Pitch, sound: &[f32]) -> Vec<Option<PitchRead>> {
        sound.iter().map(|x| pitch.next(*x)).collect()
    }

    #[test]
    fn a_note_is_read_within_five_cents_at_every_rate() {
        let waves: [(&str, Wave); 2] = [("sine", sine), ("voice", voice)];
        let notes = [
            80.0, 110.0, 146.83, 220.0, 261.63, 440.0, 659.25, 880.0, 1000.0,
        ];
        for rate in [44_100.0, 48_000.0, 96_000.0, 192_000.0] {
            for (name, wave) in waves {
                for hz in notes {
                    let mut pitch = Pitch::new(rate, 70.0, 1100.0);
                    let sound = wave(hz, rate, (rate * 0.2) as usize);
                    let last = readings(&mut pitch, &sound).pop().flatten();
                    let read = last.unwrap_or_else(|| panic!("{name} {hz} Hz at {rate}: none"));
                    let off = cents(read.hz, hz);
                    assert!(
                        off.abs() < 5.0,
                        "{name} {hz} Hz at {rate}: {} Hz, {off:.2} cents",
                        read.hz
                    );
                    assert!(read.sure > 0.85, "{name} {hz} Hz at {rate}: {}", read.sure);
                }
            }
        }
    }

    #[test]
    fn a_voice_is_never_read_an_octave_off_while_it_holds() {
        let rate = 48_000.0;
        for hz in [98.0, 196.0, 392.0, 784.0] {
            let mut pitch = Pitch::new(rate, 70.0, 1100.0);
            let sound = voice(hz, rate, rate as usize);
            for (i, read) in readings(&mut pitch, &sound).iter().enumerate() {
                if let Some(read) = read {
                    assert!(
                        cents(read.hz, hz).abs() < 50.0,
                        "{hz} Hz at sample {i}: {}",
                        read.hz
                    );
                }
            }
        }
    }

    #[test]
    fn silence_noise_and_a_whisper_of_a_note_are_no_note() {
        let rate = 48_000.0;
        let n = rate as usize / 2;
        let cases = [
            ("silence", vec![0.0; n]),
            (
                "under the gate",
                sine(440.0, rate, n).iter().map(|s| s * 0.001).collect(),
            ),
            ("noise", noise(n)),
        ];
        for (name, sound) in cases {
            let mut pitch = Pitch::new(rate, 70.0, 1100.0);
            let heard = readings(&mut pitch, &sound);
            assert!(heard.iter().all(Option::is_none), "{name}");
        }
    }

    #[test]
    fn a_note_is_read_once_it_has_sounded_for_two_of_the_longest_period() {
        let rate = 48_000.0;
        let mut pitch = Pitch::new(rate, 70.0, 1100.0);
        // Two periods of 70 Hz is 29 ms; a reading comes every 5 ms.
        assert!(pitch.late() <= (rate * 0.030) as usize, "{}", pitch.late());
        let sound = voice(220.0, rate, rate as usize / 4);
        let first = readings(&mut pitch, &sound)
            .iter()
            .position(Option::is_some)
            .expect("read");
        assert!(
            first >= pitch.late() - 2,
            "read at {first}, before it could be"
        );
        assert!(
            first <= pitch.late() + (rate * 0.006) as usize,
            "read at {first}, late is {}",
            pitch.late()
        );
    }

    #[test]
    fn a_note_that_stops_stops_being_read_and_reset_forgets_it() {
        let rate = 48_000.0;
        let mut pitch = Pitch::new(rate, 70.0, 1100.0);
        let note = voice(330.0, rate, rate as usize / 4);
        assert!(readings(&mut pitch, &note).pop().flatten().is_some());
        let quiet = vec![0.0; rate as usize / 4];
        assert!(readings(&mut pitch, &quiet).pop().flatten().is_none());
        readings(&mut pitch, &note);
        pitch.reset();
        assert_eq!(pitch.next(0.0), None);
    }

    #[test]
    fn a_glide_is_followed_as_it_moves() {
        // A voice sliding an octave up over a second: each reading is
        // within a semitone of where the glide was a little before.
        let rate = 48_000.0;
        let n = rate as usize;
        let mut phase = 0.0f32;
        let hz_at = |i: usize| 220.0 * 2.0f32.powf(i as f32 / n as f32);
        let sound: Vec<f32> = (0..n)
            .map(|i| {
                phase += hz_at(i) / rate;
                (1..=4)
                    .map(|k| (TAU * phase * k as f32).sin() * 0.3 / k as f32)
                    .sum()
            })
            .collect();
        let mut pitch = Pitch::new(rate, 70.0, 1100.0);
        let behind = pitch.late() / 2;
        let mut read = 0;
        for (i, heard) in readings(&mut pitch, &sound).iter().enumerate() {
            if let Some(heard) = heard {
                read += 1;
                let then = hz_at(i.saturating_sub(behind));
                assert!(
                    cents(heard.hz, then).abs() < 100.0,
                    "sample {i}: {} against {then}",
                    heard.hz
                );
            }
        }
        assert!(read > n * 9 / 10, "read {read} of {n}");
    }
}
