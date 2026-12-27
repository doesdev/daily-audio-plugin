//! What something does to a sound, measured from what went in and what
//! came out. Nothing here knows of a plugin or a host, and nothing here
//! is for the audio thread: it allocates, and takes its time.
//!
//! There are two ways to measure and they answer different questions.
//! `Against` listens to whatever is playing: how much louder or softer
//! each pitch comes out, how far that can be believed, and how much
//! comes out that what went in does not account for. The rest each make
//! a sound to be put through and read what became of it: `Sweep` for
//! the gain, the phase and each harmonic at every pitch, `Tones` for
//! distortion, what folds back and the shape the wave is bent into,
//! `Scan` for all that comes out at every pitch for every pitch that
//! goes in, `Pair` for two pitches at once, `Steps` for the level out at each level in, `Burst` for how fast it
//! gives and recovers, `Hush` for what it says when nothing is said.

mod against;
pub mod chain;
mod late;
mod levels;
pub mod pictures;
mod scan;
mod sweep;
mod tones;
pub mod wav;

pub use against::{Against, Curve};
pub use late::{Late, find_late, find_whole};
pub use levels::{Burst, Bursted, Hush, Hushed, Stepped, Steps};
pub use scan::{ROWS, Scan, Scanned};
pub use sweep::{HARMONICS, Sweep, Swept};
pub use tones::{EITHER, Pair, Paired, Shape, TURN, Tone, Tones};

/// A left and a right.
pub type Stereo = [Vec<f32>; 2];

/// How many pitches a curve is read at: 24 to the octave.
pub const POINTS: usize = 240;
/// The lowest and the highest of them, in Hz.
pub const FROM_HZ: f64 = 20.0;
pub const TO_HZ: f64 = 20_000.0;
/// What is called silence, in dB: nothing here is read further down.
pub const SILENCE_DB: f64 = -200.0;

/// The pitch of each point of a curve.
pub fn point_hz(k: usize) -> f64 {
    FROM_HZ * (TO_HZ / FROM_HZ).powf(k as f64 / (POINTS - 1) as f64)
}

/// The point nearest to a pitch.
pub fn point_of(hz: f64) -> usize {
    let along = (hz / FROM_HZ).max(1e-9).ln() / (TO_HZ / FROM_HZ).ln();
    (along * (POINTS - 1) as f64)
        .round()
        .clamp(0.0, (POINTS - 1) as f64) as usize
}

pub fn power_db(power: f64) -> f64 {
    10.0 * power.max(1e-20).log10()
}

pub fn amp_db(amp: f64) -> f64 {
    power_db(amp * amp)
}

pub fn db_amp(db: f64) -> f64 {
    10f64.powf(db / 20.0)
}

// The first bin and the last each point is made of, and how much of
// the nearest two where it is narrower than one.
pub(crate) fn bins(k: usize, hz_per_bin: f64, most: usize) -> (usize, usize) {
    let half = (TO_HZ / FROM_HZ).powf(0.5 / (POINTS - 1) as f64);
    let hz = point_hz(k);
    let from = (hz / half / hz_per_bin).round() as usize;
    let to = (hz * half / hz_per_bin).round() as usize;
    let nearest = (hz / hz_per_bin).round() as usize;
    match to > from {
        true => (from.min(most), (to - 1).min(most)),
        false => (nearest.min(most), nearest.min(most)),
    }
}

// A phase in degrees, the short way round.
pub(crate) fn wrapped(degrees: f64) -> f64 {
    (degrees + 180.0).rem_euclid(360.0) - 180.0
}

#[cfg(test)]
pub(crate) mod made {
    //! Things that do something known to a sound.
    use crate::Stereo;

    /// The same sound on both sides, whatever `with` makes of each.
    pub fn each(sound: &Stereo, mut with: impl FnMut() -> Box<dyn FnMut(f64) -> f64>) -> Stereo {
        std::array::from_fn(|ch| {
            let mut one = with();
            sound[ch].iter().map(|x| one(*x as f64) as f32).collect()
        })
    }

    /// One pole, 3 dB down at `hz`: gain and phase known on paper.
    pub fn lowpass(hz: f64, rate: f64) -> Box<dyn FnMut(f64) -> f64> {
        let g = (std::f64::consts::PI * hz / rate).tan();
        let mut held = 0.0;
        Box::new(move |x| {
            let v = (x - held) * g / (1.0 + g);
            let y = v + held;
            held = y + v;
            y
        })
    }

    /// Its gain in dB and its phase in degrees at `at`.
    pub fn lowpass_says(hz: f64, rate: f64, at: f64) -> (f64, f64) {
        let tan = |f: f64| (std::f64::consts::PI * f / rate).tan();
        let w = tan(at) / tan(hz);
        (-10.0 * (1.0 + w * w).log10(), -w.atan().to_degrees())
    }

    pub fn late(by: usize) -> Box<dyn FnMut(f64) -> f64> {
        let mut held: std::collections::VecDeque<f64> = vec![0.0; by].into();
        Box::new(move |x| {
            held.push_back(x);
            held.pop_front().unwrap_or(x)
        })
    }

    pub fn noise(seed: u64) -> impl FnMut() -> f64 {
        let mut state = seed | 1;
        move || {
            state ^= state << 13;
            state ^= state >> 7;
            state ^= state << 17;
            (state >> 11) as f64 / (1u64 << 52) as f64 - 1.0
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_points_run_from_end_to_end_and_are_found_again() {
        assert!((point_hz(0) - 20.0).abs() < 1e-9);
        assert!((point_hz(POINTS - 1) - 20_000.0).abs() < 1e-6);
        assert!((0..POINTS).all(|k| point_of(point_hz(k)) == k));
        assert_eq!((point_of(0.0), point_of(1e9)), (0, POINTS - 1));
    }

    #[test]
    fn every_point_has_a_bin_and_none_is_past_the_last() {
        for hz_per_bin in [0.7, 2.9, 23.4] {
            for k in 0..POINTS {
                let (from, to) = bins(k, hz_per_bin, 700);
                assert!(from <= to && to <= 700, "{k}: {from} {to}");
            }
        }
    }
}
