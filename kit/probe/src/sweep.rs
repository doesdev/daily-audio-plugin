//! One pitch gliding from the lowest to the highest, and all that can
//! be read from what comes back: the gain and the phase at every pitch,
//! and each harmonic apart from the others.
//!
//! The glide is as long for every octave, so the answer to it, worked
//! back, is a row of separate echoes: the sound itself, and ahead of it
//! by a time of its own each harmonic (Farina 2000; the timing that
//! keeps their phases is Novak's, 2015). Cutting out one echo gives
//! that harmonic's level at every pitch.

use crate::{POINTS, SILENCE_DB, Stereo, bins, db_amp, point_hz, power_db, wrapped};
use kit_dsp::Fft;
use std::f64::consts::{PI, TAU};

/// How many harmonics are read, the sound itself the first.
pub const HARMONICS: usize = 7;

// What is quiet before the glide, and rings after it, in seconds.
const BEFORE: f64 = 0.05;
const AFTER: f64 = 0.6;

/// A glide, to be put through something.
pub struct Sweep {
    rate: f64,
    from_hz: f64,
    to_hz: f64,
    // Seconds for each time the pitch grows by e.
    slow: f64,
    long: f64,
    amp: f64,
}

/// What was read on one side.
#[derive(Debug, Clone, PartialEq)]
pub struct Swept {
    /// How much louder each pitch comes out, in dB.
    pub gain_db: Vec<f32>,
    /// How far it is turned, in degrees, with the lateness taken out.
    pub phase: Vec<f32>,
    /// How much later each pitch is than it was said to be, in ms.
    pub delay_ms: Vec<f32>,
    /// The second harmonic up to the seventh, in dB against the sound
    /// itself coming out, by the pitch that was played.
    pub harmonics_db: Vec<Vec<f32>>,
    /// How late it is, in frames, as it was heard to be.
    pub late: f64,
    /// Whether it comes out upside down.
    pub upside_down: bool,
}

impl Sweep {
    /// `level_db` is its peak, `seconds` how long it glides.
    pub fn new(rate: f64, seconds: f64, level_db: f64) -> Self {
        // Well under the lowest read, so that it is in full swing by
        // then.
        let from_hz = 5.0;
        let to_hz = (rate * 0.46).min(22_000.0);
        // To a whole number of turns, which is what keeps each
        // harmonic's phase its own.
        let ratio = (to_hz / from_hz).ln();
        let slow = (from_hz * seconds / ratio).round().max(1.0) / from_hz;
        Self {
            rate,
            from_hz,
            to_hz,
            slow,
            long: slow * ratio,
            amp: db_amp(level_db),
        }
    }

    fn at(&self, t: f64) -> f64 {
        if !(0.0..self.long).contains(&t) {
            return 0.0;
        }
        // In from silence and out to it, over an octave and a bit of
        // either end.
        let (come, go) = (self.slow * 0.35, self.slow * 0.06);
        let ease = |x: f64| 0.5 - 0.5 * (PI * x.clamp(0.0, 1.0)).cos();
        let edge = ease(t / come) * ease((self.long - t) / go);
        edge * self.amp * (TAU * self.from_hz * self.slow * (t / self.slow).exp()).sin()
    }

    pub fn frames(&self) -> usize {
        ((BEFORE + self.long + AFTER) * self.rate) as usize
    }

    pub fn sound(&self) -> Stereo {
        let one: Vec<f32> = (0..self.frames())
            .map(|i| self.at(i as f64 / self.rate - BEFORE) as f32)
            .collect();
        [one.clone(), one]
    }

    /// Reads what came back of it. `late` is how late it was said to
    /// be, in frames.
    pub fn read(&self, back: &Stereo, late: f64) -> [Swept; 2] {
        let size = (self.frames() * 2).next_power_of_two();
        let fft = Fft::new(size);
        let spectrum = |of: &[f32]| {
            let (mut re, mut im) = (vec![0.0; size], vec![0.0; size]);
            re.iter_mut().zip(of).for_each(|(to, x)| *to = *x as f64);
            fft.run(&mut re, &mut im, false);
            (re, im)
        };
        let given = spectrum(&self.sound()[0]);
        std::array::from_fn(|ch| self.read_one(&fft, size, &given, spectrum(&back[ch]), late))
    }

    fn read_one(
        &self,
        fft: &Fft,
        size: usize,
        given: &(Vec<f64>, Vec<f64>),
        (br, bi): (Vec<f64>, Vec<f64>),
        late: f64,
    ) -> Swept {
        let (gr, gi) = given;
        let hz = |k: usize| k.min(size - k) as f64 * self.rate / size as f64;
        // Divided by what was given, where it had anything to give.
        // Above its highest note there is only what was made of it, and
        // that is divided by what the glide would have been had it gone
        // on: as strong as it was, falling as it had been.
        let (mut re, mut im) = (vec![0.0; size], vec![0.0; size]);
        let most = (0..size)
            .map(|k| gr[k] * gr[k] + gi[k] * gi[k])
            .fold(0.0, f64::max);
        for k in 0..size {
            let much = gr[k] * gr[k] + gi[k] * gi[k];
            let f = hz(k);
            let inside = f > self.from_hz * 1.2 && f < self.to_hz * 0.98;
            let floor = if inside { most * 1e-12 } else { most * 1e-3 };
            let under = much + floor;
            re[k] = (br[k] * gr[k] + bi[k] * gi[k]) / under;
            im[k] = (bi[k] * gr[k] - br[k] * gi[k]) / under;
        }
        fft.run(&mut re, &mut im, true);
        let echo: Vec<f64> = re.iter().map(|x| x / size as f64).collect();
        let around = |i: isize| echo[i.rem_euclid(size as isize) as usize];

        // The sound itself: the tallest, somewhere it could be.
        let ahead = (self.slow * 0.5 * 2f64.ln() * self.rate) as isize;
        let reach = (AFTER * self.rate) as isize;
        let peak = (-ahead..reach)
            .max_by(|a, b| around(*a).abs().total_cmp(&around(*b).abs()))
            .unwrap_or(0);

        // One echo cut out, and the pitches in it.
        let cut = |n: usize| -> (Vec<f64>, Vec<f64>) {
            let at = |n: usize| peak - ((n as f64).ln() * self.slow * self.rate).round() as isize;
            let middle = at(n);
            let before = (middle - at(n + 1)) / 2;
            let after = match n {
                1 => reach - peak.max(0),
                _ => (at(n - 1) - middle) / 2,
            };
            let (mut re, mut im) = (vec![0.0; size], vec![0.0; size]);
            for i in -before..after {
                // Eased in and out, so the cut is not heard as a sound.
                let edge = match i < 0 {
                    true => 1.0 - (-i as f64 / before as f64),
                    false => 1.0 - (i as f64 / after as f64),
                };
                let shape = (edge * 4.0).min(1.0);
                let ease = 0.5 - 0.5 * (PI * shape).cos();
                re[i.rem_euclid(size as isize) as usize] = around(middle + i) * ease;
            }
            fft.run(&mut re, &mut im, false);
            (re, im)
        };
        let hz_per_bin = self.rate / size as f64;
        let power = |(re, im): &(Vec<f64>, Vec<f64>), k: usize, times: f64| -> f64 {
            let (from, to) = bins(k, hz_per_bin / times, size / 2);
            let sum: f64 = (from..=to).map(|b| re[b] * re[b] + im[b] * im[b]).sum();
            sum / (to - from + 1) as f64
        };

        let first = cut(1);
        let gains: Vec<f64> = (0..POINTS).map(|k| power(&first, k, 1.0)).collect();
        // The phase, from the peak, unrolled along the bins.
        let from_peak = |b: usize| first.1[b].atan2(first.0[b]);
        let more = peak as f64 - late;
        let mut phase = Vec::with_capacity(POINTS);
        let mut delay_ms = Vec::with_capacity(POINTS);
        for k in 0..POINTS {
            let b = (point_hz(k) / hz_per_bin).round() as usize;
            let b = b.clamp(1, size / 2 - 1);
            let turn = from_peak(b) - TAU * b as f64 / size as f64 * more;
            phase.push(wrapped(turn.to_degrees()) as f32);
            // How fast the phase runs on, over a point's width.
            let wide = ((b as f64 * 0.015) as usize).max(1);
            let (lo, hi) = (b.saturating_sub(wide).max(1), (b + wide).min(size / 2 - 1));
            let run: f64 = (lo..hi)
                .map(|b| {
                    let step = from_peak(b + 1) - from_peak(b);
                    (step + PI).rem_euclid(TAU) - PI
                })
                .sum();
            let frames = -run * size as f64 / (TAU * (hi - lo).max(1) as f64) + more;
            delay_ms.push((frames * 1000.0 / self.rate) as f32);
        }
        let harmonics_db = (2..=HARMONICS)
            .map(|n| {
                let echo = cut(n);
                (0..POINTS)
                    .map(|k| match point_hz(k) * n as f64 {
                        // Past what the glide reached there is no telling.
                        hz if hz >= self.to_hz * 0.95 => SILENCE_DB as f32,
                        _ => {
                            let out = gains[k].max(1e-20);
                            power_db(power(&echo, k, n as f64) / out).max(SILENCE_DB) as f32
                        }
                    })
                    .collect()
            })
            .collect();
        Swept {
            gain_db: gains.iter().map(|p| power_db(*p) as f32).collect(),
            phase,
            delay_ms,
            harmonics_db,
            late: peak as f64,
            upside_down: around(peak) < 0.0,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{made, point_of};

    fn swept(rate: f64, level: f64, with: impl FnMut() -> Box<dyn FnMut(f64) -> f64>) -> Swept {
        let sweep = Sweep::new(rate, 3.0, level);
        let back = made::each(&sweep.sound(), with);
        let [left, right] = sweep.read(&back, 0.0);
        assert_eq!(left, right);
        left
    }

    #[test]
    fn left_alone_it_reads_as_nothing_done() {
        for rate in [44_100.0, 48_000.0, 96_000.0] {
            let read = swept(rate, -6.0, || Box::new(|x| x));
            for hz in [20.0, 50.0, 1000.0, 10_000.0, 19_000.0] {
                let k = point_of(hz);
                assert!(
                    read.gain_db[k].abs() < 0.05,
                    "{rate} {hz}: {}",
                    read.gain_db[k]
                );
                assert!(read.phase[k].abs() < 1.0, "{rate} {hz}: {}", read.phase[k]);
                assert!(read.delay_ms[k].abs() < 0.2, "{hz}: {}", read.delay_ms[k]);
                assert!(
                    read.harmonics_db[0][k] < -80.0,
                    "{rate} {hz}: {}",
                    read.harmonics_db[0][k]
                );
            }
            assert_eq!((read.late, read.upside_down), (0.0, false));
        }
    }

    #[test]
    fn a_filter_reads_as_it_is_on_paper_and_a_wait_as_long_as_it_is() {
        let rate = 48_000.0;
        let read = swept(rate, -6.0, || {
            let (mut dark, mut late) = (made::lowpass(800.0, rate), made::late(480));
            Box::new(move |x| -late(dark(x)))
        });
        assert!((read.late - 480.0).abs() <= 2.0, "{}", read.late);
        assert!(read.upside_down);
        for hz in [30.0, 200.0, 800.0, 4000.0, 15_000.0] {
            let k = point_of(hz);
            let (db, _) = made::lowpass_says(800.0, rate, point_hz(k));
            assert!(
                (read.gain_db[k] as f64 - db).abs() < 0.1,
                "{hz}: {}",
                read.gain_db[k]
            );
        }
        assert!((read.delay_ms[point_of(5000.0)] - 10.0).abs() < 0.1);
    }

    #[test]
    fn each_harmonic_is_as_strong_as_the_bend_makes_it() {
        // x + a x^2 + b x^3: for a sine of 0.5, the second is a A^2/2
        // and the third b A^3/4, against A + 3 b A^3/4.
        let (a, b, amp) = (0.1, 0.2, 0.5);
        let read = swept(48_000.0, crate::amp_db(amp), || {
            Box::new(move |x| x + a * x * x + b * x * x * x)
        });
        let first = amp + 0.75 * b * amp.powi(3);
        let want = [a * amp * amp / 2.0 / first, b * amp.powi(3) / 4.0 / first];
        for hz in [100.0, 1000.0, 5000.0] {
            let k = point_of(hz);
            for (n, want) in want.iter().enumerate() {
                let got = read.harmonics_db[n][k] as f64;
                let want = crate::amp_db(*want);
                assert!(
                    (got - want).abs() < 0.6,
                    "{hz} harmonic {}: {got} {want}",
                    n + 2
                );
            }
            assert!(read.harmonics_db[2][k] < -70.0, "{hz}: no fourth");
            assert!((read.gain_db[k] as f64 - crate::amp_db(first / amp)).abs() < 0.1);
        }
        // One that would be past the highest is not made up.
        assert_eq!(read.harmonics_db[1][point_of(12_000.0)], SILENCE_DB as f32);
    }
}
