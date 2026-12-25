//! Steady notes, one after another: how bent each comes back, how much
//! of that has folded back from past the highest pitch there is, and
//! what is left that belongs to neither. And two notes at once, for
//! what each does to the other.
//!
//! Every note is a whole number of turns in the stretch it is read
//! over, and an odd number, so each harmonic, and each fold of one,
//! falls in a bin of its own and nothing has to be guessed.

use crate::{Stereo, amp_db, db_amp, power_db};
use kit_dsp::Fft;
use std::f64::consts::TAU;

const SIZE: usize = 8192;
// How long each note has to settle before it is read, in seconds.
const SETTLES: f64 = 0.12;
// How far up harmonics are looked for, folded or not.
const HIGHEST: usize = 60;
/// Above this nobody who buys a plugin hears a harmonic: what folds
/// back no further than here does no harm.
pub const HEARD_HZ: f64 = 18_000.0;

/// Notes, to be put through something.
pub struct Tones {
    rate: f64,
    // Turns in the stretch each is read over.
    turns: Vec<usize>,
    settles: usize,
    amp: f64,
}

/// What became of one.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Tone {
    pub hz: f64,
    /// How much louder it comes out, in dB.
    pub gain_db: f64,
    /// Its harmonics together, in dB against it.
    pub harmonics_db: f64,
    /// Those that folded back from above, in dB against it.
    pub folded_db: f64,
    /// Those of them that landed where they are heard, under
    /// `HEARD_HZ`.
    pub folded_heard_db: f64,
    /// Everything that is not the note, in dB against it.
    pub rest_db: f64,
    /// What stands still under it, as a share of full scale.
    pub standing: f64,
}

// The notes, in Hz, spread as an ear hears them.
const NOTES: [f64; 12] = [
    50.0, 100.0, 200.0, 400.0, 1000.0, 2000.0, 4000.0, 6000.0, 8000.0, 10_000.0, 12_500.0, 15_000.0,
];

fn odd_turns(hz: f64, rate: f64, size: usize) -> usize {
    let turns = (hz * size as f64 / rate).round() as usize;
    (turns | 1).max(3)
}

fn powers(sound: &[f32]) -> Vec<f64> {
    let size = sound.len();
    let mut re: Vec<f64> = sound.iter().map(|x| *x as f64).collect();
    let mut im = vec![0.0; size];
    Fft::new(size).run(&mut re, &mut im, false);
    let scale = (2.0 / size as f64).powi(2);
    // As the square of each part's height.
    (0..=size / 2)
        .map(|k| (re[k] * re[k] + im[k] * im[k]) * scale)
        .collect()
}

impl Tones {
    pub fn new(rate: f64, level_db: f64) -> Self {
        Self {
            rate,
            turns: NOTES
                .iter()
                .filter(|hz| **hz < rate * 0.4)
                .map(|hz| odd_turns(*hz, rate, SIZE))
                .collect(),
            settles: (SETTLES * rate) as usize,
            amp: db_amp(level_db),
        }
    }

    fn step(&self) -> usize {
        self.settles + SIZE
    }

    pub fn sound(&self) -> Stereo {
        // A little more at the end, for what comes late.
        let mut one = Vec::with_capacity(self.turns.len() * self.step() + self.settles);
        let mut phase: f64 = 0.0;
        for i in 0..self.turns.len() * self.step() + self.settles {
            let note = (i / self.step()).min(self.turns.len() - 1);
            phase += self.turns[note] as f64 / SIZE as f64;
            phase -= phase.floor();
            let ease = (i as f64 / (0.01 * self.rate)).min(1.0);
            one.push((phase * TAU).sin() * self.amp * ease);
        }
        let one: Vec<f32> = one.into_iter().map(|x| x as f32).collect();
        [one.clone(), one]
    }

    /// Reads one side of what came back, `late` frames late.
    pub fn read(&self, back: &[f32], late: usize) -> Vec<Tone> {
        let late = late.min(self.settles);
        self.turns
            .iter()
            .enumerate()
            .filter_map(|(note, turns)| {
                let from = note * self.step() + self.settles + late;
                let power = powers(back.get(from..from + SIZE)?);
                Some(self.one(*turns, &power))
            })
            .collect()
    }

    fn one(&self, turns: usize, power: &[f64]) -> Tone {
        let first = power[turns].max(1e-20);
        let half = SIZE / 2;
        let (mut harmonics, mut folded, mut heard) = (0.0, 0.0, 0.0);
        for n in 2..=HIGHEST {
            let at = n * turns;
            // Up to the highest pitch and back down, as often as it
            // takes.
            let within = at % SIZE;
            let bin = if within > half { SIZE - within } else { within };
            if bin == 0 || bin == turns {
                continue;
            }
            match at < half {
                true => harmonics += power[bin],
                false => {
                    folded += power[bin];
                    if (bin as f64) * self.rate / (SIZE as f64) < HEARD_HZ {
                        heard += power[bin];
                    }
                }
            }
        }
        let all: f64 = power[1..].iter().sum();
        Tone {
            hz: turns as f64 * self.rate / SIZE as f64,
            gain_db: power_db(first) - amp_db(self.amp),
            harmonics_db: power_db(harmonics / first),
            folded_db: power_db(folded / first),
            folded_heard_db: power_db(heard / first),
            rest_db: power_db((all - first).max(0.0) / first),
            // Doubled with the rest, and there is only one of it.
            standing: power[0].sqrt() * 0.5,
        }
    }
}

const PAIR: usize = 16_384;

/// A low note and a high one a quarter as loud, together.
pub struct Pair {
    settles: usize,
    low: usize,
    high: usize,
    amp: f64,
}

impl Pair {
    /// 60 Hz and 7 kHz, as is the custom. `level_db` is their peak
    /// together.
    pub fn new(rate: f64, level_db: f64) -> Self {
        Self {
            settles: (SETTLES * rate) as usize,
            low: odd_turns(60.0, rate, PAIR),
            high: odd_turns(7000.0, rate, PAIR),
            amp: db_amp(level_db),
        }
    }

    pub fn sound(&self) -> Stereo {
        let turn = |turns: usize, i: usize| {
            let along = (turns * i) % PAIR;
            (along as f64 / PAIR as f64 * TAU).sin()
        };
        let one: Vec<f32> = (0..PAIR + 2 * self.settles)
            .map(|i| (self.amp * (0.8 * turn(self.low, i) + 0.2 * turn(self.high, i))) as f32)
            .collect();
        [one.clone(), one]
    }

    /// How much of the high note comes back at pitches the low one has
    /// moved it to, in dB against it.
    pub fn read(&self, back: &[f32], late: usize) -> Option<f64> {
        let from = self.settles + late.min(self.settles);
        let power = powers(back.get(from..from + PAIR)?);
        let moved: f64 = (1..=10)
            .flat_map(|n| [self.high - n * self.low, self.high + n * self.low])
            .filter_map(|bin| power.get(bin))
            .sum();
        Some(power_db(moved / power[self.high].max(1e-20)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::made;

    const RATE: f64 = 48_000.0;

    fn tones(
        level: f64,
        with: impl FnMut() -> Box<dyn FnMut(f64) -> f64>,
        late: usize,
    ) -> Vec<Tone> {
        let tones = Tones::new(RATE, level);
        tones.read(&made::each(&tones.sound(), with)[0], late)
    }

    #[test]
    fn a_note_left_alone_comes_back_clean() {
        let clean = tones(-12.0, || Box::new(|x| x * 0.5), 0);
        assert_eq!(clean.len(), NOTES.len());
        for tone in clean {
            assert!((tone.gain_db + 6.02).abs() < 0.01, "{tone:?}");
            assert!(tone.rest_db < -120.0, "{tone:?}");
            assert!(tone.standing < 1e-6, "{tone:?}");
        }
    }

    #[test]
    fn a_bend_is_as_much_as_it_is_on_paper_and_what_stands_is_seen() {
        // x + 0.1 x^2 of a sine of 0.5: the second is 0.0125, and as
        // much stands still.
        let bent = tones(amp_db(0.5), || Box::new(|x| x + 0.1 * x * x), 0);
        let low = bent.iter().find(|t| t.hz > 900.0).unwrap();
        assert!(
            (low.harmonics_db - amp_db(0.0125 / 0.5)).abs() < 0.05,
            "{low:?}"
        );
        assert!((low.standing - 0.0125).abs() < 1e-4, "{low:?}");
        assert!(low.folded_db < -110.0, "{low:?}");
    }

    #[test]
    fn what_folds_back_is_told_from_what_does_not() {
        // The third harmonic of ten thousand folds: it is at 18 kHz.
        let bent = tones(0.0, || Box::new(|x| x - x * x * x / 3.0), 0);
        let want = amp_db((1.0 / 12.0) / 0.75);
        for tone in bent {
            let (is, not) = match tone.hz * 3.0 < RATE / 2.0 {
                true => (tone.harmonics_db, tone.folded_db),
                false => (tone.folded_db, tone.harmonics_db),
            };
            assert!((is - want).abs() < 0.1, "{tone:?}");
            assert!(not < -100.0, "{tone:?}");
            // Ten thousand's is at eighteen, twelve and a half's at ten
            // and a half: only one of those is heard.
            let lands = RATE - tone.hz * 3.0;
            let heard = tone.hz * 3.0 > RATE / 2.0 && lands < HEARD_HZ;
            assert_eq!(tone.folded_heard_db > -100.0, heard, "{tone:?}");
        }
    }

    #[test]
    fn one_that_is_late_is_read_where_it_is() {
        for tone in tones(-12.0, || made::late(4000), 4000) {
            assert!(
                tone.gain_db.abs() < 0.01 && tone.rest_db < -100.0,
                "{tone:?}"
            );
        }
    }

    #[test]
    fn a_low_note_that_moves_a_high_one_is_measured() {
        let pair = Pair::new(RATE, 0.0);
        let clean = pair.read(&pair.sound()[0], 0).unwrap();
        assert!(clean < -110.0, "{clean}");
        // x + 0.1 x^2: each side of the high note 0.1 of the low one.
        let bent = made::each(&pair.sound(), || Box::new(|x| x + 0.1 * x * x));
        let moved = pair.read(&bent[0], 0).unwrap();
        let want = amp_db(0.1 * 0.8 * 2f64.sqrt());
        assert!((moved - want).abs() < 0.1, "{moved} {want}");
    }
}
