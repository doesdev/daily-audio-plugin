//! What the page draws the chain from: the sound at each joint by
//! pitch, all at the same moment of the song.

use crate::stage::Ring;
use crate::worn::Levers;
use kit_dsp::Fft;
use std::sync::Arc;

/// How many steps of pitch there are, from `LOWEST` to `HIGHEST` Hz.
pub const COLUMNS: usize = 32;
const LOWEST: f32 = 25.0;
const HIGHEST: f32 = 18_000.0;
const LONG: usize = 4096;
/// The quietest that is told of, in dB.
pub const FLOOR: f32 = -90.0;

/// Some of what goes by a joint: where it is kept, how late it is
/// there and how much of it counts.
#[derive(Clone)]
pub struct Part {
    pub ring: Arc<Ring>,
    pub late: usize,
    pub gain: f32,
    /// The lane of the next split by output that it is for, or nought.
    pub to: usize,
}

/// A joint to be looked at: after the step or the split it is named
/// for, nought for what comes in, or going into a lane of that split.
#[derive(Clone)]
pub struct Joint {
    pub key: u32,
    pub lane: Option<usize>,
    pub parts: Vec<Part>,
    /// For a step, what is round it.
    pub levers: Option<Arc<Levers>>,
}

/// Reads joints. It allocates, and belongs to no audio thread.
pub struct Eye {
    fft: Fft,
    window: Vec<f64>,
    sound: [Vec<f32>; 2],
    part: [Vec<f32>; 2],
}

impl Default for Eye {
    fn default() -> Self {
        let turn = std::f64::consts::TAU / LONG as f64;
        Self {
            fft: Fft::new(LONG),
            window: (0..LONG)
                .map(|i| 0.5 - 0.5 * (i as f64 * turn).cos())
                .collect(),
            sound: std::array::from_fn(|_| vec![0.0; LONG]),
            part: std::array::from_fn(|_| vec![0.0; LONG]),
        }
    }
}

impl Eye {
    /// The sound at `joint` as it was when `at` samples had been played
    /// and the latest joint was `last` samples late: its loudness in
    /// each step of pitch in dB, and all of it, as RMS in dB.
    pub fn see(&mut self, joint: &Joint, at: usize, last: usize, rate: f32) -> (Vec<f32>, f32) {
        self.sound.iter_mut().for_each(|ch| ch.fill(0.0));
        for part in &joint.parts {
            let back = LONG + last.saturating_sub(part.late);
            let [l, r] = &mut self.part;
            part.ring.read(at.wrapping_sub(back), [&mut *l, &mut *r]);
            for (sum, one) in self.sound.iter_mut().zip(&self.part) {
                sum.iter_mut()
                    .zip(one)
                    .for_each(|(sum, x)| *sum += x * part.gain);
            }
        }
        let [l, r] = &self.sound;
        // Left as one part of a pair and right as the other: the power
        // of both together is what is left of each bin and its mirror.
        let mut re: Vec<f64> = l
            .iter()
            .zip(&self.window)
            .map(|(x, w)| *x as f64 * w)
            .collect();
        let mut im: Vec<f64> = r
            .iter()
            .zip(&self.window)
            .map(|(x, w)| *x as f64 * w)
            .collect();
        self.fft.run(&mut re, &mut im, false);
        let power = |k: usize| {
            let mirror = (LONG - k) % LONG;
            0.5 * (re[k].powi(2) + im[k].powi(2) + re[mirror].powi(2) + im[mirror].powi(2))
        };
        let db = |power: f64| (10.0 * power.max(1e-12).log10() as f32).max(FLOOR);
        let edge = |k: usize| {
            let hz = LOWEST * (HIGHEST / LOWEST).powf(k as f32 / COLUMNS as f32);
            (hz / rate * LONG as f32) as f64
        };
        // A sine at full scale on both sides reads as nought.
        let whole = (LONG as f64 / 4.0).powi(2) * 2.0;
        let column = |k: usize| {
            let (from, to) = (edge(k), edge(k + 1));
            let bins = from.floor() as usize..=(to.ceil() as usize).min(LONG / 2);
            // Each bin counts for as much of it as is in the step.
            let part = |bin: usize| {
                let (lo, hi) = (bin as f64 - 0.5, bin as f64 + 0.5);
                (hi.min(to) - lo.max(from)).max(0.0)
            };
            db(bins
                .map(|bin| power(bin.min(LONG / 2)) * part(bin))
                .sum::<f64>()
                / whole)
        };
        let both = l.iter().chain(r.iter());
        let mean = both.map(|x| (*x as f64).powi(2)).sum::<f64>() / LONG as f64;
        ((0..COLUMNS).map(column).collect(), db(mean))
    }
}
