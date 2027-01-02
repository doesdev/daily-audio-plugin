//! The claps, played: each clap of the crowd is a tap of the kit's
//! echo (`kit_dsp::TapEcho`), a plain copy at a fixed distance back,
//! so nothing is bent in pitch; when a setting moves, the old pattern
//! is faded out as the new one is faded in.

use crate::crowd::{MOST_ROUNDS, MOST_VOICES, Rule, crowd, places};
use kit::level::db_to_gain;
use kit_dsp::{EchoTap, TAP_PIECE, TapEcho, Taps, tap_share};
use std::f64::consts::{FRAC_PI_4, SQRT_2};

/// How many samples are worked at a time.
pub const PIECE: usize = TAP_PIECE;
/// The furthest back a clap can be, in seconds: the slowest beat, the
/// most rounds and the latest straggler, with room.
pub const LONGEST_S: f64 = 28.0;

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

/// How loud each of a round's voices is, so that the round is as loud
/// scattered as it is in step: apart, their powers add; together,
/// their heights do.
pub fn share(off: &[f64], beat_ms: f64) -> f64 {
    tap_share(off, beat_ms)
}

fn pattern(asked: &Asked, rate: f32) -> Taps {
    const _: () = assert!(MOST_VOICES <= kit_dsp::MOST_TAP_VOICES);
    const _: () = assert!(MOST_ROUNDS <= kit_dsp::MOST_TAP_ROUNDS);
    let crowd = crowd(&asked.rule);
    let voices = asked.rule.voices.clamp(1, MOST_VOICES);
    let stands = places(voices);
    let mut out = Taps {
        voices,
        rounds: asked.rule.rounds.clamp(1, MOST_ROUNDS),
        ..Taps::NONE
    };
    for round in 0..out.rounds {
        let off = &crowd.off[round][..voices];
        let level = db_to_gain(asked.first_db + round as f32 * asked.fall_db) as f64
            * share(off, asked.beat_ms);
        let wide = asked.width * (1.0 - asked.gather * crowd.step[round]);
        for (voice, off) in off.iter().enumerate() {
            let secs = ((round + 1) as f64 + off) * asked.beat_ms * 0.001;
            let lean = (stands[voice] * wide + 1.0) * FRAC_PI_4;
            out.taps[round][voice] = EchoTap {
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
    taps: TapEcho,
    asked: Option<Asked>,
}

impl Echo {
    pub fn new(rate: f32) -> Self {
        Self {
            rate,
            taps: TapEcho::new(rate, LONGEST_S),
            asked: None,
        }
    }

    /// Forgets what was played, without touching what is kept.
    pub fn reset(&mut self) {
        self.taps.reset();
        self.asked = None;
    }

    /// Once a block: what is asked for now. A pattern already giving
    /// way finishes before the next begins.
    pub fn ask(&mut self, asked: &Asked) {
        let wants = Asked {
            tone_hz: 0.0,
            ..*asked
        };
        if self.asked == Some(wants) || self.taps.changing() {
            return;
        }
        self.taps.put(&pattern(&wants, self.rate), asked.tone_hz);
        self.asked = Some(wants);
    }

    /// The claps that fall in the next `n` samples, no more than
    /// `PIECE`, given what comes in over them.
    pub fn next(&mut self, ins: &[[f32; PIECE]; 2], n: usize, tone_hz: f32) -> [[f32; PIECE]; 2] {
        self.taps.next(ins, n, tone_hz)
    }
}
