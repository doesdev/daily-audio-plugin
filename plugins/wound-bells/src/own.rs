//! A sound someone brought in, struck in place of a body. The key's
//! coil fills the core as it does for any body, and is heard as loud as
//! the note itself was in the sound. The other overtones, up to
//! `RIDERS` of them, ride on it: each is a coil too quiet and too high
//! to fill the core by itself, which is a plain ring whose pitch goes
//! where the core takes it. Worked as that and not as a coil, all of
//! them cost less than one coil does.

use kit_dsp::{BODY_MODES, Mode, Ringing};

/// The most overtones that ride on a key.
pub const RIDERS: usize = BODY_MODES;

// How near the key an overtone is to be the note itself: half a
// semitone.
const NOTE: f64 = 0.03;
// The mallet that leaves a sound's balance as it was, in seconds:
// Mallet's default. A sound has the strike it was made with in it
// already, so a harder one than this brightens it and a softer one
// darkens it.
const ITS_OWN_MALLET: f32 = 1.2e-3;

/// One overtone over the key: its pitch over the key's, how loud, and
/// how long it rang over how long what is heard most of the sound did.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Rider {
    pub ratio: f32,
    pub gain: f32,
    pub ring: f32,
}

impl Rider {
    /// The note of a body, which is as loud and as long as it is.
    pub const BODY: Self = Self {
        ratio: 1.0,
        gain: 1.0,
        ring: 1.0,
    };
}

/// What is struck of a sound.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Own {
    /// The note itself: heard at its gain, which is nought where the
    /// sound has none, and always there to fill the core.
    pub note: Rider,
    pub riders: [Rider; RIDERS],
}

impl Own {
    /// Of `modes`, in the order they are heard most of. The first of
    /// them that is on the key is the note; a twin of it rides, and
    /// beats against it as it did in the sound.
    pub fn of(modes: &[Mode]) -> Self {
        let rider = |m: &Mode| Rider {
            ratio: m.ratio as f32,
            gain: m.gain as f32,
            ring: m.ring as f32,
        };
        let note = modes.iter().position(|m| (m.ratio - 1.0).abs() < NOTE);
        let none = Rider {
            gain: 0.0,
            ..Rider::BODY
        };
        let mut riders = [Rider::default(); RIDERS];
        let rest = modes.iter().enumerate().filter(|(k, _)| Some(*k) != note);
        for (into, (_, m)) in riders.iter_mut().zip(rest) {
            *into = rider(m);
        }
        Self {
            note: note.map_or(none, |k| rider(&modes[k])),
            riders,
        }
    }

    /// `riding` tuned to them on a key at `hz`, each ringing for its
    /// share of what `ring` gives it, in seconds.
    pub fn wind(&self, riding: &mut Ringing, hz: f32, highest: f32, ring: impl Fn(f32) -> f32) {
        let riders = self.riders.iter();
        riding.tune(
            riders.map(|r| (hz * r.ratio, r.gain, ring(r.ring))),
            highest,
        );
    }
}

// How much of `hz` a mallet that stays on for `width` seconds leaves:
// a gentler fall than a coil is given, by half, and with no gaps in it.
fn leaves(hz: f32, width: f32) -> f32 {
    1.0 / 1.0f32.hypot(2.0 * hz * width)
}

/// `riding` struck as hard as a coil that swings to `tall`, on a key at
/// `key` Hz, by a mallet that stays on for `width` seconds.
pub fn strike(riding: &mut Ringing, tall: f32, key: f32, width: f32) {
    let against = |hz: f32| leaves(hz, width) / leaves(hz, ITS_OWN_MALLET);
    riding.strike(|hz| tall * against(hz) / against(key));
}
