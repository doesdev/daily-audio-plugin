//! How loud a sound is at each pitch, for the picture behind an
//! equaliser's curve: fine where notes are close together and quick
//! where they are not.
//!
//! One stretch of sound cannot be both. A stretch of 43 ms cannot tell
//! two bass notes apart, and one of a third of a second smears a drum.
//! So there are four, each twice as long as the last, and each pitch
//! is read from the one that suits it: 43 ms from 1600 Hz up, 85 round
//! 800, 170 round 400 and 340 from 200 down. Between those a pitch is
//! read from the two beside it, weighed by how near it is to each, in
//! dB: a tone reads the same in both, and a hiss, which reads 3 dB
//! lower in a stretch twice as long, comes down gradually and has no
//! step in it.
//!
//! For who will wait for it there are two more, 0.7 and 1.4 s, read
//! from 100 and from 50 Hz down (`finely`): there two notes a tone
//! apart, or 5 Hz, are two.
//!
//! A longer stretch is not a longer transform. It is the same sound
//! with its top taken off and every other sample left out, as often as
//! it takes, so four short transforms do what one long one would and
//! cost less. Both sides of the sound go through one transform
//! together, and what is read is what the two carry between them:
//! bass on the sides alone is seen, where their sum would lose it.
//!
//! Worked out here, off the audio thread, from what the scope keeps
//! (`kit::Scope::around`).

use crate::fft::Fft;
use kit::{Pair, long_for};

/// How many steps of pitch from 20 Hz to 20 kHz, each the same ratio
/// wide: sixteen to an octave.
pub const STEPS: usize = 160;
/// What a step with nothing in it is given, in tenths of a dB.
pub const NONE: i32 = -1200;

const LOWEST_HZ: f64 = 20.0;
const SPAN: f64 = 1000.0;
// How many lengths of stretch there are, and from what pitch up the
// shortest is read alone. And how many more there are for the lowest
// notes read finely.
const LENGTHS: usize = 4;
const FINER: usize = 2;
const QUICK_HZ: f64 = 1600.0;
const LEAST_HALVED: f32 = 16_000.0;
// The longest transform a stretch with its top taken off is given.
const MOST: usize = 2048;
// What is taken for nothing, as a power: 140 dB down.
const FLOOR: f32 = 1e-14;
// What takes the top off before every other sample is left out: a
// curve that is the cosine of the pitch to the sixth power, so that
// what would fold onto a pitch that is read is 118 dB down.
// As it is from either end to the middle.
const SOFTEN: [f32; 4] = [1.0 / 64.0, 6.0 / 64.0, 15.0 / 64.0, 20.0 / 64.0];

// One length of stretch: its transform, how often the sound has been
// halved for it, and what it last read at each step of it.
struct Stretch {
    fft: Fft,
    window: Vec<f32>,
    halved: usize,
    // As the eighth root of the power: see `loudest`.
    read: Vec<f32>,
}

// Where a step of pitch is read: from which stretch and the next one
// longer, how much of the longer, and in each the step's edges, as
// steps of the transform, and what the softening took there.
struct Step {
    from: usize,
    longer: f32,
    at: [(f32, f32, f32); 2],
}

struct Plan {
    rate: f32,
    finely: bool,
    long: usize,
    stretches: Vec<Stretch>,
    steps: Vec<Step>,
}

/// Made once and kept: its tables are for one rate at a time.
#[derive(Default)]
pub struct Pitches {
    finely: bool,
    plan: Option<Plan>,
    left: Vec<f32>,
    right: Vec<f32>,
    re: Vec<f32>,
    im: Vec<f32>,
}

impl Plan {
    fn new(rate: f32, finely: bool) -> Self {
        let lengths = LENGTHS + if finely { FINER } else { 0 };
        let long = reach(rate, finely);
        let quick = long >> (lengths - 1);
        // At a high rate the sound is halved once or twice before the
        // first of the longer stretches is read from it.
        let more = (quick / MOST).max(1).trailing_zeros() as usize;
        let stretches: Vec<Stretch> = (0..lengths)
            .map(|k| {
                let (size, halved) = match k {
                    0 => (quick, 0),
                    _ => (quick.min(MOST), k + more),
                };
                let turn = std::f64::consts::TAU / size as f64;
                Stretch {
                    fft: Fft::new(size),
                    // Hann, as the other pictures have it.
                    window: (0..size)
                        .map(|i| (0.5 - 0.5 * (turn * i as f64).cos()) as f32)
                        .collect(),
                    halved,
                    read: vec![0.0; size / 2 + 1],
                }
            })
            .collect();
        let edge = |step: f64| LOWEST_HZ * SPAN.powf(step / STEPS as f64);
        let within = |hz: f64| hz < rate as f64 * 0.5;
        let steps = (0..STEPS)
            .take_while(|i| within(edge(*i as f64 + 1.0)))
            .map(|i| {
                let hz = edge(i as f64 + 0.5);
                // At a rate too low to be halved without folding onto
                // what is read, all of it is read from the first.
                let most = if rate < LEAST_HALVED { 0 } else { lengths - 1 };
                let down = (QUICK_HZ / hz).log2().clamp(0.0, most as f64);
                let from = (down as usize).min(lengths - 2);
                let at = [from, from + 1].map(|k| {
                    let stretch = &stretches[k];
                    let own = rate as f64 / (1u32 << stretch.halved) as f64;
                    let per = own / stretch.window.len() as f64;
                    let took: f64 = (0..stretch.halved)
                        .map(|m| {
                            (std::f64::consts::PI * hz * (1u32 << m) as f64 / rate as f64).cos()
                        })
                        // Past where a stretch is read it may be
                        // nothing at all, and is not wanted.
                        .map(|cos| 120.0 * cos.abs().max(0.1).log10())
                        .sum();
                    (
                        (edge(i as f64) / per) as f32,
                        (edge(i as f64 + 1.0) / per) as f32,
                        took as f32,
                    )
                });
                Step {
                    from,
                    longer: (down - from as f64) as f32,
                    at,
                }
            })
            .collect();
        Self {
            rate,
            finely,
            long,
            stretches,
            steps,
        }
    }
}

/// How many samples the longest stretch is at `rate`.
pub fn reach(rate: f32, finely: bool) -> usize {
    long_for(rate) << if finely { FINER } else { 0 }
}

impl Pitches {
    /// Whether the lowest notes are read from more sound than the rest
    /// from now on: `reach` says how much it then wants.
    pub fn finely(&mut self, on: bool) {
        self.finely = on;
    }

    /// How loud each of the two parts of the sound of `left` and `right` is
    /// at each step of pitch: the middle and the sides, or the left and
    /// the right. As `levels` has it, so a tone on both sides alike reads
    /// its own level in the middle, and one on the left alone in the left.
    pub fn pair(&mut self, rate: f32, left: &[f32], right: &[f32], pair: Pair) -> [Vec<i32>; 2] {
        let mut told = <[Vec<i32>; 2]>::default();
        if pair == Pair::Ears {
            self.levels(rate, left, left, &mut told[0]);
            self.levels(rate, right, right, &mut told[1]);
            return told;
        }
        for (told, way) in told.iter_mut().zip([1.0, -1.0]) {
            let half: Vec<f32> = left
                .iter()
                .zip(right)
                .map(|(l, r)| 0.5 * (l + way * r))
                .collect();
            self.levels(rate, &half, &half, told);
        }
        told
    }

    /// How loud the sound of `left` and `right` is at each step of
    /// pitch, in tenths of a dB under full scale, into `levels`. A
    /// tone reads its own level with both sides carrying it, and 3 dB
    /// less with one. `NONE` where there is nothing, or the step is
    /// above what the rate can carry. Sound not yet heard is silence.
    pub fn levels(&mut self, rate: f32, left: &[f32], right: &[f32], levels: &mut Vec<i32>) {
        levels.clear();
        let heard = left.len().min(right.len());
        if heard == 0 || rate.is_nan() || rate <= 0.0 {
            levels.resize(STEPS, NONE);
            return;
        }
        let finely = self.finely;
        let stands = |plan: &Plan| plan.rate == rate && plan.finely == finely;
        if !self.plan.as_ref().is_some_and(stands) {
            self.plan = Some(Plan::new(rate, finely));
        }
        let Some(plan) = &mut self.plan else {
            return;
        };
        for (kept, sound) in [(&mut self.left, left), (&mut self.right, right)] {
            let taken = heard.min(plan.long);
            kept.clear();
            kept.resize(plan.long - taken, 0.0);
            kept.extend_from_slice(&sound[sound.len() - taken..]);
        }
        let mut halved = 0;
        for stretch in &mut plan.stretches {
            while halved < stretch.halved {
                halve(&mut self.left);
                halve(&mut self.right);
                halved += 1;
            }
            let size = stretch.window.len();
            self.re.resize(size, 0.0);
            self.im.resize(size, 0.0);
            let newest = |sound: &[f32]| sound.len() - size;
            let (l, r) = (
                &self.left[newest(&self.left)..],
                &self.right[newest(&self.right)..],
            );
            for (k, ((l, r), w)) in l.iter().zip(r).zip(&stretch.window).enumerate() {
                let at = stretch.fft.place(k);
                (self.re[at], self.im[at]) = (l * w, r * w);
            }
            stretch.fft.run(&mut self.re, &mut self.im);
            // The two sides went in as one number's two parts. A step
            // and the one as far from the other end hold twice what
            // both sides carry, and a tone on both comes out of the
            // window as a quarter of its length.
            let whole = 1.0 / (size as f32 * 0.5).powi(2);
            for (k, read) in stretch.read.iter_mut().enumerate() {
                let (a, b) = (k % size, (size - k) % size);
                let power = self.re[a].powi(2)
                    + self.im[a].powi(2)
                    + self.re[b].powi(2)
                    + self.im[b].powi(2);
                *read = (power * whole).max(FLOOR).sqrt().sqrt().sqrt();
            }
        }
        levels.extend(plan.steps.iter().map(|step| {
            let [short, long] = [0, 1].map(|k| {
                let (from, to, took) = step.at[k];
                match (k == 0 && step.longer >= 1.0) || (k == 1 && step.longer <= 0.0) {
                    true => 0.0,
                    false => loudest(&plan.stretches[step.from + k].read, from, to) - took,
                }
            });
            let db = short + (long - short) * step.longer;
            ((db * 10.0).round() as i32).max(NONE)
        }));
        levels.resize(STEPS, NONE);
    }
}

// How loud, in dB, `read` is at its loudest between two places on it,
// either of which may be between two of its steps: a curve is put
// through each step and its neighbours. Through the eighth roots of
// their powers, since for this window that puts the curve's top within
// a hundredth of a dB of a tone's own level, wherever between two
// steps the tone is; through their dB it is a third of a dB over.
fn loudest(read: &[f32], from: f32, to: f32) -> f32 {
    let last = read.len() - 2;
    let (first, end) = (from.round() as usize, to.round() as usize);
    (first.clamp(1, last)..=end.clamp(1, last))
        .map(|k| {
            let (a, b, c) = (read[k - 1], read[k], read[k + 1]);
            let (lean, bend) = ((c - a) * 0.5, (a + c) * 0.5 - b);
            let (lo, hi) = (
                (from - k as f32).clamp(-0.5, 0.5),
                (to - k as f32).clamp(-0.5, 0.5),
            );
            let on = |x: f32| b + lean * x + bend * x * x;
            let top = match bend < 0.0 {
                true => (-lean / (2.0 * bend)).clamp(lo, hi),
                false => lo,
            };
            on(top).max(on(hi))
        })
        .fold(f32::MIN_POSITIVE, f32::max)
        .log10()
        * 80.0
}

// Half as many samples of the same sound, its top taken off first.
fn halve(sound: &mut Vec<f32>) {
    let count = sound.len() / 2;
    // The first two and the last two have nothing beyond them to be
    // softened with, and are where the window lets nothing through.
    for m in 0..count {
        let at = 2 * m + 1;
        // Written behind what is still to be read.
        sound[m] = match sound.get(at.wrapping_sub(3)..at + 4) {
            Some(&[a, b, c, d, e, f, g]) if m > 1 => {
                (a + g) * SOFTEN[0] + (b + f) * SOFTEN[1] + (c + e) * SOFTEN[2] + d * SOFTEN[3]
            }
            _ => sound[at],
        };
    }
    sound.truncate(count);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tone_from(hz: f64, level: f64, rate: f32, from: f64) -> Vec<f32> {
        let turn = std::f64::consts::TAU * hz / rate as f64;
        (0..long_for(rate))
            .map(|i| (level * (turn * i as f64 + from).sin()) as f32)
            .collect()
    }

    fn tone(hz: f64, level: f64, rate: f32) -> Vec<f32> {
        tone_from(hz, level, rate, 0.7)
    }

    fn add(a: &[f32], b: &[f32]) -> Vec<f32> {
        a.iter().zip(b).map(|(a, b)| a + b).collect()
    }

    // A hiss, the same every time.
    fn hiss(n: usize, mut seed: u32) -> Vec<f32> {
        (0..n)
            .map(|_| {
                seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
                seed as f32 / u32::MAX as f32 - 0.5
            })
            .collect()
    }

    fn step(hz: f64) -> usize {
        ((hz / LOWEST_HZ).ln() / SPAN.ln() * STEPS as f64) as usize
    }

    fn hz_of(step: usize) -> f64 {
        LOWEST_HZ * SPAN.powf((step as f64 + 0.5) / STEPS as f64)
    }

    fn mono(rate: f32, sound: &[f32]) -> Vec<i32> {
        let mut levels = Vec::new();
        Pitches::default().levels(rate, sound, sound, &mut levels);
        assert_eq!(levels.len(), STEPS);
        levels
    }

    #[test]
    fn the_levels_the_page_reads_a_file_by_are_these() {
        // The page reads a file it is given itself (`pitchReader` in
        // `kit/ui/tone.js`), and its own test makes this same sound and
        // holds what it reads to the same figures.
        let at = |hz: f64, i: usize| (std::f64::consts::TAU * hz * i as f64 / 48_000.0).sin();
        let count = long_for(48_000.0);
        let side = |loud: f32, seed: u32, tones: [(f64, f64); 2]| -> Vec<f32> {
            let tone = |i: usize| {
                tones
                    .iter()
                    .map(|(level, hz)| level * at(*hz, i))
                    .sum::<f64>()
            };
            let hissed = hiss(count, seed).into_iter().enumerate();
            hissed.map(|(i, x)| loud * x + tone(i) as f32).collect()
        };
        let left = side(0.2, 1, [(0.3, 55.0), (0.1, 987.0)]);
        let right = side(0.05, 2, [(0.3, 55.0), (0.02, 6000.0)]);
        let mut levels = Vec::new();
        Pitches::default().levels(48_000.0, &left, &right, &mut levels);
        let want: Vec<i32> = include_str!("../tests/levels.txt")
            .lines()
            .filter(|row| !row.is_empty() && !row.starts_with('#'))
            .flat_map(|row| row.split(' ').map(|level| level.parse::<i32>().unwrap()))
            .collect();
        let same = |(is, want): (&i32, &i32)| (is - want).abs() <= 1;
        assert!(
            want.len() == STEPS && levels.iter().zip(&want).all(same),
            "it reads now:\n{}",
            levels
                .chunks(20)
                .map(|row| row.iter().map(i32::to_string).collect::<Vec<_>>().join(" "))
                .collect::<Vec<_>>()
                .join("\n")
        );
    }

    #[test]
    fn two_bass_notes_ten_hertz_apart_are_told_apart() {
        for rate in [44_100.0, 48_000.0, 96_000.0, 192_000.0] {
            // However the two stand to one another: between them is
            // where they meet, and there they may add or take away.
            for eighth in 0..8 {
                let low = tone(40.0, 0.5, rate);
                let high = tone_from(50.0, 0.5, rate, eighth as f64 * std::f64::consts::FRAC_PI_4);
                let levels = mono(rate, &add(&low, &high));
                for hz in [40.0, 50.0] {
                    let level = levels[step(hz)];
                    assert!((level + 60).abs() < 10, "{rate}, {hz} Hz: {level}");
                }
                // And between them there is a gap a person sees.
                let between = levels[step(40.0)..=step(50.0)].iter().min().unwrap();
                assert!(*between < -140, "{rate}, {eighth}: {between}");
            }
        }
    }

    #[test]
    fn read_finely_two_bass_notes_five_hertz_apart_are_told_apart() {
        for rate in [44_100.0, 48_000.0, 96_000.0, 192_000.0] {
            let turn = std::f64::consts::TAU / rate as f64;
            let count = reach(rate, true);
            // Lower than the picture can part without it, and higher,
            // where it is as it was.
            for (low, high) in [(30.0, 35.0), (40.0, 45.0), (70.0, 78.0), (400.0, 460.0)] {
                for eighth in 0..8 {
                    let from = eighth as f64 * std::f64::consts::FRAC_PI_4;
                    let sound: Vec<f32> = (0..count)
                        .map(|i| turn * i as f64)
                        .map(|x| 0.5 * ((x * low).sin() + (x * high + from).sin()) as f32)
                        .collect();
                    let mut levels = Vec::new();
                    let mut pitches = Pitches::default();
                    pitches.finely(true);
                    pitches.levels(rate, &sound, &sound, &mut levels);
                    for hz in [low, high] {
                        let level = levels[step(hz)];
                        assert!((level + 60).abs() < 10, "{rate}, {hz} Hz: {level}");
                    }
                    let between = levels[step(low)..=step(high)].iter().min().unwrap();
                    assert!(*between < -120, "{rate}, {low}, {eighth}: {between}");
                }
            }
        }
    }

    #[test]
    fn a_tone_at_any_pitch_reads_its_own_level() {
        for rate in [44_100.0, 48_000.0, 96_000.0, 192_000.0] {
            let mut pitches = Pitches::default();
            let mut levels = Vec::new();
            // Four to an octave and never on a step's middle.
            for k in 0..39 {
                let hz = 23.0 * 2f64.powf(k as f64 / 4.0);
                let sound = tone(hz, 0.1, rate);
                pitches.levels(rate, &sound, &sound, &mut levels);
                let level = levels[step(hz)];
                assert!((level + 200).abs() <= 5, "{rate}, {hz:.0} Hz: {level}");
                // Nothing louder than it anywhere, and an octave and
                // a half away nothing to be seen.
                assert!(*levels.iter().max().unwrap() <= level + 3, "{hz:.0} Hz");
                let far = levels
                    .iter()
                    .enumerate()
                    .filter(|(i, _)| (hz_of(*i) / hz).log2().abs() > 1.5)
                    .map(|(_, level)| *level)
                    .max();
                assert!(far.unwrap() < -900, "{rate}, {hz:.0} Hz: {far:?}");
            }
        }
    }

    #[test]
    fn where_one_length_gives_way_to_the_next_there_is_no_step() {
        let rate = 48_000.0;
        // A hiss reads lower the longer the stretch it is read from,
        // so it is what would show a join. Many of them, for what is
        // left when their own ups and downs have been evened out.
        let mut pitches = Pitches::default();
        let (mut levels, mut sum) = (Vec::new(), vec![0.0; STEPS]);
        let count = 400;
        for seed in 0..count {
            let n = long_for(rate);
            let (left, right) = (hiss(n, seed * 2 + 1), hiss(n, seed * 2 + 2));
            pitches.levels(rate, &left, &right, &mut levels);
            for (sum, level) in sum.iter_mut().zip(&levels) {
                *sum += *level as f64 / 10.0 / count as f64;
            }
        }
        let (from, to) = (step(100.0), step(6000.0));
        for i in from..to {
            let by = (sum[i + 1] - sum[i]).abs();
            assert!(by < 0.8, "{:.0} Hz: a step of {by:.2} dB", hz_of(i));
        }
        // A tone swept over each join is as loud on every side of it.
        for hz in [200.0, 400.0, 800.0, 1600.0] {
            for by in [0.94, 0.98, 1.0, 1.02, 1.06] {
                let level = mono(rate, &tone(hz * by, 0.25, rate))[step(hz * by)];
                assert!((level + 120).abs() <= 5, "{} Hz: {level}", hz * by);
            }
        }
    }

    #[test]
    fn the_top_is_quicker_than_the_bottom() {
        // Everything stopped 50 ms ago: a high note is gone and a low
        // one, which takes a third of a second to tell, is still there.
        let rate = 48_000.0;
        let mut sound = add(&tone(60.0, 0.25, rate), &tone(5000.0, 0.25, rate));
        let end = sound.len();
        sound[end - 2400..].fill(0.0);
        let levels = mono(rate, &sound);
        assert!(levels[step(5000.0)] < -900, "{}", levels[step(5000.0)]);
        assert!(levels[step(60.0)] > -200, "{}", levels[step(60.0)]);
    }

    #[test]
    fn what_is_only_on_one_side_or_only_between_them_is_seen() {
        let rate = 48_000.0;
        let sound = tone(80.0, 0.5, rate);
        let turned: Vec<f32> = sound.iter().map(|x| -x).collect();
        let nothing = vec![0.0; sound.len()];
        let mut levels = Vec::new();
        let mut pitches = Pitches::default();
        // On both and upside down on one are as loud, and one side
        // alone is half the power.
        for (left, right, want) in [
            (&sound, &sound, -60),
            (&sound, &turned, -60),
            (&sound, &nothing, -90),
            (&nothing, &sound, -90),
        ] {
            pitches.levels(rate, left, right, &mut levels);
            let level = levels[step(80.0)];
            assert!((level - want).abs() <= 3, "{level}, not {want}");
        }
    }

    #[test]
    fn silence_too_little_sound_and_what_a_rate_cannot_carry_are_nothing() {
        let mut levels = Vec::new();
        let mut pitches = Pitches::default();
        pitches.levels(48_000.0, &[], &[], &mut levels);
        assert_eq!(levels, [NONE; STEPS]);
        pitches.levels(0.0, &[0.5; 64], &[0.5; 64], &mut levels);
        assert_eq!(levels, [NONE; STEPS]);
        let silence = vec![0.0; long_for(48_000.0)];
        assert_eq!(mono(48_000.0, &silence), [NONE; STEPS]);
        // What there has been so far is read with silence before it,
        // so a picture begins at once.
        let some = &tone(1000.0, 0.5, 48_000.0)[..4096];
        assert!((mono(48_000.0, some)[step(1000.0)] + 60).abs() < 20);
        // At any rate a host may ask for: nothing past half of it.
        for rate in [1000.0, 8000.0, 22_050.0, 384_000.0, 768_000.0] {
            let levels = mono(rate, &tone(100.0, 0.5, rate));
            assert!((levels[step(100.0)] + 60).abs() <= 5, "{rate}");
            let over = (0..STEPS).filter(|i| hz_of(*i) > rate as f64 * 0.5);
            assert!(over.into_iter().all(|i| levels[i] == NONE), "{rate}");
        }
    }

    // Not a check: prints what one reading costs, for
    // `docs/performance.md`:
    // `DAP_MEASURE=1 cargo test --release -p kit-webui what_a_reading -- --ignored --nocapture`
    #[test]
    #[ignore]
    fn what_a_reading_costs() {
        if std::env::var_os("DAP_MEASURE").is_none() {
            return;
        }
        let rates = [48_000.0, 96_000.0, 192_000.0];
        for (rate, finely) in rates.into_iter().flat_map(|r| [(r, false), (r, true)]) {
            let [left, right] = [1, 2].map(|seed| hiss(reach(rate, finely), seed));
            let (mut pitches, mut levels) = (Pitches::default(), Vec::new());
            pitches.finely(finely);
            pitches.levels(rate, &left, &right, &mut levels);
            let mut took: Vec<_> = (0..400)
                .map(|_| {
                    let began = std::time::Instant::now();
                    pitches.levels(rate, &left, &right, &mut levels);
                    began.elapsed()
                })
                .collect();
            took.sort();
            println!(
                "{rate} Hz, finely {finely}: {:?}, worst {:?}",
                took[200], took[399]
            );
        }
    }
}
