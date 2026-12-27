//! What a person has chosen for every editor of ours, such as the
//! theme and how much a page shows, kept in one small file on this
//! machine so that it holds in every host and an editor open
//! somewhere else follows within a moment. A plain file and not the
//! store (`docs/decisions/0015`): these are a few words a person can
//! read and mend by hand, and a choice lost is picked again in one
//! click. Nothing here is asked for when a plugin is made or scanned,
//! only while an editor is open.
//!
//! The page keeps these itself, as it always has, in storage one
//! host's editors share. It says each choice as it is made
//! (`{"type":"choice","key":…,"value":…}`) and is told what the file
//! holds (`{"type":"choices","values":{…}}`) when it opens and
//! whenever some other editor, in this host or another, changes one.
//! With nowhere to keep a file nothing is told and the page goes on
//! as it did.
//!
//! All of the file's work is done on a thread of this editor's own:
//! a disk may be slow, and the host's own thread, which draws every
//! window it has, must not wait on one.

use crate::themes;
use serde_json::{Map, Value, json};
use std::cell::RefCell;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::mpsc::{Receiver, RecvTimeoutError, Sender, channel};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

/// The file's name, in this machine's own folder of ours.
pub const FILE: &str = "choices.json";
// How often the file is read to see whether another editor changed
// anything: a choice made elsewhere is followed within this.
const LOOK: Duration = Duration::from_millis(250);
// The themes folder is asked whether it changed every so many looks.
const THEMES_EVERY: u32 = 8;
// A page of ours says a handful of choices, each a word or two. What
// is kept is held to that, so nothing a page sends can make the file
// grow without end, and a file that is not ours to read is not read.
pub(crate) const LONGEST_KEY: usize = 32;
const LONGEST_VALUE: usize = 64;
// Room for a choice of its own for every plugin there is.
const MOST: usize = 256;
const LARGEST: u64 = 64 * 1024;

/// The file under this machine's own application data at `local`:
/// never a roaming one, since what suits one screen need not suit
/// another.
pub fn file_in(local: &Path) -> PathBuf {
    local.join(kit::HOME).join(FILE)
}

/// That file for whoever is running this, if there is anywhere for it.
pub fn file() -> Option<PathBuf> {
    let home = || std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".local/share"));
    let base = std::env::var_os("LOCALAPPDATA")
        .or_else(|| std::env::var_os("XDG_DATA_HOME"))
        .map(PathBuf::from)
        .or_else(home)?;
    Some(file_in(&base))
}

/// One choice as the page said it.
#[derive(Debug, Clone, PartialEq)]
pub struct Choice {
    pub key: String,
    pub value: String,
}

pub(crate) fn plain(key: &str) -> bool {
    let small = |c: char| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-' || c == '.';
    (1..=LONGEST_KEY).contains(&key.len())
        && key.starts_with(|c: char| c.is_ascii_lowercase())
        && key.chars().all(small)
}

fn short(value: &str) -> bool {
    (1..=LONGEST_VALUE).contains(&value.len()) && !value.chars().any(char::is_control)
}

/// The choice a message from the page makes, or `None` if `text` is
/// not one or is not a thing to keep.
pub fn parse(text: &str) -> Option<Choice> {
    let msg: Value = serde_json::from_str(text).ok()?;
    if msg.get("type")?.as_str()? != "choice" {
        return None;
    }
    let (key, value) = (msg.get("key")?.as_str()?, msg.get("value")?.as_str()?);
    (plain(key) && short(value)).then(|| Choice {
        key: key.into(),
        value: value.into(),
    })
}

/// What the page is told the file holds.
pub fn message(kept: &[(String, String)]) -> String {
    let values: Map<String, Value> = kept
        .iter()
        .map(|(key, value)| (key.clone(), json!(value)))
        .collect();
    json!({ "type": "choices", "values": values }).to_string()
}

// Every choice the file holds, by key. A file that is missing, too
// large or not what this writes holds nothing; an entry that is not
// text, or not a thing this would have kept, is left out.
pub(crate) fn kept(file: &Path) -> Vec<(String, String)> {
    let small = std::fs::metadata(file).is_ok_and(|m| m.len() <= LARGEST);
    let text = small.then(|| std::fs::read_to_string(file).ok()).flatten();
    let Some(Ok(Value::Object(all))) = text.map(|t| serde_json::from_str(&t)) else {
        return Vec::new();
    };
    let mut kept: Vec<_> = all
        .into_iter()
        .filter(|(key, _)| plain(key))
        .filter_map(|(key, value)| {
            let value = value.as_str()?;
            short(value).then(|| (key, value.to_string()))
        })
        .take(MOST)
        .collect();
    // In one order always, so two readings can be told apart.
    kept.sort();
    kept
}

// Told apart from every other writer's, in this process and outside.
static WRITES: AtomicU32 = AtomicU32::new(0);

// An empty file beside the choices, held while they are read, changed
// and written, so that two editors at once both have their say. It is
// let go of when it is dropped, or when whoever held it dies.
const HELD: &str = "choices.lock";
// How long to wait for another to be done, which takes it a moment.
// After that the choice is made without: one editor that hangs must
// not keep every other from keeping anything.
const WAIT: Duration = Duration::from_millis(500);

fn hold(dir: &Path) -> Option<std::fs::File> {
    let lock = std::fs::File::create(dir.join(HELD)).ok()?;
    let until = Instant::now() + WAIT;
    while lock.try_lock().is_err() {
        if Instant::now() > until {
            return None;
        }
        std::thread::sleep(Duration::from_millis(2));
    }
    Some(lock)
}

// The file is never written where it lies: the whole of it is written
// beside and then given its name, so a reader finds the old file or
// the new one and never half of either.
fn keep(file: &Path, choice: &Choice) {
    let Some(dir) = file.parent() else { return };
    if std::fs::create_dir_all(dir).is_err() {
        return;
    }
    let _held = hold(dir);
    let mut all = kept(file);
    match all.iter().position(|(key, _)| *key == choice.key) {
        Some(at) => all[at].1 = choice.value.clone(),
        // A key already there is always taken; a new one only while
        // there is room.
        None if all.len() < MOST => all.push((choice.key.clone(), choice.value.clone())),
        None => return,
    }
    let n = WRITES.fetch_add(1, Ordering::Relaxed);
    let beside = dir.join(format!("{FILE}.{}.{n}.tmp", std::process::id()));
    let values: Map<String, Value> = all.into_iter().map(|(k, v)| (k, json!(v))).collect();
    let text = serde_json::to_string_pretty(&values).unwrap_or_default() + "\n";
    if std::fs::write(&beside, text).is_ok() {
        // Someone reading it this instant can refuse the rename on
        // Windows: a few tries, each a moment apart, then let it go.
        let named = (0..5).any(|again| {
            if again > 0 {
                std::thread::sleep(Duration::from_millis(10));
            }
            std::fs::rename(&beside, file).is_ok()
        });
        if named {
            return;
        }
    }
    let _ = std::fs::remove_file(&beside);
}

// The thread's whole life: say what the file holds, then keep what
// the page chooses and say again whenever the file is not what the
// page knows. It ends when the editor does, or at once where there is
// nowhere for a file.
fn work(
    file: Option<PathBuf>,
    own: &'static [&'static str],
    said: Receiver<Choice>,
    tell: Sender<(Kind, String)>,
) {
    let standing = themes::standing(own);
    let Some(file) = file else {
        // Nowhere to keep anything: the themes the product ships are
        // still its own to show, and that is all there is to say.
        if !own.is_empty() {
            let (taken, refused) = themes::scan(Path::new(""), own);
            let all = themes::message(None, &taken, &refused, standing.as_deref());
            let _ = tell.send((Kind::Themes, all));
        }
        return;
    };
    // A person's own themes, in a folder beside the file: said before
    // the choices, so a theme chosen by name is there to be put on.
    let folder = file.with_file_name(themes::FOLDER);
    let read = |folder: &Path| {
        let (taken, refused) = themes::scan(folder, own);
        themes::message(Some(folder), &taken, &refused, standing.as_deref())
    };
    let (mut stamp, mut looks) = (themes::stamp(&folder), 0u32);
    if tell.send((Kind::Themes, read(&folder))).is_err() {
        return;
    }
    // What the page knows: what it was last told, and what it has
    // chosen since.
    let mut known = kept(&file);
    if tell.send((Kind::Choices, message(&known))).is_err() {
        return;
    }
    loop {
        match said.recv_timeout(LOOK) {
            Ok(choice) => {
                keep(&file, &choice);
                // The page knows its own choice, so it is never said
                // back; if it could not be kept the page hears what
                // the file holds instead, below.
                match known.iter_mut().find(|(key, _)| *key == choice.key) {
                    Some(entry) => entry.1 = choice.value,
                    None => known.push((choice.key, choice.value)),
                }
                known.sort();
            }
            Err(RecvTimeoutError::Timeout) => {}
            Err(RecvTimeoutError::Disconnected) => return,
        }
        let holds = kept(&file);
        if holds != known {
            known = holds;
            if tell.send((Kind::Choices, message(&known))).is_err() {
                return;
            }
        }
        // The folder is asked whether it changed far less often, and
        // read only when it has.
        looks += 1;
        if looks.is_multiple_of(THEMES_EVERY) {
            let now = themes::stamp(&folder);
            if now != stamp {
                stamp = now;
                if tell.send((Kind::Themes, read(&folder))).is_err() {
                    return;
                }
            }
        }
    }
}

// What the thread says is of two kinds, and the page hears the last
// of each.
#[derive(Clone, Copy)]
enum Kind {
    Themes = 0,
    Choices = 1,
}

/// One editor's line to the choices in the file.
pub struct Choices {
    // Dropped to end the thread.
    say: Option<Sender<Choice>>,
    told: Receiver<(Kind, String)>,
    // The last of each kind that was said, for a page that opens
    // late: the themes, then the choices.
    latest: RefCell<[Option<String>; 2]>,
    thread: Option<JoinHandle<()>>,
}

impl Choices {
    /// The choices of whoever is running this, for a product that
    /// ships the themes `own` (`Plugin::THEMES`). Never waits: the
    /// file is read on the thread this starts.
    pub fn installed(own: &'static [&'static str]) -> Self {
        Self::start(file(), own)
    }

    /// The same in `file`, or nowhere.
    pub fn start(file: Option<PathBuf>, own: &'static [&'static str]) -> Self {
        let (say, said) = channel();
        let (tell, told) = channel();
        // With no thread to be had there are no shared choices, which
        // is an editor as it was before these were kept.
        let thread = std::thread::Builder::new()
            .name("kit choices".into())
            .spawn(move || work(file, own, said, tell))
            .ok();
        Self {
            say: Some(say),
            told,
            latest: RefCell::new([None, None]),
            thread,
        }
    }

    /// Keeps `choice`, one made here and not by the page.
    pub fn choose(&self, choice: Choice) {
        if let Some(say) = &self.say {
            let _ = say.send(choice);
        }
    }

    /// Hears a message from the page: whether it was a choice, and so
    /// dealt with. One that is not a thing to keep is dropped here.
    pub fn hear(&self, text: &str) -> bool {
        let ours = serde_json::from_str::<Value>(text)
            .is_ok_and(|msg| msg.get("type").and_then(Value::as_str) == Some("choice"));
        if let (Some(choice), Some(say)) = (parse(text), &self.say) {
            let _ = say.send(choice);
        }
        ours
    }

    /// What to tell the page now: the themes there are and what the
    /// file holds, each when it is news, or again when the page is
    /// `fresh` and has heard nothing yet. Themes come first.
    pub fn tell(&self, fresh: bool) -> Vec<String> {
        let mut latest = self.latest.borrow_mut();
        let mut new = [false, false];
        for (kind, msg) in self.told.try_iter() {
            latest[kind as usize] = Some(msg);
            new[kind as usize] = true;
        }
        let said = latest.iter().zip(new);
        said.filter(|(_, new)| *new || fresh)
            .filter_map(|(msg, _)| msg.clone())
            .collect()
    }
}

impl Drop for Choices {
    // The thread runs this plugin's code, so it must be gone before
    // the host may unload the plugin: it is told to end and waited
    // for. It wakes at once unless it is in the middle of a call.
    fn drop(&mut self) {
        self.say.take();
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fresh(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("kit-choices-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        // Not made here: the first choice kept makes it.
        file_in(&dir)
    }

    fn editor(file: &Path) -> Choices {
        Choices::start(Some(file.to_path_buf()), &[])
    }

    // What an editor is told within a few seconds, as its tick would
    // ask: the values, or nothing if nothing came.
    fn told(editor: &Choices, fresh: bool) -> Option<Value> {
        let until = Instant::now() + Duration::from_secs(5);
        let mut fresh = fresh;
        loop {
            if let Some(msg) = choices(editor, fresh) {
                return Some(msg["values"].clone());
            }
            if Instant::now() > until {
                return None;
            }
            fresh = false;
            std::thread::sleep(Duration::from_millis(10));
        }
    }

    // The one of `kind` among what an editor says now, if any.
    fn of(editor: &Choices, fresh: bool, kind: &str) -> Option<Value> {
        let said = editor.tell(fresh).into_iter();
        let mut said = said.map(|msg| serde_json::from_str::<Value>(&msg).unwrap());
        said.find(|msg| msg["type"] == kind)
    }

    fn choices(editor: &Choices, fresh: bool) -> Option<Value> {
        of(editor, fresh, "choices")
    }

    // Nothing more comes for a little longer than the file is looked
    // at.
    fn quiet(editor: &Choices) -> bool {
        std::thread::sleep(LOOK * 3);
        choices(editor, false).is_none()
    }

    fn choose(editor: &Choices, key: &str, value: &str) {
        let said = json!({ "type": "choice", "key": key, "value": value }).to_string();
        assert!(editor.hear(&said));
    }

    fn on_disk(file: &Path) -> Value {
        serde_json::from_str(&std::fs::read_to_string(file).unwrap()).unwrap()
    }

    #[test]
    fn only_a_choice_a_page_of_ours_would_make_is_one_to_keep() {
        let cases = [
            (
                r#"{"type":"choice","key":"theme","value":"light"}"#,
                Some(("theme", "light")),
            ),
            (
                r#"{"type":"choice","key":"hold","value":"Until pressed"}"#,
                Some(("hold", "Until pressed")),
            ),
            // Not a choice at all.
            (r#"{"type":"set","id":1,"value":0.5}"#, None),
            ("nonsense", None),
            // A choice, and not one to keep.
            (r#"{"type":"choice","key":"theme"}"#, None),
            (r#"{"type":"choice","key":"theme","value":7}"#, None),
            (r#"{"type":"choice","key":"theme","value":""}"#, None),
            (r#"{"type":"choice","key":"","value":"light"}"#, None),
            (r#"{"type":"choice","key":"The Theme","value":"x"}"#, None),
            (r#"{"type":"choice","key":"../theme","value":"x"}"#, None),
            (r#"{"type":"choice","key":"theme","value":"a\nb"}"#, None),
        ];
        for (text, want) in cases {
            let got = parse(text);
            let got = got.as_ref().map(|c| (c.key.as_str(), c.value.as_str()));
            assert_eq!(got, want, "{text}");
        }
        let long = "x".repeat(LONGEST_VALUE + 1);
        let said = json!({ "type": "choice", "key": "theme", "value": long }).to_string();
        assert_eq!(parse(&said), None);
        let key = "k".repeat(LONGEST_KEY + 1);
        let said = json!({ "type": "choice", "key": key, "value": "light" }).to_string();
        assert_eq!(parse(&said), None);
    }

    #[test]
    fn an_editor_that_opens_is_told_what_is_kept_even_when_that_is_nothing() {
        let file = fresh("opens");
        let first = editor(&file);
        // Nothing yet, and no file: it is still told, so the page can
        // bring what it had chosen before these were kept.
        assert_eq!(told(&first, true), Some(json!({})));
        assert!(!file.exists(), "a file was made before anything was chosen");
        choose(&first, "theme", "light");
        choose(&first, "density", "dense");
        drop(first);
        // The next to open, a page that says hello late included.
        let next = editor(&file);
        let kept = json!({ "density": "dense", "theme": "light" });
        assert_eq!(told(&next, false), Some(kept.clone()));
        assert_eq!(told(&next, true), Some(kept));
    }

    #[test]
    fn a_choice_made_in_one_editor_reaches_the_others_and_is_not_said_back() {
        let file = fresh("reaches");
        let (here, there) = (editor(&file), editor(&file));
        assert_eq!(told(&here, false), Some(json!({})));
        assert_eq!(told(&there, false), Some(json!({})));

        choose(&here, "theme", "light");
        assert_eq!(told(&there, false), Some(json!({ "theme": "light" })));
        assert!(quiet(&here), "an editor was told its own choice");

        // And back the other way, over the first.
        choose(&there, "theme", "system");
        assert_eq!(told(&here, false), Some(json!({ "theme": "system" })));
        assert!(quiet(&there));

        // Put back to what the first was last told, it still hears:
        // what it had chosen since is no longer so.
        choose(&here, "theme", "dark");
        assert_eq!(told(&there, false), Some(json!({ "theme": "dark" })));
        choose(&there, "theme", "system");
        assert_eq!(told(&here, false), Some(json!({ "theme": "system" })));
    }

    #[test]
    fn the_file_is_plain_words_a_person_can_read_and_change_by_hand() {
        let file = fresh("plain");
        let here = editor(&file);
        assert_eq!(told(&here, false), Some(json!({})));
        choose(&here, "theme", "light");
        drop(here);
        assert_eq!(
            std::fs::read_to_string(&file).unwrap(),
            "{\n  \"theme\": \"light\"\n}\n"
        );
        // Changed in an editor of text while an editor of ours is
        // open: it follows as it would another editor.
        let here = editor(&file);
        assert_eq!(told(&here, false), Some(json!({ "theme": "light" })));
        std::fs::write(&file, r#"{"theme":"dark"}"#).unwrap();
        assert_eq!(told(&here, false), Some(json!({ "theme": "dark" })));
    }

    #[test]
    fn what_is_not_a_choice_to_keep_never_reaches_the_file_or_a_page() {
        let file = fresh("refused");
        let (here, there) = (editor(&file), editor(&file));
        assert_eq!(told(&there, false), Some(json!({})));
        // Heard as a choice, so nobody else answers it, and dropped.
        assert!(here.hear(r#"{"type":"choice","key":"../theme","value":"x"}"#));
        assert!(!here.hear(r#"{"type":"set","id":1,"value":0.5}"#));
        assert!(!here.hear("nonsense"));
        assert!(quiet(&there));
        assert!(!file.exists());
        // Something put there by another hand that is not a short
        // word under a plain name is not passed on to a page either.
        std::fs::create_dir_all(file.parent().unwrap()).unwrap();
        let odd = r#"{"theme":7,"density":"dense","../x":"y","hold":"a\nb"}"#;
        std::fs::write(&file, odd).unwrap();
        assert_eq!(told(&there, false), Some(json!({ "density": "dense" })));
    }

    #[test]
    fn a_file_that_is_not_ours_holds_nothing_and_the_next_choice_mends_it() {
        let cases: [(&str, Vec<u8>); 4] = [
            ("not json", b"theme = light".to_vec()),
            ("not a list of names", b"[\"theme\"]".to_vec()),
            ("not text", vec![0xff, 0xfe, 0x00]),
            ("too large", vec![b' '; LARGEST as usize + 1]),
        ];
        for (n, (why, bytes)) in cases.into_iter().enumerate() {
            let file = fresh(&format!("mend{n}"));
            std::fs::create_dir_all(file.parent().unwrap()).unwrap();
            std::fs::write(&file, bytes).unwrap();
            let here = editor(&file);
            assert_eq!(told(&here, false), Some(json!({})), "{why}");
            choose(&here, "theme", "light");
            drop(here);
            assert_eq!(on_disk(&file), json!({ "theme": "light" }), "{why}");
        }
    }

    #[test]
    fn the_file_takes_only_so_many_choices_however_many_a_page_says() {
        let file = fresh("many");
        let here = editor(&file);
        assert_eq!(told(&here, false), Some(json!({})));
        for n in 0..MOST + 20 {
            choose(&here, &format!("k{n:03}"), "x");
        }
        // One it already has is still changed when it is full.
        choose(&here, "k000", "changed");
        drop(here);
        let all = on_disk(&file);
        assert_eq!(all.as_object().unwrap().len(), MOST);
        assert_eq!(all["k000"], "changed");
    }

    #[test]
    fn editors_writing_at_once_each_have_their_choice_kept() {
        let file = fresh("at-once");
        let editors: Vec<_> = (0..4).map(|_| editor(&file)).collect();
        for round in 0..25 {
            for (n, editor) in editors.iter().enumerate() {
                choose(editor, &format!("k{n}"), &format!("v{round}"));
            }
        }
        drop(editors);
        // Whichever wrote last, the last that each of them chose is
        // there.
        let last = json!({ "k0": "v24", "k1": "v24", "k2": "v24", "k3": "v24" });
        assert_eq!(on_disk(&file), last);
        // Nothing half written is left, only the file that is held.
        let mut left: Vec<_> = std::fs::read_dir(file.parent().unwrap())
            .unwrap()
            .map(|e| e.unwrap().file_name())
            .collect();
        left.sort();
        assert_eq!(left, [FILE, HELD].map(std::ffi::OsString::from));
    }

    #[test]
    fn with_nowhere_to_keep_a_file_an_editor_is_told_nothing_and_closes_at_once() {
        let alone = Choices::start(None, &[]);
        choose(&alone, "theme", "light");
        assert!(quiet(&alone));
        assert_eq!(alone.tell(true), Vec::<String>::new());
        let closing = Instant::now();
        drop(alone);
        assert!(closing.elapsed() < Duration::from_secs(1));
    }

    #[test]
    fn an_editor_is_told_the_themes_in_the_folder_beside_and_again_when_they_change() {
        let file = fresh("themes");
        let folder = file.with_file_name(themes::FOLDER);
        std::fs::create_dir_all(&folder).unwrap();
        let plain = r#"{"name":"Plain","base":"light"}"#;
        std::fs::write(folder.join("plain.json"), plain).unwrap();
        std::fs::write(folder.join("broken.json"), "{").unwrap();
        let here = editor(&file);
        let until = Instant::now() + Duration::from_secs(8);
        let wait = |fresh: bool| loop {
            if let Some(msg) = of(&here, fresh, "themes") {
                return msg;
            }
            assert!(Instant::now() < until, "no themes were said");
            std::thread::sleep(Duration::from_millis(10));
        };
        let said = wait(false);
        assert_eq!(said["themes"][0]["name"], "Plain");
        assert_eq!(said["refused"][0]["file"], "broken.json");
        // A page that says hello late hears them again, before the
        // choices.
        let both = here.tell(true);
        assert_eq!(both.len(), 2);
        assert!(both[0].contains("\"themes\"") && both[1].contains("\"choices\""));
        // One mended while the editor is open is taken without it
        // being closed.
        let named = r#"{"name":"Mended","base":"dark"}"#;
        std::fs::write(folder.join("broken.json"), named).unwrap();
        let said = wait(false);
        assert_eq!(said["themes"][0]["name"], "Mended");
        assert_eq!(said["refused"], json!([]));
    }

    #[test]
    fn a_products_own_themes_are_said_first_and_even_with_nowhere_to_keep_a_file() {
        const OWN: &[&str] = &[r#"{"name":"House","base":"dark"}"#];
        let file = fresh("own");
        let folder = file.with_file_name(themes::FOLDER);
        std::fs::create_dir_all(&folder).unwrap();
        std::fs::write(
            folder.join("mine.json"),
            r#"{"name":"Mine","base":"light"}"#,
        )
        .unwrap();
        let wait = |editor: &Choices| {
            let until = Instant::now() + Duration::from_secs(5);
            loop {
                if let Some(msg) = of(editor, false, "themes") {
                    return msg;
                }
                assert!(Instant::now() < until, "no themes were said");
                std::thread::sleep(Duration::from_millis(10));
            }
        };
        let said = wait(&Choices::start(Some(file), OWN));
        assert_eq!(said["themes"][0]["name"], "House");
        assert_eq!(said["themes"][1]["name"], "Mine");
        assert_eq!(said["default"], "House");

        let said = wait(&Choices::start(None, OWN));
        assert_eq!(
            said["themes"],
            json!([{ "name": "House", "base": "dark", "vars": {} }])
        );
        assert_eq!(
            (&said["default"], &said["folder"]),
            (&json!("House"), &json!(""))
        );
    }

    #[test]
    fn closing_an_editor_does_not_wait_for_the_next_look() {
        let file = fresh("closes");
        let here = editor(&file);
        assert_eq!(told(&here, false), Some(json!({})));
        choose(&here, "theme", "dark");
        let closing = Instant::now();
        drop(here);
        assert!(closing.elapsed() < LOOK, "{:?}", closing.elapsed());
        // What was said just before closing was still kept.
        assert_eq!(on_disk(&file), json!({ "theme": "dark" }));
    }
}
