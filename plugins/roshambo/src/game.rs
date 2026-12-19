//! The game: hands in a ring, each of which can be overthrown by the
//! next and by no other (May and Leonard's cyclic competition). A hand
//! is a level that grows by itself and is held down by the others:
//!
//! ```text
//! x' = x (r - x - NEXT * (the one before) - REST * (the others)) + floor
//! ```
//!
//! `NEXT` is under one, so a hand can still grow while the one before
//! it leads, and `REST` is over one, so no other hand can. Whoever
//! leads is therefore already losing to one hand, and the lead goes
//! round for as long as there are three or more.
//!
//! `floor` is what keeps a beaten hand from being gone for good. It
//! sets how long a turn is in the rule's own time, since a hand grows
//! from there, and how much of a turn is spent changing over.

/// The most hands a ring has.
pub const MOST_HANDS: usize = 24;
/// How hard the leader holds down the one hand that can overthrow it.
pub const NEXT: f64 = 0.5;
/// How hard it holds down every other.
pub const REST: f64 = 2.0;
/// The floor at no Overlap and at all of it, as powers of ten.
const FLOOR_FROM: f64 = -6.0;
const FLOOR_TO: f64 = -2.0;
/// The longest step the rule is worked in, in its own time.
const STEP: f64 = 0.05;
// A host may ask for a rate so low that a turn is a few samples.
const MOST_STEPS: f64 = 400.0;

/// The floor at `overlap`, 0 to 1.
pub fn floor_of(overlap: f64) -> f64 {
    10f64.powf(FLOOR_FROM + (FLOOR_TO - FLOOR_FROM) * overlap.clamp(0.0, 1.0))
}

/// How long a turn lasts in the rule's own time when all hands are
/// equal. Measured: it is a straight line in the power of the floor,
/// the same within a few percent from three hands to twelve, since a
/// hand always has the same way to grow.
pub fn turn_of(overlap: f64) -> f64 {
    let power = FLOOR_FROM + (FLOOR_TO - FLOOR_FROM) * overlap.clamp(0.0, 1.0);
    -2.44 - 4.64 * power
}

/// Moves the hands on by `time`, in the rule's own time. `grow` is how
/// fast each grows alone, one being even.
pub fn play(x: &mut [f64], grow: &[f64], floor: f64, time: f64) {
    let n = x.len().min(MOST_HANDS);
    if n == 0 {
        return;
    }
    let steps = (time / STEP).ceil().clamp(1.0, MOST_STEPS);
    let dt = (time / steps).min(0.2);
    for _ in 0..steps as usize {
        let all: f64 = x[..n].iter().sum();
        let mut before = x[n - 1];
        for i in 0..n {
            let me = x[i];
            let held = match n {
                1 => me,
                _ => me + NEXT * before + REST * (all - me - before),
            };
            x[i] = (me + dt * (me * (grow[i] - held) + floor)).clamp(0.0, 2.0);
            before = me;
        }
    }
}
