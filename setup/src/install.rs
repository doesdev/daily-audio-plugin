//! Doing what was planned: plugin files into this user's own plugin
//! folders, and a note of what was put there. After wispidi's
//! installer: per user, no admin, the places come in a `Layout` so
//! tests use a folder of their own, and a file that is in use stops
//! that plugin with nothing of it changed.

use crate::pack::{Carried, Pack};
use crate::plan::{Step, Will};
use serde_json::{Value, json};
use std::collections::BTreeMap;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

/// The folder inside a VST3 bundle that holds a Windows library.
const ARCH: &str = "x86_64-win";
/// The note of what is installed, in the setup's own folder.
const RECORD: &str = "installed.json";

/// Where things go.
#[derive(Debug, Clone, PartialEq)]
pub struct Layout {
    /// This user's VST3 folder.
    pub vst3: PathBuf,
    /// This user's CLAP folder.
    pub clap: PathBuf,
    /// The setup's own folder: its copy of itself and its record.
    pub home: PathBuf,
}

impl Layout {
    /// The layout for a user whose `%LOCALAPPDATA%` is `local`.
    pub fn user(local: &Path) -> Self {
        let programs = local.join("Programs");
        Self {
            vst3: programs.join("Common").join("VST3"),
            clap: programs.join("Common").join("CLAP"),
            home: programs.join("Daily Audio Plugin"),
        }
    }

    fn vst3_of(&self, name: &str) -> PathBuf {
        self.vst3.join(format!("{name}.vst3"))
    }

    fn clap_of(&self, name: &str) -> PathBuf {
        self.clap.join(format!("{name}.clap"))
    }
}

/// How one plugin's step came out.
#[derive(Debug, Clone, PartialEq)]
pub enum Outcome {
    Installed,
    Updated,
    Removed,
    /// Nothing was asked of it.
    Left,
    /// It could not be done, and why, in words for a person. Whatever
    /// was there before is still there.
    Failed(String),
}

/// What is installed, as the record has it and as the folders show:
/// a plugin whose files are there with no record (put there by hand,
/// or by a build) is there in an unknown version, said as "".
pub fn installed(layout: &Layout, carried: &[Carried]) -> BTreeMap<String, String> {
    let mut found = recorded(layout);
    // The record is only believed where the files bear it out.
    for plugin in carried {
        let there = layout.vst3_of(&plugin.name).exists() || layout.clap_of(&plugin.name).exists();
        match (there, found.contains_key(&plugin.id)) {
            (true, false) => {
                found.insert(plugin.id.clone(), String::new());
            }
            (false, true) => {
                found.remove(&plugin.id);
            }
            _ => {}
        }
    }
    found
}

fn recorded(layout: &Layout) -> BTreeMap<String, String> {
    fs::read(layout.home.join(RECORD))
        .ok()
        .and_then(|bytes| serde_json::from_slice::<Value>(&bytes).ok())
        .and_then(|record| record["plugins"].as_object().cloned())
        .map(|plugins| {
            plugins
                .iter()
                .map(|(id, version)| (id.clone(), version.as_str().unwrap_or("").to_string()))
                .collect()
        })
        .unwrap_or_default()
}

fn record(layout: &Layout, plugins: &BTreeMap<String, String>) -> io::Result<()> {
    fs::create_dir_all(&layout.home)?;
    let text = json!({ "plugins": plugins }).to_string();
    // Written beside and moved over, so a record is never half there.
    let beside = layout.home.join(format!("{RECORD}.new"));
    fs::write(&beside, text)?;
    fs::rename(beside, layout.home.join(RECORD))
}

// A file that a host has open cannot be opened to write. Asking first
// means a plugin is either wholly replaced or not touched.
fn in_use(path: &Path) -> bool {
    path.is_file() && fs::OpenOptions::new().write(true).open(path).is_err()
}

fn busy(name: &str, file: &Path) -> String {
    format!(
        "{} is in use. Close the host that has {name} open, then run Setup again.",
        file.file_name().unwrap_or_default().to_string_lossy()
    )
}

fn put(layout: &Layout, plugin: &Carried, library: &[u8]) -> Result<(), String> {
    let bundle = layout.vst3_of(&plugin.name);
    let inner = bundle
        .join("Contents")
        .join(ARCH)
        .join(format!("{}.vst3", plugin.name));
    let clap = layout.clap_of(&plugin.name);
    for file in [&inner, &clap] {
        if in_use(file) {
            return Err(busy(&plugin.name, file));
        }
    }
    let write = |file: &Path| -> io::Result<()> {
        fs::create_dir_all(file.parent().unwrap_or(file))?;
        fs::write(file, library)
    };
    write(&inner)
        .and_then(|()| write(&clap))
        .map_err(|e| format!("{} could not be written: {e}", plugin.name))
}

fn take(layout: &Layout, plugin: &Carried) -> Result<(), String> {
    let bundle = layout.vst3_of(&plugin.name);
    let inner = bundle
        .join("Contents")
        .join(ARCH)
        .join(format!("{}.vst3", plugin.name));
    let clap = layout.clap_of(&plugin.name);
    for file in [&inner, &clap] {
        if in_use(file) {
            return Err(busy(&plugin.name, file));
        }
    }
    let gone = |result: io::Result<()>| match result {
        Err(e) if e.kind() != io::ErrorKind::NotFound => Err(e),
        _ => Ok(()),
    };
    gone(fs::remove_dir_all(&bundle))
        .and_then(|()| gone(fs::remove_file(&clap)))
        .map_err(|e| format!("{} could not be removed: {e}", plugin.name))
}

/// Does each step, one plugin at a time, and writes down what is
/// there afterwards. One plugin failing does not stop the others.
pub fn apply(pack: &Pack, steps: &[Step], layout: &Layout) -> Vec<(String, Outcome)> {
    let mut now = installed(layout, &pack.plugins);
    let mut outcomes = Vec::new();
    for step in steps {
        let Some(plugin) = pack.find(&step.id) else {
            continue;
        };
        let outcome = match &step.will {
            Will::Install | Will::Update { .. } => {
                let done = pack
                    .library(plugin)
                    .map_err(|broken| broken.0)
                    .and_then(|library| put(layout, plugin, &library));
                match (done, &step.will) {
                    (Err(why), _) => Outcome::Failed(why),
                    (Ok(()), Will::Install) => Outcome::Installed,
                    (Ok(()), _) => Outcome::Updated,
                }
            }
            Will::Remove { .. } => match take(layout, plugin) {
                Ok(()) => Outcome::Removed,
                Err(why) => Outcome::Failed(why),
            },
            Will::Keep | Will::Newer { .. } | Will::Nothing => Outcome::Left,
        };
        match outcome {
            Outcome::Installed | Outcome::Updated => {
                now.insert(plugin.id.clone(), plugin.version.clone());
            }
            Outcome::Removed => {
                now.remove(&plugin.id);
            }
            _ => {}
        }
        outcomes.push((plugin.id.clone(), outcome));
    }
    if let Err(e) = record(layout, &now) {
        outcomes.push((
            String::new(),
            Outcome::Failed(format!("what was installed could not be written down: {e}")),
        ));
    }
    outcomes
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pack::made_of;
    use crate::plan::plan;

    // A folder of this test's own, gone when the test is.
    struct Scratch(PathBuf);

    impl Scratch {
        fn new(name: &str) -> Self {
            let dir = std::env::temp_dir().join(format!("dap-setup-{name}-{}", std::process::id()));
            let _ = fs::remove_dir_all(&dir);
            fs::create_dir_all(&dir).unwrap();
            Self(dir)
        }
    }

    impl Drop for Scratch {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    fn inner(layout: &Layout, name: &str) -> PathBuf {
        layout
            .vst3
            .join(format!("{name}.vst3"))
            .join("Contents")
            .join(ARCH)
            .join(format!("{name}.vst3"))
    }

    #[test]
    fn a_user_s_layout_is_the_folders_hosts_look_in() {
        let layout = Layout::user(Path::new("C:/Users/you/AppData/Local"));
        assert!(layout.vst3.ends_with("Programs/Common/VST3"));
        assert!(layout.clap.ends_with("Programs/Common/CLAP"));
        assert!(layout.home.ends_with("Programs/Daily Audio Plugin"));
    }

    #[test]
    fn installing_puts_both_formats_in_and_writes_it_down() {
        let scratch = Scratch::new("install");
        let layout = Layout::user(&scratch.0);
        let library = vec![9u8; 3000];
        let bytes = made_of(&[("hand-me-down", "Hand Me Down", "0.4.1", &library)]);
        let pack = Pack::read(&bytes).unwrap();
        let steps = plan(&pack.plugins, &installed(&layout, &pack.plugins), |_| true);
        let outcomes = apply(&pack, &steps, &layout);
        assert_eq!(outcomes, [("hand-me-down".to_string(), Outcome::Installed)]);
        assert_eq!(fs::read(inner(&layout, "Hand Me Down")).unwrap(), library);
        assert_eq!(
            fs::read(layout.clap.join("Hand Me Down.clap")).unwrap(),
            library
        );
        let now = installed(&layout, &pack.plugins);
        assert_eq!(now.get("hand-me-down").map(String::as_str), Some("0.4.1"));
        // Run again: there is nothing to do, and nothing is done.
        let again = plan(&pack.plugins, &now, |_| true);
        assert_eq!(crate::plan::says(&again), None);
    }

    #[test]
    fn a_newer_setup_updates_and_an_unticked_plugin_is_taken_out() {
        let scratch = Scratch::new("update");
        let layout = Layout::user(&scratch.0);
        let old = made_of(&[
            ("a", "Alpha", "0.1.0", b"old alpha"),
            ("b", "Beta", "0.2.0", b"beta"),
        ]);
        let old = Pack::read(&old).unwrap();
        apply(
            &old,
            &plan(&old.plugins, &BTreeMap::new(), |_| true),
            &layout,
        );

        let new = made_of(&[
            ("a", "Alpha", "0.1.1", b"new alpha"),
            ("b", "Beta", "0.2.0", b"beta"),
        ]);
        let new = Pack::read(&new).unwrap();
        let steps = plan(&new.plugins, &installed(&layout, &new.plugins), |id| {
            id == "a"
        });
        let outcomes = apply(&new, &steps, &layout);
        assert_eq!(
            outcomes,
            [
                ("a".to_string(), Outcome::Updated),
                ("b".to_string(), Outcome::Removed)
            ]
        );
        assert_eq!(fs::read(inner(&layout, "Alpha")).unwrap(), b"new alpha");
        assert!(!layout.vst3.join("Beta.vst3").exists());
        assert!(!layout.clap.join("Beta.clap").exists());
        let now = installed(&layout, &new.plugins);
        assert_eq!(now.len(), 1);
        assert_eq!(now["a"], "0.1.1");
    }

    #[test]
    fn files_put_there_by_hand_are_seen_and_a_record_with_no_files_is_not_believed() {
        let scratch = Scratch::new("by-hand");
        let layout = Layout::user(&scratch.0);
        let bytes = made_of(&[
            ("a", "Alpha", "0.1.0", b"alpha"),
            ("b", "Beta", "0.2.0", b"beta"),
        ]);
        let pack = Pack::read(&bytes).unwrap();
        fs::create_dir_all(&layout.clap).unwrap();
        fs::write(layout.clap.join("Alpha.clap"), b"a build").unwrap();
        record(&layout, &[("b".to_string(), "0.2.0".to_string())].into()).unwrap();
        let now = installed(&layout, &pack.plugins);
        assert_eq!(now.get("a").map(String::as_str), Some(""));
        assert!(!now.contains_key("b"));
    }

    #[test]
    fn a_broken_library_fails_that_plugin_alone_and_leaves_what_was_there() {
        let scratch = Scratch::new("broken");
        let layout = Layout::user(&scratch.0);
        let old = made_of(&[("a", "Alpha", "0.1.0", b"old alpha")]);
        let old = Pack::read(&old).unwrap();
        apply(
            &old,
            &plan(&old.plugins, &BTreeMap::new(), |_| true),
            &layout,
        );

        let mut bytes = made_of(&[
            ("a", "Alpha", "0.1.1", &[5u8; 4000]),
            ("b", "Beta", "0.2.0", b"beta is whole"),
        ]);
        // Spoil Alpha's library, which lies first after the index.
        let index_len = u32::from_le_bytes([bytes[8], bytes[9], bytes[10], bytes[11]]) as usize;
        bytes[12 + index_len + 3] ^= 0x5A;
        let new = Pack::read(&bytes).unwrap();
        let steps = plan(&new.plugins, &installed(&layout, &new.plugins), |_| true);
        let outcomes = apply(&new, &steps, &layout);
        assert!(matches!(&outcomes[0].1, Outcome::Failed(why) if why.contains("Alpha")));
        assert_eq!(outcomes[1].1, Outcome::Installed);
        assert_eq!(fs::read(inner(&layout, "Alpha")).unwrap(), b"old alpha");
        assert_eq!(installed(&layout, &new.plugins)["a"], "0.1.0");
    }
}
