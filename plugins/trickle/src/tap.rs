//! The tap the sound fills, and the gate its drops open. How loud the
//! sound is, is how much water runs into the kit's faucet; each drop
//! that falls opens the gate for as long as it is big, and with
//! Weight as far. Everything kept between samples is in doubles.

use kit_dsp::faucet::{self, Faucet, STEP};

/// The longest a drop holds the gate open: the longest Open, for the
/// biggest drop.
pub const LONGEST_OPEN_S: f64 = 2.0;
/// The smallest and the biggest a drop is taken to be, against the
/// usual drop at its flow: past these a drop opens the gate no less
/// and no more.
pub const SMALLEST: f64 = 0.25;
pub const BIGGEST: f64 = 4.0;
/// How far a drop of any size may open the gate, at all Weight.
pub const FURTHEST: f64 = 2.0;
/// How fast the level is read, rising and falling, in ms: quick, for
/// the water follows it over Settle.
const RISE_MS: f64 = 2.0;
const FALL_MS: f64 = 50.0;
/// How long the tap listens before it starts, in ms: long enough for
/// the level to have been read, so that the first drops are the
/// pattern of the level played and not of the silence before it.
const FIRST_MS: f64 = 10.0;

/// The settings, as the tap takes them.
#[derive(Debug, Clone, Copy)]
pub struct Asked {
    /// How long a drop takes on average, in seconds.
    pub beat_s: f64,
    pub steadier: bool,
    pub quiet_db: f64,
    pub loud_db: f64,
    pub settle_ms: f64,
    pub open_ms: f64,
    pub edge_ms: f64,
    /// The gain between drops.
    pub closed: f64,
    /// 0 to 1.
    pub weight: f64,
}

/// What the picture is drawn from, each 0 to 1.
#[derive(Debug, Clone, Copy, Default)]
pub struct Shown {
    /// How much water runs: 1 is the most, which drips evenly.
    pub water: f64,
    /// The most the gate opened since last shown, against `FURTHEST`.
    pub gate: f64,
    /// How far the drop hangs, 1 where it breaks.
    pub swell: f64,
    /// The last drop's size, against `BIGGEST`.
    pub fell: f64,
    /// How loud the water is, between Quiet (0) and Loud (1).
    pub heard: f64,
    /// How many drops have fallen, counted round `DROPS_SHOWN`: the
    /// page finds each new one by its change.
    pub drops: f64,
    /// How long since the last drop fell, and between it and the one
    /// before, against `TIMES_SHOWN_S`: so the page places each drop
    /// to the sample, where its readings are a thirtieth of a second.
    pub since: f64,
    pub gap: f64,
}

/// The longest time since a drop, or between two, that is shown.
pub const TIMES_SHOWN_S: f64 = 4.0;

/// How many drops the count shown goes up to before it starts again.
pub const DROPS_SHOWN: u64 = 64;

/// How far a level in dB is from Quiet (0) to Loud (1).
pub fn heard_of(level_db: f64, asked: &Asked) -> f64 {
    let span = (asked.loud_db - asked.quiet_db).max(1.0);
    ((level_db - asked.quiet_db) / span).clamp(0.0, 1.0)
}

/// The tap's Unrest, 0 to 1, for a level in dB: with Steadier, the
/// louder the less.
pub fn unrest_of(level_db: f64, asked: &Asked) -> f64 {
    let heard = heard_of(level_db, asked);
    match asked.steadier {
        true => 1.0 - heard,
        false => heard,
    }
}

/// The usual drop at `unrest`: as much water as runs in, on average,
/// between one drop and the next.
pub fn usual_drop(unrest: f64) -> f64 {
    faucet::flow(unrest) * faucet::mean_interval(unrest)
}

/// How far a drop of `size` (against the usual) opens the gate.
pub fn height_of(size: f64, weight: f64) -> f64 {
    size.clamp(SMALLEST, BIGGEST)
        .powf(weight.clamp(0.0, 1.0))
        .min(FURTHEST)
}

/// How long a drop of `size` (against the usual) holds the gate open,
/// in seconds, at an Open of `open_ms`.
pub fn hold_s(open_ms: f64, size: f64) -> f64 {
    (open_ms * 0.001 * size.clamp(SMALLEST, BIGGEST)).min(LONGEST_OPEN_S)
}

// The one-pole coefficient that covers 63% of a step in `ms`.
fn pole(ms: f64, rate: f64) -> f64 {
    match ms > 0.0 {
        true => (-1.0 / (ms * 0.001 * rate)).exp(),
        false => 0.0,
    }
}

pub struct Tap {
    rate: f64,
    faucet: Faucet,
    // Steps of the faucet owed, carried from sample to sample.
    owed: f64,
    level: f64,
    // None until the tap has listened for `FIRST_MS`, when it starts
    // settled at the flow it heard.
    unrest: Option<f64>,
    heard_for: f64,
    heard: f64,
    // Samples the gate is still held open for, and how far.
    hold: f64,
    height: f64,
    open: f64,
    fell: f64,
    // How many drops have fallen, and the most the gate opened since
    // last shown.
    count: u64,
    widest: f64,
    // Samples since the last drop fell, and between it and the one
    // before.
    since: f64,
    gap: f64,
}

impl Tap {
    pub fn new(rate: f64) -> Self {
        Self {
            rate,
            faucet: Faucet::primed(),
            owed: 0.0,
            level: 0.0,
            unrest: None,
            heard_for: 0.0,
            heard: 0.0,
            hold: 0.0,
            height: 0.0,
            open: 0.0,
            fell: 1.0,
            count: 0,
            widest: 0.0,
            since: 0.0,
            gap: 0.0,
        }
    }

    pub fn reset(&mut self) {
        *self = Self::new(self.rate);
    }

    /// The gate's gain for this sample, given what fills the tap.
    pub fn next(&mut self, water: f64, asked: &Asked) -> f64 {
        let x = water.abs();
        let toward = if x > self.level {
            pole(RISE_MS, self.rate)
        } else {
            pole(FALL_MS, self.rate)
        };
        self.level = x + (self.level - x) * toward;
        let db = 20.0 * (self.level + 1e-12).log10();
        self.heard = heard_of(db, asked);
        let wanted = unrest_of(db, asked);
        let unrest = match self.unrest {
            None if self.heard_for < FIRST_MS * 0.001 * self.rate => {
                self.heard_for += 1.0;
                return asked.closed;
            }
            // Once the tap has heard the sound it starts settled at
            // that flow, its first drop falling at once, so the pattern
            // is the one it keeps from the start.
            None => {
                let at = faucet::nearest(wanted);
                self.faucet = at.faucet;
                self.fall(at.fell, wanted, asked);
                wanted
            }
            Some(u) => wanted + (u - wanted) * pole(asked.settle_ms, self.rate),
        };
        self.unrest = Some(unrest);
        // Steps of the faucet a sample, so that a drop falls every
        // Rate on average at this flow.
        let steps = faucet::mean_interval(unrest) / (asked.beat_s * self.rate * STEP);
        let q = faucet::flow(unrest);
        self.since += 1.0;
        self.owed += steps;
        while self.owed >= 1.0 {
            self.owed -= 1.0;
            if let Some(mass) = self.faucet.step(q, STEP) {
                self.fall(mass, unrest, asked);
            }
        }
        let target = match self.hold > 0.0 {
            true => {
                self.hold -= 1.0;
                self.height
            }
            false => 0.0,
        };
        // The edge: most of the way open or shut within Edge.
        self.open = target + (self.open - target) * pole(asked.edge_ms / 3.0, self.rate);
        self.widest = self.widest.max(self.open);
        asked.closed + (1.0 - asked.closed) * self.open
    }

    // A drop of `mass` has fallen: the gate opens for it.
    fn fall(&mut self, mass: f64, unrest: f64, asked: &Asked) {
        let size = mass / usual_drop(unrest);
        self.fell = size.clamp(SMALLEST, BIGGEST);
        self.hold = hold_s(asked.open_ms, size) * self.rate;
        self.height = height_of(size, asked.weight);
        self.count += 1;
        self.gap = self.since;
        self.since = 0.0;
    }

    /// What the picture is drawn from, and the widest the gate opened
    /// since this was last asked.
    pub fn shown(&mut self) -> Shown {
        let widest = std::mem::take(&mut self.widest);
        Shown {
            water: 1.0 - self.unrest.unwrap_or(0.0),
            gate: (widest / FURTHEST).clamp(0.0, 1.0),
            drops: (self.count % DROPS_SHOWN) as f64 / DROPS_SHOWN as f64,
            since: (self.since / self.rate / TIMES_SHOWN_S).clamp(0.0, 1.0),
            gap: (self.gap / self.rate / TIMES_SHOWN_S).clamp(0.0, 1.0),
            swell: self.faucet.swell(),
            fell: (self.fell / BIGGEST).clamp(0.0, 1.0),
            heard: self.heard,
        }
    }
}
