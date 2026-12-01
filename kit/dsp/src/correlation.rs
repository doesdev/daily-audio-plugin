//! How alike the left and the right are, from one, the same sound on
//! both, through nought, nothing in common, to minus one, the same
//! sound upside down on one side. It is the number that says whether
//! a stereo sound will survive being played in mono: near minus one
//! the two sides cancel and what was there is gone
//! (`docs/mid-side.md`).
//!
//! It is the sum of left times right over the root of the sum of each
//! squared, each sum kept over the last third of a second or so.

use crate::pole;

/// How long the sums look back, in milliseconds.
const WINDOW_MS: f32 = 300.0;
/// Below this there is nothing to compare: 100 dB down.
const FLOOR: f32 = 1e-10;

#[derive(Debug, Clone, Copy)]
pub struct Correlation {
    both: f32,
    left: f32,
    right: f32,
    keep: f32,
}

impl Correlation {
    pub fn new(rate: f32) -> Self {
        Self {
            both: 0.0,
            left: 0.0,
            right: 0.0,
            keep: pole(WINDOW_MS, rate),
        }
    }

    pub fn reset(&mut self) {
        (self.both, self.left, self.right) = (0.0, 0.0, 0.0);
    }

    /// Takes one frame in.
    #[inline]
    pub fn next(&mut self, left: f32, right: f32) {
        let take = 1.0 - self.keep;
        self.both += (left * right - self.both) * take;
        self.left += (left * left - self.left) * take;
        self.right += (right * right - self.right) * take;
    }

    /// From minus one to one. Silence, and one side alone, are nought:
    /// there is nothing there for the sides to disagree about.
    pub fn value(&self) -> f32 {
        let size = (self.left * self.right).sqrt();
        match size > FLOOR {
            true => (self.both / size).clamp(-1.0, 1.0),
            false => 0.0,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // What it says after a second of `frame`.
    fn after(frame: impl Fn(usize) -> (f32, f32)) -> f32 {
        let mut c = Correlation::new(48_000.0);
        (0..48_000).for_each(|i| {
            let (l, r) = frame(i);
            c.next(l, r);
        });
        c.value()
    }

    fn tone(i: usize, hz: f32) -> f32 {
        (std::f32::consts::TAU * hz * i as f32 / 48_000.0).sin()
    }

    #[test]
    fn it_runs_from_the_same_on_both_sides_to_opposite() {
        type Case = (&'static str, fn(usize) -> (f32, f32), f32);
        let cases: [Case; 6] = [
            (
                "the same on both",
                |i| (tone(i, 440.0), tone(i, 440.0)),
                1.0,
            ),
            (
                "the same, one quieter",
                |i| (tone(i, 440.0), 0.1 * tone(i, 440.0)),
                1.0,
            ),
            ("opposite", |i| (tone(i, 440.0), -tone(i, 440.0)), -1.0),
            (
                "nothing in common",
                |i| (tone(i, 440.0), tone(i, 557.0)),
                0.0,
            ),
            (
                "a quarter turn apart",
                |i| (tone(i, 440.0), tone(i + 27, 440.0)),
                0.0,
            ),
            ("silence", |_| (0.0, 0.0), 0.0),
        ];
        for (name, frame, want) in cases {
            let got = after(frame);
            assert!((got - want).abs() < 0.03, "{name}: {got}");
        }
    }

    #[test]
    fn one_side_alone_is_nought_and_not_a_fault() {
        assert_eq!(after(|i| (tone(i, 440.0), 0.0)), 0.0);
    }

    #[test]
    fn widening_takes_it_down_and_turning_the_sides_up_past_the_middle_takes_it_under() {
        // A middle and its sides: alike is one, sides as loud as the
        // middle is nought, sides louder is under it.
        let at = |sides: f32| {
            after(move |i| {
                let (m, s) = (tone(i, 440.0), sides * tone(i, 557.0));
                (m + s, m - s)
            })
        };
        assert!(at(0.0) > 0.97);
        assert!(at(1.0).abs() < 0.05);
        assert!(at(2.0) < -0.5);
        assert!(at(0.5) > at(1.0) && at(1.0) > at(2.0));
    }
}
