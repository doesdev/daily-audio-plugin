//! Building blocks for the audio thread. Each is made (and may
//! allocate) in a plugin's `prepare`, and from then on only does
//! arithmetic: no allocation, no locks, no waiting.
//!
//! The kit ratchets: when a plugin needs a block that is not here and
//! another plugin could use, it goes in here with its own tests, not
//! in the plugin.

// These hot paths walk the chunks of two or three slices in lockstep,
// which `chunks_exact` as an iterator says plainly. `as_chunks` gives
// one slice's chunks beside their remainder, which is not what these
// want. The lint asking for it is new in clippy 0.1.98; CI pins an
// older toolchain that does not know it, and an unknown lint name is
// an error under `-D warnings`, so `unknown_lints` is allowed beside
// it. The code is correct and unchanged by it.
#![allow(unknown_lints)]
#![allow(clippy::chunks_exact_to_as_chunks)]

mod alone;
mod arms;
mod band_ride;
mod bands;
mod body;
mod ceiling;
mod circuit;
mod correlation;
mod coupling;
mod course;
mod delay;
mod dither;
mod early;
mod echoes;
mod eq;
/// Shaw's dripping tap, a mass on a spring (Drip Feed, Trickle).
pub mod faucet;
mod follow;
mod follower;
mod frames;
mod habit;
mod held;
mod inductor;
mod lag;
mod least;
mod level_match;
mod level_pair;
mod likeness;
mod loudness;
mod metal;
mod mid_side;
mod oversample;
mod partials;
mod pitch;
mod reverb;
mod ringing;
mod rub;
mod shift;
mod smear;
mod smooth;
mod split;
mod still_pitch;
mod stillness;
mod svf;
mod swell;
mod tap;
mod taps;
mod thicken;
mod transformer;
mod transient;
mod transient_fit;
mod transient_ongoing;
#[cfg(test)]
mod transient_reference;
mod transient_split;
mod tube;
mod turned;
mod two_lengths;
mod valve_loop;
mod wait;
mod walls;
mod widen;

pub use alone::{Alone, Part};
pub use arms::{Arm, Arms, Node, arms_at};
pub use band_ride::{BandRide, RIDE_BANDS, RideShape};
pub use bands::{
    BandMix, Bands, Fft, LANES, LATENCIES_MS, LOWEST_HZ, MOST_BANDS, NARROWEST_HZ, WAITS,
};
pub use body::{BODY_MODES, Body, Mode};
pub use ceiling::{CEILING_MARGIN_DB, Ceiling, Release};
pub use circuit::{CAPS, COILS, Circuit, Core, POINTS, RESISTORS, Wiring, Wound};
pub use correlation::Correlation;
pub use coupling::Coupling;
pub use course::{COURSE_RATE, Course, Stretch};
pub use delay::Delay;
pub use dither::{DITHER_BITS, Dither, DitherShape};
pub use early::{Plan, Shape};
pub use echoes::{ECHOES_LONGEST_S, ECHOES_RATE, FirstEchoes, TONE_DB, TONES, tone_hz};
pub use eq::{
    EQ_ANALOG_WAIT, EQ_BAND_SETTINGS, EQ_CONSOLE, EQ_FEEDBACK, EQ_FLAT, EQ_FLAT_SLOPES, EQ_GAIN,
    EQ_PASSIVE, EQ_Q, EQ_Q_FLAT, EQ_SHAPED, EQ_SHELF_Q, EQ_STEEP, EQ_STRAIGHT, EQ_WALL, Eq,
    EqAutoGain, EqBand, EqBeside, EqCurve, EqDynamic, EqMakeUp, EqResolution, EqStands,
    MAKE_UP_OCTAVES, MOST_EQ_BANDS, Place as EqPlace, SLOPE_STEP, STEEPEST, Shape as EqShape,
    eq_analog_db, eq_band_db, eq_gentle, eq_lean, eq_slope,
};
pub use follow::{
    FOLLOW_BANDS, FOLLOW_FROM, FOLLOW_TO, Follow, FollowBands, Followed, OF_LEFT, OF_MIDDLE,
    OF_RIGHT, OF_SIDES, OF_STEREO,
};
pub use follower::Follower;
pub use frames::{Frames, Spectra};
pub use habit::{
    AHEAD, Asked, CELLS, COLUMNS, FLOOR_DB, HITS, Habit, MOST_LATE, MOST_SLACK, STRANGE, gain_db,
};
pub use held::Held;
pub use inductor::{
    COIL_FLOOR, CoilBand, CoilKind, CoilShape, Coils, Inductor, MOST_Q, Winding, coil_fill,
    coil_push,
};
pub(crate) use lag::{Breaking, Breaks, Lag};
pub use least::{Depth, LeastChange, TONE};
pub use level_match::Match;
pub use level_pair::LevelPair;
pub use likeness::{
    Echoed, LONGEST_S as LIKENESS_LONGEST_S, Likeness, Loud, Rung, Sided, Unlike, likeness,
    likeness_while,
};
pub use loudness::{Loudness, SILENT, SPREAD};
pub use metal::{DUST, Magnet, Metal, NICKEL, PLAYS, STEEL};
pub use mid_side::{BOTH, MID, MidSide, SIDE, SideCut, decode, encode, leak_db, mid_side_gains};
pub use oversample::{Bend, FLOOR, Filters, Halved, MOST, Need, Oversampled, Reach, Twice, dot};
pub use partials::{PartialShape, find_partials};
pub use pitch::{Pitch, PitchRead};
pub use reverb::{
    DUCK_DB, Decay, LOWS_UNDER, MOST_WALLS, MakeWay, NEAREST, PREDELAY_MS, Point, Predelay, Reverb,
    Room, Stands, Style, Way,
};
pub use ringing::{RINGS, Ringing};
pub use rub::{Ear, MOST_PARTIALS, RUB_BANDS, WORST, band_of, pair, roughness, roughness_by_band};
pub use shift::{SHIFT, Shift};
pub use smear::{SPREAD_MOST_MS, STAGES as SMEAR_STAGES, Smear};
pub use smooth::Smooth;
pub use still_pitch::{HEARS_CHORDS, HEARS_ONE, STRIKES_DB, StillPitch};
pub use stillness::{REST_HELD, REST_KEEP, REST_MOVING, STILL_SURE, Stillness};
pub use svf::{Svf, SvfOut};
pub use swell::SWELL_SECS;
pub use tap::Tap;
pub use taps::{
    EchoTap, MOST_TAP_ROUNDS, MOST_TAP_VOICES, TAP_OPEN_HZ, TAP_PIECE, TapEcho, Taps, tap_share,
};
pub use thicken::{EVEN_AT_DB, EVENS_DB, Thicken};
pub use transformer::{IronShape, MOST_LEAN, PUSH, Transformer, iron_curve, iron_slope};
pub use transient::{TRANSIENT_BANDS, Transient, TransientShape, Transients};
pub use transient_fit::TRANSIENT_KEYS;
pub use transient_split::{TransientKey, TransientParts, TransientSplit};
pub use tube::{
    PENTODE, PLAYING_TURNS, RENDERING_TURNS, STRAPPED, TRIODE, Tube, TubeShape, tube_curve,
};
pub use two_lengths::{Length, TwoLengths};
pub use valve_loop::{
    CONDUCTS, DEEPEST, EMISSION_KNEE, HISS, LEAST_Q, ValveLoop, follows_in, held_under, loop_gain,
    quench_at, tank_q,
};
pub use wait::Wait;
pub use widen::{BY_ECHO, BY_PITCH, BY_ROOM, BY_SMEAR, BY_TURN, Widen, widen_by};

/// A number so small it is silence, added and taken away again so a
/// decaying filter never slows to a crawl on denormals.
pub const TINY: f32 = 1e-20;

/// The one-pole coefficient that covers 63% of a step in `ms`.
pub fn pole(ms: f32, rate: f32) -> f32 {
    match ms > 0.0 {
        true => (-1.0 / (ms * 0.001 * rate)).exp(),
        false => 0.0,
    }
}

/// How loud the hiss is under a low note put through `through` at
/// `rate`, in dB under the note. A low note at a high rate, and
/// whatever a gentle curve adds to it, is smooth: each sample is the
/// mean of its neighbours to 150 dB. So what is left after taking
/// each from that mean is rounding, which is not smooth at all. This
/// is how a block that keeps a memory in singles is found out
/// (`docs/quality.md`, "Doubles").
#[cfg(test)]
pub(crate) fn hiss(rate: f32, hz: f32, level: f32, mut through: impl FnMut(f32) -> f32) -> f64 {
    let n = (rate * 0.5) as usize;
    let out: Vec<f64> = (0..n)
        .map(|i| {
            let turn = std::f64::consts::TAU * hz as f64 * i as f64 / rate as f64;
            through((level as f64 * turn.sin()) as f32) as f64
        })
        .collect();
    let rough = out[n / 2..]
        .windows(3)
        .map(|w| (w[1] - (w[0] + w[2]) * 0.5).powi(2))
        .sum::<f64>()
        / (n / 2 - 2) as f64;
    // White noise of size s leaves 1.5 s^2 of itself here.
    20.0 * ((rough / 1.5).sqrt() / level as f64).max(1e-12).log10()
}
