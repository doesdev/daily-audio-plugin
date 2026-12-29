//! The audio thread's half of a chain: the plugins in their seats,
//! what has lately gone by each joint, and the plan being played.
//!
//! Nothing here is made or freed while it plays. What changes comes in
//! a `Change` made elsewhere, is swapped for what was there, and goes
//! back in the same box to be let go of off the audio thread.

use crate::layout::HANDS;
use crate::notes::{Down, Ears, Score, Scores, Voice, scores};
use crate::parts::{Kind, Parter};
use crate::plan::{Joint, LANES, NOBODY, Plan, SEATS, Source, Tap};
use kit::{Event, Transport};
use std::sync::atomic::{AtomicU32, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};

// How long one plan is faded to another over.
const FADE_SECONDS: f32 = 0.02;
// How long the end of one chain falls away for under the start of the
// next, where a project is opened as it plays.
const FALL_MS: f32 = 2.0;
// How much of what goes into a step is kept for a picture of it.
const LOOKED_AT: usize = 16_384;

/// Where the song is, and where the chain's own settings for a host
/// to move are, each from nought to one.
#[derive(Debug, Clone, Copy, Default)]
pub struct Song {
    pub at: Transport,
    pub hands: [f32; HANDS],
}

// How much is kept of what goes by each joint: as much as whoever
// comes in is to have heard, and what it takes them to hear it.
const KEEPS_SECONDS: f32 = 2.6;

/// The same in samples.
pub fn back_for(rate: f32) -> usize {
    (rate * KEEPS_SECONDS) as usize
}

/// A plugin as a stage runs it.
pub trait Plays: Send {
    /// What is played to it in the block it is about to play: `hush`
    /// is to let go of everything it has first.
    fn hear(&mut self, _notes: &[Event], _hush: bool) {}

    /// Puts `sound` through it, in place, with what its sidechain
    /// hears.
    fn play(&mut self, sound: [&mut [f32]; 2], key: [&[f32]; 2], song: &Song);

    /// What it made in the block it last did for `lane` alone, from one
    /// on, and not in the sound it gave back. Nothing is silence.
    fn apart(&self, _lane: usize) -> Option<[&[f32]; 2]> {
        None
    }

    /// Tells what it played of its own in the block it last did, each
    /// with when in it, in the order it happened.
    fn said(&self, _tell: &mut dyn FnMut(u32, [u8; 3])) {}

    /// Has it forget what it has heard.
    fn reset(&mut self) {}
}

/// What has lately gone by a joint, left and right. The audio thread
/// writes it and never waits; anyone may read it at their leisure, for
/// a picture or to have an understudy hear what has been.
pub struct Ring {
    sound: [Box<[AtomicU32]>; 2],
    // How much of it, up to the last that was written, is silence.
    still: AtomicUsize,
}

impl Ring {
    /// One that can be read `back` samples ago while blocks of `block`
    /// are written.
    pub fn new(back: usize, block: usize) -> Arc<Self> {
        let long = (back + block).next_power_of_two();
        Arc::new(Self {
            sound: std::array::from_fn(|_| (0..long).map(|_| AtomicU32::new(0)).collect()),
            still: AtomicUsize::new(long),
        })
    }

    // Writes silence, and nothing once there is nothing else in it.
    fn rest(&self, at: usize, n: usize) {
        let still = self.still.load(Ordering::Relaxed);
        if still >= self.sound[0].len() {
            return;
        }
        for part in self.parts(at, n) {
            let both = self.sound.iter().flat_map(|ring| &ring[part.clone()]);
            both.for_each(|slot| slot.store(0, Ordering::Relaxed));
        }
        self.still.store(still + n, Ordering::Relaxed);
    }

    // The two stretches the `n` samples from `at` lie in.
    fn parts(&self, at: usize, n: usize) -> [std::ops::Range<usize>; 2] {
        let long = self.sound[0].len();
        let from = at & (long - 1);
        let first = n.min(long - from);
        [from..from + first, 0..n - first]
    }

    fn write(&self, at: usize, sound: [&[f32]; 2]) {
        self.still.store(0, Ordering::Relaxed);
        let [first, rest] = self.parts(at, sound[0].len());
        for (ring, sound) in self.sound.iter().zip(sound) {
            let slots = ring[first.clone()].iter().chain(&ring[rest.clone()]);
            slots
                .zip(sound)
                .for_each(|(slot, x)| slot.store(x.to_bits(), Ordering::Relaxed));
        }
    }

    // Adds `gain` of what was written from `at` on to `into`.
    fn add(&self, at: usize, gain: f32, into: [&mut [f32]; 2]) {
        if self.still.load(Ordering::Relaxed) >= self.sound[0].len() {
            return;
        }
        let [first, rest] = self.parts(at, into[0].len());
        for (ring, into) in self.sound.iter().zip(into) {
            let was = ring[first.clone()].iter().chain(&ring[rest.clone()]);
            into.iter_mut()
                .zip(was)
                .for_each(|(y, x)| *y += f32::from_bits(x.load(Ordering::Relaxed)) * gain);
        }
    }

    /// What was written from `at` on, for whoever is not in time with
    /// it.
    pub fn read(&self, at: usize, into: [&mut [f32]; 2]) {
        let [l, r] = into;
        l.fill(0.0);
        r.fill(0.0);
        self.add(at, 1.0, [l, r]);
    }
}

/// Where the borders of a split by pitch are, as they are moved.
pub struct Ends([AtomicU32; LANES - 1]);

impl Ends {
    pub fn new(kind: Kind) -> Self {
        let ends = Self(Default::default());
        ends.set(kind);
        ends
    }

    pub fn set(&self, kind: Kind) {
        if let Kind::Pitch { ends, .. } = kind {
            let all = self.0.iter().zip(ends);
            all.for_each(|(slot, hz)| slot.store(hz.to_bits(), Ordering::Relaxed));
        }
    }

    // `kind` with its borders where they now are.
    fn turned(&self, kind: Kind) -> Kind {
        let at = |k: usize| f32::from_bits(self.0[k].load(Ordering::Relaxed));
        match kind {
            Kind::Pitch { bands, .. } => Kind::Pitch {
                bands,
                ends: std::array::from_fn(at),
            },
            other => other,
        }
    }
}

/// Who is in a seat.
pub enum Who {
    Plays(Box<dyn Plays>),
    Parts(Box<Parter>, Arc<Ends>),
}

/// Whoever is in it, and what lately went into them and came out: of a
/// plugin one sound and what it plays apart from that for each lane, and
/// of what parts it as many as there are lanes.
pub struct Seat {
    pub who: Who,
    pub came: Arc<Ring>,
    pub went: Vec<Arc<Ring>>,
    ears: Ears,
    /// What it plays of its own, if it does.
    pub voice: Option<Voice>,
}

impl Seat {
    /// A seat for `who`, to be read up to `back` samples ago in blocks
    /// of `block`.
    pub fn new(who: Who, back: usize, block: usize) -> Self {
        let lanes = match &who {
            Who::Plays(_) => 1,
            Who::Parts(parter, _) => parter.kind().lanes(),
        };
        Self {
            who,
            // Only looked at, and never by the audio thread.
            came: Ring::new(back.min(LOOKED_AT), block),
            went: (0..lanes).map(|_| Ring::new(back, block)).collect(),
            ears: Ears::new(),
            voice: None,
        }
    }

    /// The same for one that plays apart for `lanes`, from one on.
    pub fn with_apart(mut self, lanes: usize, back: usize, block: usize) -> Self {
        self.went.extend((0..lanes).map(|_| Ring::new(back, block)));
        self
    }

    /// The same for one that plays notes of its own, `late` samples after
    /// what it heard.
    pub fn that_plays(self, late: usize) -> Self {
        Self {
            voice: Some(Voice::new(late)),
            ..self
        }
    }

    /// What it gives at `joint`, which is one of its own.
    pub fn after(&self, joint: Joint) -> Option<&Ring> {
        let lane = match joint {
            Joint::Lane(_, lane) => lane,
            _ => 0,
        };
        self.went.get(lane).map(|ring| &**ring)
    }

    // Has them hear what was played as the sound was that now comes to
    // them, which is `late` samples ago.
    fn hear(&mut self, scores: &Scores, at: usize, n: usize, late: usize) {
        if let Who::Plays(plays) = &mut self.who {
            let (notes, hush) = self.ears.read(scores, at, n, late);
            plays.hear(notes, hush);
        }
    }

    // Keeps what they played of their own in the block that began at
    // `at`, when the sound came to them `late`.
    fn tell(&mut self, at: usize, late: usize) {
        if let (Who::Plays(plays), Some(voice)) = (&self.who, &mut self.voice) {
            plays.said(&mut |offset, data| voice.play(at + offset as usize, late, data));
        }
    }

    // Runs whoever it is on the first `n` samples of `sound`, and keeps
    // what came of it. What a plugin makes is left in `sound`.
    fn run(
        &mut self,
        at: usize,
        [l, r]: &mut [Vec<f32>; 2],
        key: &[Vec<f32>; 2],
        lanes: &mut Lanes,
        n: usize,
        song: &Song,
    ) {
        self.came.write(at, [&l[..n], &r[..n]]);
        match &mut self.who {
            Who::Plays(plays) => {
                let key = [&key[0][..n], &key[1][..n]];
                plays.play([&mut l[..n], &mut r[..n]], key, song);
                self.went[0].write(at, [&l[..n], &r[..n]]);
                for (lane, went) in self.went.iter().enumerate().skip(1) {
                    match plays.apart(lane) {
                        Some([l, r]) => went.write(at, [&l[..n], &r[..n]]),
                        None => went.rest(at, n),
                    }
                }
            }
            Who::Parts(parter, ends) => {
                parter.turn(ends.turned(parter.kind()));
                parter.part([&l[..n], &r[..n]], lanes, n);
                for (went, [l, r]) in self.went.iter().zip(lanes) {
                    went.write(at, [&l[..n], &r[..n]]);
                }
            }
        }
    }
}

type Lanes = [[Vec<f32>; 2]; LANES];

/// Has `comes` hear what they would have heard of the samples from
/// `from` to `to`, had they been in `plan` all along: off the audio
/// thread, as fast as it goes, out of what `ring` says went by each
/// joint and `score` that was played, to it and by those in it. They run
/// on from there as if they had been playing.
pub fn warm<'a>(
    plan: &Plan,
    comes: &mut [(usize, Seat)],
    ring: impl Fn(Joint) -> Option<&'a Ring>,
    score: impl Fn(Source) -> Option<&'a Score>,
    (from, to): (usize, usize),
    block: usize,
    song: &Song,
) {
    let mut sound = room(block);
    let mut key = room(block);
    let mut lanes: Lanes = std::array::from_fn(|_| room(block));
    for at in (from..to).step_by(block) {
        let n = block.min(to - at);
        for node in &plan.nodes {
            let Some(which) = comes.iter().position(|(seat, _)| *seat == node.seat) else {
                continue;
            };
            let theirs = |joint: Joint| {
                let (Joint::After(seat) | Joint::Lane(seat, _)) = joint else {
                    return ring(joint);
                };
                match comes.iter().find(|(other, _)| *other == seat) {
                    Some((_, other)) => other.after(joint),
                    None => ring(joint),
                }
            };
            mix(theirs, &node.takes, at, &mut sound, n);
            mix(theirs, &node.keys, at, &mut key, n);
            let late = plan.arrives[node.seat];
            // They hear others of those who come, and never themselves.
            let (before, rest) = comes.split_at_mut(which);
            let Some(((_, who), after)) = rest.split_first_mut() else {
                continue;
            };
            let told = |from: Source| {
                let Source::Seat(seat) = from else {
                    return score(from);
                };
                match before
                    .iter()
                    .chain(&*after)
                    .find(|(other, _)| *other == seat)
                {
                    Some((_, other)) => other.voice.as_ref().map(|voice| &*voice.score),
                    None => score(from),
                }
            };
            who.hear(&scores(&node.hears, told), at, n, late);
            who.run(at, &mut sound, &key, &mut lanes, n, song);
            who.tell(at, late);
        }
    }
}

fn room(block: usize) -> [Vec<f32>; 2] {
    std::array::from_fn(|_| vec![0.0; block])
}

/// A new plan, and whoever comes to a seat or leaves one with it.
/// Someone may leave only once no plan being played has them.
#[derive(Default)]
pub struct Change {
    pub plan: Plan,
    pub seats: Vec<(usize, Option<Seat>)>,
    /// Whether it is another chain altogether, which nothing is faded
    /// to: a project has been opened.
    pub at_once: bool,
}

/// Between the audio thread and whoever makes changes. Neither ever
/// waits for the other: the audio thread only tries.
#[derive(Default)]
pub struct Post {
    to: Mutex<Option<Box<Change>>>,
    back: Mutex<Option<Box<Change>>>,
    at: AtomicUsize,
    hands: [AtomicU32; HANDS],
    /// What there is to look at, and at which rate. Not the audio
    /// thread's.
    pub river: Mutex<Option<(f32, Vec<crate::river::Joint>)>>,
    // A stage that was made with nobody on it, for want of anyone to
    // ask.
    lost: Mutex<Option<Lost>>,
}

/// What is known of a stage that somebody else made.
pub struct Lost {
    pub rate: f32,
    pub block: usize,
    pub late: usize,
    pub rings: [Arc<Ring>; 2],
    pub score: Arc<Score>,
}

impl Post {
    /// Hands `change` over to be played. The one before is given back
    /// where it has not been taken yet.
    pub fn send(&self, change: Box<Change>) -> Option<Box<Change>> {
        self.to.lock().ok()?.replace(change)
    }

    /// What was there before the last change, once it is done with.
    pub fn take(&self) -> Option<Box<Change>> {
        self.back.lock().ok()?.take()
    }

    /// Both of what is under way, where nothing plays any more.
    pub fn clear(&self) -> [Option<Box<Change>>; 2] {
        let to = self.to.lock().ok().and_then(|mut to| to.take());
        [to, self.take()]
    }

    /// How many samples have been played.
    pub fn at(&self) -> usize {
        self.at.load(Ordering::Acquire)
    }

    /// Leaves word of `stage`, which has nobody on it.
    pub fn is_lost(&self, stage: &Stage) {
        *self.lost.lock().unwrap_or_else(|e| e.into_inner()) = Some(Lost {
            rate: stage.rate,
            block: stage.block,
            late: stage.late(),
            rings: [stage.input(), stage.key()],
            score: stage.score(),
        });
    }

    pub fn found(&self) -> Option<Lost> {
        self.lost.lock().unwrap_or_else(|e| e.into_inner()).take()
    }

    /// Where the chain's own settings last were.
    pub fn hands(&self) -> [f32; HANDS] {
        std::array::from_fn(|k| f32::from_bits(self.hands[k].load(Ordering::Relaxed)))
    }
}

pub struct Stage {
    rate: f32,
    // Off the stack, which the stage is handed about on.
    seats: Box<[Option<Seat>]>,
    input: Arc<Ring>,
    key: Arc<Ring>,
    // What is played to it, and which keys that has down.
    score: Arc<Score>,
    down: Down,
    plan: Plan,
    // The change being made, with the plan it is being faded from; and
    // how much of the fade is done.
    changing: Option<Box<Change>>,
    faded: usize,
    fade: usize,
    // How many samples have ever gone by.
    at: usize,
    sound: [Vec<f32>; 2],
    keyed: [Vec<f32>; 2],
    before: [Vec<f32>; 2],
    lanes: Lanes,
    block: usize,
    // What last went out, and how much of it is still let fall away
    // after a change that nothing was faded to.
    last: [f32; 2],
    falls: [f32; 2],
    fall: f32,
}

// What `taps` take, from the samples that start at `at`.
fn mix<'a>(
    ring: impl Fn(Joint) -> Option<&'a Ring>,
    taps: &[Tap],
    at: usize,
    into: &mut [Vec<f32>; 2],
    n: usize,
) {
    let [l, r] = into;
    let (l, r) = (&mut l[..n], &mut r[..n]);
    l.fill(0.0);
    r.fill(0.0);
    for tap in taps {
        if let Some(ring) = ring(tap.from) {
            ring.add(at.wrapping_sub(tap.back), tap.gain, [&mut *l, &mut *r]);
        }
    }
}

// Where the audio thread finds what went by a joint.
fn found<'a>(
    [input, key]: [&'a Ring; 2],
    seats: &'a [Option<Seat>],
) -> impl Fn(Joint) -> Option<&'a Ring> {
    move |joint| match joint {
        Joint::In => Some(input),
        Joint::Key => Some(key),
        Joint::After(seat) | Joint::Lane(seat, _) => seats[seat].as_ref()?.after(joint),
    }
}

// And where it finds what was played, to the chain or by those in it.
fn told<'a>(host: &'a Score, seats: &'a [Option<Seat>]) -> impl Fn(Source) -> Option<&'a Score> {
    move |from| match from {
        Source::Host => Some(host),
        Source::Seat(seat) => seats[seat].as_ref()?.voice.as_ref().map(|v| &*v.score),
    }
}

impl Stage {
    /// Room for blocks of `block`, read up to `back` samples ago.
    pub fn new(rate: f32, block: usize, back: usize) -> Self {
        Self {
            rate,
            seats: (0..SEATS).map(|_| None).collect(),
            input: Ring::new(back, block),
            key: Ring::new(back, block),
            score: Score::new(),
            down: Down::default(),
            plan: Plan::of(&[], &NOBODY, 0),
            changing: None,
            faded: 0,
            fade: ((FADE_SECONDS * rate) as usize).max(1),
            at: 0,
            sound: room(block),
            keyed: room(block),
            before: room(block),
            lanes: std::array::from_fn(|_| room(block)),
            block,
            last: [0.0; 2],
            falls: [0.0; 2],
            fall: kit_dsp::pole(FALL_MS, rate),
        }
    }

    /// One with nobody on it, no less late than `told`.
    pub fn empty(rate: f32, block: usize, told: usize) -> Self {
        let mut stage = Self::new(rate, block, back_for(rate));
        stage.plan = Plan::of(&[], &NOBODY, told);
        stage
    }

    pub fn late(&self) -> usize {
        self.plan.late
    }

    /// What has lately come in.
    pub fn input(&self) -> Arc<Ring> {
        self.input.clone()
    }

    /// And into its sidechain.
    pub fn key(&self) -> Arc<Ring> {
        self.key.clone()
    }

    /// What has lately been played to it.
    pub fn score(&self) -> Arc<Score> {
        self.score.clone()
    }

    /// Whether whoever gives `went` is in `seat`.
    pub fn has(&self, seat: usize, went: Option<&Arc<Ring>>) -> bool {
        let there = self.seats[seat]
            .as_ref()
            .and_then(|there| there.went.first());
        there.zip(went).is_some_and(|(a, b)| Arc::ptr_eq(a, b))
    }

    /// Lets go of whoever is in a seat that `stays` says no to. Only
    /// while nothing plays, as `put`.
    pub fn keep(&mut self, stays: impl Fn(usize) -> bool) {
        self.changing = None;
        for (seat, who) in self.seats.iter_mut().enumerate() {
            who.take_if(|_| !stays(seat));
        }
    }

    /// Has `plan` be what is played next, with those who come for it.
    pub fn put(&mut self, plan: Plan, comes: Vec<(usize, Seat)>) {
        for (seat, who) in comes {
            self.seats[seat] = Some(who);
        }
        (self.plan, self.changing, self.faded) = (plan, None, self.fade);
    }

    /// Has everyone forget what they have heard. No key is down after:
    /// a host that has gone elsewhere in the song never says that one
    /// was let go of.
    pub fn reset(&mut self) {
        let (score, at) = (&self.score, self.at);
        self.down.let_go(|data| score.write(at, data));
        let voices = self.seats.iter_mut().flatten();
        voices
            .filter_map(|who| who.voice.as_mut())
            .for_each(Voice::let_go);
        for node in &self.plan.nodes {
            let Some(mut who) = self.seats[node.seat].take() else {
                continue;
            };
            let told = told(&self.score, &self.seats);
            who.ears.forget(&scores(&node.hears, told));
            self.seats[node.seat] = Some(who);
        }
        for who in self.seats.iter_mut().flatten() {
            if let Who::Plays(plays) = &mut who.who {
                plays.reset();
            }
        }
        (self.last, self.falls) = ([0.0; 2], [0.0; 2]);
    }

    // Takes a change that waits, once the last is made and given back.
    fn tend(&mut self, post: &Post) {
        let waits = post.to.try_lock().ok();
        let hurry = waits.is_some_and(|to| to.as_ref().is_some_and(|change| change.at_once));
        if (self.faded >= self.fade || hurry)
            && self.changing.is_some()
            && let Ok(mut back) = post.back.try_lock()
            && back.is_none()
        {
            *back = self.changing.take();
        }
        if self.changing.is_some() {
            return;
        }
        let Some(mut change) = post.to.try_lock().ok().and_then(|mut to| to.take()) else {
            return;
        };
        for (seat, who) in &mut change.seats {
            std::mem::swap(&mut self.seats[*seat], who);
        }
        std::mem::swap(&mut self.plan, &mut change.plan);
        self.faded = match change.at_once {
            true => self.fade,
            false => 0,
        };
        if change.at_once {
            self.falls = self.last;
        }
        self.changing = Some(change);
    }

    /// What is played in the block that `play` plays next, in the order
    /// it comes.
    pub fn hear(&mut self, notes: &[Event]) {
        for note in notes {
            self.down.follow(note.data);
            self.score.write(self.at + note.offset as usize, note.data);
        }
    }

    /// Plays `sound` through the chain, in place.
    pub fn play(&mut self, post: &Post, sound: [&mut [f32]; 2], key: [&[f32]; 2], song: &Song) {
        self.tend(post);
        let n = sound[0].len().min(self.block);
        let [l, r] = sound;
        self.input.write(self.at, [&l[..n], &r[..n]]);
        self.key.write(self.at, [&key[0][..n], &key[1][..n]]);
        let hands = post.hands.iter().zip(song.hands);
        hands.for_each(|(slot, at)| slot.store(at.to_bits(), Ordering::Relaxed));
        let was = self.changing.as_ref().map(|change| &change.plan);
        let was = was.filter(|_| self.faded < self.fade);
        for node in &self.plan.nodes {
            let ring = found([&self.input, &self.key], &self.seats);
            mix(&ring, &node.takes, self.at, &mut self.sound, n);
            mix(&ring, &node.keys, self.at, &mut self.keyed, n);
            let before = was.and_then(|was| was.nodes.iter().find(|w| w.seat == node.seat));
            if let Some(before) = before.filter(|before| before.takes != node.takes) {
                mix(&ring, &before.takes, self.at, &mut self.before, n);
                cross(&self.before, &mut self.sound, self.faded, self.fade, n);
            }
            if let Some(before) = before.filter(|before| before.keys != node.keys) {
                mix(&ring, &before.keys, self.at, &mut self.before, n);
                cross(&self.before, &mut self.keyed, self.faded, self.fade, n);
            }
            drop(ring);
            // Out of its seat while it hears those in the others.
            if let Some(mut seat) = self.seats[node.seat].take() {
                let late = self.plan.arrives[node.seat];
                let told = told(&self.score, &self.seats);
                seat.hear(&scores(&node.hears, told), self.at, n, late);
                let (sound, lanes) = (&mut self.sound, &mut self.lanes);
                seat.run(self.at, sound, &self.keyed, lanes, n, song);
                seat.tell(self.at, late);
                self.seats[node.seat] = Some(seat);
            }
        }
        let ring = found([&self.input, &self.key], &self.seats);
        mix(&ring, &self.plan.gives, self.at, &mut self.sound, n);
        if let Some(was) = was.filter(|was| was.gives != self.plan.gives) {
            mix(&ring, &was.gives, self.at, &mut self.before, n);
            cross(&self.before, &mut self.sound, self.faded, self.fade, n);
        }
        l[..n].copy_from_slice(&self.sound[0][..n]);
        r[..n].copy_from_slice(&self.sound[1][..n]);
        for (ch, sound) in [&mut *l, &mut *r].into_iter().enumerate() {
            if self.falls[ch].abs() > 1e-6 {
                for x in &mut sound[..n] {
                    self.falls[ch] *= self.fall;
                    *x += self.falls[ch];
                }
            }
            self.last[ch] = n.checked_sub(1).map_or(self.last[ch], |i| sound[i]);
        }
        self.at = self.at.wrapping_add(n);
        self.faded = self.faded.saturating_add(n);
        post.at.store(self.at, Ordering::Release);
    }
}

// Both are the same music at the same moment, so what is between them
// is a straight line.
fn cross(from: &[Vec<f32>; 2], to: &mut [Vec<f32>; 2], done: usize, fade: usize, n: usize) {
    for (from, to) in from.iter().zip(to) {
        for (i, (x, y)) in from[..n].iter().zip(&mut to[..n]).enumerate() {
            let much = ((done + i) as f32 / fade as f32).min(1.0);
            *y = x + (*y - x) * much;
        }
    }
}
