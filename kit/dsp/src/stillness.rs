//! How still the pitch is: from the readings of `Pitch`, whether one
//! note is being held (vibrato and a slow drift count) or the pitch
//! is moving (a run, a slide, a new note), as a number from 0 to 1
//! that grows while a note holds and falls when it moves.
//!
//! Stillroom was built on it, where it steers a room's decay; it
//! came to the kit when a second plugin wanted the same reading
//! (Stillwide, which steers how wide the sound is). A plugin that
//! links two of these by key means the same by Settle, Let go,
//! Steady and In rests.

use crate::PitchRead;

/// What a rest does: keeps the stillness as it was, counts as a held
/// note, or counts as a moving one. In this order on a plugin's
/// In rests.
pub const REST_KEEP: usize = 0;
pub const REST_HELD: usize = 1;
pub const REST_MOVING: usize = 2;

/// A reading less sure than this is no note.
pub const STILL_SURE: f32 = 0.5;

// How slowly the note a held pitch is measured against drifts with
// it, in seconds: slower than any vibrato, so vibrato is measured
// against its middle, and quick enough that a slow glide inside
// Steady stays held.
const DRIFT_SECS: f64 = 0.4;

/// How still the pitch is, from 0 (it has just moved) to 1 (it has
/// held for Settle or longer), worked out from the readings of
/// `Pitch` one sample at a time. Kept in doubles: it counts seconds
/// a sample at a time, for minutes.
#[derive(Debug, Clone, Copy)]
pub struct Stillness {
    rate: f64,
    // The pitch the readings are measured against, in cents, and how
    // long the readings have stayed within Steady of it.
    middle: Option<f64>,
    held_secs: f64,
    still: f64,
    // As set.
    settle_secs: f64,
    fall: f64,
    steady: f64,
    rests: usize,
    drift: f64,
}

impl Stillness {
    pub fn new(rate: f32) -> Self {
        Self {
            rate: rate as f64,
            middle: None,
            held_secs: 0.0,
            still: 0.0,
            settle_secs: 0.6,
            fall: 0.0,
            steady: 50.0,
            rests: REST_KEEP,
            drift: 1.0 - (-1.0 / (DRIFT_SECS * rate as f64)).exp(),
        }
    }

    pub fn reset(&mut self) {
        (self.middle, self.held_secs, self.still) = (None, 0.0, 0.0);
    }

    /// Settle and Let go in milliseconds, Steady in cents, and what a
    /// rest does (`REST_KEEP`, `REST_HELD` or `REST_MOVING`).
    pub fn set(&mut self, settle_ms: f32, let_go_ms: f32, steady_cents: f32, rests: usize) {
        self.settle_secs = (settle_ms as f64 * 0.001).max(0.001);
        // Let go is the time to fall most of the way: three time
        // constants, as Settle is the whole way.
        let tau = (let_go_ms as f64 * 0.001 / 3.0).max(1e-4);
        self.fall = 1.0 - (-1.0 / (tau * self.rate)).exp();
        self.steady = steady_cents.max(0.0) as f64;
        self.rests = rests;
    }

    pub fn get(&self) -> f32 {
        self.still as f32
    }

    /// What is held starts to be held again from here: a note struck.
    pub fn again(&mut self) {
        self.held_secs = 0.0;
    }

    /// One sample of something held, or of a rest, for what tells by other
    /// means than one pitch when it has moved, and says so with `again`.
    #[inline]
    pub fn count(&mut self, sounds: bool) -> f32 {
        match sounds {
            true => {
                self.held_secs += 1.0 / self.rate;
                self.go()
            }
            false => self.next(None),
        }
    }

    /// One sample, with the latest reading: the stillness now.
    #[inline]
    pub fn next(&mut self, read: Option<PitchRead>) -> f32 {
        let dt = 1.0 / self.rate;
        match read.filter(|r| r.sure >= STILL_SURE && r.hz > 0.0) {
            Some(read) => {
                let cents = 1200.0 * (read.hz as f64 / 440.0).log2();
                match self.middle {
                    Some(middle) if (cents - middle).abs() <= self.steady => {
                        self.middle = Some(middle + (cents - middle) * self.drift);
                        self.held_secs += dt;
                    }
                    // A new note, or the first: it has held for no
                    // time yet.
                    _ => (self.middle, self.held_secs) = (Some(cents), 0.0),
                }
            }
            None => match self.rests {
                REST_HELD => self.held_secs += dt,
                REST_MOVING => (self.middle, self.held_secs) = (None, 0.0),
                _ => return self.still as f32,
            },
        }
        self.go()
    }

    #[inline]
    fn go(&mut self) -> f32 {
        // It grows as the note holds, along a straight line to one
        // over Settle, and falls toward that line over Let go when the
        // note moves, so a new note lets go quickly but not with a
        // jump.
        let want = (self.held_secs / self.settle_secs).min(1.0);
        self.still = match want >= self.still {
            true => want,
            false => self.still + (want - self.still) * self.fall,
        };
        self.still as f32
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const RATE: f32 = 48_000.0;

    // Readings of `hz` for `seconds`; the last stillness.
    fn hold(s: &mut Stillness, hz: Option<f32>, seconds: f32) -> f32 {
        let read = hz.map(|hz| PitchRead { hz, sure: 0.9 });
        (0..(seconds * RATE) as usize).fold(0.0, |_, _| s.next(read))
    }

    #[test]
    fn a_held_note_grows_still_over_settle_and_a_new_note_lets_go() {
        let mut s = Stillness::new(RATE);
        s.set(500.0, 100.0, 50.0, REST_KEEP);
        let half = hold(&mut s, Some(220.0), 0.25);
        assert!((half - 0.5).abs() < 0.02, "half way through Settle: {half}");
        let full = hold(&mut s, Some(221.0), 0.3);
        assert!(full > 0.999, "past Settle, within Steady: {full}");
        let gone = hold(&mut s, Some(247.0), 0.1);
        assert!(gone < 0.25, "a new note, Let go later: {gone}");
    }

    #[test]
    fn letting_go_falls_with_no_step() {
        let mut s = Stillness::new(RATE);
        s.set(200.0, 100.0, 50.0, REST_KEEP);
        hold(&mut s, Some(220.0), 0.5);
        let read = Some(PitchRead {
            hz: 330.0,
            sure: 0.9,
        });
        let mut last = s.get();
        let biggest = (0..4800)
            .map(|_| {
                let now = s.next(read);
                let step = (now - last).abs();
                last = now;
                step
            })
            .fold(0.0f32, f32::max);
        assert!(biggest < 0.01, "the biggest step was {biggest}");
    }

    #[test]
    fn a_rest_keeps_counts_as_held_or_counts_as_moving_as_asked() {
        let cases = [
            (REST_KEEP, 0.5, 0.5),
            (REST_HELD, 0.5, 1.0),
            (REST_MOVING, 0.0, 0.05),
        ];
        for (rests, low, high) in cases {
            let mut s = Stillness::new(RATE);
            s.set(1000.0, 100.0, 50.0, rests);
            hold(&mut s, Some(220.0), 0.5);
            let after = hold(&mut s, None, 0.6);
            assert!(
                (low - 0.02..=high + 0.02).contains(&after),
                "{rests}: {after}"
            );
        }
    }

    #[test]
    fn vibrato_inside_steady_is_held_and_wider_vibrato_is_moving() {
        let swung = |steady: f32| {
            let mut s = Stillness::new(RATE);
            s.set(500.0, 100.0, steady, REST_KEEP);
            (0..(2.0 * RATE) as usize)
                .map(|i| {
                    let t = i as f32 / RATE;
                    let cents = 40.0 * (std::f32::consts::TAU * 5.5 * t).sin();
                    let hz = 220.0 * 2f32.powf(cents / 1200.0);
                    s.next(Some(PitchRead { hz, sure: 0.9 }))
                })
                .last()
                .unwrap()
        };
        assert!(swung(60.0) > 0.99, "40 cents of vibrato, Steady 60");
        assert!(swung(15.0) < 0.3, "40 cents of vibrato, Steady 15");
    }

    #[test]
    fn an_unsure_reading_is_no_note() {
        let mut s = Stillness::new(RATE);
        s.set(500.0, 100.0, 50.0, REST_MOVING);
        hold(&mut s, Some(220.0), 0.6);
        let read = Some(PitchRead {
            hz: 220.0,
            sure: 0.3,
        });
        let after = (0..4800).fold(0.0, |_, _| s.next(read));
        assert!(after < 0.1, "unsure readings counted as a rest: {after}");
    }
}
