//! One instance looked at by another: what comes in and what goes out
//! of it, side by side, with its settings as they move
//! (`docs/decisions/0018-looking-at-a-plugin-from-another.md`).
//!
//! `Looks` is the half of whoever is looked at, which is any plugin.
//! It does nothing until it is asked, over the links. Then it opens a
//! `Room`, a piece of memory named by its number, and the runner
//! writes there with no lock and no wait. `Look` is the half of the
//! one looking (Kit Introspect), on threads of its own.
//!
//! In that room a looker can also ask for a trial: some sound, put
//! through a second copy of the plugin made off the audio thread.
//! What the sound is and what is read from the answer are the
//! looker's own. A plugin at the head of a chain (`Plugin::SENDER`)
//! can be asked to play it out loud instead, in place of its track.
//!
//! `Guest` is the first half for one that has none of its own: another
//! maker's plugin that one of ours holds. The one that holds it says
//! who it is, writes what goes through it and makes its copies, and
//! whoever looks need not know the difference.
//!
//! As on the board, what is found here was written by another program
//! and is trusted no further than its size.

use crate::board::{Named, RING, Tape, now_ms};
use crate::record::Record;
use crate::{Keep, Kind, Param, Parts, Plugin, Runner, Shared, Spec, Transport, Wants, state};
use std::sync::atomic::{AtomicBool, AtomicU8, AtomicU32, AtomicU64, Ordering, fence};
use std::sync::{Arc, Mutex, OnceLock, Weak};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

/// How much of what it hears one that is looked at keeps, in frames.
pub const HELD: usize = RING;
/// The longest sound a trial can be, in frames: 21 seconds at 48 kHz.
pub const TRIAL: usize = 1 << 20;
/// The part of a project that says what a chain is made of. One that
/// has it says so to whoever looks.
pub const CHAIN: &str = "kit.chain";

// Every setting and every meter there can be, and how many there could be
// before: those past that are kept in room at the end of `Head`, so one
// built before it still fits, and sees the first of them.
const ROWS: usize = FIRST_ROWS + LATER_ROWS + LAST_ROWS;
const FIRST_ROWS: usize = 720;
const LATER_ROWS: usize = 240;
const LAST_ROWS: usize = 640;
const MOVES: usize = 4096;
const ABOUT: usize = 192 << 10;
const STATE: usize = 2 << 20;
// How long after it was last asked for one goes on being looked at.
const WANTED_MS: u64 = 4_000;
// And how old the word of one that is here may be.
const HERE_MS: u64 = 3_000;
// Changes whenever the shape of `Head` does.
const CALLED: &str = "dap-look-1";
// The most a record of what the host asked can be, what the memory it
// is in goes by, and how often it is written afresh.
const BOOK: usize = 128 << 10;
const BOOK_CALLED: &str = "dap-calls-1";
const BOOK_EVERY: Duration = Duration::from_millis(500);
// How long the wish to hear only what it changes is believed.
const DIFFERS_MS: u64 = 1_500;
// How long going into and out of a trial played out loud takes.
const FADE_SECONDS: f32 = 0.005;

// What an asker wants done with a trial.
const COPY: u32 = 0;
const COPY_RENDERING: u32 = 1;
const ALOUD: u32 = 2;

// Text or bytes, written whole and read whole.
#[repr(C)]
struct Page<const LONG: usize> {
    // Odd while it is being written.
    turn: AtomicU64,
    long: AtomicU64,
    bytes: [AtomicU8; LONG],
}

#[repr(C)]
struct Moved {
    // The frame it was made at, which row it is and where to.
    at: AtomicU64,
    row: AtomicU64,
    to: AtomicU64,
}

#[repr(C)]
struct Head {
    // When the one looked at last said it is here, and when a looker
    // last said it is still looking.
    here: AtomicU64,
    wanted: AtomicU64,
    rate: AtomicU32,
    late: AtomicU32,
    rendering: AtomicU32,
    // The most any block since this was last read took, as a share of
    // the time there was for it.
    worst: AtomicU32,
    // How long all of it has taken, and over how many frames.
    busy_ns: AtomicU64,
    timed: AtomicU64,
    tape: Tape,
    rows: AtomicU64,
    values: [AtomicU64; FIRST_ROWS],
    moved: AtomicU64,
    moves: [Moved; MOVES],
    // A saved state, asked for and given.
    state_asked: AtomicU64,
    state_given: AtomicU64,
    // A trial. `asked` is raised last by the asker, and `done` last
    // by the one asked.
    asked: AtomicU64,
    done: AtomicU64,
    went: AtomicU32,
    how: AtomicU32,
    frames: AtomicU32,
    block: AtomicU32,
    stop: AtomicU64,
    took_ns: AtomicU64,
    trial_late: AtomicU32,
    // How far one played out loud has got.
    played: AtomicU32,
    trial_values: [AtomicU64; FIRST_ROWS],
    about: Page<ABOUT>,
    state: Page<STATE>,
    // When it was last asked to play only what it changes, in
    // milliseconds, and nought for no longer. Last, in room that was
    // there and not used, so one built before it still fits.
    differs: AtomicU64,
    // Whether that is wanted once both are as loud. One built before
    // it plays the change as it is.
    as_loud: AtomicU64,
    // What goes on from `values` and from `trial_values`.
    later: [AtomicU64; LATER_ROWS],
    trial_later: [AtomicU64; LATER_ROWS],
    // And from those.
    last: [AtomicU64; LAST_ROWS],
    trial_last: [AtomicU64; LAST_ROWS],
}

impl Head {
    // Where every row stands.
    fn all(&self) -> impl Iterator<Item = &AtomicU64> {
        self.values.iter().chain(&self.later).chain(&self.last)
    }

    // And where each is to stand in a trial.
    fn all_tried(&self) -> impl Iterator<Item = &AtomicU64> {
        self.trial_values
            .iter()
            .chain(&self.trial_later)
            .chain(&self.trial_last)
    }
}

type Heard = [[AtomicU32; 4]; HELD];
type Sound = [[AtomicU32; 2]; TRIAL];

const fn whole(size: usize) -> usize {
    size.next_multiple_of(1 << 16)
}

const HEARD_AT: usize = whole(size_of::<Head>());
const _: () = assert!(HEARD_AT == 37 << 16, "another layout needs another name");
const TRIAL_AT: usize = HEARD_AT + whole(size_of::<Heard>());
const SIZE: usize = TRIAL_AT + whole(size_of::<Sound>());

impl<const LONG: usize> Page<LONG> {
    // Whether there was room for it.
    fn write(&self, bytes: &[u8]) -> bool {
        if bytes.len() > LONG {
            return false;
        }
        let turn = self.turn.load(Ordering::Relaxed) | 1;
        self.turn.store(turn, Ordering::Relaxed);
        fence(Ordering::Release);
        self.long.store(bytes.len() as u64, Ordering::Relaxed);
        for (slot, byte) in self.bytes.iter().zip(bytes) {
            slot.store(*byte, Ordering::Relaxed);
        }
        self.turn.store(turn.wrapping_add(1), Ordering::Release);
        true
    }

    // And which writing it was, to tell a new one by.
    fn read(&self) -> Option<(u64, Vec<u8>)> {
        for _ in 0..50 {
            let turn = self.turn.load(Ordering::Acquire);
            if turn == 0 {
                return None;
            }
            let long = (self.long.load(Ordering::Relaxed) as usize).min(LONG);
            let bytes = self.bytes[..long]
                .iter()
                .map(|b| b.load(Ordering::Relaxed))
                .collect();
            fence(Ordering::Acquire);
            if turn & 1 == 0 && self.turn.load(Ordering::Relaxed) == turn {
                return Some((turn, bytes));
            }
            std::thread::sleep(Duration::from_millis(1));
        }
        None
    }
}

/// The memory between one that is looked at and those that look.
pub struct Room {
    base: *mut u8,
    keeps: Keeps,
    // What the host asked of it. A piece of its own: the rest is read
    // by its shape by what has shipped.
    book: Option<Book>,
}

type Written = Page<BOOK>;

enum Book {
    Own(Box<Written>),
    #[cfg(any(windows, unix))]
    Machine(crate::board::machine::Map),
}

impl Book {
    fn own() -> Self {
        // Zeros are what every part of it starts from.
        Self::Own(unsafe { Box::<Written>::new_zeroed().assume_init() })
    }

    #[cfg(any(windows, unix))]
    fn of(uid: u64) -> Option<Self> {
        let size = whole(size_of::<Written>());
        let map = crate::board::machine::Map::open(&format!("{BOOK_CALLED}-{uid:x}"), size)?;
        map.back(0, size).then_some(Self::Machine(map))
    }

    fn page(&self) -> &Written {
        match self {
            Self::Own(page) => page,
            #[cfg(any(windows, unix))]
            Self::Machine(map) => unsafe { &*map.base().cast() },
        }
    }
}

// Everything reached through `base` is an atomic.
unsafe impl Send for Room {}
unsafe impl Sync for Room {}

enum Keeps {
    Own,
    #[cfg(any(windows, unix))]
    Machine(crate::board::machine::Map),
}

// The rooms of a process that keeps to itself (`send::alone`).
static ROOMS: Mutex<Vec<(u64, Weak<Room>)>> = Mutex::new(Vec::new());

const fn own_layout() -> std::alloc::Layout {
    match std::alloc::Layout::from_size_align(SIZE, 64) {
        Ok(layout) => layout,
        Err(_) => panic!("a room has a size"),
    }
}

impl Room {
    /// One nothing outside this process can reach. Zeros, which the
    /// system gives without touching them all.
    pub fn own() -> Self {
        let base = unsafe { std::alloc::alloc_zeroed(own_layout()) };
        assert!(!base.is_null(), "no memory for a room");
        Self {
            base,
            keeps: Keeps::Own,
            book: Some(Book::own()),
        }
    }

    // The room of the instance `uid`, the same one for all that ask.
    fn of(uid: u64) -> Option<Arc<Self>> {
        if crate::send::is_alone() {
            let mut rooms = ROOMS.lock().ok()?;
            rooms.retain(|(_, room)| room.strong_count() > 0);
            let found = rooms.iter().find(|(whose, _)| *whose == uid);
            if let Some(room) = found.and_then(|(_, room)| room.upgrade()) {
                return Some(room);
            }
            let room = Arc::new(Self::own());
            rooms.push((uid, Arc::downgrade(&room)));
            return Some(room);
        }
        #[cfg(any(windows, unix))]
        {
            let map = crate::board::machine::Map::open(&called(uid), SIZE)?;
            map.back(0, TRIAL_AT).then(|| {
                Arc::new(Self {
                    base: map.base(),
                    keeps: Keeps::Machine(map),
                    book: Book::of(uid),
                })
            })
        }
        #[cfg(not(any(windows, unix)))]
        None
    }

    fn head(&self) -> &Head {
        unsafe { &*self.base.cast() }
    }

    fn heard(&self) -> &Heard {
        unsafe { &*self.base.add(HEARD_AT).cast() }
    }

    // Only once something stands behind it (`ready`).
    fn sound(&self) -> &Sound {
        unsafe { &*self.base.add(TRIAL_AT).cast() }
    }

    // Has the system stand behind the sound of a trial, which most
    // rooms never hold.
    fn ready(&self) -> bool {
        match &self.keeps {
            Keeps::Own => true,
            #[cfg(any(windows, unix))]
            Keeps::Machine(map) => map.back(TRIAL_AT, SIZE - TRIAL_AT),
        }
    }
}

impl Drop for Room {
    fn drop(&mut self) {
        if let Keeps::Own = self.keeps {
            unsafe { std::alloc::dealloc(self.base, own_layout()) };
        }
    }
}

fn called(uid: u64) -> String {
    format!("{CALLED}-{uid:x}")
}

// ---- a copy, to try things on

/// A sound to be put through a copy of a plugin.
pub struct Trial {
    pub rate: f32,
    /// How much the host is to give it at a time.
    pub block: usize,
    /// Whether it is to believe it is being rendered.
    pub rendering: bool,
    /// Every setting, from 0 to 1, the kit's own with them.
    pub values: Vec<f64>,
    pub parts: Parts,
    pub sound: [Vec<f32>; 2],
}

/// What came of it.
#[derive(Debug, Clone, Default)]
pub struct Tried {
    /// As long as what was given, and as late as the plugin is.
    pub sound: [Vec<f32>; 2],
    /// How late it says it is, in frames.
    pub late: u32,
    /// How long it all took.
    pub took: Duration,
}

/// `try_out`, without the plugin's type. Told to stop, it gives back
/// `None`.
pub type TryOut = fn(&Trial, &AtomicBool) -> Option<Tried>;

/// `TryOut` for one instance and not for a kind of plugin: what a side
/// gives where a copy takes more than the settings and the parts
/// (`Side::copier`).
pub type Copier = Arc<dyn Fn(&Trial, &AtomicBool) -> Option<Tried> + Send + Sync>;

/// Puts `trial` through a plugin of its own, made for it and let go
/// after. Never on the audio thread.
pub fn try_out<P: Plugin>(trial: &Trial, stop: &AtomicBool) -> Option<Tried> {
    run_through(&mut copy::<P>(trial, None), trial, stop)
}

/// A plugin ready for `trial`, joined to `common` where it has a side.
/// For a side that makes its own copies (`Side::copier`).
pub fn copy<P: Plugin>(trial: &Trial, common: Option<&crate::Common>) -> Runner<P> {
    let block = trial.block.clamp(1, 8192);
    let mut runner = Runner::<P>::joined(trial.rate, block, common);
    for (to, from) in runner.params.iter_mut().zip(&trial.values) {
        *to = from.clamp(0.0, 1.0);
    }
    let keep = Arc::new(Keep::of::<P>());
    keep.load(trial.parts.clone());
    runner.keep(keep);
    runner.set_rendering(trial.rendering);
    runner.settle();
    runner
}

/// Puts the sound of `trial` through a copy made ready for it.
pub fn run_through<P: Plugin>(
    runner: &mut Runner<P>,
    trial: &Trial,
    stop: &AtomicBool,
) -> Option<Tried> {
    let block = runner.max_block();
    let frames = trial.sound[0].len().min(trial.sound[1].len());
    let mut out = [vec![0.0; frames], vec![0.0; frames]];
    let mut took = Duration::ZERO;
    for start in (0..frames).step_by(block) {
        if stop.load(Ordering::Acquire) {
            return None;
        }
        let n = block.min(frames - start);
        // As a song at the tempo a host starts at, from its beginning.
        let at = Transport {
            playing: true,
            tempo: Some(120.0),
            beats: Some(start as f64 * 2.0 / trial.rate as f64),
            sample: Some(start as i64),
            signature: Some((4, 4)),
            bar: Some((start as f64 * 0.5 / trial.rate as f64).floor() * 4.0),
            ..Transport::default()
        };
        let began = Instant::now();
        runner.run(
            n,
            at,
            |ch, s, into| match trial
                .sound
                .get(ch)
                .filter(|_| ch < P::INFO.audio_in as usize)
            {
                Some(from) => into.copy_from_slice(&from[start + s..start + s + into.len()]),
                None => into.fill(0.0),
            },
            |ch, s, from| {
                if let Some(out) = out.get_mut(ch) {
                    out[start + s..start + s + from.len()].copy_from_slice(from);
                }
            },
            |_| {},
        );
        took += began.elapsed();
    }
    if P::INFO.audio_out == 1 {
        out[1] = out[0].clone();
    }
    Some(Tried {
        sound: out,
        late: runner.latency(),
        took,
    })
}

// ---- the one looked at

/// An instance's part in being looked at. Idle until asked.
#[derive(Default)]
pub struct Looks {
    spec: OnceLock<Spec>,
    keep: OnceLock<Weak<Keep>>,
    copier: OnceLock<Copier>,
    // What it is made of, where only a running instance knows.
    chain: Mutex<Option<String>>,
    // Those it holds that cannot be asked themselves.
    guests: Mutex<Vec<Weak<Guest>>>,
    room: OnceLock<Arc<Room>>,
    uid: AtomicU64,
    // When it was last asked for over the links, or by itself.
    asked: AtomicU64,
    on: AtomicBool,
    // The runner's: the trial it is playing out loud or has played,
    // how far it is in, and how much of what goes out is the trial.
    loud: AtomicU64,
    loud_at: AtomicU32,
    loud_share: AtomicU32,
}

/// What the link thread keeps between tendings: the trial under way.
/// It is waited for when this goes, since it runs the plugin's code
/// and the host may unload the plugin next.
#[derive(Default)]
pub(crate) struct Trying {
    said: Option<String>,
    // When what the host asked was last written down for a looker.
    booked: Option<Instant>,
    seen: u64,
    stop: Arc<AtomicBool>,
    thread: Option<JoinHandle<()>>,
}

impl Drop for Trying {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Release);
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
    }
}

impl Looks {
    /// Lets it be looked at: from a host's wrapper, or a test.
    pub fn open(&self, spec: Spec, keep: &Arc<Keep>) {
        let _ = self.spec.set(spec);
        let _ = self.keep.set(Arc::downgrade(keep));
    }

    /// Has its copies made by `copier`, and not from its settings and
    /// parts alone.
    pub(crate) fn copy_by(&self, copier: Copier) {
        let _ = self.copier.set(copier);
    }

    /// Says what it is made of, in place of what a project keeps of
    /// that: for one that holds others, who each go by another number
    /// every time they are made.
    pub(crate) fn made_of(&self, chain: &str) {
        if let Ok(mut kept) = self.chain.lock()
            && kept.as_deref() != Some(chain)
        {
            *kept = Some(chain.to_string());
        }
    }

    /// Has it use `room` and no other.
    pub fn open_in(&self, room: Arc<Room>) {
        let _ = self.room.set(room);
    }

    /// Someone wants to look.
    pub fn wanted(&self) {
        self.asked.store(now_ms(), Ordering::Release);
    }

    /// Someone wants to look at `uid`: at `own`, which this is, or at
    /// one that it holds.
    pub fn asked_for(&self, uid: u64, own: u64) {
        if uid == own {
            return self.wanted();
        }
        let guests = self.guests.lock().unwrap_or_else(|e| e.into_inner());
        let mut here = guests.iter().filter_map(Weak::upgrade);
        if let Some(guest) = here.find(|guest| guest.uid() == uid) {
            guest.wanted();
        }
    }

    /// Those that may be asked for by way of this one, in place of any
    /// before.
    pub fn host_to(&self, all: &[Arc<Guest>]) {
        let mut guests = self.guests.lock().unwrap_or_else(|e| e.into_inner());
        *guests = all.iter().map(Arc::downgrade).collect();
    }

    /// Whether anyone is looking.
    pub fn on(&self) -> bool {
        self.on.load(Ordering::Acquire)
    }

    fn room(&self) -> Option<&Arc<Room>> {
        self.on().then(|| self.room.get()).flatten()
    }

    // Whether anyone wants to look, by what was asked and by what a
    // looker says in the room itself. Where nobody does it stops.
    fn is_wanted(&self) -> bool {
        let now = now_ms();
        let fresh = |ms: u64| now.saturating_sub(ms) <= WANTED_MS;
        let room = || self.room.get().filter(|_| self.on());
        let wanted = fresh(self.asked.load(Ordering::Acquire))
            || room().is_some_and(|room| fresh(room.head().wanted.load(Ordering::Acquire)));
        if !wanted
            && self.on.swap(false, Ordering::AcqRel)
            && let Some(room) = self.room.get()
        {
            room.head().here.store(0, Ordering::Release);
        }
        wanted
    }

    // The room of `uid`, which this is, made if there is none.
    fn opened(&self, uid: u64) -> Option<&Arc<Room>> {
        self.uid.store(uid, Ordering::Relaxed);
        if self.room.get().is_none()
            && let Some(room) = Room::of(uid)
        {
            let _ = self.room.set(room);
        }
        self.room.get()
    }

    // Says who it is, where that is news, and that it is here.
    fn says(&self, head: &Head, said: String, trying: &mut Trying) {
        if trying.said.as_ref() != Some(&said) {
            head.about.write(said.as_bytes());
            trying.said = Some(said);
        }
        head.here.store(now_ms(), Ordering::Release);
        self.on.store(true, Ordering::Release);
    }

    /// Everything of it that is not for the audio thread.
    pub(crate) fn tend(&self, shared: &Shared, trying: &mut Trying) {
        if !self.is_wanted() {
            return;
        }
        let Some(spec) = self.spec.get() else {
            return;
        };
        let scope = shared.scope();
        let Some(room) = self.opened(scope.links.own()) else {
            return;
        };
        let head = room.head();
        let keep = || self.keep.get().and_then(Weak::upgrade);
        let said = about(
            spec,
            shared,
            keep().as_deref(),
            self.chain.lock().ok().and_then(|chain| chain.clone()),
        );
        self.says(head, said, trying);
        let due = trying.booked.is_none_or(|at| at.elapsed() >= BOOK_EVERY);
        if let Some(book) = room.book.as_ref().filter(|_| due) {
            let record = Record::of(shared.calls()).write();
            book.page().write(record.as_bytes());
            trying.booked = Some(Instant::now());
        }
        give_state(head, || {
            keep().map_or(Vec::new(), |keep| state::save(spec, shared, &keep))
        });
        let copier = self.copier.get().cloned();
        let able = Able {
            sender: spec.sender,
            hears: spec.info.audio_in > 0,
            settings: spec.params.len(),
            copier: copier.unwrap_or_else(|| Arc::new(spec.try_out)),
        };
        let parts = || keep().map_or_else(Parts::default, |keep| keep.parts());
        answer(room, scope.rate(), able, parts, trying);
    }

    // ---- the runner's part, on the audio thread

    /// When what the plugin is about to do is to be timed.
    pub(crate) fn clock(&self) -> Option<Instant> {
        self.on().then(Instant::now)
    }

    /// How someone who looks wants to hear only what it changes, if
    /// anyone does.
    pub(crate) fn differs(&self) -> Option<Wants> {
        let head = self.room()?.head();
        let since = head.differs.load(Ordering::Relaxed);
        let wanted = since != 0 && now_ms().saturating_sub(since) <= DIFFERS_MS;
        wanted.then(|| match head.as_loud.load(Ordering::Relaxed) {
            0 => Wants::AsItIs,
            _ => Wants::AsLoud,
        })
    }

    /// Plays a trial that was asked for out loud, over what goes out:
    /// only ever of a plugin that is a sender and nothing else.
    pub(crate) fn play(&self, n: usize, rate: f32, rendering: bool, outs: &mut [Vec<f32>]) {
        let Some(room) = self.room() else {
            // Nobody is looking any more, whoever asked for it.
            self.loud_share.store(0, Ordering::Relaxed);
            return;
        };
        let head = room.head();
        let asked = head.asked.load(Ordering::Acquire);
        let aloud = head.how.load(Ordering::Relaxed) == ALOUD;
        let done = head.done.load(Ordering::Acquire);
        if self.loud.load(Ordering::Relaxed) != asked {
            if !aloud || asked == done || rendering {
                return;
            }
            self.loud.store(asked, Ordering::Relaxed);
            self.loud_at.store(0, Ordering::Relaxed);
        }
        let mut share = f32::from_bits(self.loud_share.load(Ordering::Relaxed));
        let mut at = self.loud_at.load(Ordering::Relaxed) as usize;
        let frames = (head.frames.load(Ordering::Relaxed) as usize).min(TRIAL);
        let plays =
            aloud && asked != done && !rendering && head.stop.load(Ordering::Acquire) != asked;
        if !plays && share == 0.0 {
            if aloud && asked != done {
                finish(head, asked, at >= frames);
            }
            return;
        }
        let step = 1.0 / (FADE_SECONDS * rate).max(1.0);
        let sound = room.sound();
        for i in 0..n {
            let going = plays && at < frames;
            share = match going {
                true => (share + step).min(1.0),
                false => (share - step).max(0.0),
            };
            for (ch, out) in outs.iter_mut().enumerate() {
                let test = match at < frames {
                    true => tame(f32::from_bits(sound[at][ch.min(1)].load(Ordering::Relaxed))),
                    false => 0.0,
                };
                out[i] = out[i] * (1.0 - share) + test * share;
            }
            at = (at + 1).min(frames);
        }
        self.loud_at.store(at as u32, Ordering::Relaxed);
        self.loud_share.store(share.to_bits(), Ordering::Relaxed);
        head.played.store(at as u32, Ordering::Release);
        if share == 0.0 && asked != done {
            finish(head, asked, at >= frames);
        }
    }

    /// Writes a block: `ins` as late as `outs`, and the settings and
    /// meters as they stood for it.
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn write(
        &self,
        n: usize,
        rate: f32,
        at: Option<i64>,
        late: u32,
        rendering: bool,
        took: Option<Duration>,
        [ins, outs]: [&[Vec<f32>]; 2],
        [params, meters]: [&[f64]; 2],
    ) {
        let Some(room) = self.room() else {
            return;
        };
        let head = room.head();
        stands(head, rate, late, rendering);
        let from = head.tape.goes_on(at);
        head.rows
            .store((params.len() + meters.len()) as u64, Ordering::Relaxed);
        move_to(head, from, params);
        let held = head.all().skip(params.len());
        // From 0 to 1 as every row is, whoever reads them and however
        // old it is: a level over full scale is full.
        for (value, held) in meters.iter().zip(held) {
            held.store(value.clamp(0.0, 1.0).to_bits(), Ordering::Relaxed);
        }

        // One channel stands for both.
        let of = |bufs: &'_ [Vec<f32>], ch: usize, i: usize| {
            bufs.get(ch).or(bufs.last()).map_or(0.0f32, |b| b[i])
        };
        heard(room, from, n, rate, took, |i| {
            [of(ins, 0, i), of(ins, 1, i), of(outs, 0, i), of(outs, 1, i)]
        });
    }
}

// ---- what is written for whoever looks, from one place at a time

fn stands(head: &Head, rate: f32, late: u32, rendering: bool) {
    head.rate.store(rate.to_bits(), Ordering::Relaxed);
    head.late.store(late, Ordering::Relaxed);
    head.rendering.store(rendering as u32, Ordering::Relaxed);
}

// Every setting as it now is, and which of them moved at `at`.
fn move_to(head: &Head, at: u64, params: &[f64]) {
    let moved = head.moved.load(Ordering::Relaxed);
    let mut more = moved;
    for (row, (value, held)) in params.iter().zip(head.all()).enumerate() {
        if held.load(Ordering::Relaxed) != value.to_bits() {
            held.store(value.to_bits(), Ordering::Relaxed);
            let slot = &head.moves[more as usize % MOVES];
            slot.at.store(at, Ordering::Relaxed);
            slot.row.store(row as u64, Ordering::Relaxed);
            slot.to.store(value.to_bits(), Ordering::Relaxed);
            more += 1;
        }
    }
    if more != moved {
        head.moved.store(more, Ordering::Release);
    }
}

// The `n` frames from `from` on, each as what came in and what went
// out, and how long they took.
fn heard(
    room: &Room,
    from: u64,
    n: usize,
    rate: f32,
    took: Option<Duration>,
    frame: impl Fn(usize) -> [f32; 4],
) {
    let (head, ring) = (room.head(), room.heard());
    for i in 0..n {
        let slots = &ring[(from as usize).wrapping_add(i) % HELD];
        for (slot, x) in slots.iter().zip(frame(i)) {
            slot.store(x.to_bits(), Ordering::Relaxed);
        }
    }
    if let Some(took) = took {
        let took = took.as_nanos() as u64;
        head.busy_ns.fetch_add(took, Ordering::Relaxed);
        head.timed.fetch_add(n as u64, Ordering::Relaxed);
        let share = (took as f64 * rate as f64 / (n.max(1) as f64 * 1e9)) as f32;
        if share > f32::from_bits(head.worst.load(Ordering::Relaxed)) {
            head.worst.store(share.to_bits(), Ordering::Relaxed);
        }
    }
    head.tape.reaches(from + n as u64);
}

// ---- what either half of one looked at does for whoever asks

// What one can do for a trial.
struct Able {
    sender: bool,
    // Whether it takes any sound in.
    hears: bool,
    settings: usize,
    copier: Copier,
}

fn give_state(head: &Head, saves: impl FnOnce() -> Vec<u8>) {
    let asked = head.state_asked.load(Ordering::Acquire);
    if asked == head.state_given.load(Ordering::Relaxed) {
        return;
    }
    if !head.state.write(&saves()) {
        head.state.write(&[]);
    }
    head.state_given.store(asked, Ordering::Release);
}

// Starts whatever trial has been asked for since the last.
fn answer(
    room: &Arc<Room>,
    rate: f32,
    able: Able,
    parts: impl FnOnce() -> Parts,
    trying: &mut Trying,
) {
    if trying.thread.as_ref().is_some_and(|t| !t.is_finished()) {
        let stopped = room.head().stop.load(Ordering::Acquire) == trying.seen;
        trying.stop.store(stopped, Ordering::Release);
        return;
    }
    if let Some(thread) = trying.thread.take() {
        // One that fell over is told of, not waited for for ever.
        if thread.join().is_err() {
            finish(room.head(), trying.seen, false);
        }
    }
    let head = room.head();
    let asked = head.asked.load(Ordering::Acquire);
    if asked == trying.seen || asked == head.done.load(Ordering::Acquire) {
        return;
    }
    trying.seen = asked;
    let how = head.how.load(Ordering::Relaxed);
    if how == ALOUD {
        // The runner plays it. It must be there to be read first.
        if !able.sender || !room.ready() {
            finish(head, asked, false);
        }
        return;
    }
    let frames = (head.frames.load(Ordering::Relaxed) as usize).min(TRIAL);
    if !room.ready() || !able.hears || !(rate > 0.0 && rate.is_finite()) {
        finish(head, asked, false);
        return;
    }
    let trial = Trial {
        rate,
        block: head.block.load(Ordering::Relaxed) as usize,
        rendering: how == COPY_RENDERING,
        values: head
            .all_tried()
            .take(able.settings)
            .map(|v| f64::from_bits(v.load(Ordering::Relaxed)))
            .map(|v| if v.is_finite() { v } else { 0.0 })
            .collect(),
        parts: parts(),
        sound: std::array::from_fn(|ch| {
            room.sound()[..frames]
                .iter()
                .map(|frame| tame(f32::from_bits(frame[ch].load(Ordering::Relaxed))))
                .collect()
        }),
    };
    trying.stop = Arc::new(AtomicBool::new(false));
    let (room, stop, copier) = (room.clone(), trying.stop.clone(), able.copier);
    let thread = std::thread::Builder::new()
        .name("dap-trial".into())
        .spawn(move || {
            let head = room.head();
            let Some(tried) = copier(&trial, &stop) else {
                finish(head, asked, false);
                return;
            };
            let [l, r] = &tried.sound;
            for (frame, (l, r)) in room.sound().iter().zip(l.iter().zip(r)) {
                frame[0].store(l.to_bits(), Ordering::Relaxed);
                frame[1].store(r.to_bits(), Ordering::Relaxed);
            }
            head.trial_late.store(tried.late, Ordering::Relaxed);
            head.took_ns
                .store(tried.took.as_nanos() as u64, Ordering::Relaxed);
            finish(head, asked, true);
        });
    match thread {
        Ok(thread) => trying.thread = Some(thread),
        Err(_) => finish(head, asked, false),
    }
}

// ---- one that another speaks for

/// A setting of a guest, in the terms of whoever holds it.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct GuestSetting {
    /// What it goes by for good.
    pub key: String,
    pub title: String,
    pub group: String,
    pub lo: f64,
    pub hi: f64,
    pub default: f64,
    /// What each of its steps is called, for one that has few.
    pub choices: Vec<String>,
    /// What the plugin calls the values it has lately had, each from 0
    /// to 1. Only the plugin can say.
    pub words: Vec<(f64, String)>,
}

/// Who a guest is, as whoever holds it says.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct GuestIs {
    pub name: String,
    pub maker: String,
    pub version: String,
    /// What a host knows it by.
    pub known_by: String,
    pub track: String,
    /// The number whoever holds it keeps it under.
    pub kept_as: u64,
    /// How many channels it has, in and out.
    pub wide: [u32; 2],
    pub settings: Vec<GuestSetting>,
}

// How much of what it may say goes to its settings: any past that are
// counted and not told of.
const TOLD: usize = ABOUT - (16 << 10);

impl GuestIs {
    // How many of its settings are told of, and all of it in words.
    fn said(&self) -> (usize, String) {
        let mut lines = vec![
            line(&["plugin", &self.name]),
            line(&["maker", &self.maker]),
            line(&["version", &self.version]),
            line(&["clap_id", &self.known_by]),
            line(&["track", &self.track]),
            line(&["id", &self.kept_as.to_string()]),
            line(&["in", &self.wide[0].to_string()]),
            line(&["out", &self.wide[1].to_string()]),
            line(&["settings", &self.settings.len().to_string()]),
        ];
        let first = lines.len();
        let mut long = 0;
        for one in self.settings.iter().take(ROWS) {
            let said = one.said();
            long += said.len() + 1;
            if long > TOLD {
                break;
            }
            lines.push(said);
        }
        let told = lines.len() - first;
        lines.insert(first, line(&["own", &told.to_string()]));
        (told, lines.join("\n"))
    }
}

impl GuestSetting {
    fn said(&self) -> String {
        let mut parts: Vec<String> = vec![
            "setting".into(),
            self.key.clone(),
            self.title.clone(),
            self.group.clone(),
            self.default.to_string(),
            String::new(),
        ];
        match self.choices.is_empty() {
            false => {
                parts.push("list".into());
                parts.extend(self.choices.iter().cloned());
            }
            true => {
                parts.push("told".into());
                parts.extend([self.lo, self.hi].map(|x| x.to_string()));
                let words = self.words.iter();
                parts.extend(words.flat_map(|(at, said)| [at.to_string(), said.clone()]));
            }
        }
        line(&parts.iter().map(String::as_str).collect::<Vec<_>>())
    }
}

/// The half of being looked at that another maker's plugin does not
/// have, kept for it by whichever of ours holds it.
pub struct Guest {
    looks: Looks,
    uid: u64,
    copier: Copier,
    trying: Mutex<Trying>,
    // The song's own word on it, as the thread that tends it has it.
    rendering: AtomicBool,
}

impl Guest {
    /// One that has its copies made by `copier`.
    pub fn new(copier: Copier) -> Arc<Self> {
        Arc::new_cyclic(|me: &Weak<Self>| Self {
            looks: Looks::default(),
            uid: crate::link::fresh(me.as_ptr() as usize),
            copier,
            trying: Mutex::default(),
            rendering: AtomicBool::new(false),
        })
    }

    /// The number it is looked at by.
    pub fn uid(&self) -> u64 {
        self.uid
    }

    /// Someone wants to look.
    pub fn wanted(&self) {
        self.looks.wanted();
    }

    /// Whether anyone wants to. Until then there is no need to tend it.
    pub fn is_wanted(&self) -> bool {
        self.looks.is_wanted()
    }

    /// Has it use `room` and no other.
    pub fn open_in(&self, room: Arc<Room>) {
        self.looks.open_in(room);
    }

    /// Says whether it is rendered to a file or played.
    pub fn rendering(&self, on: bool) {
        self.rendering.store(on, Ordering::Relaxed);
    }

    pub fn is_rendering(&self) -> bool {
        self.rendering.load(Ordering::Relaxed)
    }

    /// Everything of it that is not for the audio thread, some thirty
    /// times a second while it is wanted: who it is, where its settings
    /// are from 0 to 1, and what it would save, asked for only when
    /// somebody has. Never waits for a trial.
    pub fn tend(&self, is: &GuestIs, values: &[f64], rate: f32, saves: impl FnOnce() -> Vec<u8>) {
        if !self.is_wanted() {
            return;
        }
        let Some(room) = self.looks.opened(self.uid) else {
            return;
        };
        let Ok(mut trying) = self.trying.lock() else {
            return;
        };
        let head = room.head();
        let (told, said) = is.said();
        let values = &values[..values.len().min(told)];
        // What it is called now is there before it moves there.
        head.rows.store(values.len() as u64, Ordering::Relaxed);
        self.looks.says(head, said, &mut trying);
        move_to(head, head.tape.head(), values);
        give_state(head, saves);
        let able = Able {
            sender: false,
            hears: is.wide[0] > 0,
            settings: told,
            copier: self.copier.clone(),
        };
        answer(room, rate, able, Parts::default, &mut trying);
    }

    // ---- on the audio thread

    /// When what it is about to do is to be timed: only while someone
    /// is looking, and `write` is wanted only then.
    pub fn clock(&self) -> Option<Instant> {
        self.looks.clock()
    }

    /// How someone who looks wants to hear only what it changes, if
    /// anyone does.
    pub fn differs(&self) -> Option<Wants> {
        self.looks.differs()
    }

    /// Writes a block: `ins` as late as `outs`, which is `late`, the
    /// song being at `at` where it plays.
    pub fn write(
        &self,
        rate: f32,
        at: Option<i64>,
        late: u32,
        took: Duration,
        [l, r]: [&[f32]; 2],
        [ol, or]: [&[f32]; 2],
    ) {
        let Some(room) = self.looks.room() else {
            return;
        };
        let n = [l, r, ol, or].iter().map(|ch| ch.len()).min();
        let head = room.head();
        stands(head, rate, late, self.rendering.load(Ordering::Relaxed));
        let from = head.tape.goes_on(at);
        heard(room, from, n.unwrap_or(0), rate, Some(took), |i| {
            [l[i], r[i], ol[i], or[i]]
        });
    }
}

// ---- what it says of itself: a line to a thing, its words between
// tabs, with what would break a line put another way

fn put(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for c in text.chars() {
        match c {
            '\\' => out.push_str("\\\\"),
            '\t' => out.push_str("\\t"),
            '\n' => out.push_str("\\n"),
            '\r' => {}
            c => out.push(c),
        }
    }
    out
}

fn taken(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut chars = text.chars();
    while let Some(c) = chars.next() {
        match c {
            '\\' => match chars.next() {
                Some('t') => out.push('\t'),
                Some('n') => out.push('\n'),
                Some(c) => out.push(c),
                None => {}
            },
            c => out.push(c),
        }
    }
    out
}

fn line(parts: &[&str]) -> String {
    parts
        .iter()
        .map(|part| put(part))
        .collect::<Vec<_>>()
        .join("\t")
}

pub(crate) fn row_line(what: &str, row: &Param) -> String {
    let mut parts = vec![
        what.to_string(),
        row.key.to_string(),
        row.title.to_string(),
        row.group.to_string(),
        row.default.to_string(),
        row.floor.to_string(),
    ];
    match row.kind {
        Kind::List(names) => {
            parts.push("list".into());
            parts.extend(names.iter().map(|name| name.to_string()));
        }
        Kind::Range {
            lo,
            hi,
            step,
            decimals,
            unit,
            skew,
        } => {
            parts.push("range".into());
            parts.extend([lo, hi, step, skew].map(|v| v.to_string()));
            parts.push(decimals.to_string());
            parts.push(unit.to_string());
        }
        Kind::Level => parts.push("level".into()),
        Kind::Fraction => parts.push("fraction".into()),
    }
    line(&parts.iter().map(String::as_str).collect::<Vec<_>>())
}

fn about(spec: &Spec, shared: &Shared, keep: Option<&Keep>, chain: Option<String>) -> String {
    let scope = shared.scope();
    let (id, name) = scope.sends.known();
    let info = spec.info;
    let mut lines = vec![
        line(&["plugin", info.name]),
        line(&["version", info.version]),
        line(&["clap_id", info.clap_id]),
        line(&["called", &name]),
        line(&["track", &scope.links.track()]),
        line(&["id", &id.to_string()]),
        line(&["in", &info.audio_in.to_string()]),
        line(&["out", &info.audio_out.to_string()]),
        line(&["own", &spec.own.to_string()]),
        line(&["settings", &spec.params.len().to_string()]),
    ];
    if spec.sender {
        lines.push("sender\t1".into());
    }
    lines.extend(spec.params.iter().map(|p| row_line("setting", p)));
    lines.extend(spec.meters.iter().map(|p| row_line("meter", p)));
    let kept = || Some(String::from_utf8_lossy(&keep?.get(CHAIN)?).into_owned());
    if let Some(chain) = chain.or_else(kept) {
        lines.push(line(&["chain", &chain]));
    }
    lines.join("\n")
}

/// A setting or a meter of another instance, as it told of it.
#[derive(Debug, Clone, PartialEq)]
pub struct Row {
    pub key: String,
    pub title: String,
    pub group: String,
    pub meter: bool,
    /// The names it chooses among: none for a number.
    pub choices: Vec<String>,
    pub unit: String,
    pub default: f64,
    /// What it says at the bottom of its range, if not the number.
    pub floor: String,
    as_a_number: Option<Param>,
    // What a guest's own plugin calls the values it has lately had.
    words: Vec<(f64, String)>,
}

impl Row {
    // One from a line of its own (`row_line`).
    pub(crate) fn told(line: &str) -> Option<Self> {
        Self::read(&line.split('\t').map(taken).collect::<Vec<_>>())
    }

    /// What it is, for a page to draw: nothing for one that chooses
    /// among names.
    pub fn number(&self) -> Option<Kind> {
        self.as_a_number.as_ref().map(|number| number.kind)
    }

    fn read(parts: &[String]) -> Option<Self> {
        let [what, key, title, group, default, floor, kind, rest @ ..] = parts else {
            return None;
        };
        let number = |k: usize| rest.get(k).and_then(|v| v.parse::<f64>().ok());
        let blank = crate::range(0, "", "", "", (0.0, 1.0, 0.0), "");
        let as_a_number = match kind.as_str() {
            "list" => None,
            "range" => Some(Param {
                kind: Kind::Range {
                    lo: number(0)?,
                    hi: number(1)?,
                    step: number(2)?,
                    skew: number(3)?,
                    decimals: (number(4)? as usize).min(9),
                    unit: "",
                },
                ..blank
            }),
            "told" => Some(Param {
                kind: Kind::Range {
                    lo: number(0)?,
                    hi: number(1)?,
                    step: 0.0,
                    skew: 1.0,
                    decimals: 2,
                    unit: "",
                },
                ..blank
            }),
            "level" => Some(Param {
                kind: Kind::Level,
                ..blank
            }),
            // One this was built too early to know is still a row, or
            // every value after it would be taken for another's.
            _ => Some(blank.fraction()),
        };
        Some(Self {
            key: key.clone(),
            title: title.clone(),
            group: group.clone(),
            meter: what == "meter",
            choices: match as_a_number {
                None => rest.to_vec(),
                Some(_) => Vec::new(),
            },
            unit: match kind.as_str() {
                "range" => rest.get(5).cloned().unwrap_or_default(),
                _ => String::new(),
            },
            default: default.parse().ok()?,
            floor: floor.clone(),
            as_a_number,
            words: match kind.as_str() {
                "told" => rest
                    .get(2..)
                    .unwrap_or_default()
                    .as_chunks::<2>()
                    .0
                    .iter()
                    .filter_map(|[at, words]| Some((at.parse().ok()?, words.clone())))
                    .collect(),
                _ => Vec::new(),
            },
        })
    }

    /// The value in its own terms: a choice's place, or a number.
    pub fn plain(&self, norm: f64) -> f64 {
        match &self.as_a_number {
            Some(number) => number.plain(norm),
            None => {
                let last = self.choices.len().saturating_sub(1).max(1) as f64;
                (norm.clamp(0.0, 1.0) * last).round()
            }
        }
    }

    /// And as its own editor would say it.
    pub fn text(&self, norm: f64) -> String {
        let mut words = self.words.iter();
        if let Some((_, said)) = words.find(|(at, _)| (at - norm).abs() < 1e-9) {
            return said.clone();
        }
        let Some(number) = &self.as_a_number else {
            let at = self.plain(norm) as usize;
            return self.choices.get(at).cloned().unwrap_or_default();
        };
        if let Kind::Range { lo, .. } = number.kind
            && !self.floor.is_empty()
            && number.plain(norm) <= lo
        {
            return self.floor.clone();
        }
        match self.unit.as_str() {
            "" => number.display(norm),
            unit => format!("{} {unit}", number.display(norm)),
        }
    }
}

/// Who an instance is, as it says itself.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct About {
    pub named: Named,
    /// Who made it, where that is not us.
    pub maker: String,
    pub version: String,
    pub clap_id: String,
    /// The number it is known by, which a project keeps.
    pub id: u64,
    pub inputs: u32,
    pub outputs: u32,
    /// Whether it is a sender and nothing else: what it hears and what
    /// it lets past are one sound.
    pub sender: bool,
    /// How many of the settings are its own and not the kit's.
    pub own: usize,
    /// How many settings it has in all: there is only room to tell of
    /// some of them where there are very many.
    pub in_all: usize,
    /// Its settings, and after them its meters.
    pub rows: Vec<Row>,
    /// What it says a chain is made of, if it does.
    pub chain: Option<String>,
}

impl About {
    fn read(text: &str) -> Self {
        let mut out = Self::default();
        for text in text.lines() {
            let parts: Vec<String> = text.split('\t').map(taken).collect();
            let first = parts.get(1).cloned().unwrap_or_default();
            let number = || first.parse().unwrap_or(0u64);
            match parts[0].as_str() {
                "plugin" => out.named.plugin = first,
                "maker" => out.maker = first,
                "version" => out.version = first,
                "clap_id" => out.clap_id = first,
                "called" => out.named.name = first,
                "track" => out.named.track = first,
                "id" => out.id = number(),
                "in" => out.inputs = number() as u32,
                "out" => out.outputs = number() as u32,
                "own" => out.own = number() as usize,
                "settings" => out.in_all = number() as usize,
                "sender" => out.sender = true,
                "chain" => out.chain = Some(first),
                "setting" | "meter" => out.rows.extend(Row::read(&parts)),
                _ => {}
            }
        }
        out
    }

    /// How many of its rows are settings.
    pub fn settings(&self) -> usize {
        self.rows.iter().filter(|row| !row.meter).count()
    }
}

// ---- the one looking

/// A setting moved while it was looked at.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Move {
    /// The frame it was made at, as `Look::head` counts.
    pub at: u64,
    pub row: usize,
    /// Where to, from 0 to 1.
    pub to: f64,
}

/// How long an instance takes over its sound, as shares of the time
/// there is for it: nought where nothing has run.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Cost {
    pub mean: f32,
    pub worst: f32,
}

/// What came of asking for a trial.
#[derive(Debug, Clone)]
pub enum Answer {
    Waiting,
    /// It could not be done, or was stopped.
    No,
    Yes(Tried),
}

/// One instance, from the outside. Every call is off the audio thread.
pub struct Look {
    room: Arc<Room>,
    // What it said of itself when that was last read.
    about: Mutex<(u64, Arc<About>)>,
    // Where the counting of its cost stood when last asked.
    timed: Mutex<(u64, u64)>,
}

impl Look {
    /// Looks at the instance `uid`. It has nothing to show until that
    /// one has been told to be looked at (`Links::have_look`).
    pub fn at(uid: u64) -> Option<Self> {
        Room::of(uid).map(Self::into)
    }

    pub fn into(room: Arc<Room>) -> Self {
        let look = Self {
            room,
            about: Mutex::default(),
            timed: Mutex::default(),
        };
        look.go_on();
        look
    }

    fn head(&self) -> &Head {
        self.room.head()
    }

    /// Says it is still being looked at. At least every second.
    pub fn go_on(&self) {
        self.head().wanted.store(now_ms(), Ordering::Release);
    }

    /// Whether the instance is there and has said so lately.
    pub fn here(&self) -> bool {
        now_ms().saturating_sub(self.head().here.load(Ordering::Acquire)) <= HERE_MS
    }

    /// Who it is, or was when it last said.
    pub fn about(&self) -> Arc<About> {
        let Ok(mut held) = self.about.lock() else {
            return Arc::default();
        };
        if held.0 != self.head().about.turn.load(Ordering::Acquire)
            && let Some((turn, bytes)) = self.head().about.read()
        {
            let about = About::read(&String::from_utf8_lossy(&bytes));
            *held = (turn, Arc::new(about));
        }
        held.1.clone()
    }

    /// What the host has asked of it, as it stood within the last half
    /// second: nothing for a plugin from before this was kept, or for
    /// one of another maker's.
    pub fn record(&self) -> Option<Record> {
        let (_, bytes) = self.room.book.as_ref()?.page().read()?;
        Record::read(&String::from_utf8_lossy(&bytes))
    }

    /// The sample rate it runs at, or 0 before any sound has run.
    pub fn rate(&self) -> f32 {
        f32::from_bits(self.head().rate.load(Ordering::Relaxed))
    }

    /// How late it says it is, in frames.
    pub fn late(&self) -> u32 {
        self.head().late.load(Ordering::Relaxed)
    }

    /// Whether the host was last rendering a file.
    pub fn rendering(&self) -> bool {
        self.head().rendering.load(Ordering::Relaxed) != 0
    }

    /// How many frames it has written.
    pub fn written(&self) -> u64 {
        self.head().tape.head()
    }

    /// Where the song stood at frame `count`, if it was playing.
    pub fn stood(&self, count: u64) -> Option<i64> {
        self.head().tape.stood(count)
    }

    /// The frame at which the song stood at `at`: `Board::when`.
    pub fn when(&self, at: i64) -> Option<u64> {
        self.head().tape.when(at)
    }

    /// The frames from `count` on, each as what came in left and right
    /// and what went out left and right. `false`, and nothing handed
    /// over, where some of them are not there yet or not any more.
    pub fn read(&self, count: u64, frames: usize, mut out: impl FnMut(usize, [f32; 4])) -> bool {
        let there = || {
            let head = self.written();
            count + frames as u64 <= head && count + HELD as u64 >= head
        };
        if !there() {
            return false;
        }
        let ring = self.room.heard();
        for i in 0..frames {
            let frame = &ring[(count as usize).wrapping_add(i) % HELD];
            let of = |k: usize| f32::from_bits(frame[k].load(Ordering::Relaxed));
            out(i, [of(0), of(1), of(2), of(3)]);
        }
        // Written over while it was read is not there any more.
        there()
    }

    /// Every setting and then every meter, from 0 to 1.
    pub fn values(&self) -> Vec<f64> {
        let head = self.head();
        let rows = (head.rows.load(Ordering::Relaxed) as usize).min(ROWS);
        head.all()
            .take(rows)
            .map(|v| f64::from_bits(v.load(Ordering::Relaxed)))
            .map(|v| if v.is_finite() { v } else { 0.0 })
            .collect()
    }

    /// How many moves there have been.
    pub fn moved(&self) -> u64 {
        self.head().moved.load(Ordering::Acquire)
    }

    /// The moves from the `from`th on, as many as are still kept.
    pub fn moves(&self, from: u64) -> Vec<Move> {
        let head = self.head();
        let until = self.moved();
        let first = from.max(until.saturating_sub(MOVES as u64));
        (first..until)
            .map(|k| &head.moves[k as usize % MOVES])
            .map(|slot| Move {
                at: slot.at.load(Ordering::Relaxed),
                row: slot.row.load(Ordering::Relaxed) as usize,
                to: f64::from_bits(slot.to.load(Ordering::Relaxed)),
            })
            .filter(|m| m.row < ROWS && m.to.is_finite())
            .collect()
    }

    /// What it has cost since this was last asked.
    pub fn cost(&self) -> Cost {
        let head = self.head();
        let now = (
            head.busy_ns.load(Ordering::Relaxed),
            head.timed.load(Ordering::Relaxed),
        );
        let worst = f32::from_bits(head.worst.swap(0, Ordering::Relaxed));
        let Ok(mut was) = self.timed.lock() else {
            return Cost::default();
        };
        let (busy, frames) = (now.0.saturating_sub(was.0), now.1.saturating_sub(was.1));
        *was = now;
        let rate = self.rate() as f64;
        match frames > 0 && rate > 0.0 {
            true => Cost {
                mean: (busy as f64 * 1e-9 * rate / frames as f64) as f32,
                worst,
            },
            false => Cost::default(),
        }
    }

    /// Asks for all it would save with a project, and gives back what
    /// to ask `state` with.
    pub fn ask_state(&self) -> u64 {
        self.head().state_asked.fetch_add(1, Ordering::AcqRel) + 1
    }

    /// That, once it has come: nothing in it if it could not be had.
    pub fn state(&self, asked: u64) -> Option<Vec<u8>> {
        let head = self.head();
        (head.state_given.load(Ordering::Acquire) >= asked)
            .then(|| head.state.read().map_or(Vec::new(), |(_, bytes)| bytes))
    }

    // One trial at a time, whoever asks: `None` while one is under way.
    fn ask(&self, how: u32, block: usize, values: &[f64], sound: [&[f32]; 2]) -> Option<u64> {
        let head = self.head();
        let frames = sound[0].len().min(sound[1].len());
        let last = head.asked.load(Ordering::Acquire);
        if last != head.done.load(Ordering::Acquire) || frames > TRIAL || !self.room.ready() {
            return None;
        }
        for (slot, (l, r)) in self.room.sound().iter().zip(sound[0].iter().zip(sound[1])) {
            slot[0].store(l.to_bits(), Ordering::Relaxed);
            slot[1].store(r.to_bits(), Ordering::Relaxed);
        }
        for (slot, value) in head.all_tried().zip(values) {
            slot.store(value.to_bits(), Ordering::Relaxed);
        }
        head.how.store(how, Ordering::Relaxed);
        head.frames.store(frames as u32, Ordering::Relaxed);
        head.block.store(block as u32, Ordering::Relaxed);
        head.played.store(0, Ordering::Relaxed);
        head.asked.store(last + 1, Ordering::Release);
        Some(last + 1)
    }

    /// Asks for `sound` to be put through a copy of it with `values`
    /// as its settings, `block` frames at a time. Gives back what to
    /// ask `tried` with, or `None` while another trial is under way.
    pub fn try_out(
        &self,
        block: usize,
        rendering: bool,
        values: &[f64],
        sound: [&[f32]; 2],
    ) -> Option<u64> {
        let how = if rendering { COPY_RENDERING } else { COPY };
        self.ask(how, block, values, sound)
    }

    /// Asks a sender to play `sound` out loud in place of its track.
    pub fn play_out(&self, sound: [&[f32]; 2]) -> Option<u64> {
        self.ask(ALOUD, 0, &[], sound)
    }

    /// Has it play only what it changes, what goes out less what came
    /// in, in place of its sound, or stop. Said again at least once a
    /// second for as long as it is wanted. One built before it could
    /// be had as loud plays it as it is.
    pub fn hear_change(&self, wants: Option<Wants>) {
        let as_loud = wants == Some(Wants::AsLoud);
        self.head().as_loud.store(as_loud as u64, Ordering::Relaxed);
        let since = if wants.is_some() { now_ms() } else { 0 };
        self.head().differs.store(since, Ordering::Relaxed);
    }

    /// How much of what is being played out loud has been, in frames.
    pub fn played(&self) -> usize {
        self.head().played.load(Ordering::Acquire) as usize
    }

    /// What came of a trial. The sound of one played out loud is what
    /// it was given: what the chain made of it is for whoever stands
    /// at its end to read.
    pub fn tried(&self, asked: u64) -> Answer {
        let head = self.head();
        if head.done.load(Ordering::Acquire) < asked {
            return Answer::Waiting;
        }
        if head.went.load(Ordering::Relaxed) == 0 {
            return Answer::No;
        }
        let frames = (head.frames.load(Ordering::Relaxed) as usize).min(TRIAL);
        let sound = &self.room.sound()[..frames];
        Answer::Yes(Tried {
            sound: std::array::from_fn(|ch| {
                sound
                    .iter()
                    .map(|frame| f32::from_bits(frame[ch].load(Ordering::Relaxed)))
                    .collect()
            }),
            late: head.trial_late.load(Ordering::Relaxed),
            took: Duration::from_nanos(head.took_ns.load(Ordering::Relaxed)),
        })
    }

    /// Gives up on a trial, whether or not it is done.
    pub fn stop(&self, asked: u64) {
        self.head().stop.store(asked, Ordering::Release);
    }

    /// Gives up on whatever trial is under way for good: for when the
    /// one asked has gone and nothing will come of it.
    pub fn forget(&self) {
        let head = self.head();
        finish(head, head.asked.load(Ordering::Acquire), false);
    }
}

impl Drop for Looks {
    fn drop(&mut self) {
        let Some(room) = self.room.get() else {
            return;
        };
        room.head().here.store(0, Ordering::Release);
        #[cfg(any(windows, unix))]
        if let Keeps::Machine(_) = &room.keeps {
            let uid = self.uid.load(Ordering::Relaxed);
            crate::board::machine::Map::forget(&called(uid));
        }
    }
}

fn finish(head: &Head, asked: u64, went: bool) {
    head.went.store(went as u32, Ordering::Relaxed);
    head.done.store(asked, Ordering::Release);
}

// Another program's sound: a number, and no louder than full scale.
fn tame(x: f32) -> f32 {
    match x.is_finite() {
        true => x.clamp(-1.0, 1.0),
        false => 0.0,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Block, Info, Role, meter, range, toggle};

    const RATE: f32 = 48_000.0;
    const N: usize = 256;

    // Half as loud and ten frames late, or upside down when it is told
    // it renders.
    struct Halves {
        wait: [std::collections::VecDeque<f32>; 2],
        sign: f32,
    }

    const LATE: usize = 10;

    impl<const SENDS: bool> Plugin for Kind2<SENDS> {
        const INFO: &'static Info = &Info {
            name: "Halves\tand tabs",
            vendor: "",
            url: "",
            description: "",
            version: "1.2.3",
            clap_id: "a.b",
            vst3_processor: [0; 4],
            vst3_controller: [1; 4],
            role: Role::Effect,
            audio_in: 2,
            audio_out: 2,
            midi_in: false,
            midi_out: false,
            size: (1, 1),
            min_size: (1, 1),
        };
        const PARAMS: &'static [Param] = &[
            range(0, "gain", "Gain", "Tone", (0.0, 1.0, 0.5), "dB").floor("Off"),
            toggle(1, "flip", "Flip", "Tone", false),
        ];
        const METERS: &'static [Param] = &[meter(2, "level", "Out")];
        const SENDER: bool = SENDS;

        fn new() -> Self {
            Self(Halves {
                wait: std::array::from_fn(|_| [0.0; LATE].into()),
                sign: 1.0,
            })
        }

        fn prepare(&mut self, _: f32, _: usize) {}

        fn rendering(&mut self, on: bool) {
            self.0.sign = if on { -1.0 } else { 1.0 };
        }

        fn latency(&self) -> u32 {
            LATE as u32
        }

        fn process(&mut self, block: &mut Block) {
            let gain = block.value(0) * self.0.sign;
            for (ch, wait) in self.0.wait.iter_mut().enumerate() {
                let (from, to) = block.io(ch);
                for (x, y) in from.iter().zip(to) {
                    wait.push_back(*x);
                    *y = wait.pop_front().unwrap_or(0.0) * gain;
                }
            }
            // Three quarters of the way up, or 6 dB over when told to
            // flip: who looks is told of a meter from 0 to 1.
            block.meter(0, if block.on(1) { 1.1 } else { 0.75 });
        }
    }

    struct Kind2<const SENDS: bool>(Halves);

    struct Set<const SENDS: bool> {
        shared: Arc<Shared>,
        runner: Runner<Kind2<SENDS>>,
        look: Look,
        trying: Trying,
        at: usize,
        // Held as an instance would hold it.
        _keep: Arc<Keep>,
    }

    impl<const SENDS: bool> Set<SENDS> {
        fn new() -> Self {
            let spec = Spec::of::<Kind2<SENDS>>();
            let shared = Arc::new(Shared::new(&spec));
            let keep = Arc::new(Keep::of::<Kind2<SENDS>>());
            let room = Arc::new(Room::own());
            let scope = shared.scope();
            scope.looks.open(spec, &keep);
            scope.looks.open_in(room.clone());
            let mut runner = Runner::new(RATE, N);
            runner.watch(scope);
            Self {
                shared,
                runner,
                look: Look::into(room),
                trying: Trying::default(),
                at: 0,
                _keep: keep,
            }
        }

        fn seen() -> Self {
            let mut set = Self::new();
            set.shared.scope().looks.wanted();
            set.tend();
            set
        }

        fn tend(&mut self) {
            let shared = self.shared.clone();
            shared.scope().looks.tend(&shared, &mut self.trying);
        }

        // One block of a ramp, with the song playing. What went out.
        fn block(&mut self) -> Vec<f32> {
            let at = self.at;
            let mut out = vec![0.0; N];
            self.shared.snapshot(&mut self.runner.params);
            let playing = Transport {
                playing: true,
                sample: Some(at as i64 + 1000),
                ..Transport::default()
            };
            self.runner.run(
                N,
                playing,
                |ch, s, into| {
                    for (i, x) in into.iter_mut().enumerate() {
                        *x = ramp(at + s + i) * if ch == 0 { 1.0 } else { -1.0 };
                    }
                },
                |ch, s, from| {
                    if ch == 0 {
                        out[s..s + from.len()].copy_from_slice(from);
                    }
                },
                |_| {},
            );
            self.at += N;
            out
        }

        fn answer(&mut self, asked: u64) -> Option<Tried> {
            let until = Instant::now() + Duration::from_secs(10);
            loop {
                self.tend();
                match self.look.tried(asked) {
                    Answer::Yes(tried) => return Some(tried),
                    Answer::No => return None,
                    Answer::Waiting => assert!(Instant::now() < until, "no answer"),
                }
                std::thread::sleep(Duration::from_millis(1));
            }
        }
    }

    fn ramp(i: usize) -> f32 {
        (i % 1000) as f32 / 1000.0
    }

    #[test]
    fn nothing_is_written_until_someone_looks_and_not_after_they_stop() {
        let mut set = Set::<false>::new();
        set.tend();
        set.block();
        assert!(!set.look.here());
        assert_eq!(set.look.written(), 0);

        set.shared.scope().looks.wanted();
        set.tend();
        set.block();
        assert!(set.look.here());
        assert_eq!(set.look.written(), N as u64);

        // Long ago, by its own account and by the looker's.
        let looks = &set.shared.scope().looks;
        looks.asked.store(1, Ordering::Release);
        set.look.head().wanted.store(1, Ordering::Release);
        set.tend();
        set.block();
        assert!(!set.look.here());
        assert_eq!(set.look.written(), N as u64);
    }

    #[test]
    fn what_the_host_asked_can_be_read_by_whoever_looks() {
        let mut set = Set::<false>::new();
        assert_eq!(set.look.record(), None, "until it is looked at");
        drop(set.shared.calls().asked(crate::Call::Setup, &[48_000.0]));
        set.shared.scope().looks.wanted();
        set.tend();
        let record = set.look.record().expect("a record");
        assert_eq!(
            record,
            Record::read(&Record::of(set.shared.calls()).write()).unwrap()
        );
        assert_eq!(record.calls.len(), 1);
    }

    #[test]
    fn a_record_as_long_as_one_can_be_fits() {
        let calls = crate::Calls::default();
        let other = Arc::<crate::Calls>::default();
        let long = [12_345_678.9, 1.0 / 3.0, 192_000.0];
        for _ in 0..1000 {
            drop(calls.asked(crate::Call::Processing, &long));
            drop(other.asked(crate::Call::LoadShown, &long));
        }
        calls.join(other);
        assert!(Record::of(&calls).write().len() < BOOK);
    }

    #[test]
    fn what_came_in_lies_beside_what_became_of_it() {
        let mut set = Set::<false>::seen();
        for _ in 0..4 {
            set.block();
        }
        let mut frames = Vec::new();
        assert!(set.look.read(N as u64, 2 * N, |_, f| frames.push(f)));
        for (i, [l, r, ol, or]) in frames.into_iter().enumerate() {
            let came = ramp(N + i - LATE);
            assert_eq!((l, r), (came, -came), "frame {i}");
            assert_eq!((ol, or), (came * 0.5, came * -0.5), "frame {i}");
        }
        assert_eq!(set.look.late(), LATE as u32);
        assert_eq!(set.look.rate(), RATE);
        // By the song too.
        assert_eq!(set.look.stood(300), Some(1300));
        assert_eq!(set.look.when(1300), Some(300));
        // What is not there yet, and what is there no more.
        assert!(!set.look.read(3 * N as u64, 2 * N, |_, _| {}));
        for _ in 0..HELD / N {
            set.block();
        }
        assert!(!set.look.read(N as u64, N, |_, _| {}));
    }

    #[test]
    fn a_setting_is_told_of_with_the_frame_it_moved_at() {
        let mut set = Set::<false>::seen();
        set.block();
        // Where each stood when it was first looked at.
        let first = set.look.moved();
        set.shared.set(0, 0.25);
        set.block();
        set.block();
        let moves = set.look.moves(first);
        assert_eq!(
            moves,
            [Move {
                at: N as u64,
                row: 0,
                to: 0.25
            }]
        );
        let about = set.look.about();
        let values = set.look.values();
        assert_eq!(values.len(), about.rows.len());
        assert_eq!(values[0], 0.25);
        assert_eq!(values[about.settings()], 0.75, "the meter");

        set.shared.set(1, 1.0);
        set.block();
        assert_eq!(set.look.values()[about.settings()], 1.0, "and one over");
    }

    #[test]
    fn it_says_who_it_is_and_what_each_setting_is_in_words() {
        let mut set = Set::<false>::new();
        set._keep.put(CHAIN, b"{\"a\":\t\"b\\n\"}\nsecond");
        set.shared.scope().links.set_track("Bass");
        set.shared.scope().sends.call("The low end");
        set.shared.scope().looks.wanted();
        set.tend();
        let about = set.look.about();
        assert_eq!(about.named.plugin, "Halves\tand tabs");
        assert_eq!(about.named.track, "Bass");
        assert_eq!(about.named.name, "The low end");
        assert_eq!((about.version.as_str(), about.own), ("1.2.3", 2));
        assert_ne!(about.id, 0, "it has a number a project can keep");
        assert_eq!(about.chain.as_deref(), Some("{\"a\":\t\"b\\n\"}\nsecond"));
        for (row, param) in about.rows.iter().zip(Spec::of::<Kind2<false>>().rows()) {
            assert_eq!(row.key, param.key);
            for norm in [0.0, 0.3, 0.5, 1.0] {
                assert_eq!(row.plain(norm), param.plain(norm), "{}", row.key);
                assert_eq!(row.text(norm), param.display(norm), "{}", row.key);
            }
        }
        assert_eq!(about.rows[0].text(0.0), "Off");
        // And again when that changes.
        set.shared.scope().links.set_track("Bass 2");
        set.tend();
        assert_eq!(set.look.about().named.track, "Bass 2");
    }

    #[test]
    fn a_row_of_a_kind_it_does_not_know_keeps_its_place() {
        let about = About::read(
            "settings\t2113\n\
             setting\tcutoff\tCutoff\tTone\t0.5\t\ttable\t0=Off\t1=On\n\
             setting\tmix\tMix\t\t1\t\tfraction",
        );
        assert_eq!(about.in_all, 2113);
        let keys: Vec<&str> = about.rows.iter().map(|row| row.key.as_str()).collect();
        assert_eq!(keys, ["cutoff", "mix"]);
        assert_eq!(about.rows[0].text(0.25), about.rows[1].text(0.25));
    }

    #[test]
    fn what_it_is_made_of_now_comes_before_what_a_project_kept_of_it() {
        let mut set = Set::<false>::seen();
        set._keep.put(CHAIN, b"kept");
        set.tend();
        assert_eq!(set.look.about().chain.as_deref(), Some("kept"));
        set.shared.scope().looks.made_of("now");
        set.tend();
        assert_eq!(set.look.about().chain.as_deref(), Some("now"));
    }

    #[test]
    fn a_trial_is_heard_by_a_copy_and_not_by_the_one_playing() {
        let mut set = Set::<false>::seen();
        set.block();
        let sound: Vec<f32> = (0..5000).map(ramp).collect();
        let mut values = set.look.values();
        values[0] = 0.75;
        for (rendering, sign) in [(false, 1.0), (true, -1.0)] {
            let asked = set
                .look
                .try_out(100, rendering, &values, [&sound, &sound])
                .expect("nothing else is under way");
            assert!(
                set.look
                    .try_out(100, false, &values, [&sound, &sound])
                    .is_none(),
                "one at a time"
            );
            let tried = set.answer(asked).expect("it can be done");
            assert_eq!(tried.late, LATE as u32);
            for (i, x) in tried.sound[1].iter().enumerate().skip(LATE) {
                assert_eq!(*x, ramp(i - LATE) * 0.75 * sign, "frame {i}");
            }
        }
        // The one playing is where it was.
        assert_eq!(set.block()[LATE + 1], ramp(N + 1) * 0.5);
    }

    #[test]
    fn a_side_that_makes_its_own_copies_is_asked_for_them() {
        struct Holds;
        impl crate::Side for Holds {
            fn copier(&self, hand: &crate::Hand) -> Option<Copier> {
                let main = hand.main();
                Some(Arc::new(move |trial, stop| {
                    // What it takes from the host's own thread.
                    let gain = main.fetch(stop, |_| 3.0f32)?;
                    Some(Tried {
                        sound: trial.sound.clone().map(|ch| {
                            let louder = |x: f32| x * gain * trial.values[0] as f32;
                            ch.into_iter().map(louder).collect()
                        }),
                        late: 7,
                        took: Duration::from_micros(1),
                    })
                }))
            }
        }
        let mut set = Set::<false>::new();
        let desk = crate::Desk::start(Box::new(Holds), &set.shared, &set._keep, 0);
        set.shared.scope().looks.wanted();
        set.tend();
        set.block();
        let mut values = set.look.values();
        values[0] = 0.5;
        let asked = set.look.try_out(64, false, &values, [&[0.5], &[0.25]]);
        let (asked, until) = (asked.unwrap(), Instant::now() + Duration::from_secs(10));
        let tried = loop {
            set.tend();
            desk.reach().errands();
            match set.look.tried(asked) {
                Answer::Yes(tried) => break tried,
                Answer::No => panic!("it can be done"),
                Answer::Waiting => assert!(Instant::now() < until, "no answer"),
            }
            std::thread::sleep(Duration::from_millis(1));
        };
        assert_eq!(tried.sound, [vec![0.75], vec![0.375]]);
        assert_eq!(tried.late, 7);
    }

    #[test]
    fn a_sound_that_is_no_number_or_too_loud_is_made_one_that_is_not() {
        let mut set = Set::<false>::seen();
        set.block();
        let sound = [f32::NAN, f32::INFINITY, 9.0, -9.0, 0.5];
        let mut values = set.look.values();
        values[0] = 1.0;
        let asked = set.look.try_out(64, false, &values, [&sound, &sound]);
        let long = set.answer(asked.unwrap()).unwrap();
        assert!(long.sound[0].iter().all(|x| x.is_finite()));
        assert_eq!(
            [0.0, 0.0, 9.0, -9.0, 0.5].map(tame),
            [0.0, 0.0, 1.0, -1.0, 0.5]
        );
        assert_eq!(tame(f32::NAN), 0.0);
    }

    #[test]
    fn only_a_sender_plays_a_trial_out_loud_and_the_track_comes_back_after() {
        let mut other = Set::<false>::seen();
        other.block();
        let test = vec![0.125; 3 * N];
        let asked = other.look.play_out([&test, &test]).unwrap();
        assert!(other.answer(asked).is_none(), "it is no sender");

        let mut set = Set::<true>::seen();
        set.block();
        let asked = set.look.play_out([&test, &test]).unwrap();
        set.tend();
        let fade = (FADE_SECONDS * RATE) as usize;
        let playing: Vec<f32> = (0..3).flat_map(|_| set.block()).collect();
        for (i, x) in playing.iter().enumerate().skip(fade + 1) {
            assert!((x - 0.125).abs() < 1e-6, "frame {i}: {x}");
        }
        assert_eq!(set.look.played(), 3 * N);
        set.block();
        set.block();
        assert!(set.answer(asked).is_some());
        let at = set.at;
        assert_eq!(set.block()[20], ramp(at + 20 - LATE) * 0.5);
    }

    #[test]
    fn one_played_out_loud_ends_when_it_is_told_to_or_nobody_looks() {
        let test = vec![0.125; 60 * N];
        let mut set = Set::<true>::seen();
        set.block();
        let asked = set.look.play_out([&test, &test]).unwrap();
        set.block();
        set.look.stop(asked);
        set.block();
        set.block();
        let at = set.at;
        assert_eq!(set.block()[20], ramp(at + 20 - LATE) * 0.5);
        assert!(set.answer(asked).is_none(), "it was not played through");

        set.look.play_out([&test, &test]).unwrap();
        set.block();
        set.shared.scope().looks.on.store(false, Ordering::Release);
        let at = set.at;
        assert_eq!(set.block()[20], ramp(at + 20 - LATE) * 0.5);
    }

    #[test]
    fn it_gives_what_it_would_save_and_a_copy_can_be_made_of_that() {
        let mut set = Set::<false>::seen();
        set._keep.put("own", b"kept");
        set.shared.set(0, 0.125);
        let asked = set.look.ask_state();
        assert_eq!(set.look.state(asked), None, "not yet");
        set.tend();
        let bytes = set.look.state(asked).expect("given");
        let spec = Spec::of::<Kind2<false>>();
        let loaded = state::load(&spec, |_| None, &bytes).expect("a state");
        assert_eq!(loaded.values[0], 0.125);
        assert_eq!(loaded.parts.get("own"), Some(&b"kept"[..]));
    }

    #[test]
    fn what_it_costs_is_a_share_of_the_time_there_is() {
        let mut set = Set::<false>::seen();
        assert_eq!(set.look.cost(), Cost::default(), "nothing has run");
        for _ in 0..50 {
            set.block();
        }
        let cost = set.look.cost();
        assert!(cost.mean > 0.0 && cost.mean < 0.5, "{cost:?}");
        assert!(cost.worst >= cost.mean, "{cost:?}");
        assert_eq!(set.look.cost(), Cost::default(), "nothing since");
    }

    #[test]
    fn only_what_it_changes_is_heard_by_whoever_looks_as_it_is_or_as_loud() {
        let mut set = Set::<false>::seen();
        // Half as loud, and nothing else.
        for (wants, much) in [
            (Some(Wants::AsItIs), -0.5),
            (Some(Wants::AsLoud), 0.0),
            (None, 0.5),
        ] {
            set.look.hear_change(wants);
            (0..200).for_each(|_| drop(set.block()));
            let at = set.at;
            for (i, x) in set.block().iter().enumerate() {
                let want = ramp(at + i - LATE) * much;
                assert!(
                    (x - want).abs() < 1e-4,
                    "{wants:?} at {i}: {x} and not {want}"
                );
            }
        }
    }

    // A guest with two settings, seen, and what it says it is.
    fn guest(copier: Copier) -> (Arc<Guest>, Look, GuestIs) {
        let guest = Guest::new(copier);
        let room = Arc::new(Room::own());
        guest.open_in(room.clone());
        let is = GuestIs {
            name: "Old Faithful".into(),
            maker: "Somebody\tElse".into(),
            version: "3".into(),
            known_by: "com.somebody.faithful".into(),
            track: "Bass, 2".into(),
            kept_as: 7,
            wide: [2, 2],
            settings: vec![
                GuestSetting {
                    key: "12".into(),
                    title: "Drive".into(),
                    group: "Sound".into(),
                    lo: -10.0,
                    hi: 10.0,
                    default: 0.0,
                    words: vec![(0.5, "none".into()), (0.75, "5 of them".into())],
                    ..GuestSetting::default()
                },
                GuestSetting {
                    key: "9".into(),
                    title: "Shape".into(),
                    hi: 2.0,
                    choices: ["Soft", "Hard", "Flat"].map(String::from).to_vec(),
                    ..GuestSetting::default()
                },
            ],
        };
        (guest, Look::into(room), is)
    }

    fn no_copy() -> Copier {
        Arc::new(|_, _| None)
    }

    #[test]
    fn a_guest_is_looked_at_as_one_of_ours_is_and_only_when_someone_wants_to() {
        let (guest, look, is) = guest(no_copy());
        let write = |at: i64, x: f32| {
            let (dry, wet) = ([x; N], [x * 0.5; N]);
            let took = Duration::from_micros(200);
            guest.write(RATE, Some(at), 32, took, [&dry, &dry], [&wet, &wet]);
        };
        guest.tend(&is, &[0.5, 0.0], RATE, Vec::new);
        write(0, 1.0);
        assert!(!look.here() && guest.clock().is_none());
        assert_eq!(look.written(), 0);

        guest.wanted();
        guest.tend(&is, &[0.5, 0.0], RATE, Vec::new);
        assert!(look.here() && guest.clock().is_some());
        write(1000, 1.0);
        write(1000 + N as i64, 0.5);
        let mut frames = Vec::new();
        assert!(look.read(0, 2 * N, |_, f| frames.push(f)));
        assert_eq!(frames[0], [1.0, 1.0, 0.5, 0.5]);
        assert_eq!(frames[N], [0.5, 0.5, 0.25, 0.25]);
        assert_eq!((look.rate(), look.late()), (RATE, 32));
        assert_eq!(look.when(1000 + N as i64), Some(N as u64));
        let cost = look.cost();
        let share = 200e-6 * RATE / N as f32;
        assert!((cost.mean - share).abs() < 1e-3, "{cost:?} and not {share}");

        let about = look.about();
        assert_eq!(about.named.plugin, "Old Faithful");
        assert_eq!(about.maker, "Somebody\tElse");
        assert_eq!((about.id, about.inputs), (7, 2));
        assert_eq!((about.settings(), about.own, about.in_all), (2, 2, 2));
        let [drive, shape] = &about.rows[..] else {
            panic!("two of them");
        };
        assert_eq!(drive.plain(0.75), 5.0);
        assert_eq!(drive.text(0.75), "5 of them", "in its own words");
        assert_eq!(drive.text(0.6), "2.00", "where it was never asked");
        assert_eq!(shape.text(0.5), "Hard");

        // A move is told of once, at the frame it is found at.
        let first = look.moved();
        guest.tend(&is, &[0.75, 0.0], RATE, Vec::new);
        let to = Move {
            at: 2 * N as u64,
            row: 0,
            to: 0.75,
        };
        assert_eq!(look.moves(first), [to]);
        assert_eq!(look.values(), [0.75, 0.0]);

        // And what it would save, asked for only when somebody has.
        let asked = look.ask_state();
        guest.tend(&is, &[0.75, 0.0], RATE, || b"kept".to_vec());
        assert_eq!(look.state(asked), Some(b"kept".to_vec()));
        guest.tend(&is, &[0.75, 0.0], RATE, || panic!("nobody asked"));
    }

    #[test]
    fn a_guest_is_tried_out_by_whoever_holds_it() {
        let gain = |trial: &Trial, _: &AtomicBool| {
            let much = trial.values[0] as f32;
            Some(Tried {
                sound: trial
                    .sound
                    .clone()
                    .map(|ch| ch.iter().map(|x| x * much).collect()),
                late: 5,
                took: Duration::from_micros(3),
            })
        };
        let (guest, look, is) = guest(Arc::new(gain));
        guest.wanted();
        guest.tend(&is, &[0.5, 0.0], RATE, Vec::new);
        let asked = look.try_out(64, false, &[0.25, 0.0], [&[0.5], &[1.0]]);
        let (asked, until) = (asked.unwrap(), Instant::now() + Duration::from_secs(10));
        let tried = loop {
            guest.tend(&is, &[0.5, 0.0], RATE, Vec::new);
            match look.tried(asked) {
                Answer::Yes(tried) => break tried,
                Answer::No => panic!("it can be done"),
                Answer::Waiting => assert!(Instant::now() < until, "no answer"),
            }
            std::thread::sleep(Duration::from_millis(1));
        };
        assert_eq!(tried.sound, [vec![0.125], vec![0.25]]);
        assert_eq!(tried.late, 5);
    }

    #[test]
    fn a_guest_can_have_more_settings_than_there_was_room_for_at_first() {
        let (guest, look, mut is) = guest(no_copy());
        is.settings = vec![is.settings[1].clone(); ROWS + 40];
        guest.wanted();
        let mut values = vec![0.5; ROWS + 40];
        guest.tend(&is, &values, RATE, Vec::new);
        let first = look.moved();
        for row in [3, FIRST_ROWS, FIRST_ROWS + LATER_ROWS, ROWS - 1] {
            values[row] = 0.25;
        }
        guest.tend(&is, &values, RATE, Vec::new);
        let about = look.about();
        assert_eq!((about.settings(), about.in_all), (ROWS, ROWS + 40));
        assert_eq!(look.values(), values[..ROWS]);
        let moved: Vec<usize> = look.moves(first).iter().map(|m| m.row).collect();
        assert_eq!(moved, [3, FIRST_ROWS, FIRST_ROWS + LATER_ROWS, ROWS - 1]);
    }

    #[test]
    fn a_guest_with_more_settings_than_can_be_told_says_how_many_it_has() {
        let (guest, look, mut is) = guest(no_copy());
        let long = GuestSetting {
            choices: vec!["A choice with a long name".into(); 40],
            ..is.settings[1].clone()
        };
        is.settings = vec![long; 700];
        guest.wanted();
        guest.tend(&is, &[0.5; 700], RATE, Vec::new);
        let about = look.about();
        assert_eq!(about.in_all, 700);
        assert!(
            (100..700).contains(&about.settings()),
            "{}",
            about.settings()
        );
        assert_eq!(look.values().len(), about.settings());
    }

    #[test]
    fn one_that_holds_guests_passes_on_who_is_asked_for() {
        let set = Set::<false>::new();
        let looks = &set.shared.scope().looks;
        let (one, other) = (Guest::new(no_copy()), Guest::new(no_copy()));
        assert_ne!(one.uid(), other.uid());
        looks.host_to(&[one.clone(), other.clone()]);
        looks.asked_for(other.uid(), 3);
        assert!(other.is_wanted() && !one.is_wanted() && !looks.is_wanted());
        looks.asked_for(3, 3);
        assert!(looks.is_wanted());
        // One that has gone is asked for in vain.
        let gone = one.uid();
        drop(one);
        looks.asked_for(gone, 3);
    }

    #[test]
    fn two_that_open_a_room_by_its_number_reach_one_another() {
        // A number of this test's own, so no host that is open hears.
        let uid = crate::link::fresh(std::process::id() as usize);
        let (one, other) = (Room::of(uid).unwrap(), Room::of(uid).unwrap());
        assert!(one.ready());
        one.head().about.write(b"plugin\tHere");
        one.sound()[TRIAL - 1][1].store(7, Ordering::Release);
        let look = Look::into(other);
        assert_eq!(look.about().named.plugin, "Here");
        assert!(look.room.ready());
        assert_eq!(look.room.sound()[TRIAL - 1][1].load(Ordering::Acquire), 7);
        #[cfg(any(windows, unix))]
        crate::board::machine::Map::forget(&called(uid));
    }
}
