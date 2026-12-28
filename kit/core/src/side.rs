//! A plugin's own side off the audio thread.
//!
//! A daily plugin is its settings, its `process` and a page. A larger
//! one has things that happen in none of those: a session that learns
//! a voice, a worker making a plan from what the audio heard, an edit
//! made on the page that is not a setting. Each needs a place to live
//! that is not the audio thread's and outlives the editor, and a road
//! to it from the page and from `process`.
//!
//! That place is a `Side`: one for an instance, made by
//! `Plugin::side`, kept beside the settings and the parts (`Keep`).
//!
//! - The page's own words are offered to it (`Side::hear`).
//! - What `process` sends back (`Block::send_back`) reaches it
//!   (`Side::heard`): a fixed ring written without a lock, dropped
//!   from when full, and counted.
//! - It is ticked about thirty times a second.
//! - It is told when a project has been opened (`Side::opened`) and
//!   when one is about to be saved (`Side::saving`), both before the
//!   host's own call returns.
//!
//! In each it is handed a `Hand`: the parts, which it may put (and so
//! have saved, and built for the audio thread), the settings as they
//! stand, and something to say to the page.
//!
//! Some things may only be done on the host's own thread: holding
//! another plugin is one. A side has work done there with
//! `Hand::on_main`, and what belongs to that thread is kept in a
//! `Home`.
//!
//! One thread serves an instance's side, and is waited for when the
//! instance goes. A side's calls are made one at a time, and the page
//! waits while one runs, so long work is the side's to do elsewhere.

use crate::look::{Copier, Guest};
use crate::{Keep, Parts, Peer, Plugin, Shared};
use std::cell::UnsafeCell;
use std::collections::VecDeque;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU64, AtomicUsize, Ordering};
use std::sync::mpsc::{RecvTimeoutError, channel};
use std::sync::{Arc, Mutex, MutexGuard, Weak};
use std::thread::{JoinHandle, ThreadId};
use std::time::{Duration, Instant};

/// A plugin's own side. Every call is off the audio thread, and only
/// one runs at a time.
pub trait Side: Send + 'static {
    /// A message of the plugin's own from its page, as the JSON the
    /// page gave. Called on the host's own thread, which draws every
    /// window it has: answer quickly.
    fn hear(&mut self, _message: &str, _hand: &Hand) {}

    /// Where a file is that a person has just given the page, let go of
    /// on it or picked in its dialog. A page is told a file's name and
    /// never where it is, so this comes from the window, ahead of
    /// anything the page says of the file. It is not called for one
    /// with no place of its own, or on a system whose webview does not
    /// say. Called on the host's own thread.
    fn came(&mut self, _file: &Path, _hand: &Hand) {}

    /// Something `process` sent back with `Block::send_back`, whole,
    /// in the order sent.
    fn heard(&mut self, _bytes: &[u8], _hand: &Hand) {}

    /// A project has been opened, or a host has given back a state for
    /// any other reason: the settings and the parts are now what it
    /// held. Called before the host's own call returns, so what a side
    /// makes of its parts is in place before the next block is asked
    /// for, as it must be for a host that opens a project and renders
    /// it. A part the state does not have is one it did not keep.
    fn opened(&mut self, _hand: &Hand) {}

    /// A preset is loaded that carries parts of this plugin's
    /// (`Plugin::CARRIES`). Nothing has been put yet: the side takes
    /// them in as an edit made while it plays, and says to its page
    /// what came of it, so that the page can undo it with the settings
    /// (`presets.given` in `kit.js`). Called on the host's own thread.
    fn given(&mut self, _parts: &Parts, _hand: &Hand) {}

    /// The host is about to be given what to save: the last chance to
    /// put what this side holds and has not put. Everything `process`
    /// had sent back by then has been heard. Called on the host's own
    /// thread, by some hosts at every change while they play: put only
    /// what is not already there, and be quick.
    fn saving(&mut self, _hand: &Hand) {}

    /// About thirty times a second for as long as the instance lives,
    /// editor or no editor.
    fn tick(&mut self, _hand: &Hand) {}

    /// What came of something it asked of the window (`Hand::ask`):
    /// done, or why not in words a person can read. A drag let go
    /// where nothing takes it is done. Not called for one no window
    /// was open to do.
    fn answered(&mut self, _ask: &Ask, _went: Result<(), String>, _hand: &Hand) {}

    /// What this side holds in common with the audio half, if
    /// anything: asked for once, when the instance is made, and
    /// handed to the plugin each time one is made for it
    /// (`Plugin::join`). It is for what is too big or too often
    /// changed to send: a recording the audio thread writes and the
    /// side reads. The audio thread's use of it is the plugin's to
    /// keep honest: `process` never waits on it.
    fn common(&self) -> Option<Common> {
        None
    }

    /// How a copy of this instance is made for a trial
    /// (`look::Trial`), for a side that holds more than the settings
    /// and the parts say. Without one a copy is the plugin with no
    /// side, which for one that holds other plugins is one that does
    /// nothing. Asked for once, when the instance is made. What it
    /// gives is called on a thread of its own, and what it needs of
    /// the host's it gets by way of `hand.main()`.
    fn copier(&self, _hand: &Hand) -> Option<Copier> {
        None
    }
}

/// What the two halves of an instance hold in common, as whatever the
/// plugin made it: each half takes it back as its own type.
pub type Common = Arc<dyn std::any::Any + Send + Sync>;

/// Something only the editor's window can do, for a side to ask of it
/// (`Hand::ask`). A file is named here and never by the page: a page
/// says it wants the take dragged, and the side knows which file that
/// is.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Ask {
    /// The page is done with the keyboard: the host has it back, so
    /// that its own keys work.
    Keyboard,
    /// This file dragged out of the editor, into the host or anywhere
    /// that takes one, by the hand already holding the button down.
    Drag(PathBuf),
    /// This file picked out in its folder, for whoever would sooner
    /// not drag.
    Show(PathBuf),
    /// This file given to the page to read, as one let go of on it is
    /// (`onGiven` in `kit.js`). Done is that it is on its way.
    Give(PathBuf),
}

// How long an ask waits for a window to do it: long enough for one
// that is open and busy, and not so long that an editor opened later
// does something nobody is asking for any more.
const ASKED_FOR: Duration = Duration::from_millis(500);

// ---- Back from the audio thread

/// What `process` sends back: whole messages in a ring of bytes, one
/// writer and one reader, neither ever waiting for the other.
pub struct Back {
    ring: Box<[UnsafeCell<u8>]>,
    // How many bytes have ever been written, and read: only their
    // difference and their place in the ring matter.
    written: AtomicUsize,
    read: AtomicUsize,
    dropped: AtomicU64,
}

// Safety: the writer touches only the bytes from `written` on, the
// reader only those before it, and each moves its own count after it
// is done with them.
unsafe impl Sync for Back {}

// Each message is its length, then its bytes.
const LENGTH: usize = 4;

impl Back {
    /// A ring with room for `bytes` of messages and their lengths.
    pub fn new(bytes: usize) -> Self {
        Self {
            ring: (0..bytes).map(|_| UnsafeCell::new(0)).collect(),
            written: AtomicUsize::new(0),
            read: AtomicUsize::new(0),
            dropped: AtomicU64::new(0),
        }
    }

    fn put(&self, at: usize, byte: u8) {
        // Safety: see `Sync` above.
        unsafe { *self.ring[at % self.ring.len()].get() = byte };
    }

    fn get(&self, at: usize) -> u8 {
        // Safety: see `Sync` above.
        unsafe { *self.ring[at % self.ring.len()].get() }
    }

    /// From the audio thread: sends `message` whole, or not at all
    /// when there is no room, which is counted. No lock, no
    /// allocation.
    pub fn send(&self, message: &[u8]) -> bool {
        let written = self.written.load(Ordering::Relaxed);
        let waiting = written.wrapping_sub(self.read.load(Ordering::Acquire));
        let needed = LENGTH + message.len();
        if needed > self.ring.len().saturating_sub(waiting) {
            self.dropped.fetch_add(1, Ordering::Relaxed);
            return false;
        }
        let length = (message.len() as u32).to_le_bytes();
        for (i, &byte) in length.iter().chain(message).enumerate() {
            self.put(written.wrapping_add(i), byte);
        }
        self.written
            .store(written.wrapping_add(needed), Ordering::Release);
        true
    }

    /// Off the audio thread: the next message into `into`, in place of
    /// what was there. `false` when there is none.
    pub fn take(&self, into: &mut Vec<u8>) -> bool {
        let read = self.read.load(Ordering::Relaxed);
        if read == self.written.load(Ordering::Acquire) {
            return false;
        }
        let byte = |i: usize| self.get(read.wrapping_add(i));
        let length = u32::from_le_bytes([byte(0), byte(1), byte(2), byte(3)]) as usize;
        into.clear();
        into.extend((0..length).map(|i| byte(LENGTH + i)));
        self.read
            .store(read.wrapping_add(LENGTH + length), Ordering::Release);
        true
    }

    // How many bytes have ever been written and read: the same when
    // nothing waits.
    fn sent(&self) -> usize {
        self.written.load(Ordering::Acquire)
    }

    fn heard(&self) -> usize {
        self.read.load(Ordering::Acquire)
    }

    /// How many messages there was no room for.
    pub fn dropped(&self) -> u64 {
        self.dropped.load(Ordering::Relaxed)
    }
}

// ---- The side, and what it is handed

// How much a side may have waiting to say to a page that is not open:
// past this the oldest goes.
const SAID: usize = 256;

// Something to be done on the host's own thread.
type Errand = Box<dyn FnOnce(&Hand) + Send>;
type Knock = Box<dyn Fn() + Send + Sync>;

#[derive(Default)]
struct Errands {
    waiting: VecDeque<Errand>,
    // While one is being done. It may run the host's message loop,
    // and so come back here from under itself.
    busy: bool,
}

struct Inner {
    me: Weak<Inner>,
    side: Mutex<Box<dyn Side>>,
    // The thread the instance was made on, which is the host's own;
    // what waits to be done there; and what wakes it, which each
    // format has its own way to.
    home: ThreadId,
    errands: Mutex<Errands>,
    knock: Mutex<Option<Knock>>,
    ending: AtomicBool,
    said: Mutex<VecDeque<String>>,
    // What the side has a meter say in place of its number, by the
    // meter's key, and a count that moves whenever that changes.
    words: Mutex<Vec<(String, String)>>,
    worded: AtomicU64,
    // What it has asked of the window, and when.
    asked: Mutex<VecDeque<(Instant, Ask)>>,
    keep: Arc<Keep>,
    // Not counted: the settings hold the scope, and the scope holds
    // the way here.
    shared: Weak<Shared>,
    back: Option<Arc<Back>>,
}

fn held<T: ?Sized>(lock: &Mutex<T>) -> MutexGuard<'_, T> {
    // A side that panicked is still the instance's side: the next
    // call is made all the same.
    lock.lock().unwrap_or_else(|poisoned| poisoned.into_inner())
}

/// What a side may do, handed to each of its calls.
pub struct Hand<'a>(&'a Inner);

impl Hand<'_> {
    /// The parts kept with the project. Putting one saves it with the
    /// project and hands the audio thread what the plugin builds of
    /// them now.
    pub fn keep(&self) -> &Keep {
        &self.0.keep
    }

    /// Every setting as it stands, each from 0 to 1 in the order of
    /// `Plugin::PARAMS`.
    pub fn settings(&self) -> Vec<f64> {
        self.0.shared.upgrade().map_or(Vec::new(), |s| s.values())
    }

    /// Moves setting `index` to `norm`, from 0 to 1, as a person's
    /// hand would: the audio thread has it from its next block, and
    /// the host is told there as it is told of a controller's move,
    /// so it is automated and undone like any other. `false` for an
    /// index that is no setting's. A host that is not running audio
    /// hears when it next does.
    pub fn set(&self, index: usize, norm: f64) -> bool {
        let Some(shared) = self.0.shared.upgrade() else {
            return false;
        };
        if shared.value(index).is_none() || !norm.is_finite() {
            return false;
        }
        shared.set(index, norm);
        shared.edit(index, crate::BEGIN | crate::SET | crate::END);
        true
    }

    /// Has the meter with `key` say `words` where the page shows its
    /// number: a note's name, a key, a word for what it is doing. An
    /// empty `words` gives it back its number. It holds until said
    /// otherwise, and a page that opens later is told.
    pub fn name(&self, key: &str, words: &str) {
        let mut all = held(&self.0.words);
        let was = all.iter().position(|(has, _)| has == key);
        match (was, words.is_empty()) {
            (Some(at), true) => drop(all.remove(at)),
            (Some(at), false) if all[at].1 == words => return,
            (Some(at), false) => all[at].1 = words.to_string(),
            (None, true) => return,
            (None, false) => all.push((key.to_string(), words.to_string())),
        }
        self.0.worded.fetch_add(1, Ordering::Release);
    }

    /// Says `json`, one JSON value, to the plugin's page. It waits
    /// for an editor to be open, the newest few hundred of them.
    pub fn say(&self, json: &str) {
        let mut said = held(&self.0.said);
        if said.len() == SAID {
            said.pop_front();
        }
        said.push_back(json.to_string());
    }

    /// Asks the editor's window for something only it can do. It is
    /// done at the window's next tick, and the side is told what came
    /// of it (`Side::answered`). With no editor open nothing is done
    /// and nothing is told.
    pub fn ask(&self, ask: Ask) {
        let mut asked = held(&self.0.asked);
        let now = Instant::now();
        // What no window came for goes, so nothing gathers here.
        asked.retain(|(at, _)| now.duration_since(*at) < ASKED_FOR);
        asked.push_back((now, ask));
    }

    /// Has `errand` done on the host's own thread, as soon as that is
    /// free. Errands are done one at a time, in the order they were
    /// given, with nothing held: the side can be called meanwhile, so
    /// one may take as long as it must. Those that wait when the
    /// instance goes are not done.
    pub fn on_main(&self, errand: impl FnOnce(&Hand) + Send + 'static) {
        self.0.send(Box::new(errand));
    }

    /// The way to the host's own thread, for a thread of the side's.
    pub fn main(&self) -> Main {
        Main(self.0.me.clone())
    }

    /// Says how late what this side has made is, in samples, for a
    /// plugin that is as late as that and not only as its settings
    /// say. Where it is later than the plugin was prepared with, the
    /// host is asked to start the plugin again, as it is for a setting
    /// that changes it (`Plugin::latency_key`), and the plugin is told
    /// on the way (`Plugin::later`). Less late, it is only told when
    /// the host next starts it. Until then it must stay as late as it
    /// was.
    pub fn later(&self, frames: u32) {
        if let Some(shared) = self.0.shared.upgrade() {
            shared.scope().later(frames);
        }
    }

    /// Says what this instance is made of to whoever looks at it, for
    /// one that holds others: as `look::CHAIN` in a project has it,
    /// with the number each goes by now.
    pub fn made_of(&self, chain: &str) {
        if let Some(shared) = self.0.shared.upgrade() {
            shared.scope().looks.made_of(chain);
        }
    }

    /// Lets each of `all` be asked for by way of this instance, in
    /// place of any before: other makers' plugins that it holds.
    pub fn host_to(&self, all: &[Arc<Guest>]) {
        if let Some(shared) = self.0.shared.upgrade() {
            shared.scope().looks.host_to(all);
        }
    }

    /// The other instances of ours that are open, and the way to look
    /// at one: a side may give it to a thread of its own.
    pub fn others(&self) -> Others {
        Others(self.0.shared.clone())
    }

    /// How many messages `process` sent back that there was no room
    /// for, since the instance was made.
    pub fn dropped(&self) -> u64 {
        self.0.back.as_ref().map_or(0, |back| back.dropped())
    }
}

/// The way to the host's own thread, from any other.
#[derive(Clone)]
pub struct Main(Weak<Inner>);

impl Main {
    /// As `Hand::on_main`. `false` where the instance has gone.
    pub fn run(&self, errand: impl FnOnce(&Hand) + Send + 'static) -> bool {
        self.0
            .upgrade()
            .is_some_and(|inner| inner.send(Box::new(errand)))
    }

    /// Has `errand` done there, waits for it, and gives back what it
    /// gave. `None` once `stop` is set, or the instance goes. Never
    /// from one of the side's own calls: the host's thread may be
    /// waiting for the side.
    pub fn fetch<R: Send + 'static>(
        &self,
        stop: &AtomicBool,
        errand: impl FnOnce(&Hand) -> R + Send + 'static,
    ) -> Option<R> {
        let inner = self.0.upgrade()?;
        if std::thread::current().id() == inner.home {
            return Some(errand(&Hand(&inner)));
        }
        let (give, get) = channel();
        if !inner.send(Box::new(move |hand| drop(give.send(errand(hand))))) {
            return None;
        }
        loop {
            match get.recv_timeout(Duration::from_millis(2)) {
                Ok(got) => return Some(got),
                Err(RecvTimeoutError::Disconnected) => return None,
                Err(RecvTimeoutError::Timeout) => (),
            }
            if stop.load(Ordering::Acquire) || inner.ending.load(Ordering::Acquire) {
                return None;
            }
        }
    }
}

/// The instances of ours that are open, from one of them.
#[derive(Clone)]
pub struct Others(Weak<Shared>);

impl Others {
    /// This instance as the others know it.
    pub fn me(&self) -> u64 {
        self.0.upgrade().map_or(0, |s| s.scope().links.own())
    }

    /// The number a project keeps for this instance.
    pub fn my_id(&self) -> u64 {
        self.0.upgrade().map_or(0, |s| s.scope().sends.known().0)
    }

    /// This instance's own track, as its host says.
    pub fn my_track(&self) -> String {
        self.0
            .upgrade()
            .map_or(String::new(), |s| s.scope().links.track())
    }

    /// Every other one heard from lately.
    pub fn here(&self) -> Vec<Peer> {
        self.0
            .upgrade()
            .map_or(Vec::new(), |s| s.scope().links.peers())
    }

    /// Asks the instance `uid`, which may be this one, to let itself
    /// be looked at. Asked again now and then until `Look::here`: what
    /// one says to another may be lost.
    pub fn have_look(&self, uid: u64) {
        self.have_look_in(uid, uid);
    }

    /// The same of `guest`, another maker's plugin that the instance
    /// `uid` holds (`look::Guest`).
    pub fn have_look_in(&self, uid: u64, guest: u64) {
        let Some(shared) = self.0.upgrade() else {
            return;
        };
        let scope = shared.scope();
        match uid == scope.links.own() {
            true => scope.looks.asked_for(guest, uid),
            false => scope.links.have_look_in(uid, guest),
        }
    }
}

impl Inner {
    fn send(&self, errand: Errand) -> bool {
        if self.ending.load(Ordering::Acquire) {
            return false;
        }
        let busy = {
            let mut errands = held(&self.errands);
            errands.waiting.push_back(errand);
            errands.busy
        };
        // One being done looks for more when it is.
        if !busy {
            self.wake();
        }
        true
    }

    // The knock is held while it is made, so that once it is taken
    // away nobody is in the middle of one.
    fn wake(&self) {
        if let Some(knock) = &*held(&self.knock) {
            knock();
        }
    }

    // Hands the side what `process` has sent back up to now, and no
    // more: an audio thread that sends as fast as this hears cannot
    // keep it here. The ring has one reader, which is whoever holds
    // the side, so this is only ever called with it held.
    fn listen(&self, side: &mut dyn Side, message: &mut Vec<u8>) {
        let Some(back) = &self.back else { return };
        let until = back.sent();
        while back.heard() != until && back.take(message) {
            side.heard(message, &Hand(self));
        }
    }
}

/// The way to an instance's side from its editor, and from a load or
/// a save. It works for as long as the instance lives and does
/// nothing after.
#[derive(Clone)]
pub struct Reach(Weak<Inner>);

impl Reach {
    /// Does what waits for the host's own thread. For the format's
    /// wrapper, whenever it is called on that thread and nothing is
    /// held: on any other this does nothing.
    pub fn errands(&self) {
        let Some(inner) = self.0.upgrade() else {
            return;
        };
        if std::thread::current().id() != inner.home {
            return;
        }
        let due = {
            let mut errands = held(&inner.errands);
            if errands.busy {
                return;
            }
            errands.busy = true;
            errands.waiting.len()
        };
        // As many as there were: one that gives another each time
        // must not keep the host here.
        for _ in 0..due {
            let next = held(&inner.errands).waiting.pop_front();
            let Some(errand) = next else { break };
            errand(&Hand(&inner));
        }
        let more = {
            let mut errands = held(&inner.errands);
            errands.busy = false;
            !errands.waiting.is_empty()
        };
        if more {
            inner.wake();
        }
    }

    /// Offers the side a message of the plugin's own from its page.
    pub fn hear(&self, message: &str) {
        if let Some(inner) = self.0.upgrade() {
            held(&inner.side).hear(message, &Hand(&inner));
        }
    }

    /// Tells the side where a file is that a person gave the page.
    pub fn came(&self, file: &Path) {
        if let Some(inner) = self.0.upgrade() {
            held(&inner.side).came(file, &Hand(&inner));
        }
    }

    /// Every part as it stands, with what the side had not put yet, for
    /// a preset to carry. `None` once the instance has gone.
    pub fn kept(&self) -> Option<Parts> {
        self.save();
        Some(self.0.upgrade()?.keep.parts())
    }

    /// Gives the side what a preset carries. `false` once the instance
    /// has gone.
    pub fn give(&self, parts: &Parts) -> bool {
        let Some(inner) = self.0.upgrade() else {
            return false;
        };
        self.errands();
        held(&inner.side).given(parts, &Hand(&inner));
        true
    }

    // Opens a project: `put` places what it holds, and the side is
    // told before anything else can reach it. What `process` sent
    // before belongs to the project before, and is heard first.
    pub(crate) fn open(&self, put: impl FnOnce()) {
        let Some(inner) = self.0.upgrade() else {
            return put();
        };
        self.errands();
        let mut side = held(&inner.side);
        inner.listen(&mut **side, &mut Vec::new());
        put();
        side.opened(&Hand(&inner));
    }

    // Has the side put what it holds, for a save about to be written.
    pub(crate) fn save(&self) {
        if let Some(inner) = self.0.upgrade() {
            self.errands();
            let mut side = held(&inner.side);
            inner.listen(&mut **side, &mut Vec::new());
            side.saving(&Hand(&inner));
        }
    }

    /// What the side has meters say in place of their numbers, by
    /// key, and a count that moves whenever any of it changes.
    pub fn words(&self) -> (u64, Vec<(String, String)>) {
        self.0.upgrade().map_or((0, Vec::new()), |inner| {
            let all = held(&inner.words);
            (inner.worded.load(Ordering::Acquire), all.clone())
        })
    }

    /// The next thing the side has to say to the page, if anything.
    pub fn said(&self) -> Option<String> {
        held(&self.0.upgrade()?.said).pop_front()
    }

    /// Has `does` do each thing the side has asked of its window, and
    /// tells the side what came of it. For the editor, on its own
    /// thread, at a tick. Nothing is held while `does` runs: a drag
    /// lasts as long as a person takes over it, and the editor goes on
    /// ticking under it.
    pub fn answer(&self, mut does: impl FnMut(&Ask) -> Result<(), String>) {
        let next = || {
            let inner = self.0.upgrade()?;
            let mut asked = held(&inner.asked);
            while let Some((at, ask)) = asked.pop_front() {
                if at.elapsed() < ASKED_FOR {
                    return Some(ask);
                }
            }
            None
        };
        while let Some(ask) = next() {
            let went = does(&ask);
            // The instance may have gone while it was done.
            if let Some(inner) = self.0.upgrade() {
                held(&inner.side).answered(&ask, went, &Hand(&inner));
            }
        }
    }

    /// Everything it has to say to the page by now, in order.
    pub fn all_said(&self) -> Vec<String> {
        self.0
            .upgrade()
            .map_or(Vec::new(), |inner| held(&inner.said).drain(..).collect())
    }
}

// How often the ring is emptied, and how many of those go by between
// ticks: what the audio thread sends back is heard within a few
// milliseconds, and a tick comes about thirty times a second.
const LOOK: Duration = Duration::from_millis(5);
const LOOKS_A_TICK: u32 = 6;

/// An instance's side and the thread that serves it. Dropped with
/// the instance, off the audio thread: the thread is told to end and
/// waited for, since it runs the plugin's code and the host may
/// unload the plugin next.
pub struct Desk {
    inner: Arc<Inner>,
    stop: Arc<AtomicBool>,
    thread: Option<JoinHandle<()>>,
    common: Option<Common>,
}

impl Desk {
    /// The side of plugin `P` for a new instance, started: `None`
    /// for a plugin without one, which is most.
    pub fn of<P: Plugin>(shared: &Arc<Shared>, keep: &Arc<Keep>) -> Option<Self> {
        Some(Self::start(P::side()?, shared, keep, P::BACK))
    }

    /// Starts serving `side`. `back` is how many bytes of what
    /// `process` sends back may wait at once, 0 for a plugin that
    /// sends nothing back.
    pub fn start(side: Box<dyn Side>, shared: &Arc<Shared>, keep: &Arc<Keep>, back: usize) -> Self {
        let common = side.common();
        let inner = Arc::new_cyclic(|me| Inner {
            me: me.clone(),
            side: Mutex::new(side),
            home: std::thread::current().id(),
            errands: Mutex::default(),
            knock: Mutex::default(),
            ending: AtomicBool::new(false),
            said: Mutex::default(),
            words: Mutex::default(),
            worded: AtomicU64::new(0),
            asked: Mutex::default(),
            keep: keep.clone(),
            shared: Arc::downgrade(shared),
            back: (back > 0).then(|| Arc::new(Back::new(back))),
        });
        let copier = held(&inner.side).copier(&Hand(&inner));
        if let Some(copier) = copier {
            shared.scope().looks.copy_by(copier);
        }
        shared.scope().set_side(Reach(Arc::downgrade(&inner)));
        let stop = Arc::new(AtomicBool::new(false));
        let thread = {
            let (inner, stop) = (inner.clone(), stop.clone());
            std::thread::Builder::new()
                .name("kit side".into())
                .spawn(move || serve(&inner, &stop))
                .ok()
        };
        Self {
            inner,
            stop,
            thread,
            common,
        }
    }

    /// What the side holds in common with the audio half, for the
    /// runner to join each plugin it makes to.
    pub fn common(&self) -> Option<Common> {
        self.common.clone()
    }

    /// How the host's own thread is woken when there is something to
    /// do on it: `knock` is called from any thread, and has
    /// `Reach::errands` called on that one, soon. It is never called
    /// once the desk has gone.
    pub fn knock_with(&self, knock: impl Fn() + Send + Sync + 'static) {
        *held(&self.inner.knock) = Some(Box::new(knock));
        if !held(&self.inner.errands).waiting.is_empty() {
            self.inner.wake();
        }
    }

    /// Where `process` sends back to, for the runner.
    pub fn back(&self) -> Option<Arc<Back>> {
        self.inner.back.clone()
    }

    pub fn reach(&self) -> Reach {
        Reach(Arc::downgrade(&self.inner))
    }
}

fn serve(inner: &Inner, stop: &AtomicBool) {
    let mut message = Vec::new();
    let mut looks = 0;
    while !stop.load(Ordering::Acquire) {
        // The side is held only when there is something for it.
        if inner.back.as_ref().is_some_and(|b| b.heard() != b.sent()) {
            inner.listen(&mut **held(&inner.side), &mut message);
        }
        looks = (looks + 1) % LOOKS_A_TICK;
        if looks == 0 {
            held(&inner.side).tick(&Hand(inner));
        }
        std::thread::sleep(LOOK);
    }
}

// Who answers for an instance that has gone.
struct Nobody;

impl Side for Nobody {}

impl Drop for Desk {
    fn drop(&mut self) {
        self.inner.ending.store(true, Ordering::Release);
        drop(held(&self.inner.knock).take());
        self.stop.store(true, Ordering::Release);
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
        // What was not done is let go here, on the host's own thread,
        // and with it whatever waits to hear of it.
        let left = std::mem::take(&mut held(&self.inner.errands).waiting);
        drop(left);
        // The side as well, and not whenever the last who holds `inner`
        // lets go: that may be a thread of the side's own, waiting in
        // `Main::fetch`, and what the side holds may be such as can
        // only be ended here.
        let side = std::mem::replace(&mut *held(&self.inner.side), Box::new(Nobody));
        drop(side);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Info, Role, Spec};

    #[test]
    fn messages_come_back_whole_in_order_and_one_with_no_room_is_counted() {
        let back = Back::new(32);
        let mut got = Vec::new();
        assert!(!back.take(&mut got), "nothing yet");
        assert!(back.send(b"one"));
        assert!(back.send(b""));
        assert!(back.send(b"three, longer"));
        // 7 + 4 + 17 of 32 are taken: no room for 4 and 5 more.
        assert!(!back.send(b"fourx"));
        assert_eq!(back.dropped(), 1);
        for want in [&b"one"[..], b"", b"three, longer"] {
            assert!(back.take(&mut got));
            assert_eq!(got, want);
        }
        assert!(!back.take(&mut got));
        // Room again, and round the end of the ring many times.
        for n in 0..1000u32 {
            let message = n.to_le_bytes().repeat(1 + n as usize % 5);
            assert!(back.send(&message), "{n}");
            assert!(back.take(&mut got));
            assert_eq!(got, message, "{n}");
        }
        // One longer than the ring could ever hold is never sent.
        assert!(!back.send(&[0; 29]));
        assert!(back.send(&[7; 28]));
        assert_eq!(back.dropped(), 2);
    }

    #[test]
    fn one_thread_sends_while_another_takes_and_nothing_is_torn() {
        let back = Arc::new(Back::new(256));
        let sending = {
            let back = back.clone();
            std::thread::spawn(move || {
                let mut sent = 0u32;
                while sent < 20_000 {
                    let message = [sent.to_le_bytes(), (!sent).to_le_bytes()].concat();
                    if back.send(&message[..4 + sent as usize % 5]) {
                        sent += 1;
                    }
                }
            })
        };
        let (mut got, mut next) = (Vec::new(), 0u32);
        while next < 20_000 {
            if back.take(&mut got) {
                assert_eq!(got.len(), 4 + next as usize % 5);
                assert_eq!(got[..4], next.to_le_bytes(), "out of order or torn");
                next += 1;
            }
        }
        sending.join().unwrap();
    }

    const INFO: Info = Info {
        name: "",
        vendor: "",
        url: "",
        description: "",
        version: "",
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

    fn spec() -> Spec {
        Spec {
            info: &INFO,
            params: &[],
            own: 0,
            sender: false,
            meters: &[],
            assets: &[],
            themes: &[],
            key_in: 0,
            keys: 0,
            category: crate::Category::Other,
            reopened: |_, _| {},
            try_out: |_, _| None,
            carries: None,
        }
    }

    // Puts what it hears from the page as a part, says so back, and
    // counts its ticks and what the audio thread sent.
    #[derive(Default)]
    struct Notes {
        ticks: u32,
        heard: Vec<Vec<u8>>,
    }

    impl Side for Notes {
        fn hear(&mut self, message: &str, hand: &Hand) {
            hand.keep().put("said", message.as_bytes());
            hand.say(&format!("\"kept {} bytes\"", message.len()));
        }

        fn heard(&mut self, bytes: &[u8], hand: &Hand) {
            self.heard.push(bytes.to_vec());
            hand.keep().put("heard", &self.heard.concat());
        }

        fn tick(&mut self, hand: &Hand) {
            self.ticks += 1;
            hand.keep().put("ticks", &self.ticks.to_le_bytes());
        }
    }

    fn within(what: &str, mut done: impl FnMut() -> bool) {
        let until = Instant::now() + Duration::from_secs(5);
        while !done() {
            assert!(Instant::now() < until, "{what}");
            std::thread::sleep(Duration::from_millis(2));
        }
    }

    #[test]
    fn a_side_hears_the_page_and_the_audio_thread_is_ticked_and_can_keep_and_say() {
        let shared = Arc::new(Shared::new(&spec()));
        let keep = Arc::new(Keep::new(|_| None));
        let desk = Desk::start(Box::<Notes>::default(), &shared, &keep, 64);
        // The editor finds the side by way of the scope, as it finds
        // the sound.
        let reach = shared.scope().side().expect("the scope knows the side");
        reach.hear("{\"do\":\"this\"}");
        assert_eq!(keep.get("said").as_deref(), Some(&b"{\"do\":\"this\"}"[..]));
        assert_eq!(reach.said().as_deref(), Some("\"kept 13 bytes\""));
        assert_eq!(reach.said(), None);

        // What the audio thread sends back is heard, in order.
        let back = desk.back().expect("a ring was asked for");
        assert!(back.send(b"ab") && back.send(b"c"));
        within("what was sent back to be heard", || {
            keep.get("heard").as_deref() == Some(&b"abc"[..])
        });
        // And it is ticked with no editor and no audio at all.
        within("a few ticks", || {
            keep.get("ticks")
                .is_some_and(|t| u32::from_le_bytes([t[0], t[1], t[2], t[3]]) >= 3)
        });

        // Once the instance has gone, the way to its side does
        // nothing, and going does not wait long.
        let going = Instant::now();
        drop(desk);
        assert!(going.elapsed() < Duration::from_millis(500));
        reach.hear("late");
        assert_eq!(reach.said(), None);
        assert_eq!(keep.get("said").as_deref(), Some(&b"{\"do\":\"this\"}"[..]));
    }

    #[test]
    fn a_preset_takes_what_a_side_had_not_put_yet_and_gives_it_to_another() {
        #[derive(Default)]
        struct Holds(Vec<u8>);
        impl Side for Holds {
            fn hear(&mut self, message: &str, _hand: &Hand) {
                self.0 = message.into();
            }
            fn saving(&mut self, hand: &Hand) {
                hand.keep().put("held", &self.0);
            }
            fn given(&mut self, parts: &Parts, hand: &Hand) {
                self.0 = parts.get("held").unwrap_or_default().to_vec();
                hand.say("\"taken in\"");
            }
        }
        let sides = [(); 2].map(|_| {
            let shared = Arc::new(Shared::new(&spec()));
            let keep = Arc::new(Keep::new(|_| None));
            let desk = Desk::start(Box::<Holds>::default(), &shared, &keep, 0);
            (shared, keep, desk)
        });
        let [one, other] = &sides;
        one.2.reach().hear("three plugins");
        let carried = one.2.reach().kept().expect("it is here");
        assert_eq!(carried.get("held"), Some(&b"three plugins"[..]));

        let reach = other.2.reach();
        assert!(reach.give(&carried));
        assert_eq!(reach.said().as_deref(), Some("\"taken in\""));
        assert_eq!(
            other.1.get("held"),
            None,
            "what to keep is the side's to say"
        );
        assert_eq!(reach.kept(), Some(carried.clone()));
        drop(sides);
        assert!(!reach.give(&carried));
        assert_eq!(reach.kept(), None);
    }

    // Moves the one setting and names the one meter as it is told.
    struct Mover;

    impl Side for Mover {
        fn hear(&mut self, message: &str, hand: &Hand) {
            match message.split_once(' ') {
                Some(("set", to)) => {
                    let moved = hand.set(0, to.parse().unwrap());
                    hand.say(if moved { "true" } else { "false" });
                }
                Some(("far", to)) => {
                    let moved = hand.set(7, to.parse().unwrap());
                    hand.say(if moved { "true" } else { "false" });
                }
                Some(("name", words)) => hand.name("note", words),
                _ => hand.name("note", ""),
            }
        }
    }

    #[test]
    fn a_side_moves_a_setting_as_a_hand_would_and_the_host_is_owed_the_telling() {
        const LEVEL: crate::Param = crate::range(3, "level", "Level", "", (0.0, 2.0, 1.0), "");
        let spec = Spec {
            params: &[LEVEL],
            ..spec()
        };
        let shared = Arc::new(Shared::new(&spec));
        let keep = Arc::new(Keep::new(|_| None));
        let desk = Desk::start(Box::new(Mover), &shared, &keep, 0);
        let reach = desk.reach();
        assert_eq!(shared.take_edit(0), 0, "nothing moved yet");

        reach.hear("set 0.25");
        assert_eq!(reach.said().as_deref(), Some("true"));
        assert_eq!(shared.value(0), Some(0.25));
        // A whole gesture, which each format tells its host of at the
        // next block, as it does when a controller moves a setting.
        assert_eq!(shared.take_edit(0), crate::BEGIN | crate::SET | crate::END);
        // Past the ends it goes to the end.
        reach.hear("set 7");
        assert_eq!(reach.said().as_deref(), Some("true"));
        assert_eq!(shared.value(0), Some(1.0));
        // What is no setting, or no number, moves nothing.
        shared.take_edit(0);
        for refused in ["far 0.5", "set NaN"] {
            reach.hear(refused);
            assert_eq!(reach.said().as_deref(), Some("false"), "{refused}");
        }
        assert_eq!((shared.value(0), shared.take_edit(0)), (Some(1.0), 0));
    }

    // Asks the window for what it is told, and keeps what came of it.
    struct Asker;

    impl Side for Asker {
        fn hear(&mut self, message: &str, hand: &Hand) {
            hand.ask(match message.split_once(' ') {
                Some(("drag", file)) => Ask::Drag(file.into()),
                Some(("show", file)) => Ask::Show(file.into()),
                _ => Ask::Keyboard,
            });
        }

        fn came(&mut self, file: &Path, hand: &Hand) {
            hand.ask(Ask::Give(file.with_file_name("next.wav")));
        }

        fn answered(&mut self, ask: &Ask, went: Result<(), String>, hand: &Hand) {
            hand.say(&format!("{ask:?} {went:?}"));
        }
    }

    #[test]
    fn a_side_asks_the_window_for_what_only_a_window_can_do_and_hears_how_it_went() {
        let shared = Arc::new(Shared::new(&spec()));
        let keep = Arc::new(Keep::new(|_| None));
        let desk = Desk::start(Box::new(Asker), &shared, &keep, 0);
        let reach = desk.reach();
        let done = |went: &dyn Fn(&Ask) -> Result<(), String>| {
            let mut asked = Vec::new();
            reach.answer(|ask| {
                asked.push(ask.clone());
                went(ask)
            });
            asked
        };
        assert!(done(&|_| Ok(())).is_empty(), "nothing asked");

        for message in ["drag a.mid", "show b.mid", "keyboard"] {
            reach.hear(message);
        }
        let asked = done(&|ask| match ask {
            Ask::Show(_) => Err("b.mid is gone".into()),
            _ => Ok(()),
        });
        let want = [
            Ask::Drag("a.mid".into()),
            Ask::Show("b.mid".into()),
            Ask::Keyboard,
        ];
        assert_eq!(asked, want, "each once, in order");
        assert!(done(&|_| Ok(())).is_empty(), "and not again");
        let said = reach.all_said();
        assert_eq!(said.len(), 3);
        assert_eq!(said[0], r#"Drag("a.mid") Ok(())"#);
        assert_eq!(said[1], r#"Show("b.mid") Err("b.mid is gone")"#);

        // While the window is at one, a drag that is held for a while
        // say, the side is free: it hears, and may ask for more.
        reach.hear("drag c.mid");
        let mut inside = Vec::new();
        reach.answer(|ask| {
            if matches!(ask, Ask::Drag(_)) {
                reach.hear("keyboard");
            }
            inside.push(ask.clone());
            Ok(())
        });
        assert_eq!(inside, [Ask::Drag("c.mid".into()), Ask::Keyboard]);
    }

    #[test]
    fn a_side_is_told_where_a_file_the_page_was_given_is_and_may_give_it_another() {
        let shared = Arc::new(Shared::new(&spec()));
        let keep = Arc::new(Keep::new(|_| None));
        let desk = Desk::start(Box::new(Asker), &shared, &keep, 0);
        let reach = desk.reach();
        reach.came(Path::new("taps/first.wav"));
        let mut asked = Vec::new();
        reach.answer(|ask| {
            asked.push(ask.clone());
            Err("next.wav is gone".into())
        });
        assert_eq!(asked, [Ask::Give(Path::new("taps").join("next.wav"))]);
        assert!(reach.all_said()[0].ends_with(r#"Err("next.wav is gone")"#));
    }

    #[test]
    fn what_was_asked_with_no_window_open_is_not_done_by_the_next_one_to_open() {
        // A drag begun by nobody's hand, or a folder thrown open when
        // an editor is opened an hour later, is worse than neither.
        let shared = Arc::new(Shared::new(&spec()));
        let keep = Arc::new(Keep::new(|_| None));
        let desk = Desk::start(Box::new(Asker), &shared, &keep, 0);
        let reach = desk.reach();
        reach.hear("drag a.mid");
        std::thread::sleep(ASKED_FOR + Duration::from_millis(50));
        reach.hear("keyboard");
        let mut asked = Vec::new();
        reach.answer(|ask| {
            asked.push(ask.clone());
            Ok(())
        });
        assert_eq!(asked, [Ask::Keyboard]);
    }

    #[test]
    fn an_errand_is_done_on_the_thread_that_made_the_instance_and_nowhere_else() {
        let shared = Arc::new(Shared::new(&spec()));
        let keep = Arc::new(Keep::new(|_| None));
        let desk = Desk::start(Box::<Notes>::default(), &shared, &keep, 0);
        let main = Hand(&desk.inner).main();
        let reach = desk.reach();
        let done = Arc::new(Mutex::new(Vec::new()));
        let give = |what: u32| {
            let (main, done) = (main.clone(), done.clone());
            std::thread::spawn(move || {
                main.run(move |_| {
                    let here = std::thread::current().id();
                    done.lock().unwrap().push((what, here));
                })
            })
            .join()
            .unwrap()
        };
        // Given before there is a way to wake the host's thread: it is
        // woken as soon as there is.
        assert!(give(1));
        let knocks = Arc::new(AtomicUsize::new(0));
        let count = knocks.clone();
        desk.knock_with(move || {
            count.fetch_add(1, Ordering::Relaxed);
        });
        assert_eq!(knocks.load(Ordering::Relaxed), 1);
        assert!(give(2));
        assert_eq!(knocks.load(Ordering::Relaxed), 2);

        let elsewhere = reach.clone();
        std::thread::spawn(move || elsewhere.errands())
            .join()
            .unwrap();
        assert!(done.lock().unwrap().is_empty(), "that was another thread");
        reach.errands();
        let here = std::thread::current().id();
        assert_eq!(*done.lock().unwrap(), [(1, here), (2, here)]);

        // A save and an open are made there too, and what waits comes
        // before either.
        assert!(give(3));
        reach.save();
        assert!(give(4));
        reach.open(|| assert_eq!(done.lock().unwrap().len(), 4));

        // Gone, nothing is done and nobody is woken.
        assert!(give(5));
        let before = knocks.load(Ordering::Relaxed);
        drop(desk);
        assert!(!give(6));
        reach.errands();
        assert_eq!(done.lock().unwrap().len(), 4);
        assert_eq!(knocks.load(Ordering::Relaxed), before);
    }

    #[test]
    fn an_errand_may_run_the_hosts_loop_and_the_side_is_free_meanwhile() {
        let shared = Arc::new(Shared::new(&spec()));
        let keep = Arc::new(Keep::new(|_| None));
        let desk = Desk::start(Box::<Notes>::default(), &shared, &keep, 0);
        let knocks = Arc::new(AtomicUsize::new(0));
        let count = knocks.clone();
        desk.knock_with(move || {
            count.fetch_add(1, Ordering::Relaxed);
        });
        let reach = desk.reach();
        let hand = Hand(&desk.inner);
        let order = Arc::new(Mutex::new(Vec::new()));
        let (inside, first, second) = (reach.clone(), order.clone(), order.clone());
        hand.on_main(move |hand| {
            let again = first.clone();
            hand.on_main(move |_| again.lock().unwrap().push("third"));
            // As a box a held plugin puts up would have it.
            inside.errands();
            inside.hear("{}");
            first.lock().unwrap().push("first");
        });
        hand.on_main(move |_| second.lock().unwrap().push("second"));
        assert_eq!(knocks.load(Ordering::Relaxed), 2);
        reach.errands();
        assert_eq!(*order.lock().unwrap(), ["first", "second"]);
        assert_eq!(keep.get("said").as_deref(), Some(&b"{}"[..]));
        // What was given meanwhile waits its turn, and says so once.
        assert_eq!(knocks.load(Ordering::Relaxed), 3);
        reach.errands();
        assert_eq!(*order.lock().unwrap(), ["first", "second", "third"]);
        assert_eq!(knocks.load(Ordering::Relaxed), 3);
    }

    #[test]
    fn a_thread_waits_for_what_it_asked_of_the_hosts_and_no_longer_than_it_should() {
        let shared = Arc::new(Shared::new(&spec()));
        let keep = Arc::new(Keep::new(|_| None));
        let desk = Desk::start(Box::<Notes>::default(), &shared, &keep, 0);
        let main = Hand(&desk.inner).main();
        let never = AtomicBool::new(false);
        // From the host's own thread it is done at once.
        assert_eq!(main.fetch(&never, |_| 7), Some(7));

        let reach = desk.reach();
        let asks = |stop: &Arc<AtomicBool>| {
            let (main, stop) = (main.clone(), stop.clone());
            std::thread::spawn(move || main.fetch(&stop, |_| std::thread::current().id()))
        };
        let stop = Arc::new(AtomicBool::new(false));
        let asked = asks(&stop);
        within("the errand", || {
            reach.errands();
            asked.is_finished()
        });
        assert_eq!(asked.join().unwrap(), Some(std::thread::current().id()));

        // Told to stop, or left behind by an instance that went.
        let asked = asks(&stop);
        stop.store(true, Ordering::Release);
        assert_eq!(asked.join().unwrap(), None);
        let asked = asks(&Arc::new(AtomicBool::new(false)));
        std::thread::sleep(Duration::from_millis(10));
        drop(desk);
        assert_eq!(asked.join().unwrap(), None);
    }

    #[test]
    fn a_side_is_let_go_of_on_the_hosts_thread_whoever_is_still_waiting() {
        // Where it was let go of. What a side holds may be another
        // maker's plugin, which can only be ended there.
        struct Owns(Arc<Mutex<Option<ThreadId>>>);
        impl Side for Owns {}
        impl Drop for Owns {
            fn drop(&mut self) {
                *held(&self.0) = Some(std::thread::current().id());
            }
        }
        let shared = Arc::new(Shared::new(&spec()));
        let keep = Arc::new(Keep::new(|_| None));
        let ended = Arc::new(Mutex::new(None));
        let desk = Desk::start(Box::new(Owns(ended.clone())), &shared, &keep, 0);
        let main = Hand(&desk.inner).main();
        // One of its threads is waiting for an errand as the instance
        // goes, and has hold of what the desk had.
        let waits = std::thread::spawn(move || main.fetch(&AtomicBool::new(false), |_| ()));
        within("the wait", || !held(&desk.inner.errands).waiting.is_empty());
        let also = desk.inner.clone();
        drop(desk);
        let here = std::thread::current().id();
        assert_eq!(*held(&ended), Some(here), "before the instance has gone");
        assert_eq!(waits.join().unwrap(), None);
        drop(also);
    }

    #[test]
    fn a_side_has_a_meter_say_words_until_it_says_otherwise() {
        let shared = Arc::new(Shared::new(&spec()));
        let keep = Arc::new(Keep::new(|_| None));
        let desk = Desk::start(Box::new(Mover), &shared, &keep, 0);
        let reach = desk.reach();
        assert_eq!(reach.words(), (0, vec![]));
        let said = |words: &str| vec![("note".to_string(), words.to_string())];

        reach.hear("name A3 +12c");
        assert_eq!(reach.words(), (1, said("A3 +12c")));
        // Said again the same, nothing has changed to tell a page of.
        reach.hear("name A3 +12c");
        assert_eq!(reach.words().0, 1);
        reach.hear("name B3 -4c");
        assert_eq!(reach.words(), (2, said("B3 -4c")));
        // Given back its number, and given it back again.
        reach.hear("number");
        assert_eq!(reach.words(), (3, vec![]));
        reach.hear("number");
        assert_eq!(reach.words().0, 3);
        // The instance gone, a page is told of no words at all.
        reach.hear("name C4");
        drop(desk);
        assert_eq!(reach.words(), (0, vec![]));
    }

    #[test]
    fn what_a_side_says_with_no_page_open_is_kept_to_the_newest() {
        let shared = Arc::new(Shared::new(&spec()));
        let keep = Arc::new(Keep::new(|_| None));
        let desk = Desk::start(Box::<Notes>::default(), &shared, &keep, 0);
        assert!(desk.back().is_none(), "no ring was asked for");
        let reach = desk.reach();
        for n in 0..SAID + 10 {
            reach.hear(&"x".repeat(n));
        }
        // The first ten went to make room.
        assert_eq!(reach.said().as_deref(), Some("\"kept 10 bytes\""));
        let rest = std::iter::from_fn(|| reach.said()).count();
        assert_eq!(rest, SAID - 1);
    }
}
