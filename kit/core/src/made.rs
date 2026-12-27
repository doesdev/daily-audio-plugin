//! A sidechain with no track behind it: a pulse at the song's tempo, or
//! the notes that are played to the plugin.
//!
//! Each is chosen where a sender is and is known as one is, by a number,
//! from a range no plugin's own number is ever in. So nothing is added
//! to what a plugin has set, a project keeps the choice as it keeps a
//! sender, and a release from before this finds nobody by that number
//! and hears silence. What is made is put where the host's sidechain
//! would be, and a plugin follows it, filters it and lets it be heard
//! as it does any other.
//!
//! It is one long fall through every pitch from 16 kHz to 40 Hz, eighty
//! times a second. That has as much in every octave as in any other, so
//! a filter on the sidechain finds something wherever it is put, and it
//! is as loud at one moment as at the next to about a decibel, so what follows it does not
//! ripple.

use crate::Event;
use crate::Transport;
use std::f32::consts::TAU;

// Every number from here for `ROOM` is one of these: above all that a
// plugin is ever given (`crate::link::fresh`), and still under what a
// page can hold exactly.
const FROM_HERE: u64 = 1 << 52;
const ROOM: u64 = 1 << 12;
/// The notes that are played to the plugin.
pub const NOTES: u64 = FROM_HERE + 1;
// Where the pulses begin: a row of `STEPS` for each of `LENGTHS`.
const PULSES: u64 = FROM_HERE + 16;

/// How far apart pulses are: what it is called, how many quarter notes,
/// or none for a bar, and how far into that it falls.
const STEPS: [(&str, Option<f64>, f64); 11] = [
    ("1 bar", None, 0.0),
    ("1/2", Some(2.0), 0.0),
    ("1/4D", Some(1.5), 0.0),
    ("1/4", Some(1.0), 0.0),
    ("1/4, off the beat", Some(1.0), 0.5),
    ("1/4T", Some(2.0 / 3.0), 0.0),
    ("1/8D", Some(0.75), 0.0),
    ("1/8", Some(0.5), 0.0),
    ("1/8T", Some(1.0 / 3.0), 0.0),
    ("1/16", Some(0.25), 0.0),
    ("1/16T", Some(1.0 / 6.0), 0.0),
];
/// How much of the way to the next one a pulse lasts.
const LENGTHS: [(&str, f64); 9] = [
    ("10%", 0.1),
    ("20%", 0.2),
    ("30%", 0.3),
    ("40%", 0.4),
    ("50%", 0.5),
    ("60%", 0.6),
    ("70%", 0.7),
    ("80%", 0.8),
    ("90%", 0.9),
];

// How loud a pulse is at its peak, 9 dB under full, as a loud drum is on
// its own track; and a note played as hard as can be, 6.
const PULSE: f32 = 0.355;
const NOTE: f32 = 0.5;
// How long it takes to come and to go, in seconds.
const RISE: f32 = 0.0005;
const FALL: f32 = 0.005;
// The fall through the pitches.
const TOP_HZ: f32 = 16_000.0;
const LOW_HZ: f32 = 40.0;
const TURN: f32 = 0.0125;

/// Whether `id` is one of these and not a plugin's.
pub fn is(id: u64) -> bool {
    (FROM_HERE..FROM_HERE + ROOM).contains(&id)
}

fn pulse(id: u64) -> Option<(usize, usize)> {
    let at = id.checked_sub(PULSES)? as usize;
    let (length, step) = (at / STEPS.len(), at % STEPS.len());
    (is(id) && length < LENGTHS.len()).then_some((step, length))
}

/// What one is called, or nothing for a number that is none of them.
pub fn called(id: u64) -> Option<String> {
    match (id, pulse(id)) {
        (NOTES, _) => Some("Notes played to it".to_string()),
        (_, Some((step, _))) => Some(format!("Pulse, {}", STEPS[step].0)),
        _ => None,
    }
}

/// Everything that can be chosen, as a page lays it out.
#[derive(Debug, Clone, PartialEq)]
pub struct Made {
    pub notes: u64,
    /// What the lengths of a pulse are called.
    pub lengths: Vec<&'static str>,
    /// How far apart each is, and its number at each of the lengths.
    pub pulses: Vec<(&'static str, Vec<u64>)>,
}

/// All of them.
pub fn all() -> Made {
    let row = STEPS.len() as u64;
    let numbers = |step: u64| (0..LENGTHS.len() as u64).map(move |l| PULSES + l * row + step);
    Made {
        notes: NOTES,
        lengths: LENGTHS.map(|(name, _)| name).to_vec(),
        pulses: (0..row)
            .zip(STEPS)
            .map(|(step, (name, ..))| (name, numbers(step).collect()))
            .collect(),
    }
}

/// Makes it, for one sidechain.
#[derive(Debug, Clone)]
pub(crate) struct Maker {
    rate: f32,
    // Which of the 128 keys are down, and how loud the last was.
    down: u128,
    struck: f32,
    // How loud it is now, and where it is in its fall.
    level: f32,
    hz: f32,
    turn: f32,
    // How far it falls in one sample, as a ratio.
    fall: f32,
}

impl Maker {
    pub fn new(rate: f32) -> Self {
        let rate = rate.max(1.0);
        Self {
            rate,
            down: 0,
            struck: 0.0,
            level: 0.0,
            hz: Self::top(rate),
            turn: 0.0,
            fall: (LOW_HZ / Self::top(rate)).powf(1.0 / (TURN * rate)),
        }
    }

    fn top(rate: f32) -> f32 {
        TOP_HZ.min(0.4 * rate)
    }

    /// Nothing is down and nothing sounds.
    pub fn rest(&mut self) {
        (self.down, self.level) = (0, 0.0);
    }

    // What a message says of the keys.
    fn hear(&mut self, data: [u8; 3]) {
        let key = 1u128 << (data[1] & 0x7f);
        match (data[0] & 0xf0, data[2]) {
            (0x90, hard) if hard > 0 => {
                self.down |= key;
                self.struck = NOTE * f32::from(hard.min(127)) / 127.0;
            }
            (0x80 | 0x90, _) => self.down &= !key,
            // All sound off, and all notes off.
            (0xb0, _) if matches!(data[1], 120 | 123) => self.down = 0,
            _ => {}
        }
    }

    /// Fills `into` with what `id` is over `n` samples that begin at
    /// `place`, `events` being what is played in them. False while there
    /// is nothing for it to go by: no song playing, or no tempo.
    pub fn fill(
        &mut self,
        id: u64,
        n: usize,
        place: &Transport,
        events: &[Event],
        into: &mut [Vec<f32>],
    ) -> bool {
        let beat = Beat::of(id, place, self.rate);
        let mut events = events.iter().peekable();
        for i in 0..n {
            while let Some(e) = events.next_if(|e| e.offset as usize <= i) {
                self.hear(e.data);
            }
            let want = match &beat {
                Some(beat) => PULSE * f32::from(u8::from(beat.is_on(i))),
                None if id == NOTES && self.down != 0 => self.struck,
                None => 0.0,
            };
            let x = self.next(want);
            into.iter_mut().for_each(|buf| buf[i] = x);
        }
        beat.is_some() || id == NOTES
    }

    #[inline]
    fn next(&mut self, want: f32) -> f32 {
        if self.level == 0.0 {
            if want == 0.0 {
                return 0.0;
            }
            // Every pulse is the same one.
            (self.hz, self.turn) = (Self::top(self.rate), 0.0);
        }
        let step = 1.0 / (self.rate * if want > self.level { RISE } else { FALL });
        self.level += (want - self.level).clamp(-step, step);
        self.turn = (self.turn + self.hz / self.rate).fract();
        self.hz *= self.fall;
        if self.hz < LOW_HZ {
            self.hz = Self::top(self.rate);
        }
        self.level * (TAU * self.turn).cos()
    }
}

// Where in its step a block begins, and how far a sample is, both in
// steps.
struct Beat {
    from: f64,
    by: f64,
    lasts: f64,
}

impl Beat {
    fn of(id: u64, place: &Transport, rate: f32) -> Option<Self> {
        let (step, length) = pulse(id)?;
        let tempo = place.tempo.filter(|t| t.is_finite() && *t > 0.0)?;
        let beats = place.beats.filter(|b| b.is_finite() && place.playing)?;
        let (_, long, into) = STEPS[step];
        // A bar begins where the host says it does.
        let (long, from) = match long {
            Some(long) => (long, 0.0),
            None => {
                let (top, under) = place.signature.filter(|(a, b)| *a > 0 && *b > 0)?;
                let long = f64::from(top) * 4.0 / f64::from(under);
                (long, place.bar_start().unwrap_or(0.0))
            }
        };
        Some(Self {
            from: (beats - from) / long - into,
            by: tempo / (60.0 * f64::from(rate) * long),
            lasts: LENGTHS[length].1,
        })
    }

    #[inline]
    fn is_on(&self, i: usize) -> bool {
        // A hair on, so that a beat that falls on a sample is on it
        // whichever way its sum was rounded.
        (self.from + i as f64 * self.by + 1e-9).rem_euclid(1.0) < self.lasts
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const RATE: f32 = 48_000.0;

    fn named(name: &str, length: usize) -> u64 {
        let of = |(step, ids): &(&str, Vec<u64>)| {
            (format!("Pulse, {step}") == name).then(|| ids[length])
        };
        all()
            .pulses
            .iter()
            .find_map(of)
            .unwrap_or_else(|| panic!("no {name}"))
    }

    fn song(beats: f64, tempo: f64) -> Transport {
        Transport {
            playing: true,
            tempo: Some(tempo),
            beats: Some(beats),
            signature: Some((4, 4)),
            ..Transport::default()
        }
    }

    // Four bars of it in blocks of 64, from the start of the song.
    fn made(id: u64, tempo: f64, bars: f64) -> Vec<f32> {
        let mut maker = Maker::new(RATE);
        let a_beat = 60.0 * f64::from(RATE) / tempo;
        let blocks = (bars * 4.0 * a_beat / 64.0) as usize;
        let mut out = Vec::new();
        for b in 0..blocks {
            let mut into = [vec![0.0; 64], vec![0.0; 64]];
            let place = song(b as f64 * 64.0 / a_beat, tempo);
            assert!(maker.fill(id, 64, &place, &[], &mut into));
            assert_eq!(into[0], into[1]);
            out.extend_from_slice(&into[0]);
        }
        out
    }

    // Where each pulse starts, in samples.
    fn starts(sound: &[f32]) -> Vec<usize> {
        let mut quiet = 1000;
        let mut at = Vec::new();
        for (i, x) in sound.iter().enumerate() {
            match *x == 0.0 {
                true => quiet += 1,
                false => {
                    if quiet > 200 {
                        at.push(i);
                    }
                    quiet = 0;
                }
            }
        }
        at
    }

    #[test]
    fn a_pulse_falls_on_its_note_of_the_tempo_to_the_sample() {
        // (which, how many quarter notes apart, how far in)
        let cases = [
            ("Pulse, 1 bar", 4.0, 0.0),
            ("Pulse, 1/2", 2.0, 0.0),
            ("Pulse, 1/4", 1.0, 0.0),
            ("Pulse, 1/4, off the beat", 1.0, 0.5),
            ("Pulse, 1/8D", 0.75, 0.0),
            ("Pulse, 1/8T", 1.0 / 3.0, 0.0),
            ("Pulse, 1/16", 0.25, 0.0),
        ];
        for tempo in [90.0, 120.0, 174.3] {
            for (name, apart, into) in cases {
                let got = starts(&made(named(name, 0), tempo, 2.0));
                let a_beat = 60.0 * f64::from(RATE) / tempo;
                assert!(got.len() >= 2, "{name} at {tempo}: {}", got.len());
                for (k, at) in got.iter().enumerate() {
                    let want = (k as f64 + into) * apart * a_beat;
                    let off = *at as f64 - want;
                    assert!((-0.01..1.01).contains(&off), "{name} at {tempo}: {off}");
                }
            }
        }
    }

    #[test]
    fn a_pulse_lasts_as_much_of_its_step_as_was_asked() {
        for (length, share) in [(0, 0.1), (4, 0.5), (8, 0.9)] {
            let sound = made(named("Pulse, 1/4", length), 120.0, 4.0);
            let on = sound.iter().filter(|x| **x != 0.0).count() as f64;
            let got = on / sound.len() as f64;
            assert!((got - share).abs() < 0.015, "{length}: {got}");
        }
    }

    #[test]
    fn with_no_song_playing_or_no_tempo_there_is_no_pulse() {
        let id = named("Pulse, 1/4", 1);
        let mut into = [vec![1.0; 64]];
        for place in [
            Transport {
                playing: false,
                ..song(0.0, 120.0)
            },
            Transport {
                tempo: None,
                ..song(0.0, 120.0)
            },
            Transport {
                beats: None,
                ..song(0.0, 120.0)
            },
        ] {
            assert!(!Maker::new(RATE).fill(id, 64, &place, &[], &mut into));
            assert_eq!(into[0], vec![0.0; 64]);
        }
    }

    #[test]
    fn a_note_is_heard_while_it_is_held_and_as_hard_as_it_was_struck() {
        let at = |offset, data| Event { offset, data };
        let peak = |hard: u8| {
            let mut maker = Maker::new(RATE);
            let mut into = [vec![0.0; 2400]];
            let still = Transport::default();
            let on = [at(100, [0x90, 60, hard])];
            assert!(maker.fill(NOTES, 2400, &still, &on, &mut into));
            assert!(into[0][..100].iter().all(|x| *x == 0.0));
            assert!(into[0][100] != 0.0, "on its own sample");
            let peak = into[0][200..].iter().fold(0.0f32, |a, x| a.max(x.abs()));
            // One of two let go, and it goes on; both, and it stops.
            maker.fill(NOTES, 64, &still, &[at(0, [0x90, 64, hard])], &mut into);
            maker.fill(NOTES, 64, &still, &[at(0, [0x80, 60, 0])], &mut into);
            assert!(into[0][..64].iter().any(|x| *x != 0.0));
            maker.fill(NOTES, 2400, &still, &[at(0, [0x90, 64, 0])], &mut into);
            assert!(into[0][300..].iter().all(|x| *x == 0.0));
            peak
        };
        assert!((peak(127) - 0.5).abs() < 0.01);
        assert!((peak(64) - 0.252).abs() < 0.01);
    }

    #[test]
    fn it_is_as_loud_from_moment_to_moment_and_has_as_much_in_every_octave() {
        for rate in [44_100.0, 96_000.0] {
            let mut maker = Maker::new(rate);
            let n = rate as usize / 2;
            let mut into = [vec![0.0; n]];
            let on = [Event {
                offset: 0,
                data: [0x90, 60, 127],
            }];
            maker.fill(NOTES, n, &Transport::default(), &on, &mut into);
            let sound = &into[0][n / 2..];
            // Over a turn at a time, wherever it is begun.
            let turn = (TURN * rate) as usize;
            let level = |s: &[f32]| (s.iter().map(|x| x * x).sum::<f32>() / s.len() as f32).sqrt();
            let levels: Vec<f32> = sound.windows(turn).step_by(37).map(level).collect();
            let (lo, hi) = levels
                .iter()
                .fold((f32::MAX, 0.0f32), |(a, b), x| (a.min(*x), b.max(*x)));
            assert!(20.0 * (hi / lo).log10() < 1.5, "{rate}: {lo} to {hi}");
            let octave = |hz: f32| {
                // As fine as this much of it can be told apart.
                let own = rate / sound.len() as f32;
                (0..)
                    .map(|k| k as f32 * own)
                    .skip_while(|f| *f < hz)
                    .take_while(|f| *f < 2.0 * hz)
                    .map(|f| {
                        let (mut re, mut im) = (0.0f64, 0.0f64);
                        for (i, x) in sound.iter().enumerate() {
                            let turn = f64::from(TAU * f * i as f32 / rate);
                            re += f64::from(*x) * turn.cos();
                            im += f64::from(*x) * turn.sin();
                        }
                        re * re + im * im
                    })
                    .sum::<f64>()
            };
            let all: Vec<f64> = [160.0, 320.0, 640.0, 1280.0, 2560.0].map(octave).to_vec();
            let mean = all.iter().sum::<f64>() / all.len() as f64;
            for (k, power) in all.iter().enumerate() {
                let off = 10.0 * (power / mean).log10();
                assert!(off.abs() < 1.5, "{rate}, octave {k}: {off} dB");
            }
        }
    }

    #[test]
    fn no_number_of_a_plugins_own_is_ever_one_of_these() {
        for salt in 0..2000 {
            assert!(!is(crate::link::fresh(salt)));
        }
        let mut ids: Vec<u64> = all().pulses.into_iter().flat_map(|(_, ids)| ids).collect();
        ids.push(all().notes);
        assert!(ids.iter().all(|id| is(*id) && called(*id).is_some()));
        ids.sort_unstable();
        ids.dedup();
        assert_eq!(ids.len(), 100, "each its own");
        assert_eq!(called(0), None);
        assert_eq!(called(FROM_HERE + ROOM - 1), None);
        // Nor one given by hand, as whatever hosts plugins may.
        assert!((0..5000).all(|id| !is(id)));
    }
}
