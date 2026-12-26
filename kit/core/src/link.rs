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

use crate::{BEGIN, END, SET, Shared};
use crate::{Kind, Spec};
use std::io::ErrorKind;
use std::net::{Ipv4Addr, SocketAddrV4, UdpSocket};
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex, Weak};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

/// How many settings can each be linked.
pub const LINKABLE: usize = 512;
/// The ports instances take, one each: so at most this many at once.
pub const FIRST_PORT: u16 = 47_310;
pub const PORTS: u16 = 64;

const MAGIC: &str = "DAP1";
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
    },
    /// Put your `key` in `group`.
    Join {
        key: String,
        group: u64,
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
    /// Let the one with this number be looked at (`crate::look`):
    /// yourself, or one that you hold.
    Look(u64),
}

pub fn encode(said: &Said) -> String {
    match said {
        Said::Here(peer) => {
            let keys: Vec<String> = peer.keys.iter().map(|(k, g)| format!("{k}={g}")).collect();
            // What was added since comes last: an instance from before
            // it was told reads the rest and stops.
            format!(
                "{MAGIC}\there\t{}\t{}\t{}\t{}\t{}\t{}\t{}",
                peer.uid,
                peer.port,
                peer.name.replace(['\t', '\n'], " "),
                keys.join(","),
                peer.track.replace(['\t', '\n'], " "),
                peer.called.replace(['\t', '\n'], " "),
                peer.id
            )
        }
        Said::Set { group, key, plain } => format!("{MAGIC}\tset\t{group}\t{key}\t{plain}"),
        Said::Join { key, group } => format!("{MAGIC}\tjoin\t{key}\t{group}"),
        Said::Leave { key } => format!("{MAGIC}\tleave\t{key}"),
        Said::Take { plugin, key, plain } => {
            let plugin = plugin.replace(['\t', '\n'], " ");
            format!("{MAGIC}\ttake\t{plugin}\t{key}\t{plain}")
        }
        Said::Look(uid) => format!("{MAGIC}\tlook\t{uid}"),
    }
}

/// `None` for anything that is not one of ours, whoever sent it.
pub fn decode(text: &str) -> Option<Said> {
    let mut parts = text.split('\t');
    if parts.next()? != MAGIC {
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
        }),
        "set" => Said::Set {
            group: parts.next()?.parse().ok()?,
            key: parts.next()?.to_string(),
            plain: parts.next()?.parse().ok().filter(|v: &f64| v.is_finite())?,
        },
        "join" => Said::Join {
            key: parts.next()?.to_string(),
            group: parts.next()?.parse().ok()?,
        },
        "leave" => Said::Leave {
            key: parts.next()?.to_string(),
        },
        "take" => Said::Take {
            plugin: parts.next()?.to_string(),
            key: parts.next()?.to_string(),
            plain: parts.next()?.parse().ok()?,
        },
        "look" => Said::Look(parts.next()?.parse().ok()?),
        _ => return None,
    };
    Some(said)
}

/// What the editor and the linking thread share: which group each
/// setting is in, who else is here, and what the editor has asked for.
pub struct Links {
    groups: Box<[AtomicU64]>,
    uid: AtomicU64,
    version: AtomicU64,
    peers: Mutex<Vec<Peer>>,
    track: Mutex<String>,
    asks: Mutex<Vec<(u64, Said)>>,
    // What is to be said to every instance, and where defaults are
    // kept on this machine, if the instance was told.
    tells: Mutex<Vec<Said>>,
    kept: Mutex<Option<PathBuf>>,
    // Whether the others are to know nothing of it.
    quiet: AtomicBool,
}

impl Default for Links {
    fn default() -> Self {
        Self {
            groups: (0..LINKABLE).map(|_| AtomicU64::new(0)).collect(),
            uid: AtomicU64::new(0),
            version: AtomicU64::new(0),
            peers: Mutex::default(),
            track: Mutex::default(),
            asks: Mutex::default(),
            tells: Mutex::default(),
            kept: Mutex::default(),
            quiet: AtomicBool::new(false),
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
        self.ask(peer, Said::Look(peer));
    }

    /// The group setting `index` is in: 0 for none.
    pub fn group(&self, index: usize) -> u64 {
        self.groups
            .get(index)
            .map_or(0, |g| g.load(Ordering::Relaxed))
    }

    pub fn set_group(&self, index: usize, group: u64) {
        if let Some(slot) = self.groups.get(index) {
            slot.store(group, Ordering::Relaxed);
            self.changed();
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

    /// Every other instance heard from lately.
    pub fn peers(&self) -> Vec<Peer> {
        self.peers.lock().map(|p| p.clone()).unwrap_or_default()
    }

    /// From the editor: link setting `index`, whose key is `key`, with
    /// the same setting of instance `peer`. This one's group is kept
    /// if it has one, so the peer joins whoever is already linked.
    pub fn tie(&self, index: usize, key: &str, peer: u64) {
        let group = match self.group(index) {
            0 => fresh(self as *const Self as usize + index),
            group => group,
        };
        self.set_group(index, group);
        self.ask(
            peer,
            Said::Join {
                key: key.to_string(),
                group,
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

    fn ask(&self, peer: u64, said: Said) {
        if let Ok(mut asks) = self.asks.lock() {
            asks.push((peer, said));
        }
    }

    /// Where defaults are kept on this machine. Until this is said
    /// none are written, which is how a test leaves the machine as it
    /// found it.
    pub fn keep_in(&self, dir: Option<PathBuf>) {
        if let Ok(mut kept) = self.kept.lock() {
            *kept = dir;
        }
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
    seen: Vec<(u64, Instant)>,
    // What the editor asked of a peer and has not yet seen done.
    asked: Vec<(u64, Said, Instant)>,
    // What was told to everyone, to be told once more in case a
    // datagram went astray.
    told: Vec<Said>,
    said: Instant,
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
            keys: self
                .spec
                .params
                .iter()
                .enumerate()
                .map(|(i, p)| (p.key.to_string(), links.group(i)))
                .collect(),
        })
    }

    fn announce(&mut self, links: &Links) {
        let here = self.here(links);
        (FIRST_PORT..FIRST_PORT + PORTS)
            .filter(|port| *port != self.port)
            .for_each(|port| self.send(port, &here));
        self.said = Instant::now();
    }

    // The plain value of setting `index` as a peer should take it: a
    // number in its own units, or a choice's place in its list.
    fn plain(&self, index: usize, norm: f64) -> f64 {
        self.spec.params[index].plain(norm)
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
            Said::Set { group, key, plain } => {
                let Some(index) = self.index_of(&key) else {
                    return;
                };
                if group == 0 || links.group(index) != group {
                    return;
                }
                let norm = self.spec.params[index].normalized(plain);
                if (norm - self.last[index]).abs() < 1e-9 {
                    return;
                }
                self.last[index] = norm;
                shared.set(index, norm);
                shared.edit(index, BEGIN | SET | END);
            }
            Said::Join { key, group } => {
                if let Some(index) = self.index_of(&key) {
                    links.set_group(index, group);
                    self.announce(links);
                }
            }
            Said::Look(uid) if uid == links.own() => shared.scope().looks.wanted(),
            Said::Look(_) => {}
            Said::Leave { key } => {
                if let Some(index) = self.index_of(&key) {
                    links.set_group(index, 0);
                    self.announce(links);
                }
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
                if (norm - self.last[index]).abs() < 1e-9 {
                    return;
                }
                self.last[index] = norm;
                shared.set(index, norm);
                shared.edit(index, BEGIN | SET | END);
            }
        }
    }

    // Tells the group of every linked setting that has moved.
    fn tell(&mut self, shared: &Shared, links: &Links) {
        let peers = links.peers();
        for index in 0..self.spec.params.len().min(LINKABLE) {
            let Some(norm) = shared.value(index) else {
                continue;
            };
            let moved = (norm - self.last[index]).abs() > 1e-9;
            self.last[index] = norm;
            let group = links.group(index);
            if !moved || group == 0 {
                continue;
            }
            self.send_value(&peers, index, group, norm);
            self.moved[index] = Some((norm, Instant::now()));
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
            self.send_value(&peers, index, group, norm);
        }
    }

    fn send_value(&self, peers: &[Peer], index: usize, group: u64, norm: f64) {
        let key = self.spec.params[index].key;
        let said = Said::Set {
            group,
            key: key.to_string(),
            plain: self.plain(index, norm),
        };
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
            self.say(shared, &peers, uid, &said);
            self.asked.push((uid, said, now));
        }
        self.announce(links);
    }

    fn say(&self, shared: &Shared, peers: &[Peer], uid: u64, said: &Said) {
        let Some(peer) = peers.iter().find(|p| p.uid == uid) else {
            return;
        };
        self.send(peer.port, said);
        let Said::Join { key, group } = said else {
            return;
        };
        let value = self.index_of(key).and_then(|i| Some((i, shared.value(i)?)));
        if let Some((index, norm)) = value {
            let now = Said::Set {
                group: *group,
                key: key.clone(),
                plain: self.plain(index, norm),
            };
            self.send(peer.port, &now);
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
            Said::Join { key, group } => group_of(key) == Some(*group),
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
            self.say(shared, &peers, *uid, said);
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
            let Said::Join { key, group } = said else {
                continue;
            };
            let value = self
                .index_of(&key)
                .and_then(|i| Some((i, shared.value(i)?)));
            let port = peers.iter().find(|p| p.uid == uid).map(|p| p.port);
            if let (Some((index, norm)), Some(port)) = (value, port) {
                let now = Said::Set {
                    group,
                    key,
                    plain: self.plain(index, norm),
                };
                self.send(port, &now);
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

/// Starts linking for one instance, and tending to what it sends and
/// takes. Nothing is linked if every port is taken.
pub fn start(shared: &Arc<Shared>, spec: Spec) -> Option<Running> {
    let found = (FIRST_PORT..FIRST_PORT + PORTS)
        .find_map(|port| Some((UdpSocket::bind(to(port)).ok()?, port)))
        .filter(|(socket, _)| socket.set_read_timeout(Some(TICK)).is_ok());
    let Some((socket, port)) = found else {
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
        spec,
        shared: weak,
        socket,
        port,
        seen: Vec::new(),
        asked: Vec::new(),
        told: Vec::new(),
        said: Instant::now(),
    };
    let run = move || {
        // Room for the longest there is: every setting of an equaliser,
        // each linked.
        let mut buf = vec![0u8; 32_768];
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
                first = false;
                station.announce(links);
                station.forget(links);
                station.ask_again(&shared, links);
                station.tell_again(&shared, links);
                station.broadcast(links, true);
            }
            // Waits up to a tick for the first, then takes what is
            // already there.
            let mut waited = false;
            let mut refused = 0;
            loop {
                let (n, from) = match station.socket.recv_from(&mut buf) {
                    Ok(got) => got,
                    // Windows answers a datagram sent to a port no one
                    // holds by failing a later read here, once for
                    // each, and saying it is here to sixty-three
                    // ports leaves that many waiting in front of what
                    // the peers said. They are stepped over, not
                    // taken for an empty queue.
                    Err(e) if e.kind() == ErrorKind::ConnectionReset && refused < 256 => {
                        refused += 1;
                        continue;
                    }
                    Err(_) => break,
                };
                let ours = from.ip().is_loopback();
                let said = std::str::from_utf8(&buf[..n]).ok().and_then(decode);
                if let (true, Some(said)) = (ours, said) {
                    station.hear(said, &shared, links);
                }
                if !waited {
                    waited = true;
                    let _ = station.socket.set_nonblocking(true);
                }
            }
            if waited {
                let _ = station.socket.set_nonblocking(false);
            }
            station.ask(&shared, links);
            station.broadcast(links, false);
            station.settle(&shared, links);
            station.tell(&shared, links);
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
mod tests {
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

    fn spec(params: &'static [Param]) -> Spec {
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
                keys: vec![("drive".into(), 0), ("bypass".into(), 901)],
            }),
            Said::Here(Peer {
                uid: 1,
                name: "Bare".into(),
                port: 1,
                track: String::new(),
                called: String::new(),
                id: 0,
                keys: vec![],
            }),
            Said::Set {
                group: 901,
                key: "drive".into(),
                plain: -12.5,
            },
            Said::Join {
                key: "bypass".into(),
                group: 4_503_599_627_370_495,
            },
            Said::Leave { key: "mix".into() },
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
            "DAP2\tleave\tmix",
            "DAP1\there\t1\t2\tName\tdrive",
        ] {
            assert_eq!(decode(junk), None, "{junk:?}");
        }
        // An instance from before tracks were told is still heard.
        let old = decode("DAP1\there\t5\t6\tOld\tmix=0").expect("heard");
        assert_eq!(
            old,
            Said::Here(Peer {
                uid: 5,
                name: "Old".into(),
                port: 6,
                track: String::new(),
                called: String::new(),
                id: 0,
                keys: vec![("mix".into(), 0)],
            })
        );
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
        la.links.tie(1, "bypass", b_uid);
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
        la.links.tie(0, "drive", b_uid);
        assert!(until(|| lb.links.group(1) != 0));

        // 6 dB of 24 here is 6 dB of 12 there.
        a.set(0, 0.25);
        assert!(until(|| b.value(1) == Some(0.5)));
        // 18 dB is more than there is there.
        a.set(0, 0.75);
        assert!(until(|| b.value(1) == Some(1.0)));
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
            la.links.tie(0, "drive", b_uid);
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
}
