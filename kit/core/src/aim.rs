//! Broad settings found by listening. A limiter, or anything else that
//! is pushed to make a sound louder, has a few settings that are set
//! once for a song and a few that follow it from moment to moment. The
//! second are the engine's own work and never stop. The first are what
//! this finds: it is given the loudest stretch of a song and a mark to
//! aim for, plays the stretch through the plugin itself, as it is set,
//! once for each way of setting it, all brought to one loudness, and
//! takes the way that does the least harm (`kit_dsp::heard`) and leaves
//! the hits the most of their fronts. Nothing is guessed from the sound: what is said of a way is what came out.
//!
//! The mark is how far the highest peak may stand over the loudness of
//! the loudest three seconds (`AIMS`): a wide open master keeps 12 dB
//! or more and a slammed one 5 or less. It has a limit on harm, and
//! where the loudness cannot be had within it the finding stops short
//! and says so.
//!
//! It makes room as it goes and takes seconds, so it is never for the
//! audio thread: `Learner` is the side of a plugin that has it.

use crate::{Block, Common, Hand, Kind, Param, Plugin, Runner, Side, Spec, Transport};
use kit_dsp::{Loudness, Tap, heard};
use std::collections::VecDeque;
use std::marker::PhantomData;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicU32, AtomicUsize, Ordering};
use std::thread::JoinHandle;

/// A place along the way from wide open to slammed: its name, how many
/// dB the peaks may stand over the loudest three seconds, and the most
/// harm that is let be done to get there, as `Heard::loudness` has it,
/// in thousandths.
pub struct Aim {
    pub name: &'static str,
    pub open_db: f32,
    pub most: f32,
}

pub const AIMS: [Aim; 5] = [
    Aim {
        name: "Open",
        open_db: 12.0,
        most: 1.0,
    },
    Aim {
        name: "Gentle",
        open_db: 10.0,
        most: 2.0,
    },
    Aim {
        name: "Even",
        open_db: 8.0,
        most: 4.0,
    },
    Aim {
        name: "Loud",
        open_db: 6.5,
        most: 8.0,
    },
    Aim {
        name: "Slammed",
        open_db: 5.0,
        most: 16.0,
    },
];

/// The most harm a mark between two of those allows.
pub fn most_at(open_db: f32) -> f32 {
    let (first, last) = (&AIMS[0], &AIMS[AIMS.len() - 1]);
    if open_db >= first.open_db {
        return first.most;
    }
    AIMS.windows(2)
        .find(|two| open_db >= two[1].open_db)
        .map_or(last.most, |two| {
            let along = (two[0].open_db - open_db) / (two[0].open_db - two[1].open_db);
            two[0].most * (two[1].most / two[0].most).powf(along)
        })
}

/// One way of setting some of the settings, each in its own terms, and
/// what it does, for a person.
pub struct Way {
    pub says: &'static str,
    pub sets: &'static [(&'static str, f64)],
}

/// What a plugin lets be found for it. Each setting goes by its key.
pub struct Learns {
    /// The setting that pushes the sound in, and the one that is its
    /// ceiling, in dB both.
    pub push: &'static str,
    pub ceiling: &'static str,
    /// The setting that is the mark aimed for (`kit::learn_aim`).
    pub aim: &'static str,
    /// How every setting that is found stands before any way is tried:
    /// a way that is no better than this is not taken.
    pub plain: &'static [(&'static str, f64)],
    /// The choices, each a few ways that exclude each other. They are
    /// tried in order, each on top of what the last one settled.
    pub choices: &'static [&'static [Way]],
    /// How things stand only while it tries: what is heard is the
    /// result, with nothing matched and nothing added.
    pub trying: &'static [(&'static str, f64)],
}

/// What Learn sets in a limiter, and what it tries. The rest is the
/// engine's, moment by moment, or a person's: the ceiling, how soon the
/// bands follow and where they meet. The settings are the kit's own and
/// go by their keys, so a limiter of only some of the parts is tried
/// only the ways it has.
pub const LIMITER: Learns = Learns {
    push: "gain_in",
    ceiling: "output",
    aim: "aim",
    plain: &[
        ("ride", 75.0),
        ("round", 15.0),
        ("push_low", 0.0),
        ("push_middle", 0.0),
        ("push_top", 0.0),
        ("hold", 0.0),
        ("together", 0.0),
        ("gains", 1.0),
        ("link_strikes", 50.0),
        ("link_sides", 100.0),
        ("auto_release", 0.0),
    ],
    choices: &[
        &[
            Way {
                says: "Rides the low end a little by itself, and keeps its place",
                sets: &[("push_low", 2.0), ("hold", 100.0)],
            },
            Way {
                says: "Rides the low end by itself, and keeps its place",
                sets: &[("push_low", 4.0), ("hold", 100.0)],
            },
            Way {
                says: "Rides the low end hard by itself, and keeps its place",
                sets: &[("push_low", 6.0), ("hold", 100.0)],
            },
            Way {
                says: "Rides all three bands, and keeps their places",
                sets: &[
                    ("push_low", 3.0),
                    ("push_middle", 3.0),
                    ("push_top", 3.0),
                    ("hold", 100.0),
                ],
            },
            Way {
                says: "Rides the low end by itself, and lets it sit lower",
                sets: &[("push_low", 3.0), ("hold", 0.0)],
            },
        ],
        &[
            Way {
                says: "Leaves the bands alone, and lets the ceiling do it all",
                sets: &[("ride", 0.0), ("round", 100.0)],
            },
            Way {
                says: "Rides the bands gently",
                sets: &[("ride", 45.0)],
            },
        ],
        &[Way {
            says: "Takes the three bands down together",
            sets: &[("together", 100.0)],
        }],
        &[
            Way {
                says: "Lets the two sides part half way",
                sets: &[("link_sides", 50.0)],
            },
            Way {
                says: "Lets each side be held for its own peaks",
                sets: &[("link_sides", 0.0)],
            },
        ],
        &[Way {
            says: "Lets go by itself: soon after a strike, slowly where it is dense",
            sets: &[("auto_release", 1.0)],
        }],
    ],
    trying: &[
        ("hear", 0.0),
        ("match", 0.0),
        ("bypass", 0.0),
        ("dither", 0.0),
        // Found at Light, which the deeper ways are never further from
        // the sound than.
        ("playing", 0.0),
    ],
};

/// What was found.
#[derive(Debug, Clone, PartialEq)]
pub struct Found {
    /// Each setting that was found, and where to put it, from 0 to 1.
    pub sets: Vec<(usize, f64)>,
    /// What was done and why, a line each.
    pub says: Vec<&'static str>,
    /// How loud the loudest three seconds come out, and how loud they
    /// were asked to be, in LUFS.
    pub loud: f32,
    pub asked: f32,
    /// The harm done, in thousandths, and what the plain settings do at
    /// the same loudness, where they get there.
    pub harm: f32,
    pub plain_harm: Option<f32>,
    /// How much more of its hits' fronts it keeps than those do, in dB.
    pub fronts: f32,
    /// How many times the stretch was played.
    pub played: usize,
}

// How near the loudness asked for is near enough, in LU; how many times
// the push is moved to get there; and how many steps back are taken
// where there is too much harm.
const NEAR_LU: f32 = 0.1;
const PUSHES: usize = 9;
const STEPS_BACK: usize = 5;
// A way is taken only for this much less to be said against it
// (`Went::against`), and only if it does no more harm than the plain
// settings and moves the tone by no more than this over what the last one
// did, in dB: harm is counted with any fixed tone taken out, so a way
// that turned the bass down for good would look clean.
const WORTH: f32 = 0.03;
const TONE_DB: f32 = 0.5;
// Harm under this is nothing anybody hears the less of.
const NOTHING: f32 = 0.1;
// What a decibel more of the hits' fronts is worth, as a share of the
// harm. A judgment, and not fitted to anybody.
const FRONT: f32 = 0.12;
// How long a hit's front is, in seconds.
const FRONT_S: f32 = 0.01;
// The start of the stretch, in seconds, is played to settle the gains
// and is not counted.
const SETTLE_S: f32 = 0.5;
const BLOCK: usize = 512;

// How many ways are tried at once: a few, since a song is playing.
fn at_once() -> usize {
    std::thread::available_parallelism().map_or(1, |cores| (cores.get() / 4).clamp(1, 4))
}

/// A stretch too short to say anything of, in seconds.
pub const LEAST_S: f32 = 4.0;

// What came of playing the stretch once.
#[derive(Clone, Copy)]
struct Went {
    loud: f32,
    harm: f32,
    tone: f32,
    // How much more or less the hits' fronts came out by than the whole.
    fronts: f32,
}

impl Went {
    // What is to be said against it: less is better, and a difference
    // is a share of the harm.
    fn against(&self) -> f32 {
        (self.harm + NOTHING).ln() - FRONT * self.fronts
    }
}

fn middle(sound: &[Vec<f32>]) -> Vec<f64> {
    let both = sound[0].iter().zip(&sound[1]);
    both.map(|(l, r)| f64::from(l + r) / 2.0).collect()
}

fn decibels(x: &[f64]) -> f64 {
    10.0 * (x.iter().map(|x| x * x).sum::<f64>() / x.len().max(1) as f64 + 1e-12).log10()
}

// Settings, and how the stretch went with them.
type Tried = (Vec<f64>, Went);
type Wanted<'a> = &'a (dyn Fn() -> bool + Sync);

struct Trial<'a, P: Plugin> {
    runner: Runner<P>,
    sound: &'a [Vec<f32>],
    // Where its hits are, and how loud each one's front is over the whole.
    hits: &'a [(usize, f64)],
    push: usize,
    rate: f32,
    wanted: Wanted<'a>,
    played: &'a AtomicUsize,
}

// Where a setting stands in a plugin's list, if it has it.
fn place(params: &[Param], key: &str) -> Option<usize> {
    params.iter().position(|param| param.key == key)
}

// Each setting put that there is, each in its own terms.
fn put(params: &[Param], settings: &mut [f64], sets: &[(&str, f64)]) {
    for (key, plain) in sets {
        if let Some(index) = place(params, key) {
            settings[index] = params[index].normalized(*plain);
        }
    }
}

// The ways of a choice a plugin has every setting for.
fn ways_of<'a>(params: &[Param], choice: &'a [Way]) -> Vec<&'a Way> {
    let has = |way: &&Way| way.sets.iter().all(|(key, _)| place(params, key).is_some());
    choice.iter().filter(has).collect()
}

impl<P: Plugin> Trial<'_, P> {
    // Plays the stretch with `settings`, and gives what came out from
    // when what went in first does.
    fn play(&mut self, settings: &[f64]) -> Option<Vec<Vec<f32>>> {
        if !(self.wanted)() {
            return None;
        }
        self.played.fetch_add(1, Ordering::Relaxed);
        self.runner.params.copy_from_slice(settings);
        self.runner.settle();
        let late = self.runner.latency() as usize;
        let frames = self.sound[0].len() + late;
        let mut out = [(); 2].map(|()| Vec::with_capacity(frames));
        let sound = self.sound;
        let mut at = 0;
        while at < frames {
            let n = BLOCK.min(frames - at);
            self.runner.run(
                n,
                Transport::default(),
                |ch, s, into| {
                    for (i, x) in into.iter_mut().enumerate() {
                        *x = sound[ch.min(1)].get(at + s + i).copied().unwrap_or(0.0);
                    }
                },
                |ch, _, from| {
                    if let Some(out) = out.get_mut(ch) {
                        out.extend_from_slice(from);
                    }
                },
                |_| {},
            );
            at += n;
            if at % (BLOCK * 64) == 0 && !(self.wanted)() {
                return None;
            }
        }
        out.iter_mut().for_each(|side| {
            side.drain(..late.min(side.len()));
        });
        Some(out.into())
    }

    fn settled(&self) -> usize {
        ((self.rate * SETTLE_S) as usize).min(self.sound[0].len() / 4)
    }

    // How loud each hit's front came out over the whole, against how it
    // went in: the one in the middle of them all. Nought with no hits.
    fn fronts(&self, out: &[Vec<f32>]) -> f32 {
        let (out, long) = (middle(out), (FRONT_S * self.rate) as usize);
        let all = decibels(&out);
        let mut kept: Vec<f64> = self
            .hits
            .iter()
            .map(|(at, was)| decibels(&out[*at..*at + long]) - all - was)
            .collect();
        kept.sort_by(f64::total_cmp);
        kept.get(kept.len() / 2).map_or(0.0, |kept| *kept as f32)
    }

    // The push that brings the loudest three seconds to `asked`, left in
    // `settings`, with what came out there. None where nothing does.
    fn push_to(
        &mut self,
        settings: &mut [f64],
        asked: f32,
        from: Option<f32>,
    ) -> Option<(f32, Vec<Vec<f32>>)> {
        let param = &P::PARAMS[self.push];
        let Kind::Range { lo, hi, .. } = param.kind else {
            return None;
        };
        let (lo, hi) = (lo as f32, hi as f32);
        let mut push = from
            .unwrap_or(asked - loudest(self.rate, self.sound))
            .clamp(lo, hi);
        let mut was: Option<(f32, f32)> = None;
        // The most push known to be too little and the least to be too
        // much.
        let (mut under, mut over) = (lo, hi);
        for _ in 0..PUSHES {
            settings[self.push] = param.normalized(f64::from(push));
            let out = self.play(settings)?;
            let loud = loudest(self.rate, &out);
            let off = asked - loud;
            if off.abs() <= NEAR_LU {
                return Some((push, out));
            }
            // How much louder a dB of push makes it, as it last did: one
            // where nothing is held, and less the harder it is pushed.
            let slope = was.map_or(1.0, |(push_was, loud_was)| {
                ((loud - loud_was) / (push - push_was)).clamp(0.08, 1.0)
            });
            match off > 0.0 {
                true => under = under.max(push),
                false => over = over.min(push),
            }
            let next = match push + off / slope {
                next if next > under && next < over => next,
                // All there is of it, and then half way.
                _ if over >= hi && push < hi => hi,
                _ if under <= lo && push > lo => lo,
                _ => (under + over) / 2.0,
            };
            if (next - push).abs() < 0.01 {
                return None;
            }
            was = Some((push, loud));
            push = next;
        }
        None
    }

    fn went(&self, loud: f32, out: &[Vec<f32>]) -> Went {
        let from = self.settled();
        let (rate, sound) = (self.rate, self.sound);
        let side = |ch: usize| heard::heard(rate, &sound[ch][from..], &out[ch][from..]);
        let sides = std::thread::scope(|scope| {
            let right = scope.spawn(|| side(1));
            let left = side(0);
            [left, right.join().unwrap_or(left)]
        });
        let most = |of: fn(&heard::Heard) -> f64| of(&sides[0]).max(of(&sides[1])) as f32;
        Went {
            loud,
            harm: 1000.0 * (sides[0].loudness + sides[1].loudness) as f32 / 2.0,
            tone: most(|side| side.tone_db),
            fronts: self.fronts(out),
        }
    }

    // How a way goes at `asked`, its push left in `settings`.
    fn try_at(&mut self, settings: &mut [f64], asked: f32, from: Option<f32>) -> Option<Went> {
        let (_, out) = self.push_to(settings, asked, from)?;
        Some(self.went(loudest(self.rate, &out), &out))
    }
}

/// How loud the loudest three seconds of a sound are, in LUFS.
pub fn loudest(rate: f32, sound: &[Vec<f32>]) -> f32 {
    let mut loudness = Loudness::new(rate);
    for (left, right) in sound[0].iter().zip(&sound[1]) {
        loudness.next(*left, *right);
    }
    loudness.highest_short_term()
}

/// The broad settings of a plugin that stands as `settings` says, for
/// `sound`, two sides of the loudest stretch of a song, to come out with
/// its peaks `open_db` over the loudness of its loudest three seconds.
/// None where the stretch is too short or says nothing, or once it is no
/// longer `wanted`.
pub fn find<P: Plugin>(
    learns: &Learns,
    settings: &[f64],
    sound: &[Vec<f32>],
    rate: f32,
    open_db: f32,
    wanted: Wanted,
) -> Option<Found> {
    let long = sound.first()?.len().min(sound.get(1)?.len());
    let came = loudest(rate, sound);
    if (long as f32) < LEAST_S * rate || came < -60.0 {
        return None;
    }
    let params = Spec::of::<P>().params;
    let mut best = settings.to_vec();
    let [push, holds] = [place(params, learns.push)?, place(params, learns.ceiling)?];
    put(params, &mut best, learns.trying);
    put(params, &mut best, learns.plain);
    let ceiling = params[holds].plain(best[holds]) as f32;
    let asked = ceiling - open_db;
    let most = most_at(open_db);
    let played = AtomicUsize::new(0);
    let (whole, long) = (middle(sound), (FRONT_S * rate) as usize);
    let all = decibels(&whole);
    let hits: Vec<(usize, f64)> = heard::strikes(&whole, rate)
        .0
        .iter()
        .map(|at| (*at, decibels(&whole[*at..*at + long]) - all))
        .collect();
    let trial = || Trial::<P> {
        runner: Runner::new(rate, BLOCK),
        sound,
        hits: &hits,
        push,
        rate,
        wanted,
        played: &played,
    };
    let (mut trial, another) = (trial(), trial);
    let push_of = |settings: &[f64]| params[push].plain(settings[push]) as f32;

    // How loud the plain settings can have it within the harm allowed:
    // as asked, or as near as a few halvings find.
    let mut at = asked;
    let mut went = trial.try_at(&mut best, at, None);
    let within = |went: &Option<Went>| went.is_some_and(|went| went.harm <= most);
    if !within(&went) {
        // At this loudness next to nothing is held.
        let (mut low, mut high) = (asked.min(came.min(ceiling - 14.0)), asked);
        went = None;
        for _ in 0..STEPS_BACK {
            let mut settings = best.clone();
            let middle = (low + high) / 2.0;
            let tried = trial.try_at(&mut settings, middle, None);
            match within(&tried) {
                true => (low, at, best, went) = (middle, middle, settings, tried),
                false => high = middle,
            }
        }
        if went.is_none() {
            at = low;
            went = trial.try_at(&mut best, at, None);
        }
    }
    let plain = went?;
    let stood = best.clone();
    let mut unlearned = Some(plain);

    // The choices, each on top of the last, all at that loudness.
    let (mut now, mut says) = (plain, Vec::new());
    for choice in learns.choices {
        let mut taken = None;
        // A few at once, each in a plugin of its own: what each comes to
        // is the same whoever is beside it.
        let from = push_of(&best);
        let mut tries: Vec<(&Way, Option<Tried>)> = ways_of(params, choice)
            .into_iter()
            .map(|way| (way, None))
            .collect();
        for some in tries.chunks_mut(at_once()) {
            std::thread::scope(|scope| {
                for (way, came) in some {
                    let (best, another) = (&best, &another);
                    scope.spawn(move || {
                        let mut settings = best.clone();
                        put(params, &mut settings, way.sets);
                        let went = another().try_at(&mut settings, at, Some(from));
                        *came = went.map(|went| (settings, went));
                    });
                }
            });
        }
        if !wanted() {
            return None;
        }
        for (way, came) in tries {
            let Some((settings, tried)) = came else {
                continue;
            };
            let least = taken
                .as_ref()
                .map_or(now.against() - WORTH, |(_, tried, _): &(_, Went, _)| {
                    tried.against()
                });
            if tried.against() < least
                && tried.harm <= plain.harm
                && tried.tone <= now.tone + TONE_DB
            {
                taken = Some((settings, tried, way.says));
            }
        }
        if let Some((settings, tried, why)) = taken {
            (best, now) = (settings, tried);
            says.push(why);
        }
    }

    // What was won may be enough to go nearer what was asked.
    if at < asked {
        let (mut low, mut high) = (at, asked);
        for _ in 0..STEPS_BACK - 1 {
            let mut settings = best.clone();
            let middle = (low + high) / 2.0;
            let tried = trial.try_at(&mut settings, middle, Some(push_of(&best)));
            match tried {
                Some(tried) if tried.harm <= most => (low, best, now) = (middle, settings, tried),
                _ => high = middle,
            }
        }
        if low > at {
            // What was best lower down need not be up here.
            let mut settings = stood;
            unlearned = trial.try_at(&mut settings, low, Some(push_of(&best)));
            if let Some(plain) = unlearned.filter(|plain| plain.harm < now.harm) {
                (best, now) = (settings, plain);
                says.clear();
            }
        }
    }
    if !wanted() {
        return None;
    }
    let keys = learns.plain.iter().map(|(key, _)| *key);
    let which: Vec<usize> = keys
        .filter_map(|key| place(params, key))
        .chain([push])
        .collect();
    Some(Found {
        sets: which.iter().map(|index| (*index, best[*index])).collect(),
        says,
        loud: now.loud,
        asked,
        harm: now.harm,
        plain_harm: unlearned.map(|went| went.harm),
        fronts: unlearned.map_or(0.0, |went| now.fronts - went.fronts),
        played: played.into_inner(),
    })
}

// How many frames the audio thread may be ahead of the side, which
// takes them thirty times a second: half a second at 192 kHz.
const AHEAD: usize = 96_000;
/// How long a stretch is kept, in seconds.
pub const STRETCH_S: f32 = 8.0;
// How much of it comes after the three seconds that are its loudest.
const AFTER_S: f32 = 2.5;

/// What the audio thread hands the side while it listens: what comes
/// in, before anything is done to it. Nothing is kept while it does not.
pub struct Ear {
    on: AtomicBool,
    rate: AtomicU32,
    tap: Tap,
}

impl Ear {
    fn new() -> Self {
        Self {
            on: AtomicBool::new(false),
            rate: AtomicU32::new(0),
            tap: Tap::new(AHEAD),
        }
    }

    /// From `join` and `prepare`: the rate what follows is at.
    pub fn at_rate(&self, rate: f32) {
        self.rate.store(rate.to_bits(), Ordering::Release);
    }

    /// Whether it is listening: asked once a block.
    pub fn is_on(&self) -> bool {
        self.on.load(Ordering::Relaxed)
    }

    /// One frame as it came in. Never waits and never allocates.
    #[inline]
    pub fn hear(&self, left: f32, right: f32) {
        self.tap.write(left, right);
    }

    /// A block as it comes in, while it listens. One side is both.
    pub fn listen(&self, block: &Block) {
        if !self.is_on() || block.inputs() == 0 {
            return;
        }
        let (left, right) = (block.input(0), block.input(1.min(block.inputs() - 1)));
        for (left, right) in left.iter().zip(right) {
            self.hear(*left, *right);
        }
    }
}

// The loudest stretch of what has been heard so far.
struct Stretch {
    rate: f32,
    loudness: Loudness,
    // The last of what was heard, as long as a stretch is.
    last: VecDeque<[f32; 2]>,
    // The loudest three seconds so far, how long ago they ended, and
    // the stretch they are in, once it has gone on long enough after.
    loudest: f32,
    since: usize,
    kept: Option<Vec<[f32; 2]>>,
    heard: usize,
}

impl Stretch {
    fn new(rate: f32) -> Self {
        Self {
            rate,
            loudness: Loudness::new(rate),
            last: VecDeque::with_capacity((rate * STRETCH_S) as usize + 1),
            loudest: f32::NEG_INFINITY,
            since: 0,
            kept: None,
            heard: 0,
        }
    }

    fn keep(&mut self) {
        self.kept = Some(self.last.iter().copied().collect());
    }

    fn hear(&mut self, left: &[f32], right: &[f32]) {
        let most = (self.rate * STRETCH_S) as usize;
        let (three, after) = ((self.rate * 3.0) as usize, (self.rate * AFTER_S) as usize);
        for (left, right) in left.iter().zip(right) {
            self.loudness.next(*left, *right);
            if self.last.len() == most {
                self.last.pop_front();
            }
            self.last.push_back([*left, *right]);
            self.heard += 1;
            self.since += 1;
            let now = self.loudness.short_term();
            if self.heard >= three && now > self.loudest + 0.01 {
                (self.loudest, self.since) = (now, 0);
            }
            if self.since == after {
                self.keep();
            }
        }
    }

    // The stretch, as two sides, if enough was heard.
    fn done(mut self) -> Option<[Vec<f32>; 2]> {
        if self.since < (self.rate * AFTER_S) as usize {
            self.keep();
        }
        let kept = self.kept?;
        (kept.len() as f32 >= LEAST_S * self.rate && self.loudest > -60.0)
            .then(|| [0, 1].map(|side| kept.iter().map(|frame| frame[side]).collect()))
    }

    fn secs(&self) -> f32 {
        self.heard as f32 / self.rate
    }
}

type Finding = (JoinHandle<Option<Found>>, Arc<AtomicBool>);

/// The side of a plugin whose broad settings can be learned. The page
/// says `{"learn": "start"}`, and while the song plays is told how long
/// it has listened and how loud the loudest of it is; `"enough"` has it
/// work them out, and `"stop"` lets it all go. `"mark"` listens to a
/// record instead, and `"enough"` then tells how far its peaks stand over
/// its loudest three seconds, which is a mark to aim for. What was found is told to
/// the page, which puts it as one step to undo: the side moves nothing
/// by itself, then or ever after.
pub struct Learner<P: Plugin> {
    learns: &'static Learns,
    ear: Arc<Ear>,
    taken: u64,
    sides: [Vec<f32>; 2],
    stretch: Option<Stretch>,
    // Whether what plays is a record to take the mark from, and not the
    // song to be set for.
    marking: bool,
    finding: Option<Finding>,
    ending: Vec<Finding>,
    ticks: usize,
    of: PhantomData<fn() -> P>,
}

impl<P: Plugin> Learner<P> {
    pub fn new(learns: &'static Learns) -> Self {
        Self {
            learns,
            ear: Arc::new(Ear::new()),
            taken: 0,
            sides: Default::default(),
            stretch: None,
            marking: false,
            finding: None,
            ending: Vec::new(),
            ticks: 0,
            of: PhantomData,
        }
    }

    fn stop(&mut self) {
        self.ear.on.store(false, Ordering::Relaxed);
        self.stretch = None;
        if let Some(finding) = self.finding.take() {
            finding.1.store(false, Ordering::Relaxed);
            self.ending.push(finding);
        }
    }

    fn start(&mut self, hand: &Hand, marking: bool) {
        self.stop();
        self.marking = marking;
        let rate = f32::from_bits(self.ear.rate.load(Ordering::Acquire));
        if rate <= 0.0 {
            return say(
                hand,
                "failed",
                "\"why\":\"The host has not started it yet\"",
            );
        }
        self.taken = self.ear.tap.written();
        self.stretch = Some(Stretch::new(rate));
        self.ear.on.store(true, Ordering::Relaxed);
        self.tell(hand);
    }

    fn tell(&self, hand: &Hand) {
        if let Some(stretch) = &self.stretch {
            let loud = stretch.loudest.max(-120.0);
            let secs = stretch.secs();
            say(
                hand,
                "listening",
                &format!(
                    "\"secs\":{secs:.1},\"loud\":{loud:.1},\"mark\":{}",
                    self.marking
                ),
            );
        }
    }

    fn work(&mut self, hand: &Hand) {
        self.ear.on.store(false, Ordering::Relaxed);
        self.take();
        let Some(stretch) = self.stretch.take() else {
            return;
        };
        if self.marking && stretch.secs() >= LEAST_S && stretch.loudest > -60.0 {
            let open = stretch.loudness.true_peak() - stretch.loudest;
            return say(hand, "mark", &format!("\"open\":{open:.2}"));
        }
        let rate = stretch.rate;
        let Some(sound) = stretch.done() else {
            let why = "\"why\":\"It needs to hear at least four seconds of the song\"";
            return say(hand, "failed", why);
        };
        let (learns, settings) = (self.learns, hand.settings());
        let Some(aim) = place(P::PARAMS, learns.aim) else {
            return;
        };
        let open = P::PARAMS[aim].plain(settings[aim]) as f32;
        let wanted = Arc::new(AtomicBool::new(true));
        let still = wanted.clone();
        let thread = std::thread::Builder::new()
            .name("kit learn".into())
            .spawn(move || {
                let wanted = || still.load(Ordering::Relaxed);
                find::<P>(learns, &settings, &sound, rate, open, &wanted)
            });
        match thread {
            Ok(thread) => {
                self.finding = Some((thread, wanted));
                say(hand, "working", "\"open\":true");
            }
            Err(_) => say(
                hand,
                "failed",
                "\"why\":\"There was no room to work it out just now\"",
            ),
        }
    }

    // What the audio thread has handed over since the last time.
    fn take(&mut self) {
        let Some(stretch) = &mut self.stretch else {
            return;
        };
        let rate = f32::from_bits(self.ear.rate.load(Ordering::Acquire));
        let [left, right] = &mut self.sides;
        let (upto, whole) = self.ear.tap.after(self.taken, left, right);
        self.taken = upto;
        // Another rate, or some of it lost: what was heard before does
        // not go on from here.
        if rate != stretch.rate || !whole {
            *stretch = Stretch::new(rate);
        }
        stretch.hear(left, right);
    }
}

fn say(hand: &Hand, is: &str, more: &str) {
    hand.say(&format!("{{\"learn\":{{\"is\":\"{is}\",{more}}}}}"));
}

/// What was found, as the page is told it.
pub fn told(found: &Found) -> String {
    let sets: Vec<String> = found
        .sets
        .iter()
        .map(|(index, norm)| format!("[{index},{norm}]"))
        .collect();
    let says: Vec<String> = found.says.iter().map(|says| format!("{says:?}")).collect();
    let plain = found
        .plain_harm
        .map_or("null".to_string(), |harm| format!("{harm:.3}"));
    format!(
        "{{\"is\":\"found\",\"sets\":[{}],\"says\":[{}],\"loud\":{:.2},\"asked\":{:.2},\"harm\":{:.3},\"plain\":{plain},\"fronts\":{:.2}}}",
        sets.join(","),
        says.join(","),
        found.loud,
        found.asked,
        found.harm,
        found.fronts
    )
}

impl<P: Plugin> Side for Learner<P> {
    fn common(&self) -> Option<Common> {
        Some(self.ear.clone())
    }

    fn hear(&mut self, message: &str, hand: &Hand) {
        let asked = |what: &str| message.contains(&format!("\"learn\":\"{what}\""));
        if asked("start") {
            self.start(hand, false);
        } else if asked("mark") {
            self.start(hand, true);
        } else if asked("enough") {
            self.work(hand);
        } else if asked("how") {
            // A page that has just opened.
            self.tell(hand);
            if self.finding.is_some() {
                say(hand, "working", "\"open\":true");
            }
        } else if asked("stop") {
            self.stop();
            say(hand, "nothing", "\"why\":null");
        }
    }

    fn tick(&mut self, hand: &Hand) {
        // Joined and not only let go of: the plugin's code may be let go
        // of next.
        for (thread, _) in self
            .ending
            .extract_if(.., |(thread, _)| thread.is_finished())
        {
            let _ = thread.join();
        }
        if self.stretch.is_some() {
            self.take();
            self.ticks += 1;
            if self.ticks.is_multiple_of(6) {
                self.tell(hand);
            }
        }
        let Some((thread, _)) = self.finding.take_if(|(thread, _)| thread.is_finished()) else {
            return;
        };
        match thread.join().ok().flatten() {
            Some(found) => hand.say(&format!("{{\"learn\":{}}}", told(&found))),
            None => say(
                hand,
                "failed",
                "\"why\":\"That stretch could not be set for\"",
            ),
        }
    }
}

impl<P: Plugin> Drop for Learner<P> {
    fn drop(&mut self) {
        self.stop();
        for (thread, _) in self.ending.drain(..) {
            let _ = thread.join();
        }
    }
}
