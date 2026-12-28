//! The rule each overtone is pulled by, and the bodies it starts from.
//! `ui/ladder.js` works the same sums for the picture, and a test on
//! each side holds the two to the same numbers.

use kit_dsp::Mode;

/// Overtones a key strikes, the note itself among them.
pub const PARTIALS: usize = 12;
/// How much longer a strike at full force holds out at Hold's top.
pub const HOLD_MOST: f64 = 3.0;

pub const BAR: usize = 0;
pub const BOWL: usize = 1;
pub const DRUM: usize = 2;
pub const WIRE: usize = 3;

// A circular drumhead's first twelve modes over its lowest: the zeros
// of Bessel's functions, j(m, n) / j(0, 1).
const DRUMHEAD: [f64; PARTIALS] = [
    1.0, 1.594, 2.136, 2.296, 2.653, 2.918, 3.156, 3.501, 3.600, 4.060, 4.231, 4.602,
];
// A bar free at both ends: the roots of cos(b) cosh(b) = 1, the
// first five worked out and the rest as near as (2n + 1) pi / 2.
const BAR_ROOTS: [f64; 5] = [4.730_04, 7.853_20, 10.995_61, 14.137_17, 17.278_76];
// How stiff the wire is: its overtones lie sharp of the harmonics by
// more the higher they are, as a piano's do, only far more.
const STIFF: f64 = 0.02;

/// The overtones of `body` over its lowest, from the lowest up.
pub fn ratios(body: usize) -> [f64; PARTIALS] {
    std::array::from_fn(|k| {
        let n = k as f64;
        match body {
            BAR => {
                let root = |i: usize| match i < BAR_ROOTS.len() {
                    true => BAR_ROOTS[i],
                    false => (2.0 * i as f64 + 3.0) * std::f64::consts::FRAC_PI_2,
                };
                (root(k) / root(0)).powi(2)
            }
            // A ring bending: n (n^2 - 1) / sqrt(n^2 + 1), from n = 2.
            BOWL => {
                let ring = |m: f64| m * (m * m - 1.0) / (m * m + 1.0).sqrt();
                ring(n + 2.0) / ring(2.0)
            }
            DRUM => DRUMHEAD[k],
            _ => {
                let m = n + 1.0;
                m * ((1.0 + STIFF * m * m) / (1.0 + STIFF)).sqrt()
            }
        }
    })
}

/// One overtone of a sound someone brought in: how loud it was, and
/// how long it rang over how long the sound did.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Own {
    pub ratio: f64,
    pub gain: f64,
    pub ring: f64,
}

/// The overtones a key strikes of a sound made of `modes`, which are in
/// the order they are heard most of: as many of those as a key strikes,
/// from the lowest up. Where there are fewer, the rest are silent.
pub fn own(modes: &[Mode]) -> [Own; PARTIALS] {
    let mut most: Vec<&Mode> = modes.iter().take(PARTIALS).collect();
    most.sort_by(|a, b| a.ratio.total_cmp(&b.ratio));
    std::array::from_fn(|k| match most.get(k) {
        Some(m) => Own {
            ratio: m.ratio,
            gain: m.gain,
            ring: m.ring,
        },
        None => Own {
            ratio: 1.0,
            gain: 0.0,
            ring: 1.0,
        },
    })
}

/// Whether an overtone is the note itself, to half a semitone.
pub fn is_note(ratio: f64) -> bool {
    (ratio - 1.0).abs() < 0.03
}

/// The harmonic an overtone at `ratio` is pulled towards.
pub fn harmonic(ratio: f64) -> f64 {
    ratio.round().max(1.0)
}

/// How long a strike of `velocity` (0 to 1) takes to be pulled at full
/// strength, in seconds.
pub fn settle_for(settle_s: f64, hold: f64, velocity: f64) -> f64 {
    settle_s * (1.0 + HOLD_MOST * hold * velocity * velocity)
}

/// How hard the pull is `t` seconds after the strike, as a share of
/// the note: an overtone this far off its harmonic or nearer is held.
pub fn pull_at(pull: f64, settle_s: f64, t: f64) -> f64 {
    match settle_s > 0.0 {
        true => pull * (t / settle_s).clamp(0.0, 1.0),
        false => pull,
    }
}

/// Where an overtone `off` (its harmonic less where it would be) is
/// heard on average under a pull of `pull`, as how far it still is
/// from its harmonic: Adler's beat, sqrt(off^2 - pull^2), signed the
/// way it started and nothing once it is caught.
pub fn heard_off(off: f64, pull: f64) -> f64 {
    let left = off * off - pull * pull;
    match left > 0.0 {
        true => -off.signum() * left.sqrt(),
        false => 0.0,
    }
}

/// When an overtone `off` its harmonic is caught, in seconds from the
/// strike, or None if the pull never reaches it.
pub fn caught_at(off: f64, pull: f64, settle_s: f64) -> Option<f64> {
    (off.abs() <= pull).then(|| match pull > 0.0 {
        true => settle_s * off.abs() / pull,
        false => 0.0,
    })
}
