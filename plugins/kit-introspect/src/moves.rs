//! Each setting that was moved, and what that did.

use crate::found::hz;
use crate::trials::{Job, Readings, both};
use kit::look::{Look, Row};
use kit_probe::point_hz;
use std::collections::VecDeque;
use std::time::{Duration, Instant};

/// How many are kept.
pub const MOVES: usize = 60;
// Moves of one setting closer than this are one move of it.
const ONE_MOVE: Duration = Duration::from_millis(700);

/// What the tests said at one set of settings, for holding against
/// what they say at the next.
#[derive(Debug, Clone, PartialEq)]
pub struct Stand {
    pub gain_db: Vec<f32>,
    pub louder_db: f64,
    pub dirt_db: f64,
}

impl Stand {
    /// Once enough of them have been run.
    pub fn of(test: &Readings, now: Option<Job>) -> Option<Self> {
        if matches!(now, Some(Job::Sweep | Job::Tones | Job::Steps)) {
            return None;
        }
        Some(Self {
            gain_db: both(test.swept.as_ref()?),
            louder_db: test.louder_db()?,
            dirt_db: test.dirt_db()?,
        })
    }
}

/// What came of a move.
#[derive(Debug, Clone, PartialEq)]
pub struct Did {
    pub louder_db: f64,
    /// Where the tone changed the most, once the whole of it is held
    /// at one level, and by how much.
    pub most_db: f32,
    pub most_hz: f64,
    /// Everything that is not the note, against it: before and after.
    pub dirt_db: [f64; 2],
}

impl Did {
    pub fn between(was: &Stand, is: &Stand) -> Self {
        let moved = |k: usize| is.gain_db[k] - was.gain_db[k];
        let heard = 0..was.gain_db.len().min(is.gain_db.len());
        let mut all: Vec<f32> = heard.clone().map(moved).collect();
        all.sort_by(f32::total_cmp);
        let whole = all.get(all.len() / 2).copied().unwrap_or(0.0);
        let (most_db, most_hz) = heard
            .filter(|k| (25.0..18_000.0).contains(&point_hz(*k)))
            .map(|k| (moved(k) - whole, point_hz(k)))
            .max_by(|(a, _), (b, _)| a.abs().total_cmp(&b.abs()))
            .unwrap_or_default();
        Self {
            louder_db: is.louder_db - was.louder_db,
            most_db,
            most_hz,
            dirt_db: [was.dirt_db, is.dirt_db],
        }
    }

    pub fn said(&self) -> String {
        let mut parts = Vec::new();
        if self.louder_db.abs() >= 0.1 {
            parts.push(format!(
                "{:.1} dB {}",
                self.louder_db.abs(),
                if self.louder_db > 0.0 {
                    "louder"
                } else {
                    "quieter"
                }
            ));
        }
        if self.most_db.abs() >= 0.2 {
            parts.push(format!(
                "{:.1} dB {} at {}",
                self.most_db.abs(),
                if self.most_db > 0.0 { "more" } else { "less" },
                hz(self.most_hz)
            ));
        }
        let [was, is] = self.dirt_db.map(|db| db.max(-100.0));
        if (is - was).abs() >= 1.0 {
            parts.push(format!(
                "{:.0} dB {} distortion",
                (is - was).abs(),
                if is > was { "more" } else { "less" }
            ));
        }
        match parts.is_empty() {
            true => "No difference the tests can tell".into(),
            false => parts.join(", "),
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Moved {
    /// The instance whose setting it is, and the setting.
    pub uid: u64,
    pub who: String,
    pub key: String,
    pub title: String,
    /// From where to where, from 0 to 1, and as its own editor says it.
    pub from: f64,
    pub to: f64,
    pub from_said: String,
    pub to_said: String,
    /// The frame it ended at, as that instance counts, and when.
    pub at: u64,
    pub when: Instant,
    pub did: Option<Did>,
}

/// One instance's settings, listened to.
pub struct Listened {
    seen: u64,
    values: Vec<f64>,
}

impl Listened {
    pub fn new(look: &Look) -> Self {
        Self {
            seen: look.moved(),
            values: look.values(),
        }
    }
}

#[derive(Default)]
pub struct Moves {
    pub all: VecDeque<Moved>,
    stand: Option<Stand>,
}

impl Moves {
    /// Hears what has moved since the last time. `true` if anything.
    pub fn listen(
        &mut self,
        who: (u64, &str),
        look: &Look,
        rows: &[Row],
        of: &mut Listened,
    ) -> bool {
        let news = look.moves(of.seen);
        of.seen = look.moved();
        // The first it hears of a plugin that has not run yet.
        if of.values.is_empty() {
            of.values = look.values();
            return false;
        }
        let mut any = false;
        for step in news {
            let (Some(row), Some(value)) = (rows.get(step.row), of.values.get_mut(step.row)) else {
                continue;
            };
            let was = std::mem::replace(value, step.to);
            if was == step.to || row.meter {
                continue;
            }
            any = true;
            let now = Instant::now();
            let last = self.all.back_mut().filter(|last| {
                last.uid == who.0
                    && last.key == row.key
                    && last.did.is_none()
                    && now.duration_since(last.when) < ONE_MOVE
            });
            if let Some(last) = last {
                (last.to, last.at, last.when) = (step.to, step.at, now);
                last.to_said = row.text(step.to);
                continue;
            }
            if self.all.len() == MOVES {
                self.all.pop_front();
            }
            self.all.push_back(Moved {
                uid: who.0,
                who: who.1.to_string(),
                key: row.key.clone(),
                title: row.title.clone(),
                from: was,
                to: step.to,
                from_said: row.text(was),
                to_said: row.text(step.to),
                at: step.at,
                when: now,
                did: None,
            });
        }
        any
    }

    /// The tests have been run again, from `began` on, and say this:
    /// every move made before that had a part in it.
    pub fn stands(&mut self, stand: Stand, began: Instant) -> bool {
        let Some(was) = self.stand.replace(stand.clone()) else {
            return false;
        };
        let did = Did::between(&was, &stand);
        let mut any = false;
        for moved in self.all.iter_mut().filter(|m| m.did.is_none()) {
            if moved.when <= began {
                moved.did = Some(did.clone());
                any = true;
            }
        }
        any
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use kit_probe::{POINTS, point_of};

    fn stand(louder_db: f64, bump: f32, dirt_db: f64) -> Stand {
        let mut gain_db = vec![louder_db as f32; POINTS];
        gain_db[point_of(3000.0)] += bump;
        Stand {
            gain_db,
            louder_db,
            dirt_db,
        }
    }

    #[test]
    fn what_a_move_did_is_told_apart_from_how_loud_it_made_it() {
        let flat = stand(0.0, 0.0, -120.0);
        for (is, said) in [
            (stand(0.0, 0.0, -119.0), "No difference the tests can tell"),
            (stand(6.0, 0.0, -120.0), "6.0 dB louder"),
            (
                stand(-3.0, 4.0, -60.0),
                "3.0 dB quieter, 4.0 dB more at 3.0 kHz, 40 dB more distortion",
            ),
        ] {
            assert_eq!(Did::between(&flat, &is).said(), said);
        }
    }

    #[test]
    fn only_moves_made_before_the_tests_began_are_put_down_to_them() {
        let mut moves = Moves::default();
        let began = Instant::now();
        assert!(!moves.stands(stand(0.0, 0.0, -120.0), began));
        let moved = |when| Moved {
            uid: 1,
            who: "Undertow".into(),
            key: "drive".into(),
            title: "Drive".into(),
            from: 0.0,
            to: 1.0,
            from_said: "0 dB".into(),
            to_said: "24 dB".into(),
            at: 0,
            when,
            did: None,
        };
        moves.all.push_back(moved(began));
        moves.all.push_back(moved(began + Duration::from_secs(9)));
        assert!(moves.stands(stand(1.0, 0.0, -120.0), began + Duration::from_secs(1)));
        assert!(moves.all[0].did.is_some());
        assert!(moves.all[1].did.is_none());
    }
}
