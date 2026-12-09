//! Dither: the last thing before a file of fewer bits than the sound
//! was made with. Each sample is rounded to the file's word length,
//! and before it is, a little noise is added, the difference of two
//! random numbers, so that what rounding loses is a steady hiss and not
//! distortion that follows the sound: a note fading out fades into the
//! hiss instead of breaking into steps (Lipshitz, Wannamaker and
//! Vanderkooy, 1992).
//!
//! Shaped, each rounding's error is fed back through a filter so that
//! the hiss moves out of the part of the pitch range the ear hears best
//! and into the part it hears least. The filter is worked out for the
//! rate the session runs at, from the threshold of hearing in quiet
//! (Terhardt, 1979), so at 96 kHz the hiss goes above 20 kHz, where a
//! filter made for 44.1 kHz would leave it in reach. Fed back this way
//! the hiss is lowered where it is heard by as much as it is raised
//! where it is not, in the mean of the decibels (Gerzon and Craven,
//! 1989).
//!
//! No output lands further from its input than `headroom()`, so a
//! ceiling set that much lower still holds with dither on. Digital
//! silence stays silent, as with iZotope's dither: from the start, and
//! after a run of exact noughts on both sides.

use std::f64::consts::{PI, TAU};

/// The word lengths a master can be dithered to, in the order of
/// `kit::dither`'s choices after Off.
pub const DITHER_BITS: [u32; 5] = [24, 22, 20, 18, 16];

/// How far the hiss is moved to where the ear hears least.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DitherShape {
    /// The hiss even across the pitch range.
    Flat,
    /// Half the ear's curve, in decibels, and never more than 15 dB
    /// over the hiss at its lowest.
    Gentle,
    /// The whole of the ear's curve, to 40 dB over the hiss at its
    /// lowest.
    Strong,
}

impl DitherShape {
    /// In the order of `kit::dither_shape`'s choices.
    pub const ALL: [DitherShape; 3] = [Self::Flat, Self::Gentle, Self::Strong];

    /// The shape at `choice` in `kit::dither_shape`'s list.
    pub fn from_choice(choice: usize) -> Self {
        Self::ALL[choice.min(Self::ALL.len() - 1)]
    }

    // How much of the ear's curve the hiss takes, as a share of its
    // decibels, and how far over its lowest the curve may rise.
    fn curve(self) -> (f64, f64) {
        match self {
            Self::Flat => (0.0, 0.0),
            Self::Gentle => (0.5, 30.0),
            Self::Strong => (1.0, 40.0),
        }
    }
}

// Taps of the filter each rounding's error is fed back through: as
// many as follow the ear's curve to within a decibel where it is heard
// at 44.1 kHz, and few enough to cost nothing.
const ORDER: usize = 12;
// Points across the band the ear's curve is read at for the design.
const GRID: usize = 2048;
// Below this the curve is held level: the hiss is not moved into the
// low end, where a loud playback would find it.
const LOWEST_HZ: f64 = 1000.0;
// Exact noughts in a row on both sides before the dither stops.
const QUIET_RUN: u32 = 64;
// The most one rounding can be off, dither and all, in steps of the
// last bit: a step of noise and half a step of rounding.
const MOST_ERROR: f64 = 1.5;

/// The threshold of hearing in quiet at `hz`, in dB (Terhardt, 1979).
pub(crate) fn hearing_threshold_db(hz: f64) -> f64 {
    let k = hz.max(20.0) / 1000.0;
    3.64 * k.powf(-0.8) - 6.5 * (-0.6 * (k - 3.3).powi(2)).exp() + 1e-3 * k.powi(4)
}

// The filter for `shape` at `rate`. The error fed back through it
// comes out shaped as the ear's curve: it is the curve's own factor
// with nothing to spare in delay (its minimum phase), found as the
// predictor of a sound whose spectrum is the curve upside down
// (Levinson's recursion). Taps are the filter's after its first, which
// is one.
fn designed(rate: f64, shape: DitherShape) -> [f64; ORDER] {
    let flat = [0.0; ORDER];
    let (share, most) = shape.curve();
    if share == 0.0 {
        return flat;
    }
    let at = |i: usize| (i as f64 + 0.5) / GRID as f64 * PI;
    let ear = |w: f64| hearing_threshold_db((w / TAU * rate).max(LOWEST_HZ));
    let lowest = (0..GRID).map(|i| ear(at(i))).fold(f64::INFINITY, f64::min);
    // How alike the curve upside down is to itself a few samples on.
    let mut alike = [0.0f64; ORDER + 1];
    for i in 0..GRID {
        let w = at(i);
        let db = share * (ear(w) - lowest).clamp(0.0, most);
        let power = 10f64.powf(-db / 10.0);
        for (k, sum) in alike.iter_mut().enumerate() {
            *sum += power * (k as f64 * w).cos();
        }
    }
    let mut filter = [0.0f64; ORDER + 1];
    filter[0] = 1.0;
    let mut left = alike[0];
    for i in 1..=ORDER {
        let ahead: f64 = alike[i] + (1..i).map(|j| filter[j] * alike[i - j]).sum::<f64>();
        let turn = -ahead / left;
        let before = filter;
        for j in 1..i {
            filter[j] = before[j] + turn * before[i - j];
        }
        filter[i] = turn;
        left *= 1.0 - turn * turn;
    }
    let mut taps = flat;
    taps.copy_from_slice(&filter[1..]);
    // A curve the recursion cannot follow leaves the hiss flat.
    match taps.iter().all(|t| t.is_finite()) && left > 0.0 {
        true => taps,
        false => flat,
    }
}

/// Dither for a left and a right, to a word length and a shape.
#[derive(Debug, Clone)]
pub struct Dither {
    // Each shape's filter at this rate, in `DitherShape::ALL`'s order.
    filters: [[f64; ORDER]; 3],
    bits: Option<u32>,
    shape: DitherShape,
    // One step of the last bit, where full scale is one.
    step: f64,
    // Each side's last roundings' errors, in steps, newest first.
    errors: [[f64; ORDER]; 2],
    noise: u64,
    zeros: u32,
}

// Where the noise starts: any number but nought, the same each time,
// so a render made twice is the same to the bit.
const SEED: u64 = 0x9E37_79B9_7F4A_7C15;

impl Dither {
    /// Off until `set`. Works out the shapes for `rate`, which is the
    /// only work it does that is not light.
    pub fn new(rate: f32) -> Self {
        let rate = rate as f64;
        Self {
            filters: DitherShape::ALL.map(|shape| designed(rate, shape)),
            bits: None,
            shape: DitherShape::Strong,
            step: 1.0,
            errors: [[0.0; ORDER]; 2],
            noise: SEED,
            // It starts as if it had heard silence, so a render that
            // begins in silence begins silent.
            zeros: QUIET_RUN,
        }
    }

    /// The word length to round to, or none for off, and the shape.
    /// A change forgets the errors being fed back, which belong to the
    /// old step.
    pub fn set(&mut self, bits: Option<u32>, shape: DitherShape) {
        if (bits, shape) == (self.bits, self.shape) {
            return;
        }
        self.bits = bits;
        self.shape = shape;
        self.step = bits.map_or(1.0, |b| 0.5f64.powi(b as i32 - 1));
        self.errors = [[0.0; ORDER]; 2];
    }

    /// Forgets the errors, and starts the noise again where it began.
    pub fn reset(&mut self) {
        self.errors = [[0.0; ORDER]; 2];
        self.noise = SEED;
        self.zeros = QUIET_RUN;
    }

    /// How far any output can land from its input, where full scale is
    /// one: nought when off.
    pub fn headroom(&self) -> f32 {
        match self.bits {
            None => 0.0,
            Some(_) => {
                let fed: f64 = self.filters[self.shape as usize]
                    .iter()
                    .map(|t| t.abs())
                    .sum();
                (MOST_ERROR * self.step * (1.0 + fed)) as f32
            }
        }
    }

    // A number from nought up to one, of the noise's next 53 bits
    // (xorshift64*).
    #[inline]
    fn uniform(&mut self) -> f64 {
        let mut x = self.noise;
        x ^= x >> 12;
        x ^= x << 25;
        x ^= x >> 27;
        self.noise = x;
        (x.wrapping_mul(0x2545_F491_4F6C_DD1D) >> 11) as f64 / (1u64 << 53) as f64
    }

    /// One sample of each side, rounded and dithered.
    #[inline]
    pub fn next(&mut self, left: f32, right: f32) -> (f32, f32) {
        let Some(bits) = self.bits else {
            return (left, right);
        };
        if left == 0.0 && right == 0.0 {
            self.zeros = self.zeros.saturating_add(1);
            if self.zeros >= QUIET_RUN {
                self.errors = [[0.0; ORDER]; 2];
                return (0.0, 0.0);
            }
        } else {
            self.zeros = 0;
        }
        let taps = self.filters[self.shape as usize];
        let top = (1u64 << (bits - 1)) as f64;
        let mut out = [left, right];
        for (side, sample) in out.iter_mut().enumerate() {
            let noise = self.uniform() - self.uniform();
            let errors = &mut self.errors[side];
            let fed: f64 = taps.iter().zip(errors.iter()).map(|(t, e)| t * e).sum();
            let aim = *sample as f64 / self.step + fed;
            let rounded = (aim + noise).round().clamp(-top, top - 1.0);
            errors.copy_within(0..ORDER - 1, 1);
            errors[0] = (rounded - aim).clamp(-MOST_ERROR, MOST_ERROR);
            *sample = (rounded * self.step) as f32;
        }
        (out[0], out[1])
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::bands::Fft;

    fn dithered(
        rate: f32,
        bits: Option<u32>,
        shape: DitherShape,
        x: &[(f32, f32)],
    ) -> Vec<(f32, f32)> {
        let mut dither = Dither::new(rate);
        dither.set(bits, shape);
        x.iter().map(|&(l, r)| dither.next(l, r)).collect()
    }

    fn tone(rate: f32, hz: f64, peak: f64, n: usize) -> Vec<(f32, f32)> {
        (0..n)
            .map(|i| {
                let v = (peak * (TAU * hz * i as f64 / rate as f64).sin()) as f32;
                (v, v)
            })
            .collect()
    }

    // How strong a tone at `hz` is in `x`, as a peak.
    fn level_of(x: &[f64], rate: f32, hz: f64) -> f64 {
        let (mut re, mut im) = (0.0, 0.0);
        for (i, v) in x.iter().enumerate() {
            let w = TAU * hz * i as f64 / rate as f64;
            re += v * w.cos();
            im += v * w.sin();
        }
        2.0 * (re * re + im * im).sqrt() / x.len() as f64
    }

    // The error's power at each point across the band, averaged over
    // stretches of 4096 with a Hann window, and the frequency of each.
    fn spectrum(error: &[f64], rate: f32) -> Vec<(f64, f64)> {
        const N: usize = 4096;
        let fft = Fft::new(N);
        let window: Vec<f64> = (0..N)
            .map(|i| 0.5 - 0.5 * (TAU * i as f64 / N as f64).cos())
            .collect();
        let mut power = vec![0.0; N / 2];
        let parts = error.len() / N;
        for part in 0..parts {
            let mut re: Vec<f64> = (0..N).map(|i| error[part * N + i] * window[i]).collect();
            let mut im = vec![0.0; N];
            fft.run(&mut re, &mut im, false);
            for (k, p) in power.iter_mut().enumerate() {
                *p += re[k] * re[k] + im[k] * im[k];
            }
        }
        power
            .into_iter()
            .enumerate()
            .map(|(k, p)| (k as f64 * rate as f64 / N as f64, p / parts as f64))
            .collect()
    }

    // The error's power from `from` to `to` Hz, each point weighted by
    // `weight` in dB, in dB.
    fn weighted(spectrum: &[(f64, f64)], from: f64, to: f64, weight: impl Fn(f64) -> f64) -> f64 {
        let sum: f64 = spectrum
            .iter()
            .filter(|(hz, _)| *hz >= from && *hz <= to)
            .map(|(hz, p)| p * 10f64.powf(weight(*hz) / 10.0))
            .sum();
        10.0 * sum.log10()
    }

    // The ITU-R BS.468 weighting, in dB: how noise is measured for how
    // loud it sounds.
    fn itu_468_db(f: f64) -> f64 {
        let h1 = -4.737_338_981_378_384e-24 * f.powi(6) + 2.043_828_333_606_125e-15 * f.powi(4)
            - 1.363_894_795_463_638e-7 * f.powi(2)
            + 1.0;
        let h2 = 1.306_612_257_412_824e-19 * f.powi(5) - 2.118_150_887_518_656e-11 * f.powi(3)
            + 5.559_488_023_498_642e-4 * f;
        18.2 + 20.0 * (1.246_332_637_532_143e-4 * f / (h1 * h1 + h2 * h2).sqrt()).log10()
    }

    // A quiet stretch of noise, as a stand-in for a sound to dither,
    // never exactly nought.
    fn hush(n: usize) -> Vec<(f32, f32)> {
        let mut seed = 7u64;
        (0..n)
            .map(|_| {
                seed = seed.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1);
                let v = ((seed >> 33) as f64 / (1u64 << 31) as f64 - 0.5) * 1e-3;
                (v as f32, -v as f32)
            })
            .collect()
    }

    fn errors(x: &[(f32, f32)], y: &[(f32, f32)]) -> Vec<f64> {
        x.iter()
            .zip(y)
            .map(|(a, b)| b.0 as f64 - a.0 as f64)
            .collect()
    }

    #[test]
    fn off_it_leaves_every_sample_as_it_was() {
        let x = tone(48_000.0, 997.0, 0.7, 4800);
        for shape in DitherShape::ALL {
            assert_eq!(dithered(48_000.0, None, shape, &x), x);
        }
        assert_eq!(Dither::new(48_000.0).headroom(), 0.0);
    }

    #[test]
    fn every_sample_lands_on_the_word_length_it_is_dithered_to() {
        let x = tone(44_100.0, 1234.5, 0.8, 4410);
        for bits in DITHER_BITS {
            for shape in DitherShape::ALL {
                let top = (1u64 << (bits - 1)) as f64;
                for (l, r) in dithered(44_100.0, Some(bits), shape, &x) {
                    for v in [l as f64 * top, r as f64 * top] {
                        assert_eq!(v, v.round(), "{bits} bits, {shape:?}: {v}");
                    }
                }
            }
        }
    }

    // What makes it dither and not rounding: wherever the sound sits
    // between two steps, the error is the same noise, with no mean
    // that follows the sound and as much of it.
    #[test]
    fn the_error_is_the_same_hiss_wherever_the_sound_sits_between_two_steps() {
        let step = 0.5f64.powi(15);
        let mut heard = Vec::new();
        for part in [0.0, 0.1, 0.25, 0.5, 0.75, 0.9] {
            let level = ((100.0 + part) * step) as f32;
            let x = vec![(level, level); 200_000];
            let e = errors(&x, &dithered(48_000.0, Some(16), DitherShape::Flat, &x));
            let mean = e.iter().sum::<f64>() / e.len() as f64 / step;
            let power = e.iter().map(|v| v * v).sum::<f64>() / e.len() as f64 / (step * step);
            assert!(mean.abs() < 0.01, "{part} of a step: mean {mean}");
            // A quarter of a step squared: a sixth from the noise and a
            // twelfth from rounding.
            assert!(
                (power - 0.25).abs() < 0.01,
                "{part} of a step: power {power}"
            );
            heard.push(power);
        }
        // Rounding alone would leave an error that is all mean: a
        // tenth of a step under, then a quarter, then none.
        assert!(heard.iter().all(|p| (p - heard[0]).abs() < 0.01));
    }

    #[test]
    fn a_tone_under_the_last_bit_comes_through_as_a_tone_in_the_hiss() {
        // Rounding alone leaves nothing of a tone a third of a step
        // high, and of one a step and a half high leaves steps that
        // are full of its third harmonic, with the tone itself 2 dB
        // down. Dithered, both come through at their level, and no
        // harmonic stands out of the hiss.
        let rate = 44_100.0;
        let step = 0.5f64.powi(15);
        let n = 441_000;
        for (steps, shape) in [
            (0.33, DitherShape::Flat),
            (1.5, DitherShape::Flat),
            (1.5, DitherShape::Strong),
        ] {
            let x = tone(rate, 1000.0, steps * step, n);
            let rounded: Vec<f64> = x
                .iter()
                .map(|v| (v.0 as f64 / step).round() * step)
                .collect();
            let y: Vec<f64> = dithered(rate, Some(16), shape, &x)
                .iter()
                .map(|v| v.0 as f64)
                .collect();
            let got = level_of(&y, rate, 1000.0) / step;
            assert!(
                (got - steps).abs() < 0.03 * steps.max(1.0),
                "{steps} steps, {shape:?}: {got}"
            );
            let third = level_of(&y, rate, 3000.0) / step;
            assert!(
                third < 0.02,
                "{steps} steps, {shape:?}: third harmonic {third} steps"
            );
            if steps < 0.5 {
                assert!(rounded.iter().all(|v| *v == 0.0));
            } else {
                assert!(level_of(&rounded, rate, 3000.0) / step > 0.2);
            }
        }
    }

    // Each row: the rate, the least the strong shape takes off the
    // hiss where the ear hears it, weighted by the threshold of hearing
    // and by ITU-R 468, and the least the gentle shape takes by the
    // threshold, all against flat, in dB.
    #[test]
    fn shaped_the_hiss_moves_from_where_the_ear_hears_best_to_where_it_hears_least() {
        let ear = |hz: f64| -hearing_threshold_db(hz);
        for (rate, strong, strong_468, gentle) in [
            (44_100.0, 15.0, 3.0, 6.0),
            (48_000.0, 16.0, 4.5, 6.5),
            (96_000.0, 24.0, 13.0, 9.0),
        ] {
            let x = hush(1 << 19);
            let heard = |shape| {
                let y = dithered(rate, Some(16), shape, &x);
                let s = spectrum(&errors(&x, &y), rate);
                (
                    weighted(&s, 20.0, 20_000.0, ear),
                    weighted(&s, 20.0, 20_000.0, itu_468_db),
                    s,
                )
            };
            let (flat, flat_468, flat_s) = heard(DitherShape::Flat);
            let (gently, _, _) = heard(DitherShape::Gentle);
            let (shaped, shaped_468, shaped_s) = heard(DitherShape::Strong);
            assert!(
                flat - shaped > strong,
                "{rate}: strong {:.1} dB under flat by ear",
                flat - shaped
            );
            assert!(
                flat_468 - shaped_468 > strong_468,
                "{rate}: {:.1} by 468",
                flat_468 - shaped_468
            );
            assert!(
                flat - gently > gentle,
                "{rate}: gentle {:.1} dB under",
                flat - gently
            );
            assert!(flat - gently < flat - shaped);
            // Where the ear is keenest it is far quieter; above where
            // it hears, louder: moved, not taken away.
            let band = |s: &[(f64, f64)], from, to| weighted(s, from, to, |_| 0.0);
            assert!(band(&flat_s, 2500.0, 4500.0) - band(&shaped_s, 2500.0, 4500.0) > 18.0);
            let top = rate as f64 / 2.0;
            assert!(band(&shaped_s, 16_000.0, top) > band(&flat_s, 16_000.0, top));
        }
    }

    #[test]
    fn no_output_lands_further_from_its_input_than_its_headroom() {
        for rate in [44_100.0, 48_000.0, 96_000.0, 192_000.0] {
            let x = tone(rate, 3001.0, 0.9, 48_000);
            for bits in DITHER_BITS {
                for shape in DitherShape::ALL {
                    let mut dither = Dither::new(rate);
                    dither.set(Some(bits), shape);
                    let room = dither.headroom() as f64;
                    let step = 0.5f64.powi(bits as i32 - 1);
                    assert!(room >= 1.5 * step && room < 40.0 * step, "{room}");
                    for &(l, r) in &x {
                        let (a, b) = dither.next(l, r);
                        assert!(((a - l) as f64).abs() <= room && ((b - r) as f64).abs() <= room);
                    }
                }
            }
        }
    }

    #[test]
    fn digital_silence_stays_silent_and_the_sound_after_it_is_dithered_again() {
        // From the start, and again after a sound, once the run of
        // noughts is long enough.
        let mut x = vec![(0.0f32, 0.0f32); 48_000];
        x.extend(tone(48_000.0, 440.0, 0.5, 4800));
        x.extend(vec![(0.0f32, 0.0f32); 4800]);
        for shape in DitherShape::ALL {
            let y = dithered(48_000.0, Some(16), shape, &x);
            assert!(
                y[QUIET_RUN as usize..48_000]
                    .iter()
                    .all(|v| *v == (0.0, 0.0)),
                "{shape:?}"
            );
            let moved = y[48_000..]
                .iter()
                .zip(&x[48_000..])
                .filter(|(a, b)| a != b)
                .count();
            assert!(moved > 4000, "{shape:?}: {moved}");
        }
    }

    #[test]
    fn the_two_sides_get_as_much_hiss_and_none_of_it_shared() {
        let x: Vec<(f32, f32)> = hush(1 << 18).into_iter().map(|(l, _)| (l, l)).collect();
        for shape in DitherShape::ALL {
            let y = dithered(48_000.0, Some(16), shape, &x);
            let (l, r): (Vec<f64>, Vec<f64>) = y
                .iter()
                .zip(&x)
                .map(|(a, b)| ((a.0 - b.0) as f64, (a.1 - b.1) as f64))
                .unzip();
            let power = |e: &[f64]| e.iter().map(|v| v * v).sum::<f64>();
            let shared =
                l.iter().zip(&r).map(|(a, b)| a * b).sum::<f64>() / (power(&l) * power(&r)).sqrt();
            let apart = 10.0 * (power(&l) / power(&r)).log10();
            assert!(apart.abs() < 0.1, "{shape:?}: {apart} dB apart");
            assert!(shared.abs() < 0.01, "{shape:?}: {shared} shared");
        }
    }

    #[test]
    fn at_any_rate_a_host_may_ask_for_the_shapes_hold_and_stay_within_their_headroom() {
        for rate in [1000.0, 8000.0, 22_050.0, 44_100.0, 384_000.0, 768_000.0] {
            let x = tone(rate, 211.0, 0.5, 20_000);
            for shape in DitherShape::ALL {
                let mut dither = Dither::new(rate);
                dither.set(Some(16), shape);
                let room = dither.headroom();
                assert!(
                    room.is_finite() && room < 0.002,
                    "{rate}, {shape:?}: {room}"
                );
                for &(l, r) in &x {
                    let (a, b) = dither.next(l, r);
                    assert!(
                        (a - l).abs() <= room && (b - r).abs() <= room,
                        "{rate}, {shape:?}"
                    );
                }
            }
        }
    }

    #[test]
    fn a_new_word_length_mid_stream_starts_clean_and_a_reset_repeats_itself() {
        let x = tone(48_000.0, 997.0, 0.5, 9600);
        let mut dither = Dither::new(48_000.0);
        dither.set(Some(16), DitherShape::Strong);
        let first: Vec<_> = x.iter().map(|&(l, r)| dither.next(l, r)).collect();
        dither.set(Some(24), DitherShape::Strong);
        let room = dither.headroom();
        for &(l, r) in &x {
            let (a, b) = dither.next(l, r);
            assert!((a - l).abs() <= room && (b - r).abs() <= room);
        }
        dither.set(Some(16), DitherShape::Strong);
        dither.reset();
        let again: Vec<_> = x.iter().map(|&(l, r)| dither.next(l, r)).collect();
        assert_eq!(first, again);
    }
}
