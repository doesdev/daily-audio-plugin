//! What the host has asked of an instance, in the order it asked
//! (`docs/decisions/0029-what-a-host-asks-of-a-plugin.md`).
//!
//! A fault that shows in one host and in none of our tests comes, more
//! often than not, from the order that host does things in. So each
//! instance writes down which call came, when, on which thread and how
//! long it took, with the few numbers that came with it, and never a
//! setting's value, a name or any sound.
//!
//! The first calls are kept for good, since how it was loaded is half
//! of every such fault, and the latest of the rest. Blocks of sound
//! are one row for as long as nothing else happens. Any thread may
//! write: nothing here allocates, locks or waits.

use std::cell::Cell;
use std::sync::atomic::{AtomicU32, AtomicU64, Ordering, fence};
use std::sync::{Arc, Mutex, OnceLock};
use std::time::Instant;

/// How many of the first calls are kept for good.
pub const FIRST: usize = 128;
/// And how many of the latest after those.
pub const LAST: usize = 384;
/// How many numbers a call can bring.
pub const NUMBERS: usize = 4;

const GOING: u64 = u64::MAX;

macro_rules! calls {
    ($($name:ident $word:literal,)*) => {
        /// What can be asked. The words are what a record is read back
        /// by: never changed once shipped.
        #[derive(Debug, Clone, Copy, PartialEq, Eq)]
        #[repr(u32)]
        pub enum Call { $($name,)* }

        impl Call {
            pub const ALL: &[Self] = &[$(Self::$name,)*];

            pub fn word(self) -> &'static str {
                match self { $(Self::$name => $word,)* }
            }
        }
    };
}

calls! {
    // Made ready to be used, and done with.
    Begin "begin",
    End "end",
    // The two halves of a VST3 told of each other.
    Connect "connect",
    Disconnect "disconnect",
    // Buses: how many channels in and out, or which one is on.
    Arrange "arrange",
    Bus "bus",
    // Rate, most frames in a block, whether rendering, sample size.
    Setup "setup",
    // On or off.
    Active "active",
    Processing "processing",
    Reset "reset",
    // Whether rendering to a file, where that is a call of its own.
    Render "render",
    // Blocks, fewest and most frames in one, times it changed thread.
    Blocks "blocks",
    // Settings brought with no sound.
    Flush "flush",
    // How many bytes, and what for where the host says.
    Save "save",
    Load "load",
    // The half with the editor given what the other half saved.
    LoadShown "load-shown",
    // How late it is said to be.
    Latency "latency",
    // The editor: made, put in a window, taken out, its size.
    Editor "editor",
    Attached "attached",
    Removed "removed",
    Size "size",
}

/// What a run of blocks was asked for as: another kind of sound is
/// another run.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Sort {
    Playing,
    Ahead,
    Rendering,
}

/// One call, as it is read back.
#[derive(Debug, Clone, PartialEq)]
pub struct Called {
    /// Which it was, from the first at nought.
    pub nth: u64,
    /// Whether it was asked of the half with the editor, where the
    /// format keeps the two apart. Each half counts its own.
    pub shown: bool,
    pub call: Call,
    /// Nanoseconds since the first instance in this library was made.
    pub at: u64,
    /// How long it took, and nothing while it is still under way. For
    /// blocks, from the first of them to the end of the last.
    pub took: Option<u64>,
    pub thread: u32,
    pub numbers: [f64; NUMBERS],
}

#[derive(Default)]
struct Row {
    // Which call it holds, from one, and nought while it is written.
    turn: AtomicU64,
    at: AtomicU64,
    took: AtomicU64,
    call: AtomicU32,
    thread: AtomicU32,
    numbers: [AtomicU64; NUMBERS],
}

pub struct Calls {
    rows: Box<[Row]>,
    next: AtomicU64,
    // The run of blocks under way: its call, from one, and its sort.
    run: AtomicU64,
    sort: AtomicU32,
    host: OnceLock<String>,
    format: OnceLock<&'static str>,
    // What plugin it is, and which version. The half with the editor
    // is not told: its calls are the other's to tell of.
    whose: OnceLock<[&'static str; 2]>,
    // What was last answered to what a host may ask at any time.
    answered: AtomicU64,
    // The half with the editor, where that is another object.
    other: Mutex<Option<Arc<Calls>>>,
}

static BEGAN: OnceLock<Instant> = OnceLock::new();
static THREADS: AtomicU32 = AtomicU32::new(1);

thread_local! {
    // Made with nothing to run and nothing to let go of, so that the
    // audio thread's first look at it allocates nothing.
    static THREAD: Cell<u32> = const { Cell::new(0) };
}

fn now() -> u64 {
    BEGAN
        .get()
        .map_or(0, |began| began.elapsed().as_nanos() as u64)
}

// A small number of our own for each thread that calls: which are the
// same is all that matters.
fn thread() -> u32 {
    THREAD.with(|own| {
        if own.get() == 0 {
            own.set(THREADS.fetch_add(1, Ordering::Relaxed));
        }
        own.get()
    })
}

impl Default for Calls {
    fn default() -> Self {
        // Here, off the audio thread, so that nobody waits for it there.
        BEGAN.get_or_init(Instant::now);
        Self {
            rows: (0..FIRST + LAST).map(|_| Row::default()).collect(),
            next: AtomicU64::new(0),
            run: AtomicU64::new(0),
            sort: AtomicU32::new(0),
            host: OnceLock::new(),
            format: OnceLock::new(),
            whose: OnceLock::new(),
            answered: AtomicU64::new(GOING),
            other: Mutex::default(),
        }
    }
}

/// A call under way: over when this goes.
#[must_use]
pub struct Going<'a> {
    calls: &'a Calls,
    turn: u64,
    from: u64,
}

impl Going<'_> {
    /// A number only known once it has been done, in place of the one
    /// at `which`.
    pub fn number(&self, which: usize, value: f64) {
        let row = self.calls.row(self.turn);
        if let Some(slot) = row.numbers.get(which)
            && row.turn.load(Ordering::Acquire) == self.turn
        {
            slot.store(value.to_bits(), Ordering::Relaxed);
        }
    }
}

impl Drop for Going<'_> {
    fn drop(&mut self) {
        let row = self.calls.row(self.turn);
        // Written over meanwhile, it is another call's.
        if row.turn.load(Ordering::Acquire) == self.turn {
            row.took
                .store(now().saturating_sub(self.from), Ordering::Relaxed);
        }
    }
}

impl Calls {
    // Where the call that is `turn`th, from one, is kept.
    fn row(&self, turn: u64) -> &Row {
        let nth = turn.saturating_sub(1) as usize;
        match nth < FIRST {
            true => &self.rows[nth],
            false => &self.rows[FIRST + (nth - FIRST) % LAST],
        }
    }

    fn put(&self, call: Call, numbers: [f64; NUMBERS]) -> (u64, u64) {
        let turn = self.next.fetch_add(1, Ordering::AcqRel) + 1;
        let (row, at) = (self.row(turn), now());
        row.turn.store(0, Ordering::Relaxed);
        fence(Ordering::Release);
        row.at.store(at, Ordering::Relaxed);
        row.took.store(GOING, Ordering::Relaxed);
        row.call.store(call as u32, Ordering::Relaxed);
        row.thread.store(thread(), Ordering::Relaxed);
        for (slot, number) in row.numbers.iter().zip(numbers) {
            slot.store(number.to_bits(), Ordering::Relaxed);
        }
        row.turn.store(turn, Ordering::Release);
        (turn, at)
    }

    /// The host asks for `call`. Any thread.
    pub fn asked(&self, call: Call, numbers: &[f64]) -> Going<'_> {
        let mut all = [0.0; NUMBERS];
        all.iter_mut()
            .zip(numbers)
            .for_each(|(to, from)| *to = *from);
        let (turn, from) = self.put(call, all);
        Going {
            calls: self,
            turn,
            from,
        }
    }

    /// The host has had a block of `frames`. It joins the one before
    /// where nothing else has been asked for since.
    pub fn block(&self, frames: usize, sort: Sort) {
        let frames = frames as f64;
        let run = self.run.load(Ordering::Acquire);
        let goes_on = run != 0
            && run == self.next.load(Ordering::Acquire)
            && self.sort.load(Ordering::Relaxed) == sort as u32;
        if !goes_on {
            let numbers = [1.0, frames, frames, 0.0];
            let (turn, _) = self.put(Call::Blocks, numbers);
            self.sort.store(sort as u32, Ordering::Relaxed);
            self.run.store(turn, Ordering::Release);
            self.row(turn).took.store(0, Ordering::Relaxed);
            return;
        }
        let row = self.row(run);
        let change = |which: usize, to: &dyn Fn(f64) -> f64| {
            let slot = &row.numbers[which];
            let was = f64::from_bits(slot.load(Ordering::Relaxed));
            slot.store(to(was).to_bits(), Ordering::Relaxed);
        };
        change(0, &|n| n + 1.0);
        change(1, &|n| n.min(frames));
        change(2, &|n| n.max(frames));
        let own = thread();
        if row.thread.swap(own, Ordering::Relaxed) != own {
            change(3, &|n| n + 1.0);
        }
        let from = row.at.load(Ordering::Relaxed);
        row.took
            .store(now().saturating_sub(from), Ordering::Relaxed);
    }

    /// The host asks for `call` again and again, as while a window is
    /// dragged: only the last of them is kept, and in the last number
    /// how many there were.
    pub fn over_and_over(&self, call: Call, numbers: [f64; NUMBERS - 1]) {
        let last = self.next.load(Ordering::Acquire);
        let row = self.row(last);
        let same = last > 0
            && row.turn.load(Ordering::Acquire) == last
            && row.call.load(Ordering::Relaxed) == call as u32;
        let [a, b, c] = numbers;
        if !same {
            let (turn, _) = self.put(call, [a, b, c, 1.0]);
            self.row(turn).took.store(0, Ordering::Relaxed);
            return;
        }
        let times = f64::from_bits(row.numbers[NUMBERS - 1].load(Ordering::Relaxed));
        for (slot, number) in row.numbers.iter().zip([a, b, c, times + 1.0]) {
            slot.store(number.to_bits(), Ordering::Relaxed);
        }
    }

    /// The host asked how late the sound is, which some do all the
    /// time: kept where the answer is another than the last.
    pub fn answered(&self, late: u32) {
        if self.answered.swap(u64::from(late), Ordering::Relaxed) != u64::from(late) {
            let (turn, _) = self.put(Call::Latency, [f64::from(late), 0.0, 0.0, 0.0]);
            self.row(turn).took.store(0, Ordering::Relaxed);
        }
    }

    /// What is asked of the half with the editor is written in
    /// `other`, and read back with this. Off the audio thread.
    pub fn join(&self, other: Arc<Calls>) {
        *self.other.lock().unwrap_or_else(|e| e.into_inner()) = Some(other);
    }

    /// Who is asking, by the name it gives itself.
    pub fn is_held_by(&self, host: &str) {
        let _ = self.host.set(host.to_string());
    }

    pub fn host(&self) -> Option<&str> {
        self.host.get().map(String::as_str)
    }

    /// Which format it is asked in.
    pub fn speaks(&self, format: &'static str) {
        let _ = self.format.set(format);
    }

    pub fn format(&self) -> Option<&'static str> {
        self.format.get().copied()
    }

    pub(crate) fn is_of(&self, plugin: &'static str, version: &'static str) {
        let _ = self.whose.set([plugin, version]);
    }

    pub(crate) fn whose(&self) -> [&'static str; 2] {
        self.whose.get().copied().unwrap_or_default()
    }

    /// How many there have been, kept or not, of both halves.
    pub fn count(&self) -> u64 {
        let other = self.other.lock().unwrap_or_else(|e| e.into_inner());
        let shown = other.as_ref().map_or(0, |other| other.count());
        self.next.load(Ordering::Acquire) + shown
    }

    /// All that is kept, in order. Allocates: not for the audio thread.
    pub fn all(&self) -> Vec<Called> {
        let other = self.other.lock().unwrap_or_else(|e| e.into_inner());
        let shown = other.iter().flat_map(|other| in_turn(other.kept(true)));
        let mut all: Vec<_> = in_turn(self.kept(false)).chain(shown).collect();
        all.sort_by_key(|(at, _)| *at);
        all.into_iter().map(|(_, called)| called).collect()
    }

    fn kept(&self, shown: bool) -> impl Iterator<Item = Called> {
        let whose = move |called| Called { shown, ..called };
        self.rows.iter().filter_map(read).map(whose)
    }
}

impl Drop for Calls {
    // For us, when we ask for it (`record::FOLDER`).
    fn drop(&mut self) {
        if self.format.get().is_some()
            && self.whose.get().is_some()
            && let Some(dir) = std::env::var_os(crate::record::FOLDER)
            && !dir.is_empty()
        {
            // There is nobody to tell of one that cannot be written.
            let _ = crate::record::leave(self, dir.as_ref());
        }
    }
}

// The calls of one half in the order they came in, each with the moment
// it goes by among the other half's. A turn is taken before the clock is
// read, so one put aside between the two says later than those after it,
// and they are put no sooner than it.
fn in_turn(calls: impl Iterator<Item = Called>) -> impl Iterator<Item = (u64, Called)> {
    let mut calls: Vec<Called> = calls.collect();
    calls.sort_by_key(|called| called.nth);
    calls.into_iter().scan(0, |latest, called| {
        *latest = called.at.max(*latest);
        Some((*latest, called))
    })
}

// What a row holds, unless it was written over while it was read.
fn read(row: &Row) -> Option<Called> {
    let turn = row.turn.load(Ordering::Acquire);
    let call = *Call::ALL.get(row.call.load(Ordering::Relaxed) as usize)?;
    let took = row.took.load(Ordering::Relaxed);
    let called = Called {
        nth: turn.checked_sub(1)?,
        shown: false,
        call,
        at: row.at.load(Ordering::Relaxed),
        took: (took != GOING).then_some(took),
        thread: row.thread.load(Ordering::Relaxed),
        numbers: std::array::from_fn(|i| f64::from_bits(row.numbers[i].load(Ordering::Relaxed))),
    };
    fence(Ordering::Acquire);
    (row.turn.load(Ordering::Relaxed) == turn).then_some(called)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn words(calls: &Calls) -> Vec<&'static str> {
        calls
            .all()
            .iter()
            .map(|called| called.call.word())
            .collect()
    }

    #[test]
    fn calls_are_read_back_in_the_order_they_came() {
        let calls = Calls::default();
        drop(calls.asked(Call::Begin, &[]));
        drop(calls.asked(Call::Setup, &[48_000.0, 512.0]));
        drop(calls.asked(Call::Active, &[1.0]));
        assert_eq!(words(&calls), ["begin", "setup", "active"]);
        assert_eq!(calls.all()[1].numbers, [48_000.0, 512.0, 0.0, 0.0]);
    }

    #[test]
    fn a_call_that_comes_during_another_shows_the_first_was_not_over() {
        let calls = Calls::default();
        let setup = calls.asked(Call::Setup, &[]);
        drop(calls.asked(Call::Latency, &[]));
        assert_eq!(calls.all()[0].took, None);
        assert!(calls.all()[1].took.is_some());
        drop(setup);
        assert!(calls.all()[0].took.is_some());
    }

    #[test]
    fn a_number_known_only_afterwards_is_kept_with_its_call() {
        let calls = Calls::default();
        calls.asked(Call::Save, &[]).number(0, 1234.0);
        assert_eq!(calls.all()[0].numbers[0], 1234.0);
    }

    #[test]
    fn blocks_are_one_row_until_something_else_is_asked() {
        let calls = Calls::default();
        [512, 64, 512]
            .into_iter()
            .for_each(|n| calls.block(n, Sort::Playing));
        drop(calls.asked(Call::Save, &[]));
        calls.block(512, Sort::Playing);
        assert_eq!(words(&calls), ["blocks", "save", "blocks"]);
        assert_eq!(calls.all()[0].numbers, [3.0, 64.0, 512.0, 0.0]);
        assert_eq!(calls.all()[2].numbers[0], 1.0);
    }

    #[test]
    fn rendering_after_playing_is_another_run() {
        let calls = Calls::default();
        calls.block(512, Sort::Playing);
        calls.block(512, Sort::Rendering);
        assert_eq!(words(&calls), ["blocks", "blocks"]);
    }

    #[test]
    fn blocks_that_change_thread_say_so_and_stay_one_row() {
        let calls = Calls::default();
        calls.block(512, Sort::Playing);
        std::thread::scope(|s| {
            s.spawn(|| calls.block(512, Sort::Playing));
        });
        assert_eq!(calls.all().len(), 1);
        assert_eq!(calls.all()[0].numbers[3], 1.0);
    }

    #[test]
    fn a_window_that_is_dragged_is_one_row() {
        let calls = Calls::default();
        (0..50).for_each(|i| calls.over_and_over(Call::Size, [f64::from(i), 0.0, 1.0]));
        assert_eq!(calls.all().len(), 1);
        assert_eq!(calls.all()[0].numbers, [49.0, 0.0, 1.0, 50.0]);
    }

    #[test]
    fn being_asked_how_late_it_is_all_the_time_is_kept_once_for_each_answer() {
        let calls = Calls::default();
        for late in [0, 0, 64, 64, 0] {
            calls.block(512, Sort::Playing);
            calls.answered(late);
        }
        let late: Vec<f64> = (calls.all().iter())
            .filter(|called| called.call == Call::Latency)
            .map(|called| called.numbers[0])
            .collect();
        assert_eq!(late, [0.0, 64.0, 0.0]);
    }

    #[test]
    fn both_halves_are_read_back_as_one_and_told_apart() {
        let (calls, other) = (Calls::default(), Arc::<Calls>::default());
        drop(other.asked(Call::Begin, &[]));
        calls.join(other.clone());
        drop(calls.asked(Call::Setup, &[]));
        drop(other.asked(Call::Editor, &[]));
        let mut all: Vec<_> = (calls.all().iter())
            .map(|called| (called.call.word(), called.shown))
            .collect();
        all.sort_unstable();
        assert_eq!(all, [("begin", true), ("editor", true), ("setup", false)]);
    }

    #[test]
    fn how_it_was_loaded_is_kept_however_long_it_runs() {
        let calls = Calls::default();
        drop(calls.asked(Call::Begin, &[]));
        (0..5_000).for_each(|i| drop(calls.asked(Call::Latency, &[f64::from(i)])));
        let all = calls.all();
        assert_eq!(all.len(), FIRST + LAST);
        assert_eq!(all[0].call, Call::Begin);
        assert_eq!(all.last().map(|called| called.numbers[0]), Some(4_999.0));
        assert_eq!(calls.count(), 5_001);
    }

    #[test]
    fn threads_that_write_at_once_lose_nothing() {
        let calls = Calls::default();
        std::thread::scope(|s| {
            for _ in 0..4 {
                s.spawn(|| (0..100).for_each(|_| drop(calls.asked(Call::Latency, &[]))));
            }
        });
        let nths: Vec<u64> = calls.all().iter().map(|called| called.nth).collect();
        assert_eq!(nths, (0..400).collect::<Vec<_>>());
    }

    #[test]
    fn calls_are_in_the_order_they_came_in_whatever_the_clock_said() {
        // A thread that is put aside between taking its turn and reading
        // the clock has a later time than the one that came after it.
        let (calls, other) = (Calls::default(), Arc::<Calls>::default());
        for call in [Call::Begin, Call::Setup, Call::Active] {
            drop(calls.asked(call, &[]));
        }
        drop(other.asked(Call::Editor, &[]));
        calls.join(other.clone());
        for (row, at) in calls.rows.iter().zip([10, 30, 20]) {
            row.at.store(at, Ordering::Relaxed);
        }
        other.rows[0].at.store(40, Ordering::Relaxed);
        let words: Vec<_> = calls.all().iter().map(|one| one.call.word()).collect();
        assert_eq!(words, ["begin", "setup", "active", "editor"]);
    }

    #[test]
    fn every_word_is_one_calls_alone() {
        let mut words: Vec<_> = Call::ALL.iter().map(|call| call.word()).collect();
        words.sort_unstable();
        words.dedup();
        assert_eq!(words.len(), Call::ALL.len());
    }
}
