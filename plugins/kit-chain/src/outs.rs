//! Every place a held plugin's sound comes out of, brought together
//! into the two channels a chain has.
//!
//! An instrument may have an output for each of its drums. Which of
//! them are played into is for its maker to say, and some look at which
//! are listened to: one that is told only its first is plays all of it
//! there. So a chain either listens to the first alone, as every chain
//! did before there was more, or to all of them, each at a level.

use kit::level::db_to_gain;
use kit_dsp::Smooth;
use kit_hold::Runs;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};

/// The most outputs of one plugin that are heard.
pub const MOST_OUTS: usize = 64;
/// How far each can be turned, in dB.
pub const LEVELS: [f32; 2] = [-60.0, 12.0];

const EASE_MS: f32 = 15.0;

/// How one output is heard.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Out {
    /// In dB.
    pub level: f32,
    pub on: bool,
}

impl Default for Out {
    fn default() -> Self {
        let level = 0.0;
        Self { level, on: true }
    }
}

/// How each is to be heard, as the one who turns them and the one who
/// plays both have it.
pub struct Outs {
    every: AtomicBool,
    gains: [AtomicU32; MOST_OUTS],
}

impl Outs {
    pub fn new(wanted: Option<&[Out]>) -> Self {
        let gains = std::array::from_fn(|_| AtomicU32::new(0));
        let every = AtomicBool::new(false);
        let outs = Self { every, gains };
        outs.set(wanted);
        outs
    }

    /// `None` is the first alone. One that nothing is said of is as it
    /// comes.
    pub fn set(&self, wanted: Option<&[Out]>) {
        for (k, slot) in self.gains.iter().enumerate() {
            let out = wanted.and_then(|all| all.get(k).copied());
            let Out { level, on } = out.unwrap_or_default();
            let gain = if on { db_to_gain(level) } else { 0.0 };
            slot.store(gain.to_bits(), Ordering::Relaxed);
        }
        self.every.store(wanted.is_some(), Ordering::Relaxed);
    }

    /// Whether all of them are listened to. A plugin has to be started
    /// again to be told.
    pub fn every(&self) -> bool {
        self.every.load(Ordering::Relaxed)
    }

    fn gain(&self, k: usize) -> f32 {
        f32::from_bits(self.gains[k].load(Ordering::Relaxed))
    }
}

struct Port {
    // Where its right channel is, which is its left where it has one.
    right: usize,
    at: usize,
    gain: Smooth,
}

/// What a plugin gives, as it is played.
pub struct Given {
    outs: Arc<Outs>,
    // None where the first is heard alone.
    ports: Option<Vec<Port>>,
    right: usize,
}

impl Given {
    /// `every` is what the plugin was told as it was started, and `wide`
    /// how many channels each of its outputs has.
    pub fn new(outs: Arc<Outs>, every: bool, wide: &[usize], rate: f32) -> Self {
        let right = |many: usize| many.saturating_sub(1).min(1);
        let heard = wide.iter().enumerate().take(MOST_OUTS);
        let ports = heard.filter(|(_, many)| **many > 0);
        let port = |(at, many): (usize, &usize)| Port {
            right: right(*many),
            at,
            gain: Smooth::new(outs.gain(at), EASE_MS, rate),
        };
        Self {
            ports: every.then(|| ports.map(port).collect()),
            right: right(wide.first().copied().unwrap_or(0)),
            outs,
        }
    }

    /// Puts what the last block gave in the place of `sound`.
    pub fn put(&mut self, runs: &Runs, [l, r]: [&mut [f32]; 2]) {
        let n = l.len();
        let Some(ports) = &mut self.ports else {
            l.copy_from_slice(&runs.output(0)[..n]);
            r.copy_from_slice(&runs.output(self.right)[..n]);
            return;
        };
        l.fill(0.0);
        r.fill(0.0);
        for port in ports {
            let to = self.outs.gain(port.at);
            let still = port.gain.settled(to);
            if still && to == 0.0 {
                continue;
            }
            let from = |ch| &runs.output_of(port.at, ch)[..n];
            let sound = l.iter_mut().zip(r.iter_mut());
            let both = sound.zip(from(0).iter().zip(from(port.right)));
            if still {
                both.for_each(|((l, r), (a, b))| {
                    *l += a * to;
                    *r += b * to;
                });
                continue;
            }
            both.for_each(|((l, r), (a, b))| {
                let gain = port.gain.next(to);
                *l += a * gain;
                *r += b * gain;
            });
        }
    }
}
