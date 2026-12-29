//! Every place a held plugin's sound comes out of, brought together
//! into the two channels a chain has.
//!
//! An instrument may have an output for each of its drums. Which of
//! them are played into is for its maker to say, and some look at which
//! are listened to: one that is told only its first is plays all of it
//! there. So a chain either listens to the first alone, as every chain
//! did before there was more, or to all of them, each at a level.
//!
//! One may be for a lane of its own. It is kept apart from the rest here
//! whether or not there is such a lane, and a plan says where what is
//! kept apart is heard (`plan`): a split can then come and go without
//! the plugin being told.

use crate::plan::LANES;
use kit::level::db_to_gain;
use kit_dsp::Smooth;
use kit_hold::Runs;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicU32, AtomicUsize, Ordering};

/// The most outputs of one plugin that are heard.
pub const MOST_OUTS: usize = 64;
/// How far each can be turned, in dB.
pub const LEVELS: [f32; 2] = [-60.0, 12.0];

const EASE_MS: f32 = 15.0;
// How long one goes from one lane to another over.
const CROSS_MS: f32 = 20.0;

/// How one output is heard.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Out {
    /// In dB.
    pub level: f32,
    pub on: bool,
    /// The lane it is for of the next split by output, or nought for the
    /// rest of the sound.
    pub lane: usize,
}

impl Default for Out {
    fn default() -> Self {
        Self {
            level: 0.0,
            on: true,
            lane: 0,
        }
    }
}

/// How each is to be heard, as the one who turns them and the one who
/// plays both have it.
pub struct Outs {
    every: AtomicBool,
    gains: [AtomicU32; MOST_OUTS],
    lanes: [AtomicUsize; MOST_OUTS],
}

impl Outs {
    pub fn new(wanted: Option<&[Out]>) -> Self {
        let gains = std::array::from_fn(|_| AtomicU32::new(0));
        let lanes = std::array::from_fn(|_| AtomicUsize::new(0));
        let every = AtomicBool::new(false);
        let outs = Self {
            every,
            gains,
            lanes,
        };
        outs.set(wanted);
        outs
    }

    /// `None` is the first alone. One that nothing is said of is as it
    /// comes.
    pub fn set(&self, wanted: Option<&[Out]>) {
        for (k, (slot, to)) in self.gains.iter().zip(&self.lanes).enumerate() {
            let out = wanted.and_then(|all| all.get(k).copied());
            let Out { level, on, lane } = out.unwrap_or_default();
            let gain = if on { db_to_gain(level) } else { 0.0 };
            slot.store(gain.to_bits(), Ordering::Relaxed);
            to.store(lane.min(LANES - 1), Ordering::Relaxed);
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

    fn lane(&self, k: usize) -> usize {
        self.lanes[k].load(Ordering::Relaxed)
    }
}

struct Port {
    // Where its right channel is, which is its left where it has one.
    right: usize,
    at: usize,
    gain: Smooth,
    // The lane it is in and the one it goes to, and how far it has got.
    lane: usize,
    to: usize,
    gone: f32,
}

/// What a plugin gives, as it is played.
pub struct Given {
    outs: Arc<Outs>,
    // None where the first is heard alone.
    ports: Option<Vec<Port>>,
    right: usize,
    // The sound for each lane, the first the rest of it and the only one
    // where nothing is kept apart, and which had any in the last block.
    lanes: Vec<[Vec<f32>; 2]>,
    live: [bool; LANES],
    // How far one goes to another lane in a sample.
    step: f32,
}

impl Given {
    /// `every` is what the plugin was told as it was started, and `wide`
    /// how many channels each of its outputs has. It gives blocks of up
    /// to `block`, and keeps nothing apart unless it is told that it may.
    pub fn new(
        outs: Arc<Outs>,
        (every, apart): (bool, bool),
        wide: &[usize],
        rate: f32,
        block: usize,
    ) -> Self {
        let most = if apart { LANES - 1 } else { 0 };
        let right = |many: usize| many.saturating_sub(1).min(1);
        let heard = wide.iter().enumerate().take(MOST_OUTS);
        let ports = heard.filter(|(_, many)| **many > 0);
        let port = |(at, many): (usize, &usize)| Port {
            right: right(*many),
            at,
            gain: Smooth::new(outs.gain(at), EASE_MS, rate),
            lane: outs.lane(at).min(most),
            to: outs.lane(at).min(most),
            gone: 0.0,
        };
        let ports: Option<Vec<Port>> = every.then(|| ports.map(port).collect());
        let lanes = if ports.is_some() { 1 + most } else { 0 };
        Self {
            ports,
            right: right(wide.first().copied().unwrap_or(0)),
            outs,
            lanes: (0..lanes)
                .map(|_| std::array::from_fn(|_| vec![0.0; block]))
                .collect(),
            live: [false; LANES],
            step: 1.0 / (CROSS_MS * 0.001 * rate),
        }
    }

    /// For how many lanes, from one on, it may have something.
    pub fn apart(&self) -> usize {
        self.lanes.len().saturating_sub(1)
    }

    /// What the last block had for `lane` alone, or nothing where that
    /// was silence.
    pub fn lane(&self, lane: usize) -> Option<[&[f32]; 2]> {
        let [l, r] = self.lanes.get(lane).filter(|_| self.live[lane])?;
        Some([l, r])
    }

    /// Whether the last block had anything for a lane alone.
    pub fn is_apart(&self) -> bool {
        self.live[1..].contains(&true)
    }

    /// Puts all of the last block together, `rest` being what is for no
    /// lane.
    pub fn all(&self, rest: [&[f32]; 2], into: [&mut [f32]; 2]) {
        for (ch, into) in into.into_iter().enumerate() {
            let sum = |i| self.sum(ch, i, rest[ch][i]);
            into.iter_mut().enumerate().for_each(|(i, y)| *y = sum(i));
        }
    }

    /// Whether `sound` is still what `all` gave.
    pub fn is_all(&self, rest: [&[f32]; 2], sound: [&[f32]; 2]) -> bool {
        let same = |ch: usize| {
            let mut all = sound[ch].iter().enumerate();
            all.all(|(i, y)| y.to_bits() == self.sum(ch, i, rest[ch][i]).to_bits())
        };
        same(0) && same(1)
    }

    fn sum(&self, ch: usize, i: usize, rest: f32) -> f32 {
        let lanes = self.lanes.iter().zip(self.live).skip(1);
        let live = lanes.filter(|(_, live)| *live);
        live.fold(rest, |sum, (lane, _)| sum + lane[ch][i])
    }

    /// Has it have nothing for any lane of its own.
    pub fn rest(&mut self) {
        self.live.fill(false);
    }

    /// Puts what the last block gave in the place of `sound`, but for
    /// what is for a lane of its own.
    pub fn put(&mut self, runs: &Runs, [l, r]: [&mut [f32]; 2]) {
        let n = l.len();
        let Some(ports) = &mut self.ports else {
            l.copy_from_slice(&runs.output(0)[..n]);
            r.copy_from_slice(&runs.output(self.right)[..n]);
            return;
        };
        self.live.fill(false);
        self.live[0] = true;
        let clear = |lane: &mut [Vec<f32>; 2]| lane.iter_mut().for_each(|ch| ch[..n].fill(0.0));
        clear(&mut self.lanes[0]);
        for port in ports {
            let to = self.outs.gain(port.at);
            let still = port.gain.settled(to);
            // On its way somewhere it gets there first.
            if port.lane == port.to {
                let most = self.lanes.len() - 1;
                (port.to, port.gone) = (self.outs.lane(port.at).min(most), 0.0);
            }
            if still && to == 0.0 {
                port.lane = port.to;
                continue;
            }
            for lane in [port.lane, port.to] {
                if !std::mem::replace(&mut self.live[lane], true) {
                    clear(&mut self.lanes[lane]);
                }
            }
            let from = |ch| &runs.output_of(port.at, ch)[..n];
            let theirs = from(0).iter().zip(from(port.right));
            if port.lane != port.to {
                for (i, (a, b)) in theirs.enumerate() {
                    let gain = if still { to } else { port.gain.next(to) };
                    port.gone = (port.gone + self.step).min(1.0);
                    for (lane, much) in [(port.lane, 1.0 - port.gone), (port.to, port.gone)] {
                        let [l, r] = &mut self.lanes[lane];
                        l[i] += a * gain * much;
                        r[i] += b * gain * much;
                    }
                }
                if port.gone == 1.0 {
                    port.lane = port.to;
                }
                continue;
            }
            let [l, r] = &mut self.lanes[port.lane];
            let both = l.iter_mut().zip(r).zip(theirs);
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
        l.copy_from_slice(&self.lanes[0][0][..n]);
        r.copy_from_slice(&self.lanes[0][1][..n]);
    }
}
