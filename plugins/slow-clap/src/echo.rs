//! The claps, played: what came in, kept, and read again at every
//! clap of the crowd. Each clap is a plain copy at a fixed distance
//! back, so nothing is bent in pitch; when a setting moves, the old
//! pattern is faded out as the new one is faded in.

use crate::crowd::{MOST_ROUNDS, MOST_VOICES, Rule, crowd, places};
use kit::level::db_to_gain;
use kit_dsp::Smooth;
use std::f64::consts::{FRAC_PI_4, SQRT_2, TAU};

/// How many samples are worked at a time.
pub const PIECE: usize = 32;
/// The furthest back a clap can be, in seconds: the slowest beat, the
/// most rounds and the latest straggler, with room.
pub const LONGEST_S: f64 = 28.0;
// How long one pattern takes to give way to the next, and how fast
// Tone is followed, in ms.
const FADE_MS: f32 = 30.0;
const EASE_MS: f32 = 20.0;
// Claps nearer than this add up as one sound does, and further apart
// as separate ones do. In truth it depends on the pitch: a bass note's
// add from further apart and a hiss's hardly at all, so this stands
// between them: in step, a hiss ends up to 5 dB down on where it
// began and a low note up to 5 dB up.
const TOGETHER_MS: f64 = 0.3;
// Tone at its top is no filter at all.
const OPEN_HZ: f32 = 19_990.0;

/// What a block's settings ask for.
#[derive(Clone, Copy, PartialEq)]
pub struct Asked {
    pub rule: Rule,
    pub beat_ms: f64,
    pub first_db: f32,
    pub fall_db: f32,
    pub width: f64,
    pub gather: f64,
    /// Not part of the pattern: it is eased instead.
    pub tone_hz: f32,
}

#[derive(Clone, Copy, Default)]
struct Clap {
    back: usize,
    gains: [f32; 2],
}

#[derive(Clone, Copy)]
struct Pattern {
    voices: usize,
    rounds: usize,
    claps: [[Clap; MOST_VOICES]; MOST_ROUNDS],
}

const NONE: Pattern = Pattern {
    voices: 0,
    rounds: 0,
    claps: [[Clap {
        back: 0,
        gains: [0.0; 2],
    }; MOST_VOICES]; MOST_ROUNDS],
};

/// How loud each of a round's voices is, so that the round is as loud
/// scattered as it is in step: apart, their powers add; together,
/// their heights do.
pub fn share(off: &[f64], beat_ms: f64) -> f64 {
    let n = off.len() as f64;
    let together: f64 = off
        .iter()
        .flat_map(|a| off.iter().map(move |b| (a - b).abs()))
        .map(|apart| (-apart * beat_ms / TOGETHER_MS).exp())
        .sum();
    // Each voice counts itself, so this is n apart and n squared
    // together.
    1.0 / together.max(n).sqrt()
}

fn pattern(asked: &Asked, rate: f32) -> Pattern {
    let crowd = crowd(&asked.rule);
    let voices = asked.rule.voices.clamp(1, MOST_VOICES);
    let stands = places(voices);
    let mut out = Pattern {
        voices,
        rounds: asked.rule.rounds.clamp(1, MOST_ROUNDS),
        ..NONE
    };
    for round in 0..out.rounds {
        let off = &crowd.off[round][..voices];
        let level = db_to_gain(asked.first_db + round as f32 * asked.fall_db) as f64
            * share(off, asked.beat_ms);
        let wide = asked.width * (1.0 - asked.gather * crowd.step[round]);
        for (voice, off) in off.iter().enumerate() {
            let secs = ((round + 1) as f64 + off) * asked.beat_ms * 0.001;
            let lean = (stands[voice] * wide + 1.0) * FRAC_PI_4;
            out.claps[round][voice] = Clap {
                back: (secs.clamp(0.001, LONGEST_S) * rate as f64).round() as usize,
                gains: [
                    (level * SQRT_2 * lean.cos()) as f32,
                    (level * SQRT_2 * lean.sin()) as f32,
                ],
            };
        }
    }
    out
}

pub struct Echo {
    rate: f32,
    kept: [Vec<f32>; 2],
    at: usize,
    // How much has been kept since it was last told to forget: what
    // lies further back than this is another time's and not played.
    heard: usize,
    asked: Option<Asked>,
    now: Box<Pattern>,
    was: Box<Pattern>,
    // How far `now` has taken over from `was`, 0 to 1.
    taken: f32,
    tone: Smooth,
    dulled: [[f64; 2]; MOST_ROUNDS],
}

// What one sample of Tone's filter takes of the new.
fn open(hz: f32, rate: f32) -> f32 {
    match hz >= OPEN_HZ {
        true => 1.0,
        false => (1.0 - (-TAU * hz as f64 / rate as f64).exp()) as f32,
    }
}

impl Echo {
    pub fn new(rate: f32) -> Self {
        let long = (LONGEST_S * rate as f64).ceil() as usize + 2 * PIECE;
        Self {
            rate,
            kept: [vec![0.0; long], vec![0.0; long]],
            at: 0,
            heard: 0,
            asked: None,
            now: Box::new(NONE),
            was: Box::new(NONE),
            taken: 1.0,
            tone: Smooth::new(1.0, EASE_MS, rate),
            dulled: [[0.0; 2]; MOST_ROUNDS],
        }
    }

    /// Forgets what was played, without touching what is kept.
    pub fn reset(&mut self) {
        self.heard = 0;
        self.asked = None;
        self.taken = 1.0;
        self.dulled = [[0.0; 2]; MOST_ROUNDS];
    }

    /// Once a block: what is asked for now. A pattern already giving
    /// way finishes before the next begins.
    pub fn ask(&mut self, asked: &Asked) {
        let wants = Asked {
            tone_hz: 0.0,
            ..*asked
        };
        if self.asked == Some(wants) || self.taken < 1.0 {
            return;
        }
        let first = self.asked.is_none();
        std::mem::swap(&mut self.now, &mut self.was);
        *self.now = pattern(&wants, self.rate);
        self.taken = if first { 1.0 } else { 0.0 };
        if first {
            self.tone.snap(open(asked.tone_hz, self.rate));
        }
        self.asked = Some(wants);
    }

    /// The claps that fall in the next `n` samples, no more than
    /// `PIECE`, given what comes in over them.
    pub fn next(&mut self, ins: &[[f32; PIECE]; 2], n: usize, tone_hz: f32) -> [[f32; PIECE]; 2] {
        let long = self.kept[0].len();
        for (kept, x) in self.kept.iter_mut().zip(ins) {
            let first = n.min(long - self.at);
            kept[self.at..self.at + first].copy_from_slice(&x[..first]);
            kept[..n - first].copy_from_slice(&x[first..n]);
        }
        self.heard = (self.heard + n).min(long);

        let mut rounds = [[[0.0f32; PIECE]; 2]; MOST_ROUNDS];
        let mut comes = [1.0f32; PIECE];
        let fading = self.taken < 1.0;
        if fading {
            let by = 1.0 / (FADE_MS * 0.001 * self.rate).max(1.0);
            for c in &mut comes[..n] {
                self.taken = (self.taken + by).min(1.0);
                *c = self.taken;
            }
            let goes = comes.map(|c| 1.0 - c);
            self.gather(&self.was, &goes, n, &mut rounds);
        }
        self.gather(&self.now, &comes, n, &mut rounds);
        self.at = (self.at + n) % long;

        // Each round is dulled once more than the one before: the last
        // goes through its own filter and every earlier one's.
        let to = open(tone_hz, self.rate);
        let mut out = [[0.0f32; PIECE]; 2];
        for i in 0..n {
            let open = self.tone.next(to) as f64;
            let mut sum = [0.0f64; 2];
            for (round, dulled) in rounds.iter().zip(&mut self.dulled).rev() {
                for ((sum, dulled), x) in sum.iter_mut().zip(dulled).zip(round) {
                    *dulled += open * (x[i] as f64 + *sum - *dulled);
                    *sum = *dulled;
                }
            }
            out[0][i] = sum[0] as f32;
            out[1][i] = sum[1] as f32;
        }
        out
    }

    fn gather(
        &self,
        pattern: &Pattern,
        gain: &[f32; PIECE],
        n: usize,
        rounds: &mut [[[f32; PIECE]; 2]; MOST_ROUNDS],
    ) {
        let long = self.kept[0].len();
        for (claps, out) in pattern.claps[..pattern.rounds].iter().zip(rounds) {
            for clap in &claps[..pattern.voices] {
                // Sample `i` of this piece was kept `n - i` before the
                // end of what has been heard.
                let skip = (clap.back + n).saturating_sub(self.heard).min(n);
                let from = (self.at + long - clap.back) % long;
                for ((kept, out), g) in self.kept.iter().zip(out.iter_mut()).zip(clap.gains) {
                    if from + n <= long {
                        let heard = &kept[from..from + n];
                        for i in skip..n {
                            out[i] += heard[i] * gain[i] * g;
                        }
                    } else {
                        for i in skip..n {
                            out[i] += kept[(from + i) % long] * gain[i] * g;
                        }
                    }
                }
            }
        }
    }
}
