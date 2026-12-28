//! A sound someone brought in, bolted to every key's core: the core's
//! jump as its key is switched on strikes it, and it rings at the key.
//!
//! The hum itself does not drive it. That was tried and measured: a hum
//! rings only the overtone it happens to stand on, so whatever the sound
//! was it came out as a plain tone at the key.

use kit_dsp::{Body, Mode, RINGS, Ringing};

/// How hard a full core's jump strikes a sound, against the stretch.
const STRUCK: f64 = 0.8;
/// How much of what rings of a sound shakes the plates: little, since it
/// has harmonics where the plates ring, which a hum has not. The iron
/// shakes them as it always did.
pub const SHAKES: f64 = 0.2;
/// How loud the hum is heard beside a sound, against with none: under
/// it, so that what is struck is heard first and the hum is what is left.
pub const HUM: f64 = 0.3;

/// One overtone over the key: its pitch over the key's, how loud, and
/// how many seconds it took to fall 60 dB.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
struct Tone {
    ratio: f32,
    gain: f32,
    seconds: f32,
}

/// What a key strikes of a sound.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Own {
    tones: [Tone; RINGS],
}

impl Own {
    pub fn of(body: &Body) -> Self {
        let tone = |m: &Mode| Tone {
            ratio: m.ratio as f32,
            gain: m.gain as f32,
            seconds: (m.ring * body.ring_s) as f32,
        };
        let mut tones = [Tone::default(); RINGS];
        for (into, mode) in tones.iter_mut().zip(&body.modes) {
            *into = tone(mode);
        }
        Self { tones }
    }

    /// `ringing` tuned to it on a key at `hz`, each overtone ringing
    /// `ring` times as long as it did and `most` seconds at most.
    pub fn tune(&self, ringing: &mut Ringing, hz: f64, highest: f32, ring: f32, most: f32) {
        let tones = self.tones.iter();
        ringing.tune(
            tones.map(|t| (hz as f32 * t.ratio, t.gain, (t.seconds * ring).min(most))),
            highest,
        );
    }
}

/// How hard a key strikes a sound, whose core is magnetised by
/// `magnetised` the moment it is switched on: the further off centre it
/// starts, either way, the further it jumps.
pub fn blow(magnetised: f64) -> f32 {
    (STRUCK * magnetised.abs()) as f32
}
