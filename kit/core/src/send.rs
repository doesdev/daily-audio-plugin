//! Sound sent from one plugin of ours to another, as a sidechain
//! (`docs/decisions/0017-sound-sent-from-plugin-to-plugin.md`).
//!
//! `Sends` is one instance's part in it off the audio thread: what it
//! is called, which sender it takes from, and the room it has on the
//! board. `Post` is the runner's: it mixes what the plugin was given
//! and what it made and sends that, and puts what another sent where
//! the host's sidechain would be.

pub use crate::board::Named;
use crate::board::{Board, now_ms};
use crate::level::db_to_gain;
use crate::{Links, Param, Parts, Shared, Spec, Transport, param};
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

/// The key of the switch that has a plugin send.
pub const SEND_KEY: &str = "send";
/// The keys of the choices of where each sidechain comes from.
pub const SENT_KEYS: [&str; MOST_TAKEN] = ["key_sent", "key_sent_2", "key_sent_3", "key_sent_4"];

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
/// sender and nothing else or for any other.
pub(crate) const fn row(k: usize, sender: bool) -> Param {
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
    /// It is at another sample rate.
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
    took: Option<(u64, Named)>,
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
        BandMix::read(|k| row(k, false).plain(at(k)) as f32, MIX, BANDS)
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
        if !sends && !any && self.slot().is_none() && kept.took.is_none() {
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
        self.look(board, &mut kept, me, &named, takes);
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
    ) {
        let keys = self.keys.load(Ordering::Relaxed) as usize;
        let all = match (0..keys).any(&takes) {
            true => board.senders(),
            false => Vec::new(),
        };
        let mut from = 0;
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
            let there = Board::best(&all, id, called).filter(|s| s.owner != me);
            self.ids[k].store(id, Ordering::Relaxed);
            let slot = there.map_or(0, |s| s.slot as u32 + 1);
            self.found[k].store(slot, Ordering::Release);
            if let Some(named) = there.map(|s| s.named.clone()) {
                // The last it was called is how it is told from
                // another with its number.
                kept.from[k].1 = named;
            }
            if takes(k) && id != 0 && from == 0 {
                from = id;
            }
        }
        // A sender is told of a taker's first sidechain from it: which
        // of several is not something it has a use for.
        let took = (from != 0).then(|| (from, named.clone()));
        match &took {
            Some((id, named)) => board.takes(me, *id, named),
            None if kept.took.is_some() => board.takes_nothing(me),
            None => {}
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
            kept.took = now.took.take();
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
    pub(crate) fn called(&self) -> (u64, String) {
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
        let Some(board) = self.reach() else {
            return;
        };
        let all = board.senders();
        let Ok(mut kept) = self.kept.lock() else {
            return;
        };
        kept.waits[k] = 0;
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
            Taken {
                owner: here.map_or(kept.waits[k], |s| s.owner),
                id,
                named,
                stands: match (id, found) {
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
            board.takes_nothing(me);
        }
    }
}

// A name on one line and no longer than there is room for.
fn tidy(name: &str) -> String {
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
        }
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
    /// is set to it. `keys` are the sidechains' channels, `width` each.
    pub fn take(
        &mut self,
        n: usize,
        at: Option<i64>,
        params: &[f64],
        keys: &mut [Vec<f32>],
        width: usize,
        sends: &Sends,
    ) {
        let inputs = keys.chunks_mut(width.max(1));
        for (k, (taking, into)) in self.takes.iter_mut().zip(inputs).enumerate() {
            let on = params.get(self.first + SEND_ROWS + k).copied();
            if on.unwrap_or(0.0) <= 0.5 {
                taking.slot = None;
                continue;
            }
            let id = sends.ids[k].load(Ordering::Relaxed);
            let found = (sends.found[k].load(Ordering::Acquire) as usize).checked_sub(1);
            into.iter_mut().for_each(|buf| buf[..n].fill(0.0));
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
            let stands = taking.take(board, slot, self.rate, at, n, into);
            sends.stands[k].store(stands as u32, Ordering::Relaxed);
            sends.late[k].store(taking.behind, Ordering::Relaxed);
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
        let gain = db_to_gain(row(LEVEL, false).plain(of(LEVEL)) as f32);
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

// The taking of one sidechain.
struct Taking {
    slot: Option<usize>,
    // The next of what was sent to be read, where the song does not
    // say which that is.
    next: u64,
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
    // For the page: how late it all is.
    behind: u32,
}

impl Taking {
    fn new(rate: f32) -> Self {
        Self {
            slot: None,
            next: 0,
            lag: 0,
            fell: u64::MAX,
            seen: 0,
            spare: u64::MAX,
            watched: 0,
            watch: (WATCHED_SECONDS * rate) as u64,
            behind: 0,
        }
    }

    fn take(
        &mut self,
        board: &Board,
        slot: usize,
        rate: f32,
        at: Option<i64>,
        n: usize,
        into: &mut [Vec<f32>],
    ) -> Stands {
        let (head, sent_at, late) = board.sent(slot);
        let n = n as u64;
        if self.slot != Some(slot) || head < self.next {
            // A new one, or the same room with another in it.
            *self = Self {
                watch: self.watch,
                next: head.saturating_sub(n),
                slot: Some(slot),
                ..Self::new(rate)
            };
        }
        if head == 0 {
            return Stands::Quiet;
        }
        if sent_at != rate {
            return Stands::Apart;
        }
        let song = at.and_then(|at| board.when(slot, at));
        let from = match song {
            Some(count) => count.saturating_sub(self.lag),
            None => self.next,
        };
        // Too far back to be there still, or to be worth hearing.
        let from = match head.saturating_sub(from) > crate::board::RING as u64 / 2 {
            true => {
                self.lag = 0;
                head.saturating_sub(n)
            }
            false => from,
        };
        let there = head.saturating_sub(from).min(n);
        board.read(slot, from, there as usize, |i, [l, r]| match into {
            [one] => one[i] = 0.5 * (l + r),
            [left, right, ..] => (left[i], right[i]) = (l, r),
            [] => {}
        });
        let missing = n - there;
        if missing > 0 && self.fell != head {
            // It has not got this far yet. From the next block on this
            // is read that much later, and nothing is missing. One that
            // has stopped altogether is not fallen behind for again.
            self.fell = head;
            if song.is_some() {
                self.lag = (self.lag + missing).min(crate::board::RING as u64 / 4);
            }
        }
        self.next = from + there;
        // Later than it has had to be for a good while: caught up.
        self.spare = self.spare.min(head.saturating_sub(from + n));
        self.watched += n;
        if missing > 0 {
            (self.spare, self.watched) = (u64::MAX, 0);
        } else if self.watched >= self.watch {
            match song {
                Some(_) => self.lag -= self.lag.min(self.spare),
                None => self.next += self.spare,
            }
            (self.spare, self.watched) = (u64::MAX, 0);
        }
        let behind = match song {
            Some(_) => self.lag,
            None => 0,
        };
        self.behind = late.saturating_add(behind as u32);
        let still = head == self.seen;
        self.seen = head;
        match still && there == 0 {
            true => Stands::Quiet,
            false => Stands::Taking,
        }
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
