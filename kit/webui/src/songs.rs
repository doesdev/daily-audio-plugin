//! What each song used (`docs/decisions/0022`): every instance kept by
//! itself as its project is saved, under the song and the channel it
//! is on, in files any of our plugins can list.
//!
//! The wrapper hands over what the host was given (`Keeper::keep`) and
//! goes on; one thread a library waits a moment for the last word and
//! writes. A disk may be slow, and a host saving a project of a
//! hundred plugins is not to wait for each.

use crate::listed::{self, Shown};
use crate::presets::{file_name, told_of};
use crate::vstpreset::{self, EXTENSION, Preset};
use kit::state::Adopt;
use kit::{Parts, Shared, Spec};
use serde_json::{Map, Value, json};
use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::mpsc::{Receiver, RecvTimeoutError, Sender, channel};
use std::sync::{Arc, Mutex, Weak};
use std::thread::JoinHandle;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

/// The folder all our plugins keep them in, beside the presets.
pub const FOLDER: &str = "Songs";
/// Where what was taken out waits, in that folder.
pub const REMOVED: &str = "Removed";
/// Which choice says whether they are kept (`crate::choices`): for
/// every plugin, or with a point and the plugin's name, for one.
pub const CHOICE: &str = "songs";
const NO_CHANNEL: &str = "No channel named";
// What is said about each, in the file.
const SONG: &str = "DapSong";
const CHANNEL: &str = "DapChannel";
const CALLED: &str = "DapCalled";
const MOVED: &str = "DapMoved";
const PLUGIN: &str = "PlugInName";
const BY: &str = "DapBy";
const MADE_AT: &str = "DapMade";
const WITHIN: &str = "DapWithin";

// How long the last word is waited for: some hosts ask for the state
// at every change, to undo by.
const SETTLE: Duration = Duration::from_millis(1500);
// How far past its own a library looks for a name another has not.
const MOST_LIBRARIES: usize = 32;
// How long what was taken out can be put back.
const KEPT_REMOVED: Duration = Duration::from_secs(30 * 24 * 60 * 60);
// How many settings are put in words, those moved furthest first.
const MOST_WORDS: usize = 8;
// The most a page is told of, the newest: more is a list nobody reads.
const MOST_LISTED: usize = 4000;
// No state of ours is near this. A file that is, is not one of these.
pub(crate) const LARGEST: u64 = 16 * 1024 * 1024;

/// Where they are kept for whoever is running this.
pub fn dir() -> Option<PathBuf> {
    Some(kit::defaults::home()?.join(FOLDER))
}

/// The choice that says whether one plugin's are kept.
pub fn choice_of(plugin: &str) -> String {
    let name: String = plugin
        .to_lowercase()
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() { c } else { '-' })
        .collect();
    format!("{CHOICE}.{name}")
}

/// Whether `plugin`'s are kept, by the choices in `file`: as was said
/// for it, or failing that for all, or failing that they are.
pub fn wanted(file: Option<&Path>, plugin: &str) -> bool {
    let kept = file.map(crate::choices::kept).unwrap_or_default();
    let said = |key: &str| {
        let found = kept.iter().find(|(k, _)| k == key);
        // Any other word is "as for all", which is no word of its own.
        match found?.1.as_str() {
            "on" => Some(true),
            "off" => Some(false),
            _ => None,
        }
    };
    said(&choice_of(plugin))
        .or_else(|| said(CHOICE))
        .unwrap_or(true)
}

/// One instance as its host has just saved it.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Moment {
    pub song: String,
    /// Whether the song is only what the host's window said just then.
    /// On a Save As the window still has the old name while the plugins
    /// are asked, so it is read again as this is written.
    pub by_title: bool,
    pub channel: String,
    /// What a person calls it, or nothing.
    pub called: String,
    /// The state as the host was given it, and its settings.
    pub state: Vec<u8>,
    pub values: Vec<f64>,
    /// When it was made, in microseconds, or nought where that is not
    /// known. A host does not say how the plugins on a channel stand,
    /// but one that opens a project makes them one after another.
    pub made: u64,
    /// Whether it is inside a plugin that holds others, which has all
    /// of it as well.
    pub within: bool,
}

/// What a preset of it is, in its own words: what it carries beside
/// its settings, and then what was moved from where it starts.
pub fn in_words(spec: &Spec, values: &[f64], parts: &Parts) -> String {
    let said = [spec.carried_words(parts), moved(spec, values)];
    let said = said.into_iter().filter(|words| !words.is_empty());
    said.collect::<Vec<_>>().join(". ")
}

fn moved(spec: &Spec, values: &[f64]) -> String {
    let mut moved: Vec<(usize, f64)> = spec
        .params
        .iter()
        .take(spec.own)
        .zip(values)
        .enumerate()
        .filter(|(_, (p, _))| !p.read_only())
        .map(|(i, (p, v))| (i, (v - p.default_norm()).abs()))
        .filter(|(_, by)| *by > 1e-6)
        .collect();
    moved.sort_by(|a, b| b.1.total_cmp(&a.1));
    moved.truncate(MOST_WORDS);
    // Told in the order the plugin has them.
    moved.sort_by_key(|(i, _)| *i);
    let words: Vec<String> = moved
        .iter()
        .map(|(i, _)| {
            format!(
                "{} {}",
                spec.params[*i].title,
                spec.params[*i].display(values[*i])
            )
        })
        .collect();
    words.join(", ")
}

// A name as a folder or file may have it, without the extension.
fn plain(name: &str) -> Option<String> {
    let mut name = file_name(name)?;
    name.truncate(name.len() - ".json".len());
    // A path has only so much room, and there are three of these.
    let name: String = name.chars().take(60).collect();
    let name = name.trim_end_matches(['.', ' ']).to_string();
    // Names the system keeps for itself.
    let stem = name.split('.').next().unwrap_or("").to_uppercase();
    let numbered = |of: &str| {
        stem.strip_prefix(of)
            .is_some_and(|n| n.len() == 1 && n.chars().all(|c| c.is_ascii_digit()))
    };
    let taken = ["CON", "PRN", "AUX", "NUL"].contains(&stem.as_str())
        || numbered("COM")
        || numbered("LPT")
        || name.eq_ignore_ascii_case(REMOVED);
    (!name.is_empty()).then(|| if taken { format!("{name}_") } else { name })
}

// Written beside and moved over, so nobody reads half of one.
pub(crate) fn write(path: &Path, bytes: &[u8]) -> std::io::Result<()> {
    if let Some(dir) = path.parent() {
        fs::create_dir_all(dir)?;
    }
    let beside = path.with_extension("new");
    fs::write(&beside, bytes)?;
    fs::rename(&beside, path)
}

// Takes away a folder left empty, and the song's with it, never the
// root.
pub(crate) fn sweep(root: &Path, from: Option<&Path>) {
    let mut at = from;
    while let Some(dir) = at.filter(|dir| dir.starts_with(root) && *dir != root) {
        // Refuses one that holds anything.
        if fs::remove_dir(dir).is_err() {
            return;
        }
        at = dir.parent();
    }
}

enum Word {
    Keep(u64, Box<Moment>),
    Gone(u64),
}

// Where an instance's file is, while the instance is here.
struct Claim {
    song: String,
    path: PathBuf,
}

/// Where a worker keeps things, and for which plugin.
#[derive(Clone)]
pub struct Place {
    /// The songs.
    pub root: PathBuf,
    /// What a person chose, if there is a file of it.
    pub choices: Option<PathBuf>,
    /// The host's folder of this plugin's presets, and the person's
    /// own, for copies of them there.
    pub listed: Option<PathBuf>,
    pub own: Option<PathBuf>,
    /// The song the host's window says is open.
    pub title: fn() -> Option<String>,
    /// Which program this is, and which library in it.
    pub who: (u32, usize),
    pub spec: Spec,
    pub adopt: Adopt,
}

impl Place {
    /// For whoever is running this.
    pub fn installed(spec: Spec, adopt: Adopt) -> Option<Self> {
        Some(Self {
            root: dir()?,
            choices: crate::choices::file(),
            listed: listed::dir(&spec),
            own: crate::presets::dir(&spec),
            title: crate::song::open,
            who: (std::process::id(), &raw const SHARED as usize),
            spec,
            adopt,
        })
    }

    /// Has the host's list hold what `shown` says.
    pub fn list_as(&self, shown: Shown) {
        if let Some(dir) = &self.listed {
            let (own, root) = (self.own.as_deref(), Some(self.root.as_path()));
            listed::sync(dir, own, root, shown, &self.spec, self.adopt);
        }
    }
}

pub(crate) struct Desk {
    at: Place,
    claims: HashMap<u64, Claim>,
}

impl Desk {
    pub(crate) fn keep(&mut self, id: u64, moment: &Moment) {
        let spec = self.at.spec;
        let name = spec.info.name;
        if !wanted(self.at.choices.as_deref(), name) {
            return;
        }
        let Some(song) = plain(&moment.song) else {
            return;
        };
        let channel = plain(&moment.channel).unwrap_or_else(|| NO_CHANNEL.into());
        let called = plain(&moment.called)
            .or_else(|| plain(name))
            .unwrap_or_default();
        let dir = self.at.root.join(&song).join(&channel);
        let had = self.claims.remove(&id);
        let path = self.free(&dir, &called, had.as_ref());
        let parts = kit::state::kept(&moment.state);
        let bytes = vstpreset::encode(&Preset {
            class: vstpreset::class(spec.info),
            state: moment.state.clone(),
            about: [
                ("MediaType", "VstPreset"),
                (MADE_AT, &moment.made.to_string()),
                (PLUGIN, name),
                ("PlugInVendor", spec.info.vendor),
                (SONG, &moment.song),
                (CHANNEL, &moment.channel),
                (CALLED, &moment.called),
                (BY, &format!("{} {}", self.at.who.0, self.at.who.1)),
                (MOVED, &in_words(&spec, &moment.values, &parts)),
            ]
            .into_iter()
            .chain(moment.within.then_some((WITHIN, "1")))
            .map(|(id, value)| (id.to_string(), value.to_string()))
            .collect(),
        });
        // Written at every save though nothing moved: when it was last
        // written is how one taken out of the song is told.
        let written = write(&path, &bytes).is_ok();
        // Moved within the song it takes its file along. Saved as
        // another song, the first keeps what it had.
        if let Some(had) = had.filter(|had| written && had.song == song && had.path != path) {
            let _ = fs::remove_file(&had.path);
            sweep(&self.at.root, had.path.parent());
        }
        if written {
            self.claims.insert(id, Claim { song, path });
        }
    }

    // The host's list follows what was kept, once for all that were.
    fn follow(&self) {
        let shown = Shown::kept(self.at.choices.as_deref());
        if shown == Shown::Songs {
            self.at.list_as(shown);
        }
    }

    // Whether another library in this same program wrote the file at
    // `path`: the same plugin in both formats, or one inside a plugin
    // that holds others. They cannot see each other's claims, and each
    // is an instance of its own. From another run it is anyone's.
    fn anothers(&self, path: &Path) -> bool {
        let (program, library) = self.at.who;
        let preset = fs::read(path).ok().and_then(|b| vstpreset::decode(&b));
        let by = preset.as_ref().and_then(|preset| preset.about(BY));
        by.and_then(|by| by.split_once(' '))
            .is_some_and(|(p, l)| p == program.to_string() && l != library.to_string())
    }

    // The first name no other instance here has: its own again, if it
    // is still where it was.
    fn free(&self, dir: &Path, called: &str, had: Option<&Claim>) -> PathBuf {
        let lower = |path: &Path| path.to_string_lossy().to_lowercase();
        let taken: Vec<String> = self.claims.values().map(|c| lower(&c.path)).collect();
        let names = (1..).map(|n| match n {
            1 => dir.join(format!("{called}.{EXTENSION}")),
            n => dir.join(format!("{called} {n}.{EXTENSION}")),
        });
        let mut names = names.take(self.claims.len() + 1 + MOST_LIBRARIES);
        if let Some(had) = had.filter(|had| names.clone().any(|p| lower(&p) == lower(&had.path))) {
            return had.path.clone();
        }
        names
            .find(|path| !taken.contains(&lower(path)) && !self.anothers(path))
            .unwrap_or_else(|| dir.join(format!("{called}.{EXTENSION}")))
    }

    fn work(mut self, words: Receiver<Word>) {
        // The last word of each, and when it is written.
        let mut waiting: HashMap<u64, (Instant, Box<Moment>)> = HashMap::new();
        loop {
            let next = waiting.values().map(|(due, _)| *due).min();
            let word = match next {
                None => words.recv().map_err(|_| RecvTimeoutError::Disconnected),
                Some(due) => words.recv_timeout(due.saturating_duration_since(Instant::now())),
            };
            match word {
                Ok(Word::Keep(id, moment)) => {
                    // Due from the first word and not the last, or a
                    // host that asks without end would never be written.
                    let due = waiting.get(&id).map(|(due, _)| *due);
                    let due = due.unwrap_or_else(|| Instant::now() + SETTLE);
                    waiting.insert(id, (due, moment));
                }
                Ok(Word::Gone(id)) => {
                    if let Some((_, moment)) = waiting.remove(&id) {
                        self.keep(id, &moment);
                        self.follow();
                    }
                    self.claims.remove(&id);
                }
                Err(RecvTimeoutError::Timeout) => {}
                Err(RecvTimeoutError::Disconnected) => {
                    for (id, (_, moment)) in &waiting {
                        self.keep(*id, moment);
                    }
                    if !waiting.is_empty() {
                        self.follow();
                    }
                    return;
                }
            }
            let now = Instant::now();
            let mut due: Vec<u64> = waiting
                .iter()
                .filter(|(_, (due, _))| *due <= now)
                .map(|(id, _)| *id)
                .collect();
            // In the order they were made, so that two on a channel
            // are numbered as they stand.
            due.sort_unstable();
            for id in &due {
                if let Some((_, mut moment)) = waiting.remove(id) {
                    if moment.by_title {
                        let now = (self.at.title)();
                        moment.song = now.unwrap_or(moment.song);
                    }
                    self.keep(*id, &moment);
                }
            }
            if !due.is_empty() {
                self.follow();
            }
        }
    }
}

/// The thread every instance of one plugin shares.
pub struct Worker {
    say: Mutex<Option<Sender<Word>>>,
    thread: Mutex<Option<JoinHandle<()>>>,
}

impl Worker {
    /// One that keeps at `at`.
    pub fn start(at: Place) -> Arc<Self> {
        let (say, words) = channel();
        let desk = Desk {
            at,
            claims: HashMap::new(),
        };
        let thread = std::thread::Builder::new()
            .name("kit songs".into())
            .spawn(move || desk.work(words))
            .ok();
        Arc::new(Self {
            say: Mutex::new(Some(say)),
            thread: Mutex::new(thread),
        })
    }

    fn say(&self, word: Word) {
        if let Ok(say) = self.say.lock()
            && let Some(say) = say.as_ref()
        {
            let _ = say.send(word);
        }
    }
}

impl Drop for Worker {
    // It runs this library's code, so it is waited for before the host
    // may unload it, and writes what it still has on the way out.
    fn drop(&mut self) {
        if let Ok(mut say) = self.say.lock() {
            say.take();
        }
        if let Some(thread) = self.thread.lock().ok().and_then(|mut t| t.take()) {
            let _ = thread.join();
        }
    }
}

static MADE: AtomicU64 = AtomicU64::new(1);
static LAST: AtomicU64 = AtomicU64::new(0);

// The time in microseconds, and always later than the last: a clock
// may stand still for two made at once, or be put back.
fn stamp() -> u64 {
    let now = SystemTime::now().duration_since(UNIX_EPOCH);
    let now = now.map_or(1, |d| d.as_micros() as u64);
    let next = |last: u64| now.max(last + 1);
    next(LAST.update(Ordering::Relaxed, Ordering::Relaxed, next))
}

static SHARED: Mutex<Weak<Worker>> = Mutex::new(Weak::new());

/// One instance's way to have itself kept.
pub struct Keeper {
    id: u64,
    made: u64,
    within: AtomicBool,
    // Started by the first thing there is to keep: most instances a
    // host makes, to scan or to try, have nothing.
    worker: Mutex<Option<Arc<Worker>>>,
    // The song its host said it was in, when it was opened or since.
    told: Mutex<Option<String>>,
    spec: Spec,
    adopt: Adopt,
}

impl Keeper {
    /// For the plugin `spec`, in the folder of whoever is running this.
    pub fn new(spec: Spec, adopt: Adopt) -> Self {
        Self {
            id: MADE.fetch_add(1, Ordering::Relaxed),
            made: stamp(),
            within: AtomicBool::new(false),
            worker: Mutex::new(None),
            told: Mutex::new(None),
            spec,
            adopt,
        }
    }

    /// The same with a worker of its own choosing, for tests.
    pub fn with(spec: Spec, worker: Arc<Worker>) -> Self {
        let keeper = Self::new(spec, |_| None);
        if let Ok(mut slot) = keeper.worker.lock() {
            *slot = Some(worker);
        }
        keeper
    }

    fn shared(&self) -> Option<Arc<Worker>> {
        let mut shared = SHARED.lock().ok()?;
        if let Some(worker) = shared.upgrade() {
            return Some(worker);
        }
        let worker = Worker::start(Place::installed(self.spec, self.adopt)?);
        *shared = Arc::downgrade(&worker);
        Some(worker)
    }

    /// Its host goes by `host`: one of ours is a plugin that holds it.
    pub fn is_held_by(&self, host: &str) {
        self.within.store(host == kit::VENDOR, Ordering::Relaxed);
    }

    /// The host says which song this is in.
    pub fn told(&self, song: String) {
        if let Ok(mut told) = self.told.lock() {
            *told = Some(song);
        }
    }

    /// The song the host said, if it has.
    pub fn song(&self) -> Option<String> {
        self.told.lock().ok()?.clone()
    }

    /// A host has saved the project this is in, and was given `state`:
    /// under `song` where it said so just now, or as its window says,
    /// or as it said before. A copy that stands in for another is not
    /// in the song, and is not kept.
    pub fn saved(&self, shared: &Shared, song: Option<String>, state: &[u8]) {
        let scope = shared.scope();
        if scope.links.is_quiet() {
            return;
        }
        let title = match song {
            None => crate::song::open(),
            Some(_) => None,
        };
        let by_title = title.is_some();
        let song = song.or(title).or_else(|| self.song());
        self.keep(Moment {
            song: song.unwrap_or_default(),
            by_title,
            channel: scope.links.track(),
            called: scope.sends.called().1,
            state: state.to_vec(),
            values: shared.values(),
            made: self.made,
            within: self.within.load(Ordering::Relaxed),
        });
    }

    /// Has `moment` kept, soon. Without a song's name there is nowhere
    /// to keep it and nothing is done. Not for the audio thread.
    pub fn keep(&self, moment: Moment) {
        if moment.song.trim().is_empty() {
            return;
        }
        let Ok(mut worker) = self.worker.lock() else {
            return;
        };
        if worker.is_none() {
            *worker = self.shared();
        }
        if let Some(worker) = worker.as_ref() {
            worker.say(Word::Keep(self.id, Box::new(moment)));
        }
    }
}

impl Drop for Keeper {
    fn drop(&mut self) {
        if let Some(worker) = self.worker.lock().ok().and_then(|mut w| w.take()) {
            worker.say(Word::Gone(self.id));
        }
    }
}

// ---- for a page: what there is, taking some out, putting it back

/// The settings of a state of `spec`'s own, by key.
pub(crate) fn values_of(spec: &Spec, values: &[f64]) -> Map<String, Value> {
    let rows = spec.params.iter().zip(values);
    rows.map(|(p, v)| (p.key.to_string(), json!(v))).collect()
}

/// What the file at `id` carries for a plugin of its own kind.
pub fn parts_at(root: &Path, id: &str, spec: &Spec, adopt: Adopt) -> Option<Parts> {
    let path = path_of(root, id)?;
    let small = fs::metadata(&path).is_ok_and(|m| m.len() <= LARGEST);
    let preset = vstpreset::decode(&small.then(|| fs::read(path).ok()).flatten()?)?;
    let mine = preset.class == vstpreset::class(spec.info);
    let loaded = mine.then(|| kit::state::load(spec, adopt, &preset.state));
    spec.carried(&loaded.flatten()?.parts)
}

fn seconds(time: SystemTime) -> u64 {
    time.duration_since(UNIX_EPOCH).map_or(0, |d| d.as_secs())
}

// Every preset file three folders down: song, channel, plugin.
fn files(root: &Path) -> Vec<(PathBuf, u64)> {
    let inside = |dir: &Path| -> Vec<PathBuf> {
        let all = fs::read_dir(dir).into_iter().flatten().flatten();
        all.map(|entry| entry.path()).collect()
    };
    let songs = inside(root).into_iter();
    let songs = songs.filter(|p| p.file_name().is_some_and(|n| n != REMOVED));
    let mut found: Vec<(PathBuf, u64)> = songs
        .flat_map(|song| inside(&song))
        .flat_map(|channel| inside(&channel))
        .filter(|path| path.extension().is_some_and(|e| e == EXTENSION))
        .filter_map(|path| {
            let meta = fs::metadata(&path).ok()?;
            let at = meta.modified().map(seconds).unwrap_or(0);
            (meta.is_file() && meta.len() <= LARGEST).then_some((path, at))
        })
        .collect();
    found.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
    found
}

// A file's place in the folder, as a page is given it to ask by.
fn id_of(root: &Path, path: &Path) -> Option<String> {
    let parts = path.strip_prefix(root).ok()?.components();
    let parts: Option<Vec<&str>> = parts.map(|part| part.as_os_str().to_str()).collect();
    Some(parts?.join("/"))
}

// The file a page asks for by its place, if it is one of these: three
// plain names, and nothing that climbs out.
fn path_of(root: &Path, id: &str) -> Option<PathBuf> {
    let parts: Vec<&str> = id.split('/').collect();
    let [song, channel, file] = parts[..] else {
        return None;
    };
    let fine = |name: &str| {
        !name.is_empty() && !name.starts_with('.') && !name.contains(['\\', ':', '/', '\0'])
    };
    let named = Path::new(file).extension().is_some_and(|e| e == EXTENSION);
    (parts.iter().all(|p| fine(p)) && named && song != REMOVED)
        .then(|| root.join(song).join(channel).join(file))
}

/// One kept file, and where it is.
#[derive(Debug, Clone)]
pub struct Kept {
    pub id: String,
    pub song: String,
    pub channel: String,
    /// The plugin's name, or what a person calls it, with its number.
    pub name: String,
    /// When it was last saved, in seconds.
    pub at: u64,
    pub preset: Preset,
}

/// All that is kept in `root`, or `only` one plugin's, the newest
/// first. The song and channel are as their folders have them, so two
/// spelt alike to the file system are one.
pub fn kept(root: &Path, only: Option<&Spec>) -> Vec<Kept> {
    let class = only.map(|spec| vstpreset::class(spec.info));
    let read = |(path, at): (PathBuf, u64)| {
        let preset = vstpreset::decode(&fs::read(&path).ok()?)?;
        if class.as_ref().is_some_and(|class| *class != preset.class) {
            return None;
        }
        let id = id_of(root, &path)?;
        let mut places = id.split('/');
        let (song, channel) = (places.next()?.to_string(), places.next()?.to_string());
        let name = path.file_stem()?.to_str()?.to_string();
        Some(Kept {
            id,
            song,
            channel,
            name,
            at,
            preset,
        })
    };
    let all = files(root).into_iter().take(MOST_LISTED);
    all.filter_map(read).collect()
}

/// How the plugins of a channel are put in order.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Order {
    /// As they were made: put in, or opened with their project.
    Made,
    /// By name: for at least one, nobody wrote it down.
    Unknown,
}

/// What was on one channel of a song when that was last saved.
#[derive(Debug, Clone)]
pub struct Channel {
    pub song: String,
    pub channel: String,
    /// When that was, in seconds.
    pub at: u64,
    pub order: Order,
    pub all: Vec<Kept>,
    /// How many more there are of the channel that were not in it by
    /// then.
    pub left: usize,
}

// Saved further apart than this it was not one save, in seconds.
const ONE_SAVE: u64 = 10 * 60;

impl Kept {
    fn made(&self) -> Option<u64> {
        let made = self.preset.about(MADE_AT)?.parse().ok();
        made.filter(|made| *made > 0)
    }

    /// The plugin's own name, whatever a person calls it.
    pub fn plugin(&self) -> &str {
        self.preset.about(PLUGIN).unwrap_or(&self.name)
    }
}

/// Every channel there is something kept of in `root`, the song saved
/// last first, and in a song by name. What is inside a plugin that
/// holds others is that plugin's to tell of.
pub fn channels(root: &Path) -> Vec<Channel> {
    let mut all: Vec<Channel> = Vec::new();
    let kept = kept(root, None).into_iter();
    // The newest first, so a channel's first is of its last save.
    for one in kept.filter(|one| one.preset.about(WITHIN).is_none()) {
        let same = |c: &&mut Channel| c.song == one.song && c.channel == one.channel;
        match all.iter_mut().find(same) {
            Some(channel) if channel.at - one.at > ONE_SAVE => channel.left += 1,
            Some(channel) => channel.all.push(one),
            None => all.push(Channel {
                song: one.song.clone(),
                channel: one.channel.clone(),
                at: one.at,
                order: Order::Made,
                all: vec![one],
                left: 0,
            }),
        }
    }
    for channel in &mut all {
        if channel.all.iter().any(|one| one.made().is_none()) {
            channel.order = Order::Unknown;
        }
        let named = channel.order == Order::Unknown;
        channel
            .all
            .sort_by_cached_key(|one| (one.made().filter(|_| !named), one.name.to_lowercase()));
    }
    let mut songs: Vec<String> = Vec::new();
    for channel in &all {
        if !songs.contains(&channel.song) {
            songs.push(channel.song.clone());
        }
    }
    all.sort_by_cached_key(|one| {
        let song = songs.iter().position(|song| *song == one.song);
        (song, one.channel.to_lowercase())
    });
    all
}

/// All there is in `root`, as a page is told of it: the plugin's own
/// with their settings, every other's in words.
pub fn list(root: &Path, spec: &Spec, adopt: Adopt) -> Vec<Value> {
    let class = vstpreset::class(spec.info);
    kept(root, None)
        .into_iter()
        .map(|kept| {
            let said = |name: &str| kept.preset.about(name).unwrap_or_default();
            let mine = kept.preset.class == class;
            let loaded = mine.then(|| kit::state::load(spec, adopt, &kept.preset.state));
            let loaded = loaded.flatten();
            // Of its own it is said anew: an earlier release may have
            // had less to say.
            let moved = match &loaded {
                Some(loaded) => in_words(spec, &loaded.values, &loaded.parts),
                None => said(MOVED).to_string(),
            };
            let mut row = json!({
                "id": kept.id,
                "song": kept.song,
                "channel": kept.channel,
                "name": kept.name,
                "plugin": said(PLUGIN),
                "moved": moved,
                "at": kept.at,
                "values": loaded.as_ref().map(|loaded| values_of(spec, &loaded.values)),
            });
            match &loaded {
                Some(loaded) => told_of(&mut row, Some(spec), &loaded.parts),
                None => told_of(&mut row, None, &kit::state::kept(&kept.preset.state)),
            }
            row
        })
        .collect()
}

/// Takes the files at `ids` out, to where they can be put back from.
/// Those taken out together are together there, under `stamp`.
pub fn remove(root: &Path, ids: &[&str], stamp: u64) {
    let to = root.join(REMOVED).join(stamp.to_string());
    for id in ids {
        let Some(path) = path_of(root, id) else {
            continue;
        };
        let to = to.join(id);
        let made = to
            .parent()
            .is_some_and(|dir| fs::create_dir_all(dir).is_ok());
        if made && fs::rename(&path, &to).is_ok() {
            sweep(root, path.parent());
        }
    }
}

// Those taken out, by when, the latest last.
fn removed(root: &Path) -> Vec<(u64, PathBuf)> {
    let all = fs::read_dir(root.join(REMOVED)).into_iter().flatten();
    let mut all: Vec<_> = all
        .flatten()
        .filter_map(|e| Some((e.file_name().to_str()?.parse().ok()?, e.path())))
        .collect();
    all.sort();
    all
}

/// Puts back what was taken out last, but for what has been kept anew
/// in its place since.
pub fn restore(root: &Path) {
    let Some((_, from)) = removed(root).pop() else {
        return;
    };
    for (path, _) in files(&from) {
        let Some(to) = id_of(&from, &path).and_then(|id| path_of(root, &id)) else {
            continue;
        };
        let made = to
            .parent()
            .is_some_and(|dir| fs::create_dir_all(dir).is_ok());
        if made && !to.exists() && fs::rename(&path, &to).is_ok() {
            sweep(&from, path.parent());
        }
    }
    let _ = fs::remove_dir(&from);
    let _ = fs::remove_dir(root.join(REMOVED));
}

/// Lets go for good of what was taken out longer ago than it is kept.
pub fn forget(root: &Path, now: u64) {
    for (at, dir) in removed(root) {
        if at + KEPT_REMOVED.as_secs() < now {
            let _ = fs::remove_dir_all(dir);
        }
    }
}

/// Does what a message from the page asks and answers with all there
/// now is; `None` if `text` is not about songs.
pub fn handle(root: &Path, spec: &Spec, adopt: Adopt, text: &str) -> Option<String> {
    let msg: Value = serde_json::from_str(text).ok()?;
    let now = seconds(SystemTime::now());
    match msg.get("type")?.as_str()? {
        "songs" => forget(root, now),
        "songs-remove" => {
            let ids = msg.get("ids").and_then(Value::as_array);
            let ids: Vec<&str> = ids?.iter().filter_map(Value::as_str).collect();
            // Two lots in one second are two lots still.
            let last = removed(root).last().map_or(0, |(at, _)| at + 1);
            remove(root, &ids, now.max(last));
        }
        "songs-restore" => restore(root),
        _ => return None,
    }
    let told = json!({
        "type": "songs",
        "dir": root.to_string_lossy(),
        "list": list(root, spec, adopt),
        "back": !removed(root).is_empty(),
    });
    Some(told.to_string())
}

// ---- an editor's way to all of that

enum Ask {
    // The page is there to be told.
    Opened,
    // It said something about songs.
    Said(String),
    // What the host's list shows was chosen, or what a person's own
    // presets are has changed.
    Listed(Option<Shown>),
}

/// One editor's line to the songs and to the host's list. The work is
/// on a thread of its own: there may be thousands of files, and the
/// host's own thread draws every window it has.
pub struct Shelf {
    ask: Option<Sender<Ask>>,
    told: Receiver<String>,
    thread: Option<JoinHandle<()>>,
}

fn serve(at: &Place, asked: &Receiver<Ask>, tell: &Sender<String>) {
    let mut shown = Shown::kept(at.choices.as_deref());
    for ask in asked {
        let answer = match ask {
            Ask::Opened => {
                // What another editor or machine changed meanwhile.
                shown = Shown::kept(at.choices.as_deref());
                if shown != Shown::Nothing {
                    at.list_as(shown);
                }
                let dir = at.listed.as_deref();
                dir.map(|dir| listed::message(dir, &at.spec, at.adopt))
            }
            Ask::Said(text) => {
                let changes = text.contains("\"songs-");
                let answer = handle(&at.root, &at.spec, at.adopt, &text);
                if changes && shown == Shown::Songs {
                    at.list_as(shown);
                }
                answer
            }
            Ask::Listed(chosen) => {
                // Chosen to be nothing, what was there goes.
                let off = chosen == Some(Shown::Nothing);
                shown = chosen.unwrap_or(shown);
                if off || shown != Shown::Nothing {
                    at.list_as(shown);
                }
                None
            }
        };
        if answer.is_some_and(|answer| tell.send(answer).is_err()) {
            return;
        }
    }
}

impl Shelf {
    /// For whoever is running this. Reads nothing until it is asked.
    pub fn installed(spec: Spec, adopt: Adopt) -> Self {
        Self::start(Place::installed(spec, adopt))
    }

    /// The same at `at`, or nowhere.
    pub fn start(at: Option<Place>) -> Self {
        let (ask, asked) = channel();
        let (tell, told) = channel();
        let thread = at.and_then(|at| {
            std::thread::Builder::new()
                .name("kit shelf".into())
                .spawn(move || serve(&at, &asked, &tell))
                .ok()
        });
        Self {
            ask: Some(ask),
            told,
            thread,
        }
    }

    fn ask(&self, ask: Ask) {
        if let Some(way) = &self.ask {
            let _ = way.send(ask);
        }
    }

    /// The page is open and can be told things.
    pub fn opened(&self) {
        self.ask(Ask::Opened);
    }

    /// Hears a message from the page: whether it was about songs, and
    /// so dealt with. A choice of what the host lists is acted on and
    /// left for whoever keeps choices.
    pub fn hear(&self, text: &str) -> bool {
        let Ok(msg) = serde_json::from_str::<Value>(text) else {
            return false;
        };
        let said = |name: &str| msg.get(name).and_then(Value::as_str);
        match said("type") {
            Some("songs" | "songs-remove" | "songs-restore") => {
                self.ask(Ask::Said(text.into()));
                true
            }
            Some("choice") if said("key") == Some(listed::CHOICE) => {
                let shown = Shown::of(said("value").unwrap_or_default());
                self.ask(Ask::Listed(Some(shown)));
                false
            }
            _ => false,
        }
    }

    /// A person's own presets are not what they were.
    pub fn changed(&self) {
        self.ask(Ask::Listed(None));
    }

    /// What to tell the page now.
    pub fn tell(&self) -> Vec<String> {
        self.told.try_iter().collect()
    }
}

impl Drop for Shelf {
    // As the choices' thread: it runs this library's code, and is
    // waited for before the host may unload it.
    fn drop(&mut self) {
        self.ask.take();
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
    }
}

#[cfg(test)]
pub(crate) mod tests;
