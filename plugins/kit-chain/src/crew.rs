//! The plugins of a chain, on the host's own thread: made and let go
//! of, asked for what they save, and sent to the audio thread and
//! back as the chain is changed.
//!
//! What a person wants is a `Layout`. `lay` says it and returns at
//! once; `pump`, called now and then, brings what is played nearer to
//! it, one turn at a time (`turns`). Whoever comes in has first heard
//! the last two seconds of what they would have, on a thread of their
//! own.

use crate::guests::{Beside, Seen};
use crate::layout::{Hears, Item, Layout, Parted, Split, Step, Which};
use crate::notes::Score;
use crate::outs::{Given, MOST_OUTS, Outs};
use crate::parts::{Kind, Parter};
use crate::plan::{Gives, Joint, Place, Plan, SEATS, Seated, Source};
use crate::player::{Held as Grip, Moves, Player, Wide};
use crate::river::{self, Part};
use crate::stage::{Change, Ends, Post, Ring, Seat, Song, Stage, Who, back_for, warm};
use crate::tripwire::Tripwire;
use crate::turns::{Edit, Turn, Waits};
use crate::worn::{Levers, Worn};
use kit::look::{Copier, Guest, GuestIs};
use kit_hold::{Format, Held, Library, Refused};
use std::collections::{BTreeMap, BTreeSet, VecDeque};
use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

// How much of the song a newcomer has heard before it is heard.
const HEARS_SECONDS: f32 = 2.0;
// How long is left between turns: for a newcomer to run, and for the
// real one to get used to its new place.
const ENTER_SECONDS: f32 = 0.1;
const SETTLE_SECONDS: f32 = 2.0;
// How long a Mix by band is left alone before its step is made again
// for the wait it now needs: a border is dragged through many.
const STILL_SECONDS: f32 = 0.4;

/// Where plugins are found.
#[derive(Clone)]
pub struct Shop {
    pub folders: Vec<PathBuf>,
    pub wire: Option<Arc<Tripwire>>,
    /// Where what each song used is kept.
    pub songs: Option<PathBuf>,
}

const STOPPED: &str = "This stopped the program last time";

// What the tripwire knows a file by. A CLAP goes by its name alone, as
// it did before there was anything else, so what was refused still is.
fn wired(name: &str, format: Format) -> String {
    match format {
        Format::Clap => name.to_string(),
        Format::Vst3 => format!("{name}.vst3"),
    }
}

impl Shop {
    /// The file `which` is in on this machine.
    pub fn find(&self, which: &Which) -> Option<PathBuf> {
        let all = kit_hold::installed(&self.folders);
        let mut all = all.into_iter().filter(|one| one.name == which.file);
        let found = all.find(|one| one.format == which.format);
        found.map(|one| one.file)
    }

    // Why it is not found, which is not that it is not here at all
    // where it is here as the other. What one saved is not the
    // other's, so neither is put in for the other unasked.
    fn lacks(&self, which: &Which) -> String {
        let other = match which.format {
            Format::Clap => Format::Vst3,
            Format::Vst3 => Format::Clap,
        };
        let theirs = Which {
            format: other,
            ..which.clone()
        };
        match self.find(&theirs) {
            Some(_) => format!(
                "Only its {} is on this computer, and this is its {}",
                other.name(),
                which.format.name()
            ),
            None => Refused::Missing.to_string(),
        }
    }

    /// Does `with`, which runs something of a file's, with the tripwire
    /// out.
    pub fn over<R>(&self, name: &str, format: Format, with: impl FnOnce() -> R) -> R {
        // Whoever holds this chain says when it is done with it, and
        // what this has open is told in turn.
        kit::leaving::when_last_goes(|| {
            Library::leave();
        });
        match &self.wire {
            Some(wire) => wire.over(&wired(name, format), with),
            None => with(),
        }
    }

    /// One of `which`, as it was when `state` was saved.
    pub fn make(&self, which: &Which, state: Option<&[u8]>) -> Result<Held, String> {
        self.made(which, state, false)
    }

    /// The same as a copy of another, of which the others are told
    /// nothing.
    pub fn copy(&self, which: &Which, state: Option<&[u8]>) -> Result<Held, String> {
        self.made(which, state, true)
    }

    fn made(&self, which: &Which, state: Option<&[u8]>, copy: bool) -> Result<Held, String> {
        let file = self.find(which).ok_or_else(|| self.lacks(which))?;
        let wired = wired(&which.file, which.format);
        if self.wire.as_ref().is_some_and(|w| w.stopped(&wired)) {
            return Err(STOPPED.into());
        }
        let made = self.over(&which.file, which.format, || {
            let library = Library::open(&file)?;
            let held = match copy {
                true => library.copy(&which.id)?,
                false => library.make(&which.id)?,
            };
            state.map_or(Ok(()), |state| held.open(state))?;
            Ok(held)
        });
        made.map_err(|why: Refused| why.to_string())
    }
}

// Who has a seat, and all that is known of them here.
struct Taken {
    key: u32,
    // The seat of the one it stands in for.
    stands_in: Option<usize>,
    does: Does,
    // Whether its other half is on the stage or on its way there.
    plays: bool,
    // Whether it is to be started again once a render is over.
    owes: bool,
    late: usize,
    // For how many lanes it plays apart.
    apart: usize,
    came: Option<Arc<Ring>>,
    went: Vec<Arc<Ring>>,
    // What it plays of its own.
    voice: Option<Arc<Score>>,
}

enum Does {
    Holds {
        held: Held,
        levers: Arc<Levers>,
        moves: Arc<Moves>,
        // How its outputs are to be heard, and whether it was started
        // to have all of them so.
        outs: Arc<Outs>,
        every: bool,
        // The wait its Mix was made with, in ms, and since when it has
        // needed another.
        waits: u32,
        since: Option<usize>,
        // What shows it to whoever looks, where it cannot itself.
        seen: Option<Box<Seen>>,
    },
    Parts(Kind, Arc<Ends>),
}

// Those who are being got ready, and as far as they have heard.
struct Warming {
    stop: Arc<AtomicBool>,
    thread: Option<JoinHandle<Warm>>,
}

impl Drop for Warming {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Release);
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
    }
}

struct Warm {
    plan: Plan,
    comes: Vec<(usize, Seat)>,
    rings: Vec<(usize, Vec<Arc<Ring>>)>,
    voices: Vec<(usize, Arc<Score>)>,
    input: Arc<Ring>,
    key: Arc<Ring>,
    score: Arc<Score>,
    post: Arc<Post>,
    block: usize,
    keeps: usize,
    heard: usize,
}

impl Warm {
    // As far as the song has got, or until `stop`.
    fn on(&mut self, stop: &AtomicBool) {
        loop {
            let to = self.post.at();
            // What is no longer kept cannot be heard.
            self.heard = self.heard.max(to.saturating_sub(self.keeps));
            if to <= self.heard || stop.load(Ordering::Acquire) {
                return;
            }
            let to = to.min(self.heard + 16 * self.block);
            let (input, key, rings) = (&self.input, &self.key, &self.rings);
            let ring = |joint: Joint| match joint {
                Joint::In => Some(&**input),
                Joint::Key => Some(&**key),
                Joint::After(seat) | Joint::Lane(seat, _) => {
                    let lane = match joint {
                        Joint::Lane(_, lane) => lane,
                        _ => 0,
                    };
                    let (_, theirs) = rings.iter().find(|(has, _)| *has == seat)?;
                    theirs.get(lane).map(|ring| &**ring)
                }
            };
            let song = Song {
                hands: self.post.hands(),
                ..Song::default()
            };
            let span = (self.heard, to);
            let (host, voices) = (&self.score, &self.voices);
            let score = |from: Source| match from {
                Source::Host => Some(&**host),
                Source::Seat(seat) => {
                    let theirs = voices.iter().find(|(has, _)| *has == seat);
                    theirs.map(|(_, score)| &**score)
                }
            };
            warm(
                &self.plan,
                &mut self.comes,
                ring,
                score,
                span,
                self.block,
                &song,
            );
            self.heard = to;
        }
    }
}

/// How a step stands, for whoever looks.
#[derive(Debug, Clone, PartialEq)]
pub enum Stands {
    /// It is heard, or would be with the sound running.
    Plays,
    /// It is not here, or would not run, and why.
    Not(String),
}

pub struct Crew {
    shop: Shop,
    post: Arc<Post>,
    // The rate and the longest block it is ready for.
    at: Option<(f32, usize)>,
    // What goes into the chain and its sidechain.
    rings: Option<[Arc<Ring>; 2]>,
    // And what is played to it.
    score: Option<Arc<Score>>,
    layout: Layout,
    // What each step saves, for those that are not here and for those
    // that were taken out and may be put back.
    kept: BTreeMap<u32, Vec<u8>>,
    troubles: BTreeMap<u32, String>,
    seats: [Option<Taken>; SEATS],
    // What the audio thread was last given: with all of it to be
    // heard, and as it was sent.
    plan: Plan,
    sent: Plan,
    placed: Wanted,
    // How late the host has been told it is.
    told: usize,
    // Whether the host is to start it again before the next change.
    waits: bool,
    turns: VecDeque<Turn>,
    coming: Vec<(usize, Seat)>,
    warming: Option<Warming>,
    // A change that is not back yet, and who leaves with it.
    out: bool,
    leaving: Vec<usize>,
    gone: Vec<Taken>,
    until: usize,
    then: usize,
    rendering: bool,
    track: String,
    titles: BTreeMap<(u32, u32), String>,
    // Steps moved from inside the chain since a project last had them,
    // and when the last was.
    touched: BTreeSet<u32>,
    touched_at: Option<Instant>,
    // Whether everyone in it is a copy of another chain's.
    copies: bool,
    // What it was made of when that was last told.
    made_of: Option<(Layout, Vec<Option<u64>>)>,
    // How a step is copied for a test of it, where anyone is to look.
    copiers: Option<Copiers>,
}

// The places of a chain, what each sidechain hears, and what is heard
// after each of the notes it plays.
type Wanted = (Vec<Place>, [Option<Joint>; SEATS], [Gives; SEATS]);

/// How each step is copied for a test of it alone.
pub type Copiers = Box<dyn Fn(u32) -> Copier>;

// How long nobody has moved a setting of a step for before a project
// is given it.
const QUIET: Duration = Duration::from_millis(500);

fn seconds(rate: f32, long: f32) -> usize {
    (rate * long) as usize
}

impl Crew {
    /// One with nothing in it. It belongs to the thread it is made on.
    pub fn new(shop: Shop, post: Arc<Post>) -> Self {
        Self {
            shop,
            post,
            at: None,
            rings: None,
            score: None,
            layout: Layout::default(),
            kept: BTreeMap::new(),
            troubles: BTreeMap::new(),
            seats: std::array::from_fn(|_| None),
            plan: Plan::default(),
            sent: Plan::default(),
            placed: (Vec::new(), [None; SEATS], [Gives::Nothing; SEATS]),
            told: 0,
            waits: false,
            turns: VecDeque::new(),
            coming: Vec::new(),
            warming: None,
            out: false,
            leaving: Vec::new(),
            gone: Vec::new(),
            until: 0,
            then: 0,
            rendering: false,
            track: String::new(),
            titles: BTreeMap::new(),
            touched: BTreeSet::new(),
            touched_at: None,
            copies: false,
            made_of: None,
            copiers: None,
        }
    }

    /// One that is itself a copy, of which nobody else is told.
    pub fn of_copies(shop: Shop, post: Arc<Post>) -> Self {
        Self {
            copies: true,
            ..Self::new(shop, post)
        }
    }

    /// What has lately come into the chain and into its sidechain, and
    /// at what rate. `None` before anything plays.
    pub fn lately(&self) -> Option<(f32, [Arc<Ring>; 2])> {
        Some((self.at?.0, self.rings.clone()?))
    }

    /// What has lately been played to it.
    pub fn score(&self) -> Option<Arc<Score>> {
        self.score.clone()
    }

    /// What the chain is made of, for whoever looks at it, where that
    /// has changed since this was last asked: as a project has it, with
    /// the number each step of ours goes by while it lives.
    pub fn made_of(&mut self) -> Option<String> {
        let keys = self.layout.steps().map(|step| step.key);
        let uids: Vec<_> = keys.map(|key| self.uid(key)).collect();
        let told = (self.layout.clone(), uids);
        if self.made_of.as_ref() == Some(&told) {
            return None;
        }
        let words = told.0.write_with(|key| self.uid(key));
        self.made_of = Some(told);
        Some(words.to_string())
    }

    // The number a step is looked at by: its own, or the one it is
    // shown under.
    fn uid(&self, key: u32) -> Option<u64> {
        match &self.taken(key)?.does {
            Does::Holds { held, seen, .. } => match seen {
                Some(seen) => Some(seen.guest.uid()),
                None => held.uid(),
            },
            Does::Parts(..) => None,
        }
    }

    /// Has each step that is not ours be one that can be looked at, a
    /// test of it going through what `copiers` makes.
    pub fn shows_guests(&mut self, copiers: Copiers) {
        self.copiers = Some(copiers);
    }

    /// Those that are.
    pub fn guests(&self) -> Vec<Arc<Guest>> {
        let seated = self.seats.iter().flatten();
        let seen = seated.filter_map(|taken| match &taken.does {
            Does::Holds { seen, .. } => Some(seen.as_ref()?.guest.clone()),
            Does::Parts(..) => None,
        });
        seen.collect()
    }

    /// Tells whoever looks at one how it is now.
    pub fn tend_guests(&mut self) {
        let Some((rate, _)) = self.at else {
            return;
        };
        for taken in self.seats.iter_mut().flatten() {
            let Does::Holds {
                held,
                seen: Some(seen),
                ..
            } = &mut taken.does
            else {
                continue;
            };
            let Some(step) = self.layout.step(taken.key) else {
                continue;
            };
            let (ins, outs) = held.channels();
            let is = GuestIs {
                name: step.which.name.clone(),
                maker: step.which.maker.clone(),
                version: step.which.version.clone(),
                known_by: step.which.id.clone(),
                track: self.track.clone(),
                kept_as: step.key.into(),
                wide: [ins as u32, outs as u32],
                settings: Vec::new(),
            };
            seen.tend(held, is, rate);
        }
    }

    /// Which settings of a step have to be turned, and to where in its
    /// own units, for it to stand at `values`: as whoever looks at it
    /// was told of them.
    pub fn turns(&self, key: u32, values: &[f64]) -> Option<Vec<(u32, f64)>> {
        match &self.taken(key)?.does {
            Does::Holds { held, seen, .. } => Some(seen.as_ref()?.turns(held, values)),
            Does::Parts(..) => None,
        }
    }

    pub fn shop(&self) -> &Shop {
        &self.shop
    }

    pub fn layout(&self) -> &Layout {
        &self.layout
    }

    /// Whether what is played is what is wanted.
    pub fn is_done(&self) -> bool {
        let still = self.turns.is_empty() && self.warming.is_none() && !self.out;
        still && !self.waits && self.at.is_some() && self.placed == self.wanted()
    }

    /// Whether a change waits for the host to start it again.
    pub fn waits(&self) -> bool {
        self.waits
    }

    /// Lets go of everyone. Nothing may be playing.
    pub fn clear(&mut self) {
        self.halt();
        drop(self.post.clear());
        self.gone.clear();
        self.seats.iter_mut().for_each(|seat| *seat = None);
        self.at = None;
    }

    /// Says whether the host is about to render: `prepare` follows.
    pub fn rendering(&mut self, on: bool) {
        self.rendering = on;
        for taken in self.seats.iter().flatten() {
            if let Does::Holds { held, seen, .. } = &taken.does {
                held.rendering(on);
                if let Some(seen) = seen {
                    seen.guest.rendering(on);
                }
            }
        }
    }

    /// How long the chain rings on, in samples: `None` for as long as
    /// it likes.
    pub fn tail(&self) -> Option<u32> {
        let real = self.seats.iter().flatten().filter(|t| t.plays);
        let mut all = real.map(|taken| match &taken.does {
            Does::Holds { held, .. } => held.tail(),
            Does::Parts(..) => Some(0),
        });
        all.try_fold(0u32, |sum, one| Some(sum.saturating_add(one?)))
    }

    /// Says which track the chain is on: each step goes by that and
    /// its place, so whoever looks for it finds it.
    pub fn on_track(&mut self, track: &str) {
        if self.track != track {
            self.track = track.to_string();
            self.name();
        }
    }

    fn name(&self) {
        for (k, step) in self.layout.steps().enumerate() {
            let place = match self.track.as_str() {
                "" => format!("Chain, {}", k + 1),
                track => format!("{track}, {}", k + 1),
            };
            self.with(step.key, |held| held.on_track(&place));
        }
    }

    // Whether it is left out for having given what was not sound.
    fn is_out(&self, key: u32) -> bool {
        self.taken(key).is_some_and(|taken| match &taken.does {
            Does::Holds { levers, .. } => levers.is_out(),
            Does::Parts(..) => false,
        })
    }

    /// How a step stands, or `None` where there is no such step.
    pub fn stands(&self, key: u32) -> Option<Stands> {
        self.layout.step(key)?;
        let out = self.is_out(key);
        Some(match self.troubles.get(&key) {
            Some(why) => Stands::Not(why.clone()),
            None if out => Stands::Not("What it gave was not sound, so it is left out".into()),
            None => Stands::Plays,
        })
    }

    /// Has a step that would not run tried once more.
    pub fn try_again(&mut self, key: u32) {
        self.troubles.remove(&key);
        if let Some(step) = self.layout.step(key)
            && let Some(wire) = &self.shop.wire
        {
            wire.forgive(&wired(&step.which.file, step.which.format));
        }
        if let Some(Does::Holds { levers, .. }) = self.taken(key).map(|t| &t.does) {
            levers.try_again();
        }
    }

    /// What the outputs of a step are called, where it has more than
    /// one: those that can be heard.
    pub fn outputs(&self, key: u32) -> Option<Vec<String>> {
        let all = self.with(key, Held::outputs)?.into_iter().take(MOST_OUTS);
        let named = all.zip(1..).map(|(out, at)| match out.name.trim() {
            "" => format!("Output {at}"),
            name => name.to_string(),
        });
        let named: Vec<String> = named.collect();
        (named.len() > 1).then_some(named)
    }

    /// Does `with` to the plugin of a step.
    pub fn with<R>(&self, key: u32, with: impl FnOnce(&Held) -> R) -> Option<R> {
        match &self.taken(key)?.does {
            Does::Holds { held, .. } => Some(with(held)),
            Does::Parts(..) => None,
        }
    }

    /// Moves a setting of a step, in its own units.
    pub fn set(&mut self, key: u32, id: u32, value: f64) {
        self.touch([key]);
        for taken in self.seats.iter().flatten().filter(|t| t.key == key) {
            if let Does::Holds { held, moves, .. } = &taken.does {
                moves.set(id, held.to_play(id, value));
            }
        }
    }

    /// The numbers and the settings that moved by themselves.
    pub fn moved(&mut self) -> Vec<(u32, kit_hold::Moved)> {
        let real = self
            .seats
            .iter()
            .flatten()
            .filter(|t| t.stands_in.is_none());
        let moved = real.filter_map(|taken| match &taken.does {
            Does::Holds { held, moves, .. } => {
                let all = moves.moved().into_iter();
                let key = taken.key;
                Some(all.map(move |one| (key, held.from_play(one))))
            }
            Does::Parts(..) => None,
        });
        let moved: Vec<_> = moved.flatten().collect();
        self.touch(moved.iter().map(|(key, _)| *key));
        moved
    }

    // Leaves what there is to look at where it can be found.
    fn show(&self) {
        let rings = self.at.zip(self.rings.as_ref());
        let river = rings.map(|((rate, _), [input, _])| {
            let come = vec![Part {
                ring: input.clone(),
                late: 0,
                gain: 1.0,
                to: 0,
            }];
            (rate, self.joints(come))
        });
        *self.post.river.lock().unwrap_or_else(|e| e.into_inner()) = river;
    }

    // Every joint there is to look at, `come` being what goes into the
    // chain. What is not here is gone by and has none.
    fn joints(&self, come: Vec<Part>) -> Vec<river::Joint> {
        let joint = |key, lane, parts: &Vec<Part>| river::Joint {
            key,
            lane,
            parts: parts.clone(),
            levers: None,
        };
        let went = |key: u32, lane: usize| {
            let seat = self.seat(key)?;
            let taken = self.seats[seat].as_ref()?;
            let part = Part {
                ring: taken.went.get(lane)?.clone(),
                late: self.plan.arrives[seat] + taken.late,
                gain: 1.0,
                to: 0,
            };
            Some((part, taken))
        };
        let step = |all: &mut Vec<river::Joint>, now: &mut Vec<Part>, key: u32, ahead: usize| {
            let Some((part, taken)) = went(key, 0) else {
                return;
            };
            now.retain(|part| (1..ahead).contains(&part.to));
            now.push(part);
            now.extend((1..=taken.apart).filter_map(|to| {
                let (part, _) = went(key, to)?;
                Some(Part { to, ..part })
            }));
            let levers = match &taken.does {
                Does::Holds { levers, .. } => Some(levers.clone()),
                Does::Parts(..) => None,
            };
            all.push(river::Joint {
                levers,
                ..joint(key, None, now)
            });
        };
        let mut all = vec![joint(0, None, &come)];
        let mut now = come;
        for (nth, item) in self.layout.items.iter().enumerate() {
            // How many lanes the next split by output has, which what is
            // for one of them goes straight to.
            let next = self.layout.items[nth + 1..].iter();
            let ahead = next.filter_map(|item| match item {
                Item::Split(split) if split.parted == Parted::Outs => Some(split.lanes.len()),
                _ => None,
            });
            let ahead = ahead.take(1).sum();
            let split = match item {
                Item::Step(one) => {
                    step(&mut all, &mut now, one.key, ahead);
                    continue;
                }
                Item::Split(split) => split,
            };
            let mut out = Vec::new();
            if let Parted::By(_) = split.parted
                && went(split.key, 0).is_some()
            {
                let goes_by = |part: &Part| (1..ahead).contains(&part.to);
                out.extend(now.iter().filter(|part| goes_by(part)).cloned());
            }
            let before = now.clone();
            for (lane, steps) in split.lanes.iter().enumerate() {
                let (mut goes, share) = match split.parted {
                    Parted::Alike => (before.clone(), 1.0 / split.lanes.len() as f32),
                    Parted::Outs => {
                        let to = |part: &Part| match part.to < split.lanes.len() {
                            true => part.to,
                            false => 0,
                        };
                        let theirs = before.iter().filter(|part| to(part) == lane);
                        let theirs = theirs.map(|part| Part {
                            to: 0,
                            ..part.clone()
                        });
                        (theirs.collect(), 1.0)
                    }
                    Parted::By(_) => match went(split.key, lane) {
                        Some((part, _)) => (vec![part], 1.0),
                        // Nothing parts it: all of it is in the first.
                        None if lane == 0 => (before.clone(), 1.0),
                        None => continue,
                    },
                };
                all.push(joint(split.key, Some(lane), &goes));
                for one in steps {
                    step(&mut all, &mut goes, one.key, ahead);
                }
                out.extend(goes.into_iter().map(|part| Part {
                    gain: part.gain * share,
                    ..part
                }));
            }
            now = out;
            all.push(joint(split.key, None, &now));
        }
        all
    }

    /// Whether a step has a sidechain of its own to hear.
    pub fn is_keyed(&self, key: u32) -> bool {
        self.with(key, |held| !held.keys().is_empty()) == Some(true)
    }

    /// Whether a step makes a sound of its own from what is played to it.
    pub fn is_instrument(&self, key: u32) -> bool {
        self.with(key, Held::is_instrument) == Some(true)
    }

    /// Whether notes and controllers can be played to a step.
    pub fn takes_notes(&self, key: u32) -> bool {
        self.with(key, Held::takes_notes) == Some(true)
    }

    /// What is heard after a step of the notes it plays, unless a person
    /// says otherwise. `None` for one that plays none.
    pub fn gives(&self, key: u32) -> Option<Gives> {
        self.with(key, |held| {
            held.gives_notes().then(|| match held.is_note_effect() {
                true => Gives::Instead,
                false => Gives::Nothing,
            })
        })?
    }

    /// What a step calls one of its settings that a Hand has hold of.
    pub fn title(&self, key: u32, id: u32) -> Option<&str> {
        self.titles.get(&(key, id)).map(String::as_str)
    }

    // ---- What is wanted

    /// Has the chain be `layout`, as soon as it can be.
    pub fn lay(&mut self, mut layout: Layout) {
        // A number that has been given stays given, whatever an undo
        // goes back to: what its plugin saved is kept under it.
        layout.last = layout.last.max(self.layout.last);
        self.layout = layout;
        self.waits = false;
        self.fit();
    }

    /// Has whatever is new from here on have a number past `last`.
    pub fn counts_past(&mut self, last: u32) {
        self.layout.last = self.layout.last.max(last);
    }

    /// Keeps what each step of a preset's chain saved, and gives that
    /// chain numbered so that it can be laid here in place of what
    /// there is, or beside what there was if that is brought back.
    pub fn take_in(&mut self, layout: &Layout, states: Vec<(u32, Vec<u8>)>) -> Layout {
        let (layout, now) = layout.numbered_past(self.layout.last);
        self.layout.last = layout.last;
        let states = states.into_iter();
        self.kept
            .extend(states.filter_map(|(key, state)| Some((*now.get(&key)?, state))));
        layout
    }

    // Everything of the layout that takes no new plan.
    fn fit(&mut self) {
        for taken in self.seats.iter_mut().flatten() {
            match &mut taken.does {
                Does::Holds {
                    held,
                    levers,
                    moves,
                    outs,
                    ..
                } => {
                    let Some(step) = self.layout.step(taken.key) else {
                        continue;
                    };
                    levers.set(step.wear);
                    outs.set(step.outs.as_deref());
                    let grips = self.layout.grips.iter().filter(|g| g.step == step.key);
                    let grips: Vec<_> = grips.collect();
                    if grips.is_empty() {
                        moves.hold(&[]);
                        continue;
                    }
                    let settings = held.settings();
                    let mut grip = |grip: &&crate::layout::Grip| {
                        let setting = settings.iter().find(|s| s.id == grip.id)?;
                        let title = setting.title.clone();
                        self.titles.insert((step.key, grip.id), title);
                        let end = |at: f64| {
                            let at = at.clamp(setting.lo, setting.hi);
                            held.to_play(grip.id, at)
                        };
                        let step = || held.step_in_play(setting);
                        Some(Grip {
                            hand: grip.hand,
                            id: grip.id,
                            from: end(grip.from),
                            to: end(grip.to),
                            step: setting.stepped.then(step),
                        })
                    };
                    moves.hold(&grips.iter().filter_map(&mut grip).collect::<Vec<_>>());
                }
                Does::Parts(kind, ends) => {
                    let split = self.layout.splits().find(|s| s.key == taken.key);
                    if let Some(Parted::By(new)) = split.map(|s| s.parted)
                        && kind.turns_to(&new)
                    {
                        *kind = new;
                        ends.set(new);
                    }
                }
            }
        }
    }

    fn position(&self, key: u32) -> Option<usize> {
        let real = |taken: &Taken| taken.key == key && taken.stands_in.is_none();
        self.seats
            .iter()
            .position(|seat| seat.as_ref().is_some_and(real))
    }

    fn taken(&self, key: u32) -> Option<&Taken> {
        self.seats[self.position(key)?].as_ref()
    }

    // Where whoever has this number sits, if they can play.
    fn seat(&self, key: u32) -> Option<usize> {
        let seat = self.position(key)?;
        let taken = self.seats[seat].as_ref()?;
        let fits = match &taken.does {
            Does::Holds { .. } => self.layout.step(key).is_some(),
            Does::Parts(kind, _) => self.layout.splits().any(|split| {
                split.key == key && matches!(split.parted, Parted::By(new) if kind.turns_to(&new))
            }),
        };
        (fits && taken.plays).then_some(seat)
    }

    fn wanted(&self) -> Wanted {
        let mut keys = [None; SEATS];
        let mut gives = [Gives::Nothing; SEATS];
        for step in self.layout.steps() {
            // One that is off is gone by, by notes as by the sound.
            if let Some(seat) = self.seat(step.key)
                && let Some(usual) = self.gives(step.key)
                && step.wear.on
                && !self.is_out(step.key)
            {
                gives[seat] = step.gives.unwrap_or(usual);
            }
            let has_one = self.with(step.key, |held| !held.keys().is_empty());
            if let Some(seat) = self.seat(step.key)
                && has_one == Some(true)
            {
                keys[seat] = Some(match step.hears {
                    Hears::Track => Joint::Key,
                    Hears::In => Joint::In,
                    Hears::After(key) => self.seat(key).map_or(Joint::In, Joint::After),
                });
            }
        }
        (self.layout.places(|key| self.seat(key)), keys, gives)
    }

    fn lates(&self) -> [Option<usize>; SEATS] {
        std::array::from_fn(|seat| Some(self.seats[seat].as_ref()?.late))
    }

    fn aparts(&self) -> [usize; SEATS] {
        std::array::from_fn(|seat| self.seats[seat].as_ref().map_or(0, |taken| taken.apart))
    }

    // `plan` with only the step a person would hear alone, if any.
    fn heard(&self, plan: &Plan) -> Plan {
        let alone = self.layout.solo.and_then(|key| self.seat(key));
        match alone.and_then(|seat| Some((seat, self.seats[seat].as_ref()?))) {
            Some((seat, taken)) if !plan.gives.is_empty() => {
                let there = Seated {
                    late: Some(taken.late),
                    apart: taken.apart,
                    ..Seated::default()
                };
                plan.alone(seat, &there)
            }
            _ => plan.clone(),
        }
    }

    // ---- Who plays

    // The half of `seat`'s that plays, ready to go to the stage.
    fn start(&mut self, seat: usize) -> Result<Seat, String> {
        let (rate, block) = self.at.ok_or("Nothing is playing")?;
        let back = back_for(rate);
        let taken = self.seats[seat].as_mut().ok_or("Nobody is there")?;
        let who = match &mut taken.does {
            Does::Parts(kind, ends) => {
                let parter = Parter::new(rate, *kind);
                taken.late = parter.late();
                Who::Parts(Box::new(parter), ends.clone())
            }
            Does::Holds {
                held,
                levers,
                moves,
                waits,
                since,
                seen,
                outs,
                every,
            } => {
                *every = outs.every();
                held.every_output(*every);
                let runs = held.start(rate as f64, block);
                let runs = runs.map_err(|why| why.to_string())?;
                // Asked once it is started: that is when one may turn
                // out to have others than it had.
                let ins = held.channels().0;
                let gives: Vec<usize> = held.outputs().iter().map(|out| out.channels).collect();
                let mute = gives.iter().all(|many| *many == 0);
                if mute && !held.gives_notes() {
                    return Err("It gives no sound out".into());
                }
                let adds = held.is_instrument() || mute;
                let wide = Wide {
                    ins,
                    key: held.keys().first().copied().unwrap_or(0),
                    adds,
                };
                let late = held.latency() as usize;
                let guest = seen.as_ref().map(|seen| seen.guest.clone());
                let beside = guest.map(|guest| Beside::new(guest, rate, late, block));
                // One with a single output has nothing to keep apart, and
                // what an effect gives is matched and mixed as one.
                let how = (*every, adds && gives.len() > 1);
                let given = || Given::new(outs.clone(), how, &gives, rate, block);
                let given = (!mute).then(given);
                taken.apart = given.as_ref().map_or(0, Given::apart);
                let player = Player::new(runs, wide, given, moves.clone(), beside, block);
                let player = Box::new(player);
                (*waits, *since) = (levers.wear().mix.latency_ms(), None);
                let worn = Worn::new(rate, player, late, levers.clone(), block);
                taken.late = worn.late();
                let apart = taken.apart;
                Who::Plays(Box::new(if adds { worn.adding(apart) } else { worn }))
            }
        };
        let plays = match &taken.does {
            Does::Holds { held, .. } if held.gives_notes() => Some(held.latency() as usize),
            _ => None,
        };
        let made = Seat::new(who, back, block).with_apart(taken.apart, back, block);
        let made = match plays {
            Some(late) => made.that_plays(late),
            None => made,
        };
        taken.voice = made.voice.as_ref().map(|voice| voice.score.clone());
        taken.came = Some(made.came.clone());
        taken.went = made.went.clone();
        (taken.plays, taken.owes) = (true, false);
        Ok(made)
    }

    fn made(&self, which: &Which, state: Option<&[u8]>) -> Result<Held, String> {
        let held = match self.copies {
            true => self.shop.copy(which, state)?,
            false => self.shop.make(which, state)?,
        };
        held.rendering(self.rendering);
        Ok(held)
    }

    fn sit(&mut self, key: u32, stands_in: Option<usize>, does: Does) -> Option<usize> {
        let seat = self.seats.iter().position(Option::is_none)?;
        self.seats[seat] = Some(Taken {
            key,
            stands_in,
            does,
            plays: false,
            owes: false,
            late: 0,
            apart: 0,
            came: None,
            went: Vec::new(),
            voice: None,
        });
        Some(seat)
    }

    // Makes whoever the layout has that nobody plays yet. A step that
    // cannot be had is gone by, and says why.
    fn hire(&mut self) -> Vec<(usize, Seat)> {
        let steps: Vec<Step> = self.layout.steps().cloned().collect();
        let splits: Vec<Split> = self.layout.splits().cloned().collect();
        let mut comes = Vec::new();
        for split in splits {
            let Parted::By(kind) = split.parted else {
                continue;
            };
            if self.seat(split.key).is_some() {
                continue;
            }
            // One that parts it another way is another: the first goes
            // under no number.
            if let Some(old) = self.position(split.key)
                && let Some(old) = self.seats[old].as_mut()
            {
                old.key = 0;
            }
            let does = Does::Parts(kind, Arc::new(Ends::new(kind)));
            let seat = self.sit(split.key, None, does);
            comes.extend(seat.and_then(|seat| Some((seat, self.start(seat).ok()?))));
        }
        for step in steps {
            let known = self.position(step.key);
            if self.seat(step.key).is_some() || self.troubles.contains_key(&step.key) {
                continue;
            }
            let seat = match known {
                Some(seat) => Ok(Some(seat)),
                None => {
                    let state = self.kept.get(&step.key).map(Vec::as_slice);
                    self.made(&step.which, state).map(|held| {
                        let strange = held.uid().is_none();
                        let copiers = self.copiers.as_ref().filter(|_| strange);
                        let seen = copiers.map(|of| Box::new(Seen::new(of(step.key))));
                        if let Some(seen) = &seen {
                            seen.guest.rendering(self.rendering);
                        }
                        let does = Does::Holds {
                            seen,
                            held,
                            levers: Arc::new(Levers::new(step.wear)),
                            moves: Arc::default(),
                            outs: Arc::new(Outs::new(step.outs.as_deref())),
                            every: false,
                            waits: 0,
                            since: None,
                        };
                        self.sit(step.key, None, does)
                    })
                }
            };
            let went = seat.and_then(|seat| {
                let seat = seat.ok_or("There is no room for it")?;
                Ok((seat, self.start(seat)?))
            });
            match went {
                Ok(come) => comes.push(come),
                Err(why) => {
                    self.troubles.insert(step.key, why);
                }
            }
        }
        if !comes.is_empty() {
            self.fit();
            self.name();
        }
        comes
    }

    // A copy of whoever is in `seat`, to stand in for them.
    fn copy(&mut self, seat: usize) -> Option<(usize, Seat)> {
        let taken = self.seats[seat].as_ref()?;
        let key = taken.key;
        let does = match &taken.does {
            Does::Parts(kind, ends) => Does::Parts(*kind, ends.clone()),
            Does::Holds {
                held, levers, outs, ..
            } => {
                let step = self.layout.step(key).filter(|step| !step.alone)?;
                let state = held.save().ok()?;
                Does::Holds {
                    // The real one is what is looked at.
                    seen: None,
                    held: self.shop.copy(&step.which, Some(&state)).ok()?,
                    levers: levers.clone(),
                    moves: Arc::default(),
                    outs: outs.clone(),
                    every: false,
                    waits: 0,
                    since: None,
                }
            }
        };
        if let Does::Holds { held, .. } = &does {
            held.rendering(self.rendering);
        }
        let other = self.sit(key, Some(seat), does)?;
        let made = self.start(other).ok();
        let alike = self.seats[other].as_ref()?.late == self.seats[seat].as_ref()?.late;
        match made.filter(|_| alike) {
            Some(made) => Some((other, made)),
            None => {
                self.seats[other] = None;
                None
            }
        }
    }

    // Someone who is on no stage any more. What they save is kept, in
    // case they are put back.
    fn let_go(&mut self, seat: usize) {
        let Some(taken) = self.seats[seat].as_mut() else {
            return;
        };
        taken.plays = false;
        if taken.stands_in.is_none() && self.layout.step(taken.key).is_some() {
            return;
        }
        if let Does::Holds { held, .. } = &taken.does
            && taken.stands_in.is_none()
            && let Ok(state) = held.save()
        {
            self.kept.insert(taken.key, state);
        }
        self.seats[seat] = None;
    }

    // ---- Bringing it about

    /// Brings what is played nearer to what is wanted. Gives how late
    /// the chain would be where the host has to start it again first.
    pub fn pump(&mut self) -> Option<usize> {
        if let Some(lost) = self.post.found() {
            // A stage was made without us: we come on to it now, as for
            // a project that is opened as it plays.
            self.at = Some((lost.rate, lost.block));
            (self.told, self.rings) = (lost.late, Some(lost.rings));
            self.score = Some(lost.score);
            let states = self.save();
            return self.open(self.layout.clone(), states);
        }
        let (rate, block) = self.at?;
        let again = self.tend(rate);
        while let Some(back) = self.post.take() {
            let whole = back.at_once;
            drop(back);
            if whole {
                self.gone.clear();
            }
            // One from before a project was opened is nobody's now.
            if self.gone.is_empty() {
                self.came_back();
            }
        }
        if self.out {
            return None;
        }
        if let Some(mut warming) = self.warming.take() {
            let thread = warming.thread.take_if(|thread| thread.is_finished());
            let Some(thread) = thread else {
                self.warming = Some(warming);
                return None;
            };
            if let Ok(mut warm) = thread.join() {
                warm.on(&AtomicBool::new(false));
                self.coming = warm.comes;
            }
        }
        if !self.turns.is_empty() {
            if self.post.at() >= self.until {
                self.turn();
            }
            return None;
        }
        if !again.is_empty() {
            self.rest(again);
            return None;
        }
        self.begin(rate, block)
    }

    // Lets each plugin do what it asked to have done here. Gives the
    // seats of those who have to be started again.
    fn tend(&mut self, rate: f32) -> Vec<usize> {
        let at = self.post.at();
        let still = seconds(rate, STILL_SECONDS);
        let (mut again, mut touched) = (Vec::new(), Vec::new());
        for (seat, taken) in self.seats.iter_mut().enumerate() {
            let Some(taken) = taken.as_mut() else {
                continue;
            };
            let Does::Holds {
                held,
                levers,
                waits,
                since,
                seen,
                outs,
                every,
                ..
            } = &mut taken.does
            else {
                continue;
            };
            let asked = held.tend();
            if let Some(seen) = seen.as_mut().filter(|_| asked.settings) {
                seen.forget();
            }
            if taken.stands_in.is_none() && (asked.changed || !asked.moved.is_empty()) {
                touched.push(taken.key);
            }
            *since = match levers.wear().mix.latency_ms() == *waits {
                true => None,
                false => since.or(Some(at)),
            };
            let settled = since.is_some_and(|since| at >= since + still);
            let real = taken.stands_in.is_none() && taken.plays;
            let other = outs.every() != *every;
            taken.owes |= real && (asked.restart || asked.latency || settled || other);
            // A render goes by faster than anyone could catch up with:
            // they play on as they were, and are started again by the
            // `prepare` that comes after it.
            if taken.owes && real && !self.rendering {
                again.push(seat);
            }
        }
        self.touch(touched);
        again
    }

    fn touch(&mut self, keys: impl IntoIterator<Item = u32>) {
        for key in keys {
            self.touched.insert(key);
            self.touched_at = Some(Instant::now());
        }
    }

    /// The steps whose settings were moved from inside the chain, once
    /// nobody has moved one for a moment, for a project to have.
    pub fn touched(&mut self) -> BTreeSet<u32> {
        match self.touched_at {
            Some(at) if at.elapsed() >= QUIET => {
                self.touched_at = None;
                std::mem::take(&mut self.touched)
            }
            _ => BTreeSet::new(),
        }
    }

    fn came_back(&mut self) {
        self.out = false;
        for seat in std::mem::take(&mut self.leaving) {
            self.let_go(seat);
        }
        self.until = self.post.at() + self.then;
    }

    fn send(&mut self, change: Change, then: usize) {
        self.sent = change.plan.clone();
        drop(self.post.send(Box::new(change)));
        self.show();
        (self.out, self.then) = (true, then);
    }

    fn turn(&mut self) {
        let Some(turn) = self.turns.pop_front() else {
            return;
        };
        let comes = |seat: &(usize, Seat)| turn.comes.contains(&seat.0);
        let (now, later) = std::mem::take(&mut self.coming)
            .into_iter()
            .partition(comes);
        let now: Vec<(usize, Seat)> = now;
        self.coming = later;
        let mut seats: Vec<_> = now
            .into_iter()
            .map(|(seat, who)| (seat, Some(who)))
            .collect();
        seats.extend(turn.goes.iter().map(|seat| (*seat, None)));
        let change = Change {
            plan: self.heard(&turn.plan),
            seats,
            at_once: false,
        };
        self.plan = turn.plan;
        self.leaving = turn.goes;
        self.send(change, turn.then);
    }

    // Takes those in `again` off the stage, in silence: they are
    // started afresh and come back as anyone does who is new.
    fn rest(&mut self, again: Vec<usize>) {
        let silent = |plan: &Plan| Plan {
            gives: Vec::new(),
            ..plan.clone()
        };
        let turn = |plan: Plan, goes: Vec<usize>| Turn {
            plan,
            comes: Vec::new(),
            goes,
            then: 0,
        };
        self.turns.push_back(turn(silent(&self.plan), Vec::new()));
        for seat in &again {
            if let Some(taken) = self.seats[*seat].as_mut() {
                taken.plays = false;
            }
        }
        let (places, keys, gives) = self.wanted();
        let (lates, aparts) = (self.lates(), self.aparts());
        let seated = std::array::from_fn(|seat| Seated {
            late: lates[seat],
            no_sooner: self.plan.arrives[seat],
            key: keys[seat],
            gives: gives[seat],
            apart: aparts[seat],
        });
        let left = Plan::of(&places, &seated, self.plan.late);
        self.turns.push_back(turn(silent(&left), again));
        self.placed = (places, keys, gives);
        self.turn();
    }

    fn begin(&mut self, rate: f32, block: usize) -> Option<usize> {
        if self.waits {
            return None;
        }
        let mut comes = self.hire();
        let wanted = self.wanted();
        if wanted == self.placed && comes.is_empty() {
            let plan = self.heard(&self.plan);
            if plan != self.sent {
                let change = Change {
                    plan,
                    ..Change::default()
                };
                self.send(change, 0);
            }
            return None;
        }
        let (plan, lates, aparts) = (self.plan.clone(), self.lates(), self.aparts());
        let (places, keys, gives) = &wanted;
        let edit = Edit::of(&plan, places, &lates, keys, gives, &aparts);
        if edit.late() > self.told {
            for (seat, who) in comes {
                drop(who);
                if let Some(taken) = self.seats[seat].as_mut() {
                    taken.plays = false;
                }
            }
            let late = edit.late();
            self.waits = true;
            // Whoever is there goes on without them meanwhile.
            if self.plan.gives.is_empty() {
                self.go_on();
            }
            return Some(late);
        }

        let mut stand_ins = Vec::new();
        if self.layout.solo.is_none() {
            for seat in &edit.moved {
                let Some((other, who)) = self.copy(*seat) else {
                    break;
                };
                stand_ins.push((*seat, other));
                comes.push((other, who));
            }
        }
        if stand_ins.len() < edit.moved.len() {
            // All of them or none.
            let others: Vec<usize> = stand_ins.drain(..).map(|(_, other)| other).collect();
            comes.retain(|(seat, _)| !others.contains(seat));
            others.into_iter().for_each(|seat| self.seats[seat] = None);
        }
        let waits = Waits {
            enter: seconds(rate, ENTER_SECONDS),
            settle: seconds(rate, SETTLE_SECONDS),
        };
        self.turns = edit.turns(&stand_ins, waits).into();
        self.placed = wanted;
        self.until = 0;
        match comes.is_empty() {
            true => self.turn(),
            false => self.warm(comes, rate, block),
        }
        None
    }

    // Has what is on the stage heard, after a silence.
    fn go_on(&mut self) {
        let (lates, aparts) = (self.lates(), self.aparts());
        let seated = std::array::from_fn(|seat| Seated {
            late: lates[seat].filter(|_| self.seats[seat].as_ref().is_some_and(|t| t.plays)),
            no_sooner: self.plan.arrives[seat],
            key: self.placed.1[seat],
            gives: self.placed.2[seat],
            apart: aparts[seat],
        });
        self.plan = Plan::of(&self.placed.0, &seated, self.plan.late);
        let change = Change {
            plan: self.heard(&self.plan),
            ..Change::default()
        };
        self.send(change, 0);
    }

    fn warm(&mut self, comes: Vec<(usize, Seat)>, rate: f32, block: usize) {
        let first = self.turns.iter().find(|turn| !turn.comes.is_empty());
        let (Some(turn), Some([input, key]), Some(score)) = (first, &self.rings, &self.score)
        else {
            self.coming = comes;
            return;
        };
        let on_stage = self.seats.iter().enumerate();
        let rings = on_stage.filter_map(|(seat, t)| Some((seat, t.as_ref()?.went.clone())));
        let on_stage = self.seats.iter().enumerate();
        let voices = on_stage.filter_map(|(seat, t)| Some((seat, t.as_ref()?.voice.clone()?)));
        let mut warm = Warm {
            plan: turn.plan.clone(),
            comes,
            rings: rings.collect(),
            voices: voices.collect(),
            input: input.clone(),
            key: key.clone(),
            score: score.clone(),
            post: self.post.clone(),
            block,
            keeps: back_for(rate) - block,
            heard: self.post.at().saturating_sub(seconds(rate, HEARS_SECONDS)),
        };
        let stop = Arc::new(AtomicBool::new(false));
        let stops = stop.clone();
        let thread = std::thread::spawn(move || {
            warm.on(&stops);
            warm
        });
        self.warming = Some(Warming {
            stop,
            thread: Some(thread),
        });
    }

    // Everything under way is let be: whoever was on their way has not
    // got there.
    fn halt(&mut self) {
        if let Some(mut warming) = self.warming.take() {
            warming.stop.store(true, Ordering::Release);
            if let Some(thread) = warming.thread.take() {
                drop(thread.join());
            }
        }
        self.turns.clear();
        self.coming.clear();
        self.leaving.clear();
        (self.out, self.waits, self.until, self.then) = (false, false, 0, 0);
    }

    /// The stage for a host that is about to play at `rate` in blocks
    /// of up to `block`, with everything wanted on it. `was` is the one
    /// from before, which nothing plays now: where it is of the same
    /// kind whoever stays plays on. It is no less late than `told`.
    pub fn prepare(&mut self, was: Option<Stage>, rate: f32, block: usize, told: usize) -> Stage {
        self.halt();
        drop(self.post.clear());
        let was = was.filter(|_| self.at == Some((rate, block)));
        self.at = Some((rate, block));
        for (seat, taken) in self.seats.iter_mut().enumerate() {
            let Some(taken) = taken else {
                continue;
            };
            // Whoever is on it may be another who had the seat before.
            let on = |stage: &Stage| stage.has(seat, taken.went.first());
            let on = was.as_ref().is_some_and(on);
            let fresh = match &taken.does {
                Does::Holds {
                    held,
                    levers,
                    waits,
                    outs,
                    every,
                    ..
                } => {
                    let asked = held.tend();
                    let waits = levers.wear().mix.latency_ms() != *waits;
                    asked.restart || asked.latency || waits || outs.every() != *every
                }
                Does::Parts(..) => false,
            };
            taken.plays &= on && !fresh && !taken.owes;
        }
        let mut stage = was.unwrap_or_else(|| Stage::new(rate, block, back_for(rate)));
        stage.keep(|seat| self.seats[seat].as_ref().is_some_and(|t| t.plays));
        self.gone.clear();
        self.rings = Some([stage.input(), stage.key()]);
        self.score = Some(stage.score());

        let mut comes = self.hire();
        for seat in 0..SEATS {
            let Some(taken) = &self.seats[seat] else {
                continue;
            };
            let wanted = taken.stands_in.is_none() && self.seat(taken.key) == Some(seat);
            if !wanted {
                stage.keep(|other| other != seat);
                comes.retain(|(other, _)| *other != seat);
                self.let_go(seat);
            }
        }
        self.placed = self.wanted();
        let (lates, aparts) = (self.lates(), self.aparts());
        let seated = std::array::from_fn(|seat| Seated {
            late: lates[seat],
            no_sooner: 0,
            key: self.placed.1[seat],
            gives: self.placed.2[seat],
            apart: aparts[seat],
        });
        self.plan = Plan::of(&self.placed.0, &seated, told);
        self.told = self.plan.late;
        self.sent = self.heard(&self.plan);
        stage.put(self.sent.clone(), comes);
        // Whoever stays plays on, which a render is not to hear.
        if self.rendering {
            stage.reset();
        }
        self.show();
        stage
    }

    // ---- What a project keeps

    /// What each step would have a project keep. One that is not here
    /// has what it was opened with.
    pub fn save(&mut self) -> Vec<(u32, Vec<u8>)> {
        let keys: Vec<u32> = self.layout.steps().map(|step| step.key).collect();
        for key in &keys {
            if let Some(Ok(state)) = self.with(*key, Held::save) {
                self.kept.insert(*key, state);
            }
        }
        let kept = |key: u32| Some((key, self.kept.get(&key)?.clone()));
        keys.into_iter().filter_map(kept).collect()
    }

    /// Has the chain be what a project kept, at once. Gives how late it
    /// is where that is more than the host was told.
    pub fn open(&mut self, layout: Layout, states: Vec<(u32, Vec<u8>)>) -> Option<usize> {
        self.halt();
        self.layout = layout;
        self.kept = states.into_iter().collect();
        self.troubles.clear();
        // Theirs may still be playing: they are let go of once what
        // they play is back.
        let old = self.seats.iter_mut().filter_map(Option::take);
        self.gone.extend(old);
        if self.at.is_none() {
            self.gone.clear();
            return None;
        }
        drop(self.post.take());
        let comes = self.hire();
        self.placed = self.wanted();
        let (lates, aparts) = (self.lates(), self.aparts());
        let seated = std::array::from_fn(|seat| Seated {
            late: lates[seat],
            no_sooner: 0,
            key: self.placed.1[seat],
            gives: self.placed.2[seat],
            apart: aparts[seat],
        });
        self.plan = Plan::of(&self.placed.0, &seated, self.told);
        let mut seats: Vec<(usize, Option<Seat>)> = (0..SEATS).map(|seat| (seat, None)).collect();
        for (seat, who) in comes {
            seats[seat].1 = Some(who);
        }
        let change = Change {
            plan: self.heard(&self.plan),
            seats,
            at_once: true,
        };
        self.send(change, 0);
        (self.plan.late > self.told).then_some(self.plan.late)
    }
}
