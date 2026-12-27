//! Steady notes, one after another: how bent each comes back, how much
//! of that has folded back from past the highest pitch there is, and
//! what is left that belongs to neither. And two notes at once, for
//! what each does to the other.
//!
//! Every note is a whole number of turns in the stretch it is read
//! over, and an odd number, so each harmonic, and each fold of one,
//! falls in a bin of its own and nothing has to be guessed.

use crate::{POINTS, SILENCE_DB, Stereo, amp_db, bins, db_amp, power_db, wrapped};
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

/// How many points one turn of a note is drawn with.
pub const TURN: usize = 128;

/// One turn of a note, as it comes out: what the wave is bent into.
/// What went in is a sine that starts at nought and rises, so the one
/// against the other is the shape every height of the wave is given.
#[derive(Debug, Clone, PartialEq)]
pub struct Shape {
    pub hz: f64,
    /// How high the sine that went in was.
    pub amp: f64,
    /// How far the note itself is turned, in degrees. That is taken
    /// out of the shape, which would else be a loop wherever there is a
    /// filter: only what is turned otherwise than the note is left.
    pub turned: f64,
    pub out: Vec<f32>,
}

// The notes, in Hz, spread as an ear hears them.
const NOTES: [f64; 12] = [
    50.0, 100.0, 200.0, 400.0, 1000.0, 2000.0, 4000.0, 6000.0, 8000.0, 10_000.0, 12_500.0, 15_000.0,
];

pub(crate) fn odd_turns(hz: f64, rate: f64, size: usize) -> usize {
    let turns = (hz * size as f64 / rate).round() as usize;
    (turns | 1).max(3)
}

// Each part of it, as tall as it is, and how far it is turned.
fn parts(sound: &[f32]) -> (Vec<f64>, Vec<f64>) {
    let size = sound.len();
    let mut re: Vec<f64> = sound.iter().map(|x| *x as f64).collect();
    let mut im = vec![0.0; size];
    Fft::new(size).run(&mut re, &mut im, false);
    for x in re.iter_mut().chain(&mut im) {
        *x *= 2.0 / size as f64;
    }
    (re, im)
}

// As the square of each part's height.
pub(crate) fn powers(sound: &[f32]) -> Vec<f64> {
    let (re, im) = parts(sound);
    (0..=sound.len() / 2)
        .map(|k| re[k] * re[k] + im[k] * im[k])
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

    /// The shape each note was given, on one side of what came back.
    /// It is put together from the note and its harmonics, so neither
    /// hiss nor what folded back is in it.
    pub fn shapes(&self, back: &[f32], late: usize) -> Vec<Shape> {
        let late = late.min(self.settles);
        let given = &self.sound()[0];
        self.turns
            .iter()
            .enumerate()
            .filter_map(|(note, turns)| {
                let from = note * self.step() + self.settles;
                let went = parts(&given[from..from + SIZE]);
                let came = parts(back.get(from + late..from + late + SIZE)?);
                Some(self.shape(*turns, &went, &came))
            })
            .collect()
    }

    fn shape(
        &self,
        turns: usize,
        went: &(Vec<f64>, Vec<f64>),
        came: &(Vec<f64>, Vec<f64>),
    ) -> Shape {
        let angle = |(re, im): &(Vec<f64>, Vec<f64>), k: usize| im[k].atan2(re[k]);
        let turned = wrapped((angle(came, turns) - angle(went, turns)).to_degrees());
        // One that comes out upside down is, and is not half a turn
        // late.
        let late = match turned.abs() > 90.0 {
            true => turned - 180.0 * turned.signum(),
            false => turned,
        };
        // Where a sine that starts at nought has its first part.
        let start = angle(went, turns) + TAU / 4.0 + late.to_radians();
        let harmonics = (SIZE / 2 - 1) / turns;
        let out = (0..TURN)
            .map(|i| {
                let at = i as f64 / TURN as f64 * TAU;
                let sum: f64 = (1..=harmonics)
                    .map(|n| {
                        let (re, im) = (came.0[n * turns], came.1[n * turns]);
                        let (sin, cos) = (n as f64 * (at - start)).sin_cos();
                        re * cos - im * sin
                    })
                    .sum();
                (sum + came.0[0] * 0.5) as f32
            })
            .collect();
        Shape {
            hz: turns as f64 * self.rate / SIZE as f64,
            amp: self.amp,
            turned,
            out,
        }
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
// What a compressor does as the two begin is no part of what they do to
// each other, and a slow one is a good while about it.
const PAIR_SETTLES: f64 = 0.6;

/// How many notes either side of the high one are read.
pub const EITHER: usize = 10;

/// What became of two notes together.
#[derive(Debug, Clone, PartialEq)]
pub struct Paired {
    /// How much of the high note comes back at pitches the low one has
    /// moved it to, in dB against it.
    pub moved_db: f64,
    pub low_hz: f64,
    pub high_hz: f64,
    /// Each of those, from `EITHER` low notes under the high one to as
    /// many over it, in dB against the high one, which is not among
    /// them.
    pub sides_db: Vec<f32>,
    /// All that comes out, by pitch, in dB against the louder of the
    /// two as it went in.
    pub heard_db: Vec<f32>,
}

/// A low note and a high one a quarter as loud, together.
pub struct Pair {
    rate: f64,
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
            rate,
            settles: (PAIR_SETTLES * rate) as usize,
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

    /// Reads one side of what came back, `late` frames late.
    pub fn read(&self, back: &[f32], late: usize) -> Option<Paired> {
        let from = self.settles + late.min(self.settles);
        let power = powers(back.get(from..from + PAIR)?);
        let high = power[self.high].max(1e-20);
        let moved: Vec<f64> = (1..=EITHER)
            .rev()
            .map(|n| self.high - n * self.low)
            .chain((1..=EITHER).map(|n| self.high + n * self.low))
            .map(|bin| power.get(bin).copied().unwrap_or(0.0))
            .collect();
        let hz_per_bin = self.rate / PAIR as f64;
        let given = (0.8 * self.amp).powi(2);
        let least = |db: f64| db.max(SILENCE_DB) as f32;
        Some(Paired {
            moved_db: power_db(moved.iter().sum::<f64>() / high),
            low_hz: self.low as f64 * hz_per_bin,
            high_hz: self.high as f64 * hz_per_bin,
            sides_db: moved.iter().map(|p| least(power_db(p / high))).collect(),
            heard_db: (0..POINTS)
                .map(|k| {
                    let (from, to) = bins(k, hz_per_bin, PAIR / 2);
                    let most = power[from..=to].iter().copied().fold(0.0, f64::max);
                    least(power_db(most / given))
                })
                .collect(),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{made, point_of};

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
        let clean = pair.read(&pair.sound()[0], 0).unwrap().moved_db;
        assert!(clean < -110.0, "{clean}");
        // x + 0.1 x^2: each side of the high note 0.1 of the low one.
        let bent = made::each(&pair.sound(), || Box::new(|x| x + 0.1 * x * x));
        let read = pair.read(&bent[0], 0).unwrap();
        let want = amp_db(0.1 * 0.8 * 2f64.sqrt());
        let moved = read.moved_db;
        assert!((moved - want).abs() < 0.1, "{moved} {want}");
        // Each of the two nearest is as strong as on paper, and there
        // are no others.
        let want = amp_db(0.1 * 0.8) as f32;
        for (i, db) in read.sides_db.iter().enumerate() {
            match i == EITHER - 1 || i == EITHER {
                true => assert!((db - want).abs() < 0.1, "{i}: {db} {want}"),
                false => assert!(*db < -90.0, "{i}: {db}"),
            }
        }
        // And both notes stand where they were played.
        let at = |hz: f64| read.heard_db[point_of(hz)];
        assert!(at(read.low_hz).abs() < 0.1, "{}", at(read.low_hz));
        let high = at(read.high_hz) as f64 - amp_db(0.25);
        assert!(high.abs() < 0.1, "{high}");
        assert!(at(1000.0) < -100.0, "{}", at(1000.0));
    }

    fn shapes(with: impl FnMut() -> Box<dyn FnMut(f64) -> f64>, late: usize) -> Vec<Shape> {
        let tones = Tones::new(RATE, amp_db(0.5));
        let all = tones.shapes(&made::each(&tones.sound(), with)[0], late);
        assert_eq!(all.len(), NOTES.len());
        all
    }

    // What went in at each point of a shape.
    fn went(shape: &Shape, i: usize) -> f64 {
        shape.amp * (i as f64 / TURN as f64 * TAU).sin()
    }

    #[test]
    fn the_shape_a_wave_is_bent_into_is_read_as_it_is_on_paper() {
        let bend = |x: f64| x + 0.2 * x * x - 0.5 * x * x * x;
        for shape in shapes(|| Box::new(bend), 0) {
            // Where the third harmonic has no room, neither has the
            // shape.
            if shape.hz * 3.0 > RATE / 2.0 {
                continue;
            }
            assert!(shape.turned.abs() < 0.1, "{}", shape.turned);
            for (i, out) in shape.out.iter().enumerate() {
                let want = bend(went(&shape, i));
                assert!((*out as f64 - want).abs() < 1e-4, "{} {i}", shape.hz);
            }
        }
    }

    #[test]
    fn a_shape_is_no_loop_for_a_filter_and_upside_down_where_it_is() {
        let turned = shapes(
            || {
                let (mut dark, mut late) = (made::lowpass(900.0, RATE), made::late(100));
                Box::new(move |x| -late(dark(x)))
            },
            100,
        );
        for shape in turned.iter().filter(|shape| shape.hz > 300.0) {
            let (db, degrees) = made::lowpass_says(900.0, RATE, shape.hz);
            let want = crate::wrapped(degrees + 180.0);
            assert!((shape.turned - want).abs() < 0.5, "{}", shape.turned);
            for (i, out) in shape.out.iter().enumerate() {
                let want = -went(shape, i) * db_amp(db);
                assert!((*out as f64 - want).abs() < 1e-3, "{} {i}", shape.hz);
            }
        }
    }
}
