//! What is played to a chain: notes, controllers and pedals, kept in
//! the order they came for each plugin to hear as the sound of the same
//! moment comes to it.
//!
//! Each reads on from where it was, by count and not by time, so a
//! plugin that is made to wait longer hears nothing twice and misses
//! nothing. Whoever comes in is first told how things stand: the keys
//! that are down, the pedals and where each controller is.
//!
//! A plugin in the chain may play notes of its own. Those are kept in
//! the same way, for each that does, by when in the song they are: so
//! that whoever comes after may hear them with the sound of the same
//! moment too, along with what is played to the chain or in its place.

use crate::plan::{SOURCES, Source};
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

    // Whether `data` strikes a key, or puts down a pedal, that is down
    // here: which is then no longer.
    fn hands_over(&mut self, [status, a, b]: [u8; 3]) -> bool {
        let channel = usize::from(status & 0x0F);
        let key = 1u128 << (a & 0x7F);
        let pedal = match (status & 0xF0, a) {
            (0x90, _) if b > 0 => {
                let has = self.keys[channel] & key != 0;
                self.keys[channel] &= !key;
                return has;
            }
            (0xB0, SUSTAIN) => 0,
            (0xB0, SOSTENUTO) => 1,
            _ => return false,
        };
        let is_down = b >= 64;
        std::mem::take(&mut self.pedals[channel][pedal]) && is_down
    }

    fn join(&mut self, other: &Self) {
        for (all, some) in self.keys.iter_mut().zip(other.keys) {
            *all |= some;
        }
        for (all, some) in self
            .pedals
            .iter_mut()
            .flatten()
            .zip(other.pedals.iter().flatten())
        {
            *all |= some;
        }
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

    // Has this be how things stood at the sample `at`. Gives which of
    // `score` comes after.
    fn at(&self, score: &Score, at: usize) -> usize {
        let count = score.count();
        self.clear();
        score.before.all(|data| self.follow(data));
        let first = count.saturating_sub(KEPT);
        let sooner = |k: &usize| score.at(*k, at).0 < at;
        (first..count).take_while(sooner).fold(first, |_, k| {
            self.follow(score.at(k, at).1);
            k + 1
        })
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
    // No other has or ever had it.
    id: u64,
    slots: Box<[AtomicU64]>,
    // How many have ever been written.
    count: AtomicUsize,
    // How things stood before the first of those that can be read back.
    before: Standing,
}

impl Score {
    pub fn new() -> Arc<Self> {
        static LAST: AtomicU64 = AtomicU64::new(0);
        Arc::new(Self {
            id: LAST.fetch_add(1, Ordering::Relaxed),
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
        let stands = Standing::new();
        let next = stands.at(self, from);
        let mut all = Vec::new();
        stands.all(|data| all.push(Event { offset: 0, data }));
        let rest = (next..self.count()).map(|k| self.at(k, from));
        let within = rest.take_while(|(at, _)| *at < to);
        all.extend(within.map(|(at, data)| Event {
            offset: at.saturating_sub(from) as u32,
            data,
        }));
        all
    }
}

/// What one plugin of the chain has played, for those after it to hear.
pub struct Voice {
    pub score: Arc<Score>,
    down: Down,
    // How late what it plays is against what it heard.
    late: usize,
    last: usize,
}

impl Voice {
    pub fn new(late: usize) -> Self {
        Self {
            score: Score::new(),
            down: Down::default(),
            late,
            last: 0,
        }
    }

    /// Puts down what it played at the sample `at`, where the sound came
    /// to it `late`.
    pub fn play(&mut self, at: usize, late: usize, data: [u8; 3]) {
        self.last = at.saturating_sub(late + self.late).max(self.last);
        self.down.follow(data);
        self.score.write(self.last, data);
    }

    /// Lets go of everything it has down.
    pub fn let_go(&mut self) {
        let (score, last) = (&self.score, self.last);
        self.down.let_go(|data| score.write(last, data));
    }
}

const STRAIGHT: [u8; 2] = [0, 64];

// How far one plugin has heard one score, and what that has it hold.
struct Reader {
    from: u64,
    next: usize,
    down: Down,
    // The channels it has bent, a bit for each.
    bent: u16,
}

impl Reader {
    fn follow(&mut self, data: [u8; 3]) {
        self.down.follow(data);
        if data[0] & 0xF0 == 0xE0 {
            let on = 1 << (data[0] & 0x0F);
            self.bent = match data[1..] == STRAIGHT {
                true => self.bent & !on,
                false => self.bent | on,
            };
        }
    }
}

/// What one plugin hears: every score there is for it, how far it has
/// got in each, and what it is still to be told of what came before.
///
/// Where it is to hear another in place of one, a key that both have
/// down stays down: only the difference is told.
pub struct Ears {
    readers: Vec<Reader>,
    owed: Vec<[u8; 3]>,
    told: usize,
    hush: bool,
    // How things stand, as they are found out.
    stands: Standing,
    now: Vec<Event>,
}

/// The scores one plugin is to hear, in the order that notes of the same
/// moment are told.
pub type Scores<'a> = [Option<&'a Score>; SOURCES];

/// Those of `sources` that there are.
pub fn scores<'a>(sources: &[Source], score: impl Fn(Source) -> Option<&'a Score>) -> Scores<'a> {
    let mut all = sources.iter().filter_map(|from| score(*from));
    std::array::from_fn(|_| all.next())
}

impl Default for Ears {
    fn default() -> Self {
        Self::new()
    }
}

impl Ears {
    pub fn new() -> Self {
        Self {
            readers: Vec::with_capacity(SOURCES),
            owed: Vec::with_capacity(2 * MOST_SAID),
            told: 0,
            hush: false,
            stands: Standing::new(),
            now: Vec::with_capacity(AT_ONCE),
        }
    }

    fn owe(owed: &mut Vec<[u8; 3]>, data: [u8; 3]) {
        if owed.len() < owed.capacity() {
            owed.push(data);
        }
    }

    // Has `reader` read on from how things stood in `score` at the
    // sample `at`, taking over what it can of what is `left`.
    fn catch_up(&mut self, k: usize, score: &Score, at: usize, left: &mut (Down, u16)) {
        let next = self.stands.at(score, at);
        let (reader, owed) = (&mut self.readers[k], &mut self.owed);
        (reader.down, reader.bent, reader.next) = (Down::default(), 0, next);
        self.stands.all(|data| {
            reader.follow(data);
            if data[0] & 0xF0 == 0xE0 {
                left.1 &= !(1 << (data[0] & 0x0F));
            }
            if !left.0.hands_over(data) {
                Self::owe(owed, data);
            }
        });
    }

    fn let_go(&mut self, (mut down, bent): (Down, u16)) {
        let owed = &mut self.owed;
        down.let_go(|data| Self::owe(owed, data));
        for channel in (0..CHANNELS as u8).filter(|channel| bent & 1 << channel != 0) {
            Self::owe(owed, [0xE0 | channel, STRAIGHT[0], STRAIGHT[1]]);
        }
    }

    // Has it hear `scores` and no others, as they stood at the sample
    // `at` where it is new to one.
    fn turn_to(&mut self, scores: &Scores, at: usize) {
        let mut left = (Down::default(), 0);
        self.readers.retain(|reader| {
            let stays = scores.iter().flatten().any(|score| score.id == reader.from);
            if !stays {
                left.0.join(&reader.down);
                left.1 |= reader.bent;
            }
            stays
        });
        for score in scores.iter().flatten() {
            let known = self.readers.iter().position(|r| r.from == score.id);
            let k = match known {
                // It may have been too far behind to know what it missed.
                Some(k) if score.count() - self.readers[k].next <= KEPT => continue,
                Some(k) => {
                    let reader = &mut self.readers[k];
                    left.0.join(&reader.down);
                    left.1 |= reader.bent;
                    k
                }
                None => {
                    self.readers.push(Reader {
                        from: score.id,
                        next: 0,
                        down: Down::default(),
                        bent: 0,
                    });
                    self.readers.len() - 1
                }
            };
            self.catch_up(k, score, at, &mut left);
        }
        self.let_go(left);
    }

    /// Reads on from what is played from here on, and has all that is
    /// down let go of.
    pub fn forget(&mut self, scores: &Scores) {
        self.readers.clear();
        for score in scores.iter().flatten() {
            self.readers.push(Reader {
                from: score.id,
                next: score.count(),
                down: Down::default(),
                bent: 0,
            });
        }
        (self.told, self.hush) = (0, true);
        self.owed.clear();
    }

    /// What is to be heard of `scores` in the `n` samples from `at` by one
    /// that the sound comes to `late`, and whether it is first to let go
    /// of all it has.
    pub fn read(&mut self, scores: &Scores, at: usize, n: usize, late: usize) -> (&[Event], bool) {
        if self.told == self.owed.len() {
            self.owed.clear();
            self.told = 0;
        }
        self.turn_to(scores, at.saturating_sub(late));
        self.now.clear();
        let owed = self.owed[self.told..].iter().take(AT_ONCE);
        self.now.extend(owed.map(|data| Event {
            offset: 0,
            data: *data,
        }));
        self.told += self.now.len();
        while self.now.len() < AT_ONCE {
            // Whichever is next of them all.
            let mut first: Option<(usize, usize, [u8; 3])> = None;
            for score in scores.iter().flatten() {
                let Some(k) = self.readers.iter().position(|r| r.from == score.id) else {
                    continue;
                };
                let next = self.readers[k].next;
                if next >= score.count() {
                    continue;
                }
                let (played, data) = score.at(next, at);
                let comes = played + late;
                if comes < at + n && first.is_none_or(|(sooner, ..)| comes < sooner) {
                    first = Some((comes, k, data));
                }
            }
            let Some((comes, k, data)) = first else {
                break;
            };
            self.readers[k].next += 1;
            self.readers[k].follow(data);
            self.now.push(Event {
                offset: comes.saturating_sub(at) as u32,
                data,
            });
        }
        (&self.now, std::mem::take(&mut self.hush))
    }
}
