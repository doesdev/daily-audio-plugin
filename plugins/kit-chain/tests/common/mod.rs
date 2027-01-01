//! A Kit Chain with its page open, played as the page waits: for the
//! tests, and for the pictures in the manual, which show what it
//! really made of a voice.
#![allow(dead_code)]

use kit::look::{Look, Room};
use kit::{Desk, Event, Keep, Parts, Reach, Runner, Shared, Spec};
use kit_chain::KitChain;
use kit_chain::crew::Shop;
use kit_chain::side::Keeper;
use kit_test::signals;
use serde_json::{Value, json};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::{Duration, Instant};

const RATE: f32 = 48_000.0;
pub const BLOCK: usize = 128;

pub struct Open {
    pub said: Vec<Value>,
    pub sound: Vec<Vec<f32>>,
    pub keep: Arc<Keep>,
    /// What is played to it in the `BLOCK` samples from this one on.
    pub notes: Option<fn(usize) -> Vec<Event>>,
    reach: Reach,
    /// The left of all it has given while anything is played to it.
    pub gave: Vec<f32>,
    linking: Option<kit::link::Running>,
    shared: Arc<Shared>,
    // Let go of before the desk, as a host stops a plugin before it
    // lets it go.
    host: Runner<KitChain>,
    _desk: Desk,
    at: usize,
}

impl Open {
    /// One that finds its plugins in `folder`.
    pub fn new(folder: &Path) -> Self {
        Self::beside(folder, None)
    }

    /// One that finds them in any of `folders`.
    pub fn among(folders: Vec<PathBuf>) -> Self {
        Self::of(Shop {
            folders,
            wire: None,
            songs: None,
        })
    }

    /// The same where what each song used is kept in `songs`.
    pub fn beside(folder: &Path, songs: Option<&Path>) -> Self {
        Self::of(Shop {
            folders: vec![folder.to_path_buf()],
            wire: None,
            songs: songs.map(Path::to_path_buf),
        })
    }

    fn of(shop: Shop) -> Self {
        let spec = Spec::of::<KitChain>();
        let shared = Arc::new(Shared::new(&spec));
        let keep = Arc::new(Keep::of::<KitChain>());
        let desk = Desk::start(Box::new(Keeper::new(shop)), &shared, &keep, 0);
        shared.scope().set_rate(RATE);
        let mut host = Runner::joined(RATE, BLOCK, desk.common().as_ref());
        shared.snapshot(&mut host.params);
        host.watch(shared.scope());
        let left = signals::sung(RATE);
        let mut right = left.clone();
        right.reverse();
        Self {
            said: Vec::new(),
            sound: vec![left, right],
            keep,
            notes: None,
            gave: Vec::new(),
            linking: None,
            reach: desk.reach(),
            _desk: desk,
            shared,
            host,
            at: 0,
        }
    }

    /// Has it be looked at, as Kit Introspect does.
    pub fn look(&mut self) -> Look {
        let spec = Spec::of::<KitChain>();
        let room = Arc::new(Room::own());
        let looks = &self.shared.scope().looks;
        looks.open(spec, &self.keep);
        looks.open_in(room.clone());
        looks.wanted();
        self.linking = kit::link::start(&self.shared, spec);
        Look::into(room)
    }

    /// Asks for one that it holds to be looked at, as another of ours
    /// does by way of it.
    pub fn have_look(&self, uid: u64) {
        let scope = self.shared.scope();
        scope.looks.asked_for(uid, scope.links.own());
    }

    /// Where every setting stands, as whoever looks at it is told.
    pub fn values(&self) -> Vec<f64> {
        self.shared.values()
    }

    /// A tenth of a second of the sound, and all the page is told.
    pub fn play(&mut self) {
        self.reach.errands();
        if self.shared.scope().restart_due() {
            self.host.settle();
        }
        let long = RATE as usize / 10;
        let from = self.at % (self.sound[0].len() - long);
        let at = self.at;
        self.at += long;
        let now: Vec<Vec<f32>> = self
            .sound
            .iter()
            .map(|ch| ch[from..from + long].to_vec())
            .collect();
        match self.notes {
            None => drop(self.host.render(&now, long, BLOCK)),
            Some(notes) => {
                for start in (0..long).step_by(BLOCK) {
                    let n = BLOCK.min(long - start);
                    let played = notes(at + start).into_iter();
                    let within = played.filter(|note| (note.offset as usize) < n);
                    within.for_each(|note| self.host.push(note));
                    let now: Vec<Vec<f32>> =
                        now.iter().map(|ch| ch[start..start + n].to_vec()).collect();
                    let out = self.host.render(&now, n, BLOCK);
                    self.gave.extend_from_slice(&out[0]);
                }
            }
        }
        while let Some(said) = self.reach.said() {
            self.said.push(serde_json::from_str(&said).unwrap());
        }
        std::thread::sleep(Duration::from_millis(5));
    }

    /// The whole sound through it as it stands, from the start.
    pub fn all(&mut self) -> Vec<Vec<f32>> {
        self.host.render(&self.sound, self.sound[0].len(), BLOCK)
    }

    /// The last the page is told of `kind` once `is` says so.
    pub fn until(&mut self, kind: &str, is: impl Fn(&Value) -> bool) -> Value {
        let until = Instant::now() + Duration::from_secs(20);
        loop {
            self.play();
            let wanted = |said: &Value| said["kind"] == kind && is(said);
            if let Some(found) = self.said.iter().rposition(wanted) {
                return self.said.remove(found);
            }
            let late = Instant::now() > until;
            assert!(!late, "never told of {kind}: {:?}", self.said);
        }
    }

    /// What the page says. All it was told before is let go.
    pub fn say(&mut self, said: Value) {
        self.said.clear();
        self.reach.hear(&said.to_string());
    }

    /// Everything it would put in a preset beside its settings.
    pub fn carried(&self) -> Parts {
        let parts = self.reach.kept().expect("it is here");
        let carried = Spec::of::<KitChain>().carried(&parts);
        carried.expect("there is a chain")
    }

    /// A preset is loaded that carries these.
    pub fn give(&mut self, parts: &Parts) {
        self.said.clear();
        assert!(self.reach.give(parts));
    }

    /// The same page still there, for as long as it takes.
    pub fn stay(&mut self, seconds: f32) {
        let until = Instant::now() + Duration::from_secs_f32(seconds);
        while Instant::now() < until {
            self.reach.hear(&json!({}).to_string());
            self.play();
        }
    }
}
