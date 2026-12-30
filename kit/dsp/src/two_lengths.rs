//! `Frames` at two lengths at once: long ones for the bass, where two
//! notes stand a few Hz apart, and short ones for the top, where a hit
//! is over in a few milliseconds. One length has to choose between them.
//!
//! The sound is parted first, by a filter with no turn of phase: what is
//! under the border, and all the rest, which is what came in less that.
//! So the two add up to what came in whatever the filter is, and left
//! alone they join without a seam. Each goes through frames of its own,
//! the short ones made to wait until they are as late as the long.
//!
//! What is done in the two has to be the same thing for the join to stay
//! hidden once something is: near the border both hold some of a tone,
//! and a gain at a pitch is to be the one gain in both. `change` is told
//! which it has, and a bin's pitch is `k * rate / size` in either.

use crate::{Bands, Frames, LATENCIES_MS, Spectra};

/// Which of the two lengths a frame is of.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Length {
    /// What is under the border.
    Long,
    /// What is over it.
    Short,
}

pub struct TwoLengths {
    split: Bands,
    long: Frames,
    short: Frames,
    // The short ones' sound, waiting for the long.
    held: [Vec<f32>; 2],
    at: usize,
    // The parting filter's taps from its middle out, and the rate.
    under: Vec<f64>,
    rate: f64,
}

impl TwoLengths {
    /// Frames as near `long_ms` and `short_ms` as there are, parted at
    /// `border` Hz. Allocates.
    pub fn new(rate: f32, (long_ms, short_ms): (f32, f32), border: f32) -> Self {
        // Long enough for the filter to fall within an octave.
        let ms = LATENCIES_MS
            .into_iter()
            .find(|ms| *ms as f32 >= 5_000.0 / border)
            .unwrap_or(LATENCIES_MS[LATENCIES_MS.len() - 1]);
        let half = (ms as f32 * 0.001 * rate).round() as usize;
        let long = Frames::new(Frames::size_for(rate, long_ms));
        let short = Frames::new(Frames::size_for(rate, short_ms).min(long.size()));
        let waits = long.delay() - short.delay();
        let tap = under(border, rate, half);
        Self {
            under: (0..=half).map(&tap).collect(),
            rate: rate as f64,
            split: Bands::shaped(rate, ms, tap),
            held: std::array::from_fn(|_| vec![0.0; waits.max(1)]),
            long,
            short,
            at: 0,
        }
    }

    /// The frames of a length, for their size and their step.
    pub fn frames(&self, length: Length) -> &Frames {
        match length {
            Length::Long => &self.long,
            Length::Short => &self.short,
        }
    }

    /// How much of a sound at `hz` is in the frames of a length: the two
    /// come to one. Slow: for working out once what is asked of a bin.
    pub fn share(&self, length: Length, hz: f64) -> f64 {
        let turn = std::f64::consts::TAU * hz / self.rate;
        let after = self.under.iter().enumerate().skip(1);
        let low = self.under[0]
            + 2.0
                * after
                    .map(|(n, tap)| tap * (turn * n as f64).cos())
                    .sum::<f64>();
        match length {
            Length::Long => low,
            Length::Short => 1.0 - low,
        }
    }

    /// How long after a sound comes in a frame of a length that has just
    /// ended is of it, in samples.
    pub fn waits(&self, length: Length) -> usize {
        self.split.delay()
            + match length {
                Length::Long => 0,
                Length::Short => self.long.delay() - self.short.delay(),
            }
    }

    /// How late what comes out is, in samples.
    pub fn delay(&self) -> usize {
        self.split.delay() + self.long.delay()
    }

    pub fn reset(&mut self) {
        self.split.reset();
        self.long.reset();
        self.short.reset();
        self.held.iter_mut().for_each(|h| h.fill(0.0));
        self.at = 0;
    }

    /// One sample of each sound in, and of each out, `delay()` late.
    /// `change` is called once for each frame of each length.
    #[inline]
    pub fn next(
        &mut self,
        first: f32,
        second: f32,
        change: &mut impl FnMut(Length, Spectra),
    ) -> (f64, f64) {
        let came = [first, second];
        // What is over the border is what the filter leaves of the sound
        // once what is under is taken; what is under is the rest.
        let over: [f32; 2] = std::array::from_fn(|k| self.split.next(k, came[k], 0.0));
        let low: [f32; 2] = std::array::from_fn(|k| self.split.wait(k, came[k]) - over[k]);
        let waits = self.long.delay() > self.short.delay();
        let high: [f32; 2] = std::array::from_fn(|k| match waits {
            true => std::mem::replace(&mut self.held[k][self.at], over[k]),
            false => over[k],
        });
        self.at = if self.at + 1 == self.held[0].len() {
            0
        } else {
            self.at + 1
        };
        let long = self.long.next(low[0], low[1], |s| change(Length::Long, s));
        let short = self
            .short
            .next(high[0], high[1], |s| change(Length::Short, s));
        (long.0 + short.0, long.1 + short.1)
    }
}

// What is under `hz`, as a filter with no turn of phase `half` samples
// long either way: tap `n` from its middle. A sinc under Blackman's
// window, whose taps add up to one.
fn under(hz: f32, rate: f32, half: usize) -> impl Fn(usize) -> f64 {
    use std::f64::consts::PI;
    let turn = std::f64::consts::TAU * hz as f64 / rate as f64;
    let tap = move |n: usize| {
        let at = n as f64 * PI / (half + 1) as f64;
        let window = 0.42 + 0.5 * at.cos() + 0.08 * (2.0 * at).cos();
        let sinc = match n {
            0 => 1.0,
            _ => (turn * n as f64).sin() / (turn * n as f64),
        };
        sinc * window
    };
    let scale = 1.0 / (tap(0) + 2.0 * (1..=half).map(tap).sum::<f64>());
    move |n| scale * tap(n)
}

#[cfg(test)]
mod tests {
    use super::*;

    const RATE: f32 = 48_000.0;
    // What the tests part at, and the two lengths, in ms.
    const BORDER: f32 = 500.0;
    const LENGTHS: (f32, f32) = (170.0, 10.0);

    fn tone(hz: f64, n: usize) -> Vec<f32> {
        (0..n)
            .map(|i| (std::f64::consts::TAU * (hz * i as f64 / RATE as f64).fract()).sin() as f32)
            .collect()
    }

    // How loud a tone at `hz` is in the last half of `x`.
    fn part(x: &[f64], hz: f64) -> f64 {
        let from = x.len() / 2;
        // A window, so that a neighbour a few Hz off is not counted.
        let n = (x.len() - from) as f64;
        let (re, im) = x[from..]
            .iter()
            .enumerate()
            .fold((0.0, 0.0), |(re, im), (i, x)| {
                let turn = std::f64::consts::TAU * (hz * i as f64 / RATE as f64).fract();
                let window = 1.0 - (std::f64::consts::TAU * i as f64 / n).cos();
                (re + x * window * turn.sin(), im + x * window * turn.cos())
            });
        2.0 * re.hypot(im) / n
    }

    fn db(x: f64) -> f64 {
        20.0 * x.max(1e-12).log10()
    }

    // `x` through both lengths, or through one alone, with each bin of
    // every frame turned up by `gain` of its pitch.
    fn both(x: &[f32], gain: impl Fn(f64) -> f64) -> (Vec<f64>, usize) {
        let mut two = TwoLengths::new(RATE, LENGTHS, BORDER);
        let bins = [Length::Long, Length::Short].map(|l| RATE as f64 / two.frames(l).size() as f64);
        let mut change = |length: Length, s: Spectra| scale(s, bins[length as usize], &gain);
        let out = x.iter().map(|&x| two.next(x, 0.0, &mut change).0).collect();
        (out, two.delay())
    }

    fn one(x: &[f32], ms: f32, gain: impl Fn(f64) -> f64) -> (Vec<f64>, usize) {
        let mut frames = Frames::new(Frames::size_for(RATE, ms));
        let bin = RATE as f64 / frames.size() as f64;
        let out = x
            .iter()
            .map(|&x| frames.next(x, 0.0, |s| scale(s, bin, &gain)).0)
            .collect();
        (out, frames.delay())
    }

    fn scale(s: Spectra, bin: f64, gain: &impl Fn(f64) -> f64) {
        let (re, im) = s.first;
        for (k, (re, im)) in re.iter_mut().zip(im).enumerate() {
            let by = gain(k as f64 * bin);
            (*re, *im) = (*re * by, *im * by);
        }
    }

    #[test]
    fn left_alone_the_two_lengths_join_into_what_came_in() {
        for (rate, border) in [(44_100.0, 300.0), (48_000.0, 500.0), (96_000.0, 1000.0)] {
            let mut two = TwoLengths::new(rate, LENGTHS, border);
            let late = two.delay();
            let mut state = 1u32;
            let mut noise = || {
                state = state.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
                (state >> 8) as f32 / (1u32 << 24) as f32 - 0.5
            };
            let came: Vec<[f32; 2]> = (0..late * 3).map(|_| [noise(), noise()]).collect();
            for i in 0..came.len() {
                let (a, b) = two.next(came[i][0], came[i][1], &mut |_, _| {});
                if i >= late {
                    let want = came[i - late];
                    let off = (a - want[0] as f64).abs().max((b - want[1] as f64).abs());
                    assert!(off < 3e-7, "{rate}: {off} at {i}");
                }
            }
        }
    }

    #[test]
    fn two_bass_notes_a_few_hz_apart_are_told_apart_where_short_frames_run_them_together() {
        // A low E and the G over it, and the G is taken out: 16 Hz of
        // the spectrum about it.
        let (e, g) = (82.41, 98.0);
        let n = 96_000;
        let pair: Vec<f32> = tone(e, n)
            .iter()
            .zip(tone(g, n))
            .map(|(a, b)| 0.4 * (a + b))
            .collect();
        let taken = |hz: f64| if (hz - g).abs() < 8.0 { 0.0 } else { 1.0 };
        let (out, _) = both(&pair, taken);
        let (kept, left) = (db(part(&out, e) / 0.4), db(part(&out, g) / 0.4));
        assert!(kept.abs() < 0.5, "the E is {kept:.1} dB from what it was");
        assert!(left < -40.0, "the G is only {left:.1} dB down");
        // At the length a plugin would take for everything the same cut
        // takes half of the E with it, and leaves a quarter of the G.
        let (out, _) = one(&pair, 43.0, taken);
        let (kept, left) = (db(part(&out, e) / 0.4), db(part(&out, g) / 0.4));
        assert!(kept < -5.0, "one length keeps the E too: {kept:.1} dB");
        assert!(left > -15.0, "one length takes the G too: {left:.1} dB");
    }

    #[test]
    fn a_hi_hat_is_not_smeared_ahead_of_its_hit_where_long_frames_smear_it() {
        // A burst of noise over 7 kHz that is gone in 30 ms, and a
        // change with sharp edges in pitch, which is what spreads a hit
        // over the whole of a frame: every other 300 Hz taken out.
        let hit = 48_000;
        let mut state = 7u32;
        let mut last = [0.0f32; 2];
        let hat: Vec<f32> = (0..hit + 24_000)
            .map(|i| {
                state = state.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
                let x = (state >> 8) as f32 / (1u32 << 24) as f32 - 0.5;
                // Twice the difference of neighbours: only the top.
                let high = x - 2.0 * last[0] + last[1];
                last = [x, last[0]];
                match i >= hit {
                    true => 0.3 * high * (-((i - hit) as f32) / (0.006 * RATE)).exp(),
                    false => 0.0,
                }
            })
            .collect();
        let combed = |hz: f64| ((hz / 300.0) as usize % 2) as f64;
        // What is there from the start to 12 ms before the hit, against
        // the hit itself.
        let ahead = |(out, late): (Vec<f64>, usize)| {
            let at = hit + late;
            let power = |x: &[f64]| x.iter().map(|x| x * x).sum::<f64>();
            let before = power(&out[at - 9_600..at - 576]);
            10.0 * (before / power(&out[at..at + 4_800])).max(1e-20).log10()
        };
        let (two, long) = (ahead(both(&hat, combed)), ahead(one(&hat, 170.0, combed)));
        let middling = ahead(one(&hat, 43.0, combed));
        assert!(two < -60.0, "ahead of the hit there is {two:.1} dB of it");
        assert!(
            long > -25.0,
            "the long frames do not smear it: {long:.1} dB"
        );
        assert!(middling > -30.0, "nor do the middling: {middling:.1} dB");
    }

    #[test]
    fn a_gain_that_changes_with_pitch_has_no_seam_at_the_border() {
        // 6 dB an octave down from 100 Hz up, right through the border.
        let slope = |hz: f64| (100.0 / hz.max(100.0)).max(0.01);
        for hz in [200.0, 350.0, 420.0, 500.0, 590.0, 700.0, 1000.0, 3000.0] {
            let (out, _) = both(&tone(hz, 96_000), slope);
            let off = db(part(&out, hz)) - db(slope(hz));
            assert!(off.abs() < 0.5, "{hz} Hz: {off:.2} dB");
        }
        // And one gain for all of it is that gain.
        for hz in [420.0, 500.0, 590.0] {
            let (out, _) = both(&tone(hz, 96_000), |_| 0.25);
            let off = db(part(&out, hz)) + 12.0412;
            assert!(off.abs() < 0.01, "{hz} Hz: {off:.3} dB");
        }
    }

    #[test]
    fn after_a_reset_it_is_as_it_was_when_made() {
        let x = tone(300.0, 20_000);
        let mut two = TwoLengths::new(RATE, LENGTHS, BORDER);
        let run = |two: &mut TwoLengths| -> Vec<(f64, f64)> {
            x.iter()
                .map(|&x| two.next(x, -x, &mut |_, s| s.first.0[3] *= 0.5))
                .collect()
        };
        let first = run(&mut two);
        two.reset();
        assert!(first == run(&mut two));
    }

    #[test]
    #[ignore = "prints what it costs"]
    fn what_two_lengths_cost() {
        let x = tone(300.0, 480_000);
        let spent = |mut f: Box<dyn FnMut(f32) -> f64>| {
            let start = std::time::Instant::now();
            let sum: f64 = x.iter().map(|x| f(*x)).sum();
            std::hint::black_box(sum);
            start.elapsed().as_secs_f64() / 10.0 * 100.0
        };
        let mut two = TwoLengths::new(RATE, LENGTHS, BORDER);
        let mut frames = Frames::new(Frames::size_for(RATE, 43.0));
        println!(
            "two lengths {:.2}% of a core, one {:.2}%",
            spent(Box::new(move |x| two.next(x, x, &mut |_, _| {}).0)),
            spent(Box::new(move |x| frames.next(x, x, |_| {}).0))
        );
    }
}
