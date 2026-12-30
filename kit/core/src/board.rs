//! The memory our plugins share to hand each other sound
//! (`docs/decisions/0017-sound-sent-from-plugin-to-plugin.md`).
//!
//! Each plugin is a library of its own, and some hosts give each a
//! process of its own, so the one thing two of them can both reach is
//! memory the system knows by name. It has room for `SLOTS` senders,
//! each with who it is and a ring of its last sound, and for the names
//! of those that take from them.
//!
//! Everything in it is an atomic and zeros are an empty board, so
//! whoever comes first finds it ready. A sender writes sound and then
//! how far it has got; a taker reads that and then the sound. Neither
//! waits. What is found here was written by another program and is
//! never trusted further than its size: every index is wrapped and
//! every name is checked to be text.

use std::sync::atomic::{AtomicI64, AtomicU8, AtomicU32, AtomicU64, Ordering, fence};
use std::time::{SystemTime, UNIX_EPOCH};

/// How many can send at once.
pub const SLOTS: usize = 128;
/// How many takers are named at once, so a sender can say who hears it.
pub const TAKERS: usize = 256;
/// How much of its sound a sender keeps, in frames: a third of a
/// second at 192 kHz.
pub const RING: usize = 1 << 16;
/// How long a name may be, in bytes.
pub const NAME: usize = 96;
/// A place in the song for a sender that has none.
const NOWHERE: i64 = i64::MIN;
// How many turns of the song (a start, a loop, a jump) are kept.
const MARKS: usize = 16;
// How long one unheard of is still believed to be there, and after how
// long its room may be taken by another.
const HERE_MS: u64 = 4_000;
const GONE_MS: u64 = 20_000;
// Changes whenever the shape of what follows does: two builds that
// would read each other wrong never meet.
#[cfg(any(windows, unix))]
const CALLED: &str = "dap-sends-1";

/// The three things one is known by.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Named {
    /// What a person has called it, or nothing.
    pub name: String,
    /// The track it is on, as its host says, or nothing.
    pub track: String,
    pub plugin: String,
}

#[repr(C)]
struct Words {
    // Odd while it is being written.
    turn: AtomicU32,
    bytes: [AtomicU8; NAME * 3],
}

#[repr(C)]
struct Mark {
    // How much had been sent when the song stood at `at`.
    from: AtomicU64,
    at: AtomicI64,
}

#[repr(C)]
struct Slot {
    owner: AtomicU64,
    // The number takers know it by: 0 until it is ready to be read.
    id: AtomicU64,
    beat: AtomicU64,
    since: AtomicU64,
    // A number a taker has asked it to go by from now on.
    asked: AtomicU64,
    process: AtomicU32,
    rate: AtomicU32,
    // How late what it sends is, by its own doing, in frames.
    late: AtomicU32,
    words: Words,
    tape: Tape,
}

// How much has gone into a ring, and where in the song each stretch of
// it stood.
#[repr(C)]
pub(crate) struct Tape {
    marks: [Mark; MARKS],
    marked: AtomicU64,
    head: AtomicU64,
}

// What has shipped is read by this shape.
const _: () = assert!(size_of::<Slot>() == 48 + 296 + MARKS * 16 + 16);

#[repr(C)]
struct Taker {
    owner: AtomicU64,
    id: AtomicU64,
    beat: AtomicU64,
    words: Words,
    // What it asks its sender to hold back, as `Hold` has it. It is in
    // room that was always there and never used, so nothing has moved,
    // and nought is nothing asked.
    wants: AtomicU32,
}

// What has shipped is read by this shape.
const _: () = assert!(size_of::<Taker>() == 24 + 296);

/// What the taker `owner` is known as by the sender of its sidechain
/// `k`: one that takes from several is there once for each.
pub fn seat(owner: u64, k: usize) -> u64 {
    owner ^ (k as u64) << 56
}

fn is_seat_of(seat: u64, owner: u64) -> bool {
    (seat ^ owner) << 8 == 0
}

// So many billionths of a second at the most, a good deal more than a
// ring holds, and beside them whether it is wanted in a render.
const LONGEST: u32 = (1 << 30) - 1;
const IN_A_RENDER: u32 = 1 << 31;

/// How long a sender holds its own sound back, or is asked to, for what
/// it sends to be there in time. In billionths of a second, since the
/// two may be at different rates.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Hold {
    pub playing: u32,
    /// Whether it is wanted in a render, where how long is the kit's to
    /// say and not the taker's.
    pub rendering: bool,
}

impl Hold {
    /// So many frames at `rate`.
    pub fn of(frames: u32, rate: f32, rendering: bool) -> Self {
        let long = f64::from(frames) * 1e9 / f64::from(rate.max(1.0));
        Self {
            playing: long.round().min(f64::from(LONGEST)) as u32,
            rendering,
        }
    }

    /// How many frames that is at `rate`.
    pub fn frames(self, rate: f32) -> u32 {
        (f64::from(self.playing) * f64::from(rate) / 1e9).round() as u32
    }

    fn read(n: u32) -> Self {
        Self {
            playing: n & LONGEST,
            rendering: n & IN_A_RENDER != 0,
        }
    }

    fn told(self) -> u32 {
        self.playing.min(LONGEST) | if self.rendering { IN_A_RENDER } else { 0 }
    }
}

// A frame's left and right lie beside each other.
type Ring = [[AtomicU32; 2]; RING];

/// A sender, as a page lists it.
#[derive(Debug, Clone, PartialEq)]
pub struct Sender {
    pub slot: usize,
    pub owner: u64,
    pub id: u64,
    pub named: Named,
    pub rate: f32,
    /// Whether it is in this same process.
    pub near: bool,
    since: u64,
}

pub struct Board {
    base: *mut u8,
    slots: usize,
    keeps: Keeps,
    // The number of this process, as those that send from it say it.
    here: u32,
}

// Everything reached through `base` is an atomic.
unsafe impl Send for Board {}
unsafe impl Sync for Board {}

enum Keeps {
    // Held so that it is let go with the board.
    Own(#[allow(dead_code)] Box<[AtomicU64]>),
    #[cfg(any(windows, unix))]
    Machine(#[allow(dead_code)] machine::Map),
}

const fn whole(size: usize) -> usize {
    // To a boundary memory is handed out by on any of them.
    size.next_multiple_of(1 << 16)
}

const fn front(slots: usize) -> usize {
    whole(slots * size_of::<Slot>() + TAKERS * size_of::<Taker>())
}

const fn size(slots: usize) -> usize {
    front(slots) + slots * size_of::<Ring>()
}

/// The time in milliseconds, alike in every process.
pub fn now_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_millis() as u64)
}

fn write_words(to: &Words, named: &Named) {
    let turn = to.turn.load(Ordering::Relaxed) | 1;
    to.turn.store(turn, Ordering::Relaxed);
    fence(Ordering::Release);
    let parts = [&named.name, &named.track, &named.plugin];
    for (part, room) in parts.into_iter().zip(to.bytes.chunks(NAME)) {
        // Cut short between letters, not inside one.
        let end = (0..=part.len().min(NAME))
            .rev()
            .find(|&n| part.is_char_boundary(n))
            .unwrap_or(0);
        let bytes = part.as_bytes()[..end].iter().copied();
        for (slot, byte) in room.iter().zip(bytes.chain(std::iter::repeat(0))) {
            slot.store(byte, Ordering::Relaxed);
        }
    }
    to.turn.store(turn.wrapping_add(1), Ordering::Release);
}

fn read_words(from: &Words) -> Option<Named> {
    for _ in 0..8 {
        let turn = from.turn.load(Ordering::Acquire);
        let bytes: Vec<u8> = from
            .bytes
            .iter()
            .map(|b| b.load(Ordering::Relaxed))
            .collect();
        fence(Ordering::Acquire);
        if turn & 1 == 1 || from.turn.load(Ordering::Relaxed) != turn {
            std::thread::yield_now();
            continue;
        }
        let mut parts = bytes.chunks(NAME).map(|part| {
            let end = part.iter().position(|b| *b == 0).unwrap_or(NAME);
            // Another program's bytes: text, and nothing that would
            // break a line.
            String::from_utf8_lossy(&part[..end]).replace(char::is_control, " ")
        });
        return Some(Named {
            name: parts.next()?,
            track: parts.next()?,
            plugin: parts.next()?,
        });
    }
    None
}

impl Tape {
    /// As though nothing had been written.
    pub(crate) fn begin(&self) {
        self.head.store(0, Ordering::Relaxed);
        self.marked.store(0, Ordering::Relaxed);
    }

    /// How much has been written.
    pub(crate) fn head(&self) -> u64 {
        self.head.load(Ordering::Acquire)
    }

    /// Says a stretch up to `head` is there to be read.
    pub(crate) fn reaches(&self, head: u64) {
        self.head.store(head, Ordering::Release);
    }

    /// From the writer, before a stretch that begins at `at` in the
    /// song, if the song is playing: where in the ring it goes.
    pub(crate) fn goes_on(&self, at: Option<i64>) -> u64 {
        let head = self.head.load(Ordering::Relaxed);
        let marked = self.marked.load(Ordering::Relaxed);
        let at = at.unwrap_or(NOWHERE);
        // Marked only where the song has not simply run on.
        let runs_on = marked > 0 && {
            let last = &self.marks[(marked - 1) as usize % MARKS];
            let was = last.at.load(Ordering::Relaxed);
            let gone = head.wrapping_sub(last.from.load(Ordering::Relaxed));
            match (was, at) {
                (NOWHERE, NOWHERE) => true,
                (NOWHERE, _) | (_, NOWHERE) => false,
                _ => was.wrapping_add_unsigned(gone) == at,
            }
        };
        if !runs_on {
            let mark = &self.marks[marked as usize % MARKS];
            mark.from.store(head, Ordering::Relaxed);
            mark.at.store(at, Ordering::Relaxed);
            self.marked.store(marked + 1, Ordering::Release);
        }
        head
    }

    /// How much had been written when the song stood at `at`: see
    /// `Board::when`.
    pub(crate) fn when(&self, at: i64) -> Option<u64> {
        let head = self.head();
        let marked = self.marked.load(Ordering::Acquire);
        let mut until = None;
        let mut best: Option<u64> = None;
        for k in (marked.saturating_sub(MARKS as u64)..marked).rev() {
            let mark = &self.marks[k as usize % MARKS];
            let (from, stood) = (
                mark.from.load(Ordering::Relaxed),
                mark.at.load(Ordering::Relaxed),
            );
            // How far this stretch goes: the newest goes on past what
            // has been sent, and an older one to where the next began.
            let long = match until {
                None => head.saturating_sub(from) + RING as u64 / 2,
                Some(next) => u64::saturating_sub(next, from),
            };
            until = Some(from);
            if stood == NOWHERE || at < stood {
                continue;
            }
            let on = at.abs_diff(stood);
            // Round a loop the song stands at one place many times: the
            // time nearest to what is being sent now is the one meant.
            let count = from + on;
            if on < long && best.is_none_or(|b| count.abs_diff(head) < b.abs_diff(head)) {
                best = Some(count);
            }
        }
        best.filter(|count| count + RING as u64 / 2 > head)
    }

    /// Where the song stood when `count` had been written, if it was
    /// playing and that is still known.
    pub(crate) fn stood(&self, count: u64) -> Option<i64> {
        let marked = self.marked.load(Ordering::Acquire);
        (marked.saturating_sub(MARKS as u64)..marked)
            .rev()
            .map(|k| &self.marks[k as usize % MARKS])
            .find(|mark| mark.from.load(Ordering::Relaxed) <= count)
            .and_then(|mark| {
                let at = mark.at.load(Ordering::Relaxed);
                let on = count - mark.from.load(Ordering::Relaxed).min(count);
                (at != NOWHERE).then(|| at.wrapping_add_unsigned(on))
            })
    }
}

impl Board {
    /// One of its own that nothing else can reach, with room for
    /// `slots`: for a test, which must not be heard by a host that is
    /// open.
    pub fn own(slots: usize) -> Self {
        let words = size(slots) / size_of::<AtomicU64>();
        let room: Box<[AtomicU64]> = (0..words).map(|_| AtomicU64::new(0)).collect();
        Self {
            base: room.as_ptr() as *mut u8,
            slots,
            keeps: Keeps::Own(room),
            here: std::process::id(),
        }
    }

    // One whose every sender says it is in another program.
    #[cfg(test)]
    pub(crate) fn own_elsewhere(slots: usize) -> Self {
        let mut board = Self::own(slots);
        board.here = 0;
        board
    }

    /// The one every plugin of ours on this machine shares. `None`
    /// where the system will not give it. Off the audio thread.
    pub fn machine() -> Option<Self> {
        #[cfg(any(windows, unix))]
        return Self::called(CALLED);
        #[cfg(not(any(windows, unix)))]
        None
    }

    #[cfg(any(windows, unix))]
    fn called(name: &str) -> Option<Self> {
        let map = machine::Map::open(name, size(SLOTS))?;
        let board = Self {
            base: map.base(),
            slots: SLOTS,
            keeps: Keeps::Machine(map),
            here: std::process::id(),
        };
        board.back(0, front(SLOTS)).then_some(board)
    }

    // Has the system stand behind a stretch of it, which it does not
    // for the room of a sender that has never been there.
    fn back(&self, from: usize, long: usize) -> bool {
        match &self.keeps {
            Keeps::Own(_) => true,
            #[cfg(any(windows, unix))]
            Keeps::Machine(map) => map.back(from, long),
        }
    }

    fn slots(&self) -> &[Slot] {
        // In bounds by `size`, and zeros are a valid one.
        unsafe { std::slice::from_raw_parts(self.base.cast(), self.slots) }
    }

    fn takers(&self) -> &[Taker] {
        unsafe {
            let at = self.base.add(self.slots * size_of::<Slot>());
            std::slice::from_raw_parts(at.cast(), TAKERS)
        }
    }

    fn ring_at(&self, slot: usize) -> usize {
        front(self.slots) + (slot % self.slots) * size_of::<Ring>()
    }

    // Only of a slot that has been claimed: until then nothing stands
    // behind it.
    fn ring(&self, slot: usize) -> &Ring {
        unsafe { &*self.base.add(self.ring_at(slot)).cast() }
    }

    fn slot(&self, slot: usize) -> &Slot {
        &self.slots()[slot % self.slots]
    }

    // ---- for a sender, off the audio thread

    /// Takes room for the sender `owner`, or finds the room it has.
    /// `None` when all of it is taken. It is not listed until
    /// `answer_to` gives it a number.
    pub fn claim(&self, owner: u64) -> Option<usize> {
        let slots = self.slots();
        let held = slots
            .iter()
            .position(|s| s.owner.load(Ordering::Acquire) == owner);
        if held.is_some() {
            return held;
        }
        let now = now_ms();
        let free = |s: &Slot| {
            s.owner
                .compare_exchange(0, owner, Ordering::AcqRel, Ordering::Acquire)
                .is_ok()
        };
        // One whose program went without letting go is taken only when
        // there is no other room.
        let left = |s: &Slot| {
            let was = s.owner.load(Ordering::Acquire);
            let beat = s.beat.load(Ordering::Relaxed);
            now.saturating_sub(beat) > GONE_MS
                && s.owner
                    .compare_exchange(was, owner, Ordering::AcqRel, Ordering::Acquire)
                    .is_ok()
        };
        let at = slots
            .iter()
            .position(free)
            .or_else(|| slots.iter().position(left))?;
        let slot = &slots[at];
        slot.id.store(0, Ordering::Release);
        slot.beat.store(now, Ordering::Relaxed);
        slot.since.store(now, Ordering::Relaxed);
        slot.asked.store(0, Ordering::Relaxed);
        slot.tape.begin();
        slot.process.store(std::process::id(), Ordering::Relaxed);
        if !self.back(self.ring_at(at), size_of::<Ring>()) {
            slot.owner.store(0, Ordering::Release);
            return None;
        }
        // Touched here, so the audio thread is not the first to.
        for frame in self.ring(at) {
            frame.iter().for_each(|x| x.store(0, Ordering::Relaxed));
        }
        Some(at)
    }

    /// Whether `slot` is still `owner`'s.
    pub fn holds(&self, slot: usize, owner: u64) -> bool {
        self.slot(slot).owner.load(Ordering::Acquire) == owner
    }

    /// Says what the sender in `slot` goes by, that it is here, and how
    /// late what it sends is.
    pub fn answer_to(&self, slot: usize, id: u64, named: Option<&Named>, late: u32) {
        let slot = self.slot(slot);
        if let Some(named) = named {
            write_words(&slot.words, named);
        }
        slot.late.store(late, Ordering::Relaxed);
        slot.beat.store(now_ms(), Ordering::Relaxed);
        slot.id.store(id, Ordering::Release);
    }

    /// The number a taker has asked the sender in `slot` to go by, once.
    pub fn asked(&self, slot: usize) -> Option<u64> {
        Some(self.slot(slot).asked.swap(0, Ordering::AcqRel)).filter(|id| *id != 0)
    }

    /// Asks the sender in `slot` to go by `id` from now on.
    pub fn ask(&self, slot: usize, id: u64) {
        self.slot(slot).asked.store(id, Ordering::Release);
    }

    /// Gives the room back, if it is still `owner`'s.
    pub fn leave(&self, slot: usize, owner: u64) {
        let slot = self.slot(slot);
        if slot.owner.load(Ordering::Acquire) != owner {
            return;
        }
        slot.id.store(0, Ordering::Release);
        slot.owner.store(0, Ordering::Release);
    }

    /// How long those that take from the sender in `slot` want it to
    /// hold its own sound back: as long as the one that wants the most.
    pub fn wanted(&self, slot: usize) -> Hold {
        let slot = self.slot(slot);
        let (id, me) = (
            slot.id.load(Ordering::Acquire),
            slot.owner.load(Ordering::Acquire),
        );
        let now = now_ms();
        self.takers()
            .iter()
            .filter(|t| id != 0 && t.id.load(Ordering::Acquire) == id)
            .filter(|t| !is_seat_of(t.owner.load(Ordering::Acquire), me))
            .filter(|t| now.saturating_sub(t.beat.load(Ordering::Relaxed)) <= HERE_MS)
            .map(|t| Hold::read(t.wants.load(Ordering::Acquire)))
            .fold(Hold::default(), |a, b| Hold {
                playing: a.playing.max(b.playing),
                rendering: a.rendering || b.rendering,
            })
    }

    // ---- who is here, for a page and for finding one

    /// Every sender there is, the first to come first.
    pub fn senders(&self) -> Vec<Sender> {
        let now = now_ms();
        let mut all: Vec<Sender> = self
            .slots()
            .iter()
            .enumerate()
            .filter_map(|(i, slot)| {
                let id = slot.id.load(Ordering::Acquire);
                let heard = now.saturating_sub(slot.beat.load(Ordering::Relaxed));
                if id == 0 || heard > HERE_MS {
                    return None;
                }
                Some(Sender {
                    slot: i,
                    owner: slot.owner.load(Ordering::Acquire),
                    id,
                    named: read_words(&slot.words)?,
                    rate: f32::from_bits(slot.rate.load(Ordering::Relaxed)),
                    near: slot.process.load(Ordering::Relaxed) == self.here,
                    since: slot.since.load(Ordering::Relaxed),
                })
            })
            .collect();
        all.sort_by_key(|s| (s.since, s.owner));
        all
    }

    /// Which of `all` answers to `id`. Where more than one does, the
    /// one in this process, then the one still called `called`, then
    /// the one that was there first.
    pub fn best<'a>(all: &'a [Sender], id: u64, called: &Named) -> Option<&'a Sender> {
        all.iter()
            .filter(|s| s.id == id)
            .min_by_key(|s| (!s.near, s.named != *called, s.since))
    }

    /// The first in this process that answers to `id`, or failing that
    /// anywhere, by looking at the numbers alone: for the audio thread,
    /// when a sender has come since anyone last looked properly.
    pub fn glance(&self, id: u64) -> Option<usize> {
        let me = self.here;
        let mut far = None;
        for (i, slot) in self.slots().iter().enumerate() {
            if id == 0 || slot.id.load(Ordering::Acquire) != id {
                continue;
            }
            if slot.process.load(Ordering::Relaxed) == me {
                return Some(i);
            }
            far = far.or(Some(i));
        }
        far
    }

    /// Puts `owner`'s name among those that take from `id`, with how
    /// long it wants that sender to hold its own sound back.
    pub fn takes(&self, owner: u64, id: u64, named: &Named, wants: Hold) {
        let now = now_ms();
        let all = self.takers();
        let mine = all
            .iter()
            .find(|t| t.owner.load(Ordering::Acquire) == owner)
            .or_else(|| {
                all.iter().find(|t| {
                    let was = t.owner.load(Ordering::Acquire);
                    let left = now.saturating_sub(t.beat.load(Ordering::Relaxed)) > GONE_MS;
                    (was == 0 || left)
                        && t.owner
                            .compare_exchange(was, owner, Ordering::AcqRel, Ordering::Acquire)
                            .is_ok()
                })
            });
        let Some(mine) = mine else {
            return;
        };
        write_words(&mine.words, named);
        mine.beat.store(now, Ordering::Relaxed);
        mine.wants.store(wants.told(), Ordering::Release);
        mine.id.store(id, Ordering::Release);
    }

    /// Takes `owner`'s name off again.
    pub fn takes_nothing(&self, owner: u64) {
        for taker in self.takers() {
            if taker.owner.load(Ordering::Acquire) == owner {
                taker.id.store(0, Ordering::Release);
                taker.wants.store(0, Ordering::Relaxed);
                taker.owner.store(0, Ordering::Release);
            }
        }
    }

    /// Who takes from `id`.
    pub fn taken_by(&self, id: u64) -> Vec<Named> {
        let now = now_ms();
        self.takers()
            .iter()
            .filter(|t| id != 0 && t.id.load(Ordering::Acquire) == id)
            .filter(|t| now.saturating_sub(t.beat.load(Ordering::Relaxed)) <= HERE_MS)
            .filter_map(|t| read_words(&t.words))
            .collect()
    }

    // ---- the sound, on the audio thread

    /// Sends a block from `slot`, which began at `at` in the song if
    /// the song is playing.
    pub fn send(&self, slot: usize, rate: f32, at: Option<i64>, sound: [&[f32]; 2]) {
        let ring = self.ring(slot);
        let slot = self.slot(slot);
        slot.rate.store(rate.to_bits(), Ordering::Relaxed);
        let head = slot.tape.goes_on(at);
        let frames = sound[0].len().min(sound[1].len());
        for (i, (l, r)) in sound[0].iter().zip(sound[1]).enumerate() {
            let frame = &ring[(head as usize).wrapping_add(i) % RING];
            frame[0].store(l.to_bits(), Ordering::Relaxed);
            frame[1].store(r.to_bits(), Ordering::Relaxed);
        }
        slot.tape.reaches(head + frames as u64);
    }

    /// Whether `slot` answers to `id`.
    pub fn answers(&self, slot: usize, id: u64) -> bool {
        id != 0 && self.slot(slot).id.load(Ordering::Acquire) == id
    }

    /// Whether the sender in `slot` is in this same process.
    pub fn is_near(&self, slot: usize) -> bool {
        self.slot(slot).process.load(Ordering::Relaxed) == self.here
    }

    /// How much `slot` has sent, at what rate, and how late it says it
    /// is of its own doing.
    pub fn sent(&self, slot: usize) -> (u64, f32, u32) {
        let slot = self.slot(slot);
        (
            slot.tape.head(),
            f32::from_bits(slot.rate.load(Ordering::Relaxed)),
            slot.late.load(Ordering::Relaxed),
        )
    }

    /// How much `slot` had sent when the song stood at `at`: the time
    /// nearest to now that it did, if it is in what is kept. It may be more than has
    /// been sent yet, by a sender that has not got there.
    pub fn when(&self, slot: usize, at: i64) -> Option<u64> {
        self.slot(slot).tape.when(at)
    }

    /// The frames of `slot` from `count` on, into `out`: each frame
    /// handed over as its left and right.
    pub fn read(
        &self,
        slot: usize,
        count: u64,
        frames: usize,
        mut out: impl FnMut(usize, [f32; 2]),
    ) {
        let ring = self.ring(slot);
        for i in 0..frames {
            let frame = &ring[(count as usize).wrapping_add(i) % RING];
            out(
                i,
                [
                    f32::from_bits(frame[0].load(Ordering::Relaxed)),
                    f32::from_bits(frame[1].load(Ordering::Relaxed)),
                ],
            );
        }
    }
}

#[cfg(windows)]
pub(crate) mod machine {
    use std::ffi::c_void;

    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn CreateFileMappingW(
            file: *mut c_void,
            security: *const c_void,
            protect: u32,
            high: u32,
            low: u32,
            name: *const u16,
        ) -> *mut c_void;
        fn MapViewOfFile(
            map: *mut c_void,
            access: u32,
            high: u32,
            low: u32,
            bytes: usize,
        ) -> *mut c_void;
        fn UnmapViewOfFile(base: *const c_void) -> i32;
        fn CloseHandle(handle: *mut c_void) -> i32;
        fn VirtualAlloc(at: *mut c_void, size: usize, kind: u32, protect: u32) -> *mut c_void;
    }

    const PAGE_READWRITE: u32 = 0x04;
    // Room is set aside and nothing stands behind it until asked for,
    // so 128 senders' worth costs nothing while three send.
    const SEC_RESERVE: u32 = 0x0400_0000;
    const MEM_COMMIT: u32 = 0x1000;
    const READ_AND_WRITE: u32 = 0x0002 | 0x0004;

    pub struct Map {
        handle: *mut c_void,
        base: *mut c_void,
    }

    impl Map {
        pub fn open(name: &str, size: usize) -> Option<Self> {
            let name: Vec<u16> = format!("Local\\{name}\0").encode_utf16().collect();
            // No file behind it: it goes when the last to hold it does.
            let nowhere = usize::MAX as *mut c_void;
            let handle = unsafe {
                CreateFileMappingW(
                    nowhere,
                    std::ptr::null(),
                    PAGE_READWRITE | SEC_RESERVE,
                    (size as u64 >> 32) as u32,
                    size as u32,
                    name.as_ptr(),
                )
            };
            if handle.is_null() {
                return None;
            }
            let base = unsafe { MapViewOfFile(handle, READ_AND_WRITE, 0, 0, size) };
            if base.is_null() {
                unsafe { CloseHandle(handle) };
                return None;
            }
            Some(Self { handle, base })
        }

        pub fn base(&self) -> *mut u8 {
            self.base.cast()
        }

        pub fn back(&self, from: usize, long: usize) -> bool {
            let at = unsafe { self.base().add(from) }.cast();
            unsafe { !VirtualAlloc(at, long, MEM_COMMIT, PAGE_READWRITE).is_null() }
        }

        /// Nothing to do here: the system forgets it by itself.
        pub fn forget(_: &str) {}
    }

    impl Drop for Map {
        fn drop(&mut self) {
            unsafe {
                UnmapViewOfFile(self.base);
                CloseHandle(self.handle);
            }
        }
    }
}

#[cfg(unix)]
pub(crate) mod machine {
    use std::ffi::{c_int, c_long, c_void};
    use std::os::fd::AsRawFd;
    use std::os::unix::fs::{MetadataExt, OpenOptionsExt};
    use std::path::Path;

    unsafe extern "C" {
        fn mmap(
            at: *mut c_void,
            long: usize,
            protect: c_int,
            flags: c_int,
            file: c_int,
            from: c_long,
        ) -> *mut c_void;
        fn munmap(at: *mut c_void, long: usize) -> c_int;
        fn getuid() -> u32;
    }

    const READ_AND_WRITE: c_int = 0x1 | 0x2;
    const SHARED: c_int = 0x1;

    pub struct Map {
        base: *mut c_void,
        size: usize,
    }

    impl Map {
        // A file kept in memory, this person's own. It has holes where
        // nothing was ever written, so it is only as large as its use.
        pub fn open(name: &str, size: usize) -> Option<Self> {
            let me = unsafe { getuid() };
            let dir = Path::new("/dev/shm");
            let dir = match dir.is_dir() {
                true => dir.to_path_buf(),
                false => std::env::temp_dir(),
            };
            let file = std::fs::OpenOptions::new()
                .read(true)
                .write(true)
                .create(true)
                .truncate(false)
                .mode(0o600)
                .open(dir.join(format!("{name}-{me}")))
                .ok()?;
            // Someone else's file by that name is not ours to write in.
            let found = file.metadata().ok()?;
            if found.uid() != me || !found.is_file() {
                return None;
            }
            if found.len() < size as u64 {
                file.set_len(size as u64).ok()?;
            }
            let base = unsafe {
                mmap(
                    std::ptr::null_mut(),
                    size,
                    READ_AND_WRITE,
                    SHARED,
                    file.as_raw_fd(),
                    0,
                )
            };
            (base as isize != -1 && !base.is_null()).then_some(Self { base, size })
        }

        pub fn base(&self) -> *mut u8 {
            self.base.cast()
        }

        pub fn back(&self, _: usize, _: usize) -> bool {
            true
        }

        /// Takes the name away, so nothing is left behind once those
        /// that have it open let go.
        pub fn forget(name: &str) {
            let me = unsafe { getuid() };
            for dir in [Path::new("/dev/shm").to_path_buf(), std::env::temp_dir()] {
                let _ = std::fs::remove_file(dir.join(format!("{name}-{me}")));
            }
        }
    }

    impl Drop for Map {
        fn drop(&mut self) {
            unsafe { munmap(self.base, self.size) };
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn named(name: &str) -> Named {
        Named {
            name: name.into(),
            track: "Drums".into(),
            plugin: "Kit Send".into(),
        }
    }

    fn heard(board: &Board, slot: usize, count: u64, frames: usize) -> Vec<f32> {
        let mut out = vec![0.0; frames];
        board.read(slot, count, frames, |i, [l, _]| out[i] = l);
        out
    }

    #[test]
    fn two_that_open_the_machines_memory_by_name_reach_one_another() {
        // A name of this test's own, so no host that is open hears it.
        let name = format!("dap-test-{}", std::process::id());
        let open = || Board::called(&name).expect("the system gives it");
        let (one, other) = (open(), open());
        assert_ne!(one.base, other.base, "each has a view of its own");

        let slot = one.claim(7).expect("room");
        one.answer_to(slot, 70, Some(&named("Kick")), 0);
        one.send(slot, 48_000.0, None, [&[0.25, 0.5], &[0.0, 0.0]]);

        let found = other.senders();
        assert_eq!(found.len(), 1);
        assert_eq!((found[0].id, &found[0].named), (70, &named("Kick")));
        assert_eq!(other.sent(found[0].slot).0, 2);
        assert_eq!(heard(&other, slot, 0, 2), [0.25, 0.5]);
        drop((one, other));
        #[cfg(unix)]
        for dir in [std::path::PathBuf::from("/dev/shm"), std::env::temp_dir()] {
            for file in std::fs::read_dir(dir).into_iter().flatten().flatten() {
                if file.file_name().to_string_lossy().starts_with(&name) {
                    let _ = std::fs::remove_file(file.path());
                }
            }
        }
    }

    #[test]
    fn a_sender_is_listed_once_it_has_a_number_and_not_after_it_leaves() {
        let board = Board::own(4);
        let slot = board.claim(1).unwrap();
        assert!(board.senders().is_empty(), "it has not said who it is");
        assert_eq!(board.claim(1), Some(slot), "it has room already");
        board.answer_to(slot, 10, Some(&named("Kick")), 0);
        assert_eq!(board.senders().len(), 1);
        board.leave(slot, 2);
        assert_eq!(board.senders().len(), 1, "it is not another's to give back");
        board.leave(slot, 1);
        assert!(board.senders().is_empty());
        assert!(!board.answers(slot, 10));
    }

    #[test]
    fn there_is_room_for_so_many_and_one_left_behind_is_taken_last() {
        let board = Board::own(4);
        let slots: Vec<usize> = (1..=4).map(|who| board.claim(who).unwrap()).collect();
        assert_eq!(board.claim(5), None, "full");
        // One whose program ended without a word.
        board.slot(slots[2]).beat.store(0, Ordering::Relaxed);
        assert_eq!(board.claim(5), Some(slots[2]));
        assert!(!board.holds(slots[2], 3), "whoever comes back can tell");
    }

    #[test]
    fn a_name_is_kept_whole_or_cut_between_letters() {
        let board = Board::own(4);
        let slot = board.claim(1).unwrap();
        let long = "é".repeat(NAME);
        for (given, kept) in [
            ("Kick", "Kick".to_string()),
            ("", String::new()),
            ("Trommel \u{1F941}", "Trommel \u{1F941}".to_string()),
            ("two\nlines", "two lines".to_string()),
            (&long, "é".repeat(NAME / 2)),
        ] {
            board.answer_to(slot, 1, Some(&named(given)), 0);
            assert_eq!(board.senders()[0].named.name, kept);
        }
    }

    #[test]
    fn where_two_answer_to_one_number_the_nearer_the_named_then_the_first_is_taken() {
        let one = |slot, near, name, since| Sender {
            slot,
            owner: slot as u64,
            id: 9,
            named: named(name),
            rate: 0.0,
            near,
            since,
        };
        for (all, want) in [
            (vec![one(0, true, "Kick", 5), one(1, true, "Snare", 1)], 0),
            (vec![one(0, false, "Kick", 1), one(1, true, "Snare", 5)], 1),
            (vec![one(0, true, "Tom", 5), one(1, true, "Snare", 1)], 1),
        ] {
            let found = Board::best(&all, 9, &named("Kick")).unwrap();
            assert_eq!(found.slot, want, "{all:?}");
        }
        assert_eq!(
            Board::best(&[one(0, true, "Kick", 1)], 8, &named("Kick")),
            None
        );
    }

    #[test]
    fn a_moment_in_the_song_is_found_in_what_was_sent() {
        let board = Board::own(4);
        let slot = board.claim(1).unwrap();
        let block = [0.0f32; 100];
        let send = |at| board.send(slot, 48_000.0, at, [&block, &block]);
        send(None);
        assert_eq!(board.when(slot, 0), None, "the song is not playing");
        // Three blocks from 1000, then back to 1000 for a loop.
        (0..3).for_each(|k| send(Some(1000 + k * 100)));
        send(Some(1000));
        for (at, want) in [
            // The last time the song stood there.
            (1000, Some(400)),
            (1099, Some(499)),
            // Sent on the first pass and not yet on this one: this pass
            // is what is meant, and it is on its way.
            (1150, Some(550)),
            (999, None),
        ] {
            assert_eq!(board.when(slot, at), want, "at {at}");
        }
        // The end of the first pass, asked for by one still there when
        // the sender has gone round.
        board.send(slot, 48_000.0, Some(5000), [&block, &block]);
        assert_eq!(board.when(slot, 1050), Some(450));
        assert_eq!(board.when(slot, 1250), Some(350));
    }

    #[test]
    fn takers_are_named_to_the_one_they_take_from() {
        let board = Board::own(4);
        board.takes(1, 10, &named("Bass"), Hold::default());
        board.takes(2, 10, &named("Pad"), Hold::default());
        board.takes(3, 11, &named("Lead"), Hold::default());
        let names = |id| -> Vec<String> {
            let all = board.taken_by(id).into_iter();
            all.map(|n| n.name).collect()
        };
        assert_eq!(names(10), ["Bass", "Pad"]);
        board.takes(1, 11, &named("Bass"), Hold::default());
        board.takes_nothing(3);
        assert_eq!(
            (names(10), names(11)),
            (vec!["Pad".into()], vec!["Bass".into()])
        );
        assert!(names(0).is_empty());
    }

    #[test]
    fn a_sender_is_asked_to_hold_back_as_long_as_the_one_that_wants_the_most() {
        let board = Board::own(4);
        let slot = board.claim(1).expect("room");
        board.answer_to(slot, 10, Some(&named("Kick")), 0);
        assert_eq!(board.wanted(slot), Hold::default());
        let wants = |frames, rendering| Hold::of(frames, 48_000.0, rendering);
        board.takes(2, 10, &named("Bass"), wants(256, false));
        board.takes(3, 10, &named("Pad"), wants(1024, false));
        board.takes(4, 10, &named("Lead"), wants(0, true));
        // Not its own, by any of its sidechains, and not another's.
        board.takes(seat(1, 2), 10, &named("Kick"), wants(9000, false));
        board.takes(5, 11, &named("Keys"), wants(9000, false));
        assert_eq!(board.wanted(slot), wants(1024, true));
        board.takes_nothing(3);
        board.takes_nothing(4);
        assert_eq!(board.wanted(slot), wants(256, false));
        // One from before this could be asked says nothing of it, in
        // the room of one that did.
        board.takes_nothing(2);
        let there = board
            .takers()
            .iter()
            .filter(|t| t.id.load(Ordering::Relaxed) == 0);
        assert!(
            there
                .into_iter()
                .all(|t| t.wants.load(Ordering::Relaxed) == 0)
        );
    }

    #[test]
    fn how_long_is_the_same_to_the_frame_at_any_rate() {
        for rate in [44_100.0, 48_000.0, 88_200.0, 96_000.0, 176_400.0, 192_000.0] {
            for frames in [0, 1, 39, 64, 2087, 8192, RING as u32 / 4] {
                assert_eq!(Hold::of(frames, rate, true).frames(rate), frames);
            }
        }
        assert_eq!(Hold::of(1024, 48_000.0, false).frames(96_000.0), 2048);
    }
}
