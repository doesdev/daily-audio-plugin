//! Linking: a setting in one instance moves with the same setting in
//! others, across every DAP plugin a person has open. Bypass four
//! saturators together, or ride the Mix of six at once.
//!
//! Instances are separate libraries, and in some hosts separate
//! processes, so they have no memory in common. They talk over UDP on
//! this machine alone: each takes the first free port of a short
//! range, says once a second who it is and which settings it has, and
//! tells the others of a group when one of its linked settings moves.
//! Nothing here touches the audio thread: a thread of its own watches
//! `Shared` for moves and writes what it hears back into it, as an
//! editor would, so the host is told in the way it already is.
//!
//! A link is a group: a number two instances hold for the same key.
//! A setting with group 0 is linked to nothing. Groups are saved with
//! the project, so links come back with it, and a duplicated track is
//! linked as the one it was copied from is.
//!
//! A link is one of two kinds, and which is in the group's own number
//! (`keeps_distance`). In the plain kind every end stands at the same
//! value. In the other each end stands its own distance from where the
//! group stands, and what is told is where the group stands, never an
//! end's own value. So an end that has met the end of its range knows
//! still how far off it belongs, and goes back there when there is
//! room.
//!
//! An end can be moved alone (`Links::alone`): the others stay, and
//! where it is put is its distance from then on.

use crate::everywhere::{self, Everywhere, Rule};
use crate::others::{self, Asking, Others, Telling};
use crate::{BEGIN, END, SET, Shared};
use crate::{Kind, Param, Spec};
use std::io::ErrorKind;
use std::net::{Ipv4Addr, SocketAddrV4, UdpSocket};
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, AtomicU8, AtomicU64, Ordering};
use std::sync::{Arc, Mutex, OnceLock, Weak};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

/// How many settings can each be linked.
pub const LINKABLE: usize = 512;
/// The ports instances take, one each: so at most this many at once.
pub const FIRST_PORT: u16 = 47_310;
pub const PORTS: u16 = 256;
// Those every instance says it is here to each time, whether or not
// anyone is known to listen: all there were in builds from before there
// were more, which know of one another in no other way. Of the rest so
// many are tried each time, in turn, and whoever is known always.
const ALWAYS: u16 = 64;
const IN_TURN: u16 = 32;

/// Set in the number of a group whose ends keep their distance. Every
/// number `fresh` makes is under it, so no link made before this kind
/// was thought of is taken for one.
pub const KEEPS: u64 = 1 << 52;
/// Every group's number is under this, and so a float holds it whole.
pub const GROUPS: u64 = 1 << 53;

/// Whether a group's ends keep the distance between them.
pub fn keeps_distance(group: u64) -> bool {
    group & KEEPS != 0
}

/// How one setting is linked: what a project saves of it.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Tied {
    /// The group it is in: 0 for none.
    pub group: u64,
    /// In a group that keeps its distance, how far this end stands
    /// from where the group does (`apart`), and where that is, if it
    /// has been said.
    pub apart: f64,
    pub stands: Option<f64>,
}

impl Tied {
    pub fn to(group: u64) -> Self {
        Self {
            group,
            ..Self::default()
        }
    }
}

// Whether a distance is a ratio: a pitch is as far from another
// wherever the two are when it is so many times as high. Anything else
// is so many of its own units off.
fn by_ratio(param: &Param) -> bool {
    matches!(param.kind, Kind::Range { unit: "Hz" | "kHz", lo, .. } if lo > 0.0)
}

// How far an end at `plain` is from a group that stands at `stands`:
// in its own units, or octaves for a pitch.
fn apart(param: &Param, plain: f64, stands: f64) -> f64 {
    match by_ratio(param) {
        // A peer whose range goes to nought may stand there.
        true if stands > 0.0 && plain > 0.0 => (plain / stands).log2(),
        true => 0.0,
        false => plain - stands,
    }
}

// Where the group stands if this end, so far apart, is at `plain`.
fn stands(param: &Param, plain: f64, apart: f64) -> f64 {
    match by_ratio(param) {
        true => plain / apart.exp2(),
        false => plain - apart,
    }
}

// Where an end so far apart goes, as near as its range lets it.
fn placed(param: &Param, stands: f64, apart: f64) -> f64 {
    param.normalized(match by_ratio(param) {
        true => stands * apart.exp2(),
        false => stands + apart,
    })
}

const MAGIC: &str = "DAP1";

// What every message starts with. A test run speaks to its own process
// and to no other: a plugin open in someone's song on this machine
// listens at the same ports, and a test that sets a default for every
// plugin would set that one's.
fn magic() -> &'static str {
    static WORD: OnceLock<String> = OnceLock::new();
    WORD.get_or_init(|| match std::env::var_os("CARGO_MANIFEST_DIR") {
        Some(_) => format!("{MAGIC} {}", std::process::id()),
        None => MAGIC.to_string(),
    })
}
// How often each says it is here, and how long one unheard is kept.
const SAYS: Duration = Duration::from_millis(1000);
const KEPT: Duration = Duration::from_millis(3500);
// How often moves are looked for: a linked control lags by this.
const TICK: Duration = Duration::from_millis(8);
// How often what is sent and taken is tended to, unless it is hurried.
const TENDS: Duration = Duration::from_millis(40);
// How long something asked of a peer is said again before it is
// given up.
const ASKED_FOR: Duration = Duration::from_secs(5);
// How long a move is told again for, each time this instance says it
// is here: twice more, in case the first telling was lost.
const TOLD_FOR: Duration = Duration::from_millis(2500);

// How long an end that was moved alone is waited for to be where it
// was left, before it moves with the others again all the same. A host
// brings a move round by way of its own, a block or more later.
const COMES_ROUND: Duration = Duration::from_millis(1000);

// How an end stands to its group: with it, moved alone, or moved alone
// until it is where it was left.
const WITH: u8 = 0;
const ALONE: u8 = 1;
const LEFT: u8 = 2;

// How an end stands and where it is, as of one moment: it is asked how it
// stands on both sides of where it is. One taken alone in between is
// neither, and is looked at next time: its new value with the old answer
// would be told to a group it has just been taken from, and its distance
// from that never kept.
fn at_once(lone: impl Fn() -> u8, value: impl FnOnce() -> Option<f64>) -> Option<(u8, f64)> {
    let before = lone();
    let norm = value()?;
    (lone() == before).then_some((before, norm))
}

// Whether a move is told again: it was put at `put` this long ago, and
// the setting is at `now` and in `group`. Only while it is fresh,
// still linked, and still where it was put.
fn tells_again(put: f64, now: Option<f64>, group: u64, age: Duration) -> bool {
    age <= TOLD_FOR && group != 0 && now.is_some_and(|now| (now - put).abs() < 1e-9)
}

/// Another instance, as it last described itself.
#[derive(Debug, Clone, PartialEq)]
pub struct Peer {
    pub uid: u64,
    pub name: String,
    pub port: u16,
    /// The track it is on, as its host names it: empty if the host
    /// has not said.
    pub track: String,
    /// What a person has called it, and the number a project knows it
    /// by: nothing for one that has none, or is from before these
    /// were told.
    pub called: String,
    pub id: u64,
    /// Whether it knows of links that keep their distance. One from
    /// before them says nothing of it, and is not asked.
    pub keeps: bool,
    /// Where its track stands among the host's, from the first, if the
    /// host has said.
    pub order: Option<u32>,
    /// The colour its host has that track in, as 0xRRGGBB, if it says.
    pub colour: Option<u32>,
    /// Each setting it has, by key, and the group that is in.
    pub keys: Vec<(String, u64)>,
}

/// What instances say to each other.
#[derive(Debug, Clone, PartialEq)]
pub enum Said {
    Here(Peer),
    /// A setting of `group` moved to `plain`, in its own units.
    Set {
        group: u64,
        key: String,
        plain: f64,
        /// How many milliseconds ago it moved: nought as it happens,
        /// and more when it is told again. An end moved since takes
        /// no notice. One from before this was told does not read it.
        ago: u64,
    },
    /// A group whose ends keep their distance stands at `stands` now,
    /// in the setting's own units. Not a `Set`: an instance from
    /// before such links would take it for its own value and jump.
    Stands {
        group: u64,
        key: String,
        stands: f64,
        ago: u64,
    },
    /// Put your `key` in `group`, which stands at `stands` if its ends
    /// keep their distance: yours is the one there is as you join.
    Join {
        key: String,
        group: u64,
        stands: Option<f64>,
    },
    /// Take your `key` out of whatever group it is in.
    Leave {
        key: String,
    },
    /// Put your `key` at `plain`, if you are the plugin called
    /// `plugin`, or whoever you are if that is empty: a default
    /// being set for a session's worth of instances at once.
    Take {
        plugin: String,
        key: String,
        plain: f64,
    },
    /// A person's standing word on quality has been given, or taken
    /// back (`crate::everywhere`).
    Rule {
        rule: Rule,
        on: bool,
    },
    /// Let the one with this number be looked at (`crate::look`):
    /// yourself, or one that you hold.
    Look(u64),
    /// Tell whoever listens at `port` what you have to set and where
    /// it stands (`crate::others`). It has the first `have` of your
    /// rows.
    Watch {
        port: u16,
        have: usize,
    },
    /// Rows `from` on of the `of` that `uid` has, a line each, the
    /// first `own` of its settings being its own.
    Rows {
        uid: u64,
        from: usize,
        of: usize,
        own: usize,
        lines: Vec<String>,
    },
    /// Where each setting of `uid` stands, from nought to one.
    Values {
        uid: u64,
        values: Vec<f64>,
    },
    /// What each of its meters reads.
    Levels {
        uid: u64,
        levels: Vec<f64>,
    },
    /// How loud it is at each pitch, going in and then coming out
    /// (`crate::glance`).
    Heard {
        uid: u64,
        heard: Vec<f64>,
    },
    /// Put your `key` at `norm`, as your own editor would.
    Put {
        key: String,
        norm: f64,
    },
}

// Numbers as finely as a setting is told, and no longer than need be.
fn numbers(values: &[f64]) -> String {
    let each: Vec<String> = values
        .iter()
        .map(|v| {
            let text = format!("{v:.7}");
            let short = text.trim_end_matches('0').trim_end_matches('.');
            short.to_string()
        })
        .collect();
    each.join(",")
}

fn numbered(text: &str) -> Option<Vec<f64>> {
    text.split(',')
        .filter(|one| !one.is_empty())
        .map(|one| one.parse().ok().filter(|v: &f64| v.is_finite()))
        .collect()
}

pub fn encode(said: &Said) -> String {
    let magic = magic();
    match said {
        Said::Here(peer) => {
            let keys: Vec<String> = peer.keys.iter().map(|(k, g)| format!("{k}={g}")).collect();
            // What was added since comes last: an instance from before
            // it was told reads the rest and stops.
            format!(
                "{magic}\there\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}",
                peer.uid,
                peer.port,
                peer.name.replace(['\t', '\n'], " "),
                keys.join(","),
                peer.track.replace(['\t', '\n'], " "),
                peer.called.replace(['\t', '\n'], " "),
                peer.id,
                u8::from(peer.keeps),
                peer.order.map_or(String::new(), |at| at.to_string()),
                peer.colour.map_or(String::new(), |rgb| rgb.to_string())
            )
        }
        Said::Set {
            group,
            key,
            plain,
            ago,
        } => format!("{magic}\tset\t{group}\t{key}\t{plain}\t{ago}"),
        Said::Stands {
            group,
            key,
            stands,
            ago,
        } => format!("{magic}\tstands\t{group}\t{key}\t{stands}\t{ago}"),
        Said::Join { key, group, stands } => {
            let stands = stands.map_or(String::new(), |at| format!("\t{at}"));
            format!("{magic}\tjoin\t{key}\t{group}{stands}")
        }
        Said::Leave { key } => format!("{magic}\tleave\t{key}"),
        Said::Take { plugin, key, plain } => {
            let plugin = plugin.replace(['\t', '\n'], " ");
            format!("{magic}\ttake\t{plugin}\t{key}\t{plain}")
        }
        Said::Rule { rule, on } => {
            format!("{magic}\trule\t{}\t{}", rule.name(), u8::from(*on))
        }
        Said::Look(uid) => format!("{magic}\tlook\t{uid}"),
        Said::Watch { port, have } => format!("{magic}\twatch\t{port}\t{have}"),
        Said::Rows {
            uid,
            from,
            of,
            own,
            lines,
        } => {
            let lines = lines.join("\n");
            format!("{magic}\trows\t{uid}\t{from}\t{of}\t{own}\n{lines}")
        }
        Said::Values { uid, values } => {
            format!("{magic}\tvalues\t{uid}\t{}", numbers(values))
        }
        Said::Levels { uid, levels } => {
            format!("{magic}\tlevels\t{uid}\t{}", numbers(levels))
        }
        Said::Heard { uid, heard } => {
            format!("{magic}\theard\t{uid}\t{}", numbers(heard))
        }
        Said::Put { key, norm } => format!("{magic}\tput\t{key}\t{norm}"),
    }
}

/// `None` for anything that is not one of ours, whoever sent it.
pub fn decode(text: &str) -> Option<Said> {
    // Only a list of rows has more than one line.
    let (text, lines) = text.split_once('\n').unwrap_or((text, ""));
    let mut parts = text.split('\t');
    if parts.next()? != magic() {
        return None;
    }
    let said = match parts.next()? {
        "here" => Said::Here(Peer {
            uid: parts.next()?.parse().ok()?,
            port: parts.next()?.parse().ok()?,
            name: parts.next()?.to_string(),
            keys: parts
                .next()?
                .split(',')
                .filter(|pair| !pair.is_empty())
                .map(|pair| {
                    let (key, group) = pair.split_once('=')?;
                    Some((key.to_string(), group.parse().ok()?))
                })
                .collect::<Option<_>>()?,
            // And one from before them says nothing of its track.
            track: parts.next().unwrap_or("").to_string(),
            called: parts.next().unwrap_or("").to_string(),
            id: parts.next().and_then(|id| id.parse().ok()).unwrap_or(0),
            keeps: parts.next() == Some("1"),
            order: parts.next().and_then(|at| at.parse().ok()),
            colour: parts
                .next()
                .and_then(|rgb| rgb.parse().ok())
                .filter(|rgb| *rgb <= 0xFF_FF_FF),
        }),
        "set" => Said::Set {
            group: parts.next()?.parse().ok()?,
            key: parts.next()?.to_string(),
            plain: parts.next()?.parse().ok().filter(|v: &f64| v.is_finite())?,
            ago: parts.next().and_then(|ago| ago.parse().ok()).unwrap_or(0),
        },
        "stands" => Said::Stands {
            group: parts.next()?.parse().ok()?,
            key: parts.next()?.to_string(),
            stands: parts.next()?.parse().ok().filter(|v: &f64| v.is_finite())?,
            ago: parts.next().and_then(|ago| ago.parse().ok()).unwrap_or(0),
        },
        "join" => Said::Join {
            key: parts.next()?.to_string(),
            group: parts.next()?.parse().ok()?,
            stands: match parts.next() {
                Some(at) => Some(at.parse().ok().filter(|v: &f64| v.is_finite())?),
                None => None,
            },
        },
        "leave" => Said::Leave {
            key: parts.next()?.to_string(),
        },
        "take" => Said::Take {
            plugin: parts.next()?.to_string(),
            key: parts.next()?.to_string(),
            plain: parts.next()?.parse().ok()?,
        },
        "rule" => Said::Rule {
            rule: Rule::called(parts.next()?)?,
            on: match parts.next()? {
                "1" => true,
                "0" => false,
                _ => return None,
            },
        },
        "look" => Said::Look(parts.next()?.parse().ok()?),
        "watch" => Said::Watch {
            port: parts.next()?.parse().ok()?,
            have: parts.next()?.parse().ok()?,
        },
        "rows" => Said::Rows {
            uid: parts.next()?.parse().ok()?,
            from: parts.next()?.parse().ok()?,
            of: parts.next()?.parse().ok()?,
            own: parts.next()?.parse().ok()?,
            lines: lines.lines().map(String::from).collect(),
        },
        "values" => Said::Values {
            uid: parts.next()?.parse().ok()?,
            values: numbered(parts.next()?)?,
        },
        "levels" => Said::Levels {
            uid: parts.next()?.parse().ok()?,
            levels: numbered(parts.next()?)?,
        },
        "heard" => Said::Heard {
            uid: parts.next()?.parse().ok()?,
            heard: numbered(parts.next()?)?,
        },
        "put" => Said::Put {
            key: parts.next()?.to_string(),
            norm: parts.next()?.parse().ok().filter(|v: &f64| v.is_finite())?,
        },
        _ => return None,
    };
    Some(said)
}

/// What the editor and the linking thread share: which group each
/// setting is in, who else is here, and what the editor has asked for.
pub struct Links {
    groups: Box<[AtomicU64]>,
    // For one in a group that keeps its distance: how far it is apart,
    // and where the group stands, not a number until it has been said.
    // Both as the bits of a float.
    apart: Box<[AtomicU64]>,
    stands: Box<[AtomicU64]>,
    // Whether it is being moved alone, and the value it was left at.
    alone: Box<[AtomicU8]>,
    left: Box<[AtomicU64]>,
    uid: AtomicU64,
    version: AtomicU64,
    peers: Mutex<Vec<Peer>>,
    track: Mutex<String>,
    // Where that stands among the host's, plus one: nought until said.
    order: AtomicU64,
    // And its colour, plus one in the same way.
    colour: AtomicU64,
    asks: Mutex<Vec<(u64, Said)>>,
    // What is to be said to every instance, and where defaults are
    // kept on this machine, if the instance was told.
    tells: Mutex<Vec<Said>>,
    kept: Mutex<Option<PathBuf>>,
    // Whether the others are to know nothing of it.
    quiet: AtomicBool,
    /// A person's standing word on quality, as this instance has heard
    /// it.
    pub everywhere: Everywhere,
    /// The other instances, for as long as the editor shows them.
    pub others: Others,
}

impl Default for Links {
    fn default() -> Self {
        let all = |bits: u64| (0..LINKABLE).map(|_| AtomicU64::new(bits)).collect();
        Self {
            groups: all(0),
            apart: all(0),
            stands: all(f64::NAN.to_bits()),
            alone: (0..LINKABLE).map(|_| AtomicU8::new(WITH)).collect(),
            left: all(0),
            uid: AtomicU64::new(0),
            version: AtomicU64::new(0),
            peers: Mutex::default(),
            track: Mutex::default(),
            order: AtomicU64::new(0),
            colour: AtomicU64::new(0),
            asks: Mutex::default(),
            tells: Mutex::default(),
            kept: Mutex::default(),
            quiet: AtomicBool::new(false),
            everywhere: Everywhere::default(),
            others: Others::default(),
        }
    }
}

// A number no other instance will have picked: the time, stirred with
// where this one lives in memory. Kept to 52 bits so it survives a
// trip through a float, which is how states and pages carry numbers.
pub(crate) fn fresh(salt: usize) -> u64 {
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_nanos() as u64);
    let stirred = (now ^ (salt as u64).rotate_left(29)).wrapping_mul(0x9E37_79B9_7F4A_7C15);
    (stirred >> 12).max(1)
}

impl Links {
    fn changed(&self) {
        self.version.fetch_add(1, Ordering::AcqRel);
    }

    /// Moves whenever anything an editor shows of this does.
    pub fn version(&self) -> u64 {
        self.version.load(Ordering::Acquire)
    }

    /// Has it say nothing to the others and send them no sound, while
    /// it takes what it takes. For a copy that stands in for another
    /// or is only tried on: the one it is a copy of is the one that is
    /// there.
    pub fn keep_quiet(&self) {
        self.quiet.store(true, Ordering::Release);
    }

    /// Whether it was told to.
    pub fn is_quiet(&self) -> bool {
        self.quiet.load(Ordering::Acquire)
    }

    /// This instance's own number, once its thread is running.
    pub fn uid(&self) -> u64 {
        self.uid.load(Ordering::Relaxed)
    }

    /// The same, given one now if it has none yet.
    pub fn own(&self) -> u64 {
        let new = fresh(self as *const Self as usize);
        match self
            .uid
            .compare_exchange(0, new, Ordering::AcqRel, Ordering::Acquire)
        {
            Ok(_) => new,
            Err(had) => had,
        }
    }

    /// Asks the instance `peer` to send its sound (`crate::send`).
    pub(crate) fn have_send(&self, peer: u64) {
        self.ask(
            peer,
            Said::Take {
                plugin: String::new(),
                key: crate::send::SEND_KEY.to_string(),
                plain: 1.0,
            },
        );
    }

    /// Asks the instance `peer` to let itself be looked at
    /// (`crate::look`). One from before that was thought of does not
    /// answer.
    pub fn have_look(&self, peer: u64) {
        self.have_look_in(peer, peer);
    }

    /// The same of `guest`, which `peer` holds (`look::Guest`).
    pub fn have_look_in(&self, peer: u64, guest: u64) {
        self.ask(peer, Said::Look(guest));
    }

    /// The group setting `index` is in: 0 for none.
    pub fn group(&self, index: usize) -> u64 {
        self.groups
            .get(index)
            .map_or(0, |g| g.load(Ordering::Acquire))
    }

    /// Puts setting `index` in `group`, no distance from it.
    pub fn set_group(&self, index: usize, group: u64) {
        self.set_tied(index, Tied::to(group));
    }

    /// How setting `index` is linked, all of it.
    pub fn tied(&self, index: usize) -> Tied {
        let read = |of: &[AtomicU64]| {
            of.get(index)
                .map(|bits| f64::from_bits(bits.load(Ordering::Relaxed)))
        };
        Tied {
            group: self.group(index),
            apart: read(&self.apart).unwrap_or(0.0),
            stands: read(&self.stands).filter(|at| at.is_finite()),
        }
    }

    pub fn set_tied(&self, index: usize, tied: Tied) {
        let Some(slot) = self.groups.get(index) else {
            return;
        };
        // The group last: whoever sees it sees the rest as it is.
        self.apart[index].store(tied.apart.to_bits(), Ordering::Relaxed);
        self.set_stands(index, tied.stands.unwrap_or(f64::NAN));
        if tied.group == 0 {
            self.alone[index].store(WITH, Ordering::Release);
        }
        slot.store(tied.group, Ordering::Release);
        self.changed();
    }

    // Where the group stands has changed. An editor shows nothing of
    // it, so its version is let be.
    fn set_stands(&self, index: usize, stands: f64) {
        if let Some(slot) = self.stands.get(index) {
            slot.store(stands.to_bits(), Ordering::Relaxed);
        }
    }

    /// The track this instance is on, as the host names it. The
    /// format's wrapper sets it when the host says; others hear of it
    /// the next time this instance says it is here.
    pub fn set_track(&self, name: &str) {
        let name = name.trim();
        if let Ok(mut track) = self.track.lock()
            && *track != name
        {
            *track = name.to_string();
            drop(track);
            self.changed();
        }
    }

    pub fn track(&self) -> String {
        self.track.lock().map(|t| t.clone()).unwrap_or_default()
    }

    /// Where that track stands among the host's, from the first.
    pub fn set_order(&self, order: Option<u32>) {
        let to = order.map_or(0, |at| u64::from(at) + 1);
        if self.order.swap(to, Ordering::AcqRel) != to {
            self.changed();
        }
    }

    pub fn order(&self) -> Option<u32> {
        let at = self.order.load(Ordering::Acquire);
        at.checked_sub(1).and_then(|at| u32::try_from(at).ok())
    }

    /// The colour the host has that track in, as 0xRRGGBB.
    pub fn set_colour(&self, colour: Option<u32>) {
        let to = colour.map_or(0, |rgb| u64::from(rgb & 0xFF_FF_FF) + 1);
        if self.colour.swap(to, Ordering::AcqRel) != to {
            self.changed();
        }
    }

    pub fn colour(&self) -> Option<u32> {
        let at = self.colour.load(Ordering::Acquire);
        at.checked_sub(1).and_then(|rgb| u32::try_from(rgb).ok())
    }

    /// Every other instance heard from lately.
    pub fn peers(&self) -> Vec<Peer> {
        self.peers.lock().map(|p| p.clone()).unwrap_or_default()
    }

    /// From the editor: link setting `index`, whose key is `key`, with
    /// the same setting of instance `peer`. This one's group is kept
    /// if it has one, so the peer joins whoever is already linked.
    /// `keeps` is whether the two are to keep the distance between
    /// them: if the group it has is of the other kind it begins a new
    /// one, for whoever is tied to it next to join as well.
    pub fn tie(&self, index: usize, key: &str, peer: u64, keeps: bool) {
        let group = match self.group(index) {
            group if group != 0 && keeps_distance(group) == keeps => group,
            _ => {
                let new = fresh(self as *const Self as usize + index);
                let group = if keeps { new | KEEPS } else { new };
                self.set_group(index, group);
                group
            }
        };
        self.ask(
            peer,
            Said::Join {
                key: key.to_string(),
                group,
                // Said when it is sent, as it stands then.
                stands: None,
            },
        );
    }

    /// From the editor: take instance `peer`'s `key` out of its group,
    /// or with no peer, this instance's own.
    pub fn untie(&self, index: usize, key: &str, peer: Option<u64>) {
        match peer {
            Some(peer) => self.ask(
                peer,
                Said::Leave {
                    key: key.to_string(),
                },
            ),
            None => self.set_group(index, 0),
        }
    }

    /// From the editor: setting `index`, whose row is `param` and
    /// which is at `norm`, is to be moved alone from now on. The
    /// others stay where they are, and where it goes is its distance
    /// from them. A group that stands at one value becomes one that
    /// keeps its distance, so the others can.
    pub fn go_alone(&self, index: usize, param: &Param, norm: f64) {
        let group = self.group(index);
        if group == 0 || !linkable(&param.kind) || param.is_list() {
            return;
        }
        // Where it stands is as it is now, though the link's own thread
        // has not come round to its last move yet; but at a limit it
        // stands where the group does, which is further than it can go.
        if keeps_distance(group) {
            let tied = self.tied(index);
            let there = tied.stands.map(|at| placed(param, at, tied.apart));
            if there.is_none_or(|there| (there - norm).abs() > 1e-6) {
                self.set_stands(index, stands(param, param.plain(norm), tied.apart));
            }
        }
        // Before the group changes: what is moved from here on is no
        // news to it.
        self.alone[index].store(ALONE, Ordering::Release);
        if !keeps_distance(group) {
            let new = fresh(self as *const Self as usize + index) | KEEPS;
            self.set_tied(
                index,
                Tied {
                    group: new,
                    apart: 0.0,
                    stands: Some(param.plain(norm)),
                },
            );
            let held = |peer: &Peer| peer.keys.iter().any(|(k, g)| k == param.key && *g == group);
            for peer in self.peers().iter().filter(|peer| held(peer)) {
                let key = param.key.to_string();
                self.ask(
                    peer.uid,
                    Said::Join {
                        key,
                        group: new,
                        stands: None,
                    },
                );
            }
        }
        self.changed();
    }

    /// From the editor: it was left at `norm`, and moves with the
    /// others again once it is there.
    pub fn go_with(&self, index: usize, norm: f64) {
        if self.is_alone(index) {
            self.left[index].store(norm.to_bits(), Ordering::Relaxed);
            self.alone[index].store(LEFT, Ordering::Release);
            self.changed();
        }
    }

    /// Whether setting `index` is linked and being moved alone.
    pub fn is_alone(&self, index: usize) -> bool {
        self.lone(index) == ALONE
    }

    fn lone(&self, index: usize) -> u8 {
        self.alone
            .get(index)
            .map_or(WITH, |alone| alone.load(Ordering::Acquire))
    }

    fn ask(&self, peer: u64, said: Said) {
        if let Ok(mut asks) = self.asks.lock() {
            asks.push((peer, said));
        }
    }

    /// Where defaults are kept on this machine. Until this is said
    /// none are written, which is how a test leaves the machine as it
    /// found it. A person's standing word on quality is kept there too,
    /// and is taken up here.
    pub fn keep_in(&self, dir: Option<PathBuf>) {
        if let Some(dir) = &dir {
            self.everywhere.read(dir);
        }
        if let Ok(mut kept) = self.kept.lock() {
            *kept = dir;
        }
    }

    /// From the editor: gives or takes back a person's standing word on
    /// quality, here, for every instance open now and for those yet to
    /// be made. Reads and writes a file, so never on the audio thread.
    /// `false` if it could not be kept.
    pub fn rule(&self, rule: Rule, on: bool) -> bool {
        let dir = self.kept.lock().ok().and_then(|kept| kept.clone());
        let kept = dir.is_none_or(|dir| everywhere::keep(&dir, rule, on).is_ok());
        self.ruled(rule, on);
        if let Ok(mut tells) = self.tells.lock() {
            tells.push(Said::Rule { rule, on });
        }
        kept
    }

    /// Where `keep_in` said they are, for what is kept beside them.
    pub fn kept_in(&self) -> Option<PathBuf> {
        self.kept.lock().ok()?.clone()
    }

    fn ruled(&self, rule: Rule, on: bool) {
        self.everywhere.set(rule, on);
        self.changed();
    }

    /// From the editor: `plain` is where setting `key` is to start
    /// from now on, for the plugin called `plugin` or, with `None`,
    /// for every DAP plugin. It is kept for instances yet to be made
    /// and told to those already here. Reads and writes a file, so
    /// never on the audio thread. `false` if it could not be kept.
    pub fn make_default(&self, plugin: Option<&str>, key: &str, plain: f64) -> bool {
        let dir = self.kept.lock().ok().and_then(|kept| kept.clone());
        let kept = dir.is_none_or(|dir| crate::defaults::keep(&dir, plugin, key, plain).is_ok());
        if let Ok(mut tells) = self.tells.lock() {
            tells.push(Said::Take {
                plugin: plugin.unwrap_or("").to_string(),
                key: key.to_string(),
                plain,
            });
        }
        kept
    }
}

// The thread's own view of one instance.
struct Station {
    spec: Spec,
    shared: Weak<Shared>,
    socket: UdpSocket,
    port: u16,
    // Each setting as it was last seen or sent, so a move is noticed
    // and one that came from a peer is not sent back.
    last: Vec<f64>,
    // Each linked setting this instance moved a moment ago, where it
    // was put and when: told again until `TOLD_FOR` is up.
    moved: Vec<Option<(f64, Instant)>>,
    // Since when each that was moved alone has been waited for.
    left: Vec<Option<Instant>>,
    seen: Vec<(u64, Instant)>,
    // What the editor asked of a peer and has not yet seen done.
    asked: Vec<(u64, Said, Instant)>,
    // What was told to everyone, to be told once more in case a
    // datagram went astray.
    told: Vec<Said>,
    said: Instant,
    // Which of the ports are tried in turn next.
    turn: u16,
    asking: Asking,
    telling: Telling,
}

fn to(port: u16) -> SocketAddrV4 {
    SocketAddrV4::new(Ipv4Addr::LOCALHOST, port)
}

impl Station {
    fn send(&self, port: u16, said: &Said) {
        let quiet = |shared: Arc<Shared>| shared.scope().links.is_quiet();
        if self.shared.upgrade().is_some_and(quiet) {
            return;
        }
        // A peer that has gone is found out by its silence, not here.
        let _ = self.socket.send_to(encode(said).as_bytes(), to(port));
    }

    fn here(&self, links: &Links) -> Said {
        let known = self.shared.upgrade().map(|s| s.scope().sends.called());
        let (id, called) = known.unwrap_or_default();
        Said::Here(Peer {
            called,
            id,
            uid: links.uid(),
            name: self.spec.info.name.to_string(),
            port: self.port,
            track: links.track(),
            keeps: true,
            order: links.order(),
            colour: links.colour(),
            keys: self
                .spec
                .params
                .iter()
                .enumerate()
                .map(|(i, p)| (p.key.to_string(), links.group(i)))
                .collect(),
        })
    }

    // Says who this is: to `everyone`, whether or not anyone is there,
    // as it starts, and from then on to whoever is known, to the ports
    // always tried and to some of the rest in turn. A new one says so
    // to everyone, so the turns only mend what was lost.
    fn announce(&mut self, links: &Links, everyone: bool) {
        let here = self.here(links);
        let known: Vec<u16> = links.peers().iter().map(|peer| peer.port).collect();
        let rest = PORTS - ALWAYS;
        let turn = self.turn;
        let in_turn = |at: u16| at >= ALWAYS && (at - ALWAYS + rest - turn) % rest < IN_TURN;
        (0..PORTS)
            .map(|at| (at, FIRST_PORT + at))
            .filter(|(at, port)| everyone || *at < ALWAYS || in_turn(*at) || known.contains(port))
            .filter(|(_, port)| *port != self.port)
            .for_each(|(_, port)| self.send(port, &here));
        self.turn = (turn + IN_TURN) % rest;
        self.said = Instant::now();
    }

    // Shows this one to whoever looks at the others, and the others to
    // whoever looks here (`crate::others`).
    fn show(&mut self, shared: &Shared, links: &Links) {
        let peers = links.peers();
        let port_of = |uid: u64| peers.iter().find(|p| p.uid == uid).map(|p| p.port);
        let uids: Vec<u64> = peers.iter().map(|p| p.uid).collect();
        for (uid, have) in self.asking.due(&links.others, &uids) {
            if let Some(port) = port_of(uid) {
                let port_here = self.port;
                self.send(
                    port,
                    &Said::Watch {
                        port: port_here,
                        have,
                    },
                );
            }
        }
        for (uid, key, norm) in self.asking.puts(&links.others) {
            if let Some(port) = port_of(uid) {
                self.send(port, &Said::Put { key, norm });
            }
        }
        let Some(due) = self.telling.due(shared) else {
            return;
        };
        let uid = links.uid();
        let values = due.values.map(|values| Said::Values { uid, values });
        let levels = due.levels.map(|levels| Said::Levels { uid, levels });
        let heard = due.heard.map(|heard| Said::Heard { uid, heard });
        for said in values.iter().chain(&levels).chain(&heard) {
            due.ports.iter().for_each(|port| self.send(*port, said));
        }
    }

    // The plain value of setting `index` as a peer should take it: a
    // number in its own units, or a choice's place in its list.
    fn plain(&self, index: usize, norm: f64) -> f64 {
        self.spec.params[index].plain(norm)
    }

    // Where the group of setting `index` stands, this end being at
    // `norm`. What was last said, if that is what put it there: at the
    // end of its range, or rounded to a step, an end alone cannot tell.
    fn stands(&self, links: &Links, index: usize, norm: f64) -> f64 {
        let param = &self.spec.params[index];
        let tied = links.tied(index);
        // One moved alone says nothing of where its group stands.
        if let (true, Some(at)) = (links.lone(index) != WITH, tied.stands) {
            return at;
        }
        tied.stands
            .filter(|at| (placed(param, *at, tied.apart) - norm).abs() < 1e-9)
            .unwrap_or_else(|| stands(param, self.plain(index, norm), tied.apart))
    }

    // What setting `index` at `norm` tells its group, moved so many
    // milliseconds ago.
    fn news(&self, links: &Links, index: usize, group: u64, norm: f64, ago: u64) -> Said {
        let key = self.spec.params[index].key.to_string();
        match keeps_distance(group) {
            true => Said::Stands {
                group,
                key,
                stands: self.stands(links, index, norm),
                ago,
            },
            false => Said::Set {
                group,
                key,
                plain: self.plain(index, norm),
                ago,
            },
        }
    }

    // Puts setting `index` at `norm` as an editor would, if it is not
    // there, and not as news of its own to tell.
    fn put(&mut self, shared: &Shared, index: usize, norm: f64) {
        if (norm - self.last[index]).abs() < 1e-9 {
            return;
        }
        self.last[index] = norm;
        shared.set(index, norm);
        shared.edit(index, BEGIN | SET | END);
    }

    // Whether this end was moved here since a move told `ago`, and is
    // still where that put it: a telling again that crossed with it on
    // the way is old news, and would leave the two apart.
    fn moved_since(&self, shared: &Shared, index: usize, ago: u64) -> bool {
        self.moved[index].is_some_and(|(put, at)| {
            at.elapsed() < Duration::from_millis(ago)
                && shared
                    .value(index)
                    .is_some_and(|now| (now - put).abs() < 1e-9)
        })
    }

    fn index_of(&self, key: &str) -> Option<usize> {
        self.spec.params.iter().position(|p| p.key == key)
    }

    fn hear(&mut self, said: Said, shared: &Shared, links: &Links) {
        match said {
            Said::Here(peer) if peer.uid != links.uid() => {
                let Ok(mut peers) = links.peers.lock() else {
                    return;
                };
                let known = peers.iter().position(|p| p.uid == peer.uid);
                let now = Instant::now();
                match self.seen.iter_mut().find(|(uid, _)| *uid == peer.uid) {
                    Some(seen) => seen.1 = now,
                    None => self.seen.push((peer.uid, now)),
                }
                match known {
                    Some(at) if peers[at] == peer => {}
                    Some(at) => {
                        peers[at] = peer;
                        links.changed();
                    }
                    None => {
                        // Someone new: say who this is at once, so the
                        // two know each other without waiting a turn.
                        let port = peer.port;
                        peers.push(peer);
                        peers.sort_by_key(|p| p.uid);
                        drop(peers);
                        links.changed();
                        let here = self.here(links);
                        self.send(port, &here);
                    }
                }
            }
            Said::Here(_) => {}
            Said::Set {
                group,
                key,
                plain,
                ago,
            } => {
                let Some(index) = self.index_of(&key) else {
                    return;
                };
                // An end's own value means nothing to a group that
                // keeps its distance.
                if group == 0 || links.group(index) != group || keeps_distance(group) {
                    return;
                }
                if self.moved_since(shared, index, ago) {
                    return;
                }
                let norm = self.spec.params[index].normalized(plain);
                self.put(shared, index, norm);
            }
            Said::Stands {
                group,
                key,
                stands,
                ago,
            } => {
                let Some(index) = self.index_of(&key) else {
                    return;
                };
                if links.group(index) != group || !keeps_distance(group) {
                    return;
                }
                if self.moved_since(shared, index, ago) {
                    return;
                }
                links.set_stands(index, stands);
                let apart = links.tied(index).apart;
                let norm = placed(&self.spec.params[index], stands, apart);
                self.put(shared, index, norm);
            }
            Said::Join { key, group, stands } => {
                let Some(index) = self.index_of(&key) else {
                    return;
                };
                let joins = links.group(index) != group;
                let norm = shared.value(index).unwrap_or(0.0);
                if joins {
                    // Where it was put before it joined is no news to
                    // the group: told, it would undo what another end
                    // has been moved to since.
                    self.last[index] = norm;
                    self.moved[index] = None;
                }
                // Asked twice, it keeps the distance it joined with.
                if !keeps_distance(group) {
                    links.set_group(index, group);
                } else if joins {
                    let plain = self.plain(index, norm);
                    let param = &self.spec.params[index];
                    links.set_tied(
                        index,
                        Tied {
                            group,
                            apart: stands.map_or(0.0, |at| apart(param, plain, at)),
                            stands,
                        },
                    );
                }
                self.announce(links, false);
            }
            Said::Rule { rule, on } => links.ruled(rule, on),
            Said::Look(uid) => shared.scope().looks.asked_for(uid, links.own()),
            Said::Leave { key } => {
                if let Some(index) = self.index_of(&key) {
                    links.set_group(index, 0);
                    self.announce(links, false);
                }
            }
            Said::Watch { port, have } => {
                if !(FIRST_PORT..FIRST_PORT + PORTS).contains(&port) {
                    return;
                }
                self.telling.asked(port, have == 0);
                let (uid, of, own) = (links.uid(), others::rows_of(&self.spec), self.spec.own);
                for (from, lines) in others::lacking(&self.spec, have) {
                    self.send(
                        port,
                        &Said::Rows {
                            uid,
                            from,
                            of,
                            own,
                            lines,
                        },
                    );
                }
            }
            Said::Rows {
                uid,
                from,
                of,
                own,
                lines,
            } => links.others.listed(uid, from, of, own, &lines),
            Said::Values { uid, values } => links.others.valued(uid, values),
            Said::Levels { uid, levels } => links.others.levelled(uid, levels),
            Said::Heard { uid, heard } => links.others.glanced(uid, heard),
            Said::Put { key, norm } => {
                let Some(index) = self.index_of(&key) else {
                    return;
                };
                let norm = norm.clamp(0.0, 1.0);
                if shared
                    .value(index)
                    .is_none_or(|now| (now - norm).abs() < 1e-9)
                {
                    return;
                }
                // Not noted as seen, as what a peer's link says is: it
                // is a move made here, and news to whatever this
                // setting is linked with.
                shared.set(index, norm);
                shared.edit(index, BEGIN | SET | END);
            }
            Said::Take { plugin, key, plain } => {
                let meant = plugin.is_empty() || plugin == self.spec.info.name;
                let Some(index) = self.index_of(&key).filter(|_| meant) else {
                    return;
                };
                let param = &self.spec.params[index];
                if param.is_bypass() || !linkable(&param.kind) {
                    return;
                }
                let norm = param.normalized(plain);
                self.put(shared, index, norm);
            }
        }
    }

    // Tells the group of every linked setting that has moved.
    fn tell(&mut self, shared: &Shared, links: &Links) {
        let peers = links.peers();
        for index in 0..self.spec.params.len().min(LINKABLE) {
            let there = at_once(|| links.lone(index), || shared.value(index));
            let Some((lone, norm)) = there else {
                continue;
            };
            let was = std::mem::replace(&mut self.last[index], norm);
            let moved = (norm - was).abs() > 1e-9;
            let group = links.group(index);
            if lone != WITH && group != 0 {
                self.keep_apart(links, index, lone, was, norm);
                continue;
            }
            if !moved || group == 0 {
                continue;
            }
            if keeps_distance(group) {
                links.set_stands(index, self.stands(links, index, norm));
            }
            self.send_value(&peers, links, index, group, norm, 0);
            self.moved[index] = Some((norm, Instant::now()));
        }
    }

    // Setting `index` is being moved alone, from `was` to `norm`: where
    // it is now is how far it is from its group.
    fn keep_apart(&mut self, links: &Links, index: usize, lone: u8, was: f64, norm: f64) {
        let param = &self.spec.params[index];
        if (norm - was).abs() > 1e-9 {
            let tied = links.tied(index);
            let from = tied
                .stands
                .unwrap_or_else(|| stands(param, param.plain(was), tied.apart));
            links.set_tied(
                index,
                Tied {
                    apart: apart(param, param.plain(norm), from),
                    stands: Some(from),
                    ..tied
                },
            );
            self.moved[index] = None;
        }
        if lone != LEFT {
            self.left[index] = None;
            return;
        }
        let since = *self.left[index].get_or_insert_with(Instant::now);
        let left = f64::from_bits(links.left[index].load(Ordering::Relaxed));
        if (norm - left).abs() < 1e-6 || since.elapsed() > COMES_ROUND {
            self.left[index] = None;
            // Not if it has been taken alone again since.
            let _ = links.alone[index].compare_exchange(
                LEFT,
                WITH,
                Ordering::AcqRel,
                Ordering::Acquire,
            );
        }
    }

    // Tells the group again of each linked setting moved a moment
    // ago, if it is still where it was put. A move is told once as it
    // happens, and a datagram can be lost even on one machine when it
    // is busy: without this the others would stay where they were
    // until the next move. One that has since been moved again, here
    // or from a peer, is not where it was put and is left alone.
    fn tell_again(&mut self, shared: &Shared, links: &Links) {
        let peers = links.peers();
        for index in 0..self.moved.len().min(LINKABLE) {
            let Some((norm, at)) = self.moved[index] else {
                continue;
            };
            let group = links.group(index);
            if !tells_again(norm, shared.value(index), group, at.elapsed()) {
                self.moved[index] = None;
                continue;
            }
            let ago = at.elapsed().as_millis() as u64;
            self.send_value(&peers, links, index, group, norm, ago);
        }
    }

    fn send_value(
        &self,
        peers: &[Peer],
        links: &Links,
        index: usize,
        group: u64,
        norm: f64,
        ago: u64,
    ) {
        let key = self.spec.params[index].key;
        let said = self.news(links, index, group, norm, ago);
        peers
            .iter()
            .filter(|p| p.keys.iter().any(|(k, g)| k == key && *g == group))
            .for_each(|p| self.send(p.port, &said));
    }

    // Says to every instance what the editor wanted said to all, and
    // says it once more a second on.
    fn broadcast(&mut self, links: &Links, again: bool) {
        let fresh = match links.tells.lock() {
            Ok(mut tells) => std::mem::take(&mut *tells),
            Err(_) => return,
        };
        let repeat = match again {
            true => std::mem::take(&mut self.told),
            false => Vec::new(),
        };
        if fresh.is_empty() && repeat.is_empty() {
            return;
        }
        let peers = links.peers();
        for said in repeat.iter().chain(&fresh) {
            peers.iter().for_each(|p| self.send(p.port, said));
        }
        self.told.extend(fresh);
    }

    // Does what the editor asked: a peer that joins is sent where the
    // setting is now, so the two agree from the start. A datagram may
    // be lost, and a person's tick with it, so what was asked is kept
    // and said again each time this instance says it is here, until
    // the peer's own account of itself shows it done or a few seconds
    // have gone.
    fn ask(&mut self, shared: &Shared, links: &Links) {
        let fresh = match links.asks.lock() {
            Ok(mut asks) => std::mem::take(&mut *asks),
            Err(_) => return,
        };
        if fresh.is_empty() {
            return;
        }
        let peers = links.peers();
        let now = Instant::now();
        for (uid, said) in fresh {
            self.say(shared, links, &peers, uid, &said);
            self.asked.push((uid, said, now));
        }
        self.announce(links, false);
    }

    fn say(&self, shared: &Shared, links: &Links, peers: &[Peer], uid: u64, said: &Said) {
        let Some(peer) = peers.iter().find(|p| p.uid == uid) else {
            return;
        };
        let Said::Join { key, group, .. } = said else {
            return self.send(peer.port, said);
        };
        let value = self.index_of(key).and_then(|i| Some((i, shared.value(i)?)));
        let stands = value
            .filter(|_| keeps_distance(*group))
            .map(|(index, norm)| self.stands(links, index, norm));
        let join = Said::Join {
            key: key.clone(),
            group: *group,
            stands,
        };
        self.send(peer.port, &join);
        if let Some((index, norm)) = value {
            self.send(peer.port, &self.news(links, index, *group, norm, 0));
        }
    }

    // Whether a peer's own account of itself shows what was asked.
    fn done(peers: &[Peer], uid: u64, said: &Said) -> bool {
        let group_of = |key: &str| {
            peers
                .iter()
                .find(|p| p.uid == uid)
                .and_then(|p| p.keys.iter().find(|(k, _)| k == key))
                .map(|(_, group)| *group)
        };
        match said {
            Said::Join { key, group, .. } => group_of(key) == Some(*group),
            Said::Leave { key } => group_of(key).is_none_or(|group| group == 0),
            _ => true,
        }
    }

    // Says again whatever was asked and is not yet so.
    fn ask_again(&mut self, shared: &Shared, links: &Links) {
        if self.asked.is_empty() {
            return;
        }
        let peers = links.peers();
        self.asked.retain(|(_, _, at)| at.elapsed() < ASKED_FOR);
        for (uid, said, _) in &self.asked {
            self.say(shared, links, &peers, *uid, said);
        }
    }

    // Lets go of what a peer now shows done. A peer that has just
    // joined is sent where the setting is at this moment: it may have
    // moved between the asking and the joining, and a move made while
    // this instance did not yet know the peer was in the group was
    // told to no one.
    fn settle(&mut self, shared: &Shared, links: &Links) {
        if self.asked.is_empty() {
            return;
        }
        let peers = links.peers();
        let (done, waiting): (Vec<_>, Vec<_>) = std::mem::take(&mut self.asked)
            .into_iter()
            .partition(|(uid, said, _)| Self::done(&peers, *uid, said));
        self.asked = waiting;
        for (uid, said, _) in done {
            let Said::Join { key, group, .. } = said else {
                continue;
            };
            let value = self
                .index_of(&key)
                .and_then(|i| Some((i, shared.value(i)?)));
            let port = peers.iter().find(|p| p.uid == uid).map(|p| p.port);
            if let (Some((index, norm)), Some(port)) = (value, port) {
                self.send(port, &self.news(links, index, group, norm, 0));
            }
        }
    }

    fn forget(&mut self, links: &Links) {
        let now = Instant::now();
        let before = self.seen.len();
        self.seen.retain(|(_, at)| now.duration_since(*at) < KEPT);
        if self.seen.len() == before {
            return;
        }
        if let Ok(mut peers) = links.peers.lock() {
            peers.retain(|p| self.seen.iter().any(|(uid, _)| *uid == p.uid));
        }
        links.changed();
    }
}

/// Linking, running for one instance. Dropping it stops the thread and
/// waits for it to end. An instance must hold this for as long as it
/// lives and no longer: a host may unload the plugin's library the
/// moment its last instance is gone, and a thread still running then
/// would be running code that is no longer there.
pub struct Running {
    stop: Arc<AtomicBool>,
    thread: Option<std::thread::JoinHandle<()>>,
}

impl Drop for Running {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Release);
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
    }
}

// The first port nobody has. Never one that waits for so long and no
// longer: Windows may still finish a read that was given up on, and
// writes how long it was to where the thread's stack was then, over
// whatever is there now. It took a host down with many of ours open.
fn listens() -> Option<(UdpSocket, u16)> {
    (FIRST_PORT..FIRST_PORT + PORTS)
        .find_map(|port| Some((UdpSocket::bind(to(port)).ok()?, port)))
        .filter(|(socket, _)| socket.set_nonblocking(true).is_ok())
}

/// Starts linking for one instance, and tending to what it sends and
/// takes. Nothing is linked if every port is taken.
pub fn start(shared: &Arc<Shared>, spec: Spec) -> Option<Running> {
    let Some((socket, port)) = listens() else {
        // Nothing is linked, and it can send and take all the same.
        return tending(shared);
    };
    let stop = Arc::new(AtomicBool::new(false));
    let stopped = stop.clone();
    let weak = Arc::downgrade(shared);
    let links = &shared.scope().links;
    links.own();
    let mut station = Station {
        last: shared.values(),
        moved: vec![None; shared.values().len()],
        left: vec![None; shared.values().len()],
        spec,
        shared: weak,
        socket,
        port,
        seen: Vec::new(),
        asked: Vec::new(),
        told: Vec::new(),
        said: Instant::now(),
        turn: 0,
        asking: Asking::default(),
        telling: Telling::default(),
    };
    let run = move || {
        // Room for the longest there is: every setting of an equaliser,
        // each linked.
        let mut buf = vec![0u8; 65_536];
        let mut first = true;
        let mut trying = crate::look::Trying::default();
        let mut tended = Instant::now();
        loop {
            if stopped.load(Ordering::Acquire) {
                return;
            }
            let Some(shared) = station.shared.upgrade() else {
                return;
            };
            let scope = shared.scope();
            let links = &scope.links;
            if first || station.said.elapsed() >= SAYS {
                station.announce(links, first);
                first = false;
                station.forget(links);
                station.ask_again(&shared, links);
                station.tell_again(&shared, links);
                station.broadcast(links, true);
            }
            // Takes what is already there, and where that is nothing
            // waits a tick for some.
            let mut waited = false;
            let mut refused = 0;
            loop {
                let (n, from) = match station.socket.recv_from(&mut buf) {
                    Ok(got) => got,
                    // Windows answers a datagram sent to a port no one
                    // holds by failing a later read here, once for
                    // each, and saying it is here to hundreds of
                    // ports leaves that many waiting in front of what
                    // the peers said. They are stepped over, not
                    // taken for an empty queue.
                    Err(e) if e.kind() == ErrorKind::ConnectionReset && refused < 1024 => {
                        refused += 1;
                        continue;
                    }
                    Err(e) if e.kind() == ErrorKind::WouldBlock && !waited => {
                        waited = true;
                        std::thread::sleep(TICK);
                        continue;
                    }
                    Err(_) => break,
                };
                let ours = from.ip().is_loopback();
                let said = std::str::from_utf8(&buf[..n]).ok().and_then(decode);
                if let (true, Some(said)) = (ours, said) {
                    station.hear(said, &shared, links);
                }
                waited = true;
            }
            station.ask(&shared, links);
            station.broadcast(links, false);
            station.settle(&shared, links);
            station.tell(&shared, links);
            station.show(&shared, links);
            if tended.elapsed() >= TENDS || scope.sends.hurried() {
                scope.sends.tend(&shared);
                scope.looks.tend(&shared, &mut trying);
                tended = Instant::now();
            }
        }
    };
    spawned(stop, run)
}

fn spawned(stop: Arc<AtomicBool>, run: impl FnOnce() + Send + 'static) -> Option<Running> {
    let thread = std::thread::Builder::new()
        .name("dap-link".into())
        .spawn(run)
        .ok()?;
    Some(Running {
        stop,
        thread: Some(thread),
    })
}

// What there is to do for one instance that cannot be linked.
fn tending(shared: &Arc<Shared>) -> Option<Running> {
    let stop = Arc::new(AtomicBool::new(false));
    let (stopped, weak) = (stop.clone(), Arc::downgrade(shared));
    spawned(stop, move || {
        let mut trying = crate::look::Trying::default();
        while !stopped.load(Ordering::Acquire) {
            let Some(shared) = weak.upgrade() else {
                return;
            };
            shared.scope().sends.tend(&shared);
            shared.scope().looks.tend(&shared, &mut trying);
            drop(shared);
            std::thread::sleep(TENDS);
        }
    })
}

/// Tends to one instance's being looked at and to nothing else, for a
/// test: it is asked at once, by itself. Over when what is given back
/// is dropped.
pub fn tend_looks(shared: &Arc<Shared>) -> Option<Running> {
    let stop = Arc::new(AtomicBool::new(false));
    let (stopped, weak) = (stop.clone(), Arc::downgrade(shared));
    spawned(stop, move || {
        let mut trying = crate::look::Trying::default();
        while !stopped.load(Ordering::Acquire) {
            let Some(shared) = weak.upgrade() else {
                return;
            };
            shared.scope().looks.wanted();
            shared.scope().looks.tend(&shared, &mut trying);
            drop(shared);
            std::thread::sleep(TICK);
        }
    })
}

/// Whether a setting may be linked at all: a meter is not a setting.
pub fn linkable(kind: &Kind) -> bool {
    !matches!(kind, Kind::Level | Kind::Fraction)
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use crate::{Info, Param, Role, list, range};

    const INFO: Info = Info {
        name: "Linked",
        vendor: "",
        url: "",
        description: "",
        version: "",
        clap_id: "",
        vst3_processor: [0; 4],
        vst3_controller: [0; 4],
        role: Role::Effect,
        audio_in: 2,
        audio_out: 2,
        midi_in: false,
        midi_out: false,
        size: (1, 1),
        min_size: (1, 1),
    };

    static WIDE: [Param; 2] = [
        range(1, "drive", "Drive", "", (0.0, 24.0, 0.0), "dB"),
        list(2, "bypass", "Bypass", "", &["Off", "On"], 0),
    ];
    // The same keys in another plugin, with a narrower Drive.
    static NARROW: [Param; 2] = [
        list(7, "bypass", "Bypass", "", &["Off", "On"], 0),
        range(9, "drive", "Drive", "", (0.0, 12.0, 0.0), "dB"),
    ];

    // `text` as one in this test's own process would say it.
    fn here(text: &str) -> String {
        text.replacen(MAGIC, magic(), 1)
    }

    #[test]
    fn a_test_speaks_to_no_plugin_that_a_person_has_open() {
        let said = Said::Take {
            plugin: String::new(),
            key: "render".into(),
            plain: 1.0,
        };
        // As a plugin in a host says it, and as this test does.
        let live = "DAP1\ttake\t\trender\t1";
        assert_eq!(decode(live), None);
        assert_eq!(encode(&said), here(live));
        assert_ne!(here(live), live);
        assert_eq!(decode(&here(live)), Some(said));
    }

    pub(crate) fn spec(params: &'static [Param]) -> Spec {
        Spec {
            info: &INFO,
            params,
            own: params.len(),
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

    // An instance, and its linking for as long as this is held.
    struct Instance(Arc<Shared>, #[allow(dead_code)] Option<Running>);

    impl std::ops::Deref for Instance {
        type Target = Shared;
        fn deref(&self) -> &Shared {
            &self.0
        }
    }

    fn instance(params: &'static [Param]) -> Instance {
        let shared = Arc::new(Shared::new(&spec(params)));
        let running = start(&shared, spec(params));
        assert!(running.is_some(), "a port to link on");
        Instance(shared, running)
    }

    // Waits for `done`: the threads are real.
    fn until(done: impl Fn() -> bool) -> bool {
        let from = Instant::now();
        // Other tests' instances are on the same ports, and a busy
        // machine drops datagrams: generous, and never the usual case.
        while from.elapsed() < Duration::from_secs(10) {
            if done() {
                return true;
            }
            std::thread::sleep(Duration::from_millis(5));
        }
        false
    }

    #[test]
    fn one_asked_over_the_links_lets_itself_be_looked_at_and_says_its_number() {
        let (asks, asked) = (instance(&WIDE), instance(&NARROW));
        let keep = Arc::new(crate::Keep::new(|_| None));
        let room = Arc::new(crate::look::Room::own());
        asked.scope().looks.open(spec(&NARROW), &keep);
        asked.scope().looks.open_in(room.clone());
        asked.scope().sends.call("The kick");
        let look = crate::look::Look::into(room);
        let uid = asked.scope().links.uid();
        let until = Instant::now() + Duration::from_secs(10);
        while !look.here() {
            assert!(Instant::now() < until, "it never answered");
            asks.scope().links.have_look(uid);
            std::thread::sleep(Duration::from_millis(20));
        }
        let id = look.about().id;
        assert_ne!(id, 0);
        let known = || {
            let peers = asks.scope().links.peers();
            let peer = peers.into_iter().find(|p| p.uid == uid);
            peer.is_some_and(|p| p.id == id && p.called == "The kick")
        };
        while !known() {
            assert!(Instant::now() < until, "it never said its number");
            std::thread::sleep(Duration::from_millis(20));
        }
        assert!(!asks.scope().looks.on(), "nobody looks at the one asking");
        // And so is one that it holds, which has no ear of its own.
        let guest = crate::look::Guest::new(Arc::new(|_, _| None));
        asked.scope().looks.host_to(std::slice::from_ref(&guest));
        while !guest.is_wanted() {
            assert!(Instant::now() < until, "it was never passed on");
            asks.scope().links.have_look_in(uid, guest.uid());
            std::thread::sleep(Duration::from_millis(20));
        }
    }

    #[test]
    fn what_is_said_survives_the_wire_and_what_is_not_ours_is_ignored() {
        let cases = [
            Said::Here(Peer {
                uid: 77,
                name: "Under tow".into(),
                port: 47_311,
                track: "Drum Bus".into(),
                called: String::new(),
                id: 0,
                keeps: true,
                order: Some(4),
                colour: Some(0xE0_40_7F),
                keys: vec![("drive".into(), 0), ("bypass".into(), 901)],
            }),
            Said::Here(Peer {
                uid: 1,
                name: "Bare".into(),
                port: 1,
                track: String::new(),
                called: String::new(),
                id: 0,
                keeps: false,
                order: None,
                colour: None,
                keys: vec![],
            }),
            Said::Set {
                group: 901,
                key: "drive".into(),
                plain: -12.5,
                ago: 0,
            },
            Said::Join {
                key: "bypass".into(),
                group: 4_503_599_627_370_495,
                stands: None,
            },
            Said::Join {
                key: "drive".into(),
                group: 9 | KEEPS,
                stands: Some(-3.5),
            },
            Said::Stands {
                group: 9 | KEEPS,
                key: "drive".into(),
                stands: 28.0,
                ago: 1010,
            },
            Said::Leave { key: "mix".into() },
            Said::Watch {
                port: 47_312,
                have: 12,
            },
            Said::Rows {
                uid: 5,
                from: 12,
                of: 14,
                own: 3,
                lines: vec!["setting\tdrive\tDrive".into(), "meter\tout".into()],
            },
            Said::Values {
                uid: 5,
                values: vec![0.0, 1.0, 0.1234567],
            },
            Said::Levels {
                uid: 5,
                levels: vec![],
            },
            Said::Heard {
                uid: 5,
                heard: vec![-12.0, -96.0],
            },
            Said::Put {
                key: "drive".into(),
                norm: 0.25,
            },
        ];
        for said in cases {
            assert_eq!(decode(&encode(&said)), Some(said));
        }
        for junk in [
            "",
            "hello",
            "DAP1",
            "DAP1\tset\t1\tdrive\tNaN",
            "DAP1\tset\tx\tdrive\t1",
            "DAP1\tstands\t1\tdrive\tinf",
            "DAP1\tjoin\tdrive\t1\tNaN",
            "DAP2\tleave\tmix",
            "DAP1\trule\tlouder\t1",
            "DAP1\trule\trenders-best\tyes",
            "DAP1\there\t1\t2\tName\tdrive",
            "DAP1\tvalues\t1\t0.5,NaN",
            "DAP1\tput\tdrive\tinf",
        ] {
            assert_eq!(decode(&here(junk)), None, "{junk:?}");
        }
        // An instance from before tracks were told is still heard.
        let old = decode(&here("DAP1\there\t5\t6\tOld\tmix=0")).expect("heard");
        assert_eq!(
            old,
            Said::Here(Peer {
                uid: 5,
                name: "Old".into(),
                port: 6,
                track: String::new(),
                called: String::new(),
                id: 0,
                keeps: false,
                order: None,
                colour: None,
                keys: vec![("mix".into(), 0)],
            })
        );
    }

    #[test]
    fn a_read_of_the_links_is_never_left_unfinished() {
        let (socket, _) = listens().expect("a port is free");
        // Every one of them has an answer at once: none is given up on.
        for _ in 0..100 {
            let began = Instant::now();
            let got = socket.recv_from(&mut [0; 16]).map_err(|e| e.kind());
            let nothing = matches!(got, Err(ErrorKind::WouldBlock));
            if nothing && began.elapsed() < TICK / 4 {
                return;
            }
        }
        panic!("it waits for one");
    }

    #[test]
    fn two_instances_find_each_other_and_a_linked_setting_moves_both() {
        let (a, b) = (instance(&WIDE), instance(&NARROW));
        let (la, lb) = (a.scope(), b.scope());
        let b_uid = lb.links.uid();
        assert!(until(|| la.links.peers().iter().any(|p| p.uid == b_uid)));
        assert!(until(|| !lb.links.peers().is_empty()));

        // Bypass is setting 1 here and setting 0 there: it is the key
        // that is linked. The one asked to join takes the other's
        // value at once.
        a.set(1, 1.0);
        la.links.tie(1, "bypass", b_uid, false);
        assert!(until(|| lb.links.group(0) == la.links.group(1)));
        assert_ne!(la.links.group(1), 0);
        assert!(until(|| b.value(0) == Some(1.0)));
        // And it is told to its host as an editor's move would be.
        assert_eq!(b.take_edit(0), BEGIN | SET | END);

        // Either end moves the other.
        b.set(0, 0.0);
        assert!(until(|| a.value(1) == Some(0.0)));
        a.set(1, 1.0);
        assert!(until(|| b.value(0) == Some(1.0)));

        // What is not linked does not move.
        a.set(0, 0.5);
        std::thread::sleep(Duration::from_millis(100));
        assert_eq!(b.value(1), Some(0.0));

        // Unlinked, it stays where it was left.
        la.links.untie(1, "bypass", Some(b_uid));
        assert!(until(|| lb.links.group(0) == 0));
        a.set(1, 0.0);
        std::thread::sleep(Duration::from_millis(100));
        assert_eq!(b.value(0), Some(1.0));
    }

    #[test]
    fn a_move_is_told_again_only_while_fresh_linked_and_where_it_was_put() {
        let ms = Duration::from_millis;
        // (where it was put, where it is, its group, how long ago)
        let cases = [
            (0.5, Some(0.5), 7, ms(1000), true),
            (0.5, Some(0.5), 7, ms(2000), true),
            // Told for long enough.
            (0.5, Some(0.5), 7, ms(3000), false),
            // Moved since, here or by a peer: that move is the news.
            (0.5, Some(0.6), 7, ms(1000), false),
            // Unlinked since.
            (0.5, Some(0.5), 0, ms(1000), false),
            (0.5, None, 7, ms(1000), false),
        ];
        for (put, now, group, age, want) in cases {
            assert_eq!(
                tells_again(put, now, group, age),
                want,
                "{now:?} {group} {age:?}"
            );
        }
    }

    #[test]
    fn a_value_crosses_in_its_own_units_and_stops_at_the_others_range() {
        let (a, b) = (instance(&WIDE), instance(&NARROW));
        let (la, lb) = (a.scope(), b.scope());
        let b_uid = lb.links.uid();
        assert!(until(|| la.links.peers().iter().any(|p| p.uid == b_uid)));
        la.links.tie(0, "drive", b_uid, false);
        assert!(until(|| lb.links.group(1) != 0));

        // 6 dB of 24 here is 6 dB of 12 there.
        a.set(0, 0.25);
        assert!(until(|| b.value(1) == Some(0.5)));
        // 18 dB is more than there is there.
        a.set(0, 0.75);
        assert!(until(|| b.value(1) == Some(1.0)));
    }

    // A setting's value in its own units, as near as a test needs.
    fn at(shared: &Shared, params: &[Param], index: usize) -> f64 {
        let plain = params[index].plain(shared.value(index).unwrap());
        (plain * 1000.0).round() / 1000.0
    }

    fn put(shared: &Shared, params: &[Param], index: usize, plain: f64) {
        shared.set(index, params[index].normalized(plain));
    }

    // Two that have heard of each other.
    fn met(a: &Instance, b: &Instance) -> u64 {
        let (la, lb) = (a.scope(), b.scope());
        let (a_uid, b_uid) = (la.links.uid(), lb.links.uid());
        assert!(until(|| la.links.peers().iter().any(|p| p.uid == b_uid)));
        assert!(until(|| lb.links.peers().iter().any(|p| p.uid == a_uid)));
        b_uid
    }

    #[test]
    fn a_link_can_keep_the_distance_between_its_ends() {
        let (a, b) = (instance(&WIDE), instance(&NARROW));
        let (la, lb) = (a.scope(), b.scope());
        let b_uid = met(&a, &b);
        put(&a, &WIDE, 0, 10.0);
        put(&b, &NARROW, 1, 4.0);
        la.links.tie(0, "drive", b_uid, true);
        assert!(until(|| lb.links.group(1) == la.links.group(0)));
        assert!(keeps_distance(la.links.group(0)));
        // Joining moves neither.
        std::thread::sleep(Duration::from_millis(100));
        assert_eq!((at(&a, &WIDE, 0), at(&b, &NARROW, 1)), (10.0, 4.0));

        // Either end takes the other with it, six apart.
        put(&a, &WIDE, 0, 12.0);
        assert!(until(|| at(&b, &NARROW, 1) == 6.0));
        assert_eq!(b.take_edit(1), BEGIN | SET | END);
        put(&b, &NARROW, 1, 3.0);
        assert!(until(|| at(&a, &WIDE, 0) == 9.0));

        // One more joins at a distance of its own.
        let c = instance(&WIDE);
        let c_uid = met(&b, &c);
        put(&c, &WIDE, 0, 20.0);
        lb.links.tie(1, "drive", c_uid, true);
        assert!(until(|| c.scope().links.group(0) == la.links.group(0)));
        put(&a, &WIDE, 0, 10.0);
        assert!(until(|| at(&b, &NARROW, 1) == 4.0));
        assert!(until(|| at(&c, &WIDE, 0) == 21.0));
    }

    #[test]
    fn one_taken_alone_starts_from_where_it_is_though_no_thread_has_seen_it() {
        let param = &WIDE[0];
        let (low, high) = (param.plain(0.0), param.plain(1.0));
        let group = KEEPS | 5;
        // Where the group was last known to stand, how far from it this
        // end is, where it is now, and where the group stands then.
        let cases = [
            (None, 2.0, low + 10.0, low + 8.0),
            (Some(low + 1.0), 2.0, low + 10.0, low + 8.0),
            (Some(low + 8.0), 2.0, low + 10.0, low + 8.0),
            // At its limit the group is still where it was.
            (Some(high), 3.0, high, high),
        ];
        for (stands, apart, now, want) in cases {
            let scope = crate::scope::Scope::default();
            scope.links.set_tied(
                0,
                Tied {
                    group,
                    apart,
                    stands,
                },
            );
            scope.links.go_alone(0, param, param.normalized(now));
            let got = scope.links.tied(0).stands.unwrap();
            assert!((got - want).abs() < 1e-3, "{got} from {stands:?}");
            assert!(scope.links.is_alone(0));
        }
    }

    #[test]
    fn one_end_is_moved_alone_and_keeps_its_new_distance() {
        let (a, b) = (instance(&WIDE), instance(&NARROW));
        let (la, lb) = (a.scope(), b.scope());
        let b_uid = met(&a, &b);
        put(&a, &WIDE, 0, 10.0);
        put(&b, &NARROW, 1, 4.0);
        la.links.tie(0, "drive", b_uid, true);
        assert!(until(|| lb.links.group(1) == la.links.group(0)));
        let group = la.links.group(0);
        let norm = |plain| WIDE[0].normalized(plain);

        la.links.go_alone(0, &WIDE[0], norm(10.0));
        put(&a, &WIDE, 0, 12.0);
        assert!(until(|| la.links.tied(0).apart == 2.0));
        // Taken alone, it follows the others all the same.
        put(&b, &NARROW, 1, 5.0);
        assert!(until(|| at(&a, &WIDE, 0) == 13.0));
        // The host brings the last of it round after it is let go.
        la.links.go_with(0, norm(14.0));
        std::thread::sleep(Duration::from_millis(60));
        put(&a, &WIDE, 0, 14.0);
        assert!(until(|| la.links.lone(0) == WITH));
        assert_eq!((la.links.group(0), at(&b, &NARROW, 1)), (group, 5.0));

        // Nine apart now, either way.
        put(&a, &WIDE, 0, 15.0);
        assert!(until(|| at(&b, &NARROW, 1) == 6.0));
        put(&b, &NARROW, 1, 4.0);
        assert!(until(|| at(&a, &WIDE, 0) == 13.0));

        // One that is linked to nothing, or is a choice, has no others.
        let (alone, one) = (Links::default(), &WIDE[0]);
        alone.go_alone(0, one, 0.5);
        assert!(!alone.is_alone(0));
        // One let go at a value it never comes to is not left out.
        la.links.go_alone(0, &WIDE[0], norm(13.0));
        la.links.go_with(0, norm(20.0));
        assert!(until(|| la.links.lone(0) == WITH));
        // Unlinked while it is alone, it is not so when linked again.
        la.links.go_alone(0, &WIDE[0], norm(13.0));
        la.links.untie(0, "drive", None);
        assert!(!la.links.is_alone(0));
    }

    #[test]
    fn an_end_taken_alone_while_it_is_being_read_is_left_for_the_next_time() {
        let lone = std::cell::Cell::new(WITH);
        let read = |then: u8| {
            at_once(
                || lone.get(),
                || {
                    lone.set(then);
                    Some(0.9)
                },
            )
        };
        assert_eq!(read(WITH), Some((WITH, 0.9)));
        assert_eq!(read(ALONE), None);
        assert_eq!(read(ALONE), Some((ALONE, 0.9)));
        assert_eq!(read(LEFT), None);
        assert_eq!(at_once(|| WITH, || None), None);
    }

    #[test]
    fn an_end_of_a_link_at_one_value_moved_alone_makes_it_one_that_keeps_distance() {
        let (a, b, c) = (instance(&WIDE), instance(&NARROW), instance(&WIDE));
        let (la, lb, lc) = (a.scope(), b.scope(), c.scope());
        let (b_uid, c_uid) = (met(&a, &b), met(&a, &c));
        put(&a, &WIDE, 0, 6.0);
        la.links.tie(0, "drive", b_uid, false);
        la.links.tie(0, "drive", c_uid, false);
        assert!(until(
            || at(&b, &NARROW, 1) == 6.0 && at(&c, &WIDE, 0) == 6.0
        ));
        // Each has to be known to be in it before it can be asked over.
        let group = la.links.group(0);
        let known = || {
            let peers = la.links.peers();
            let held = |peer: &&Peer| peer.keys.contains(&("drive".into(), group));
            peers.iter().filter(held).count() == 2
        };
        assert!(until(known));

        la.links.go_alone(0, &WIDE[0], WIDE[0].normalized(6.0));
        put(&a, &WIDE, 0, 9.0);
        la.links.go_with(0, WIDE[0].normalized(9.0));
        let new = la.links.group(0);
        assert!(keeps_distance(new));
        assert!(until(
            || lb.links.group(1) == new && lc.links.group(0) == new
        ));
        assert!(until(|| la.links.lone(0) == WITH));
        std::thread::sleep(Duration::from_millis(100));
        assert_eq!((at(&b, &NARROW, 1), at(&c, &WIDE, 0)), (6.0, 6.0));

        put(&c, &WIDE, 0, 4.0);
        assert!(until(
            || at(&a, &WIDE, 0) == 7.0 && at(&b, &NARROW, 1) == 4.0
        ));
    }

    #[test]
    fn an_end_at_its_limit_goes_back_to_its_distance_and_so_does_one_saved_there() {
        let (a, b) = (instance(&WIDE), instance(&NARROW));
        let (la, lb) = (a.scope(), b.scope());
        let b_uid = met(&a, &b);
        put(&a, &WIDE, 0, 10.0);
        put(&b, &NARROW, 1, 8.0);
        la.links.tie(0, "drive", b_uid, true);
        assert!(until(|| lb.links.group(1) == la.links.group(0)));

        // Two under, as far as twelve and no further.
        put(&a, &WIDE, 0, 22.0);
        assert!(until(|| at(&b, &NARROW, 1) == 12.0));
        assert!(until(|| lb.links.tied(1).stands == Some(22.0)));

        // Saved while it is there and opened again: it moves no one.
        let saved = crate::state::encode_linked(&spec(&NARROW), &b.values(), &[], &b.links());
        drop(b);
        let b = instance(&NARROW);
        met(&a, &b);
        b.set_all(&crate::state::decode(&spec(&NARROW), &saved).unwrap());
        b.set_links(&crate::state::linked(&spec(&NARROW), &saved));
        let group = la.links.group(0);
        assert_eq!(b.scope().links.group(1), group);
        let b_uid = b.scope().links.uid();
        let known = || {
            let peers = la.links.peers();
            let peer = peers.into_iter().find(|p| p.uid == b_uid);
            peer.is_some_and(|p| p.keys.contains(&("drive".into(), group)))
        };
        assert!(until(known));
        assert_eq!((at(&a, &WIDE, 0), at(&b, &NARROW, 1)), (22.0, 12.0));

        // One that joins from the end at its limit is told where the
        // group stands, not where that end does.
        let c = instance(&WIDE);
        let c_uid = met(&b, &c);
        put(&c, &WIDE, 0, 5.0);
        b.scope().links.tie(1, "drive", c_uid, true);
        assert!(until(|| c.scope().links.group(0) == group));

        put(&a, &WIDE, 0, 23.0);
        assert!(until(|| at(&c, &WIDE, 0) == 6.0));
        assert_eq!(at(&b, &NARROW, 1), 12.0);
        // And with room again, two under again.
        put(&a, &WIDE, 0, 9.0);
        assert!(until(|| at(&b, &NARROW, 1) == 7.0));
        assert!(until(|| at(&c, &WIDE, 0) == 0.0));
        put(&a, &WIDE, 0, 20.0);
        assert!(until(|| at(&c, &WIDE, 0) == 3.0));
    }

    #[test]
    fn a_distance_is_a_ratio_for_a_pitch_and_a_difference_for_the_rest() {
        let tone = range(1, "tone", "Tone", "", (20.0, 20_000.0, 1000.0), "Hz").skew(3.0);
        let guard = range(2, "guard", "Guard", "", (0.0, 300.0, 0.0), "Hz");
        let drive = range(3, "drive", "Drive", "", (-12.0, 12.0, 0.0), "dB");
        // (the setting, where it is, where the group stands, where the
        // group goes, where that puts the setting)
        let cases = [
            (&tone, 200.0, 100.0, 1000.0, 2000.0),
            (&tone, 50.0, 100.0, 1000.0, 500.0),
            (&tone, 200.0, 100.0, 15_000.0, 20_000.0),
            // A group taken under where a pitch can be.
            (&tone, 200.0, 100.0, -5.0, 20.0),
            (&guard, 120.0, 100.0, 50.0, 70.0),
            (&drive, 3.0, -1.0, 2.0, 6.0),
            (&drive, 3.0, -1.0, 11.0, 12.0),
        ];
        for (param, is, stood, goes, want) in cases {
            let off = apart(param, is, stood);
            let got = param.plain(placed(param, goes, off));
            assert!((got - want).abs() < 1e-6, "{} {goes}: {got}", param.key);
            assert!((stands(param, is, off) - stood).abs() < 1e-9);
        }
    }

    #[test]
    fn a_link_of_the_plain_kind_is_never_taken_for_one_that_keeps_its_distance() {
        for salt in 0..2000 {
            assert!(!keeps_distance(fresh(salt)));
        }
        const { assert!((GROUPS - 1) as f64 as u64 == GROUPS - 1) };
        let links = Links::default();
        links.tie(0, "drive", 1, false);
        let plain = links.group(0);
        assert!(plain != 0 && !keeps_distance(plain));
        // Linked with one more, it is the same group; made the other
        // kind, it is another, which the next joins too.
        links.tie(0, "drive", 2, false);
        assert_eq!(links.group(0), plain);
        links.tie(0, "drive", 1, true);
        let keeps = links.group(0);
        assert!(keeps_distance(keeps) && keeps < GROUPS);
        links.tie(0, "drive", 2, true);
        assert_eq!(links.group(0), keeps);
        links.untie(0, "drive", None);
        assert_eq!(links.tied(0), Tied::default());
    }

    // Stands in for a peer: says what it is told to say to one
    // instance, and hears all that one says to it.
    struct Listener {
        socket: UdpSocket,
        port: u16,
        theirs: u16,
    }

    impl Listener {
        const UID: u64 = 77;

        fn to(instance: &Instance) -> Self {
            let (socket, port) = (FIRST_PORT..FIRST_PORT + PORTS)
                .find_map(|port| Some((UdpSocket::bind(to(port)).ok()?, port)))
                .expect("a port to listen on");
            let wait = Some(Duration::from_millis(60));
            socket.set_read_timeout(wait).unwrap();
            let own = instance.scope().links.uid();
            let mut new = Self {
                socket,
                port,
                theirs: 0,
            };
            let from = Instant::now();
            while new.theirs == 0 {
                assert!(from.elapsed() < Duration::from_secs(10), "never met");
                if let Some(Said::Here(peer)) = new.hears()
                    && peer.uid == own
                {
                    new.theirs = peer.port;
                }
            }
            new
        }

        fn hears(&self) -> Option<Said> {
            let mut buf = vec![0u8; 32_768];
            let (n, _) = self.socket.recv_from(&mut buf).ok()?;
            decode(std::str::from_utf8(&buf[..n]).ok()?)
        }

        fn says(&self, said: &Said) {
            let _ = self
                .socket
                .send_to(encode(said).as_bytes(), to(self.theirs));
        }

        // Has the instance know that its own Drive is in `group`.
        fn is_in(&self, group: u64, instance: &Instance) {
            let here = Said::Here(Peer {
                uid: Self::UID,
                name: "Listens".into(),
                port: self.port,
                track: String::new(),
                called: String::new(),
                id: 0,
                keeps: true,
                order: Some(4),
                colour: Some(0xE0_40_7F),
                keys: vec![("drive".into(), group)],
            });
            assert!(until(|| {
                self.says(&here);
                let peers = instance.scope().links.peers();
                let me = peers.into_iter().find(|p| p.uid == Self::UID);
                me.is_some_and(|p| p.keys == [("drive".to_string(), group)])
            }));
        }

        // What it is told of `group` next, as it stands: `None` if
        // nothing is within `wait`.
        fn told_of(&self, group: u64, wait: Duration) -> Option<f64> {
            let from = Instant::now();
            while from.elapsed() < wait {
                match self.hears() {
                    Some(Said::Set {
                        group: g, plain, ..
                    }) if g == group => return Some(plain),
                    Some(Said::Stands {
                        group: g, stands, ..
                    }) if g == group => return Some(stands),
                    _ => {}
                }
            }
            None
        }
    }

    const SOON: Duration = Duration::from_millis(60);
    const LONG: Duration = Duration::from_secs(10);

    #[test]
    fn one_moved_the_moment_before_it_joins_does_not_tell_the_group_where_it_was() {
        // Told late, or again a second on, it would put back whatever
        // another end had been moved to since.
        let joins = instance(&WIDE);
        let peer = Listener::to(&joins);
        for go in 1..=20u64 {
            let group = if go % 2 == 0 { go } else { go | KEEPS };
            peer.is_in(group, &joins);
            put(&joins, &WIDE, 0, go as f64);
            peer.says(&Said::Join {
                key: "drive".into(),
                group,
                stands: keeps_distance(group).then_some(3.0),
            });
            assert!(until(|| joins.scope().links.group(0) == group));
            assert_eq!(peer.told_of(group, SOON), None, "go {go}");
            assert_eq!(at(&joins, &WIDE, 0), go as f64);
        }
        // What it is moved to from then on is told.
        put(&joins, &WIDE, 0, 5.0);
        let told = peer.told_of(joins.scope().links.group(0), LONG);
        assert!(told.is_some_and(|plain| (plain - 5.0).abs() < 1e-9));
    }

    #[test]
    fn a_move_told_again_does_not_put_back_an_end_that_has_moved_since() {
        for group in [500, 500 | KEEPS] {
            let own = instance(&WIDE);
            let peer = Listener::to(&own);
            peer.is_in(group, &own);
            own.scope().links.set_group(0, group);
            let again = |plain: f64, ago: u64| {
                let key = "drive".to_string();
                peer.says(&match keeps_distance(group) {
                    true => Said::Stands {
                        group,
                        key,
                        stands: plain,
                        ago,
                    },
                    false => Said::Set {
                        group,
                        key,
                        plain,
                        ago,
                    },
                });
            };
            put(&own, &WIDE, 0, 9.0);
            assert!(peer.told_of(group, LONG).is_some());
            // It moved after that did, so the other is the one to follow.
            for _ in 0..3 {
                again(12.0, 60_000);
                std::thread::sleep(SOON / 3);
            }
            assert_eq!(at(&own, &WIDE, 0), 9.0);
            // Before that did: its first telling was lost on the way.
            // Said until it is taken: one datagram can be lost here too.
            let taken = |plain: f64, ago: u64| {
                until(|| {
                    again(plain, ago);
                    at(&own, &WIDE, 0) == plain
                })
            };
            assert!(taken(12.0, 20));
            // And one that moved nothing itself follows either.
            assert!(taken(7.0, 60_000));
        }
    }

    #[test]
    fn a_move_told_by_one_from_before_the_age_was_told_is_taken_as_it_happens() {
        for (text, ago) in [
            ("DAP1\tset\t5\tdrive\t3", 0),
            ("DAP1\tset\t5\tdrive\t3\t1010", 1010),
            ("DAP1\tset\t5\tdrive\t3\tsoon", 0),
        ] {
            let said = Said::Set {
                group: 5,
                key: "drive".into(),
                plain: 3.0,
                ago,
            };
            assert_eq!(decode(&here(text)), Some(said), "{text}");
        }
    }

    #[test]
    fn a_move_made_in_the_moment_after_linking_is_not_lost() {
        // The asking instance is kept busy with datagrams that mean
        // nothing, as Windows keeps it busy with refusals, so that it
        // looks for moves many times before the peer's word that it
        // has joined arrives. Sixty goes, each waiting a different
        // while before the move.
        // None may be lost, and few may be late: a late one was
        // saved by the asking being said again a second on, which is
        // there for a datagram that went astray, not for this.
        let mut late = 0;
        for go in 0..60u64 {
            let (a, b) = (instance(&WIDE), instance(&NARROW));
            let (la, lb) = (a.scope(), b.scope());
            let (a_uid, b_uid) = (la.links.uid(), lb.links.uid());
            assert!(until(|| la.links.peers().iter().any(|p| p.uid == b_uid)));
            assert!(until(|| lb.links.peers().iter().any(|p| p.uid == a_uid)));
            let port = lb
                .links
                .peers()
                .iter()
                .find(|p| p.uid == a_uid)
                .unwrap()
                .port;
            let stop = Arc::new(AtomicBool::new(false));
            let stopped = stop.clone();
            let noise = std::thread::spawn(move || {
                let socket = UdpSocket::bind(to(0)).unwrap();
                while !stopped.load(Ordering::Relaxed) {
                    let _ = socket.send_to(b"noise", to(port));
                    std::thread::yield_now();
                }
            });
            la.links.tie(0, "drive", b_uid, false);
            let asked = Instant::now();
            while asked.elapsed() < Duration::from_micros(go * 4) {
                std::hint::spin_loop();
            }
            a.set(0, 0.25);
            let moved = Instant::now();
            let crossed = until(|| b.value(1) == Some(0.5));
            late += usize::from(moved.elapsed() > Duration::from_millis(500));
            stop.store(true, Ordering::Relaxed);
            noise.join().unwrap();
            assert!(crossed, "lost on go {go}");
        }
        assert!(late <= 10, "{late} of 60 moves were late");
    }

    #[test]
    fn a_default_set_reaches_the_instances_it_is_for_and_no_others() {
        use crate::{bypass, oversampling};
        const HAS: &[Param] = &[bypass(1), oversampling(2)];
        let named = |name: &'static str| {
            let info: &'static Info = Box::leak(Box::new(Info { name, ..INFO }));
            let spec = Spec { info, ..spec(HAS) };
            let shared = Arc::new(Shared::new(&spec));
            let running = start(&shared, spec).expect("a port");
            (shared, running)
        };
        let ((a, _ra), (same, _rs), (other, _ro)) = (named("One"), named("One"), named("Two"));
        let la = a.scope();
        assert!(until(|| la.links.peers().len() >= 2));
        let choice = |shared: &Shared| HAS[1].index(shared.value(1).unwrap());

        // For the plugin called One: the other One, not Two.
        assert!(la.links.make_default(Some("One"), "oversampling", 3.0));
        assert!(until(|| choice(&same) == 3));
        std::thread::sleep(Duration::from_millis(100));
        assert_eq!(choice(&other), 0);

        // For every plugin: both. A bypass is no one's default.
        assert!(la.links.make_default(None, "oversampling", 5.0));
        assert!(la.links.make_default(None, "bypass", 1.0));
        assert!(until(|| choice(&same) == 5 && choice(&other) == 5));
        std::thread::sleep(Duration::from_millis(100));
        assert_eq!((same.value(0), other.value(0)), (Some(0.0), Some(0.0)));
    }

    #[test]
    fn a_rule_reaches_every_plugin_open_and_leaves_what_each_chose() {
        use crate::{oversampling, render_best, render_quality};
        const ONE: &[Param] = &[oversampling(1), render_quality(2)];
        const TWO: &[Param] = &[render_best(7)];
        let named = |name: &'static str, params: &'static [Param]| {
            let info: &'static Info = Box::leak(Box::new(Info { name, ..INFO }));
            let spec = Spec {
                info,
                ..spec(params)
            };
            let shared = Arc::new(Shared::new(&spec));
            let running = start(&shared, spec).expect("a port");
            (shared, running)
        };
        let ((a, _ra), (b, _rb)) = (named("One", ONE), named("Two", TWO));
        // As playing, in both.
        a.set(1, ONE[1].normalized(1.0));
        b.set(0, TWO[0].normalized(1.0));
        let (la, lb) = (a.scope(), b.scope());
        assert!(until(|| la
            .links
            .peers()
            .iter()
            .any(|p| p.uid == lb.links.uid())));
        let render = |shared: &Shared, params: &[Param], index: usize| {
            let mut out = [0.0; 2];
            shared.sounding(&mut out, true);
            params[index].display(out[index])
        };

        let version = lb.links.version();
        assert!(la.links.rule(Rule::RendersBest, true));
        assert_eq!(render(&a, ONE, 1), "Best");
        assert!(until(|| render(&b, TWO, 0) == "Best"));
        assert!(lb.links.version() > version, "the page is told");
        // Theirs are where they were, and nothing is said to a host.
        assert_eq!((a.value(1), b.value(0)), (Some(1.0 / 6.0), Some(1.0)));
        assert_eq!((a.take_edit(1), b.take_edit(0)), (0, 0));

        lb.links.rule(Rule::RendersBest, false);
        assert!(until(|| render(&a, ONE, 1) == "As playing"));
        assert_eq!(render(&b, TWO, 0), "As playing");
    }

    #[test]
    fn a_rule_holds_for_an_instance_made_after_it() {
        let dir = std::env::temp_dir().join(format!("dap-link-rules-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let made = || {
            let links = Links::default();
            links.keep_in(Some(dir.clone()));
            links
        };
        made().rule(Rule::PlaysLight, true);
        assert!(made().everywhere.is_on(Rule::PlaysLight));
        assert!(!made().everywhere.is_on(Rule::RendersBest));
        made().rule(Rule::PlaysLight, false);
        assert!(!made().everywhere.is_on(Rule::PlaysLight));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_default_is_kept_where_the_instance_was_told_to_keep_them() {
        let dir = std::env::temp_dir().join(format!("dap-link-defaults-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let links = Links::default();
        // Not told where: nothing is written anywhere.
        assert!(links.make_default(None, "oversampling", 2.0));
        assert!(!dir.exists());
        links.keep_in(Some(dir.clone()));
        assert!(links.make_default(Some("One"), "oversampling", 2.0));
        let kept = std::fs::read_to_string(dir.join("One.txt")).unwrap();
        assert_eq!(kept, "oversampling\t2\n");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn an_instance_tells_the_others_which_track_it_is_on() {
        let (a, b) = (instance(&WIDE), instance(&NARROW));
        let (la, lb) = (a.scope(), b.scope());
        let b_uid = lb.links.uid();
        lb.links.set_track("  Drum Bus ");
        let heard = || {
            la.links
                .peers()
                .into_iter()
                .find(|p| p.uid == b_uid)
                .map(|p| p.track)
        };
        assert!(until(|| heard().as_deref() == Some("Drum Bus")));
        // And when the track is renamed.
        let version = la.links.version();
        lb.links.set_track("Kit");
        assert!(until(|| heard().as_deref() == Some("Kit")));
        assert!(la.links.version() > version);
    }

    #[test]
    fn an_instance_that_goes_is_forgotten() {
        let a = instance(&WIDE);
        let la = a.scope();
        let gone;
        {
            let b = instance(&NARROW);
            gone = b.scope().links.uid();
            assert!(until(|| la.links.peers().iter().any(|p| p.uid == gone)));
        }
        // That one: other tests' instances come and go beside this.
        assert!(until(|| !la.links.peers().iter().any(|p| p.uid == gone)));
    }

    // One of the others as `a` is told of it, once `done` holds of it.
    fn seen(a: &Instance, uid: u64, done: impl Fn(&others::Other) -> bool) -> bool {
        until(|| {
            a.scope().links.others.watch(&[uid]);
            let all = a.scope().links.others.all();
            all.iter().any(|one| one.uid == uid && done(one))
        })
    }

    #[test]
    fn every_other_instance_can_be_seen_and_set_from_one() {
        let (a, b) = (instance(&WIDE), instance(&NARROW));
        let uid = met(&a, &b);
        // Nothing is told until somebody looks.
        assert!(a.scope().links.others.all().is_empty());
        put(&b, &NARROW, 1, 3.0);
        assert!(seen(&a, uid, |one| one.is_whole()
            && (one.values[1] - 0.25).abs() < 1e-6));
        let all = a.scope().links.others.all();
        let one = all.iter().find(|one| one.uid == uid).unwrap();
        let said: Vec<_> = one
            .rows
            .iter()
            .zip(&one.values)
            .map(|(row, at)| (row.title.as_str(), row.text(*at)))
            .collect();
        assert_eq!(
            said,
            [("Bypass", "Off".to_string()), ("Drive", "3.00 dB".into())]
        );

        // Put from here, it is there, and that one's host is told.
        a.scope().links.others.put(uid, "drive", 0.5);
        assert!(until(|| at(&b, &NARROW, 1) == 6.0));
        assert_eq!(b.take_edit(1), BEGIN | SET | END);
        assert!(seen(&a, uid, |one| (one.values[1] - 0.5).abs() < 1e-6));
        // And what it is moved to there is told here.
        put(&b, &NARROW, 1, 9.0);
        assert!(seen(&a, uid, |one| (one.values[1] - 0.75).abs() < 1e-6));
        // What it has not is nobody's to put.
        a.scope().links.others.put(uid, "nothing", 0.5);
        std::thread::sleep(Duration::from_millis(60));
        assert_eq!(at(&b, &NARROW, 1), 9.0);
    }

    #[test]
    fn what_is_set_from_another_moves_what_it_is_linked_with() {
        let (a, b, c) = (instance(&WIDE), instance(&NARROW), instance(&WIDE));
        let uid = met(&a, &b);
        let far = met(&b, &c);
        b.scope().links.tie(1, "drive", far, false);
        assert!(until(|| c.scope().links.group(0) != 0));
        a.scope().links.others.put(uid, "drive", 1.0);
        assert!(until(|| at(&b, &NARROW, 1) == 12.0));
        assert!(until(|| at(&c, &WIDE, 0) == 12.0));
    }

    #[test]
    fn one_that_nobody_looks_at_any_longer_says_nothing_more() {
        let (a, b) = (instance(&WIDE), instance(&NARROW));
        let uid = met(&a, &b);
        assert!(seen(&a, uid, others::Other::is_whole));
        a.scope().links.others.stop();
        assert!(until(|| a.scope().links.others.all().is_empty()));
        put(&b, &NARROW, 1, 7.0);
        std::thread::sleep(Duration::from_millis(200));
        assert!(a.scope().links.others.all().is_empty());
    }

    #[test]
    fn a_list_too_long_for_one_datagram_comes_whole() {
        let rows: Vec<Param> = (0..LINKABLE as u32)
            .map(|id| {
                let key: &'static str = Box::leak(format!("setting_{id}").into_boxed_str());
                range(id, key, key, "A group with a name", (0.0, 24.0, 0.0), "dB")
            })
            .collect();
        let rows: &'static [Param] = Box::leak(rows.into_boxed_slice());
        let (a, b) = (instance(&WIDE), instance(rows));
        let uid = met(&a, &b);
        put(&b, rows, LINKABLE - 1, 12.0);
        assert!(seen(&a, uid, |one| one.is_whole()
            && one.values[LINKABLE - 1] == 0.5));
        let all = a.scope().links.others.all();
        let one = all.iter().find(|one| one.uid == uid).unwrap();
        assert!(
            one.rows
                .iter()
                .zip(rows)
                .all(|(row, own)| row.key == own.key)
        );
        assert!(others::lacking(&spec(rows), 0).len() > 1, "in pieces");
    }

    #[test]
    fn an_editor_is_told_what_is_new_and_the_whole_of_one_it_lacks() {
        let (a, b) = (instance(&WIDE), instance(&NARROW));
        let uid = met(&a, &b);
        assert!(seen(&a, uid, others::Other::is_whole));
        let links = &a.scope().links;
        let of = |from: u64| {
            let (to, news) = links.others.since(from);
            (to, news.into_iter().find(|one| one.uid == uid))
        };
        let (to, whole) = of(0);
        assert_eq!(whole.unwrap().rows.unwrap().len(), 2);
        // Nothing has moved: there is nothing to say.
        links.others.watch(&[uid]);
        assert_eq!(of(to).1, None);
        // A move is told without the list.
        put(&b, &NARROW, 1, 3.0);
        assert!(seen(&a, uid, |one| (one.values[1] - 0.25).abs() < 1e-6));
        let (to, moved) = of(to);
        let moved = moved.unwrap();
        assert_eq!((moved.rows, moved.values.unwrap().len()), (None, 2));
        // One that opened since has none of it, and says so.
        links.others.watch(&[]);
        assert!(of(to).1.unwrap().rows.is_some());
    }

    #[test]
    fn more_than_sixty_four_can_be_open_and_all_know_one_another() {
        let all: Vec<Instance> = (0..80).map(|_| instance(&NARROW)).collect();
        let uids: Vec<u64> = all.iter().map(|one| one.scope().links.uid()).collect();
        for one in [&all[0], &all[79]] {
            let own = one.scope().links.uid();
            let knows = |uid: &u64| {
                let peers = one.scope().links.peers();
                *uid == own || peers.iter().any(|peer| peer.uid == *uid)
            };
            assert!(until(|| uids.iter().all(knows)));
        }
    }

    #[test]
    fn where_a_track_stands_in_the_host_is_told() {
        let (a, b) = (instance(&WIDE), instance(&NARROW));
        let uid = met(&a, &b);
        let heard = || {
            let peers = a.scope().links.peers();
            peers.into_iter().find(|p| p.uid == uid)?.order
        };
        assert_eq!(heard(), None);
        b.scope().links.set_order(Some(0));
        assert!(until(|| heard() == Some(0)));
    }

    #[test]
    fn the_colour_a_host_has_a_track_in_is_told() {
        let (a, b) = (instance(&WIDE), instance(&NARROW));
        let uid = met(&a, &b);
        let heard = || {
            let peers = a.scope().links.peers();
            peers.into_iter().find(|p| p.uid == uid)?.colour
        };
        assert_eq!(heard(), None);
        // Black is a colour, and is not none.
        for rgb in [0xE0_40_7F, 0] {
            b.scope().links.set_colour(Some(rgb));
            assert!(until(|| heard() == Some(rgb)));
        }
    }

    #[test]
    fn how_another_sounds_is_told_while_it_is_looked_at() {
        let (a, b) = (instance(&WIDE), instance(&NARROW));
        let uid = met(&a, &b);
        b.scope().set_rate(48_000.0);
        assert!(seen(&a, uid, others::Other::is_whole));
        let plays = |level: f32| {
            for i in 0..crate::SCOPE {
                let turn = std::f32::consts::TAU * 1000.0 / 48_000.0 * i as f32;
                b.scope().push(level * turn.sin(), 0.0, 0.0);
            }
        };
        let steps = crate::glance::STEPS;
        let loudest = |heard: &[f64]| heard.iter().copied().fold(f64::MIN, f64::max);
        plays(1.0);
        assert!(seen(&a, uid, |one| one.heard.len() == 2 * steps
            && loudest(&one.heard[..steps]).abs() <= 1.0
            && loudest(&one.heard[steps..]) == crate::glance::NOTHING));
        // And in what is new of it, for a page to draw.
        let (_, news) = a.scope().links.others.since(0);
        let one = news.iter().find(|one| one.uid == uid).expect("of it");
        assert_eq!(one.heard.as_ref().map(Vec::len), Some(2 * steps));
    }
}
