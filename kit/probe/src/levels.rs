//! How loud comes out for how loud goes in, how fast that follows, and
//! what is said when nothing is.

use crate::{SILENCE_DB, Stereo, amp_db, db_amp};
use std::f64::consts::TAU;

const NOTE_HZ: f64 = 1000.0;

fn note(i: usize, rate: f64) -> f64 {
    (i as f64 * NOTE_HZ / rate * TAU).sin()
}

// The height of the note in a stretch of sound, whatever else is there
// or how late it is.
fn height(sound: &[f32], from: usize, rate: f64) -> f64 {
    let (mut s, mut c) = (0.0, 0.0);
    for (i, x) in sound.iter().enumerate() {
        let (sin, cos) = ((from + i) as f64 * NOTE_HZ / rate * TAU).sin_cos();
        s += *x as f64 * sin;
        c += *x as f64 * cos;
    }
    2.0 * (s * s + c * c).sqrt() / sound.len().max(1) as f64
}

/// One note, a step louder at a time.
pub struct Steps {
    rate: f64,
    levels: Vec<f64>,
    each: usize,
}

/// The level out for a level in, both in dB of the note's peak.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Stepped {
    pub in_db: f64,
    pub out_db: f64,
}

impl Steps {
    /// From `from_db` to `to_db`, `by` dB at a time, each held for
    /// `seconds`, over the last third of which it is read.
    pub fn new(rate: f64, (from_db, to_db, by): (f64, f64, f64), seconds: f64) -> Self {
        let count = ((to_db - from_db) / by).round() as usize + 1;
        Self {
            rate,
            levels: (0..count).map(|k| from_db + k as f64 * by).collect(),
            each: (seconds * rate) as usize,
        }
    }

    pub fn sound(&self) -> Stereo {
        // Two hundredths of a second from one level to the next.
        let glide = 0.02 * self.rate;
        let one: Vec<f32> = (0..self.levels.len() * self.each + self.each)
            .map(|i| {
                let k = (i / self.each).min(self.levels.len() - 1);
                let along = ((i - k * self.each) as f64 / glide).min(1.0);
                let was = match k {
                    0 => SILENCE_DB.max(self.levels[0] - 60.0),
                    k => self.levels[k - 1],
                };
                let db = was + (self.levels[k] - was) * along;
                (note(i, self.rate) * db_amp(db)) as f32
            })
            .collect();
        [one.clone(), one]
    }

    pub fn read(&self, back: &[f32], late: usize) -> Vec<Stepped> {
        self.levels
            .iter()
            .enumerate()
            .filter_map(|(k, in_db)| {
                let to = (k + 1) * self.each + late;
                let from = to - self.each / 3;
                Some(Stepped {
                    in_db: *in_db,
                    out_db: amp_db(height(back.get(from..to)?, from, self.rate)),
                })
            })
            .collect()
    }
}

/// A quiet note, a loud stretch of it, and the quiet one again.
pub struct Burst {
    rate: f64,
    quiet: f64,
    loud: f64,
    // Where the loud stretch begins and ends, and where it all does.
    from: usize,
    to: usize,
    end: usize,
}

/// How the gain moved.
#[derive(Debug, Clone, PartialEq)]
pub struct Bursted {
    /// The gain in dB, every millisecond from a tenth of a second
    /// before the loud stretch.
    pub gain_db: Vec<f32>,
    /// How far down (or up) the loud stretch ends, against the quiet.
    pub moved_db: f64,
    /// How long it takes to go 63% of the way, in ms: `None` where it
    /// does not move enough to say.
    pub attack_ms: Option<f64>,
    pub release_ms: Option<f64>,
}

impl Burst {
    pub fn new(rate: f64, quiet_db: f64, loud_db: f64) -> Self {
        let at = |seconds: f64| (seconds * rate) as usize;
        Self {
            rate,
            quiet: db_amp(quiet_db),
            loud: db_amp(loud_db),
            from: at(0.5),
            to: at(1.5),
            end: at(3.5),
        }
    }

    /// How long the loud stretch is, in ms.
    pub fn loud_ms(&self) -> f64 {
        (self.to - self.from) as f64 * 1000.0 / self.rate
    }

    pub fn sound(&self) -> Stereo {
        let one: Vec<f32> = (0..self.end)
            .map(|i| {
                let amp = match (self.from..self.to).contains(&i) {
                    true => self.loud,
                    false => self.quiet,
                };
                (note(i, self.rate) * amp) as f32
            })
            .collect();
        [one.clone(), one]
    }

    pub fn read(&self, back: &[f32], late: usize) -> Option<Bursted> {
        // The gain over each turn of the note, a millisecond each.
        let turn = (self.rate / NOTE_HZ).round() as usize;
        let lead = (0.1 * self.rate) as usize;
        let begin = self.from - lead;
        let count = (self.end - begin) / turn - late.div_ceil(turn) - 1;
        let gain = |k: usize| {
            let from = begin + k * turn;
            // Middle of the turn: which level was going in.
            let mid = from + turn / 2;
            let amp = match (self.from..self.to).contains(&mid) {
                true => self.loud,
                false => self.quiet,
            };
            let heard = height(
                &back[from + late..from + late + turn],
                from + late,
                self.rate,
            );
            amp_db(heard / amp)
        };
        if back.len() < begin + late + (count + 1) * turn {
            return None;
        }
        let mut trace: Vec<f64> = (0..count).map(gain).collect();
        let place = |frame: usize| (frame - begin) / turn;
        let (on, off) = (place(self.from), place(self.to));
        // The first of the quiet still has the end of the loud ringing
        // in it, wherever there is a filter: no gain, so it is not read
        // as one where those either side do not bear it out.
        let mut near = [trace[off - 1], trace[off], trace[off + 1]];
        near.sort_by(f64::total_cmp);
        trace[off] = near[1];
        let mean = |from: usize, to: usize| {
            trace[from..to].iter().sum::<f64>() / (to - from).max(1) as f64
        };
        let rest = mean(on.saturating_sub(60), on.saturating_sub(5));
        let held = mean(off - 60, off - 5);
        let moved = held - rest;
        // From where it is let go to 63% of the way to where it ends.
        let reaches = |from: usize, start: f64, goal: f64| {
            let mark = start + (goal - start) * (1.0 - (-1.0f64).exp());
            trace[from..]
                .iter()
                .position(|g| (*g - mark) * (goal - start).signum() >= 0.0)
                .map(|n| n as f64)
        };
        let moves = moved.abs() > 0.5;
        Some(Bursted {
            moved_db: moved,
            attack_ms: moves.then(|| reaches(on, rest, held)).flatten(),
            release_ms: moves.then(|| reaches(off, held, rest)).flatten(),
            gain_db: trace.into_iter().map(|g| g as f32).collect(),
        })
    }
}

/// Nothing at all, for a second.
pub struct Hush {
    frames: usize,
}

/// What was said to it, over the second half.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Hushed {
    pub level_db: f64,
    pub peak_db: f64,
    /// What stands still, as a share of full scale.
    pub standing: f64,
}

impl Hush {
    pub fn new(rate: f64) -> Self {
        Self {
            frames: rate as usize,
        }
    }

    pub fn sound(&self) -> Stereo {
        [vec![0.0; self.frames], vec![0.0; self.frames]]
    }

    pub fn read(&self, back: &[f32]) -> Hushed {
        let last = &back[back.len().min(self.frames) / 2..];
        let count = last.len().max(1) as f64;
        let mean = last.iter().map(|x| *x as f64).sum::<f64>() / count;
        let power = last.iter().map(|x| (*x as f64).powi(2)).sum::<f64>() / count;
        let peak = last.iter().fold(0.0f64, |m, x| m.max(x.abs() as f64));
        Hushed {
            level_db: amp_db(power.sqrt()),
            peak_db: amp_db(peak),
            standing: mean.abs(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::made;

    const RATE: f64 = 48_000.0;

    // Four to one over -20 dB, following the level over the times it
    // is told, in dB, as a compressor on paper does.
    fn squeezes(attack_ms: f64, release_ms: f64) -> Box<dyn FnMut(f64) -> f64> {
        let keep = |ms: f64| (-1000.0 / (ms * RATE)).exp();
        let (attack, release) = (keep(attack_ms), keep(release_ms));
        let (mut down, mut power) = (0.0f64, 0.0f64);
        let quick = keep(0.5);
        Box::new(move |x| {
            power = power * quick + x * x * 2.0 * (1.0 - quick);
            let over = (amp_db(power.sqrt()) + 20.0).max(0.0);
            let goal = -over * 0.75;
            let how = if goal < down { attack } else { release };
            down = goal + (down - goal) * how;
            x * db_amp(down)
        })
    }

    #[test]
    fn the_level_out_is_read_for_each_level_in() {
        let steps = Steps::new(RATE, (-60.0, 0.0, 4.0), 0.3);
        let back = made::each(&steps.sound(), || squeezes(5.0, 40.0));
        let read = steps.read(&back[0], 0);
        assert_eq!(read.len(), 16);
        for Stepped { in_db, out_db } in read {
            let want = in_db - (in_db + 20.0).max(0.0) * 0.75;
            assert!((out_db - want).abs() < 0.5, "{in_db}: {out_db} not {want}");
        }
    }

    #[test]
    fn how_fast_it_gives_and_recovers_is_read_to_a_few_ms() {
        for (attack, release) in [(10.0, 100.0), (50.0, 300.0)] {
            let burst = Burst::new(RATE, -40.0, -6.0);
            for late in [0, 700] {
                let back = made::each(&burst.sound(), || {
                    let (mut works, mut held) = (squeezes(attack, release), made::late(late));
                    Box::new(move |x| held(works(x)))
                });
                let read = burst.read(&back[0], late).unwrap();
                assert!((read.moved_db + 10.5).abs() < 0.3, "{}", read.moved_db);
                let (a, r) = (read.attack_ms.unwrap(), read.release_ms.unwrap());
                assert!((a - attack).abs() < 3.0, "{attack}: {a}");
                assert!((r - release).abs() < release * 0.05 + 3.0, "{release}: {r}");
            }
        }
    }

    #[test]
    fn the_loud_ringing_on_in_a_filter_is_not_taken_for_gain() {
        let burst = Burst::new(RATE, -40.0, -6.0);
        let back = made::each(&burst.sound(), || Box::new(made::lowpass(700.0, RATE)));
        let read = burst.read(&back[0], 0).unwrap();
        let (least, most) = read.gain_db[50..]
            .iter()
            .fold((f32::MAX, f32::MIN), |(a, b), g| (a.min(*g), b.max(*g)));
        assert!(most - least < 3.0, "{least} to {most}");
    }

    #[test]
    fn what_does_not_follow_the_level_has_no_times() {
        let burst = Burst::new(RATE, -40.0, -6.0);
        let read = burst.read(&burst.sound()[0], 0).unwrap();
        assert_eq!((read.attack_ms, read.release_ms), (None, None));
        assert!(read.gain_db.iter().all(|g| g.abs() < 0.1));
    }

    #[test]
    fn what_is_said_to_silence_is_heard() {
        let hush = Hush::new(RATE);
        assert_eq!(hush.read(&hush.sound()[0]).level_db, SILENCE_DB);
        let mut noise = made::noise(3);
        let back = made::each(&hush.sound(), || {
            let mut n = noise();
            Box::new(move |_| {
                n = -n;
                0.001 * n.signum() + 0.01
            })
        });
        let read = hush.read(&back[0]);
        assert!((read.standing - 0.01).abs() < 1e-6, "{read:?}");
        assert!((read.peak_db - amp_db(0.011)).abs() < 0.01, "{read:?}");
    }
}
