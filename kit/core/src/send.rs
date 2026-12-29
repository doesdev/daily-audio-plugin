//! Sound sent from one plugin of ours to another, as a sidechain
//! (`docs/decisions/0017-sound-sent-from-plugin-to-plugin.md`).
//!
//! `Sends` is one instance's part in it off the audio thread: what it
//! is called, which sender it takes from, and the room it has on the
//! board. `Post` is the runner's: it mixes what the plugin was given
//! and what it made and sends that, and puts what another sent where
//! the host's sidechain would be.

pub use crate::board::Named;
use crate::board::{Board, Hold, RING, now_ms, seat};
use crate::level::db_to_gain;
use crate::made::{self, Maker};
use crate::recast::{Recast, reach};
use crate::{Event, Links, Param, Parts, Shared, Spec, Transport, param};
use kit_dsp::{BandMix, Bands};
use std::sync::atomic::{AtomicBool, AtomicU32, AtomicU64, Ordering};
use std::sync::{Arc, Mutex, OnceLock};

/// Where the kit's own settings' ids begin. No plugin's own may be in
/// the `0x100` from here on.
pub const SEND_IDS: u32 = 0x0053_0000;
/// The part of a saved project that is this: the numbers and names a
/// setting cannot hold.
pub const PART: &str = "kit.send";
/// The most sidechains a plugin can have.
pub const MOST_TAKEN: usize = 4;

// Where each is, from the first of them.
const SEND: usize = 0;
const LEVEL: usize = 1;
const MIX: usize = 2;
const BANDS: usize = 3;
/// How many settings sending is.
pub const SEND_ROWS: usize = 15;

/// How many settings the kit puts behind those of a plugin with `keys`
/// sidechains: sending, where each comes from, and, where there is one,
/// whether it is waited for and how loud each is taken.
pub(crate) const fn rows(keys: usize) -> usize {
    SEND_ROWS + keys + (keys > 0) as usize + keys
}

/// The key of the choice of when a sidechain is waited for.
pub const WAIT_KEY: &str = "key_wait";
// Its choices, and the first of them that waits while playing too.
const WAITS: [&str; 3] = ["Never", "In a render", "Always"];
const ALWAYS: f64 = 2.0;
// How long a render waits at the least, in seconds. Nobody is there to
// hear that it is later, and a host may work some tracks well ahead of
// others in one.
const RENDER_WAITS: f32 = 0.2;
// The longest anything is held back, in frames: what is waited for has
// to be in the ring still.
const LONGEST: u32 = RING as u32 / 4;

fn ample(rate: f32) -> u32 {
    (RENDER_WAITS * rate).min(RING as f32 / 8.0) as u32
}

/// The key of the switch that has a plugin send.
pub const SEND_KEY: &str = "send";
/// The keys of the choices of where each sidechain comes from.
pub const SENT_KEYS: [&str; MOST_TAKEN] = ["key_sent", "key_sent_2", "key_sent_3", "key_sent_4"];

/// The keys of how loud each sidechain is taken.
pub const LEVEL_KEYS: [&str; MOST_TAKEN] =
    ["key_taken", "key_taken_2", "key_taken_3", "key_taken_4"];
const LEVEL_TITLES: [&str; MOST_TAKEN] = [
    "Sidechain level",
    "Sidechain 2 level",
    "Sidechain 3 level",
    "Sidechain 4 level",
];

const GROUP: &str = "Send";

const BORDER_KEYS: [&str; 5] = [
    "send_border_1",
    "send_border_2",
    "send_border_3",
    "send_border_4",
    "send_border_5",
];
const BORDER_TITLES: [&str; 5] = [
    "Send border 1",
    "Send border 2",
    "Send border 3",
    "Send border 4",
    "Send border 5",
];
const BAND_KEYS: [&str; 6] = [
    "send_mix_1",
    "send_mix_2",
    "send_mix_3",
    "send_mix_4",
    "send_mix_5",
    "send_mix_6",
];
const BAND_TITLES: [&str; 6] = [
    "Send band 1 mix",
    "Send band 2 mix",
    "Send band 3 mix",
    "Send band 4 mix",
    "Send band 5 mix",
    "Send band 6 mix",
];
const SENT_TITLES: [&str; MOST_TAKEN] = [
    "Sidechain source",
    "Sidechain 2 source",
    "Sidechain 3 source",
    "Sidechain 4 source",
];

// What a send is mixed from, which for a plugin that only sends is
// silence and the sound.
const fn mix_about(sender: bool) -> &'static str {
    match sender {
        true => "How much of the sound is sent, from none of it to all",
        false => "What is sent: the sound that came in, what the plugin makes of it, or between",
    }
}

/// The setting `k` places into the kit's own, for a plugin that is a
/// sender and nothing else or for any other, with `keys` sidechains.
pub(crate) const fn row(k: usize, sender: bool, keys: usize) -> Param {
    let id = SEND_IDS + k as u32;
    match k {
        SEND => param::toggle(id, SEND_KEY, "Send", GROUP, sender)
            .about("Sends this plugin's sound for any other of ours to take as its sidechain"),
        LEVEL => param::range(
            id,
            "send_level",
            "Send level",
            GROUP,
            (-24.0, 24.0, 0.0),
            "dB",
        )
        .decimals(1)
        .about("How loud it is sent. What you hear is not changed"),
        MIX => param::range(id, "send_mix", "Send mix", GROUP, (0.0, 100.0, 100.0), "%")
            .decimals(0)
            .about(mix_about(sender)),
        BANDS => Param {
            key: "send_bands",
            title: "Send bands",
            short: "Send bands",
            group: GROUP,
            about: "How many bands the send's mix is set by. More than one sends it a little later",
            ..param::band_count(id)
        },
        4..=8 => Param {
            key: BORDER_KEYS[k - 4],
            title: BORDER_TITLES[k - 4],
            short: BORDER_TITLES[k - 4],
            group: GROUP,
            about: "Where one band of the send's mix ends and the next begins",
            ..param::band_border(id, k - 3)
        },
        9..=14 => Param {
            key: BAND_KEYS[k - 9],
            title: BAND_TITLES[k - 9],
            short: BAND_TITLES[k - 9],
            group: GROUP,
            about: mix_about(sender),
            ..param::band_mix(id, k - 8)
        },
        _ => {
            // Room is left for more about sending before these.
            let input = k - SEND_ROWS;
            if input > keys {
                let input = input - keys - 1;
                return param::range(
                    SEND_IDS + 0xa0 + input as u32,
                    LEVEL_KEYS[input],
                    LEVEL_TITLES[input],
                    "Input",
                    (-24.0, 24.0, 0.0),
                    "dB",
                )
                .decimals(1)
                .about("How loud the sidechain is taken, wherever it comes from. What you hear is not changed, but for the sidechain itself while you listen to it");
            }
            if input == keys {
                return param::list(
                    SEND_IDS + 0x90,
                    WAIT_KEY,
                    "Wait for a sent sidechain",
                    "Input",
                    &WAITS,
                    0,
                )
                .about("Holds the sound back until what is sent is there, so the two are on time whichever the host runs first. The one that sends is held back as long. The host is told how long");
            }
            param::list(
                SEND_IDS + 0x80 + input as u32,
                SENT_KEYS[input],
                SENT_TITLES[input],
                "Input",
                &["Routed", "Sent"],
                0,
            )
            .about("Whether the sidechain is the track the host routes or one sent by another of our plugins")
        }
    }
}

/// How the taking of one sidechain stands.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
#[repr(u32)]
pub enum Stands {
    /// No sender has been chosen.
    #[default]
    Unset,
    /// The one chosen is not there.
    Away,
    /// It is there and sending nothing.
    Quiet,
    /// It is at a sample rate so far from this one that it cannot be
    /// read at it.
    Apart,
    Taking,
}

impl Stands {
    fn of(n: u32) -> Self {
        [
            Self::Unset,
            Self::Away,
            Self::Quiet,
            Self::Apart,
            Self::Taking,
        ]
        .into_iter()
        .find(|s| *s as u32 == n)
        .unwrap_or_default()
    }
}

/// One sidechain's sender, as a page shows it.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Taken {
    /// The instance it is, or that is waited for; 0 when neither is
    /// known, as for one that is not open.
    pub owner: u64,
    pub id: u64,
    /// What it is called, or was when it was last there.
    pub named: Named,
    pub stands: Stands,
    /// How late what it sends arrives, in frames.
    pub late: u32,
}

/// One that can be chosen: a sender, or one that would be asked to be.
#[derive(Debug, Clone, PartialEq)]
pub struct Offered {
    pub owner: u64,
    /// 0 for one that is not sending yet.
    pub id: u64,
    pub named: Named,
}

/// Everything a page shows of sending and taking.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Told {
    pub name: String,
    pub track: String,
    /// Whether it has room to send and is.
    pub sending: bool,
    /// The memory it goes through could not be had, or is full.
    pub shut: bool,
    pub taken_by: Vec<Named>,
    pub taken: Vec<Taken>,
    pub offered: Vec<Offered>,
}

// The board of a process that keeps to itself.
static ALONE: OnceLock<Arc<Board>> = OnceLock::new();

/// Keeps every instance in this process to this process from now on.
/// A test's own host calls it before it makes one: what a test sends
/// must never come out of a host someone has open.
pub fn alone() {
    ALONE.get_or_init(|| Arc::new(Board::own(16)));
}

/// Whether this process has been told to keep to itself.
pub(crate) fn is_alone() -> bool {
    ALONE.get().is_some()
}

#[derive(Default)]
struct Kept {
    // What it goes by, once it has been given one.
    id: u64,
    name: String,
    from: [(u64, Named); MOST_TAKEN],
    // Chosen by who it is, and waiting for it to begin.
    waits: [u64; MOST_TAKEN],
    // Last written on the board.
    said: Option<Named>,
    // Who each sidechain was last said to take from.
    took: [u64; MOST_TAKEN],
}

// Bands made for the runner and let go by it, both off its thread.
#[derive(Default)]
struct Swap {
    fresh: Option<Box<Bands>>,
    spent: Option<Box<Bands>>,
}

#[derive(Default)]
pub struct Sends {
    // Where the kit's own settings begin, and how many sidechains.
    first: AtomicU32,
    keys: AtomicU32,
    plugin: OnceLock<&'static str>,
    // Whether it may open the machine's memory: until a host's wrapper
    // says so nothing here does anything, which is how a test leaves
    // the machine alone.
    allowed: AtomicBool,
    board: OnceLock<Arc<Board>>,
    shut: AtomicBool,
    kept: Mutex<Kept>,
    uid: AtomicU64,
    // The room it sends from, counted from one; nought for none.
    slot: AtomicU32,
    ids: [AtomicU64; MOST_TAKEN],
    found: [AtomicU32; MOST_TAKEN],
    stands: [AtomicU32; MOST_TAKEN],
    late: [AtomicU32; MOST_TAKEN],
    // How late the plugin is itself, and what its bands are made for.
    behind: AtomicU32,
    // How late the plugin is with nothing held back for a sidechain.
    own: AtomicU32,
    // How the sidechains are waited for: whether it is rendering, the
    // longest block it is given, how long it now has to wait and how
    // long it has been found to have to, by a host that runs a sender
    // further behind than a block.
    renders: AtomicBool,
    block: AtomicU32,
    waits: AtomicU32,
    found_to_wait: AtomicU32,
    // How long it waited when it last asked to wait longer and what was
    // missing then, and whether that turned out to be no help.
    asked_at: AtomicU32,
    asked_for: AtomicU32,
    in_vain: AtomicBool,
    // How long its own sound is held back for those that wait for what
    // it sends, once that is sent.
    holds: AtomicU32,
    made_ms: AtomicU32,
    swap: Mutex<Swap>,
    hurry: AtomicBool,
}

// `made_ms` when no bands have been made.
const UNMADE: u32 = u32::MAX;

impl Sends {
    /// What the instance is, before anything else.
    pub(crate) fn know(&self, spec: &Spec) {
        self.first.store(spec.own as u32, Ordering::Relaxed);
        let keys = spec.keys.min(MOST_TAKEN as u32);
        self.keys.store(keys, Ordering::Relaxed);
        self.made_ms.store(UNMADE, Ordering::Relaxed);
        let _ = self.plugin.set(spec.info.name);
    }

    /// Lets it reach every other plugin of ours on this machine, or in
    /// this process alone where that was asked for (`alone`). From a
    /// host's wrapper and nowhere else.
    pub fn open(&self) {
        self.allowed.store(true, Ordering::Release);
    }

    /// Has it use `board` and no other.
    pub fn open_on(&self, board: Arc<Board>) {
        let _ = self.board.set(board);
    }

    fn board(&self) -> Option<&Arc<Board>> {
        self.board.get()
    }

    // The board, opened if it may be. Off the audio thread.
    fn reach(&self) -> Option<&Arc<Board>> {
        if self.board.get().is_none() && self.allowed.load(Ordering::Acquire) {
            let board = match ALONE.get() {
                Some(board) => Some(board.clone()),
                None => Board::machine().map(Arc::new),
            };
            match board {
                Some(board) => drop(self.board.set(board)),
                None => self.shut.store(true, Ordering::Relaxed),
            }
        }
        self.board.get()
    }

    /// Its room on the board, for the runner.
    fn slot(&self) -> Option<usize> {
        (self.slot.load(Ordering::Acquire) as usize).checked_sub(1)
    }

    fn at(&self, shared: &Shared, k: usize) -> f64 {
        let first = self.first.load(Ordering::Relaxed) as usize;
        shared.value(first + k).unwrap_or(0.0)
    }

    // The settings of the send as they stand, in their own terms.
    fn mix(at: impl Fn(usize) -> f64) -> BandMix {
        BandMix::read(|k| row(k, false, 0).plain(at(k)) as f32, MIX, BANDS)
    }

    /// Everything that is not for the audio thread: finds room and
    /// gives it back, says who this is, finds who it takes from, and
    /// makes the filters its bands need. Every so often, and at once
    /// when a project has been opened or a page has chosen.
    pub fn tend(&self, shared: &Shared) {
        self.hurry.store(false, Ordering::Release);
        let Ok(mut kept) = self.kept.lock() else {
            return;
        };
        let sends = self.at(shared, SEND) > 0.5 && !shared.scope().links.is_quiet();
        let keys = self.keys.load(Ordering::Relaxed) as usize;
        let takes = |k: usize| k < keys && self.at(shared, SEND_ROWS + k) > 0.5;
        let any = (0..keys).any(|k| takes(k) && (kept.from[k].0 != 0 || kept.waits[k] != 0));
        if !sends && !any && self.slot().is_none() && kept.took == [0; MOST_TAKEN] {
            return;
        }
        let Some(board) = self.reach() else {
            return;
        };
        let links = &shared.scope().links;
        let me = links.own();
        self.uid.store(me, Ordering::Relaxed);
        let named = Named {
            name: kept.name.clone(),
            track: links.track(),
            plugin: self.plugin.get().unwrap_or(&"").to_string(),
        };
        if sends {
            self.make_bands(shared);
            self.stay(board, &mut kept, me, &named);
        } else if let Some(slot) = self.slot() {
            self.slot.store(0, Ordering::Release);
            board.leave(slot, me);
        }
        let rate = shared.scope().rate();
        let wants = || self.wants(|k| self.at(shared, k), rate);
        self.look(board, &mut kept, me, &named, takes, wants);
        // Let go of first: a host that is told may start the plugin
        // again, which comes here, before it answers.
        drop(kept);
        if self.reckon(|k| self.at(shared, k), rate) {
            shared.scope().tell_later();
        }
    }

    /// How long what comes in has to be held back for each sidechain to
    /// be there, in frames.
    pub(crate) fn waits(&self) -> u32 {
        self.waits.load(Ordering::Acquire)
    }

    // Whether a sidechain that is sent is waited for at all.
    fn is_waiting(&self, at: impl Fn(usize) -> f64, rendering: bool) -> bool {
        let keys = self.keys.load(Ordering::Relaxed) as usize;
        if keys == 0 || !(0..keys).any(|k| at(SEND_ROWS + k) > 0.5) {
            return false;
        }
        let when = row(SEND_ROWS + keys, false, keys).plain(at(SEND_ROWS + keys));
        when >= if rendering { ALWAYS - 1.0 } else { ALWAYS }
    }

    /// How long what goes out has to be held back for those that wait
    /// for what is sent, in frames.
    pub(crate) fn holds(&self) -> u32 {
        self.holds.load(Ordering::Acquire)
    }

    /// What a new latency is told by besides the settings: whether
    /// anything is held back at all. How long is told by itself.
    pub(crate) fn holds_key(&self) -> u32 {
        ((self.holds() > 0) as u32) << 30
    }

    // Works out how long it has to wait and to hold back, and says
    // whether either is more than it was.
    fn reckon(&self, at: impl Fn(usize) -> f64, rate: f32) -> bool {
        let renders = self.renders.load(Ordering::Relaxed);
        if !self.is_waiting(&at, false) {
            self.ask_afresh();
        }
        let (waits, holds) = (self.needs(&at, rate, renders), self.owes(rate, renders));
        let longer = self.waits.swap(waits, Ordering::AcqRel) < waits;
        self.holds.swap(holds, Ordering::AcqRel) < holds || longer
    }

    // What it has the senders of its sidechains hold back: what it
    // waits, and what it is late by itself, since a host that makes up
    // for that by starting it sooner starts it that much further ahead
    // of them.
    fn wants(&self, at: impl Fn(usize) -> f64, rate: f32) -> Hold {
        let playing = match self.is_waiting(&at, false) {
            true => self.needs(&at, rate, false) + self.own.load(Ordering::Relaxed),
            false => 0,
        };
        Hold::of(playing, rate, self.is_waiting(&at, true))
    }

    // How long it has to hold back what goes out for those that take
    // what it sends.
    fn owes(&self, rate: f32, renders: bool) -> u32 {
        let (Some(board), Some(slot)) = (self.board(), self.slot()) else {
            return 0;
        };
        let wanted = board.wanted(slot);
        let most = match renders && wanted.rendering {
            true => ample(rate),
            false => 0,
        };
        wanted.frames(rate).max(most).min(LONGEST)
    }

    // From the audio thread: that what is taken has been `more` frames
    // late for a while, waited for as it is for `waits`. Asked for once,
    // and asked for again only if that brought it nearer: where the
    // host starts it as much sooner for every frame it waits, and the
    // sender is of a kind that cannot be asked, it never will.
    fn ask_longer(&self, waits: u32, more: u32) {
        if self.in_vain.load(Ordering::Relaxed) {
            return;
        }
        let from = self.asked_at.load(Ordering::Relaxed);
        if from > 0 && waits > from && more > self.asked_for.load(Ordering::Relaxed) / 2 {
            // It goes on waiting as long: the sender may yet be started
            // again by a host that takes its time.
            self.in_vain.store(true, Ordering::Relaxed);
            return;
        }
        self.asked_at.store(waits, Ordering::Relaxed);
        self.asked_for.store(more, Ordering::Relaxed);
        self.found_to_wait
            .fetch_max(waits + more, Ordering::Relaxed);
    }

    fn ask_afresh(&self) {
        self.asked_at.store(0, Ordering::Relaxed);
        self.in_vain.store(false, Ordering::Relaxed);
    }

    // How long it has to wait. A block, for a host that runs the sender
    // second, and as long as what is sent is late by its sender's own
    // doing.
    fn needs(&self, at: impl Fn(usize) -> f64, rate: f32, renders: bool) -> u32 {
        if !self.is_waiting(&at, renders) {
            return 0;
        }
        let needs = |k: usize| {
            let slot = (self.found[k].load(Ordering::Acquire) as usize).checked_sub(1)?;
            let (_, sent_at, late) = self.board()?.sent(slot);
            let step = Step::between(sent_at, rate)?;
            let more = if step.same { 0 } else { reach(step.by) + 1 };
            Some(step.ours(late as f64 + more as f64).ceil() as u32)
        };
        let keys = self.keys.load(Ordering::Relaxed) as usize;
        let sent = (0..keys).filter(|k| at(SEND_ROWS + k) > 0.5);
        let late = sent.filter_map(needs).max().unwrap_or(0);
        let least = if renders { ample(rate) } else { 0 };
        (self.block.load(Ordering::Relaxed) + late)
            .max(least)
            .max(self.found_to_wait.load(Ordering::Relaxed))
            .min(LONGEST)
    }

    // Has room on the board and says so again.
    fn stay(&self, board: &Board, kept: &mut Kept, me: u64, named: &Named) {
        let held = self.slot().filter(|slot| board.holds(*slot, me));
        let Some(slot) = held.or_else(|| {
            kept.said = None;
            board.claim(me)
        }) else {
            self.shut.store(true, Ordering::Relaxed);
            self.slot.store(0, Ordering::Release);
            return;
        };
        self.shut.store(false, Ordering::Relaxed);
        if let Some(id) = board.asked(slot) {
            kept.id = id;
        }
        if kept.id == 0 {
            kept.id = crate::link::fresh(slot ^ me as usize);
        }
        let changed = kept.said.as_ref() != Some(named);
        board.answer_to(
            slot,
            kept.id,
            changed.then_some(named),
            self.behind.load(Ordering::Relaxed),
        );
        kept.said = Some(named.clone());
        self.slot.store(slot as u32 + 1, Ordering::Release);
    }

    // Finds each sender it takes from, and has them know it does.
    fn look(
        &self,
        board: &Board,
        kept: &mut Kept,
        me: u64,
        named: &Named,
        takes: impl Fn(usize) -> bool,
        wants: impl Fn() -> Hold,
    ) {
        let keys = self.keys.load(Ordering::Relaxed) as usize;
        let all = match (0..keys).any(&takes) {
            true => board.senders(),
            false => Vec::new(),
        };
        let mut took = [0; MOST_TAKEN];
        for k in 0..keys {
            // One chosen before it was sending, and now it is.
            let come = all
                .iter()
                .find(|s| kept.waits[k] != 0 && s.owner == kept.waits[k]);
            if let Some(come) = come {
                kept.waits[k] = 0;
                kept.from[k] = (come.id, come.named.clone());
            }
            let (id, called) = &kept.from[k];
            let id = *id;
            let there = Board::best(&all, id, called).filter(|s| s.owner != me && !made::is(id));
            self.ids[k].store(id, Ordering::Relaxed);
            let slot = there.map_or(0, |s| s.slot as u32 + 1);
            self.found[k].store(slot, Ordering::Release);
            if let Some(named) = there.map(|s| s.named.clone()) {
                // The last it was called is how it is told from
                // another with its number.
                kept.from[k].1 = named;
            }
            // A sender is told of a taker's first sidechain from it:
            // which of several is not something it has a use for.
            if takes(k) && !made::is(id) && !took.contains(&id) {
                took[k] = id;
            }
        }
        let wants = wants();
        for (k, id) in took.iter().enumerate() {
            match *id {
                0 if kept.took[k] == 0 => {}
                0 => board.takes_nothing(seat(me, k)),
                id => board.takes(seat(me, k), id, named, wants),
            }
        }
        kept.took = took;
    }

    // Has bands ready of the latency the settings ask for.
    fn make_bands(&self, shared: &Shared) {
        let Ok(mut swap) = self.swap.lock() else {
            return;
        };
        swap.spent = None;
        let rate = shared.scope().rate();
        let mix = Self::mix(|k| self.at(shared, k));
        let ms = mix.latency_ms();
        // Not while one is being dragged: each is a few thousand taps.
        let held = shared.scope().is_held() && self.made_ms.load(Ordering::Relaxed) != UNMADE;
        if rate <= 0.0 || held || self.made_ms.load(Ordering::Relaxed) == ms {
            return;
        }
        let mut bands = Box::new(Bands::new(rate, ms));
        bands.start(mix);
        swap.fresh = Some(bands);
        self.made_ms.store(ms, Ordering::Relaxed);
    }

    // ---- what a project keeps of it

    /// What is to be saved, or nothing where nothing was ever set.
    pub fn save(&self, shared: &Shared) -> Option<Vec<u8>> {
        let mut kept = self.kept.lock().ok()?;
        // Saved before it was ever tended to: the number it will go by
        // is settled now, so it is the one the project holds.
        if kept.id == 0 && self.at(shared, SEND) > 0.5 {
            kept.id = crate::link::fresh(self as *const Self as usize);
        }
        let mut lines = Vec::new();
        if kept.id != 0 {
            lines.push(format!("id\t{}", kept.id));
        }
        if !kept.name.is_empty() {
            lines.push(format!("name\t{}", kept.name));
        }
        for (k, (id, named)) in kept.from.iter().enumerate() {
            if *id != 0 {
                let Named {
                    name,
                    track,
                    plugin,
                } = named;
                lines.push(format!("from\t{k}\t{id}\t{name}\t{track}\t{plugin}"));
            }
        }
        (!lines.is_empty()).then(|| lines.join("\n").into_bytes())
    }

    /// Puts back what was saved: with nothing, as new.
    pub fn load(&self, saved: Option<&[u8]>) {
        let text = String::from_utf8_lossy(saved.unwrap_or(&[]));
        let mut kept = Kept::default();
        for line in text.lines() {
            let mut parts = line.split('\t');
            match (parts.next(), parts.next()) {
                (Some("id"), Some(id)) => kept.id = id.parse().unwrap_or(0),
                (Some("name"), Some(name)) => kept.name = tidy(name),
                (Some("from"), Some(k)) => {
                    let id = parts.next().and_then(|id| id.parse().ok());
                    let slot = k.parse().ok().and_then(|k: usize| kept.from.get_mut(k));
                    if let (Some(slot), Some(id)) = (slot, id) {
                        let mut next = || parts.next().unwrap_or("").to_string();
                        let named = Named {
                            name: next(),
                            track: next(),
                            plugin: next(),
                        };
                        *slot = (id, named);
                    }
                }
                _ => {}
            }
        }
        if let Ok(mut now) = self.kept.lock() {
            kept.took = now.took;
            *now = kept;
        }
    }

    // ---- what a page does and is told

    /// The number it is known by from now on, given one now if it had
    /// none, and what a person has called it. A project keeps both.
    pub(crate) fn known(&self) -> (u64, String) {
        let Ok(mut kept) = self.kept.lock() else {
            return (0, String::new());
        };
        if kept.id == 0 {
            kept.id = crate::link::fresh(self as *const Self as usize);
        }
        (kept.id, kept.name.clone())
    }

    /// The same, for one that may have no number yet.
    pub fn called(&self) -> (u64, String) {
        self.kept
            .lock()
            .map_or((0, String::new()), |kept| (kept.id, kept.name.clone()))
    }

    /// Calls this instance `name` from now on, or with nothing what it
    /// is called anyway.
    pub fn call(&self, name: &str) {
        if let Ok(mut kept) = self.kept.lock() {
            kept.name = tidy(name);
        }
        self.hurry.store(true, Ordering::Release);
    }

    /// Has sidechain `k` take from the instance `owner`, which is asked
    /// to send if it does not yet. With 0, from none.
    pub fn choose(&self, k: usize, owner: u64, links: &Links) {
        if k >= self.keys.load(Ordering::Relaxed) as usize {
            return;
        }
        // Not a plugin: made here, of the tempo or of what is played.
        if let Some(called) = made::called(owner) {
            let Ok(mut kept) = self.kept.lock() else {
                return;
            };
            let name = Named {
                name: called,
                ..Named::default()
            };
            (kept.waits[k], kept.from[k]) = (0, (owner, name));
            self.found_to_wait.store(0, Ordering::Relaxed);
            self.ask_afresh();
            self.found[k].store(0, Ordering::Release);
            self.ids[k].store(owner, Ordering::Release);
            self.hurry.store(true, Ordering::Release);
            return;
        }
        let Some(board) = self.reach() else {
            return;
        };
        let all = board.senders();
        let Ok(mut kept) = self.kept.lock() else {
            return;
        };
        kept.waits[k] = 0;
        self.found_to_wait.store(0, Ordering::Relaxed);
        self.ask_afresh();
        let sender = all.iter().find(|s| s.owner == owner && owner != 0);
        match sender {
            None if owner == 0 => kept.from[k] = (0, Named::default()),
            // It is known by who it is until it has a number.
            None => {
                kept.from[k] = (0, Named::default());
                kept.waits[k] = owner;
                links.have_send(owner);
            }
            Some(sender) => {
                let others = all.iter().filter(|s| s.id == sender.id).count() > 1;
                let first = Board::best(&all, sender.id, &sender.named);
                let id = match others && first.is_some_and(|s| s.owner != owner) {
                    // Two answer to one number and this is not the one
                    // that would be found by it: it is given its own.
                    true => {
                        let id = crate::link::fresh(sender.slot ^ now_ms() as usize);
                        board.ask(sender.slot, id);
                        id
                    }
                    false => sender.id,
                };
                kept.from[k] = (id, sender.named.clone());
            }
        }
        self.ids[k].store(kept.from[k].0, Ordering::Relaxed);
        self.found[k].store(0, Ordering::Release);
        self.hurry.store(true, Ordering::Release);
    }

    /// Whether something waits to be tended to at once.
    pub fn hurried(&self) -> bool {
        self.hurry.load(Ordering::Acquire)
    }

    /// Everything there is to show, for a page that is open.
    pub fn told(&self, links: &Links) -> Told {
        let keys = self.keys.load(Ordering::Relaxed) as usize;
        let board = match keys > 0 || self.slot().is_some() {
            true => self.reach(),
            false => None,
        };
        let all = board.map_or(Vec::new(), |board| board.senders());
        let me = self.uid.load(Ordering::Relaxed);
        let Ok(kept) = self.kept.lock() else {
            return Told::default();
        };
        let peers = links.peers();
        let taken = (0..keys).map(|k| {
            let (id, named) = kept.from[k].clone();
            let found = self.found[k].load(Ordering::Relaxed) > 0;
            let here = all.iter().find(|s| id != 0 && s.id == id);
            let made = made::is(id);
            Taken {
                owner: match made {
                    true => id,
                    false => here.map_or(kept.waits[k], |s| s.owner),
                },
                id,
                named,
                stands: match (id, found || made) {
                    (0, _) if kept.waits[k] == 0 => Stands::Unset,
                    (0, _) | (_, false) => Stands::Away,
                    _ => match Stands::of(self.stands[k].load(Ordering::Relaxed)) {
                        Stands::Unset | Stands::Away => Stands::Quiet,
                        stands => stands,
                    },
                },
                late: self.late[k].load(Ordering::Relaxed),
            }
        });
        // Whoever is sending, then whoever could be.
        let sending = all.iter().filter(|s| s.owner != me).map(|s| Offered {
            owner: s.owner,
            id: s.id,
            named: s.named.clone(),
        });
        let could = peers
            .iter()
            .filter(|p| p.keys.iter().any(|(key, _)| key == SEND_KEY))
            .filter(|p| all.iter().all(|s| s.owner != p.uid))
            .map(|p| Offered {
                owner: p.uid,
                id: 0,
                named: Named {
                    name: String::new(),
                    track: p.track.clone(),
                    plugin: p.name.clone(),
                },
            });
        Told {
            name: kept.name.clone(),
            track: links.track(),
            sending: self.slot().is_some(),
            shut: self.shut.load(Ordering::Relaxed),
            taken_by: board.map_or(Vec::new(), |board| match self.slot() {
                Some(_) => board.taken_by(kept.id),
                None => Vec::new(),
            }),
            taken: taken.collect(),
            offered: match keys {
                0 => Vec::new(),
                _ => sending.chain(could).collect(),
            },
        }
    }
}

impl Drop for Sends {
    fn drop(&mut self) {
        let me = *self.uid.get_mut();
        if let Some(board) = self.board.get() {
            if let Some(slot) = self.slot() {
                board.leave(slot, me);
            }
            for k in 0..*self.keys.get_mut() as usize {
                board.takes_nothing(seat(me, k));
            }
        }
    }
}

// A name on one line and no longer than there is room for.
pub(crate) fn tidy(name: &str) -> String {
    let name = name.replace(char::is_control, " ");
    let name = name.trim();
    let end = (0..=name.len().min(crate::board::NAME))
        .rev()
        .find(|&n| name.is_char_boundary(n))
        .unwrap_or(0);
    name[..end].trim_end().to_string()
}

// ---- the runner's part

// How long the send takes to come and go, in seconds.
const FADE_SECONDS: f32 = 0.005;
// Over how long what is taken is watched for being later than it need.
const WATCHED_SECONDS: f32 = 10.0;

/// What the runner sends and takes with.
pub(crate) struct Post {
    first: usize,
    // A plugin that only sends has nothing to mix the sound with.
    sender: bool,
    bypass: Option<usize>,
    rate: f32,
    bands: Option<Box<Bands>>,
    // How far in the send is, and how loud.
    on: f32,
    gain: f32,
    fade: f32,
    room: [Vec<f32>; 2],
    takes: Vec<Taking>,
    // How loud each is taken now, and none before it has been.
    levels: [Option<f32>; MOST_TAKEN],
    // For what is sent at another rate.
    recast: Recast,
}

impl Post {
    pub fn new(spec: &Spec, rate: f32, max: usize) -> Self {
        Self {
            first: spec.own,
            sender: spec.sender,
            bypass: spec.params.iter().position(Param::is_bypass),
            rate,
            bands: None,
            on: 0.0,
            gain: 1.0,
            fade: 1.0 / (FADE_SECONDS * rate).max(1.0),
            room: std::array::from_fn(|_| vec![0.0; max]),
            takes: (0..spec.keys.min(MOST_TAKEN as u32))
                .map(|_| Taking::new(rate))
                .collect(),
            levels: [None; MOST_TAKEN],
            recast: Recast::new(),
        }
    }

    /// Off the audio thread: how long what comes in has to be held back
    /// for its sidechains, with the settings as they are, and what goes
    /// out for those that take what it sends. `own` is how late the
    /// plugin is without either.
    pub fn reckon(
        &mut self,
        params: &[f64],
        rendering: bool,
        block: usize,
        own: u32,
        sends: &Sends,
    ) -> (u32, u32) {
        sends.own.store(own, Ordering::Relaxed);
        sends.renders.store(rendering, Ordering::Relaxed);
        sends.block.store(block as u32, Ordering::Relaxed);
        sends.reckon(|k| self.at(params, k), self.rate);
        // Held back by another length, how far behind the song each has
        // had to fall is found out again.
        self.takes.iter_mut().for_each(|taking| taking.slot = None);
        (sends.waits(), sends.holds())
    }

    pub fn is_waiting(&self, params: &[f64], rendering: bool, sends: &Sends) -> bool {
        sends.is_waiting(|k| self.at(params, k), rendering)
    }

    fn at(&self, params: &[f64], k: usize) -> f64 {
        params.get(self.first + k).copied().unwrap_or(0.0)
    }

    /// Off the audio thread: makes at once what the settings need, so
    /// a render that starts now has it from its first sample.
    pub fn settle(&mut self, params: &[f64], late: u32, sends: &Sends) {
        let at = |k: usize| params.get(self.first + k).copied().unwrap_or(0.0);
        sends.behind.store(late, Ordering::Relaxed);
        if at(SEND) <= 0.5 {
            self.bands = None;
            sends.made_ms.store(UNMADE, Ordering::Relaxed);
            return;
        }
        let mix = Sends::mix(at);
        let mut bands = Box::new(Bands::new(self.rate, mix.latency_ms()));
        bands.start(mix);
        let late = late + bands.delay() as u32;
        sends.behind.store(late, Ordering::Relaxed);
        self.bands = Some(bands);
        sends.made_ms.store(mix.latency_ms(), Ordering::Relaxed);
        if let Ok(mut swap) = sends.swap.lock() {
            *swap = Swap::default();
        }
    }

    /// Puts what was sent where the host's sidechain is, for each that
    /// is set to it. `keys` are the sidechains' channels, `width` each,
    /// and `waits` how long the plugin's own sound is being held back,
    /// which is what `place` and `played` are of.
    #[allow(clippy::too_many_arguments)]
    pub fn take(
        &mut self,
        n: usize,
        at: Option<i64>,
        params: &[f64],
        keys: &mut [Vec<f32>],
        width: usize,
        waits: usize,
        sends: &Sends,
        place: &Transport,
        played: &[Event],
    ) {
        let inputs = keys.chunks_mut(width.max(1));
        let here = Here {
            rate: self.rate,
            at,
            n,
            waits,
            recast: &self.recast,
        };
        for (k, (taking, into)) in self.takes.iter_mut().zip(inputs).enumerate() {
            let on = params.get(self.first + SEND_ROWS + k).copied();
            if on.unwrap_or(0.0) <= 0.5 {
                taking.slot = None;
                continue;
            }
            let id = sends.ids[k].load(Ordering::Relaxed);
            let found = (sends.found[k].load(Ordering::Acquire) as usize).checked_sub(1);
            into.iter_mut().for_each(|buf| buf[..n].fill(0.0));
            if made::is(id) {
                taking.slot = None;
                let stands = match taking.maker.fill(id, n, place, played, into) {
                    true => Stands::Taking,
                    false => Stands::Quiet,
                };
                sends.stands[k].store(stands as u32, Ordering::Relaxed);
                sends.late[k].store(0, Ordering::Relaxed);
                continue;
            }
            taking.maker.rest();
            let slot = sends.board().and_then(|board| {
                let there = found.filter(|slot| board.answers(*slot, id));
                Some((board, there.or_else(|| board.glance(id))?))
            });
            // Never its own.
            let Some((board, slot)) = slot.filter(|(_, slot)| Some(*slot) != sends.slot()) else {
                taking.slot = None;
                sends.stands[k].store(Stands::Away as u32, Ordering::Relaxed);
                continue;
            };
            let stands = taking.take(board, slot, &here, into);
            if let Some(more) = taking.is_missing(waits) {
                sends.ask_longer(waits as u32, more);
            }
            sends.stands[k].store(stands as u32, Ordering::Relaxed);
            sends.late[k].store(taking.behind, Ordering::Relaxed);
        }
    }

    /// Makes each sidechain as loud as it is set to be taken, wherever
    /// it came from. A change is a straight line over the block, and at
    /// 0 dB nothing is touched.
    pub fn level(&mut self, n: usize, params: &[f64], keys: &mut [Vec<f32>], width: usize) {
        let taken = self.takes.len();
        let first = SEND_ROWS + taken + 1;
        for (k, into) in keys.chunks_mut(width.max(1)).enumerate() {
            let at = params.get(self.first + first + k);
            let (Some(&norm), Some(now)) = (at, self.levels.get_mut(k)) else {
                return;
            };
            let to = db_to_gain(row(first + k, false, taken).plain(norm) as f32);
            let from = now.replace(to).unwrap_or(to);
            if from == 1.0 && to == 1.0 {
                continue;
            }
            let step = (to - from) / n as f32;
            for buf in into {
                for (i, x) in buf[..n].iter_mut().enumerate() {
                    *x *= from + step * (i + 1) as f32;
                }
            }
        }
    }

    /// Sends a block: `ins` as it came in, held back as long as the
    /// plugin is late, and `outs` as it goes out.
    #[allow(clippy::too_many_arguments)]
    pub fn send(
        &mut self,
        n: usize,
        at: Option<i64>,
        params: &[f64],
        ins: &[Vec<f32>],
        outs: &[Vec<f32>],
        late: u32,
        sends: &Sends,
    ) {
        let first = self.first;
        let of = |k: usize| params.get(first + k).copied().unwrap_or(0.0);
        // One that only sends sends nothing while it is bypassed.
        let resting = self.sender
            && self
                .bypass
                .is_some_and(|k| params.get(k).is_some_and(|on| *on > 0.5));
        let wanted = of(SEND) > 0.5 && !resting;
        if !wanted && self.on == 0.0 {
            return;
        }
        let (Some(board), Some(slot)) = (sends.board(), sends.slot()) else {
            self.on = 0.0;
            return;
        };
        // Bands of another latency are waiting: out, then changed, then
        // in again, so what is sent never jumps.
        let mut swap = sends.swap.try_lock().ok();
        let waiting = swap.as_ref().is_some_and(|swap| swap.fresh.is_some());
        if let Some(swap) = swap.as_mut()
            && waiting
            && (self.on == 0.0 || self.bands.is_none())
        {
            self.on = 0.0;
            swap.spent = std::mem::replace(&mut self.bands, swap.fresh.take());
        }
        let waiting = swap.is_some_and(|swap| swap.fresh.is_some());
        let Some(bands) = self.bands.as_mut() else {
            return;
        };
        sends
            .behind
            .store(late + bands.delay() as u32, Ordering::Relaxed);
        bands.tend(Sends::mix(of));
        let to = if wanted && !waiting { 1.0 } else { 0.0 };
        let gain = db_to_gain(row(LEVEL, false, 0).plain(of(LEVEL)) as f32);
        let lead = (gain - self.gain) / n.max(1) as f32;
        for i in 0..n {
            self.on = match self.on < to {
                true => (self.on + self.fade).min(to),
                false => (self.on - self.fade).max(to),
            };
            self.gain += lead;
            for (ch, room) in self.room.iter_mut().enumerate() {
                let of = |bufs: &[Vec<f32>]| bufs.get(ch).or(bufs.last()).map_or(0.0, |b| b[i]);
                let dry = if self.sender { 0.0 } else { of(ins) };
                room[i] = bands.next(ch, dry, of(outs)) * self.on * self.gain;
            }
        }
        self.gain = gain;
        let [l, r] = &self.room;
        board.send(slot, self.rate, at, [&l[..n], &r[..n]]);
    }
}

// How a sender's samples go by against a taker's.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Step {
    // How many of its to one of ours, and whether that is one.
    by: f64,
    same: bool,
}

impl Step {
    // Nothing for a rate that is no rate, or too far from ours.
    fn between(sent_at: f32, rate: f32) -> Option<Self> {
        let by = f64::from(sent_at) / f64::from(rate);
        (0.125..=8.0).contains(&by).then_some(Self {
            by,
            same: sent_at == rate,
        })
    }

    // So many of its frames, in ours.
    fn ours(self, frames: f64) -> f64 {
        frames / self.by
    }
}

// The block a sidechain is taken for.
struct Here<'a> {
    rate: f32,
    // Where the song stands, if it is playing.
    at: Option<i64>,
    n: usize,
    // How long the plugin's own sound is being held back.
    waits: usize,
    recast: &'a Recast,
}

// What a sender has said when a block begins.
struct Sent {
    head: u64,
    // How long after now what it sends may be read, in its frames: as
    // long as the plugin's own sound is held back, less what the sender
    // is late already.
    hold: f64,
    // The same in ours, with how late the sender is taken off: how late
    // it all is, before anything here makes it later.
    late: f64,
    step: Step,
}

// How much is kept in hand from a sender on another clock, past what
// the two working in blocks takes.
const IN_HAND: f64 = 64.0;
// How much faster or slower it is read at most to keep that, as a part
// of one: under two hundredths of a semitone.
const MOST_BENT: f64 = 1e-3;
// How often that is thought about again, in seconds, and how much of
// what it is off by is made up in one.
const THINKS: f32 = 0.5;
const MAKES_UP: f64 = 0.5;
// How long it has to have gone on needing to wait longer before the
// host is asked for it.
const SURE: f32 = 2.0;

// The taking of one sidechain.
struct Taking {
    slot: Option<usize>,
    by: f64,
    // Whether the song has ever said where it was: then the two are in
    // one host, on one clock, whatever program each is in.
    kin: bool,
    // The next of what was sent to be read, where the song does not
    // say which that is, and how far past it.
    next: u64,
    part: f64,
    // How far behind the song it has had to fall.
    lag: u64,
    // How much had been sent when it last fell behind, and last block.
    fell: u64,
    seen: u64,
    // The least that was left over after a block, and over how many
    // frames that has been watched.
    spare: u64,
    watched: u64,
    watch: u64,
    sure: u64,
    // Whether it has caught up with a sender that it waits for.
    caught: bool,
    drift: Drift,
    // For the page: how late it all is.
    behind: u32,
    // For one that is made here and not sent.
    maker: Maker,
}

// Keeping up with a sender whose clock is not ours.
#[derive(Debug, Clone, Copy)]
struct Drift {
    // Waiting for more to come, to begin a little behind it.
    waits: bool,
    // The most that came between two blocks.
    most: f64,
    // The least there was in hand lately, and over how many frames.
    least: f64,
    over: u64,
    // How much faster than its rate it is read.
    bend: f64,
}

impl Drift {
    const NEW: Self = Self {
        waits: true,
        most: 0.0,
        least: f64::INFINITY,
        over: 0,
        bend: 0.0,
    };
}

impl Taking {
    fn new(rate: f32) -> Self {
        Self {
            slot: None,
            by: 1.0,
            kin: false,
            next: 0,
            part: 0.0,
            lag: 0,
            fell: u64::MAX,
            seen: 0,
            spare: u64::MAX,
            watched: 0,
            watch: (WATCHED_SECONDS * rate) as u64,
            sure: (SURE * rate) as u64,
            caught: false,
            drift: Drift::NEW,
            behind: 0,
            maker: Maker::new(rate),
        }
    }

    fn take(&mut self, board: &Board, slot: usize, here: &Here, into: &mut [Vec<f32>]) -> Stands {
        let (head, sent_at, late) = board.sent(slot);
        if head == 0 {
            self.slot = None;
            return Stands::Quiet;
        }
        let Some(step) = Step::between(sent_at, here.rate) else {
            self.slot = None;
            return Stands::Apart;
        };
        let (n, waits) = (here.n as u64, here.waits as f64);
        let hold = (waits - step.ours(f64::from(late))).max(0.0);
        let sent = Sent {
            head,
            hold: hold * step.by,
            late: step.ours(f64::from(late)) + hold - waits,
            step,
        };
        if self.slot != Some(slot) || head < self.next || self.by != step.by {
            // A new one, or the same room with another in it.
            *self = Self {
                next: head.saturating_sub(n + sent.hold as u64),
                slot: Some(slot),
                by: step.by,
                seen: head,
                // What it takes to read between two is not a fall.
                lag: match step.same {
                    true => 0,
                    false => (reach(step.by) + 1).saturating_sub(sent.hold as u64),
                },
                ..Self::new(here.rate)
            };
        }
        // Where the song stands, by the sender's count of it.
        let place = here.at.map(|at| at as f64 * step.by);
        let song = place.and_then(|place| {
            let count = board.when(slot, place.floor() as i64)?;
            Some(count as f64 + place - place.floor())
        });
        self.kin |= song.is_some();
        let steady = step.same && (self.kin || board.is_near(slot));
        let there = match (song, steady) {
            (None, false) => self.follow(board, slot, &sent, here, into),
            _ => self.line_up(board, slot, &sent, song, here, into),
        };
        let still = head == self.seen;
        self.seen = head;
        match still && there == 0 {
            true => Stands::Quiet,
            false => Stands::Taking,
        }
    }

    // Reads `n` frames from `from` on, `by` at a time, as far as what
    // has been sent goes: how many that was.
    fn read(
        board: &Board,
        slot: usize,
        (from, by): (f64, f64),
        head: u64,
        here: &Here,
        into: &mut [Vec<f32>],
    ) -> u64 {
        let ends = head as f64 - (reach(by) + 1) as f64;
        let there = ((ends - from) / by + 1.0).floor().clamp(0.0, here.n as f64);
        let of = |count: u64| {
            let mut frame = [0.0; 2];
            board.read(slot, count, 1, |_, x| frame = x);
            frame
        };
        for i in 0..there as usize {
            put(into, i, here.recast.read(from + i as f64 * by, by, of));
        }
        there as u64
    }

    // By the song, or where it does not play from where it was, for a
    // sender on the same clock.
    fn line_up(
        &mut self,
        board: &Board,
        slot: usize,
        sent: &Sent,
        song: Option<f64>,
        here: &Here,
        into: &mut [Vec<f32>],
    ) -> u64 {
        let (n, head, by) = (here.n as u64, sent.head, sent.step.by);
        let from = match song {
            Some(count) => (count - sent.hold - self.lag as f64).max(0.0),
            None => self.next as f64 + self.part,
        };
        // Too far back to be there still, or to be worth hearing.
        let from = match head as f64 - from > RING as f64 / 2.0 {
            true => {
                self.lag = 0;
                head.saturating_sub((n as f64 * by) as u64 + sent.hold as u64) as f64
            }
            false => from,
        };
        // How far what is read of it goes, and what of that is there.
        let (ends, there) = match sent.step.same {
            true => {
                let from = from as u64;
                let there = head.saturating_sub(from).min(n);
                board.read(slot, from, there as usize, |i, frame| put(into, i, frame));
                (from + n, there)
            }
            false => {
                let there = Self::read(board, slot, (from, by), head, here, into);
                let last = from + (n - 1) as f64 * by;
                (last.floor() as u64 + reach(by) + 1, there)
            }
        };
        let missing = ends.saturating_sub(head);
        if missing > 0 && self.fell != head {
            // It has not got this far yet. From the next block on this
            // is read that much later, and nothing is missing. One that
            // has stopped altogether is not fallen behind for again.
            self.fell = head;
            if song.is_some() {
                self.lag = (self.lag + missing).min(RING as u64 / 4);
            }
        }
        // Never past what has been sent, which is how one that has begun
        // again is told: a host may be blocks ahead of its sender.
        let next = (from + there as f64 * by).min(head as f64);
        (self.next, self.part) = (next as u64, next.fract());
        // Later than it has had to be for a good while: caught up.
        self.spare = self.spare.min(head.saturating_sub(ends));
        self.watched += n;
        // The two are started again a moment apart when either asks for
        // it, and how they stood in between says nothing.
        let half = self.sure / 2;
        if !self.caught && self.watched >= half && self.watched - n < half {
            self.spare = u64::MAX;
        }
        // What it fell behind by before the sender began to hold back is
        // made up at once: it is waited for so as to be on time.
        let catches = !self.caught
            && here.waits > 0
            && (1..=self.spare).contains(&self.lag)
            && self.watched >= self.sure;
        self.caught |= catches;
        if missing > 0 {
            (self.spare, self.watched) = (u64::MAX, 0);
        } else if self.watched >= self.watch || catches {
            match song {
                Some(_) => self.lag -= self.lag.min(self.spare),
                // What is held back is meant to be there.
                None => self.next += self.spare.saturating_sub(sent.hold as u64),
            }
            (self.spare, self.watched) = (u64::MAX, 0);
        }
        let behind = match song {
            Some(_) => sent.step.ours(self.lag as f64),
            None => 0.0,
        };
        self.behind = (sent.late + behind).round().max(0.0) as u32;
        there
    }

    // From a sender on a clock of its own, or at another rate with no
    // song to say where it is: from a little behind what comes, a hair
    // faster or slower as that runs out or piles up, so the two may go
    // on for as long as they like.
    fn follow(
        &mut self,
        board: &Board,
        slot: usize,
        sent: &Sent,
        here: &Here,
        into: &mut [Vec<f32>],
    ) -> u64 {
        let (n, head) = (here.n as f64, sent.head);
        let came = head.saturating_sub(self.seen) as f64;
        let edge = (reach(sent.step.by) + 1) as f64;
        if came < RING as f64 / 4.0 {
            self.drift.most = self.drift.most.max(came);
        }
        let most = self.drift.most.max(n * sent.step.by);
        // As the two slip past one another a whole block of ours can go
        // by with nothing more come, and it is not seen coming.
        let wanted = most + n * sent.step.by + IN_HAND + sent.hold;
        if self.drift.waits {
            let from = head as f64 - n * sent.step.by - edge - wanted;
            if came == 0.0 || from < 0.0 {
                return 0;
            }
            (self.next, self.part) = (from as u64, from.fract());
            self.drift = Drift {
                waits: false,
                most: self.drift.most,
                ..Drift::NEW
            };
        }
        let by = sent.step.by * (1.0 + self.drift.bend);
        let from = self.next as f64 + self.part;
        let there = Self::read(board, slot, (from, by), head, here, into);
        let next = from + there as f64 * by;
        (self.next, self.part) = (next as u64, next.fract());
        let left = head as f64 - next - edge;
        // Run dry, or so far behind that it would never catch up.
        self.drift.waits = there < here.n as u64 || left > wanted + RING as f64 / 8.0;
        self.drift.least = self.drift.least.min(left);
        self.drift.over += here.n as u64;
        if self.drift.over as f32 >= THINKS * here.rate {
            // Left alone while there is as much in hand as there has to
            // be and no more than one that sends in long blocks leaves.
            let over = self.drift.least - wanted;
            let off = over.max(0.0) + (over + most).min(0.0);
            let a_second = f64::from(here.rate) * sent.step.by;
            self.drift.bend = (off * MAKES_UP / a_second).clamp(-MOST_BENT, MOST_BENT);
            (self.drift.least, self.drift.over) = (f64::INFINITY, 0);
        }
        let behind = sent.step.ours(wanted - sent.hold + edge);
        self.behind = (sent.late + behind).round().max(0.0) as u32;
        there
    }

    // How late this is, where the plugin's sound is held back for it and
    // that has not been long enough for some while.
    fn is_missing(&self, waits: usize) -> Option<u32> {
        let sure = waits > 0 && self.watched >= self.sure;
        let more = self.lag.saturating_sub(self.spare);
        (sure && more > 0).then(|| (more as f64 / self.by).ceil() as u32)
    }
}

// One frame into a sidechain, which may have one channel.
fn put(into: &mut [Vec<f32>], i: usize, [l, r]: [f32; 2]) {
    match into {
        [one] => one[i] = 0.5 * (l + r),
        [left, right, ..] => (left[i], right[i]) = (l, r),
        [] => {}
    }
}

/// Takes the kit's own part out of what a project held, so a plugin is
/// handed only what it put.
pub(crate) fn part_of(parts: &mut Parts) -> Option<Vec<u8>> {
    let mine = parts.get(PART).map(<[u8]>::to_vec);
    parts.remove(PART);
    mine
}

pub(crate) fn where_it_stands(transport: &Transport) -> Option<i64> {
    transport.sample.filter(|_| transport.playing)
}

#[cfg(test)]
mod tests {
    use super::*;

    // A taker of `slot`, given a block at a time.
    struct Hears {
        taking: Taking,
        recast: Recast,
        into: [Vec<f32>; 2],
    }

    impl Hears {
        fn new(rate: f32, n: usize) -> Self {
            Self {
                taking: Taking::new(rate),
                recast: Recast::new(),
                into: std::array::from_fn(|_| vec![0.0; n]),
            }
        }

        fn block(&mut self, board: &Board, slot: usize, rate: f32) -> Stands {
            self.into.iter_mut().for_each(|buf| buf.fill(0.0));
            let here = Here {
                rate,
                at: None,
                n: self.into[0].len(),
                waits: 0,
                recast: &self.recast,
            };
            self.taking.take(board, slot, &here, &mut self.into)
        }
    }

    // Two programs, each on a device of its own: both say 48 kHz and
    // neither is quite right. For a minute, so whichever is slow would
    // be blocks behind by the end.
    #[test]
    fn two_clocks_that_drift_apart_are_kept_together_with_no_gap() {
        let (rate, hz) = (48_000.0f32, 997.0f64);
        let turn = std::f64::consts::TAU * hz / f64::from(rate);
        for (fast, sends, takes) in [
            (150e-6, 512, 256),
            (-150e-6, 512, 256),
            (300e-6, 256, 1024),
            (-300e-6, 64, 64),
            (0.0, 480, 512),
        ] {
            let board = Board::own_elsewhere(1);
            let slot = board.claim(1).expect("room");
            let mut hears = Hears::new(rate, takes);
            let (mut sent, mut took) = (0usize, 0usize);
            let mut last = [0.0f64; 2];
            let mut worst = 0.0f64;
            while took < rate as usize * 60 {
                let now = (took + takes) as f64 * (1.0 + fast);
                while ((sent + sends) as f64) < now {
                    let block: Vec<f32> = (sent..sent + sends)
                        .map(|i| (i as f64 * turn).sin() as f32)
                        .collect();
                    board.send(slot, rate, None, [&block, &block]);
                    sent += sends;
                }
                hears.block(&board, slot, rate);
                for x in &hears.into[0] {
                    // Nought for a sine of that pitch and nothing else,
                    // however loud and wherever it has got to.
                    let x = f64::from(*x);
                    if took > rate as usize {
                        let off = x - 2.0 * turn.cos() * last[1] + last[0];
                        worst = worst.max(off.abs());
                    }
                    last = [last[1], x];
                    took += 1;
                }
            }
            assert!(
                worst < 1e-3,
                "{fast} fast, {sends} into {takes}: a jump of {worst}"
            );
        }
    }

    #[test]
    fn one_on_another_clock_that_stops_is_silent_and_is_heard_when_it_goes_on() {
        let rate = 48_000.0;
        let board = Board::own_elsewhere(1);
        let slot = board.claim(1).expect("room");
        let mut hears = Hears::new(rate, 128);
        for turn in 0..3 {
            for _ in 0..200 {
                board.send(slot, rate, None, [&[0.5; 128], &[0.5; 128]]);
                hears.block(&board, slot, rate);
            }
            assert!((hears.into[0][60] - 0.5).abs() < 1e-3, "turn {turn}");
            for _ in 0..200 {
                hears.block(&board, slot, rate);
            }
            assert_eq!(hears.into[0], vec![0.0; 128], "turn {turn}");
            assert_eq!(hears.block(&board, slot, rate), Stands::Quiet);
        }
    }

    #[test]
    fn a_rate_that_is_none_is_said_to_be_apart() {
        let board = Board::own(1);
        let slot = board.claim(1).expect("room");
        for rate in [0.0, f32::NAN, 1.0, 1e9] {
            board.send(slot, rate, None, [&[0.5; 64], &[0.5; 64]]);
            let mut hears = Hears::new(48_000.0, 64);
            assert_eq!(hears.block(&board, slot, 48_000.0), Stands::Apart, "{rate}");
        }
    }
}
