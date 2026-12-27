//! The sounds the kit brings itself, so that an instrument has
//! something to be made of before anyone has a file to hand, and its
//! own presets can name one. Each is worked out here and not recorded:
//! they are ours to give away, and weigh nothing in the plugin.

use crate::{RATE, Sound};
use std::f64::consts::{PI, TAU};
use std::sync::Mutex;

/// One of the kit's own.
pub struct Starter {
    /// What a preset and a page call it by. Never changed once it has
    /// shipped.
    pub key: &'static str,
    pub name: &'static str,
    make: fn() -> Vec<f64>,
}

// Each once it has been asked for: taking one apart can take a second,
// and a project may have many instruments on the same one.
static READY: Mutex<Vec<(&str, Sound)>> = Mutex::new(Vec::new());

impl Starter {
    pub fn sound(&self) -> Sound {
        let ready = || {
            READY
                .lock()
                .unwrap_or_else(|poisoned| poisoned.into_inner())
        };
        if let Some((_, sound)) = ready().iter().find(|(key, _)| *key == self.key) {
            return sound.clone();
        }
        let samples = (self.make)();
        let sound = Sound::new(self.name, &samples).expect("one of the kit's own has a body");
        ready().push((self.key, sound.clone()));
        sound
    }
}

pub const STARTERS: [Starter; 6] = [
    Starter {
        key: "glass",
        name: "Glass",
        make: glass,
    },
    Starter {
        key: "gong",
        name: "Gong",
        make: gong,
    },
    Starter {
        key: "wood",
        name: "Wood",
        make: wood,
    },
    Starter {
        key: "string",
        name: "String",
        make: string,
    },
    Starter {
        key: "voice",
        name: "Voice",
        make: voice,
    },
    Starter {
        key: "snare",
        name: "Snare",
        make: snare,
    },
];

/// The one that goes by `key`.
pub fn starter(key: &str) -> Option<&'static Starter> {
    STARTERS.iter().find(|one| one.key == key)
}

struct Noise(u32);

impl Noise {
    fn next(&mut self) -> f64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 17;
        self.0 ^= self.0 << 5;
        f64::from(self.0) / f64::from(u32::MAX) * 2.0 - 1.0
    }
}

fn over(seconds: f64, mut f: impl FnMut(f64) -> f64) -> Vec<f64> {
    let long = (seconds * RATE) as usize;
    (0..long).map(|i| f(i as f64 / RATE)).collect()
}

// Modes struck together, each (Hz, how loud, seconds to fall 60 dB).
fn rung(t: f64, modes: &[(f64, f64, f64)]) -> f64 {
    let one =
        |(hz, gain, ring): &(f64, f64, f64)| gain * (-6.9 * t / ring).exp() * (TAU * hz * t).sin();
    modes.iter().map(one).sum()
}

// A wine glass, tapped: pairs a hair apart, which beat.
fn glass() -> Vec<f64> {
    let mut hiss = Noise(7);
    over(1.5, |t| {
        let hit = hiss.next() * (-t / 0.0015).exp() * 0.5;
        let modes = [
            (812.0, 1.0, 1.8),
            (815.5, 0.6, 1.7),
            (1893.0, 0.6, 1.1),
            (3365.0, 0.4, 0.7),
            (5190.0, 0.25, 0.4),
            (7311.0, 0.15, 0.25),
        ];
        hit + rung(t, &modes)
    })
}

// A small gong: many modes on no harmonic series, the higher ones
// coming up after the strike as the low ones feed them.
fn gong() -> Vec<f64> {
    let modes = [
        (147.0, 0.8, 5.0, 0.0),
        (219.5, 1.0, 4.2, 0.0),
        (223.0, 0.5, 4.0, 0.0),
        (318.0, 0.7, 3.4, 0.01),
        (441.0, 0.6, 2.8, 0.02),
        (577.0, 0.55, 2.4, 0.03),
        (729.0, 0.45, 2.0, 0.05),
        (953.0, 0.4, 1.6, 0.06),
        (1217.0, 0.35, 1.3, 0.07),
        (1586.0, 0.25, 1.0, 0.08),
        (2043.0, 0.18, 0.8, 0.09),
        (2711.0, 0.12, 0.6, 0.1),
    ];
    over(1.5, |t| {
        let one = |(hz, gain, ring, late): &(f64, f64, f64, f64)| {
            let comes = match *late > 0.0 {
                true => 1.0 - (-t / late).exp(),
                false => 1.0,
            };
            comes * gain * (-6.9 * t / ring).exp() * (TAU * hz * t).sin()
        };
        modes.iter().map(one).sum()
    })
}

fn wood() -> Vec<f64> {
    let mut hiss = Noise(13);
    over(0.3, |t| {
        let hit = hiss.next() * (-t / 0.0008).exp() * 0.6;
        let modes = [(940.0, 1.0, 0.09), (2430.0, 0.7, 0.05), (4120.0, 0.3, 0.03)];
        hit + rung(t, &modes)
    })
}

// A plucked string: a burst going round a line that loses its top on
// every turn.
fn string() -> Vec<f64> {
    let mut burst = Noise(29);
    let round = (RATE / 196.0) as usize;
    let mut line: Vec<f64> = (0..round).map(|_| burst.next()).collect();
    let mut at = 0;
    over(1.5, |_| {
        let (now, next) = (line[at], line[(at + 1) % round]);
        line[at] = 0.998 * (0.6 * now + 0.4 * next);
        at = (at + 1) % round;
        now
    })
}

// A buzz through three resonances, saying ah and then ee.
fn voice() -> Vec<f64> {
    let (mut turn, mut z) = (0.0, [(0.0, 0.0); 3]);
    over(1.0, |t| {
        turn += 140.0 / RATE;
        let mut click = 0.0;
        if turn >= 1.0 {
            turn -= 1.0;
            click = 1.0;
        }
        let far = (t * 1.2).min(1.0);
        let between = |a: f64, b: f64| a + (b - a) * far;
        let mouths = [
            (between(730.0, 270.0), 90.0, 1.0),
            (between(1090.0, 2290.0), 110.0, 0.6),
            (between(2440.0, 3010.0), 170.0, 0.4),
        ];
        let mut said = 0.0;
        for (z, (hz, wide, gain)) in z.iter_mut().zip(mouths) {
            let keep = (-PI * wide / RATE).exp();
            let (s, c) = (TAU * hz / RATE).sin_cos();
            let x = z.0 + click;
            *z = (keep * (x * c - z.1 * s), keep * (x * s + z.1 * c));
            said += gain * z.1;
        }
        said * (t / 0.02).min(1.0) * ((1.0 - t) / 0.1).clamp(0.0, 1.0)
    })
}

fn snare() -> Vec<f64> {
    let mut hiss = Noise(11);
    over(0.4, |t| {
        let wires = hiss.next() * (-t / 0.05).exp();
        wires * 0.7 + rung(t, &[(186.0, 1.0, 0.18), (331.0, 0.6, 0.12)])
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_of_the_kits_own_has_a_body_and_a_name_of_its_own() {
        for (i, one) in STARTERS.iter().enumerate() {
            let sound = one.sound();
            assert_eq!(sound.name, one.name);
            assert!(sound.body.modes.len() >= 3, "{}", one.key);
            assert!(!STARTERS[..i].iter().any(|b| b.key == one.key));
        }
        let hears_note = |key| starter(key).unwrap().sound().body;
        assert!((hears_note("glass").root_hz - 812.0).abs() < 1.0);
        let string = hears_note("string");
        assert!(string.pitched && (string.root_hz - 196.0).abs() < 2.0);
        assert!(starter("nothing").is_none());
    }
}
