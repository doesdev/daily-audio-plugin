//! The crowd: how many voices that start out of step fall into it.
//! Each voice claps once a beat, at a pace a little its own. Between
//! one clap and the next it moves towards the others by how far out
//! of step with them it is (Kuramoto's rule for things that beat and
//! hear each other, taken a beat at a time). Pulled hard enough for
//! how unlike their paces are, they end in step; not hard enough,
//! they never do. Nothing here knows about sound: it says when each
//! clap falls, and `echo.rs` plays them.

use std::f64::consts::TAU;

/// The most voices there can be, and the most times each can clap.
pub const MOST_VOICES: usize = 12;
pub const MOST_ROUNDS: usize = 12;

/// What the crowd is asked to do. Shares are 0 to 1.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Rule {
    pub voices: usize,
    pub rounds: usize,
    /// How much of a beat the first claps are scattered over.
    pub scatter: f64,
    /// How far each moves towards the rest each beat; under nought,
    /// away from them.
    pub pull: f64,
    /// How far apart the voices' own paces are, as a share of a beat.
    pub pace: f64,
    /// How much of the pull is towards the beat and not each other.
    pub lead: f64,
    /// How many camps they fall into, evenly round the beat.
    pub camps: usize,
}

/// When every clap falls.
#[derive(Clone, Copy)]
pub struct Crowd {
    /// `off[round][voice]`: how late after its beat, in beats.
    pub off: [[f64; MOST_VOICES]; MOST_ROUNDS],
    /// How far in step each round is, 0 to 1.
    pub step: [f64; MOST_ROUNDS],
}

// Numbers that look scattered but never bunch, the same every time:
// multiples of `by` with the whole part dropped, 0 to 1.
fn spread(voice: usize, by: f64) -> f64 {
    ((voice + 1) as f64 * by).fract()
}

// One of those a voice, -1 to 1, moved so that they even out to
// nothing: the crowd as a whole leans neither way.
fn evened(voices: usize, by: f64) -> [f64; MOST_VOICES] {
    let mean = (0..voices).map(|v| spread(v, by)).sum::<f64>() / voices as f64;
    std::array::from_fn(|v| match v < voices {
        true => 2.0 * (spread(v, by) - mean),
        false => 0.0,
    })
}

// Where each starts, how its pace differs and where it stands are
// three different scatters, so that the early ones are not also the
// quick ones or all on one side.
const STARTS: f64 = 0.618_033_988_7;
const PACES: f64 = 0.754_877_666_2;
const PLACES: f64 = 0.569_840_290_9;

/// Where each voice stands from left to right, -1 to 1.
pub fn places(voices: usize) -> [f64; MOST_VOICES] {
    evened(voices, PLACES).map(|x| x.clamp(-1.0, 1.0))
}

/// Works the whole thing out, from the first clap to the last.
pub fn crowd(rule: &Rule) -> Crowd {
    let voices = rule.voices.clamp(1, MOST_VOICES);
    let turn = TAU * rule.camps.max(1) as f64;
    let mut at = evened(voices, STARTS).map(|x| 0.5 * rule.scatter * x);
    let own = evened(voices, PACES).map(|x| rule.pace * x);
    let mut out = Crowd {
        off: [[0.0; MOST_VOICES]; MOST_ROUNDS],
        step: [0.0; MOST_ROUNDS],
    };
    for round in 0..MOST_ROUNDS {
        // The middle of the crowd, as a point in a circle that goes
        // round once a camp: its distance out is how agreed they are.
        let (mut s, mut c) = (0.0, 0.0);
        for x in &at[..voices] {
            let (sin, cos) = (turn * x).sin_cos();
            s += sin / voices as f64;
            c += cos / voices as f64;
        }
        out.off[round] = at;
        out.step[round] = s.hypot(c);
        for (x, own) in at[..voices].iter_mut().zip(&own) {
            let (sin, cos) = (turn * *x).sin_cos();
            let to_them = s * cos - c * sin;
            let to_you = -sin;
            let drawn = (1.0 - rule.lead) * to_them + rule.lead * to_you;
            *x += own + rule.pull * drawn / turn;
        }
    }
    out
}
