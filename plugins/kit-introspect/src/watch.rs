//! The side of it: a thread that looks, for as long as the editor is
//! open, and tells the page what it sees.
//!
//! The page says it is there about once a second. While it is, the
//! thread keeps up a look at whatever has been picked, reads the sound
//! at both ends, runs the tests that are due and tells what is new.
//! Three seconds after the page was last heard from it lets go of all
//! of it, and costs nothing.

use crate::capture::{self, Capture, State};
use crate::ends::{Ends, Tap};
use crate::found::{Found, Heard, found};
use crate::live::Live;
use crate::mine::{self, Coming, Mine};
use crate::moves::{Listened, Moves, Stand};
use crate::said;
use crate::trials::{ALOUD, Copied, Deep, How, Job, Trials, all};
use crate::{CHANGES, FOLLOW, HALVES, KitIntrospect, LEVELS, LOOK_BACK, TEST_LEVEL, TONE};
use crate::{VIEW, WAVE, asked};
use kit::look::{About, Cost, Look};
use kit::{Ask, Hand, Others, Peer, Plugin, Side, Wants};
use kit_probe::chain::{Chain, End, Other, Ours, Step};
use kit_probe::pictures;
use serde_json::{Value, json};
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, MutexGuard};
use std::thread::JoinHandle;
use std::time::{Duration, Instant, SystemTime};

/// What was picked and what is held against, kept with the project.
const LOOKING: &str = "looking";
const HELD: &str = "held";

// How long after the page was last heard from it is taken to be shut.
const SHUT: Duration = Duration::from_secs(3);
const TURN: Duration = Duration::from_millis(20);
const TELLS: Duration = Duration::from_millis(80);
// How long the settings must have rested before they are tested, and
// how long at the most that is waited for.
const RESTS: Duration = Duration::from_millis(250);
const WAITS: Duration = Duration::from_millis(1500);
// How far apart two ends may be, in frames.
const APART: usize = 16_384;

/// What was picked to look at.
#[derive(Debug, Clone, Default, PartialEq)]
struct Picked {
    it: Ours,
    /// The one whose chain it was picked from, if it was.
    of: Option<Ours>,
}

impl Picked {
    fn read(text: &str) -> Option<Self> {
        let value: Value = serde_json::from_str(text).ok()?;
        Some(Self {
            it: Ours::read(value.get("it")?),
            of: value.get("of").filter(|of| of.is_object()).map(Ours::read),
        })
    }

    fn write(&self) -> String {
        json!({ "it": self.it.write(), "of": self.of.as_ref().map(Ours::write) }).to_string()
    }
}

/// What the page has asked to be done.
#[derive(Debug, Clone)]
enum Do {
    Test,
    Aloud,
    Stop,
    Fan(Option<usize>),
    Hold(bool),
    Recount,
    Capture(String),
}

#[derive(Default)]
struct Wishes {
    settings: Vec<f64>,
    picked: Option<Picked>,
    held: Option<Value>,
    /// When the page last said it was there, and whether it has only
    /// just opened and has yet to be told anything.
    page: Option<Instant>,
    fresh: bool,
    // The page knows others by the numbers they have now.
    pick: Option<(u64, u64)>,
    due: Vec<Do>,
    /// Only what it changes is to be heard of what is looked at. The
    /// page says so for as long as it is wanted.
    differs: Option<Wants>,
    /// Which of the longest tests the page shows.
    deep: Option<Deep>,
    /// A sound of the person's own, one on its way, and whether what is
    /// read is read of it and not of the music.
    coming: Option<Coming>,
    mine: Option<Arc<Mine>>,
    reads_mine: bool,
}

#[derive(Default)]
struct Common {
    wishes: Mutex<Wishes>,
    /// What is to be said to the page, and kept with the project.
    out: Mutex<Vec<String>>,
    keep: Mutex<Vec<(&'static str, Option<String>)>>,
    captured: Mutex<Option<PathBuf>>,
    stop: AtomicBool,
}

fn held<T>(lock: &Mutex<T>) -> MutexGuard<'_, T> {
    lock.lock().unwrap_or_else(|poisoned| poisoned.into_inner())
}

pub struct Watch {
    common: Arc<Common>,
    home: Option<PathBuf>,
    thread: Option<JoinHandle<()>>,
}

impl Watch {
    /// `home` is where captures go, and pictures are.
    pub fn new(home: Option<PathBuf>) -> Self {
        Self {
            common: Arc::default(),
            home,
            thread: None,
        }
    }

    fn started(&mut self, hand: &Hand) {
        if self.thread.is_some() {
            return;
        }
        let (common, others, home) = (self.common.clone(), hand.others(), self.home.clone());
        self.thread = std::thread::Builder::new()
            .name("dap-introspect".into())
            .spawn(move || {
                let mut eye = Eye::new(common, others, home);
                while !eye.common.stop.load(Ordering::Acquire) {
                    let rests = eye.turn();
                    std::thread::sleep(rests);
                }
            })
            .ok();
    }
}

impl Drop for Watch {
    fn drop(&mut self) {
        self.common.stop.store(true, Ordering::Release);
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
    }
}

fn uid(value: &Value) -> Option<u64> {
    value.as_str()?.parse().ok()
}

impl Side for Watch {
    fn hear(&mut self, message: &str, hand: &Hand) {
        let Ok(said) = serde_json::from_str::<Value>(message) else {
            return;
        };
        if said["show"] == true {
            if let Some(dir) = held(&self.common.captured).clone() {
                hand.ask(Ask::Show(dir));
            }
            return;
        }
        {
            let mut wishes = held(&self.common.wishes);
            wishes.page = Some(Instant::now());
            wishes.fresh |= said["open"] == true;
            // Only what a message says of it, and never from an editor
            // that was open before.
            if let Some(on) = said["differs"]
                .as_bool()
                .or(said["open"].as_bool().map(|_| false))
            {
                let as_loud = said["as_loud"] == true;
                let how = if as_loud {
                    Wants::AsLoud
                } else {
                    Wants::AsItIs
                };
                wishes.differs = on.then_some(how);
            }
            if let Some(deep) = said.get("deep") {
                wishes.deep = match deep.as_str() {
                    Some("map") => Some(Deep::Map),
                    Some("scan") => Some(Deep::Scan),
                    _ => None,
                };
            }
            if let Some(mine) = said.get("mine") {
                wishes.coming = Coming::of(mine);
                if mine.is_null() {
                    wishes.mine = None;
                }
            }
            if let Some(part) = said["mine_part"].as_str()
                && let Some(mine) = wishes.coming.as_mut().and_then(|all| all.more(part))
            {
                (wishes.mine, wishes.coming) = (Some(Arc::new(mine)), None);
            }
            if let Some(on) = said["reads_mine"].as_bool() {
                wishes.reads_mine = on;
            }
            if let Some(it) = said.get("look") {
                wishes.pick = Some((uid(it).unwrap_or(0), uid(&said["of"]).unwrap_or(0)));
            }
            let due = match said["do"].as_str() {
                Some("test") => Some(Do::Test),
                Some("aloud") => Some(Do::Aloud),
                Some("stop") => Some(Do::Stop),
                Some("recount") => Some(Do::Recount),
                Some("hold") => Some(Do::Hold(true)),
                Some("let-go") => Some(Do::Hold(false)),
                Some("fan") => Some(Do::Fan(said["row"].as_u64().map(|row| row as usize))),
                Some("capture") => {
                    let note = said["note"].as_str().unwrap_or("");
                    Some(Do::Capture(note.chars().take(2000).collect()))
                }
                _ => None,
            };
            wishes.due.extend(due);
        }
        self.started(hand);
    }

    fn opened(&mut self, hand: &Hand) {
        let part = |name| {
            let bytes = hand.keep().get(name)?;
            String::from_utf8(bytes).ok()
        };
        let mut wishes = held(&self.common.wishes);
        wishes.picked = part(LOOKING).and_then(|text| Picked::read(&text));
        wishes.held = part(HELD).and_then(|text| serde_json::from_str(&text).ok());
    }

    fn tick(&mut self, hand: &Hand) {
        held(&self.common.wishes).settings = hand.settings();
        for (name, text) in held(&self.common.keep).drain(..) {
            match text {
                Some(text) => drop(hand.keep().put(name, text.as_bytes())),
                None => hand.keep().remove(name),
            }
        }
        for text in held(&self.common.out).drain(..) {
            hand.say(&text);
        }
    }
}

// ---- the thread

/// A step of the chain that can be looked at: one of ours, or one that
/// whoever holds it shows (`kit::look::Guest`).
struct Linked {
    uid: u64,
    look: Arc<Look>,
    listened: Option<Listened>,
    cost: Cost,
    /// How loud it is going in and coming out, in dB.
    levels: Option<[f32; 2]>,
}

/// A chain somebody told of.
struct Strip {
    holder: u64,
    look: Arc<Look>,
    chain: Chain,
    /// Its steps laid out in one row, each with the look at it where
    /// it is one of ours and is there.
    steps: Vec<(Step, Option<Linked>)>,
    end: Option<(u64, Arc<Look>)>,
}

/// What is looked at now.
struct Target {
    uid: u64,
    look: Arc<Look>,
    ends: Option<Ends>,
    // Whose end that is, to know when it is another's.
    ends_at: u64,
    live: Option<Live>,
    frames: Vec<[f32; 4]>,
    came: Option<Instant>,
    listened: Option<Listened>,
    cost: Cost,
    trials: Trials,
    began: Instant,
    stood: bool,
    // The settings as they were last seen, when they first moved since
    // the last tests and when they last did.
    values: Vec<f64>,
    tested: Vec<f64>,
    moved: Option<(Instant, Instant)>,
    moves: Moves,
    // How late it was heard to be the time before.
    was_late: Option<f64>,
    // Whether it was last asked to play only what it changes.
    differs: bool,
    // What became of the person's own sound.
    mine: Option<mine::Heard>,
}

impl Target {
    fn new(uid: u64) -> Option<Self> {
        Some(Self {
            uid,
            look: Arc::new(Look::at(uid)?),
            ends: None,
            ends_at: 0,
            live: None,
            frames: Vec::new(),
            came: None,
            listened: None,
            cost: Cost::default(),
            trials: Trials::default(),
            began: Instant::now(),
            stood: true,
            values: Vec::new(),
            tested: Vec::new(),
            moved: None,
            moves: Moves::default(),
            was_late: None,
            differs: false,
            mine: None,
        })
    }
}

fn ours(peer: &Peer) -> Ours {
    Ours {
        id: peer.id,
        uid: peer.uid,
        plugin: peer.name.clone(),
        track: peer.track.clone(),
        called: peer.called.clone(),
    }
}

/// Which of those here `who` is: the instance itself if it still runs,
/// or else the one with its number, and where a track has been copied
/// and two have it, the one that goes by the same name.
fn found_here(who: &Ours, here: &[Ours]) -> Option<Ours> {
    if let Some(it) = here.iter().find(|one| one.uid == who.uid && who.uid != 0) {
        return Some(it.clone());
    }
    let same = |one: &&Ours| one.plugin == who.plugin;
    let mut with: Vec<&Ours> = here
        .iter()
        .filter(same)
        .filter(|one| who.id != 0 && one.id == who.id)
        .collect();
    with.sort_by_key(|one| (one.called != who.called, one.track != who.track));
    with.first().map(|one| (*one).clone())
}

struct Eye {
    common: Arc<Common>,
    others: Others,
    home: Option<PathBuf>,
    picked: Option<Picked>,
    held: Option<Value>,
    mine: Option<Arc<Mine>>,
    reads_mine: bool,
    target: Option<Target>,
    strip: Option<Strip>,
    // What was last said of each thing, so as not to say it again.
    told: HashMap<&'static str, String>,
    asked: HashMap<u64, Instant>,
    last_live: Instant,
    last_strip: Instant,
}

impl Eye {
    fn new(common: Arc<Common>, others: Others, home: Option<PathBuf>) -> Self {
        Self {
            common,
            others,
            home,
            picked: None,
            held: None,
            mine: None,
            reads_mine: false,
            target: None,
            strip: None,
            told: HashMap::new(),
            asked: HashMap::new(),
            last_live: Instant::now(),
            last_strip: Instant::now(),
        }
    }

    fn tell(&mut self, kind: &'static str, mut value: Value) {
        value["kind"] = json!(kind);
        let text = value.to_string();
        if self.told.get(kind) != Some(&text) {
            held(&self.common.out).push(text.clone());
            self.told.insert(kind, text);
        }
    }

    /// One turn. Gives back how long to rest before the next.
    fn turn(&mut self) -> Duration {
        let (settings, pick, due, differs, deep) = {
            let mut wishes = held(&self.common.wishes);
            let open = wishes.page.is_some_and(|at| at.elapsed() < SHUT);
            if !open {
                drop(wishes);
                self.hear_change(None);
                self.target = None;
                self.strip = None;
                self.told.clear();
                return Duration::from_millis(60);
            }
            if std::mem::take(&mut wishes.fresh) {
                self.told.clear();
            }
            self.picked.clone_from(&wishes.picked);
            self.held.clone_from(&wishes.held);
            self.mine.clone_from(&wishes.mine);
            self.reads_mine = wishes.reads_mine;
            let settings = match wishes.settings.is_empty() {
                true => KitIntrospect::PARAMS
                    .iter()
                    .map(|param| param.normalized(param.default))
                    .collect(),
                false => wishes.settings.clone(),
            };
            (
                settings,
                wishes.pick.take(),
                std::mem::take(&mut wishes.due),
                wishes.differs,
                wishes.deep,
            )
        };
        let mut here: Vec<Ours> = self.others.here().iter().map(ours).collect();
        let open = here.len();
        here.extend(self.guests(&here));
        if let Some(pick) = pick {
            self.pick(pick, &here);
        }
        let it = self
            .picked
            .as_ref()
            .and_then(|picked| found_here(&picked.it, &here));
        self.keep_target(it.as_ref());
        self.hear_change(differs);
        let of = self
            .picked
            .as_ref()
            .and_then(|picked| found_here(picked.of.as_ref()?, &here));
        self.keep_strip(of.as_ref(), &here);
        let set = |index: usize| KitIntrospect::PARAMS[index].plain(settings[index]);
        self.follow(&set);
        for one in due {
            self.act(one, &set);
        }
        self.keep_mine(set(HALVES) > 0.5);
        self.test(&set, deep);
        self.tell_who(&here[..open], it.as_ref());
        if self.last_strip.elapsed() >= TELLS * 3 {
            self.last_strip = Instant::now();
            self.tell_strip();
        }
        if self.last_live.elapsed() >= TELLS {
            self.last_live = Instant::now();
            self.tell_live(set(VIEW) as usize);
            if set(VIEW) as usize == CHANGES {
                self.tell_asked();
            }
        }
        TURN
    }

    // Of a chain that nobody holds whole there is no one place to do
    // it.
    fn hear_change(&mut self, wants: Option<Wants>) {
        let whole = self.whole();
        let Some(target) = &mut self.target else {
            return;
        };
        let parted = whole && target.look.about().sender;
        let wants = wants.filter(|_| !parted);
        if wants.is_some() || target.differs {
            target.look.hear_change(wants);
            target.differs = wants.is_some();
        }
    }

    // The steps of the chain that are not ours and that whoever holds
    // them shows, each as one of `here` is known.
    fn guests(&self, here: &[Ours]) -> Vec<Ours> {
        let Some(strip) = &self.strip else {
            return Vec::new();
        };
        let holder = here.iter().find(|one| one.uid == strip.holder);
        let track = holder.map_or(String::new(), |one| one.track.clone());
        let steps = strip.steps.iter().filter_map(|(step, _)| match step {
            Step::Other(other) if other.uid != 0 => Some(other),
            _ => None,
        });
        let known = |other: &Other| Ours {
            id: other.key,
            uid: other.uid,
            plugin: other.name.clone(),
            track: track.clone(),
            called: String::new(),
        };
        steps.map(known).collect()
    }

    fn pick(&mut self, (it, of): (u64, u64), here: &[Ours]) {
        let by = |uid: u64| here.iter().find(|one| one.uid == uid).cloned();
        // One that is held is found by way of whoever holds it.
        let held_by = |uid: u64| {
            let strip = self.strip.as_ref()?;
            let is = |(step, _): &(Step, _)| matches!(step, Step::Other(o) if o.uid == uid);
            strip.steps.iter().any(is).then_some(strip.holder)
        };
        let of = held_by(it).unwrap_or(of);
        self.picked = by(it).map(|it| Picked { it, of: by(of) });
        held(&self.common.wishes).picked.clone_from(&self.picked);
        let text = self.picked.as_ref().map(Picked::write);
        held(&self.common.keep).push((LOOKING, text));
    }

    // Asks an instance to let itself be looked at until it does.
    fn ask(&mut self, look: &Look, uid: u64) {
        look.go_on();
        let waits = self
            .asked
            .get(&uid)
            .is_some_and(|at| at.elapsed() < Duration::from_millis(300));
        if !look.here() && !waits {
            let guest = self.strip.as_ref().filter(|strip| {
                let is = |(step, _): &(Step, _)| matches!(step, Step::Other(o) if o.uid == uid);
                strip.steps.iter().any(is)
            });
            match guest {
                Some(strip) => self.others.have_look_in(strip.holder, uid),
                None => self.others.have_look(uid),
            }
            self.asked.insert(uid, Instant::now());
        }
    }

    fn keep_target(&mut self, it: Option<&Ours>) {
        let uid = it.map_or(0, |it| it.uid);
        if self.target.as_ref().map_or(0, |target| target.uid) != uid {
            self.hear_change(None);
            if let Some(target) = &mut self.target {
                target.trials.stop();
            }
            self.target = (uid != 0).then(|| Target::new(uid)).flatten();
            for kind in ["live", "test", "deep", "moves", "asked", "found", "mine"] {
                self.told.remove(kind);
            }
        }
        if let Some(look) = self.target.as_ref().map(|target| target.look.clone()) {
            self.ask(&look, uid);
        }
    }

    // The chain what is looked at tells of, or that it was picked from.
    fn keep_strip(&mut self, of: Option<&Ours>, here: &[Ours]) {
        let tells = |about: &About| about.sender || about.chain.is_some();
        let holder = match &self.target {
            Some(target) if tells(&target.look.about()) => Some(target.uid),
            // Or that it is to be found in.
            _ => of.map(|of| of.uid),
        };
        let Some(holder) = holder else {
            self.strip = None;
            return;
        };
        let look = match (&self.strip, &self.target) {
            (Some(strip), _) if strip.holder == holder => strip.look.clone(),
            (_, Some(target)) if target.uid == holder => target.look.clone(),
            _ => match Look::at(holder) {
                Some(look) => Arc::new(look),
                None => return,
            },
        };
        self.ask(&look, holder);
        let about = look.about();
        let chain = Chain::parse(about.chain.as_deref().unwrap_or(""));
        let mut was = match self.strip.take().filter(|strip| strip.holder == holder) {
            Some(strip) => strip,
            None => Strip {
                holder,
                look,
                chain: Chain::default(),
                steps: Vec::new(),
                end: None,
            },
        };
        let mut links: Vec<Linked> = was.steps.drain(..).filter_map(|(_, link)| link).collect();
        let mut linked = |uid: u64| -> Option<Linked> {
            if let Some(at) = links.iter().position(|link| link.uid == uid) {
                return Some(links.swap_remove(at));
            }
            Some(Linked {
                uid,
                look: Arc::new(Look::at(uid)?),
                listened: None,
                cost: Cost::default(),
                levels: None,
            })
        };
        was.steps = chain
            .laid_out()
            .into_iter()
            .map(|step| {
                let link = match &step {
                    Step::Ours(ours) => found_here(ours, here).and_then(|one| linked(one.uid)),
                    Step::Other(other) if other.uid != 0 => linked(other.uid),
                    _ => None,
                };
                (step, link)
            })
            .collect();
        let end = match chain.ends(about.sender) {
            End::Itself => None,
            End::Here => Some(self.others.me()),
            End::Ours(ours) => found_here(&ours, here).map(|one| one.uid),
        };
        was.end = end.and_then(|uid| match was.end.take() {
            Some((had, look)) if had == uid => Some((uid, look)),
            _ => Some((uid, Arc::new(Look::at(uid)?))),
        });
        was.chain = chain;
        let looks: Vec<(u64, Arc<Look>)> = was
            .steps
            .iter()
            .filter_map(|(_, link)| link.as_ref().map(|link| (link.uid, link.look.clone())))
            .chain(was.end.clone())
            .collect();
        self.strip = Some(was);
        for (uid, look) in looks {
            self.ask(&look, uid);
        }
    }

    /// Whether what is looked at is the head of a chain, and not one
    /// plugin.
    fn whole(&self) -> bool {
        match (&self.target, &self.strip) {
            (Some(target), Some(strip)) => target.uid == strip.holder,
            _ => false,
        }
    }

    // Goes on with the sound, and with every setting that moves.
    fn follow(&mut self, set: &impl Fn(usize) -> f64) {
        let whole = self.whole();
        let Some(target) = &mut self.target else {
            return;
        };
        let about = target.look.about();
        // Where the sound is read: at both ends of the one, or from
        // what the head of a chain lets go to wherever it ends.
        let end = match self.strip.as_ref().filter(|_| whole) {
            Some(strip) if strip.chain.ends(about.sender) != End::Itself => {
                strip.end.as_ref().map(|(uid, look)| (*uid, look.clone()))
            }
            _ => Some((target.uid, target.look.clone())),
        };
        if target.ends_at != end.as_ref().map_or(0, |(uid, _)| *uid) {
            (target.ends, target.live, target.was_late) = (None, None, None);
            target.ends_at = 0;
        }
        if let (None, Some((uid, look))) = (&target.ends, end) {
            target.ends_at = uid;
            // Of itself, what it hears; of any other, what it makes.
            let out = uid != self.others.me();
            target.ends = Some(match uid == target.uid {
                true => Ends::of(&look),
                false => Ends::between(
                    Tap {
                        look: target.look.clone(),
                        out: about.sender,
                    },
                    Tap { look, out },
                ),
            });
        }
        let rate = target.look.rate() as f64;
        let halves = set(HALVES) > 0.5;
        if target.live.as_ref().map(|live| live.rate) != Some(rate) {
            target.live = (rate > 0.0).then(|| Live::new(rate, set(LOOK_BACK), halves));
        }
        if let (Some(ends), Some(live)) = (&mut target.ends, &mut target.live)
            && ends.agree()
        {
            live.look_back(set(LOOK_BACK));
            live.halves(halves);
            target.frames.clear();
            if !ends.pull(&mut target.frames) {
                live.starts_again();
            }
            if !target.frames.is_empty() {
                target.came = Some(Instant::now());
                live.feed(&target.frames);
            }
            // While a test is played the ends must not be moved.
            if live.recorded.is_none()
                && let Some(late) = live.listen_for_late(APART)
            {
                // Two ends of one are lined up by what it tells the
                // host already. A filter alone is heard as a little
                // late, which is no reason to move them.
                let least = if ends.one() { 48.0 } else { 1.0 };
                let steady = target
                    .was_late
                    .is_some_and(|was| (was - late.frames).abs() < 1.0);
                target.was_late = Some(late.frames);
                if late.sure > 0.6 && steady && late.frames.abs() >= least {
                    ends.settle(late.frames.round() as i64);
                    target.was_late = None;
                    live.starts_again();
                }
            }
        }
        // Its settings, and those of the rest of the chain.
        let mut moved = false;
        if let Some(listened) = &mut target.listened {
            let who = (target.uid, about.named.plugin.as_str());
            moved |= target
                .moves
                .listen(who, &target.look, &about.rows, listened);
        } else if !about.rows.is_empty() {
            target.listened = Some(Listened::new(&target.look));
        }
        let steps = self.strip.iter_mut().flat_map(|strip| &mut strip.steps);
        for link in steps.filter_map(|(_, link)| link.as_mut()) {
            let about = link.look.about();
            if link.uid == target.uid || about.rows.is_empty() {
                continue;
            }
            match &mut link.listened {
                Some(listened) if whole => {
                    let who = (link.uid, about.named.plugin.as_str());
                    moved |= target.moves.listen(who, &link.look, &about.rows, listened);
                }
                Some(_) => {}
                None => link.listened = Some(Listened::new(&link.look)),
            }
        }
        if moved {
            self.tell_moves();
        }
    }

    // The person's own sound: tried when there is a new one, read once
    // it has been, and told of.
    fn keep_mine(&mut self, halves: bool) {
        let mine = self.mine.clone();
        let mut said = json!({ "mine": mine.as_ref().map(|mine| mine.said()) });
        if let Some(target) = &mut self.target {
            // A copy runs at the rate the host does.
            let rate = target.look.rate() as f64;
            let other = mine.as_ref().is_some_and(|mine| mine.rate != rate);
            let mine = mine.filter(|_| !other);
            let is = |a: &Option<Arc<Mine>>, b: &Option<Arc<Mine>>| match (a, b) {
                (Some(a), Some(b)) => Arc::ptr_eq(a, b),
                (a, b) => a.is_none() && b.is_none(),
            };
            if !is(&target.trials.mine, &mine) {
                target.trials.try_mine(mine.clone());
                target.mine = None;
            }
            if let Some((of, back, late)) = target.trials.came.take() {
                target.mine = Some(mine::Heard::new(of, &back, late, halves));
            }
            if let Some(heard) = &mut target.mine {
                heard.halves(halves);
            }
            said["read"] = json!(target.mine.is_some());
            said["rate"] = json!(rate);
            said["other_rate"] = json!(other);
        }
        self.tell("mine", said);
    }

    // What is read of: the music, or the person's own sound.
    fn reads(&self) -> Option<&Live> {
        let target = self.target.as_ref()?;
        let mine = target.mine.as_ref().filter(|_| self.reads_mine);
        mine.map(|heard| &heard.live).or(target.live.as_ref())
    }

    // What the tests can be put through: a copy of the one, of each of
    // a chain that is all ours, or nothing without being heard.
    fn copies(&self) -> Option<Vec<Copied>> {
        let target = self.target.as_ref()?;
        let copy = |look: &Arc<Look>| {
            let about = look.about();
            let settings = about.settings();
            (look.here() && about.inputs > 0 && !about.named.plugin.is_empty()).then(|| Copied {
                look: look.clone(),
                values: look.values().into_iter().take(settings).collect(),
            })
        };
        if !self.whole() {
            return Some(vec![copy(&target.look)?]);
        }
        // One that holds its own chain and is no sender is copied with
        // all it holds.
        let strip = self.strip.as_ref()?;
        if !target.look.about().sender {
            return Some(vec![copy(&target.look)?]);
        }
        let copies: Option<Vec<Copied>> = strip
            .steps
            .iter()
            .map(|(_, link)| copy(&link.as_ref()?.look))
            .collect();
        copies.filter(|copies| !copies.is_empty())
    }

    fn start(&mut self, how: How, set: &impl Fn(usize) -> f64) {
        let Some(target) = &mut self.target else {
            return;
        };
        let rate = target.look.rate() as f64;
        if rate <= 0.0 {
            return;
        }
        target.tested = match &how {
            How::Copies(copies) => copies.iter().flat_map(|one| one.values.clone()).collect(),
            How::Aloud(_) => Vec::new(),
        };
        let fan = match &how {
            How::Copies(copies) if copies.len() == 1 => {
                target.trials.readings.fan.as_ref().map(|fan| fan.row)
            }
            _ => None,
        };
        let mine = target.trials.mine.as_ref().map(|_| Job::Mine);
        let jobs = match &how {
            How::Copies(_) => mine.into_iter().chain(all()).collect(),
            How::Aloud(_) => ALOUD.to_vec(),
        };
        target.trials.start(how, &jobs, rate, set(TEST_LEVEL));
        if let Some(row) = fan {
            target.trials.fan(row);
        }
        (target.began, target.stood, target.moved) = (Instant::now(), false, None);
    }

    fn test(&mut self, set: &impl Fn(usize) -> f64, deep: Option<Deep>) {
        let copies = self.copies();
        let whole = copies.clone();
        let Some(target) = &mut self.target else {
            return;
        };
        // What it is due to be tested at, and whether that has rested.
        let mut due = None;
        if let Some(copies) = copies.filter(|_| set(FOLLOW) > 0.5 && target.look.rate() > 0.0) {
            let values: Vec<f64> = copies.iter().flat_map(|one| one.values.clone()).collect();
            let test = &target.trials.readings;
            let stale = values != target.tested
                || test.level_db != set(TEST_LEVEL)
                || test.rate != target.look.rate() as f64;
            let now = Instant::now();
            if values != target.values {
                let first = target.moved.map_or(now, |(first, _)| first);
                target.moved = Some((first, now));
                target.values = values;
            }
            let rested = target
                .moved
                .is_none_or(|(first, last)| last.elapsed() > RESTS || first.elapsed() > WAITS);
            // One played out loud is let finish.
            let aloud = test.aloud && target.trials.now().is_some();
            if stale && rested && !aloud {
                due = Some(copies);
            }
        } else if target.trials.mine.is_some() && !target.trials.began() {
            // Nothing tests by itself, but a sound was given to be.
            due = whole;
        }
        if let Some(copies) = due {
            self.start(How::Copies(copies), set);
        }
        let Some(target) = &mut self.target else {
            return;
        };
        let Some(live) = &mut target.live else {
            return;
        };
        if let Some(deep) = deep {
            target.trials.want(deep);
        }
        let news = target.trials.tend(live);
        let mut moves = false;
        if !target.stood
            && let Some(stand) = Stand::of(&target.trials.readings, target.trials.now())
        {
            target.stood = true;
            moves = target.moves.stands(stand, target.began);
        }
        if news {
            self.tell_test();
        }
        if moves {
            self.tell_moves();
        }
    }

    fn act(&mut self, one: Do, set: &impl Fn(usize) -> f64) {
        match one {
            Do::Test => {
                if let Some(copies) = self.copies() {
                    self.start(How::Copies(copies), set);
                }
            }
            Do::Aloud => {
                let sender = self.target.as_ref().map(|target| target.look.clone());
                if let Some(look) = sender.filter(|look| look.about().sender) {
                    self.start(How::Aloud(look), set);
                }
            }
            Do::Stop => {
                if let Some(target) = &mut self.target {
                    target.trials.stop();
                    if let Some(live) = &mut target.live {
                        live.recorded = None;
                    }
                }
                self.tell_test();
            }
            Do::Fan(row) => {
                if let Some(target) = &mut self.target {
                    match row {
                        Some(row) => target.trials.fan(row),
                        None => target.trials.no_fan(),
                    }
                }
                self.tell_test();
            }
            Do::Recount => {
                if let Some(live) = self.target.as_mut().and_then(|t| t.live.as_mut()) {
                    live.recount();
                }
            }
            Do::Hold(on) => self.hold(on),
            Do::Capture(note) => {
                let said = match self.capture(&note) {
                    Ok(dir) => {
                        let name = dir.file_name().map(|n| n.to_string_lossy().into_owned());
                        let folder = dir.to_string_lossy().into_owned();
                        *held(&self.common.captured) = Some(dir);
                        json!({ "name": name, "folder": folder })
                    }
                    Err(why) => json!({ "trouble": why }),
                };
                self.told.remove("captured");
                self.tell("captured", said);
            }
        }
    }

    fn label(&self) -> String {
        let label = self.picked.as_ref().map(|picked| picked.it.label());
        let label = label.unwrap_or_default();
        match self.whole() {
            true => format!("The chain from {label}"),
            false => label,
        }
    }

    // Keeps the lines as they are now, to hold others against.
    fn hold(&mut self, on: bool) {
        let now = self.target.as_ref().filter(|_| on).map(|target| {
            let live = self.reads().filter(|live| live.told());
            json!({
                "label": self.label(),
                "gain": live.map(|live| said::all(2, live.gain())),
                "test": target.trials.readings.swept.as_ref()
                    .map(|_| said::readings(&target.trials.readings)),
            })
        });
        self.held.clone_from(&now);
        held(&self.common.wishes).held.clone_from(&now);
        held(&self.common.keep).push((HELD, now.map(|now| now.to_string())));
    }

    // ---- what is told

    fn stands(&self, it: Option<&Ours>) -> &'static str {
        if self.picked.is_none() {
            return "none";
        }
        let (Some(_), Some(target)) = (it, &self.target) else {
            return "away";
        };
        let about = target.look.about();
        if !target.look.here() || about.named.plugin.is_empty() {
            return "asking";
        }
        if about.inputs == 0 {
            return "instrument";
        }
        let Some(ends) = &target.ends else {
            return "no-end";
        };
        if target.came.is_none_or(|at| at.elapsed().as_secs() >= 1) {
            return match ends.agree() || target.look.rate() == 0.0 {
                true => "stopped",
                false => "apart",
            };
        }
        match target.live.as_ref().is_some_and(Live::heard) {
            true => "on",
            false => "quiet",
        }
    }

    fn tell_who(&mut self, here: &[Ours], it: Option<&Ours>) {
        let track = self.others.my_track();
        let near = |one: &Ours| track.is_empty() || one.track != track;
        let mut all: Vec<&Ours> = here.iter().collect();
        all.sort_by_key(|one| (near(one), one.label().to_lowercase()));
        let list: Vec<Value> = all.iter().map(|one| said::ours(one)).collect();
        let picked = self.picked.as_ref().map(|picked| {
            // As it goes by now, if it is there.
            let mut said = said::ours(it.unwrap_or(&picked.it));
            if let Some(target) = &self.target {
                let about = target.look.about();
                said["version"] = json!(about.version);
                said["maker"] = json!(about.maker);
                said["sender"] = json!(about.sender);
                said["settings"] = said::settings(&about, &target.look);
            }
            said
        });
        let whole = self.whole();
        let (stands, silent) = (self.stands(it), self.copies().is_some());
        let aloud = self
            .target
            .as_ref()
            .is_some_and(|target| target.look.about().sender);
        let held = self.held.clone();
        self.tell(
            "who",
            json!({
                "all": list, "picked": picked, "stands": stands,
                "whole": whole, "silent": silent, "aloud": aloud,
            }),
        );
        self.tell("held", json!({ "held": held }));
    }

    fn tell_strip(&mut self) {
        let whole = self.whole();
        if let Some(target) = &mut self.target {
            target.cost = target.look.cost();
        }
        let (uid, cost) = self
            .target
            .as_ref()
            .map_or((0, Cost::default()), |target| (target.uid, target.cost));
        let Some(strip) = &mut self.strip else {
            self.tell("chain", json!({ "steps": null }));
            return;
        };
        let steps: Vec<Value> = strip
            .steps
            .iter_mut()
            .map(|(step, link)| {
                let mut told = said::step(step);
                if let Some(link) = link {
                    link.cost = match link.uid == uid {
                        true => cost,
                        false => link.look.cost(),
                    };
                    link.levels = levels(&link.look);
                    told["uid"] = json!(link.uid.to_string());
                    told["here"] = json!(link.look.here());
                    told["cost"] = said::to(4, link.cost.mean as f64);
                    told["louder"] = link
                        .levels
                        .map_or(Value::Null, |[i, o]| said::to(1, (o - i) as f64));
                }
                told
            })
            .collect();
        let sender = strip.look.about().sender;
        let said = json!({
            "steps": steps,
            "of": strip.holder.to_string(),
            "whole": whole,
            // Whether the one that tells of it has all of it inside.
            "held": !sender && strip.chain.ends(sender) == End::Itself,
            "end": said::end(&strip.chain, sender),
            "ended": strip.end.as_ref().is_some_and(|(_, look)| look.here())
                || strip.chain.ends(sender) == End::Itself,
        });
        self.tell("chain", said);
    }

    // What it takes to run: of a chain that nobody holds whole, all of
    // it that is ours.
    fn cost(&self) -> Cost {
        let own = self.target.as_ref().map_or(Cost::default(), |t| t.cost);
        let parted = |strip: &&Strip| self.whole() && strip.look.about().sender;
        let Some(strip) = self.strip.as_ref().filter(parted) else {
            return own;
        };
        let costs = || {
            strip
                .steps
                .iter()
                .filter_map(|(_, link)| Some(link.as_ref()?.cost))
        };
        let mean = costs().map(|cost| cost.mean).sum::<f32>();
        Cost {
            mean,
            worst: costs().map(|cost| cost.worst).fold(mean, f32::max),
        }
    }

    fn tell_live(&mut self, view: usize) {
        let Some(target) = &self.target else {
            return;
        };
        let Some(live) = self.reads() else {
            return;
        };
        let mine = self.reads_mine && target.mine.is_some();
        let (ends, cost) = (target.ends.as_ref(), self.cost());
        let mut said = json!({
            "mine": mine,
            "loudness": live.loudness().map(|db| said::to(1, db as f64)),
            "true_peaks": live.true_peaks().map(|db| said::to(1, db as f64)),
            "said_late_ms": said::to(3, target.look.late() as f64 * 1000.0 / live.rate),
            // How late it is beyond that, as far as could be heard.
            "late_ms": said::to(3, ends.map_or(0, Ends::late) as f64 * 1000.0 / live.rate),
            "sure": live.late.map_or(Value::Null, |late| said::to(2, late.sure)),
            "cost": [
                said::to(4, cost.mean as f64), said::to(4, cost.worst as f64),
            ],
            "rendering": target.look.rendering(),
            "told": live.told(),
        });
        match view {
            TONE => said["curves"] = live.curves().iter().map(said::curve).collect(),
            LEVELS => {
                said["levels"] = live
                    .levels
                    .iter()
                    .map(|[i, o]| json!([said::to(1, *i as f64), said::to(1, *o as f64)]))
                    .collect();
            }
            WAVE => said["wave"] = live.wave().iter().map(|w| wave(w)).collect(),
            _ => {}
        }
        self.tell("live", said);
        let found = said::found(&self.found());
        self.tell("found", json!({ "found": found }));
    }

    fn found(&self) -> Vec<Found> {
        let Some(target) = &self.target else {
            return Vec::new();
        };
        let heard = self.reads().map(|live| Heard {
            loudness: live.loudness(),
            true_peaks: live.true_peaks(),
            no_number: live.no_number,
            cost: self.cost(),
            upside_down: live
                .late
                .is_some_and(|late| late.sure > 0.7 && late.upside_down),
        });
        let mut all = found(&target.trials.readings, heard.as_ref());
        all.extend(target.look.record().iter().flat_map(asked::found));
        all
    }

    fn tell_test(&mut self) {
        let Some(target) = &self.target else {
            return;
        };
        let now = target.trials.now().map(|job| job.title());
        let mut said = said::readings(&target.trials.readings);
        said["now"] = json!(now);
        said["trouble"] = json!(target.trials.trouble);
        self.tell("test", said);
        let test = &self.target.as_ref().expect("as above").trials.readings;
        let deep = json!({ "map": said::map(&test.map), "scan": said::scan(&test.scan) });
        self.tell("deep", deep);
    }

    // Only while it is on the glass: it moves all the time.
    fn tell_asked(&mut self) {
        let Some(target) = &self.target else {
            return;
        };
        let record = target.look.record();
        let said = record.map_or_else(|| json!({ "calls": null }), |record| asked::told(&record));
        self.tell("asked", said);
    }

    fn tell_moves(&mut self) {
        let Some(target) = &self.target else {
            return;
        };
        let moves: Vec<Value> = target.moves.all.iter().rev().map(said::moved).collect();
        self.tell("moves", json!({ "moves": moves }));
    }

    // ---- a capture

    fn capture(&self, note: &str) -> Result<PathBuf, &'static str> {
        let home = self.home.as_ref().ok_or("There is nowhere to keep it")?;
        let target = self.target.as_ref().ok_or("There is nothing to capture")?;
        if !target.look.here() {
            return Err("What is looked at is not there");
        }
        let at = SystemTime::now();
        let label = self.label();
        // Each of ours there is to look at, and what it would save.
        let mut looks: Vec<(u64, Arc<Look>)> = Vec::new();
        let steps = self.strip.iter().flat_map(|strip| &strip.steps);
        let links = steps.filter_map(|(_, link)| link.as_ref());
        for (uid, look) in std::iter::once((target.uid, &target.look))
            .chain(links.map(|link| (link.uid, &link.look)))
        {
            if look.here() && looks.iter().all(|(had, _)| *had != uid) {
                looks.push((uid, look.clone()));
            }
        }
        let asked: Vec<u64> = looks.iter().map(|(_, look)| look.ask_state()).collect();
        let until = Instant::now() + Duration::from_millis(1500);
        let mut states = Vec::new();
        let mut files = HashMap::new();
        for (i, ((uid, look), asked)) in looks.iter().zip(asked).enumerate() {
            let bytes = loop {
                match look.state(asked) {
                    Some(bytes) => break bytes,
                    None if Instant::now() > until => break Vec::new(),
                    None => std::thread::sleep(Duration::from_millis(10)),
                }
            };
            if bytes.is_empty() {
                continue;
            }
            let plugin = capture::plain(&look.about().named.plugin);
            if let Some(record) = look.record() {
                states.push(State {
                    file: format!("{}-{plugin}.calls.txt", i + 1),
                    bytes: record.write().into_bytes(),
                });
            }
            let file = format!("{}-{plugin}.state", i + 1);
            files.insert(*uid, file.clone());
            states.push(State { file, bytes });
        }
        let about = target.look.about();
        let mut what = said::about(&about, &target.look, &label);
        what["state"] = json!(files.get(&target.uid));
        what["uid"] = json!(target.uid.to_string());
        let mut pictures = Vec::new();
        let chain = self.strip.as_ref().map(|strip| {
            let steps: Vec<Value> = strip
                .steps
                .iter()
                .map(|(step, link)| {
                    if let Step::Other(other) = step {
                        let there = other
                            .pictures
                            .iter()
                            .filter_map(|name| pictures::at(home, name));
                        pictures.extend(there);
                    }
                    let Some(link) = link.as_ref().filter(|link| link.look.here()) else {
                        return said::step(step);
                    };
                    let mut said = said::about(&link.look.about(), &link.look, &step.label());
                    said["kind"] = step.write()["kind"].clone();
                    said["name"] = json!(step.label());
                    said["uid"] = json!(link.uid.to_string());
                    said["state"] = json!(files.get(&link.uid));
                    said["cost"] = json!([link.cost.mean, link.cost.worst]);
                    said["louder_db"] = json!(link.levels.map(|[i, o]| o - i));
                    said["looked_at"] = json!(link.uid == target.uid);
                    said
                })
                .collect();
            let sender = strip.look.about().sender;
            json!({
                "steps": steps,
                "end": said::end(&strip.chain, sender),
                "whole": self.whole(),
            })
        });
        let live = target.live.as_ref();
        let kept = live.map_or(0, |live| live.kept.len());
        let next = target.ends.as_ref().map_or(0, Ends::at);
        let moves: Vec<Value> = target
            .moves
            .all
            .iter()
            .map(|moved| {
                let mut said = said::moved(moved);
                // The frame of the sound beside it that it was made
                // at, where both are counted by the same instance.
                let back = next.saturating_sub(moved.at) as usize;
                let known = moved.uid == target.uid && !self.whole() && back <= kept;
                said["frame"] = json!(known.then(|| kept - back));
                said
            })
            .collect();
        let sound: [Vec<f32>; 4] = std::array::from_fn(|k| {
            live.map_or(Vec::new(), |live| {
                live.kept.iter().map(|frame| frame[k]).collect()
            })
        });
        let test = &target.trials.readings;
        let info = KitIntrospect::INFO;
        let said = json!({
            "schema": capture::SCHEMA,
            "made": capture::stamp(at),
            "by": { "plugin": info.name, "version": info.version },
            "note": note,
            "rate": live.map_or(0.0, |live| live.rate),
            "frames": kept,
            "sound": (kept > 0).then_some(["before.wav", "after.wav"]),
            // Where the readings by pitch lie, for both kinds.
            "points_hz": (0..kit_probe::POINTS)
                .map(|k| said::to(2, kit_probe::point_hz(k)))
                .collect::<Vec<_>>(),
            "what": what,
            "chain": chain,
            "live": live.map(|live| json!({
                "loudness": live.loudness(),
                "true_peaks": live.true_peaks(),
                "late_frames": target.ends.as_ref().map(Ends::late),
                "late_heard": live.late.map(|late| json!({
                    "frames": late.frames, "sure": late.sure, "upside_down": late.upside_down,
                })),
                "cost": [target.cost.mean, target.cost.worst],
                "halves": if live.by_halves() { "mid-side" } else { "left-right" },
                "curves": live.told()
                    .then(|| live.curves().iter().map(said::curve).collect::<Vec<_>>()),
            })),
            "test": test.swept.as_ref().map(|_| {
                let mut said = said::readings(test);
                said["map"] = said::map(&test.map);
                said["scan"] = said::scan(&test.scan);
                said
            }),
            "held": self.held,
            "moves": moves,
            // As text, to be run again as it is.
            "host": target.look.record().map(|record| json!({
                "host": record.host,
                "format": record.format,
                "record": record.write(),
            })),
            "found": said::found(&self.found()),
        });
        let name = format!(
            "{}-{}",
            capture::stamp(at).replace(':', "").trim_end_matches('Z'),
            match capture::plain(&label) {
                name if name.is_empty() => "capture".into(),
                name => name,
            }
        );
        Capture {
            summary: capture::summary(&said),
            said,
            rate: live.map_or(0, |live| live.rate as u32),
            sound,
            states,
            pictures,
        }
        .write(home, &name)
        .map_err(|_| "It could not be written")
    }
}

// How loud the last of it is going in and coming out, in dB.
fn levels(look: &Look) -> Option<[f32; 2]> {
    const OVER: usize = 8192;
    let from = look.written().checked_sub(OVER as u64 + 512)?;
    let mut sums = [0.0f64; 2];
    let read = look.read(from, OVER, |_, [l, r, ol, or]| {
        sums[0] += (l as f64).powi(2) + (r as f64).powi(2);
        sums[1] += (ol as f64).powi(2) + (or as f64).powi(2);
    });
    let said = sums.map(|sum| (10.0 * (sum / OVER as f64).max(1e-20).log10()) as f32);
    (read && said[0] > -90.0).then_some(said)
}

fn wave(wave: &[f32]) -> Value {
    said::all(4, wave.iter().copied())
}
