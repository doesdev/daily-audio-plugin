//! How far apart two sounds are, and on what note: what the spike is
//! judged by, there being no ears here.

use crate::cast::{C, fft};
use kit_dsp::Pitch;

pub const BANDS: usize = 32;
const FRAME: usize = 4096;
/// Nothing further under a sound's loudest band than this is counted.
const FLOOR_DB: f64 = -40.0;

/// Its spectrum in bands a listener's width, in dB under the loudest:
/// tone alone, with how loud it is and what it plays taken out.
pub fn tone(x: &[f64], rate: f64) -> [f64; BANDS] {
    let mel = |hz: f64| 2595.0 * (1.0 + hz / 700.0).log10();
    let (from, to) = (mel(60.0), mel(16_000.0));
    let mut bands = [0.0f64; BANDS];
    for run in x.windows(FRAME).step_by(FRAME / 2) {
        let mut z: Vec<C> = run
            .iter()
            .enumerate()
            .map(|(i, x)| {
                let turn = std::f64::consts::TAU * i as f64 / FRAME as f64;
                (x * (0.5 - 0.5 * turn.cos()), 0.0)
            })
            .collect();
        fft(&mut z);
        for (k, z) in z.iter().enumerate().take(FRAME / 2).skip(1) {
            let at = (mel(k as f64 * rate / FRAME as f64) - from) / (to - from);
            if (0.0..1.0).contains(&at) {
                bands[(at * BANDS as f64) as usize] += z.0 * z.0 + z.1 * z.1;
            }
        }
    }
    let most = bands.iter().fold(1e-30f64, |m, b| m.max(*b));
    bands.map(|b| (10.0 * (b / most).max(1e-30).log10()).max(FLOOR_DB))
}

/// The root of the mean square of how far apart two tones are, in dB.
pub fn apart(a: &[f64; BANDS], b: &[f64; BANDS]) -> f64 {
    let sum: f64 = a.iter().zip(b).map(|(a, b)| (a - b) * (a - b)).sum();
    (sum / BANDS as f64).sqrt()
}

/// How far apart each two of them are, on average and at most.
pub fn spread(all: &[[f64; BANDS]]) -> (f64, f64) {
    let (mut sum, mut n, mut most) = (0.0, 0.0f64, 0.0f64);
    for (i, a) in all.iter().enumerate() {
        for b in &all[..i] {
            let d = apart(a, b);
            sum += d;
            n += 1.0;
            most = most.max(d);
        }
    }
    (sum / n.max(1.0), most)
}

/// How far from `hz` it is heard to be, in cents and at any octave,
/// and for how much of it a note is heard at all.
pub fn off_key(x: &[f64], rate: f64, hz: f64) -> (Option<f64>, f64) {
    let mut pitch = Pitch::new(rate as f32, 60.0, 2000.0);
    let (mut heard, mut read) = (Vec::new(), 0usize);
    for (i, x) in x.iter().enumerate() {
        let said = pitch.next(*x as f32);
        if i % 256 == 255 {
            read += 1;
            heard.extend(said.map(|r| {
                let octaves = (r.hz as f64 / hz).log2();
                1200.0 * (octaves - octaves.round())
            }));
        }
    }
    heard.sort_by(f64::total_cmp);
    let share = heard.len() as f64 / read.max(1) as f64;
    (heard.get(heard.len() / 2).copied(), share)
}

pub fn level_db(x: &[f64]) -> f64 {
    let mean = x.iter().map(|x| x * x).sum::<f64>() / x.len().max(1) as f64;
    10.0 * mean.max(1e-30).log10()
}

pub fn peak(x: &[f64]) -> f64 {
    x.iter().fold(0.0, |m, x| m.max(x.abs()))
}
