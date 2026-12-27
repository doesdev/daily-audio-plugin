//! What is usual at each place in the bar, and the gain that follows
//! from what is not. Force of Habit was the first on it; `kit::round`
//! says where in the round a block stands.
//!
//! A round (a beat, a bar, a few bars) is cut into cells, and each
//! keeps the level usually heard there, in dB. The level now is read
//! once a tick, a millisecond, and held against its own cell. Two
//! things keep that from being a nonsense on a played part:
//!
//! - Nobody lands twice on the same sample. Both the level now and the
//!   level usual are the loudest within a little of the moment, so a
//!   hit is a flat top and not an edge, and the level now is only
//!   louder or softer than usual if it is outside everything usual
//!   within Slack of it.
//! - A hit where there is never one, or none where there always is,
//!   is not the usual hit played too loud or too soft. Past
//!   `STRANGE`, or where no hit usually starts, it is another thing,
//!   and is not treated as the usual hit.
//!
//! One stray teaches nothing. What is well off the usual level is
//! learned from only when it comes twice running, the same way, which
//! is the part having changed and not the player having slipped.
//!
//! When a hit usually lands is kept as well, for each hit by itself and
//! finer than a cell, so that one can be told to be early or late
//! (`hits`). Nothing is moved by it: it is there to be shown.

/// How many cells a round is cut into.
pub const CELLS: usize = 2048;
/// How many columns the picture draws a round in.
pub const COLUMNS: usize = 96;
/// Nothing under this is told apart from silence, in dB.
pub const FLOOR_DB: f32 = -60.0;
/// The most Slack, in ticks of a millisecond.
pub const MOST_SLACK: usize = 12;
// How long before a hit, however early in its Slack, the gain for it
// is known, so that Ease has time to bring it there.
const LEAD: usize = 8;
/// How far ahead the gain is worked out, in ticks. It is how late the
/// sound is.
pub const AHEAD: usize = MOST_SLACK * 2 + LEAD;
/// How far from usual a hit may be and be the usual hit still, whole
/// at the first and not at all at the second, in dB.
pub const STRANGE: (f32, f32) = (8.0, 13.0);
// A level this far from usual, in dB, is learned from when it comes
// twice and not once.
const STRAY_DB: f32 = 3.0;
// A rise of this much within this many ticks is a new hit.
const STRUCK_DB: f32 = 3.0;
const STRUCK: usize = 4;
// And a rise of this much in what is usual is a hit that usually
// starts there.
const STARTS_DB: f32 = 1.5;
// Ticks kept: as far ahead as it looks and as far back.
const KEPT: usize = AHEAD * 2 + 1;
// What is loaded counts as having been heard this many times.
const LOADED: u8 = 4;

/// How many hits of a round are told from one another.
pub const HITS: usize = 64;
/// How early or late a hit may be and be the usual one, in ticks.
pub const MOST_LATE: f32 = 40.0;
// A hit is a rise over all of this many ticks before it, which is
// longer than a low note takes from one of its peaks to the next.
const QUIET: usize = 14;
// That stretch ends this long before the hit, so that a bowed or a
// plucked note, which takes a while to be there, is one too.
const COMING: usize = 8;
// And the next one is no sooner after it than this, in ticks.
const APART: f64 = 25.0;
// Off by more than this, in ticks, it is learned from when it comes
// twice and not once.
const SLIPPED: f32 = 12.0;

// A hit there usually is: where, in cells, how many rounds that was
// learned from, how many it has now been missing for, which way it
// slipped the last time if it did, and how late it was then, in ticks,
// once that can be said.
#[derive(Clone, Copy)]
struct Hit {
    at: f64,
    rounds: u8,
    missing: u8,
    slipped: i8,
    late: Option<f32>,
}

const NO_HIT: Hit = Hit {
    at: 0.0,
    rounds: 0,
    missing: 0,
    slipped: 0,
    late: None,
};

/// What to do about what is not usual.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Asked {
    /// How much of what is over the usual level is taken off, -1 to 1:
    /// under nought it is added to.
    pub tame: f32,
    /// How much of what is under it is put on, -1 to 1.
    pub lift: f32,
    /// The most the gain moves either way, in dB.
    pub range: f32,
    /// How much of Tame a hit gets where there usually is none.
    pub new_hits: f32,
    /// How many rounds it looks back over.
    pub memory: u8,
    /// How early or late a hit may be, in ticks.
    pub slack: usize,
    /// Learning no more, but for places not heard yet.
    pub kept: bool,
}

pub struct Habit {
    // The level usual at each cell, how many rounds it was learned
    // from (none: not heard yet), and which way it strayed from that
    // the last time round, if it did.
    usual: Box<[f32; CELLS]>,
    rounds: Box<[u8; CELLS]>,
    strayed: Box<[i8; CELLS]>,
    // This round as it goes, learned from half a round later.
    now: Box<[f32; CELLS]>,
    known: usize,
    // The last levels, a tick apart, the newest at `newest`.
    levels: [f32; KEPT],
    newest: usize,
    cell: Option<usize>,
    // How long a round is, in quarter notes: what is learned belongs
    // to it.
    beats: f64,
    // The furthest from usual since the last hit, and the levels it
    // stood at over the last few ticks.
    furthest: f32,
    before: [f32; STRUCK],
    // Whether this hit is one where none usually starts.
    new: bool,
    changed: bool,
    // How far back and on of a moment the level usual was read from,
    // in cells, when it was last.
    read: (usize, usize),
    // The hits there usually are, the first `many` of them, and how
    // many ticks ago the last one there was landed.
    hits: Box<[Hit; HITS]>,
    many: usize,
    since: f64,
    // How far under all that is usual near it the moment last
    // answered for was, in dB, and whether a hit usually begins near it.
    under: f32,
    starting: bool,
    // What the picture shows: each column's level and gain this time.
    pub shown: [(f32, f32); COLUMNS],
}

fn smoothstep((from, to): (f32, f32), x: f32) -> f32 {
    let t = ((x - from) / (to - from)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// The gain for a moment `off` dB from usual, where the furthest from
/// usual this hit has been is `furthest`. The page works it out too
/// (its `ui/round.js`).
pub fn gain_db(off: f32, furthest: f32, asked: &Asked) -> f32 {
    let same = 1.0 - smoothstep(STRANGE, furthest.abs().max(off.abs()));
    let gain = match off > 0.0 {
        true => -off * asked.tame * (same + (1.0 - same) * asked.new_hits),
        false => -off * asked.lift * same,
    };
    gain.clamp(-asked.range, asked.range)
}

impl Habit {
    pub fn new() -> Self {
        Self {
            usual: Box::new([FLOOR_DB; CELLS]),
            rounds: Box::new([0; CELLS]),
            strayed: Box::new([0; CELLS]),
            now: Box::new([f32::NAN; CELLS]),
            known: 0,
            levels: [FLOOR_DB; KEPT],
            newest: 0,
            cell: None,
            beats: 0.0,
            furthest: 0.0,
            before: [FLOOR_DB; STRUCK],
            new: false,
            changed: false,
            read: (0, 0),
            hits: Box::new([NO_HIT; HITS]),
            many: 0,
            since: f64::MAX,
            under: 0.0,
            starting: false,
            shown: [(FLOOR_DB, 0.0); COLUMNS],
        }
    }

    /// Forgets the sound but not what was learned of it.
    pub fn rest(&mut self) {
        self.levels.fill(FLOOR_DB);
        self.now.fill(f32::NAN);
        self.cell = None;
        (self.furthest, self.before, self.new) = (0.0, [FLOOR_DB; STRUCK], false);
        self.since = f64::MAX;
        (self.under, self.starting) = (0.0, false);
    }

    pub fn forget(&mut self) {
        self.rest();
        self.usual.fill(FLOOR_DB);
        self.rounds.fill(0);
        self.strayed.fill(0);
        (self.known, self.many) = (0, 0);
        self.changed = false;
        self.shown.fill((FLOOR_DB, 0.0));
    }

    /// Whether anything has been learned at all.
    pub fn any(&self) -> bool {
        self.known > 0
    }

    /// Whether what was learned is of a round of another length than
    /// `beats`.
    pub fn is_of_another(&self, beats: f64) -> bool {
        self.any() && (beats - self.beats).abs() > 1e-6
    }

    /// How long the round that was learned is, in quarter notes.
    pub fn beats(&self) -> f64 {
        self.beats
    }

    /// Whether more has been learned since this was last asked.
    pub fn take_changed(&mut self) -> bool {
        std::mem::take(&mut self.changed)
    }

    /// How far under all that is usual within Slack of it the moment
    /// last answered for was, in dB: nought where it was as loud as
    /// usual or louder, where nothing has been heard yet, and while
    /// the song is stopped. A hit left out reads as how loud it
    /// usually is over what is there in its place, whatever `Asked`
    /// says, since a gain is not what it is for: Understudy plays
    /// something in the hit's place by it.
    pub fn under(&self) -> f32 {
        self.under
    }

    /// Whether a hit usually begins within Slack of the moment last
    /// answered for: false where nothing has been heard yet and while
    /// the song is stopped. So that something played in a hit's place
    /// begins where the hit would have, and not partway down its tail
    /// because what else is played there has died away first.
    pub fn starting(&self) -> bool {
        self.starting
    }

    /// How many rounds have been learned from where it is now.
    pub fn rounds_here(&self) -> u8 {
        self.cell.map_or(0, |cell| self.rounds[cell])
    }

    /// The hits there usually are, each with where in the round it is,
    /// from nought to one, and how late it was the last time it came, in
    /// ticks (under nought, early), once it has come before.
    pub fn hits(&self) -> impl Iterator<Item = (f64, Option<f32>)> + '_ {
        self.hits[..self.many]
            .iter()
            .map(|hit| (hit.at / CELLS as f64, hit.late))
    }

    // Whether a hit lands at the moment now leaving: it stands over
    // all that was there for a while a little before it.
    fn lands(&self) -> bool {
        let ago = |ago: usize| self.levels[(self.newest + KEPT - ago) % KEPT];
        let before = (COMING..COMING + QUIET)
            .map(|k| ago(AHEAD + k))
            .fold(FLOOR_DB, f32::max);
        ago(AHEAD) > before + STRUCK_DB * 2.0
    }

    // One landed `at` cells into the round, with `per` cells to a tick.
    fn landed(&mut self, at: f64, per: f64, asked: &Asked) {
        // How far on from `from` the moment `at` is, the short way round.
        let from = |from: f64| {
            let half = CELLS as f64 / 2.0;
            (at - from + half).rem_euclid(CELLS as f64) - half
        };
        let near = self.hits[..self.many]
            .iter_mut()
            .map(|hit| ((from(hit.at) / per) as f32, hit))
            .min_by(|(a, _), (b, _)| a.abs().total_cmp(&b.abs()))
            .filter(|(late, _)| late.abs() <= MOST_LATE);
        let Some((late, hit)) = near else {
            if self.many < HITS {
                self.hits[self.many] = Hit {
                    at,
                    rounds: 1,
                    ..NO_HIT
                };
                self.many += 1;
            }
            return;
        };
        (hit.late, hit.missing) = (Some(late), 0);
        let slipped = match late.abs() > SLIPPED {
            true => late.signum() as i8,
            false => 0,
        };
        let again = slipped == std::mem::replace(&mut hit.slipped, slipped);
        if asked.kept || (slipped != 0 && !again) {
            return;
        }
        hit.rounds = hit.rounds.saturating_add(1).min(asked.memory.max(1));
        let moved = late as f64 * per / hit.rounds as f64;
        hit.at = (hit.at + moved).rem_euclid(CELLS as f64);
    }

    // A round has gone by: a hit that has not come for as many as
    // Memory looks back over is not usual any more.
    fn went_round(&mut self, asked: &Asked) {
        let mut kept = 0;
        for k in 0..self.many {
            let mut hit = self.hits[k];
            hit.missing = hit.missing.saturating_add(1);
            // Nothing is said of one that did not come.
            if hit.missing > 1 {
                hit.late = None;
            }
            if asked.kept || hit.missing <= asked.memory.max(2) {
                self.hits[kept] = hit;
                kept += 1;
            }
        }
        self.many = kept;
    }

    /// The level usual in a column of the picture, if it is known.
    /// What is kept is the loudest near each moment, so a hit stands
    /// in it from before it starts: here that is taken off again, by
    /// the least of what is kept near the moment, and a hit stands
    /// where it is heard. A few cells of each column do.
    pub fn usual_in(&self, column: usize) -> Option<f32> {
        let (back, on) = self.read;
        let stride = ((back + on) / 12).max(1);
        let first = column * CELLS / COLUMNS;
        (first..first + CELLS / COLUMNS)
            .step_by(CELLS / COLUMNS / 4)
            .filter(|cell| self.rounds[*cell] > 0)
            .map(|cell| {
                (0..=back + on)
                    .step_by(stride)
                    .map(|k| self.usual[(cell + CELLS + k - on) % CELLS])
                    .fold(self.usual[cell], f32::min)
            })
            .reduce(f32::max)
    }

    /// What was learned, a byte a cell in half decibels: nought for a
    /// cell not heard yet.
    pub fn write(&self, into: &mut [u8]) {
        for (cell, byte) in into.iter_mut().enumerate().take(CELLS) {
            *byte = match self.rounds[cell] {
                0 => 0,
                _ => ((self.usual[cell] + 100.0) * 2.0 + 1.0)
                    .round()
                    .clamp(1.0, 255.0) as u8,
            };
        }
    }

    /// Takes up what `write` wrote, for a round of `beats`.
    pub fn read(&mut self, beats: f64, bytes: &[u8]) {
        self.forget();
        self.beats = beats;
        for (cell, byte) in bytes.iter().enumerate().take(CELLS) {
            if *byte > 0 {
                self.usual[cell] = ((*byte as f32 - 1.0) / 2.0 - 100.0).max(FLOOR_DB);
                self.rounds[cell] = LOADED;
                self.known += 1;
            }
        }
    }

    // The loudest from `back` ticks before the moment that is leaving
    // to `on` ticks after it.
    fn loudest(&self, back: usize, on: usize) -> f32 {
        (AHEAD - on..=AHEAD + back)
            .map(|ago| self.levels[(self.newest + KEPT - ago) % KEPT])
            .fold(FLOOR_DB, f32::max)
    }

    fn learn(&mut self, cell: usize, asked: &Asked) {
        let level = std::mem::replace(&mut self.now[cell], f32::NAN);
        let rounds = self.rounds[cell];
        if level.is_nan() || (asked.kept && rounds > 0) {
            return;
        }
        self.changed = true;
        if rounds == 0 {
            (self.usual[cell], self.rounds[cell]) = (level, 1);
            self.known += 1;
            return;
        }
        let off = level - self.usual[cell];
        let strays = match off.abs() > STRAY_DB {
            true => off.signum() as i8,
            false => 0,
        };
        let again = strays == self.strayed[cell];
        self.strayed[cell] = strays;
        if strays != 0 && !again {
            return;
        }
        if off.abs() > STRANGE.1 {
            // Another thing altogether, twice: this is the pattern now.
            (self.usual[cell], self.rounds[cell]) = (level, 1);
            self.strayed[cell] = 0;
            return;
        }
        let rounds = rounds.saturating_add(1).min(asked.memory.max(1));
        self.usual[cell] += off / rounds as f32;
        self.rounds[cell] = rounds;
    }

    // Writes the level now down at `to` and every cell since the last
    // tick's, and learns from what was written half a round ago.
    fn pass(&mut self, to: usize, level: f32, asked: &Asked) {
        let from = self.cell.unwrap_or(to);
        let on = (to + CELLS - from) % CELLS;
        // Further than a quarter of a round in a tick is a jump.
        let (from, on) = match on > CELLS / 4 {
            true => (to, 0),
            false => (from, on),
        };
        if on == 0 {
            self.now[to] = self.now[to].max(level);
        }
        for step in 1..=on {
            let cell = (from + step) % CELLS;
            self.now[cell] = level;
            self.learn((cell + CELLS / 2) % CELLS, asked);
        }
        self.cell = Some(to);
    }

    // How far `level` is outside all that is usual within `reach`
    // cells of `cell`; nothing for a place not heard yet.
    fn off(&self, cell: usize, level: f32, reach: usize) -> Option<f32> {
        (self.rounds[cell] > 0).then(|| {
            let near = (0..=reach * 2)
                .map(|k| (cell + CELLS + k - reach) % CELLS)
                .filter(|at| self.rounds[*at] > 0);
            let (low, high) = near.fold((f32::MAX, f32::MIN), |(low, high), at| {
                (low.min(self.usual[at]), high.max(self.usual[at]))
            });
            level - level.clamp(low, high)
        })
    }

    // Whether what is usual rises anywhere within `reach` cells of
    // `cell`: whether a hit usually starts about there.
    fn starts(&self, cell: usize, reach: usize) -> bool {
        (0..=reach * 2)
            .map(|k| (cell + CELLS + k - reach) % CELLS)
            .filter(|at| self.rounds[*at] > 0)
            .scan(f32::MAX, |low, at| {
                *low = low.min(self.usual[at]);
                Some(self.usual[at] - *low)
            })
            .any(|rise| rise >= STARTS_DB)
    }

    /// One tick: `level` is the loudest of the newest, in dB, and the
    /// moment now leaving is `at` of the way round (nothing while the
    /// song is stopped) in a round of `beats` quarter notes that goes
    /// by in `ticks`. Gives the gain for it, in dB.
    pub fn next(
        &mut self,
        level: f32,
        at: Option<f64>,
        beats: f64,
        ticks: f64,
        asked: &Asked,
    ) -> f32 {
        self.newest = (self.newest + 1) % KEPT;
        self.levels[self.newest] = level.max(FLOOR_DB);
        (self.under, self.starting) = (0.0, false);
        let Some(at) = at else {
            self.cell = None;
            return 0.0;
        };
        if (beats - self.beats).abs() > 1e-6 {
            // Another length of round: what was learned is of no use,
            // and if it is kept it waits until its own comes back.
            if asked.kept && self.any() {
                self.cell = None;
                return 0.0;
            }
            let (levels, newest) = (self.levels, self.newest);
            self.forget();
            (self.levels, self.newest, self.beats) = (levels, newest, beats);
        }
        let cell = ((at * CELLS as f64) as usize).min(CELLS - 1);
        let slack = asked.slack.min(MOST_SLACK);
        let level = self.loudest(slack * 2, slack * 2 + LEAD);
        // The end of a round, and not a jump back in the song.
        if self
            .cell
            .is_some_and(|was| was > CELLS * 3 / 4 && cell < CELLS / 4)
        {
            self.went_round(asked);
        }
        self.since += 1.0;
        if self.since >= APART && self.lands() {
            self.since = 0.0;
            self.landed(at * CELLS as f64, CELLS as f64 / ticks, asked);
        }
        let cells = |ticks_of: usize| ticks_of as f64 / ticks * CELLS as f64;
        let reach = cells(slack).ceil() as usize;
        self.read = (
            (cells(slack * 2) as usize).min(CELLS / 4),
            (cells(slack * 2 + LEAD) as usize).min(CELLS / 4),
        );
        let reach = reach.clamp(1, CELLS / 8);
        let off = self.off(cell, level, reach);
        self.under = off.map_or(0.0, |off| (-off).max(0.0));
        // As wide as a hit is looked for as new, below.
        self.starting = self.rounds[cell] > 0 && self.starts(cell, reach + 2 + reach / 4);
        let before = self.before.iter().copied().fold(level, f32::min);
        if level > before + STRUCK_DB {
            self.furthest = 0.0;
            // A little wider than Slack, so that an edge on its border
            // is not missed.
            self.new = !self.starts(cell, reach + 2 + reach / 4);
        }
        self.before.rotate_right(1);
        self.before[0] = level;
        let gain = off.map_or(0.0, |off| {
            let same_way = off * self.furthest >= 0.0 && off.abs() >= 0.5;
            let was = if same_way { self.furthest } else { 0.0 };
            self.furthest = if off.abs() > was.abs() { off } else { was };
            // Slack gives a hit dying away the benefit of the doubt: a
            // moment earlier it was usually louder. Once it is known
            // how far off this hit is, that is not asked again, and
            // the whole of it is moved alike.
            let plain = level - self.usual[cell];
            let off = plain.clamp(off.min(self.furthest), off.max(self.furthest));
            let furthest = match self.new && off > 0.0 {
                true => STRANGE.1,
                false => self.furthest,
            };
            gain_db(off, furthest, asked)
        });
        self.show(cell, self.loudest(0, 0), gain);
        self.pass(cell, level, asked);
        gain
    }

    fn show(&mut self, cell: usize, level: f32, gain: f32) {
        let column = cell * COLUMNS / CELLS;
        let was = self.cell.map(|cell| cell * COLUMNS / CELLS);
        let shown = &mut self.shown[column];
        if was != Some(column) || level > shown.0 {
            *shown = (level, gain);
        }
    }
}

impl Default for Habit {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // A round of two seconds, a tick a millisecond.
    const TICKS: usize = 2_000;

    fn asked() -> Asked {
        Asked {
            tame: 1.0,
            lift: 1.0,
            range: 60.0,
            new_hits: 0.0,
            memory: 4,
            slack: 8,
            kept: false,
        }
    }

    // A hit at each tick in `hits`, at its level in dB, falling 0.2 dB
    // a tick from there.
    fn level(tick: usize, hits: &[(usize, f32)]) -> f32 {
        hits.iter()
            .filter(|(at, _)| tick >= *at)
            .map(|(at, db)| db - 0.2 * (tick - at) as f32)
            .fold(FLOOR_DB, f32::max)
    }

    // Plays `rounds` rounds of `hits` and then one of `last`, and gives
    // the gains of that one.
    fn play(
        habit: &mut Habit,
        rounds: usize,
        hits: &[(usize, f32)],
        last: &[(usize, f32)],
        asked: &Asked,
    ) -> Vec<f32> {
        for _ in 0..rounds {
            for tick in 0..TICKS {
                habit.next(
                    level(tick, hits),
                    Some(tick as f64 / TICKS as f64),
                    4.0,
                    TICKS as f64,
                    asked,
                );
            }
        }
        (0..TICKS)
            .map(|tick| {
                habit.next(
                    level(tick, last),
                    Some(tick as f64 / TICKS as f64),
                    4.0,
                    TICKS as f64,
                    asked,
                )
            })
            .collect()
    }

    const BEAT: [(usize, f32); 4] = [(0, -6.0), (500, -12.0), (1_000, -6.0), (1_500, -12.0)];

    fn most(gains: &[f32]) -> f32 {
        gains
            .iter()
            .copied()
            .fold(0.0, |a, b| if b.abs() > a.abs() { b } else { a })
    }

    #[test]
    fn a_place_heard_for_the_first_time_is_not_moved() {
        let gains = play(&mut Habit::new(), 0, &BEAT, &BEAT, &asked());
        assert_eq!(most(&gains), 0.0);
    }

    #[test]
    fn a_part_played_as_it_always_is_is_left_alone() {
        let gains = play(&mut Habit::new(), 4, &BEAT, &BEAT, &asked());
        assert!(most(&gains).abs() < 0.5, "moved by {}", most(&gains));
    }

    #[test]
    fn a_hit_louder_than_its_place_usually_is_is_told_how_far() {
        let mut louder = BEAT;
        louder[1].1 = -6.0;
        let gains = play(&mut Habit::new(), 4, &BEAT, &louder, &asked());
        let moved = most(&gains);
        assert!((moved + 6.0).abs() < 1.0, "moved by {moved}");
    }

    #[test]
    fn a_quiet_beat_is_held_to_its_own_place_and_not_to_the_loud_one() {
        // The second beat is always 6 dB under the first: as played,
        // neither is moved, though one is far softer.
        let gains = play(&mut Habit::new(), 4, &BEAT, &BEAT, &asked());
        let second = &gains[400..900];
        assert!(most(second).abs() < 0.5, "moved by {}", most(second));
    }

    #[test]
    fn a_hit_where_there_usually_is_none_gets_only_its_share() {
        let mut fill = BEAT.to_vec();
        fill.push((1_250, -6.0));
        for (share, want) in [(0.0, 0.0), (1.0, -1.0)] {
            let asked = Asked {
                new_hits: share,
                ..asked()
            };
            let gains = play(&mut Habit::new(), 4, &BEAT, &fill, &asked);
            let moved = most(&gains[1_150..1_450]);
            match want < 0.0 {
                true => assert!(moved < -20.0, "at {share}: moved by {moved}"),
                false => assert!(moved.abs() < 0.5, "at {share}: moved by {moved}"),
            }
        }
    }

    // How late each hit of a round was said to be, once it was over.
    fn lateness(rounds: usize, last: &[(usize, f32)], asked: &Asked) -> Vec<Option<f32>> {
        let mut habit = Habit::new();
        play(&mut habit, rounds, &BEAT, last, asked);
        let mut late: Vec<_> = habit.hits().collect();
        late.sort_by(|a, b| a.0.total_cmp(&b.0));
        late.into_iter().map(|(_, late)| late).collect()
    }

    #[test]
    fn a_hit_is_told_to_be_early_or_late_to_a_millisecond_whatever_its_level() {
        for (slipped, level) in [(9i32, -12.0), (-7, -12.0), (22, -20.0), (-30, -6.0)] {
            let mut last = BEAT;
            last[1] = ((500 + slipped) as usize, level);
            let late = lateness(4, &last, &asked());
            assert_eq!(late.len(), 4);
            let said = late[1].expect("it has come before");
            assert!((said - slipped as f32).abs() <= 1.0, "{slipped}: {said}");
            for k in [0, 2, 3] {
                let said = late[k].expect("it has come before");
                assert!(said.abs() <= 1.0, "hit {k}: {said}");
            }
        }
    }

    #[test]
    fn a_note_that_takes_a_while_to_be_there_is_told_as_well() {
        // Up over 15 ms, out of the end of the one before it.
        let bowed = |tick: usize, at: usize| {
            let up = (tick as f32 - at as f32) / 15.0;
            let tail = -8.0 - 0.04 * tick as f32;
            tail.max(FLOOR_DB + 50.0 * up.clamp(0.0, 1.0))
        };
        let mut habit = Habit::new();
        for round in 0..5 {
            let at = if round == 4 { 1_010 } else { 1_000 };
            for tick in 0..TICKS {
                let place = Some(tick as f64 / TICKS as f64);
                habit.next(bowed(tick, at), place, 4.0, TICKS as f64, &asked());
            }
        }
        let late: Vec<_> = habit
            .hits()
            .filter(|(at, _)| *at > 0.4 && *at < 0.6)
            .collect();
        assert_eq!(late.len(), 1, "{late:?}");
        let said = late[0].1.expect("it has come before");
        assert!((said - 10.0).abs() <= 1.0, "{said}");
    }

    #[test]
    fn nothing_is_said_of_a_hit_that_came_once_or_did_not_come() {
        assert!(lateness(0, &BEAT, &asked()).iter().all(Option::is_none));
        let mut habit = Habit::new();
        play(&mut habit, 4, &BEAT, &BEAT, &asked());
        play(&mut habit, 1, &BEAT[..2], &BEAT[..2], &asked());
        let said: Vec<_> = habit.hits().filter(|(at, _)| *at > 0.45).collect();
        assert!(said.iter().all(|(_, late)| late.is_none()), "{said:?}");
        // And in time it is no hit of this part's.
        play(&mut habit, 5, &BEAT[..2], &BEAT[..2], &asked());
        assert_eq!(habit.hits().count(), 2);
    }

    #[test]
    fn where_a_hit_usually_lands_is_learned_and_one_slip_teaches_nothing() {
        let mut slipped = BEAT;
        slipped[1].0 = 530;
        let mut habit = Habit::new();
        play(&mut habit, 4, &BEAT, &slipped, &asked());
        play(&mut habit, 0, &BEAT, &BEAT, &asked());
        let second = |habit: &Habit| {
            let mut hits: Vec<_> = habit.hits().collect();
            hits.sort_by(|a, b| a.0.total_cmp(&b.0));
            hits[1].1.expect("it has come before")
        };
        assert!(second(&habit).abs() <= 1.0, "{}", second(&habit));
        // Played there from now on, that is where it goes.
        play(&mut habit, 12, &slipped, &slipped, &asked());
        assert!(second(&habit).abs() <= 1.5, "{}", second(&habit));
        // Kept, it stays where it was put.
        let kept = Asked {
            kept: true,
            ..asked()
        };
        play(&mut habit, 6, &BEAT, &BEAT, &kept);
        assert!((second(&habit) + 30.0).abs() <= 2.0, "{}", second(&habit));
    }

    #[test]
    fn a_hit_is_as_late_at_any_tempo_and_as_the_tempo_moves() {
        // The same place in the round, with the round getting shorter:
        // 9 ms late is 9 ms late in each.
        let song: Vec<(f32, f64, f64)> = (0..8usize)
            .flat_map(|round| {
                let ticks = 2_000 - round * 60;
                let late = if round == 7 { 9 } else { 0 };
                let hits = [(0, -6.0), (ticks / 2 + late, -9.0)];
                (0..ticks).map(move |tick| {
                    let at = tick as f64 / ticks as f64;
                    (level(tick, &hits), at, ticks as f64)
                })
            })
            .collect();
        let mut habit = Habit::new();
        for k in 0..song.len() {
            // Where the song is, is said of the moment that leaves.
            let (_, at, ticks) = song[k.saturating_sub(AHEAD)];
            habit.next(song[k].0, Some(at), 4.0, ticks, &asked());
        }
        let said: Vec<_> = habit.hits().map(|(_, late)| late).collect();
        assert_eq!(said.len(), 2);
        let late = said[1].expect("it has come before");
        assert!((late - 9.0).abs() <= 1.5, "{late}");
    }

    #[test]
    fn what_is_learned_is_written_and_read_back_to_half_a_decibel() {
        let mut habit = Habit::new();
        play(&mut habit, 3, &BEAT, &BEAT, &asked());
        let mut bytes = vec![0u8; CELLS];
        habit.write(&mut bytes);
        let mut again = Habit::new();
        again.read(4.0, &bytes);
        assert!(again.any() && !again.is_of_another(4.0));
        let mut back = vec![0u8; CELLS];
        again.write(&mut back);
        assert_eq!(bytes, back);
        assert!(bytes.iter().any(|b| *b > 0));
    }

    fn deepest(x: &[f32]) -> f32 {
        x.iter().copied().fold(0.0, f32::max)
    }

    #[test]
    fn a_hit_left_out_is_told_how_far_under_its_place_it_is() {
        let left_out = [BEAT[0], BEAT[2], BEAT[3]];
        let mut habit = Habit::new();
        play(&mut habit, 4, &BEAT, &BEAT, &asked());
        let under = unders_after(&mut habit, &left_out);
        // The second beat is usually at -12 and there is nothing.
        let at = deepest(&under[480..560]);
        assert!(at > 40.0, "under by {at}");
        // And the beats that were played are not under at all.
        let rest = deepest(&under[0..300]).max(deepest(&under[1_000..1_300]));
        assert!(rest < 0.5, "the beats played are under by {rest}");
    }

    #[test]
    fn a_hit_played_softer_is_told_by_how_much() {
        let mut softer = BEAT;
        softer[1].1 = -18.0;
        let mut habit = Habit::new();
        play(&mut habit, 4, &BEAT, &BEAT, &asked());
        let under = unders_after(&mut habit, &softer);
        let at = deepest(&under[480..600]);
        assert!((at - 6.0).abs() < 1.0, "under by {at}");
    }

    #[test]
    fn a_hit_usually_begins_near_its_place_and_not_down_its_tail() {
        let mut habit = Habit::new();
        play(&mut habit, 4, &BEAT, &BEAT, &asked());
        let starting: Vec<bool> = (0..TICKS)
            .map(|tick| {
                habit.next(
                    level(tick, &BEAT),
                    Some(tick as f64 / TICKS as f64),
                    4.0,
                    TICKS as f64,
                    &asked(),
                );
                habit.starting()
            })
            .collect();
        // The second beat begins at 500: within Slack of it, a hit
        // begins; 60 ticks down its tail, none does.
        assert!(starting[498..=508].iter().all(|s| *s), "at the hit");
        assert!(!starting[560], "down its tail");
        assert!(!starting[800], "between the hits");
        habit.next(FLOOR_DB, None, 4.0, TICKS as f64, &asked());
        assert!(!habit.starting(), "the song stopped");
        assert!(!Habit::new().starting(), "nothing heard yet");
    }

    #[test]
    fn nothing_is_under_where_nothing_has_been_heard_or_the_song_is_stopped() {
        let mut habit = Habit::new();
        let under = unders_after(&mut habit, &[]);
        assert_eq!(deepest(&under), 0.0, "a place not heard yet");
        play(&mut habit, 4, &BEAT, &BEAT, &asked());
        habit.next(FLOOR_DB, None, 4.0, TICKS as f64, &asked());
        assert_eq!(habit.under(), 0.0, "the song stopped");
    }

    // One round of `last` after whatever `habit` has heard, and how far
    // under its habit each tick of it was.
    fn unders_after(habit: &mut Habit, last: &[(usize, f32)]) -> Vec<f32> {
        (0..TICKS)
            .map(|tick| {
                habit.next(
                    level(tick, last),
                    Some(tick as f64 / TICKS as f64),
                    4.0,
                    TICKS as f64,
                    &asked(),
                );
                habit.under()
            })
            .collect()
    }

    #[test]
    fn a_round_of_another_length_starts_again() {
        let mut habit = Habit::new();
        play(&mut habit, 3, &BEAT, &BEAT, &asked());
        assert!(habit.is_of_another(8.0));
        let gain = habit.next(-6.0, Some(0.1), 8.0, TICKS as f64, &asked());
        assert_eq!(gain, 0.0);
        assert_eq!(habit.beats(), 8.0);
    }
}
