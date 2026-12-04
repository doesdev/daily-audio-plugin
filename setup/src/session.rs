//! One sitting at the window: what the page says, what is done about
//! it, and what the page is told back. The window (Windows only) is a
//! thin shell round this, so all of it is tested where there is no
//! window.

use crate::install::{self, Layout, Outcome};
use crate::pack::Pack;
use crate::plan;
use crate::view;
use serde_json::Value;

/// What only the machine can do, handed in so tests can stand in.
pub trait Machine {
    /// Make Common Files hold this user's VST3s (`on`) or none of
    /// ours, which asks for an administrator. Why not, if not.
    fn system(&self, on: bool) -> Result<(), String>;
    /// After a run: keep or drop the setup's own copy, its entry in
    /// Installed apps and its Start menu shortcut, by whether any
    /// plugin is left.
    fn settle(&self, any_left: bool);
}

/// What to do about something the page said.
#[derive(Debug, PartialEq)]
pub enum Reply {
    /// Tell the page this.
    Tell(Value),
    /// Open the plugin folder.
    Folder,
    /// Close the window.
    Close,
    /// Nothing: it was not understood.
    Nothing,
}

fn ticked(msg: &Value) -> Vec<String> {
    msg["ticked"]
        .as_array()
        .map(|ids| {
            ids.iter()
                .filter_map(|id| id.as_str().map(str::to_string))
                .collect()
        })
        .unwrap_or_default()
}

/// Hears one thing the page said.
pub fn hear(pack: &Pack, layout: &Layout, machine: &dyn Machine, said: &str) -> Reply {
    let Ok(msg) = serde_json::from_str::<Value>(said) else {
        return Reply::Nothing;
    };
    let now = install::installed(layout, &pack.plugins);
    let noted = install::system_noted(layout);
    let state = |ticked: &[String], system: bool| {
        let mut told = view::state(pack, &now, ticked, system, layout);
        told["kind"] = "state".into();
        Reply::Tell(told)
    };
    match msg["do"].as_str() {
        Some("ready") => state(&view::ticked_at_first(pack, &now), noted),
        Some("plan") => state(&ticked(&msg), msg["system"].as_bool().unwrap_or(noted)),
        Some("apply") => {
            let wanted = ticked(&msg);
            let steps = plan::plan(&pack.plugins, &now, |id| wanted.iter().any(|one| one == id));
            let mut outcomes = install::apply(pack, &steps, layout);
            let left = install::installed(layout, &pack.plugins);
            // Common Files follows what the user now has: when the box
            // is ticked, or was ticked before and so has ours in it.
            let system = msg["system"].as_bool().unwrap_or(noted) && !left.is_empty();
            if system || noted {
                let noting = machine
                    .system(system)
                    .and_then(|()| install::note_system(layout, system).map_err(|e| e.to_string()));
                if let Err(why) = noting {
                    outcomes.push((
                        String::new(),
                        Outcome::Failed(format!(
                            "The copy where every host looks was not changed. {why}"
                        )),
                    ));
                }
            }
            machine.settle(!left.is_empty());
            let mut told = view::done(pack, &outcomes, layout);
            told["kind"] = "done".into();
            Reply::Tell(told)
        }
        Some("folder") => Reply::Folder,
        Some("close") => Reply::Close,
        _ => Reply::Nothing,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pack::made_of;
    use std::cell::RefCell;
    use std::path::PathBuf;

    #[derive(Default)]
    struct Fake {
        refuse: bool,
        asked: RefCell<Vec<String>>,
    }

    impl Machine for Fake {
        fn system(&self, on: bool) -> Result<(), String> {
            self.asked.borrow_mut().push(format!("system {on}"));
            match self.refuse {
                true => Err("Windows was not given an administrator.".into()),
                false => Ok(()),
            }
        }

        fn settle(&self, any_left: bool) {
            self.asked.borrow_mut().push(format!("settle {any_left}"));
        }
    }

    fn scratch(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("dap-session-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        dir
    }

    fn told(reply: Reply) -> Value {
        match reply {
            Reply::Tell(value) => value,
            other => panic!("the page was not told anything: {other:?}"),
        }
    }

    #[test]
    fn a_sitting_from_opening_to_done() {
        let dir = scratch("sitting");
        let layout = Layout::user(&dir);
        let bytes = made_of(&[
            ("a", "Alpha", "0.1.0", b"alpha"),
            ("b", "Beta", "0.2.0", b"beta"),
        ]);
        let pack = Pack::read(&bytes).unwrap();
        let machine = Fake::default();

        // Opening on a bare machine: both ticked, both to install.
        let first = told(hear(&pack, &layout, &machine, r#"{"do":"ready"}"#));
        assert_eq!(first["kind"], "state");
        assert_eq!(first["button"], "Install 2");
        assert_eq!(first["system"], false);

        // One unticked: the page is told the new plan, nothing is done.
        let fewer = told(hear(
            &pack,
            &layout,
            &machine,
            r#"{"do":"plan","ticked":["a"],"system":true}"#,
        ));
        assert_eq!(fewer["button"], "Install 1");
        assert_eq!(fewer["system"], true);
        assert!(install::installed(&layout, &pack.plugins).is_empty());

        // Applied, with Common Files: installed, mirrored, settled.
        let done = told(hear(
            &pack,
            &layout,
            &machine,
            r#"{"do":"apply","ticked":["a"],"system":true}"#,
        ));
        assert_eq!(done["kind"], "done");
        assert_eq!(done["title"], "Done");
        assert_eq!(*machine.asked.borrow(), ["system true", "settle true"]);
        assert!(install::system_noted(&layout));

        // Opened again: what is there is ticked, and the box remembers.
        let again = told(hear(&pack, &layout, &machine, r#"{"do":"ready"}"#));
        assert!(again["button"].is_null());
        assert_eq!(again["system"], true);
        assert_eq!(again["rows"][1]["ticked"], false);

        // Everything unticked: removed, Common Files cleared though
        // the box was left ticked, and the setup told nothing is left.
        machine.asked.borrow_mut().clear();
        let gone = told(hear(
            &pack,
            &layout,
            &machine,
            r#"{"do":"apply","ticked":[],"system":true}"#,
        ));
        assert_eq!(gone["rows"][0]["said"], "Removed");
        assert_eq!(*machine.asked.borrow(), ["system false", "settle false"]);
        assert!(!install::system_noted(&layout));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn an_administrator_refused_is_said_and_the_plugins_are_still_installed() {
        let dir = scratch("refused");
        let layout = Layout::user(&dir);
        let bytes = made_of(&[("a", "Alpha", "0.1.0", b"alpha")]);
        let pack = Pack::read(&bytes).unwrap();
        let machine = Fake {
            refuse: true,
            ..Fake::default()
        };
        let done = told(hear(
            &pack,
            &layout,
            &machine,
            r#"{"do":"apply","ticked":["a"],"system":true}"#,
        ));
        assert_eq!(done["title"], "Done, with one left over");
        assert_eq!(done["rows"][0]["said"], "Installed 0.1.0");
        assert!(
            done["rows"][1]["why"]
                .as_str()
                .unwrap()
                .contains("administrator")
        );
        assert!(!install::system_noted(&layout));
        assert_eq!(install::installed(&layout, &pack.plugins)["a"], "0.1.0");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn without_the_box_nobody_is_asked_for_an_administrator() {
        let dir = scratch("no-box");
        let layout = Layout::user(&dir);
        let bytes = made_of(&[("a", "Alpha", "0.1.0", b"alpha")]);
        let pack = Pack::read(&bytes).unwrap();
        let machine = Fake::default();
        hear(
            &pack,
            &layout,
            &machine,
            r#"{"do":"apply","ticked":["a"],"system":false}"#,
        );
        assert_eq!(*machine.asked.borrow(), ["settle true"]);
        assert_eq!(
            hear(&pack, &layout, &machine, r#"{"do":"close"}"#),
            Reply::Close
        );
        assert_eq!(
            hear(&pack, &layout, &machine, r#"{"do":"folder"}"#),
            Reply::Folder
        );
        assert_eq!(hear(&pack, &layout, &machine, "not json"), Reply::Nothing);
        let _ = std::fs::remove_dir_all(&dir);
    }
}
