//! Tests: sounds of our own put through what is looked at, and what
//! came back read.
//!
//! One of our plugins is asked to try them on a copy of itself, which
//! nobody hears, and a chain of nothing but ours has each try what the
//! one before it gave back. A chain with anyone else's in it cannot be
//! copied: there the Kit Send at its head plays them in place of its track,
//! out loud, and only when asked.

use crate::live::Live;
use crate::mine::Mine;
use kit::look::{Answer, Look, TRIAL};
use kit_probe::{
    Burst, Bursted, Hush, Hushed, POINTS, Pair, Paired, Scan, Scanned, Shape, Stepped, Steps,
    Stereo, Sweep, Swept, Tone, Tones, db_amp, find_late, find_whole,
};
use std::collections::VecDeque;
use std::sync::Arc;
use std::time::{Duration, Instant};

/// The block sizes a copy is timed at.
pub const BLOCKS: [usize; 7] = [512, 32, 64, 128, 256, 1024, 2048];
/// The block every other test is run at.
const BLOCK: usize = 512;
/// How many places of a setting are tried.
pub const FAN: usize = 5;
// How long to wait for a host that has stopped before giving up.
const STUCK: Duration = Duration::from_secs(3);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Job {
    Sweep,
    Tones,
    Pair,
    Steps,
    Burst,
    Hush,
    /// The sweep again, as a render would have it.
    Rendered,
    Block(usize),
    /// The sweep with one setting at one of `FAN` places.
    Fan(usize, usize),
    /// The sweep again at one of `MAP` levels.
    Level(usize),
    /// Every pitch that comes out for every one that goes in.
    Scan,
    /// A sound of the person's own.
    Mine,
}

/// The tests that take longest, each run only while its picture is
/// looked at.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Deep {
    /// Each harmonic by pitch and by level.
    Map,
    Scan,
}

/// How many levels a map is made at, and each of them, in dB.
pub const MAP: usize = 11;
pub fn map_db(k: usize) -> f64 {
    6.0 * k as f64 - 60.0
}
/// How many steps of pitch it has.
pub const STEPS: usize = 60;

/// Everything there is to try on a copy, the quickest to tell first.
pub fn all() -> Vec<Job> {
    [
        Job::Sweep,
        Job::Tones,
        Job::Steps,
        Job::Pair,
        Job::Burst,
        Job::Hush,
        Job::Rendered,
    ]
    .into_iter()
    .chain(BLOCKS.map(Job::Block))
    .collect()
}

/// And what is worth sitting through out loud.
pub const ALOUD: [Job; 5] = [Job::Sweep, Job::Tones, Job::Steps, Job::Pair, Job::Burst];

impl Job {
    pub fn title(self) -> &'static str {
        match self {
            Job::Sweep => "A glide",
            Job::Tones => "Single notes",
            Job::Pair => "Two notes together",
            Job::Steps => "Level by level",
            Job::Burst => "A loud stretch",
            Job::Hush => "Silence",
            Job::Rendered => "As a render",
            Job::Block(_) => "What it costs",
            Job::Fan(..) => "One setting, five ways",
            Job::Level(_) => "Every pitch at every level",
            Job::Scan => "Note by note",
            Job::Mine => "Your own sound",
        }
    }
}

// Where a setting is put, from 0 to 1.
fn place(k: usize) -> f64 {
    k as f64 / (FAN - 1) as f64
}

enum Made {
    Sweep(Sweep),
    Tones(Tones),
    Pair(Pair),
    Steps(Steps),
    Burst(Burst),
    Hush(Hush),
    Noise(Stereo),
    Scan(Scan),
    Mine(Arc<Mine>),
}

// Half a second of the same noise every time.
fn noise(rate: f64, level_db: f64) -> Stereo {
    let mut seed = 0x9E37_79B9_7F4A_7C15u64;
    let amp = db_amp(level_db);
    let mut one = || {
        (0..(rate * 0.5) as usize)
            .map(|_| {
                seed ^= seed << 13;
                seed ^= seed >> 7;
                seed ^= seed << 17;
                ((seed >> 11) as f64 / (1u64 << 52) as f64 - 1.0) as f32 * amp as f32
            })
            .collect()
    };
    [one(), one()]
}

// How far over the level that was asked for a test goes where it can be
// heard. A copy is taken all the way up to full scale; ears are not.
const OVER_DB: f64 = 8.0;

impl Made {
    // `None` for a sound of the person's own where there is none.
    fn of(job: Job, test: &Readings, mine: Option<&Arc<Mine>>) -> Option<Self> {
        match job {
            Job::Mine => mine.cloned().map(Self::Mine),
            _ => Some(Self::new(job, test.rate, test.level_db, test.aloud)),
        }
    }

    fn new(job: Job, rate: f64, level_db: f64, aloud: bool) -> Self {
        let most = (level_db + OVER_DB).min(0.0);
        match job {
            // The lowest notes need the longer glide: a short one reads
            // as bent where nothing is.
            Job::Level(k) => Self::Sweep(Sweep::new(rate, 3.0, map_db(k))),
            Job::Scan => Self::Scan(Scan::new(rate, level_db, TRIAL)),
            Job::Mine => Self::Mine(Arc::default()),
            Job::Sweep | Job::Rendered | Job::Fan(..) => {
                Self::Sweep(Sweep::new(rate, 1.5, level_db))
            }
            Job::Tones => Self::Tones(Tones::new(rate, level_db)),
            Job::Pair => Self::Pair(Pair::new(rate, level_db)),
            Job::Steps => {
                let seconds = (900_000.0 / (32.0 * rate)).min(0.2);
                let top = match aloud {
                    true => (most / 2.0).floor() * 2.0,
                    false => 0.0,
                };
                Self::Steps(Steps::new(rate, (-60.0, top, 2.0), seconds))
            }
            Job::Burst => Self::Burst(Burst::new(rate, level_db - 20.0, most)),
            Job::Hush => Self::Hush(Hush::new(rate)),
            Job::Block(_) => Self::Noise(noise(rate, level_db)),
        }
    }

    fn sound(&self) -> Stereo {
        match self {
            Self::Sweep(made) => made.sound(),
            Self::Tones(made) => made.sound(),
            Self::Pair(made) => made.sound(),
            Self::Steps(made) => made.sound(),
            Self::Burst(made) => made.sound(),
            Self::Hush(made) => made.sound(),
            Self::Noise(sound) => sound.clone(),
            Self::Scan(made) => made.sound(),
            Self::Mine(mine) => mine.given(),
        }
    }
}

/// One setting at five places, and what each does to the tone.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Fan {
    pub row: usize,
    /// Where it was put, from 0 to 1, and the gain there.
    pub lines: Vec<(f64, Vec<f32>)>,
}

/// What is done to every pitch at one level.
#[derive(Debug, Clone, PartialEq)]
pub struct Level {
    pub level_db: f64,
    /// The worse of the two sides in each step of pitch: the second
    /// harmonic up to the seventh, in dB against the sound itself.
    pub harmonics_db: Vec<Vec<f32>>,
}

impl Level {
    fn of(level_db: f64, [left, right]: &[Swept; 2]) -> Self {
        let worst = |a: &[f32], b: &[f32]| -> Vec<f32> {
            let each = POINTS / STEPS;
            let most = |of: &[f32]| of.iter().copied().fold(f32::MIN, f32::max);
            a.chunks(each)
                .zip(b.chunks(each))
                .map(|(a, b)| most(a).max(most(b)))
                .collect()
        };
        Self {
            level_db,
            harmonics_db: left
                .harmonics_db
                .iter()
                .zip(&right.harmonics_db)
                .map(|(a, b)| worst(a, b))
                .collect(),
        }
    }
}

/// What the tests have told so far.
#[derive(Debug, Clone, Default)]
pub struct Readings {
    pub rate: f64,
    pub level_db: f64,
    /// Whether it was played for all to hear.
    pub aloud: bool,
    /// How late it said it was, in frames.
    pub said_late: u32,
    pub swept: Option<[Swept; 2]>,
    /// By how much a render's tone parts from what plays, in dB, and
    /// the pitch where it does most.
    pub rendered: Option<(f32, f64)>,
    pub tones: Vec<Tone>,
    /// The shape the wave of each of those notes is given.
    pub shapes: Vec<Shape>,
    pub pair: Option<Paired>,
    pub steps: Vec<Stepped>,
    pub burst: Option<Bursted>,
    pub hush: Option<[Hushed; 2]>,
    /// A block size, and the share of the time there is that it took.
    pub blocks: Vec<(usize, f64)>,
    /// How far what comes out at another block size is from what comes
    /// out at this one, in dB against it.
    pub blocks_apart_db: Option<f64>,
    pub fan: Option<Fan>,
    /// The loudest last.
    pub map: Vec<Level>,
    pub scan: Vec<Scanned>,
}

/// The gain of both sides together.
pub fn both(swept: &[Swept; 2]) -> Vec<f32> {
    let [a, b] = swept;
    a.gain_db
        .iter()
        .zip(&b.gain_db)
        .map(|(a, b)| 0.5 * (a + b))
        .collect()
}

impl Readings {
    /// The whole of what is added to a note, at its worst: harmonics
    /// and all, in dB against it.
    pub fn dirt_db(&self) -> Option<f64> {
        self.tones
            .iter()
            .map(|tone| tone.rest_db)
            .max_by(f64::total_cmp)
    }

    /// How much louder a note at the tests' level comes out.
    pub fn louder_db(&self) -> Option<f64> {
        let near = |step: &&Stepped| (step.in_db - self.level_db).abs();
        self.steps
            .iter()
            .min_by(|a, b| near(a).total_cmp(&near(b)))
            .map(|step| step.out_db - step.in_db)
    }
}

/// One of ours, and the settings it is tried at.
#[derive(Clone)]
pub struct Copied {
    pub look: Arc<Look>,
    pub values: Vec<f64>,
}

/// What the tests are put through.
#[derive(Clone)]
pub enum How {
    /// Copies of these, one after another.
    Copies(Vec<Copied>),
    /// All that follows this sender.
    Aloud(Arc<Look>),
}

struct Going {
    asked: u64,
    // Which of the copies has it, what those before said, in frames,
    // and how long they took.
    stage: usize,
    late: u32,
    took: f64,
    job: Job,
    made: Made,
    // Out loud: how far it had got, when that last moved, and how much
    // is to be recorded in all once it is over.
    played: usize,
    moved: Instant,
    until: Option<usize>,
}

/// The tests under way.
#[derive(Default)]
pub struct Trials {
    due: VecDeque<Job>,
    going: Option<Going>,
    how: Option<How>,
    pub readings: Readings,
    // What came out at the first block size.
    at_first: Option<Stereo>,
    /// A sound of the person's own to try, and what came of it last,
    /// with how late that is.
    pub mine: Option<Arc<Mine>>,
    pub came: Option<(Arc<Mine>, Stereo, usize)>,
    /// Why there is nothing, in words, if something went wrong.
    pub trouble: Option<&'static str>,
}

impl Trials {
    /// Starts `jobs` in place of any still going, forgetting what was
    /// read.
    pub fn start(&mut self, how: How, jobs: &[Job], rate: f64, level_db: f64) {
        self.stop();
        self.due = jobs.iter().copied().collect();
        let aloud = matches!(how, How::Aloud(_));
        self.how = Some(how);
        self.readings = Readings {
            rate,
            level_db,
            aloud,
            ..Readings::default()
        };
        self.at_first = None;
        self.trouble = None;
    }

    /// Has one setting tried at five places, after whatever is going.
    pub fn fan(&mut self, row: usize) {
        self.due.retain(|job| !matches!(job, Job::Fan(..)));
        self.due.extend((0..FAN).map(|k| Job::Fan(row, k)));
        self.readings.fan = Some(Fan {
            row,
            lines: Vec::new(),
        });
    }

    pub fn no_fan(&mut self) {
        self.due.retain(|job| !matches!(job, Job::Fan(..)));
        self.readings.fan = None;
    }

    /// Has what one of the longest tests tells read, if it has not been
    /// and is not about to be: next, since someone is waiting for it.
    pub fn want(&mut self, deep: Deep) {
        let test = &self.readings;
        let known = match deep {
            Deep::Map => !test.map.is_empty(),
            Deep::Scan => !test.scan.is_empty(),
        };
        let is = |job: Job| match deep {
            Deep::Map => matches!(job, Job::Level(_)),
            Deep::Scan => job == Job::Scan,
        };
        let under_way = self.going.as_ref().is_some_and(|going| is(going.job));
        if known
            || under_way
            || self.due.iter().any(|job| is(*job))
            || test.aloud
            || test.swept.is_none()
            || self.trouble.is_some()
        {
            return;
        }
        match deep {
            // The loudest first: it is what there is most to see of.
            Deep::Map => (0..MAP).for_each(|k| self.due.push_front(Job::Level(k))),
            Deep::Scan => self.due.push_front(Job::Scan),
        }
    }

    /// Has the person's own sound tried next, and `None` never again.
    pub fn try_mine(&mut self, mine: Option<Arc<Mine>>) {
        self.due.retain(|job| *job != Job::Mine);
        let aloud = matches!(self.how, Some(How::Aloud(_)));
        if mine.is_some() && !aloud {
            self.due.push_front(Job::Mine);
        }
        (self.mine, self.came, self.trouble) = (mine, None, None);
    }

    pub fn stop(&mut self) {
        self.due.clear();
        if let Some(going) = self.going.take()
            && let Some(look) = self.asked_of(going.stage)
        {
            look.stop(going.asked);
        }
    }

    fn asked_of(&self, stage: usize) -> Option<Arc<Look>> {
        match self.how.as_ref()? {
            How::Aloud(look) => Some(look.clone()),
            How::Copies(copies) => copies.get(stage).map(|one| one.look.clone()),
        }
    }

    /// Whether there is something it is to be tried through yet.
    pub fn began(&self) -> bool {
        self.how.is_some()
    }

    /// What is being tried now, if anything is.
    pub fn now(&self) -> Option<Job> {
        let going = self.going.as_ref().map(|going| going.job);
        going.or(self.due.front().copied())
    }

    /// Goes on with them. `true` when there is more to tell.
    pub fn tend(&mut self, live: &mut Live) -> bool {
        let Some(going) = self.going.take() else {
            return self.next(live);
        };
        let Some(look) = self.asked_of(going.stage) else {
            return false;
        };
        match self.readings.aloud {
            true => self.tend_aloud(&look, going, live),
            false => self.tend_copies(&look, going, live),
        }
    }

    fn tend_aloud(&mut self, look: &Look, mut going: Going, live: &mut Live) -> bool {
        let played = look.played();
        if played != going.played {
            (going.played, going.moved) = (played, Instant::now());
        }
        let stuck = going.moved.elapsed() > STUCK;
        let recorded = live.recorded.as_ref().map_or(0, Vec::len);
        match (look.tried(going.asked), going.until) {
            (Answer::No, _) => {
                return self.fails(live, "The Kit Send at its head would not play it");
            }
            (Answer::Waiting, _) if stuck => {
                look.stop(going.asked);
                look.forget();
                return self.fails(live, "The host is not running this track: press play in it");
            }
            (Answer::Yes(_), Some(until)) if recorded >= until => {}
            (Answer::Yes(_), Some(_)) if stuck => {
                return self.fails(live, "Nothing comes out at the end of the chain");
            }
            (answer, until) => {
                if let (Answer::Yes(_), None) = (answer, until) {
                    // What is still in the chain when it ends.
                    going.until = Some(recorded + (self.readings.rate * 0.4) as usize);
                    going.moved = Instant::now();
                }
                self.going = Some(going);
                return false;
            }
        }
        let recorded = live.recorded.take().unwrap_or_default();
        let sound = going.made.sound();
        let Some(back) = lifted(&sound, &recorded) else {
            return self.fails(live, "The test did not reach the end of the chain");
        };
        // Nobody says how late it is: the glide tells, for the rest.
        if let Job::Sweep = going.job {
            let late = find_late(&sound[0], &back[0], 16_384);
            let late = late.map_or(0.0, |late| late.frames.round().max(0.0));
            self.readings.said_late = late as u32;
        }
        self.read(&going, back, 0.0);
        true
    }

    fn tend_copies(&mut self, look: &Look, mut going: Going, live: &mut Live) -> bool {
        let tried = match look.tried(going.asked) {
            Answer::Yes(tried) => tried,
            Answer::No => return self.fails(live, "It could not be copied to be tested"),
            Answer::Waiting => {
                // It may have been closed with one under way.
                if going.moved.elapsed() > STUCK && !look.here() {
                    look.forget();
                    return self.fails(live, "It is no longer there to be tested");
                }
                self.going = Some(going);
                return false;
            }
        };
        going.late += tried.late;
        going.took += tried.took.as_secs_f64();
        let next = going.stage + 1;
        if self.asked_of(next).is_some() {
            let sound = [&tried.sound[0][..], &tried.sound[1][..]];
            if let Some(asked) = self.ask(going.job, next, sound) {
                (going.stage, going.asked) = (next, asked);
                going.moved = Instant::now();
                self.going = Some(going);
                return false;
            }
            return self.fails(live, "Another is testing one of these: try again");
        }
        self.readings.said_late = going.late;
        let took = going.took;
        self.read(&going, tried.sound, took);
        true
    }

    fn fails(&mut self, live: &mut Live, why: &'static str) -> bool {
        self.going = None;
        self.due.clear();
        live.recorded = None;
        self.trouble = Some(why);
        true
    }

    fn ask(&self, job: Job, stage: usize, sound: [&[f32]; 2]) -> Option<u64> {
        match self.how.as_ref()? {
            // Whatever else goes wrong, a person's own sound is never
            // played for all to hear.
            How::Aloud(_) if job == Job::Mine => None,
            How::Aloud(look) => look.play_out(sound),
            How::Copies(copies) => {
                let one = copies.get(stage)?;
                let mut values = one.values.clone();
                if let Job::Fan(row, k) = job
                    && let Some(value) = values.get_mut(row)
                {
                    *value = place(k);
                }
                let block = match job {
                    Job::Block(size) => size,
                    _ => BLOCK,
                };
                one.look
                    .try_out(block, job == Job::Rendered, &values, sound)
            }
        }
    }

    fn next(&mut self, live: &mut Live) -> bool {
        let Some(job) = self.due.front().copied() else {
            return false;
        };
        let Some(made) = Made::of(job, &self.readings, self.mine.as_ref()) else {
            self.due.pop_front();
            return false;
        };
        let sound = made.sound();
        // Nothing if another is looking too, and has one under way.
        let Some(asked) = self.ask(job, 0, [&sound[0], &sound[1]]) else {
            return false;
        };
        live.recorded = self.readings.aloud.then(Vec::new);
        self.due.pop_front();
        self.going = Some(Going {
            asked,
            stage: 0,
            late: 0,
            took: 0.0,
            job,
            made,
            played: 0,
            moved: Instant::now(),
            until: None,
        });
        true
    }

    fn read(&mut self, going: &Going, back: Stereo, took: f64) {
        let to = &mut self.readings;
        let late = to.said_late as usize;
        match (&going.made, going.job) {
            (Made::Sweep(made), Job::Rendered) => {
                let swept = made.read(&back, late as f64);
                if let Some(played) = &to.swept {
                    to.rendered = Some(furthest(&both(played), &both(&swept)));
                }
            }
            (Made::Sweep(made), Job::Fan(row, k)) => {
                let gain = both(&made.read(&back, late as f64));
                if let Some(fan) = to.fan.as_mut().filter(|fan| fan.row == row) {
                    fan.lines.push((place(k), gain));
                }
            }
            (Made::Sweep(made), Job::Level(k)) => {
                let level = Level::of(map_db(k), &made.read(&back, late as f64));
                to.map.push(level);
                to.map.sort_by(|a, b| a.level_db.total_cmp(&b.level_db));
            }
            (Made::Sweep(made), _) => to.swept = Some(made.read(&back, late as f64)),
            (Made::Scan(made), _) => to.scan = made.read(&back[0], late),
            (Made::Mine(mine), _) => self.came = Some((mine.clone(), back, late)),
            (Made::Tones(made), _) => {
                to.tones = made.read(&back[0], late);
                to.shapes = made.shapes(&back[0], late);
            }
            (Made::Pair(made), _) => to.pair = made.read(&back[0], late),
            (Made::Steps(made), _) => to.steps = made.read(&back[0], late),
            (Made::Burst(made), _) => to.burst = made.read(&back[0], late),
            (Made::Hush(made), _) => to.hush = Some([made.read(&back[0]), made.read(&back[1])]),
            (Made::Noise(sound), job) => {
                let Job::Block(size) = job else { return };
                to.blocks
                    .push((size, took * to.rate / sound[0].len().max(1) as f64));
                to.blocks.sort_by_key(|(size, _)| *size);
                let Some(first) = &self.at_first else {
                    self.at_first = Some(back);
                    return;
                };
                let apart = apart_db(first, &back);
                to.blocks_apart_db = Some(to.blocks_apart_db.map_or(apart, |was| was.max(apart)));
            }
        }
    }
}

// The furthest two lines are apart over what an ear can make out, and
// the pitch it is at.
fn furthest(a: &[f32], b: &[f32]) -> (f32, f64) {
    let top = a.iter().copied().fold(f32::MIN, f32::max);
    a.iter()
        .zip(b)
        .enumerate()
        .filter(|(k, (a, b))| a.max(**b) > top - 40.0 && kit_probe::point_hz(*k) < 18_000.0)
        .map(|(k, (a, b))| (b - a, kit_probe::point_hz(k)))
        .max_by(|(a, _), (b, _)| a.abs().total_cmp(&b.abs()))
        .unwrap_or((0.0, 0.0))
}

fn apart_db(one: &Stereo, other: &Stereo) -> f64 {
    let (mut sound, mut apart) = (0.0f64, 0.0f64);
    for (a, b) in one.iter().flatten().zip(other.iter().flatten()) {
        sound += (*a as f64).powi(2);
        apart += (*a as f64 - *b as f64).powi(2);
    }
    10.0 * (apart.max(1e-30) / sound.max(1e-30)).log10()
}

// Finds `test` in what went into the chain, and cuts what came out of
// it at the same moment out of the recording.
fn lifted(test: &Stereo, recorded: &[[f32; 4]]) -> Option<Stereo> {
    let before: Vec<f32> = recorded.iter().map(|frame| frame[0]).collect();
    let (from, alike) = find_whole(&test[0], &before)?;
    if alike < 0.9 {
        return None;
    }
    Some([2, 3].map(|k| recorded[from..].iter().map(|frame| frame[k]).collect()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_test_out_loud_is_never_much_over_the_level_asked_for() {
        for level_db in [-60.0, -33.0, -18.0, -3.0, 0.0] {
            let mut seconds = 0.0;
            for job in ALOUD {
                let [left, right] = Made::new(job, 48_000.0, level_db, true).sound();
                let peak = left
                    .iter()
                    .chain(&right)
                    .fold(0.0f32, |m, x| m.max(x.abs()));
                let most = db_amp((level_db + OVER_DB).min(0.0)) as f32;
                assert!(peak <= most * 1.001, "{job:?} at {level_db}: {peak}");
                seconds += left.len() as f64 / 48_000.0;
            }
            // What the manual says of how long it lasts.
            assert!((8.0..20.0).contains(&seconds), "{seconds} s");
        }
    }
}
