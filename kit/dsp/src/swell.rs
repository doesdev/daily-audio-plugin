//! What goes into a room, given out over a while: a room that comes up,
//! holds and only then dies away, as a hall does and a plate does not.
//!
//! Every channel is heard at six places in the time it takes, no two
//! channels at the same ones and some turned over, so what was a burst is
//! a stretch of noise. How loud each is goes by how fast the room falls:
//! what is put in makes up for what is lost, and the room holds. It is as
//! loud all told as it was.

use crate::reverb::{Bank, N, Scatter, nearer_by};
use std::f32::consts::PI;

/// The longest a room takes to come up and hold, in seconds.
pub const SWELL_SECS: f32 = 0.5;

const TAPS: usize = 6;
// Under this some of what goes in goes in at once, and more the shorter
// it is: six places all in one are no swell but a change of tone.
const SHORT: f32 = 0.03;
const EASE: f32 = 0.001;
const MOVE_MS: f32 = 200.0;

type Places = [[usize; TAPS]; N];

// How loud what goes in at once is, and then each place.
type Gains = [f32; TAPS + 1];
const AT_ONCE: Gains = [1.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0];

pub(crate) struct Swell {
    lines: Bank,
    rate: f32,
    // Where in its share of the time each place is, and which way up.
    within: [[f32; TAPS]; N],
    turned: [[f32; TAPS]; N],
    // Where they are, where they were and how much of that is left, and
    // where they are to go once that has gone.
    places: Places,
    were: Places,
    next: Places,
    left: f32,
    gains: Gains,
    want: Gains,
    // How much of what comes is let into the lines, so that they begin
    // with no click, and how much of them is heard: none once frozen.
    into: f32,
    open: f32,
    on: bool,
}

impl Swell {
    pub(crate) fn new(rate: f32) -> Self {
        // Each channel's place falls in its own eighth of the share, and
        // which has which is scattered: none are bunched.
        let mut scatter = Scatter(0x0b1d_2e57);
        let mut within = [[0.0; TAPS]; N];
        for k in 0..TAPS {
            let mut order: [usize; N] = std::array::from_fn(|i| i);
            for i in (1..N).rev() {
                order.swap(i, (scatter.next() * (i + 1) as f32) as usize);
            }
            for (line, order) in within.iter_mut().zip(order) {
                line[k] = (order as f32 + scatter.next()) / N as f32;
            }
        }
        Self {
            lines: Bank::new((SWELL_SECS * rate) as usize + 8),
            rate,
            within,
            // The rows of a Hadamard matrix, with the first, which is all
            // one way up, for what goes in at once: however near each other
            // the places are, over the eight channels no two add up.
            turned: std::array::from_fn(|i| {
                std::array::from_fn(|k| match (i & (k + 1)).count_ones() % 2 {
                    0 => 1.0,
                    _ => -1.0,
                })
            }),
            places: [[1; TAPS]; N],
            were: [[1; TAPS]; N],
            next: [[1; TAPS]; N],
            left: 0.0,
            gains: AT_ONCE,
            want: AT_ONCE,
            into: 1.0,
            open: 1.0,
            on: false,
        }
    }

    // Never over the one it was made for.
    pub(crate) fn at_rate(&mut self, rate: f32) {
        self.rate = rate;
    }

    // Nothing in it, and all of it where it is wanted.
    pub(crate) fn reset(&mut self) {
        self.lines.clear();
        (self.places, self.left) = (self.next, 0.0);
        self.gains = self.want;
        (self.into, self.open) = (1.0, 1.0);
        self.on = self.want != AT_ONCE;
    }

    // How long it is to take, in a room that falls 60 dB in `rings`
    // seconds. At nought what goes in goes in at once.
    pub(crate) fn ask(&mut self, secs: f32, rings: f32) {
        let secs = match secs.is_finite() {
            true => secs.clamp(0.0, SWELL_SECS),
            false => 0.0,
        };
        self.want = gains(secs, rings);
        if self.want == AT_ONCE {
            return;
        }
        let share = secs * self.rate / TAPS as f32;
        self.next = self
            .within
            .map(|line| std::array::from_fn(|k| ((k as f32 + line[k]) * share).round() as usize));
        if !self.on {
            self.lines.clear();
            (self.places, self.left) = (self.next, 0.0);
            (self.into, self.on) = (0.0, true);
        }
    }

    #[inline]
    pub(crate) fn next(&mut self, x: [f32; N], frozen: bool) -> [f32; N] {
        match self.on {
            true => self.given_out(x, frozen),
            false => x,
        }
    }

    fn given_out(&mut self, x: [f32; N], frozen: bool) -> [f32; N] {
        if self.into < 1.0 {
            self.into = nearer_by(self.into, 1.0, EASE);
        }
        self.lines.write(&x.map(|x| x * self.into));
        if self.gains != self.want {
            for (now, want) in self.gains.iter_mut().zip(self.want) {
                *now = nearer_by(*now, want, EASE);
            }
            if self.gains == AT_ONCE {
                self.on = false;
                return x;
            }
        }
        let open = if frozen { 0.0 } else { 1.0 };
        if self.open != open {
            self.open = nearer_by(self.open, open, EASE);
        }
        if self.left == 0.0 && self.places != self.next {
            (self.were, self.places, self.left) = (self.places, self.next, 1.0);
        }
        let held = self.heard(&self.places);
        let held = match self.left > 0.0 {
            true => {
                let were = self.heard(&self.were);
                let (gone, come) = (0.5 * PI * self.left).sin_cos();
                self.left = (self.left - 1000.0 / (MOVE_MS * self.rate)).max(0.0);
                std::array::from_fn(|i| held[i] * come + were[i] * gone)
            }
            false => held,
        };
        std::array::from_fn(|i| x[i] * self.gains[0] + held[i] * self.open)
    }

    #[inline]
    fn heard(&self, places: &Places) -> [f32; N] {
        std::array::from_fn(|i| {
            let each = self.turned[i].iter().zip(&places[i]).zip(&self.gains[1..]);
            each.map(|((turned, back), gain)| turned * gain * self.lines.tap(i, *back))
                .sum()
        })
    }
}

// How loud each place is, for a room that comes up over the first half of
// `secs` and holds for the rest. What goes in at each moment is what the
// room is to gain and what it loses meanwhile.
fn gains(secs: f32, rings: f32) -> Gains {
    if secs <= 0.0 {
        return AT_ONCE;
    }
    let falls = 6.0 * std::f32::consts::LN_10 * secs / rings.max(0.05);
    let up = |along: f32| (PI * along.min(0.5)).sin().powi(2);
    const FINE: usize = 16;
    let put: [f32; TAPS] = std::array::from_fn(|k| {
        let at = |j: usize| (k * FINE + j) as f32 / (TAPS * FINE) as f32;
        let lost = (0..FINE).map(|j| up(at(j))).sum::<f32>() * falls / (TAPS * FINE) as f32;
        up(at(FINE)) - up(at(0)) + lost
    });
    let all: f32 = put.iter().sum();
    let along = (secs / SHORT).min(1.0);
    let later = along * along * (3.0 - 2.0 * along);
    std::array::from_fn(|k| match k {
        0 => (1.0 - later).sqrt(),
        _ => (later * put[k - 1] / all).sqrt(),
    })
}
