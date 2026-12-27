//! The other instances as one of them can show them: what each has to
//! set and where it stands, and its meters as they move, so that all
//! of them can be seen and set from one editor.
//!
//! It goes the way linking goes (`crate::link`), as datagrams on this
//! machine, and only while somebody looks. The one looking asks every
//! second, and says how much of the other's list it has; the other
//! answers with what is lacking, then with its values when they
//! change, its meters some twenty times a second and how it sounds
//! some ten, until it has not been asked for a while. So an editor that shuts, or a program that
//! falls over, costs the others nothing a moment later.
//!
//! What is set from here is set there as an editor of its own would:
//! its host is told, and whatever that setting is linked with moves.

use crate::glance::Glance;
use crate::look::{Row, row_line};
use crate::{Shared, Spec};
use std::sync::Mutex;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, Instant};

// How often the others are asked, and how often one whose list is not
// all here yet.
const ASKS: Duration = Duration::from_millis(1000);
const HURRIES: Duration = Duration::from_millis(250);
/// How long a wish to see the others holds once it was last said, on
/// either side.
pub const HOLDS: Duration = Duration::from_millis(2500);
// The least time between two tellings, and the most between two of
// values that have not changed: one may have been lost.
const TELLS: Duration = Duration::from_millis(45);
const GLANCES: Duration = Duration::from_millis(90);
const RETELLS: Duration = Duration::from_millis(1000);
// How often a value put is put again until it is seen to be there, and
// for how long. Only as long as a lost one or two take to make good:
// it may have been moved there since.
const PUTS: Duration = Duration::from_millis(120);
const PUT_FOR: Duration = Duration::from_millis(700);
// How much of a list one datagram carries.
const ROOM: usize = 6000;

/// Another instance, as much of it as has been told.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Other {
    pub uid: u64,
    /// How many of its settings are its own and not the kit's.
    pub own: usize,
    /// How many rows it has in all, and those told so far: its
    /// settings and after them its meters.
    pub of: usize,
    pub rows: Vec<Row>,
    /// Each setting from nought to one, and each meter as it reads.
    pub values: Vec<f64>,
    pub levels: Vec<f64>,
    /// How loud it is at each pitch, going in and then coming out
    /// (`crate::glance`); empty until it has been told.
    pub heard: Vec<f64>,
    // When each was last news, by this side's own count.
    listed: u64,
    valued: u64,
    levelled: u64,
    glanced: u64,
}

impl Other {
    /// Whether all of it is here to show.
    pub fn is_whole(&self) -> bool {
        self.of > 0 && self.rows.len() == self.of && !self.values.is_empty()
    }
}

/// What is new of one of them since it was last asked: its list only
/// where that is, and with it all else.
#[derive(Debug, Clone, PartialEq)]
pub struct News {
    pub uid: u64,
    pub own: usize,
    pub rows: Option<Vec<Row>>,
    pub values: Option<Vec<f64>>,
    pub levels: Option<Vec<f64>>,
    pub heard: Option<Vec<f64>>,
}

/// The others as the editor of this one shows them.
#[derive(Default)]
pub struct Others {
    wanted: Mutex<Option<Instant>>,
    all: Mutex<Vec<Other>>,
    puts: Mutex<Vec<(u64, String, f64)>>,
    count: AtomicU64,
}

impl Others {
    fn next(&self) -> u64 {
        self.count.fetch_add(1, Ordering::AcqRel) + 1
    }

    /// From the editor: it shows the others, and is to be told of them
    /// for as long as it goes on saying so. `have` is those whose
    /// lists it holds: any other is told whole again.
    pub fn watch(&self, have: &[u64]) {
        if let Ok(mut wanted) = self.wanted.lock() {
            *wanted = Some(Instant::now());
        }
        let Ok(mut all) = self.all.lock() else {
            return;
        };
        for one in all.iter_mut().filter(|one| !have.contains(&one.uid)) {
            one.listed = self.next();
        }
    }

    /// From the editor: it shows them no longer.
    pub fn stop(&self) {
        if let Ok(mut wanted) = self.wanted.lock() {
            *wanted = None;
        }
    }

    pub fn is_wanted(&self) -> bool {
        self.wanted
            .lock()
            .is_ok_and(|at| at.is_some_and(|at| at.elapsed() < HOLDS))
    }

    /// From the editor: puts setting `key` of the instance `peer` at
    /// `norm`, as its own editor would.
    pub fn put(&self, peer: u64, key: &str, norm: f64) {
        if let (true, Ok(mut puts)) = (norm.is_finite(), self.puts.lock()) {
            puts.push((peer, key.to_string(), norm.clamp(0.0, 1.0)));
        }
    }

    /// Everything told so far.
    pub fn all(&self) -> Vec<Other> {
        self.all.lock().map(|all| all.clone()).unwrap_or_default()
    }

    /// What is new since the count `from`, and what to ask from next.
    pub fn since(&self, from: u64) -> (u64, Vec<News>) {
        let Ok(all) = self.all.lock() else {
            return (from, Vec::new());
        };
        let news = all
            .iter()
            .filter(|one| one.is_whole())
            .filter(|one| {
                let told = [one.listed, one.valued, one.levelled, one.glanced];
                told.iter().any(|at| *at > from)
            })
            .map(|one| {
                let whole = one.listed > from;
                News {
                    uid: one.uid,
                    own: one.own,
                    rows: whole.then(|| one.rows.clone()),
                    values: (whole || one.valued > from).then(|| one.values.clone()),
                    levels: (whole || one.levelled > from).then(|| one.levels.clone()),
                    heard: ((whole || one.glanced > from) && !one.heard.is_empty())
                        .then(|| one.heard.clone()),
                }
            })
            .collect();
        (self.count.load(Ordering::Acquire), news)
    }

    fn with(&self, uid: u64, does: impl FnOnce(&mut Other)) {
        if !self.is_wanted() {
            return;
        }
        let Ok(mut all) = self.all.lock() else {
            return;
        };
        match all.iter_mut().find(|one| one.uid == uid) {
            Some(one) => does(one),
            None => {
                let mut one = Other {
                    uid,
                    ..Other::default()
                };
                does(&mut one);
                all.push(one);
            }
        }
    }

    // Rows `from` on of the `of` that `uid` has. What does not follow
    // on from what is here is let go: it is asked for again.
    pub(crate) fn listed(&self, uid: u64, from: usize, of: usize, own: usize, lines: &[String]) {
        self.with(uid, |one| {
            if from != one.rows.len() || of > crate::link::LINKABLE * 2 {
                return;
            }
            // One line that cannot be read would have every value after
            // it taken for another's: then none of it is shown.
            let rows: Option<Vec<Row>> = lines.iter().map(|line| Row::told(line)).collect();
            one.rows.extend(rows.unwrap_or_default());
            one.rows.truncate(of);
            (one.of, one.own) = (of, own);
            one.listed = self.next();
        });
    }

    pub(crate) fn valued(&self, uid: u64, values: Vec<f64>) {
        self.with(uid, |one| {
            if one.values != values {
                one.values = values;
                one.valued = self.next();
            }
        });
    }

    pub(crate) fn levelled(&self, uid: u64, levels: Vec<f64>) {
        self.with(uid, |one| {
            if one.levels != levels {
                one.levels = levels;
                one.levelled = self.next();
            }
        });
    }

    pub(crate) fn glanced(&self, uid: u64, heard: Vec<f64>) {
        self.with(uid, |one| {
            if one.heard != heard {
                one.heard = heard;
                one.glanced = self.next();
            }
        });
    }

    fn value_of(&self, uid: u64, key: &str) -> Option<f64> {
        let all = self.all.lock().ok()?;
        let one = all.iter().find(|one| one.uid == uid)?;
        let at = one.rows.iter().position(|row| row.key == key)?;
        one.values.get(at).copied()
    }

    fn keep_only(&self, uids: &[u64]) {
        if let Ok(mut all) = self.all.lock() {
            all.retain(|one| uids.contains(&one.uid));
        }
    }
}

// Something put and not yet seen to be there.
struct Put {
    peer: u64,
    key: String,
    norm: f64,
    first: Instant,
    last: Instant,
}

/// What the linking thread does for the one that looks: whom to ask
/// for how much, and what to put where.
#[derive(Default)]
pub(crate) struct Asking {
    asked: Vec<(u64, Instant)>,
    puts: Vec<Put>,
}

impl Asking {
    // Each of `peers` that is to be asked now, and how many rows of it
    // are here.
    pub fn due(&mut self, others: &Others, peers: &[u64]) -> Vec<(u64, usize)> {
        if !others.is_wanted() {
            if !self.asked.is_empty() {
                self.asked.clear();
                others.keep_only(&[]);
            }
            return Vec::new();
        }
        others.keep_only(peers);
        self.asked.retain(|(uid, _)| peers.contains(uid));
        let all = others.all();
        let mut due = Vec::new();
        for uid in peers {
            let one = all.iter().find(|one| one.uid == *uid);
            let every = match one.is_some_and(Other::is_whole) {
                true => ASKS,
                false => HURRIES,
            };
            let at = self.asked.iter_mut().find(|(asked, _)| asked == uid);
            match at {
                Some((_, at)) if at.elapsed() < every => continue,
                Some((_, at)) => *at = Instant::now(),
                None => self.asked.push((*uid, Instant::now())),
            }
            due.push((*uid, one.map_or(0, |one| one.rows.len())));
        }
        due
    }

    // What is to be put now: what was just asked for, and what was and
    // is not seen to be there.
    pub fn puts(&mut self, others: &Others) -> Vec<(u64, String, f64)> {
        let fresh = match others.puts.lock() {
            Ok(mut puts) => std::mem::take(&mut *puts),
            Err(_) => return Vec::new(),
        };
        let now = Instant::now();
        // Of several for one setting since the last look only where
        // it ended up matters.
        for (peer, key, norm) in fresh {
            self.puts.retain(|put| put.peer != peer || put.key != key);
            self.puts.push(Put {
                peer,
                key,
                norm,
                first: now,
                last: now - PUTS,
            });
        }
        self.puts.retain(|put| {
            let there = others
                .value_of(put.peer, &put.key)
                .is_some_and(|at| (at - put.norm).abs() < 1e-5);
            let told = put.last > put.first;
            put.first.elapsed() < PUT_FOR && !(told && there)
        });
        let mut out = Vec::new();
        for put in &mut self.puts {
            if put.last.elapsed() >= PUTS {
                put.last = Instant::now();
                out.push((put.peer, put.key.clone(), put.norm));
            }
        }
        out
    }
}

/// And for the one looked at: who asks, and what they were last told.
#[derive(Default)]
pub(crate) struct Telling {
    asks: Vec<(u16, Instant)>,
    values: Vec<f64>,
    levels: Vec<f64>,
    heard: Vec<f64>,
    glance: Glance,
    glanced: Option<Instant>,
    valued: Option<Instant>,
    told: Option<Instant>,
}

impl Telling {
    // Whoever listens at `port` asked. One that has nothing yet is
    // told where everything stands at once.
    pub fn asked(&mut self, port: u16, afresh: bool) {
        self.asks.retain(|(asks, _)| *asks != port);
        self.asks.push((port, Instant::now()));
        if afresh {
            self.valued = None;
            self.levels.clear();
            self.heard.clear();
        }
    }

    // Who is to be told what now: the values if they are news, and the
    // meters if they are.
    pub fn due(&mut self, shared: &Shared) -> Option<Due> {
        self.asks.retain(|(_, at)| at.elapsed() < HOLDS);
        if self.asks.is_empty() || self.told.is_some_and(|at| at.elapsed() < TELLS) {
            return None;
        }
        self.told = Some(Instant::now());
        let values = shared.values();
        let news = values != self.values || self.valued.is_none_or(|at| at.elapsed() > RETELLS);
        if news {
            self.values.clone_from(&values);
            self.valued = self.told;
        }
        let levels: Vec<f64> = (0..shared.meters()).map(|k| shared.meter(k)).collect();
        let moved = levels != self.levels;
        if moved {
            self.levels.clone_from(&levels);
        }
        let heard = match self.glanced.is_none_or(|at| at.elapsed() >= GLANCES) {
            true => {
                self.glanced = self.told;
                self.glance.read(&shared.scope())
            }
            false => None,
        };
        let heard = heard.filter(|heard| *heard != self.heard);
        if let Some(heard) = &heard {
            self.heard.clone_from(heard);
        }
        Some(Due {
            heard,
            ports: self.asks.iter().map(|(port, _)| *port).collect(),
            values: news.then_some(values),
            levels: moved.then_some(levels),
        })
    }
}

pub(crate) struct Due {
    pub ports: Vec<u16>,
    pub values: Option<Vec<f64>>,
    pub levels: Option<Vec<f64>>,
    pub heard: Option<Vec<f64>>,
}

/// The rows of `spec` from `have` on, in pieces that each fit in one
/// datagram: where each begins, and its lines.
pub(crate) fn lacking(spec: &Spec, have: usize) -> Vec<(usize, Vec<String>)> {
    let settings = spec.params.iter().map(|row| ("setting", row));
    let meters = spec.meters.iter().map(|row| ("meter", row));
    let mut out: Vec<(usize, Vec<String>)> = Vec::new();
    let mut room = 0;
    for (at, (what, row)) in settings.chain(meters).enumerate().skip(have) {
        let line = row_line(what, row);
        match out.last_mut().filter(|_| line.len() < room) {
            Some((_, lines)) => {
                room -= line.len();
                lines.push(line);
            }
            None => {
                room = ROOM.saturating_sub(line.len());
                out.push((at, vec![line]));
            }
        }
    }
    out
}

/// How many rows that is in all.
pub(crate) fn rows_of(spec: &Spec) -> usize {
    spec.params.len() + spec.meters.len()
}
