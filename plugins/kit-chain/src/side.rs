//! The chain off the audio thread: what a project keeps of it, and
//! what the page can ask. Everything that touches a held plugin is
//! done on the host's own thread, by way of `Hand::on_main`.

use crate::channel;
use crate::copies::{self, Kept};
use crate::crew::{Crew, Shop, Stands};
use crate::guests::{choices, shown};
use crate::layout::{Layout, Which, id_key};
use crate::missed;
use crate::river::Eye;
use crate::stage::{Post, Stage};
use crate::tripwire::Tripwire;
use crate::windows::Windows;
use kit::look::{CHAIN, Copier};
use kit::{Carries, Common, Hand, Home, Parts, Plugin, Side};
use kit_hold::{Format, Held, Installed, Library, Refused, Setting, What};
use serde_json::{Value, json};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, OnceLock};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

/// What a host knows it by. A chain does not hold a chain.
pub const OWN_ID: &str = "dev.doesdev.kit-chain";
// How long after the page was last heard from it is taken to be shut,
// and how often the picture is drawn until then.
const SHUT: Duration = Duration::from_secs(3);
const DRAWS: Duration = Duration::from_millis(60);
// A tail with no end, as a host is told of one.
const ENDLESS: u32 = i32::MAX as u32;

type Errand = Box<dyn FnOnce(&mut Crew, &Hand) + Send>;
type Shops = Box<dyn Fn() -> Shop + Send + Sync>;

/// Where a new chain finds plugins, for a test to say: nothing said,
/// where this machine keeps them.
pub static SHOP: OnceLock<Shops> = OnceLock::new();

pub fn shop() -> Shop {
    if let Some(other) = SHOP.get() {
        return other();
    }
    let home = kit::defaults::home().map(|home| home.join("Kit Chain"));
    Shop {
        folders: kit_hold::folders(),
        wire: home.map(|home| Arc::new(Tripwire::new(home))),
        songs: kit_webui::songs::dir(),
    }
}

fn locked<T>(lock: &Mutex<T>) -> MutexGuard<'_, T> {
    lock.lock().unwrap_or_else(|poisoned| poisoned.into_inner())
}

/// What the two halves hold in common.
pub struct Shared {
    pub post: Arc<Post>,
    pub(crate) crew: Home<Crew>,
    windows: Home<Windows>,
    // What could not be done to the crew while a held plugin was busy.
    missed: Mutex<Vec<Errand>>,
    // The stage while no plugin has it: a host lets go of one and makes
    // another each time it starts.
    parked: Mutex<Option<Stage>>,
    pub closed: AtomicBool,
    // The copy that is kept for the next test.
    pub(crate) kept: Home<Kept>,
    // And of each step that is tried by itself.
    pub(crate) kept_steps: Home<BTreeMap<u32, Kept>>,
    // Copies someone is using, to be ended here once they are not; and
    // whether anyone is, of one that is such a copy itself.
    used: Mutex<Vec<Arc<Shared>>>,
    pub(crate) over: AtomicBool,
}

impl Shared {
    fn new(shop: Shop) -> Self {
        let post = Arc::new(Post::default());
        Self::of(Crew::new(shop, post.clone()), post)
    }

    /// The same for a chain of copies.
    pub(crate) fn of_copies(shop: Shop) -> Self {
        let post = Arc::new(Post::default());
        Self::of(Crew::of_copies(shop, post.clone()), post)
    }

    fn of(crew: Crew, post: Arc<Post>) -> Self {
        Self {
            crew: Home::new(crew),
            post,
            windows: Home::new(Windows::default()),
            missed: Mutex::default(),
            parked: Mutex::default(),
            closed: AtomicBool::new(false),
            kept: Home::new(Kept::default()),
            kept_steps: Home::new(BTreeMap::new()),
            used: Mutex::default(),
            over: AtomicBool::new(false),
        }
    }

    /// Lets go of every plugin it holds: first what plays, and then the
    /// rest. On the host's own thread, with nothing playing.
    pub(crate) fn end(&self) {
        self.closed.store(true, Ordering::Release);
        self.lets_go_of_stage();
        self.windows.with(Windows::clear);
        self.kept.with(Kept::end);
        let steps = self.kept_steps.with(std::mem::take);
        steps
            .into_iter()
            .flatten()
            .for_each(|(_, mut kept)| kept.end());
        let used = std::mem::take(&mut *locked(&self.used));
        used.iter().for_each(|copy| copy.end());
        self.crew.with(Crew::clear);
    }

    pub(crate) fn lets_go_of_stage(&self) {
        drop(locked(&self.parked).take());
    }

    /// Ends `copy` once whoever uses it is done with it.
    pub(crate) fn sees_out(&self, copy: Arc<Shared>) {
        locked(&self.used).push(copy);
    }

    fn tend_copies(&self) {
        self.kept.with(Kept::tend);
        self.kept_steps
            .with(|steps| steps.values_mut().for_each(Kept::tend));
        let mut done = Vec::new();
        locked(&self.used).retain(|copy| {
            let over = copy.over.load(Ordering::Acquire);
            if over {
                done.push(copy.clone());
            }
            !over
        });
        done.iter().for_each(|copy| copy.end());
    }

    // What a page asks for while a held plugin has a box of its own up
    // is done after, in the order it was asked.
    fn does(&self, hand: &Hand, with: Errand) {
        locked(&self.missed).push(with);
        self.crew.with(|crew| {
            loop {
                let next = std::mem::take(&mut *locked(&self.missed));
                if next.is_empty() {
                    return;
                }
                next.into_iter().for_each(|with| with(crew, hand));
            }
        });
    }

    // In three goes, as putting an editor in its window can be long and
    // run a message loop, and the crew is wanted under it.
    fn show(&self, hand: &Hand, key: u32) {
        let made = self.crew.with(|crew| {
            let title = crew.layout().step(key).map(|step| step.which.name.clone());
            let title = title.unwrap_or_default();
            self.windows
                .with(|windows| windows.make(crew, key, &title))
                .unwrap_or(Err(Refused::WouldNotShow))
        });
        let done = match made {
            None => Err(Refused::WouldNotShow),
            Some(Err(why)) => Err(why),
            Some(Ok(opening)) => opening.fill().map(|()| opening),
        };
        let trouble = match done {
            Ok(opening) => {
                self.windows.with(|windows| windows.put(opening));
                None
            }
            Err(why) => Some(why.to_string()),
        };
        let said = json!({ "kind": "opened", "step": key, "trouble": trouble });
        hand.say(&said.to_string());
    }

    pub fn park(&self, stage: Stage) {
        *locked(&self.parked) = Some(stage);
    }

    /// The stage for a host about to play, and how long what is on it
    /// rings. One that asks from a thread that is not its own, or from
    /// inside something a held plugin is doing, gets one with nobody on
    /// it, and they come as soon as they can.
    pub fn prepare(
        &self,
        was: Option<Stage>,
        rate: f32,
        block: usize,
        told: usize,
        rendering: bool,
    ) -> (Stage, u32) {
        let mut was = was.or_else(|| locked(&self.parked).take());
        let ready = self.crew.with(|crew| {
            crew.rendering(rendering);
            let stage = crew.prepare(was.take(), rate, block, told);
            (stage, crew.tail().unwrap_or(ENDLESS))
        });
        ready.unwrap_or_else(|| {
            let stage = Stage::empty(rate, block, told);
            self.post.is_lost(&stage);
            (stage, 0)
        })
    }
}

/// The side itself. The page says `{open: true}` when it opens and
/// something at least each second. It says `{chain}`, the whole of it
/// as it now is; `{pick, format}`, a file it would have a plugin from;
/// `{list: true}`; `{settings}` of a step; `{set: {step, id, to}}`; and
/// `{again}`, a step to be tried once more; `{edit}`, one whose own
/// editor is to be opened; and `{missed: true}`, to be told what each
/// step is worth; `{songs: true}`, for every channel something is kept
/// of; and `{channel, past}`, to have one of those, `past` being the
/// last number the page has given a step. It is told `laid`, a preset's
/// chain, ready for it to lay; `channels` and `brought`, a channel as a
/// chain, ready to be put in; and `chain`, `there`, `picked`, `settings`,
/// `said`, `opened`, `moved`, `missed` and `river`.
pub struct Keeper {
    shared: Arc<Shared>,
    // Whether the host's thread has been asked and has not been yet.
    asked: Arc<AtomicBool>,
    page: Option<Instant>,
    drawn: Option<Instant>,
    said: Arc<Mutex<Option<String>>>,
    eye: Eye,
    songs: Option<PathBuf>,
    // What would be missed, being found.
    finds: Option<(Arc<AtomicBool>, JoinHandle<()>)>,
}

// What the name of a part starts with that is a step's.
const STEP: &str = "step.";

fn part(key: u32) -> String {
    format!("{STEP}{key}")
}

/// What a preset has beside the settings: the chain, and what each
/// plugin in it saves.
pub const CARRIES: Carries = Carries {
    takes: |name, _| name == CHAIN || name.starts_with(STEP),
    words: |parts| {
        let (layout, _) = read(parts);
        let names = layout.steps().map(|step| step.which.name.as_str());
        names.collect::<Vec<_>>().join(", ")
    },
};

pub(crate) fn read(parts: &Parts) -> (Layout, Vec<(u32, Vec<u8>)>) {
    let words = parts.get(CHAIN).unwrap_or_default();
    let layout = Layout::parse(&String::from_utf8_lossy(words));
    let state = |key: u32| Some((key, parts.get(&part(key))?.to_vec()));
    let states = layout.steps().filter_map(|step| state(step.key)).collect();
    (layout, states)
}

fn put_layout(layout: &Layout, hand: &Hand) {
    match layout.items.is_empty() {
        true => hand.keep().remove(CHAIN),
        false => {
            let words = layout.write().to_string();
            if hand.keep().get(CHAIN).as_deref() != Some(words.as_bytes()) {
                hand.keep().put(CHAIN, words.as_bytes());
            }
        }
    }
}

// Whether that is a Kit Chain, in either format.
pub(crate) fn is_own(id: &str) -> bool {
    let [a, b, c, d] = crate::KitChain::INFO.vst3_processor;
    id == OWN_ID || id == format!("{a:08X}{b:08X}{c:08X}{d:08X}")
}

// What is installed, each name once with the formats it is there in.
fn there(all: Vec<Installed>) -> Value {
    let own = |one: &Installed| {
        one.name.eq_ignore_ascii_case("kit-chain") || one.name.eq_ignore_ascii_case("Kit Chain")
    };
    let mut rows: Vec<(String, Vec<&str>)> = Vec::new();
    for one in all.into_iter().filter(|one| !own(one)) {
        let format = one.format.name();
        match rows.iter_mut().find(|(name, _)| *name == one.name) {
            Some((_, formats)) if formats.contains(&format) => (),
            Some((_, formats)) => formats.push(format),
            None => rows.push((one.name, vec![format])),
        }
    }
    let row = |(name, formats)| json!({ "name": name, "formats": formats });
    let rows: Vec<Value> = rows.into_iter().map(row).collect();
    json!({ "kind": "there", "all": rows })
}

// What is in a file, for a person to pick from.
pub(crate) fn inside(crew: &Crew, name: &str, format: Format) -> Value {
    let which = Which {
        file: name.to_string(),
        format,
        ..Which::default()
    };
    let Some(file) = crew.shop().find(&which) else {
        return json!({ "trouble": "It is not on this computer" });
    };
    let opened = crew
        .shop()
        .over(name, format, || Library::open(Path::new(&file)));
    let library = match opened {
        Ok(library) => library,
        Err(why) => return json!({ "trouble": why.to_string() }),
    };
    let sounds = library.plugins().iter();
    let sounds =
        sounds.filter(|one| one.is_effect() || one.is_instrument() || one.is_note_effect());
    let all: Vec<Value> = sounds
        .filter(|one| !is_own(&one.id))
        .map(|one| {
            let ours = one.maker == kit::VENDOR;
            let mut row = json!({
                "kind": if ours { "ours" } else { "other" },
                if ours { "plugin" } else { "name" }: one.name,
                "file": name,
                id_key(format): one.id,
                "maker": one.maker,
                "version": one.version,
            });
            if one.is_instrument() {
                row["instrument"] = json!(true);
            }
            if one.is_note_effect() {
                row["player"] = json!(true);
            }
            row
        })
        .collect();
    match all.is_empty() {
        true => json!({ "trouble": "There is nothing in it that a chain can hold" }),
        false => json!({ "all": all }),
    }
}

fn settings(crew: &Crew, key: u32) -> Value {
    let rows = crew.with(key, |held| {
        let all = held.settings();
        let row = |s: Setting| {
            let at = held.value(s.id).unwrap_or(s.default);
            json!({
                "id": s.id,
                "title": s.title,
                "group": s.group,
                "lo": s.lo,
                "hi": s.hi,
                "default": s.default,
                "stepped": s.stepped,
                "at": at,
                "words": held.words(s.id, at).unwrap_or_default(),
                "choices": choices(held, &s),
            })
        };
        let rows: Vec<Value> = shown(held).map(row).collect();
        // Its meters and what it would rather hide are not its settings.
        let in_all = all.iter().filter(|s| !s.hidden && !s.shows).count();
        json!({ "in_all": in_all, "rows": rows })
    });
    let mut said = rows.unwrap_or(json!({ "in_all": 0, "rows": [] }));
    said["kind"] = json!("settings");
    said["step"] = json!(key);
    said
}

// The chain as it is, and how each step stands.
fn told(crew: &Crew) -> Value {
    let stands = crew.layout().steps().filter_map(|step| {
        let not = match crew.stands(step.key)? {
            Stands::Plays => return None,
            Stands::Not(why) => why,
        };
        Some((step.key.to_string(), json!(not)))
    });
    let grips = crew.layout().grips.iter();
    let titles: Vec<&str> = grips
        .map(|grip| crew.title(grip.step, grip.id).unwrap_or(""))
        .collect();
    let those = |is: &dyn Fn(u32) -> bool| -> Vec<u32> {
        let keys = crew.layout().steps().map(|step| step.key);
        keys.filter(|key| is(*key)).collect()
    };
    // What is heard of the notes each plays where nobody has said.
    let keys = crew.layout().steps().map(|step| step.key);
    let players = keys.filter_map(|key| Some((key.to_string(), json!(crew.gives(key)?.word()))));
    let keys = crew.layout().steps().map(|step| step.key);
    let outputs = keys.filter_map(|key| Some((key.to_string(), json!(crew.outputs(key)?))));
    json!({
        "kind": "chain",
        "titles": titles,
        "outputs": outputs.collect::<serde_json::Map<_, _>>(),
        "players": players.collect::<serde_json::Map<_, _>>(),
        "keyed": those(&|key| crew.is_keyed(key)),
        "edited": those(&|key| Windows::can_open(crew, key)),
        "instruments": those(&|key| crew.is_instrument(key)),
        "noted": those(&|key| crew.takes_notes(key)),
        "chain": crew.layout().write(),
        "not": stands.collect::<serde_json::Map<_, _>>(),
        "waits": crew.waits(),
    })
}

impl Keeper {
    pub fn new(shop: Shop) -> Self {
        Self {
            songs: shop.songs.clone(),
            shared: Arc::new(Shared::new(shop)),
            asked: Arc::default(),
            page: None,
            drawn: None,
            said: Arc::default(),
            eye: Eye::default(),
            finds: None,
        }
    }

    fn find_missed(&mut self, hand: &Hand) {
        if self.finds.as_ref().is_some_and(|(_, on)| !on.is_finished()) {
            return;
        }
        let stop = Arc::new(AtomicBool::new(false));
        let (stops, main) = (stop.clone(), hand.main());
        let shared = Arc::downgrade(&self.shared);
        let thread = std::thread::Builder::new().name("kit chain missed".into());
        let thread = thread.spawn(move || {
            let said = missed::told(&shared, &main, &stops);
            let said = said.unwrap_or(json!({
                "kind": "missed", "steps": [], "trouble": "It could not be found out",
            }));
            main.run(move |hand| hand.say(&said.to_string()));
        });
        self.finds = thread.ok().map(|thread| (stop, thread));
    }

    // Has `with` done to the crew on the host's thread.
    fn with(&self, hand: &Hand, with: impl FnOnce(&mut Crew, &Hand) + Send + 'static) {
        let shared = self.shared.clone();
        hand.on_main(move |hand| shared.does(hand, Box::new(with)));
    }

    fn draw(&mut self, hand: &Hand) {
        self.drawn = Some(Instant::now());
        let river = locked(&self.shared.post.river).clone();
        let Some((rate, joints)) = river else {
            return;
        };
        let at = self.shared.post.at();
        let parts = joints.iter().flat_map(|joint| &joint.parts);
        let last = parts.map(|part| part.late).max().unwrap_or(0);
        let tenth = |x: f32| (x * 10.0).round() / 10.0;
        let all: Vec<Value> = joints
            .iter()
            .map(|joint| {
                let (db, rms) = self.eye.see(joint, at, last, rate);
                let db: Vec<i32> = db.iter().map(|x| x.round() as i32).collect();
                let gain = joint.levers.as_ref().map(|levers| levers.gain());
                json!({
                    "after": joint.key,
                    "lane": joint.lane,
                    "db": db,
                    "rms": tenth(rms),
                    "up": gain.map(|gain| tenth(20.0 * gain.max(1e-6).log10())),
                })
            })
            .collect();
        hand.say(&json!({ "kind": "river", "joints": all }).to_string());
    }
}

impl Side for Keeper {
    fn common(&self) -> Option<Common> {
        Some(self.shared.clone())
    }

    fn copier(&self, hand: &Hand) -> Option<Copier> {
        let (shared, main) = (Arc::downgrade(&self.shared), hand.main());
        let of_step = move |key| copies::copier_of(shared.clone(), main.clone(), key);
        self.shared
            .crew
            .with(|crew| crew.shows_guests(Box::new(of_step)));
        Some(copies::copier(&self.shared, hand))
    }

    fn hear(&mut self, message: &str, hand: &Hand) {
        let Ok(said) = serde_json::from_str::<Value>(message) else {
            return;
        };
        self.page = Some(Instant::now());
        if said["open"] == true {
            *locked(&self.said) = None;
        }
        if let Some(chain) = said.get("chain") {
            let layout = Layout::read(chain);
            self.with(hand, move |crew, hand| {
                put_layout(&layout, hand);
                crew.lay(layout);
            });
        }
        if said["list"] == true {
            self.with(hand, |crew, hand| {
                let all = kit_hold::installed(&crew.shop().folders);
                hand.say(&there(all).to_string());
            });
        }
        if let Some(name) = said["pick"].as_str().map(str::to_string) {
            let on = said["for"].clone();
            let format = match said["format"] == Format::Vst3.name() {
                true => Format::Vst3,
                false => Format::Clap,
            };
            self.with(hand, move |crew, hand| {
                let mut found = inside(crew, &name, format);
                (found["kind"], found["for"]) = (json!("picked"), on);
                hand.say(&found.to_string());
            });
        }
        let step = |value: &Value| value.as_u64().and_then(|n| u32::try_from(n).ok());
        // Read here and not on the host's thread: there may be many.
        if said["songs"] == true {
            hand.say(&channel::told(self.songs.as_deref()).to_string());
        }
        if let Some(id) = said["channel"].as_str() {
            let past = step(&said["past"]).unwrap_or(0);
            if let Some(found) = channel::find(self.songs.as_deref(), id) {
                self.with(hand, move |crew, hand| {
                    hand.say(&channel::brought(crew, &found, past).to_string());
                });
            }
        }
        if let Some(key) = step(&said["settings"]) {
            self.with(hand, move |crew, hand| {
                hand.say(&settings(crew, key).to_string());
            });
        }
        if let Some(key) = step(&said["edit"]) {
            let shared = self.shared.clone();
            hand.on_main(move |hand| shared.show(hand, key));
        }
        if said["missed"] == true {
            self.find_missed(hand);
        }
        if let Some(key) = step(&said["again"]) {
            self.with(hand, move |crew, _| crew.try_again(key));
        }
        let set = &said["set"];
        if let (Some(key), Some(id), Some(to)) =
            (step(&set["step"]), step(&set["id"]), set["to"].as_f64())
        {
            self.with(hand, move |crew, hand| {
                crew.set(key, id, to);
                let words = crew.with(key, |held| held.words(id, to)).flatten();
                let said = json!({
                    "kind": "said", "step": key, "id": id, "to": to, "words": words,
                });
                hand.say(&said.to_string());
            });
        }
    }

    // On the host's own thread, before its call returns: the chain has
    // to be there for the next block.
    fn opened(&mut self, hand: &Hand) {
        let (layout, states) = read(&hand.keep().parts());
        let shared = self.shared.clone();
        let late = shared
            .crew
            .with(|crew| crew.open(layout.clone(), states.clone()));
        match late {
            Some(Some(late)) => hand.later(late as u32),
            Some(None) => (),
            // Asked from somewhere else: it is done where it can be.
            None => self.with(hand, move |crew, hand| {
                if let Some(late) = crew.open(layout, states) {
                    hand.later(late as u32);
                }
            }),
        }
        *locked(&self.said) = None;
    }

    // The page lays it, as the one change it is to undo.
    fn given(&mut self, parts: &Parts, hand: &Hand) {
        let (layout, states) = read(parts);
        self.with(hand, move |crew, hand| {
            let chain = crew.take_in(&layout, states).write();
            hand.say(&json!({ "kind": "laid", "chain": chain }).to_string());
        });
    }

    fn saving(&mut self, hand: &Hand) {
        let saved = self.shared.crew.with(|crew| {
            put_layout(crew.layout(), hand);
            crew.save()
        });
        let Some(saved) = saved else {
            return;
        };
        let names: Vec<String> = saved.iter().map(|(key, _)| part(*key)).collect();
        for (name, (_, state)) in names.iter().zip(&saved) {
            if hand.keep().get(name).as_deref() != Some(&state[..]) {
                hand.keep().put(name, state);
            }
        }
        let parts = hand.keep().parts();
        let old = parts.iter().map(|(name, _)| name);
        old.filter(|name| name.starts_with(STEP) && !names.iter().any(|n| n == name))
            .for_each(|name| hand.keep().remove(name));
    }

    fn tick(&mut self, hand: &Hand) {
        let there = self.page.is_some_and(|at| at.elapsed() < SHUT);
        // Once at a time: a host whose thread is busy is not piled on.
        if !self.asked.swap(true, Ordering::AcqRel) {
            let (asked, last) = (self.asked.clone(), self.said.clone());
            let shared = self.shared.clone();
            hand.on_main(move |_| {
                shared.windows.with(Windows::tend);
                shared.tend_copies();
            });
            let track = hand.others().my_track();
            self.with(hand, move |crew, hand| {
                asked.store(false, Ordering::Release);
                crew.on_track(&track);
                if let Some(late) = crew.pump() {
                    hand.later(late as u32);
                }
                if let Some(words) = crew.made_of() {
                    hand.host_to(&crew.guests());
                    hand.made_of(&words);
                }
                crew.tend_guests();
                let moved = crew.moved();
                for key in crew.touched() {
                    if let Some(Ok(state)) = crew.with(key, Held::save)
                        && hand.keep().get(&part(key)).as_deref() != Some(&state[..])
                    {
                        hand.keep().put(&part(key), &state);
                    }
                }
                if !there {
                    return;
                }
                let said = told(crew).to_string();
                let mut last = locked(&last);
                if last.as_ref() != Some(&said) {
                    hand.say(&said);
                    *last = Some(said);
                }
                let moved = moved.into_iter().filter_map(|(key, one)| {
                    let What::To(to) = one.what else {
                        return None;
                    };
                    let words = crew.with(key, |held| held.words(one.id, to)).flatten();
                    Some(json!({ "step": key, "id": one.id, "to": to, "words": words }))
                });
                let moved: Vec<Value> = moved.collect();
                if !moved.is_empty() {
                    hand.say(&json!({ "kind": "moved", "all": moved }).to_string());
                }
            });
        }
        if there && self.drawn.is_none_or(|at| at.elapsed() >= DRAWS) {
            self.draw(hand);
        }
    }
}

impl Drop for Keeper {
    // On the host's own thread, as every held plugin has to be let go
    // of there.
    fn drop(&mut self) {
        if let Some((stop, thread)) = self.finds.take() {
            stop.store(true, Ordering::Release);
            let _ = thread.join();
        }
        self.shared.end();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_chain_is_not_offered_to_a_chain_in_either_format() {
        let package = env!("CARGO_PKG_NAME");
        let file = kit::built::library(package, &kit_hold::file_of(package));
        for format in [Format::Clap, Format::Vst3] {
            let library = Library::open_as(&file, format).unwrap();
            let ids: Vec<_> = library.plugins().iter().map(|one| &one.id).collect();
            assert_eq!(ids.len(), 1, "{format:?}");
            assert!(ids.iter().all(|id| is_own(id)), "{format:?}: {ids:?}");
        }
        assert!(!is_own("dev.kit.chain-step"));
    }
}
