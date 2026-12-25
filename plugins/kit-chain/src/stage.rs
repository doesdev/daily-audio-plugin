//! The audio thread's half of a chain: the plugins in their seats,
//! what has lately gone by each joint, and the plan being played.
//!
//! Nothing here is made or freed while it plays. What changes comes in
//! a `Change` made elsewhere, is swapped for what was there, and goes
//! back in the same box to be let go of off the audio thread.

use crate::parts::Parter;
use crate::plan::{Joint, LANES, Plan, SEATS, Tap};
use kit::Transport;
use std::sync::atomic::{AtomicU32, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};

// How long one plan is faded to another over.
const FADE_SECONDS: f32 = 0.02;

/// A plugin as a stage runs it.
pub trait Plays: Send {
    /// Puts `sound` through it, in place.
    fn play(&mut self, sound: [&mut [f32]; 2], song: &Transport);
}

/// What has lately gone by a joint, left and right. The audio thread
/// writes it and never waits; anyone may read it at their leisure, for
/// a picture or to have an understudy hear what has been.
pub struct Ring {
    sound: [Box<[AtomicU32]>; 2],
}

impl Ring {
    /// One that can be read `back` samples ago while blocks of `block`
    /// are written.
    pub fn new(back: usize, block: usize) -> Arc<Self> {
        let long = (back + block).next_power_of_two();
        Arc::new(Self {
            sound: std::array::from_fn(|_| (0..long).map(|_| AtomicU32::new(0)).collect()),
        })
    }

    // The two stretches the `n` samples from `at` lie in.
    fn parts(&self, at: usize, n: usize) -> [std::ops::Range<usize>; 2] {
        let long = self.sound[0].len();
        let from = at & (long - 1);
        let first = n.min(long - from);
        [from..from + first, 0..n - first]
    }

    fn write(&self, at: usize, sound: [&[f32]; 2]) {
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

/// Who is in a seat.
pub enum Who {
    Plays(Box<dyn Plays>),
    Parts(Box<Parter>),
}

/// Whoever is in it, and what lately went into them and came out: of a
/// plugin one sound, and of what parts it as many as there are lanes.
pub struct Seat {
    pub who: Who,
    pub came: Arc<Ring>,
    pub went: Vec<Arc<Ring>>,
}

impl Seat {
    /// A seat for `who`, to be read up to `back` samples ago in blocks
    /// of `block`.
    pub fn new(who: Who, back: usize, block: usize) -> Self {
        let lanes = match &who {
            Who::Plays(_) => 1,
            Who::Parts(parter) => parter.kind().lanes(),
        };
        Self {
            who,
            came: Ring::new(back, block),
            went: (0..lanes).map(|_| Ring::new(back, block)).collect(),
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

    // Runs whoever it is on the first `n` samples of `sound`, and keeps
    // what came of it. What a plugin makes is left in `sound`.
    fn run(
        &mut self,
        at: usize,
        [l, r]: &mut [Vec<f32>; 2],
        lanes: &mut Lanes,
        n: usize,
        song: &Transport,
    ) {
        self.came.write(at, [&l[..n], &r[..n]]);
        match &mut self.who {
            Who::Plays(plays) => {
                plays.play([&mut l[..n], &mut r[..n]], song);
                self.went[0].write(at, [&l[..n], &r[..n]]);
            }
            Who::Parts(parter) => {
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
/// joint. They run on from there as if they had been playing.
pub fn warm<'a>(
    plan: &Plan,
    comes: &mut [(usize, Seat)],
    ring: impl Fn(Joint) -> Option<&'a Ring>,
    (from, to): (usize, usize),
    block: usize,
) {
    let mut sound = room(block);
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
            let song = Transport::default();
            comes[which].1.run(at, &mut sound, &mut lanes, n, &song);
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
}

/// Between the audio thread and whoever makes changes. Neither ever
/// waits for the other: the audio thread only tries.
#[derive(Default)]
pub struct Post {
    to: Mutex<Option<Box<Change>>>,
    back: Mutex<Option<Box<Change>>>,
    at: AtomicUsize,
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

    /// How many samples have been played.
    pub fn at(&self) -> usize {
        self.at.load(Ordering::Acquire)
    }
}

pub struct Stage {
    seats: [Option<Seat>; SEATS],
    input: Arc<Ring>,
    plan: Plan,
    // The change being made, with the plan it is being faded from; and
    // how much of the fade is done.
    changing: Option<Box<Change>>,
    faded: usize,
    fade: usize,
    // How many samples have ever gone by.
    at: usize,
    sound: [Vec<f32>; 2],
    before: [Vec<f32>; 2],
    lanes: Lanes,
    block: usize,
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
    input: &'a Ring,
    seats: &'a [Option<Seat>; SEATS],
) -> impl Fn(Joint) -> Option<&'a Ring> {
    move |joint| match joint {
        Joint::In => Some(input),
        Joint::After(seat) | Joint::Lane(seat, _) => seats[seat].as_ref()?.after(joint),
    }
}

impl Stage {
    /// Room for blocks of `block`, read up to `back` samples ago.
    pub fn new(rate: f32, block: usize, back: usize) -> Self {
        Self {
            seats: std::array::from_fn(|_| None),
            input: Ring::new(back, block),
            plan: Plan::of(&[], &Default::default(), 0),
            changing: None,
            faded: 0,
            fade: ((FADE_SECONDS * rate) as usize).max(1),
            at: 0,
            sound: room(block),
            before: room(block),
            lanes: std::array::from_fn(|_| room(block)),
            block,
        }
    }

    pub fn late(&self) -> usize {
        self.plan.late
    }

    /// What has lately come in.
    pub fn input(&self) -> Arc<Ring> {
        self.input.clone()
    }

    // Takes a change that waits, once the last is made and given back.
    fn tend(&mut self, post: &Post) {
        if self.faded >= self.fade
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
        self.faded = 0;
        self.changing = Some(change);
    }

    /// Plays `sound` through the chain, in place.
    pub fn play(&mut self, post: &Post, sound: [&mut [f32]; 2], song: &Transport) {
        self.tend(post);
        let n = sound[0].len().min(self.block);
        let [l, r] = sound;
        self.input.write(self.at, [&l[..n], &r[..n]]);
        let was = self.changing.as_ref().map(|change| &change.plan);
        let was = was.filter(|_| self.faded < self.fade);
        for node in &self.plan.nodes {
            let ring = found(&self.input, &self.seats);
            mix(&ring, &node.takes, self.at, &mut self.sound, n);
            let before = was.and_then(|was| was.nodes.iter().find(|w| w.seat == node.seat));
            if let Some(before) = before.filter(|before| before.takes != node.takes) {
                mix(&ring, &before.takes, self.at, &mut self.before, n);
                cross(&self.before, &mut self.sound, self.faded, self.fade, n);
            }
            drop(ring);
            if let Some(seat) = &mut self.seats[node.seat] {
                seat.run(self.at, &mut self.sound, &mut self.lanes, n, song);
            }
        }
        let ring = found(&self.input, &self.seats);
        mix(&ring, &self.plan.gives, self.at, &mut self.sound, n);
        if let Some(was) = was.filter(|was| was.gives != self.plan.gives) {
            mix(&ring, &was.gives, self.at, &mut self.before, n);
            cross(&self.before, &mut self.sound, self.faded, self.fade, n);
        }
        l[..n].copy_from_slice(&self.sound[0][..n]);
        r[..n].copy_from_slice(&self.sound[1][..n]);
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
