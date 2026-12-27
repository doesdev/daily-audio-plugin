//! What is played to a chain: notes, controllers and pedals, kept in
//! the order they came for each plugin to hear as the sound of the same
//! moment comes to it.
//!
//! Each reads on from where it was, by count and not by time, so a
//! plugin that is made to wait longer hears nothing twice and misses
//! nothing. Whoever comes in is first told how things stand: the keys
//! that are down, the pedals and where each controller is.

use kit::Event;
use std::sync::Arc;
use std::sync::atomic::{AtomicU8, AtomicU64, AtomicUsize, Ordering};

// How many are kept, and how many of those can be read back. The rest
// is for what comes in while somebody off the audio thread reads.
const LONG: usize = 4096;
const KEPT: usize = LONG / 2;
/// The most a plugin is told in one block. More waits for the next.
pub const AT_ONCE: usize = 512;

const CHANNELS: usize = 16;
const ALL: usize = CHANNELS * 128;
const SUSTAIN: u8 = 64;
const SOSTENUTO: u8 = 66;
// Controllers from here on are not controllers: they are told to the
// whole channel.
const MODES: u8 = 120;
const RESET_CONTROLLERS: u8 = 121;
const LOCAL: u8 = 122;

// Whether it ends every note on its channel.
fn ends_all([status, which, _]: [u8; 3]) -> bool {
    status & 0xF0 == 0xB0 && which >= MODES && which != RESET_CONTROLLERS && which != LOCAL
}

// ---- The keys that are down

/// What has been struck and not let go of, by whoever was told: so
/// that it can be let go of for them.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Down {
    keys: [u128; CHANNELS],
    // Of each channel, whether either pedal is down.
    pedals: [[bool; 2]; CHANNELS],
}

impl Down {
    pub fn follow(&mut self, data: [u8; 3]) {
        let [status, a, b] = data;
        let channel = usize::from(status & 0x0F);
        let key = 1u128 << (a & 0x7F);
        match status & 0xF0 {
            0x90 if b > 0 => self.keys[channel] |= key,
            0x80 | 0x90 => self.keys[channel] &= !key,
            0xB0 if a == SUSTAIN => self.pedals[channel][0] = b >= 64,
            0xB0 if a == SOSTENUTO => self.pedals[channel][1] = b >= 64,
            _ if ends_all(data) => self.keys[channel] = 0,
            _ => (),
        }
    }

    pub fn is_none(&self) -> bool {
        *self == Self::default()
    }

    // What lets go of every key on `channel`.
    fn offs(&self, channel: usize) -> impl Iterator<Item = [u8; 3]> + use<> {
        let mut left = self.keys[channel];
        std::iter::from_fn(move || {
            let key = left.trailing_zeros();
            left &= left.wrapping_sub(1);
            (key < 128).then_some([0x80 | channel as u8, key as u8, 64])
        })
    }

    /// Lets go of everything, telling `tell` of each.
    pub fn let_go(&mut self, mut tell: impl FnMut([u8; 3])) {
        for channel in 0..CHANNELS {
            self.offs(channel).for_each(&mut tell);
            let pedals = [SUSTAIN, SOSTENUTO].into_iter().zip(self.pedals[channel]);
            for (which, _) in pedals.filter(|(_, down)| *down) {
                tell([0xB0 | channel as u8, which, 0]);
            }
        }
        *self = Self::default();
    }

    /// The same of the keys that `data` would end by a word to the
    /// whole channel, which not every plugin knows.
    pub fn spell_out(&self, data: [u8; 3], tell: impl FnMut([u8; 3])) {
        if ends_all(data) {
            self.offs(usize::from(data[0] & 0x0F)).for_each(tell);
        }
    }
}

// ---- How things stand

// None is this: what is played goes no higher than 127.
const UNSAID: u8 = 0xFF;

/// How hard each key that is down was struck, and where everything
/// else was last put. Written by one thread and read by any.
struct Standing {
    keys: Box<[AtomicU8]>,
    controllers: Box<[AtomicU8]>,
    programs: [AtomicU8; CHANNELS],
    pressure: [AtomicU8; CHANNELS],
    bends: [[AtomicU8; 2]; CHANNELS],
}

fn unsaid() -> AtomicU8 {
    AtomicU8::new(UNSAID)
}

impl Standing {
    fn new() -> Self {
        Self {
            keys: (0..ALL).map(|_| unsaid()).collect(),
            controllers: (0..ALL).map(|_| unsaid()).collect(),
            programs: std::array::from_fn(|_| unsaid()),
            pressure: std::array::from_fn(|_| unsaid()),
            bends: std::array::from_fn(|_| std::array::from_fn(|_| unsaid())),
        }
    }

    fn clear(&self) {
        let rows = self.keys.iter().chain(&self.controllers);
        let ones = self.programs.iter().chain(&self.pressure);
        let all = rows.chain(ones).chain(self.bends.iter().flatten());
        all.for_each(|slot| slot.store(UNSAID, Ordering::Relaxed));
    }

    fn follow(&self, data: [u8; 3]) {
        let [status, a, b] = data;
        let (a, b) = (a & 0x7F, b & 0x7F);
        let channel = usize::from(status & 0x0F);
        let at = channel * 128 + usize::from(a);
        let row = channel * 128..channel * 128 + 128;
        let put = |slot: &AtomicU8, x: u8| slot.store(x, Ordering::Relaxed);
        match status & 0xF0 {
            0x90 if b > 0 => put(&self.keys[at], b),
            0x80 | 0x90 => put(&self.keys[at], UNSAID),
            0xC0 => put(&self.programs[channel], a),
            0xD0 => put(&self.pressure[channel], a),
            0xE0 => {
                put(&self.bends[channel][0], a);
                put(&self.bends[channel][1], b);
            }
            0xB0 if a < MODES => put(&self.controllers[at], b),
            0xB0 if a == RESET_CONTROLLERS => {
                self.controllers[row].iter().for_each(|x| put(x, UNSAID));
            }
            _ if ends_all(data) => self.keys[row].iter().for_each(|x| put(x, UNSAID)),
            _ => (),
        }
    }

    // Everything that has been said, notes last: they are struck with
    // the rest as it is.
    fn all(&self, mut tell: impl FnMut([u8; 3])) {
        let get = |slot: &AtomicU8| Some(slot.load(Ordering::Relaxed)).filter(|x| *x != UNSAID);
        for channel in 0..CHANNELS {
            let row = channel * 128..channel * 128 + 128;
            let on = channel as u8;
            if let Some(program) = get(&self.programs[channel]) {
                tell([0xC0 | on, program, 0]);
            }
            for (k, slot) in self.controllers[row.clone()].iter().enumerate() {
                if let Some(at) = get(slot) {
                    tell([0xB0 | on, k as u8, at]);
                }
            }
            if let [Some(low), Some(high)] = self.bends[channel].each_ref().map(get) {
                tell([0xE0 | on, low, high]);
            }
            if let Some(pressure) = get(&self.pressure[channel]) {
                tell([0xD0 | on, pressure, 0]);
            }
            for (k, slot) in self.keys[row].iter().enumerate() {
                if let Some(hard) = get(slot) {
                    tell([0x90 | on, k as u8, hard]);
                }
            }
        }
    }
}

// The most that can be said of how things stand.
const MOST_SAID: usize = 2 * ALL + 3 * CHANNELS;

// ---- What has been played

// The bits of the time that are kept: over two hundred days of it.
const TIME: u64 = (1 << 40) - 1;

fn packed(at: usize, [a, b, c]: [u8; 3]) -> u64 {
    (at as u64 & TIME) << 24 | u64::from(a) << 16 | u64::from(b) << 8 | u64::from(c)
}

// The same undone, for one of about `now`.
fn unpacked(word: u64, now: usize) -> (usize, [u8; 3]) {
    let after = ((word >> 24).wrapping_sub(now as u64) << 24) as i64 >> 24;
    let data = [(word >> 16) as u8, (word >> 8) as u8, word as u8];
    (now.wrapping_add_signed(after as isize), data)
}

/// Everything that has lately been played, and when. The audio thread
/// writes it and never waits; anyone may read it.
pub struct Score {
    slots: Box<[AtomicU64]>,
    // How many have ever been written.
    count: AtomicUsize,
    // How things stood before the first of those that can be read back.
    before: Standing,
}

impl Score {
    pub fn new() -> Arc<Self> {
        Arc::new(Self {
            slots: (0..LONG).map(|_| AtomicU64::new(0)).collect(),
            count: AtomicUsize::new(0),
            before: Standing::new(),
        })
    }

    pub fn count(&self) -> usize {
        self.count.load(Ordering::Acquire)
    }

    fn at(&self, which: usize, now: usize) -> (usize, [u8; 3]) {
        let word = self.slots[which % LONG].load(Ordering::Relaxed);
        unpacked(word, now)
    }

    /// Puts down `data`, played at the sample `at`. None is sooner than
    /// the one before.
    pub fn write(&self, at: usize, data: [u8; 3]) {
        let count = self.count.load(Ordering::Relaxed);
        if let Some(old) = count.checked_sub(KEPT) {
            self.before.follow(self.at(old, at).1);
        }
        self.slots[count % LONG].store(packed(at, data), Ordering::Relaxed);
        self.count.store(count + 1, Ordering::Release);
    }

    /// What was played from the sample `from` up to `to`, by when after
    /// `from` it was: with how things stood then first.
    pub fn between(&self, from: usize, to: usize) -> Vec<Event> {
        let mut reads = Reads::new();
        reads.catch_up(self, from);
        let mut all: Vec<Event> = reads
            .owed
            .iter()
            .map(|data| Event {
                offset: 0,
                data: *data,
            })
            .collect();
        let rest = (reads.next.unwrap_or(0)..self.count()).map(|k| self.at(k, from));
        let within = rest.take_while(|(at, _)| *at < to);
        all.extend(within.map(|(at, data)| Event {
            offset: at.saturating_sub(from) as u32,
            data,
        }));
        all
    }
}

/// How far one plugin has heard, and what it is still to be told of
/// what came before it did.
pub struct Reads {
    next: Option<usize>,
    owed: Vec<[u8; 3]>,
    told: usize,
    hush: bool,
    // How things stand, as they are found out.
    stands: Standing,
    now: Vec<Event>,
}

impl Default for Reads {
    fn default() -> Self {
        Self::new()
    }
}

impl Reads {
    pub fn new() -> Self {
        Self {
            next: None,
            owed: Vec::with_capacity(MOST_SAID),
            told: 0,
            hush: false,
            stands: Standing::new(),
            now: Vec::with_capacity(AT_ONCE),
        }
    }

    // Finds how things stood at the sample `at`, and reads on from
    // there.
    fn catch_up(&mut self, score: &Score, at: usize) {
        let count = score.count();
        self.stands.clear();
        self.told = 0;
        score.before.all(|data| self.stands.follow(data));
        let first = count.saturating_sub(KEPT);
        let sooner = |k: &usize| score.at(*k, at).0 < at;
        let next = (first..count).take_while(sooner).fold(first, |_, k| {
            self.stands.follow(score.at(k, at).1);
            k + 1
        });
        self.owed.clear();
        self.stands.all(|data| self.owed.push(data));
        self.next = Some(next);
    }

    /// Reads on from what is played from here on, and has all that is
    /// down let go of.
    pub fn forget(&mut self, score: &Score) {
        (self.next, self.told, self.hush) = (Some(score.count()), 0, true);
        self.owed.clear();
    }

    /// What is to be heard in the `n` samples from `at` by one that the
    /// sound comes to `late`, and whether it is first to let go of all
    /// it has.
    pub fn read(&mut self, score: &Score, at: usize, n: usize, late: usize) -> (&[Event], bool) {
        let count = score.count();
        match self.next {
            Some(next) if count - next <= KEPT => (),
            // It has been too far behind to know what it missed.
            Some(_) => {
                self.catch_up(score, at.saturating_sub(late));
                self.hush = true;
            }
            None => self.catch_up(score, at.saturating_sub(late)),
        }
        self.now.clear();
        let owed = self.owed[self.told..].iter().take(AT_ONCE);
        self.now.extend(owed.map(|data| Event {
            offset: 0,
            data: *data,
        }));
        self.told += self.now.len();
        let mut next = self.next.unwrap_or(count);
        while next < count && self.now.len() < AT_ONCE {
            let (played, data) = score.at(next, at);
            let comes = played + late;
            if comes >= at + n {
                break;
            }
            self.now.push(Event {
                offset: comes.saturating_sub(at) as u32,
                data,
            });
            next += 1;
        }
        self.next = Some(next);
        (&self.now, std::mem::take(&mut self.hush))
    }
}
