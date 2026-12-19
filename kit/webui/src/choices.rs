//! What a person has chosen for every editor of ours, such as the
//! theme and how much a page shows, kept in the store
//! (`docs/decisions/0010`) so that it holds in every host and an
//! editor open somewhere else follows at once. The store's first
//! client, chosen because there is the least to lose: a choice lost
//! is picked again in one click, and nothing here is asked for when a
//! plugin is made or scanned, only while an editor is open.
//!
//! The page keeps these itself, as it always has, in storage one
//! host's editors share. It says each choice as it is made
//! (`{"type":"choice","key":…,"value":…}`) and is told what the store
//! holds (`{"type":"choices","values":{…}}`) when it opens and
//! whenever some other editor, in this host or another, changes one.
//! With no store nothing is told and the page goes on as it did.
//!
//! All of the store's work is done on a thread of this editor's own:
//! a call may wait on the disk or on another opener, and the host's
//! own thread, which draws every window it has, must not.

use kit_store_client::{Client, Missing};
use serde_json::{Map, Value, json};
use std::cell::RefCell;
use std::sync::mpsc::{Receiver, RecvTimeoutError, Sender, channel};
use std::thread::JoinHandle;
use std::time::Duration;

/// The store's scope for these.
pub const SCOPE: &str = "editor";
// How often the store is asked whether another editor changed
// anything: a choice made elsewhere is followed within this.
const LOOK: Duration = Duration::from_millis(250);
// A page of ours says a handful of choices, each a word or two. What
// is kept is held to that, so nothing a page sends can make the store
// grow without end.
const LONGEST_KEY: usize = 32;
const LONGEST_VALUE: usize = 64;
const MOST: usize = 64;

/// One choice as the page said it.
#[derive(Debug, Clone, PartialEq)]
pub struct Choice {
    pub key: String,
    pub value: String,
}

fn plain(key: &str) -> bool {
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

/// What the page is told the store holds.
pub fn message(kept: &[(String, String)]) -> String {
    let values: Map<String, Value> = kept
        .iter()
        .map(|(key, value)| (key.clone(), json!(value)))
        .collect();
    json!({ "type": "choices", "values": values }).to_string()
}

// Every choice the store holds, by key. One that is not text, or not
// a thing this would have kept, is left out.
fn kept(store: &Client) -> Vec<(String, String)> {
    let keys = store.keys(SCOPE).unwrap_or_default();
    keys.into_iter()
        .filter(|key| plain(key))
        .filter_map(|key| {
            let value = String::from_utf8(store.get(SCOPE, &key).ok()??).ok()?;
            short(&value).then_some((key, value))
        })
        .collect()
}

fn keep(store: &Client, choice: &Choice, by: &str) {
    // A key already there is always taken; a new one only while there
    // is room.
    let keys = store.keys(SCOPE).unwrap_or_default();
    if keys.len() < MOST || keys.contains(&choice.key) {
        let _ = store.put(SCOPE, &choice.key, choice.value.as_bytes(), by);
    }
}

// The thread's whole life: open the store, say what it holds, then
// keep what the page chooses and say again whenever someone else has
// changed anything. It ends when the editor does, or at once where
// there is no store.
fn work(
    open: impl FnOnce() -> Result<Client, Missing>,
    by: &str,
    said: Receiver<Choice>,
    tell: Sender<String>,
) {
    let Ok(store) = open() else {
        return;
    };
    let mut seen = store.changed().ok();
    let mut last = message(&kept(&store));
    if tell.send(last.clone()).is_err() {
        return;
    }
    loop {
        match said.recv_timeout(LOOK) {
            Ok(choice) => {
                keep(&store, &choice, by);
                // What this page chose it knows: only what differs
                // from the store as it now stands is news to it.
                last = message(&kept(&store));
            }
            Err(RecvTimeoutError::Timeout) => {}
            Err(RecvTimeoutError::Disconnected) => return,
        }
        // The counter moves for what others wrote and not for what
        // was kept just now, so a page is never told its own choice.
        let now = store.changed().ok();
        if now != seen {
            seen = now;
            // Something was written, by anyone and of any kind: the
            // page hears only if a choice is not what it was told.
            let holds = message(&kept(&store));
            if holds != last {
                last = holds;
                if tell.send(last.clone()).is_err() {
                    return;
                }
            }
        }
    }
}

/// One editor's line to the choices in the store.
pub struct Choices {
    // Dropped to end the thread.
    say: Option<Sender<Choice>>,
    told: Receiver<String>,
    // The last thing the store said, for a page that opens late.
    latest: RefCell<Option<String>>,
    thread: Option<JoinHandle<()>>,
}

impl Choices {
    /// The choices in the store the setup installed, kept in the name
    /// of the plugin called `by`. Never waits: the store is found and
    /// opened on the thread this starts.
    pub fn installed(by: &'static str) -> Self {
        Self::start(Client::installed, by)
    }

    /// The same through a store that `open` opens, on the new thread.
    pub fn start(
        open: impl FnOnce() -> Result<Client, Missing> + Send + 'static,
        by: &'static str,
    ) -> Self {
        let (say, said) = channel();
        let (tell, told) = channel();
        // With no thread to be had there are no shared choices, which
        // is an editor as it was before there was a store.
        let thread = std::thread::Builder::new()
            .name("kit choices".into())
            .spawn(move || work(open, by, said, tell))
            .ok();
        Self {
            say: Some(say),
            told,
            latest: RefCell::new(None),
            thread,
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

    /// What to tell the page now, if anything: what the store holds,
    /// when that is news, or again when the page is `fresh` and has
    /// heard nothing yet.
    pub fn tell(&self, fresh: bool) -> Option<String> {
        let mut latest = self.latest.borrow_mut();
        let news = self.told.try_iter().last();
        let new = news.is_some();
        if new {
            *latest = news;
        }
        match new || fresh {
            true => latest.clone(),
            false => None,
        }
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
    use kit_store_client::testing::library;
    use std::path::{Path, PathBuf};
    use std::time::Instant;

    fn fresh(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("kit-choices-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir.join("store.db")
    }

    fn editor(file: &Path, by: &'static str) -> Choices {
        let file = file.to_path_buf();
        // Why a store would not open is said, since an editor that is
        // told nothing looks the same as one with no store.
        Choices::start(
            move || Client::load(&library(), &file).inspect_err(|e| eprintln!("{by}: {e}")),
            by,
        )
    }

    // What an editor is told within a few seconds, as its tick would
    // ask: the values, or nothing if nothing came.
    fn told(editor: &Choices, fresh: bool) -> Option<Value> {
        let until = Instant::now() + Duration::from_secs(5);
        let mut fresh = fresh;
        loop {
            if let Some(msg) = editor.tell(fresh) {
                let msg: Value = serde_json::from_str(&msg).unwrap();
                assert_eq!(msg["type"], "choices");
                return Some(msg["values"].clone());
            }
            if Instant::now() > until {
                return None;
            }
            fresh = false;
            std::thread::sleep(Duration::from_millis(10));
        }
    }

    // Nothing more comes for a little longer than the store is looked
    // at.
    fn quiet(editor: &Choices) -> bool {
        std::thread::sleep(LOOK * 3);
        editor.tell(false).is_none()
    }

    fn choose(editor: &Choices, key: &str, value: &str) {
        let said = json!({ "type": "choice", "key": key, "value": value }).to_string();
        assert!(editor.hear(&said));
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
        let first = editor(&file, "One");
        // Nothing yet: it is still told, so the page can bring what
        // it had chosen before there was a store.
        assert_eq!(told(&first, true), Some(json!({})));
        choose(&first, "theme", "light");
        choose(&first, "density", "dense");
        drop(first);
        // The next to open, a page that says hello late included.
        let next = editor(&file, "Two");
        let kept = json!({ "density": "dense", "theme": "light" });
        assert_eq!(told(&next, false), Some(kept.clone()));
        assert_eq!(told(&next, true), Some(kept));
    }

    #[test]
    fn a_choice_made_in_one_editor_reaches_the_others_and_is_not_said_back() {
        let file = fresh("reaches");
        let (here, there) = (editor(&file, "One"), editor(&file, "Two"));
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
    fn what_is_not_a_choice_to_keep_never_reaches_the_store() {
        let file = fresh("refused");
        let (here, there) = (editor(&file, "One"), editor(&file, "Two"));
        assert_eq!(told(&there, false), Some(json!({})));
        // Heard as a choice, so nobody else answers it, and dropped.
        assert!(here.hear(r#"{"type":"choice","key":"../theme","value":"x"}"#));
        assert!(!here.hear(r#"{"type":"set","id":1,"value":0.5}"#));
        assert!(!here.hear("nonsense"));
        assert!(quiet(&there));
        // Something put there by another hand that is not a short
        // word is not passed on to a page either.
        let store = Client::load(&library(), &file).unwrap_or_else(|e| panic!("{e}"));
        store.put(SCOPE, "theme", &[0xff, 0xfe], "a test").unwrap();
        store.put(SCOPE, "density", b"dense", "a test").unwrap();
        assert_eq!(told(&there, false), Some(json!({ "density": "dense" })));
    }

    #[test]
    fn the_store_takes_only_so_many_choices_however_many_a_page_says() {
        let file = fresh("many");
        let here = editor(&file, "One");
        assert_eq!(told(&here, false), Some(json!({})));
        for n in 0..MOST + 20 {
            choose(&here, &format!("k{n:03}"), "x");
        }
        // One it already has is still changed when it is full.
        choose(&here, "k000", "changed");
        drop(here);
        let store = Client::load(&library(), &file).unwrap_or_else(|e| panic!("{e}"));
        assert_eq!(store.keys(SCOPE).unwrap().len(), MOST);
        assert_eq!(
            store.get(SCOPE, "k000").unwrap().as_deref(),
            Some(&b"changed"[..])
        );
    }

    #[test]
    fn with_no_store_an_editor_is_told_nothing_and_closes_at_once() {
        let nowhere = fresh("none").with_file_name("no such library");
        let file = nowhere.with_file_name("store.db");
        let alone = Choices::start(move || Client::load(&nowhere, &file), "One");
        choose(&alone, "theme", "light");
        assert!(quiet(&alone));
        assert_eq!(alone.tell(true), None);
        let closing = Instant::now();
        drop(alone);
        assert!(closing.elapsed() < Duration::from_secs(1));
    }

    #[test]
    fn closing_an_editor_does_not_wait_for_the_next_look() {
        let file = fresh("closes");
        let here = editor(&file, "One");
        assert_eq!(told(&here, false), Some(json!({})));
        choose(&here, "theme", "dark");
        let closing = Instant::now();
        drop(here);
        assert!(closing.elapsed() < LOOK, "{:?}", closing.elapsed());
        // What was said just before closing was still kept.
        let store = Client::load(&library(), &file).unwrap_or_else(|e| panic!("{e}"));
        assert_eq!(
            store.get(SCOPE, "theme").unwrap().as_deref(),
            Some(&b"dark"[..])
        );
    }
}
