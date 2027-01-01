//! The first echoes off the walls of a small room, for the sides
//! alone. Each comes to one ear before the other, and is put there on
//! the left or on the right by which; what is on one side is opposite
//! on the other, so in mono the room is gone and the sound is as it
//! came.
//!
//! The walls are `early`'s plain box, worked out by mirrors, with its
//! echoes brought nearer or further by Spread. As much comes from the
//! left as from the right, so a low note, to which they are all one
//! moment, is left in the middle.

use crate::early::echoes_of_a_box;
use crate::smear::SPREAD_MOST_MS;

/// Echoes in all, half to each side.
pub(crate) const MANY: usize = 40;
// How far one is ever behind, as so many times Spread.
const LATEST: f64 = 3.0;
// What the air and the walls take off the top, and what spreads the
// echoes that have met more than one wall.
const DULL_HZ: f64 = 7_000.0;
const SPREADS_MS: [f64; 2] = [1.3, 2.1];
const SPREADS: f64 = 0.5;
const FADE_MS: f64 = 30.0;
// In a small room the echoes come so close that they undo each other's
// lows. It is brought up to be as loud as the middle for a sound that
// falls away over this pitch, but never by more than `MOST_UP`.
const LEVEL_HZ: f64 = 2_000.0;
const MOST_UP: f64 = 4.0;

/// One echo: how late, against Spread, how loud and on which side, and
/// whether it met one wall or more.
#[derive(Debug, Clone, Copy, Default)]
pub(crate) struct Off {
    pub late: f64,
    pub gain: f64,
    pub again: bool,
}

pub(crate) struct Walls {
    rate: f64,
    line: Vec<f64>,
    at: usize,
    // How much of the line has been written since it was cleared.
    fresh: usize,
    echoes: [Off; MANY],
    // How far back each is read, now and where it is going.
    back: [[usize; MANY]; 2],
    level: [f64; 2],
    spread: Option<f64>,
    to: f64,
    along: f64,
    step: f64,
    spreads: [(Vec<f64>, usize); 2],
    dull: f64,
    dulled: f64,
}

impl Walls {
    /// Room for the longest Spread at `rate`. Allocates.
    pub fn new(rate: f32) -> Self {
        let rate = rate as f64;
        let longest = LATEST * SPREAD_MOST_MS as f64 * 0.001 * rate;
        Self {
            rate,
            line: vec![0.0; (longest as usize + 4).next_power_of_two()],
            at: 0,
            fresh: 0,
            echoes: echoes_of_a_box(LATEST),
            back: [[1; MANY]; 2],
            level: [1.0; 2],
            spread: None,
            to: 0.0,
            along: 0.0,
            step: 1_000.0 / (FADE_MS * rate),
            spreads: SPREADS_MS.map(|ms| (vec![0.0; (ms * 0.001 * rate).round() as usize], 0)),
            dull: 1.0 - (-std::f64::consts::TAU * DULL_HZ / rate).exp(),
            dulled: 0.0,
        }
    }

    /// Empty, and at whatever Spread it is next asked for at once.
    pub fn reset(&mut self) {
        self.fresh = 0;
        self.spread = None;
        self.dulled = 0.0;
        for (line, _) in &mut self.spreads {
            line.fill(0.0);
        }
    }

    fn place(&mut self, which: usize, spread: f64) {
        let most = self.line.len() - 1;
        let back = self
            .echoes
            .map(|one| ((one.late * spread).round() as usize).clamp(1, most));
        // How alike such a sound is to itself a while later falls away
        // evenly, so what the echoes come to is a sum over every pair.
        let fall = -std::f64::consts::TAU * LEVEL_HZ / self.rate;
        let mut power = 0.0;
        for (i, one) in self.echoes.iter().enumerate() {
            power += one.gain * one.gain;
            for (k, other) in self.echoes.iter().enumerate().take(i) {
                let apart = back[i].abs_diff(back[k]) as f64;
                power += 2.0 * one.gain * other.gain * (fall * apart).exp();
            }
        }
        self.back[which] = back;
        self.level[which] = power.max(1.0 / (MOST_UP * MOST_UP)).sqrt().recip();
    }

    // What the walls give back, by one wall and by more.
    #[inline]
    fn heard(&self, which: usize) -> [f64; 2] {
        let mask = self.line.len() - 1;
        let mut out = [0.0; 2];
        for (one, back) in self.echoes.iter().zip(&self.back[which]) {
            if *back < self.fresh {
                let x = self.line[self.at.wrapping_sub(*back) & mask];
                out[one.again as usize] += x * one.gain;
            }
        }
        out.map(|x| x * self.level[which])
    }

    #[inline]
    pub fn next(&mut self, x: f64, spread: f64) -> f64 {
        self.at = (self.at + 1) & (self.line.len() - 1);
        self.line[self.at] = x;
        self.fresh = (self.fresh + 1).min(self.line.len());
        let spread = spread.min(SPREAD_MOST_MS as f64 * 0.001 * self.rate);
        let now = match self.spread {
            Some(now) => now,
            None => {
                self.place(0, spread);
                (self.spread, self.to) = (Some(spread), spread);
                spread
            }
        };
        // The walls stand still: at another Spread it is another room,
        // and the one fades into the other.
        if self.to == now && (spread - now).abs() > 0.25 {
            self.place(1, spread);
            (self.to, self.along) = (spread, 0.0);
        }
        let mut out = self.heard(0);
        if self.to != now {
            self.along = (self.along + self.step).min(1.0);
            let new = self.heard(1);
            let share = self.along * self.along * (3.0 - 2.0 * self.along);
            for (out, new) in out.iter_mut().zip(new) {
                *out += (new - *out) * share;
            }
            if self.along >= 1.0 {
                self.back[0] = self.back[1];
                self.level[0] = self.level[1];
                self.spread = Some(self.to);
            }
        }
        let again = self.spreads.iter_mut().fold(out[1], |x, (line, at)| {
            let old = line[*at];
            let kept = x - SPREADS * old;
            line[*at] = kept;
            *at = (*at + 1) % line.len();
            old + SPREADS * kept
        });
        self.dulled += (out[0] + again - self.dulled) * self.dull;
        self.dulled
    }
}
