//! A sound someone brought in, struck in place of a body. The key's
//! coil fills the core as it does for any body, and is heard as loud as
//! the note itself was in the sound. The other overtones, up to
//! `RIDERS` of them, ride on it: each is a coil too quiet and too high
//! to fill the core by itself, which is a plain ring whose pitch goes
//! where the core takes it. Worked as that and not as a coil, all of
//! them cost less than one coil does.

use kit_dsp::{BODY_MODES, Mode};
use std::f32::consts::TAU;

/// The most overtones that ride on a key.
pub const RIDERS: usize = BODY_MODES;

// How near the key an overtone is to be the note itself: half a
// semitone.
const NOTE: f64 = 0.03;
// A ring's fall of 60 dB, as a power of e.
const SIXTY_DB: f32 = 6.907_755;
// The mallet that leaves a sound's balance as it was, in seconds:
// Mallet's default. A sound has the strike it was made with in it
// already, so a harder one than this brightens it and a softer one
// darkens it.
const ITS_OWN_MALLET: f32 = 1.2e-3;
// Where a rider bent past the highest that is wound fades out, over
// that: from a little above it to just short of half the host's rate,
// whatever rate the coils run at, so that it is heard the same at any
// and none of it folds.
const FADES: f32 = 1.05;
const GONE: f32 = 1.18;
// Under this, squared, a rider is under hearing, and under the next it
// is nothing at all.
const SPENT: f32 = 1e-12;
const NOTHING: f32 = 1e-30;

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
}

// How much of `hz` a mallet that stays on for `width` seconds leaves:
// a gentler fall than a coil is given, by half, and with no gaps in it.
fn leaves(hz: f32, width: f32) -> f32 {
    1.0 / 1.0f32.hypot(2.0 * hz * width)
}

/// The riders of one voice, ringing. Kept a row a quantity, so that a
/// processor runs several abreast.
#[derive(Clone, Copy)]
pub struct Riding {
    re: [f32; RIDERS],
    im: [f32; RIDERS],
    // What a sample turns each by, less one along the real, so that a
    // long ring is as true at sixteen times the rate as at one.
    along: [f32; RIDERS],
    across: [f32; RIDERS],
    // How much of each is let through near the top.
    through: [f32; RIDERS],
    hz: [f32; RIDERS],
    gain: [f32; RIDERS],
    // How fast each falls, in powers of e a second.
    falls: [f32; RIDERS],
    // That in one sample, less one, and the rate it was worked out at.
    fell: [f32; RIDERS],
    fell_at: f32,
    highest: f32,
    // The pitch they were last turned to, over their own.
    bent: f32,
    // Whether any is still to be heard.
    live: bool,
}

impl Riding {
    pub const NONE: Self = Self {
        re: [0.0; RIDERS],
        im: [0.0; RIDERS],
        along: [0.0; RIDERS],
        across: [0.0; RIDERS],
        through: [0.0; RIDERS],
        hz: [0.0; RIDERS],
        gain: [0.0; RIDERS],
        falls: [0.0; RIDERS],
        fell: [0.0; RIDERS],
        fell_at: 0.0,
        highest: f32::MAX,
        bent: 1.0,
        live: false,
    };

    pub fn reset(&mut self) {
        self.re = [0.0; RIDERS];
        self.im = [0.0; RIDERS];
        self.live = false;
    }

    /// Tuned to a key at `hz`, each ringing for its share of what
    /// `ring` gives it, in seconds. None is wound over `highest`.
    pub fn wind(&mut self, own: &Own, hz: f32, highest: f32, ring: impl Fn(f32) -> f32) {
        self.highest = highest;
        self.fell_at = 0.0;
        for (k, r) in own.riders.iter().enumerate() {
            let at = hz * r.ratio;
            let wound = r.gain > 0.0 && at < highest;
            self.hz[k] = if wound { at } else { 0.0 };
            self.gain[k] = if wound { r.gain } else { 0.0 };
            self.falls[k] = SIXTY_DB / ring(r.ring);
        }
    }

    /// Struck as hard as a coil that swings to `tall`, on a key at
    /// `key` Hz, by a mallet that stays on for `width` seconds. Each
    /// sets off from nought, so that nothing clicks, and every other one
    /// the other way, so that those of a string do not all rise as one.
    pub fn strike(&mut self, tall: f32, key: f32, width: f32) {
        let against = |hz: f32| leaves(hz, width) / leaves(hz, ITS_OWN_MALLET);
        for k in 0..RIDERS {
            let level = tall * self.gain[k] * against(self.hz[k]) / against(key);
            self.im[k] -= if k % 2 == 0 { level } else { -level };
            self.live |= level > 0.0;
        }
    }

    pub fn is_live(&self) -> bool {
        self.live
    }

    /// Where they were last bent to, at a new rate or on a new winding.
    pub fn turn_again(&mut self, rate: f32) {
        self.turn(self.bent, rate);
    }

    /// Bent to `bent` times their own pitches.
    pub fn turn(&mut self, bent: f32, rate: f32) {
        self.bent = bent;
        if self.fell_at != rate {
            self.fell_at = rate;
            self.fell = self.falls.map(|f| (-f / rate).exp_m1());
        }
        for k in 0..RIDERS {
            // The cosine less one is worked out small, from half the
            // turn, and not as what is left of one.
            let (half, along) = (0.5 * TAU * self.hz[k] * bent / rate).sin_cos();
            let (less, across) = (-2.0 * half * half, 2.0 * half * along);
            self.along[k] = less + self.fell[k] * (1.0 + less);
            self.across[k] = across + self.fell[k] * across;
            self.through[k] =
                ((GONE - self.hz[k] * bent / self.highest) / (GONE - FADES)).clamp(0.0, 1.0);
        }
    }

    /// Lets go of those that have rung down under hearing, and of all
    /// of them once every one has; with `whole`, only of what is
    /// nothing at all.
    pub fn settle(&mut self, whole: bool) {
        let mut most = 0.0f32;
        for (re, im) in self.re.iter_mut().zip(&mut self.im) {
            let power = *re * *re + *im * *im;
            if power < NOTHING {
                (*re, *im) = (0.0, 0.0);
            }
            most = most.max(power);
        }
        if most < NOTHING || (!whole && most < SPENT) {
            self.reset();
        }
    }

    /// One sample.
    #[inline]
    pub fn next(&mut self) -> f32 {
        let mut out = [0.0f32; RIDERS];
        for k in 0..RIDERS {
            let (re, im) = (self.re[k], self.im[k]);
            self.re[k] = re + (re * self.along[k] - im * self.across[k]);
            self.im[k] = im + (re * self.across[k] + im * self.along[k]);
            out[k] = self.re[k] * self.through[k];
        }
        // Added in fours, which a processor does at once.
        let mut four = [0.0f32; 4];
        for run in out.as_chunks::<4>().0 {
            for (sum, x) in four.iter_mut().zip(run) {
                *sum += x;
            }
        }
        four[0] + four[1] + (four[2] + four[3])
    }
}
