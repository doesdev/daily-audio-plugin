//! Every pitch that comes out for every pitch that goes in: one steady
//! note after another from the lowest to the highest, and for each the
//! whole of what came back.
//!
//! Drawn with what went in along the foot and what came out up the
//! side, the note is a line from corner to corner, each harmonic is one
//! beside it, and what folded back runs the other way. A note is a
//! whole, odd number of turns in the stretch it is read over
//! (`tones`), so which is which is known and not guessed.

use crate::tones::{HEARD_HZ, odd_turns, powers};
use crate::{FROM_HZ, SILENCE_DB, Stereo, TO_HZ, db_amp, power_db};
use std::f64::consts::TAU;

/// How many steps of pitch what comes out is read in.
pub const ROWS: usize = 120;
// How many notes there are, where they fit, and from where.
const NOTES: usize = 120;
const LOWEST_HZ: f64 = 30.0;
const SETTLES: f64 = 0.05;
// The first comes after nothing, and what is slow has further to go.
const BEGINS: f64 = 0.5;
// How far up harmonics are looked for, folded or not.
const HIGHEST: usize = 60;
// A fold softer than this against its note is not worth a mark.
const FOLD_DB: f64 = -100.0;

// One note, and where in the sound it is.
#[derive(Debug, Clone, Copy)]
struct Note {
    turns: usize,
    /// The stretch it is read over, and where that begins.
    size: usize,
    from: usize,
}

/// Notes, to be put through something.
pub struct Scan {
    rate: f64,
    settles: usize,
    notes: Vec<Note>,
    amp: f64,
}

// Long enough for the parts of a note to stand apart, and no longer: a
// low one needs more of it.
fn stretch(hz: f64, rate: f64) -> usize {
    let least = if rate > 60_000.0 { 4096 } else { 2048 };
    ((rate / (hz * 0.02)) as usize)
        .next_power_of_two()
        .clamp(least, least * 4)
}

fn notes(rate: f64, settles: usize, count: usize) -> Vec<Note> {
    let highest = (rate * 0.42).min(TO_HZ * 0.97);
    let mut from = (BEGINS * rate) as usize;
    let mut all: Vec<Note> = Vec::with_capacity(count);
    for i in 0..count {
        let along = i as f64 / (count - 1) as f64;
        let hz = LOWEST_HZ * (highest / LOWEST_HZ).powf(along);
        let size = stretch(hz, rate);
        let turns = odd_turns(hz, rate, size);
        // The lowest lie closer than there are whole turns for.
        let same = |last: &Note| turns * last.size <= last.turns * size;
        if all.last().is_some_and(same) {
            continue;
        }
        from += settles;
        all.push(Note { turns, size, from });
        from += size;
    }
    all
}

/// What came out for one of them.
#[derive(Debug, Clone, PartialEq)]
pub struct Scanned {
    pub hz: f64,
    /// How loud each step of pitch is, the lowest first, in dB against
    /// the note as it comes out.
    pub out_db: Vec<f32>,
    /// The steps that hold something that folded back, and how loud
    /// that is.
    pub folded: Vec<(usize, f32)>,
    /// All that folded back and is heard, in dB against the note.
    pub folded_heard_db: f64,
}

// The step a pitch is in.
fn row_of(hz: f64) -> Option<usize> {
    let along = (hz / FROM_HZ).ln() / (TO_HZ / FROM_HZ).ln();
    (0.0..1.0)
        .contains(&along)
        .then_some((along * ROWS as f64) as usize)
}

impl Scan {
    /// `most` is how many frames there is room for.
    pub fn new(rate: f64, level_db: f64, most: usize) -> Self {
        let settles = (SETTLES * rate) as usize;
        let long = |notes: &[Note]| notes.last().map_or(0, |n| n.from + n.size + settles);
        let mut count = NOTES;
        let mut all = notes(rate, settles, count);
        while long(&all) > most && count > 2 {
            count -= 2;
            all = notes(rate, settles, count);
        }
        Self {
            rate,
            settles,
            notes: all,
            amp: db_amp(level_db),
        }
    }

    pub fn sound(&self) -> Stereo {
        let mut one: Vec<f32> = Vec::new();
        let mut phase: f64 = 0.0;
        for (i, note) in self.notes.iter().enumerate() {
            // The last goes on for as long as what comes back is late.
            let last = i + 1 == self.notes.len();
            let to = note.from + note.size + if last { self.settles } else { 0 };
            for i in one.len()..to {
                phase += note.turns as f64 / note.size as f64;
                phase -= phase.floor();
                let ease = (i as f64 / (0.01 * self.rate)).min(1.0);
                one.push(((phase * TAU).sin() * self.amp * ease) as f32);
            }
        }
        [one.clone(), one]
    }

    /// Reads one side of what came back, `late` frames late.
    pub fn read(&self, back: &[f32], late: usize) -> Vec<Scanned> {
        let late = late.min(self.settles);
        self.notes
            .iter()
            .filter_map(|note| {
                let from = note.from + late;
                let power = powers(back.get(from..from + note.size)?);
                Some(self.one(note, &power))
            })
            .collect()
    }

    fn one(&self, note: &Note, power: &[f64]) -> Scanned {
        let Note { turns, size, .. } = *note;
        let first = power[turns].max(1e-20);
        let hz_of = |bin: usize| bin as f64 * self.rate / size as f64;
        let mut rows = [0.0f64; ROWS];
        for (bin, power) in power.iter().enumerate().skip(1) {
            if let Some(row) = row_of(hz_of(bin)) {
                rows[row] = rows[row].max(*power);
            }
        }
        let mut folded: Vec<(usize, f32)> = Vec::new();
        let mut heard = 0.0;
        for n in 2..=HIGHEST {
            let within = n * turns % size;
            let bin = within.min(size - within);
            // What lands on a harmonic of the note cannot be told from
            // one.
            if n * turns < size / 2 || bin % turns == 0 {
                continue;
            }
            if hz_of(bin) < HEARD_HZ {
                heard += power[bin];
            }
            let db = power_db(power[bin] / first);
            if db > FOLD_DB
                && let Some(row) = row_of(hz_of(bin))
            {
                folded.push((row, db as f32));
            }
        }
        // The loudest of those in one step stands for them.
        folded.sort_by(|a, b| a.0.cmp(&b.0).then(b.1.total_cmp(&a.1)));
        folded.dedup_by_key(|(row, _)| *row);
        Scanned {
            hz: hz_of(turns),
            out_db: rows
                .iter()
                .map(|power| power_db(power / first).max(SILENCE_DB) as f32)
                .collect(),
            folded,
            folded_heard_db: power_db(heard / first),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::made;

    const RATE: f64 = 48_000.0;
    const MOST: usize = 1 << 20;

    fn scanned(
        rate: f64,
        with: impl FnMut() -> Box<dyn FnMut(f64) -> f64>,
        late: usize,
    ) -> Vec<Scanned> {
        let scan = Scan::new(rate, 0.0, MOST);
        let sound = scan.sound();
        assert!(sound[0].len() <= MOST, "{}", sound[0].len());
        scan.read(&made::each(&sound, with)[0], late)
    }

    #[test]
    fn a_note_left_alone_comes_out_at_its_own_pitch_and_no_other() {
        for rate in [44_100.0, 96_000.0, 192_000.0] {
            let all = scanned(rate, || made::late(300), 300);
            assert!(all.len() > 45, "{rate}: {}", all.len());
            assert!(all[0].hz < 45.0 && all.last().unwrap().hz > 18_000.0);
            for one in all {
                let own = row_of(one.hz).unwrap();
                for (row, db) in one.out_db.iter().enumerate() {
                    match row == own {
                        true => assert!(db.abs() < 0.01, "{rate} {}: {db}", one.hz),
                        false => assert!(*db < -90.0, "{rate} {} at {row}: {db}", one.hz),
                    }
                }
                assert!(one.folded.is_empty(), "{:?}", one.folded);
            }
        }
    }

    #[test]
    fn a_gain_still_finding_its_place_is_not_taken_for_pitches() {
        // As slow as a compressor lets go: it is at rest by the first.
        let sound = Scan::new(RATE, 0.0, MOST).sound();
        let settling = || -> Box<dyn FnMut(f64) -> f64> {
            let mut over = 1.0;
            Box::new(move |x| {
                over *= 1.0 - 1.0 / (0.05 * RATE);
                x * (1.0 + over)
            })
        };
        let all = Scan::new(RATE, 0.0, MOST).read(&made::each(&sound, settling)[0], 0);
        for (row, db) in all[0].out_db.iter().enumerate() {
            let beside = row_of(all[0].hz).unwrap().abs_diff(row) > 3;
            assert!(!beside || *db < -80.0, "{row}: {db}");
        }
    }

    #[test]
    fn a_harmonic_stands_where_it_belongs_and_a_fold_is_marked_as_one() {
        // The third is a twelfth against three quarters, and goes past
        // the top from 8 kHz on.
        let want = crate::amp_db((1.0 / 12.0) / 0.75);
        let bent = scanned(RATE, || Box::new(|x| x - x * x * x / 3.0), 0);
        let mut folds = 0;
        for one in bent {
            let third = one.hz * 3.0;
            let folds_back = third > RATE / 2.0;
            let lands = if folds_back { RATE - third } else { third };
            let Some(row) = row_of(lands).filter(|row| row_of(one.hz) != Some(*row)) else {
                continue;
            };
            let db = one.out_db[row] as f64;
            assert!((db - want).abs() < 0.2, "{} at {lands}: {db}", one.hz);
            match folds_back {
                true => {
                    assert_eq!(one.folded.len(), 1, "{}", one.hz);
                    assert_eq!(one.folded[0].0, row);
                    let heard = lands < HEARD_HZ;
                    assert_eq!(one.folded_heard_db > -40.0, heard, "{}", one.hz);
                    folds += 1;
                }
                false => assert!(one.folded.is_empty(), "{}", one.hz),
            }
        }
        assert!(folds > 5, "{folds}");
    }
}
