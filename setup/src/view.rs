//! What the window is told, and what it tells: every word a person
//! reads in the list is written here, once, so the page only draws.

use crate::install::{Layout, Outcome};
use crate::pack::Pack;
use crate::plan::{self, Step, Will};
use serde_json::{Value, json};
use std::collections::BTreeMap;

/// What is ticked when the window opens. On a machine with none of
/// them, everything: that is what a first run is for. Otherwise what
/// is there, so opening the setup to update never installs a plugin
/// nobody asked for.
pub fn ticked_at_first(pack: &Pack, installed: &BTreeMap<String, String>) -> Vec<String> {
    pack.plugins
        .iter()
        .filter(|plugin| installed.is_empty() || installed.contains_key(&plugin.id))
        .map(|plugin| plugin.id.clone())
        .collect()
}

fn row(pack: &Pack, step: &Step, ticked: bool) -> Value {
    let plugin = pack.find(&step.id).expect("a step is for a carried plugin");
    let carried = &plugin.version;
    // The version shown, what will happen, and whether it is a thing
    // to be warned of.
    let (version, will, alarm) = match &step.will {
        Will::Install => (carried.clone(), "Will install", false),
        Will::Update { from } if from.is_empty() => (carried.clone(), "Will update", false),
        Will::Update { from } => (format!("{from} to {carried}"), "Will update", false),
        Will::Keep => (carried.clone(), "Up to date", false),
        Will::Newer { has } => (has.clone(), "Newer than this setup", false),
        Will::Remove { had } if had.is_empty() => (carried.clone(), "Will be removed", true),
        Will::Remove { had } => (had.clone(), "Will be removed", true),
        Will::Nothing => (carried.clone(), "Not installed", false),
    };
    json!({
        "id": plugin.id, "name": plugin.name, "about": plugin.about,
        "ticked": ticked, "version": version, "will": will, "alarm": alarm,
    })
}

/// The list as the window shows it for these ticks.
pub fn state(
    pack: &Pack,
    installed: &BTreeMap<String, String>,
    ticked: &[String],
    system: bool,
    layout: &Layout,
) -> Value {
    let is_ticked = |id: &str| ticked.iter().any(|one| one == id);
    let steps = plan::plan(&pack.plugins, installed, is_ticked);
    json!({
        "made": pack.made,
        "rows": steps.iter().map(|step| row(pack, step, is_ticked(&step.id))).collect::<Vec<_>>(),
        // What the button says, or nothing when there is nothing to do.
        "button": plan::says(&steps),
        "system": system,
        "folders": { "vst3": layout.vst3, "clap": layout.clap },
    })
}

/// What a run did, for the window's last screen.
pub fn done(pack: &Pack, outcomes: &[(String, Outcome)], layout: &Layout) -> Value {
    let failed = outcomes
        .iter()
        .filter(|(_, outcome)| matches!(outcome, Outcome::Failed(_)))
        .count();
    let rows: Vec<Value> = outcomes
        .iter()
        .filter(|(_, outcome)| *outcome != Outcome::Left)
        .map(|(id, outcome)| {
            let plugin = pack.find(id);
            let name = plugin.map_or("Setup", |plugin| plugin.name.as_str());
            let version = plugin.map_or("", |plugin| plugin.version.as_str());
            let (said, why) = match outcome {
                Outcome::Installed => (format!("Installed {version}"), None),
                Outcome::Updated => (format!("Updated to {version}"), None),
                Outcome::Removed => ("Removed".to_string(), None),
                Outcome::Failed(why) => ("Not done".to_string(), Some(why.clone())),
                Outcome::Left => unreachable!("left out above"),
            };
            json!({ "name": name, "said": said, "why": why })
        })
        .collect();
    let title = match failed {
        0 => "Done".to_string(),
        1 => "Done, with one left over".to_string(),
        n => format!("Done, with {n} left over"),
    };
    json!({
        "title": title,
        "rows": rows,
        "folders": { "vst3": layout.vst3, "clap": layout.clap },
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pack::made_of;
    use std::path::Path;

    fn pack_bytes() -> Vec<u8> {
        made_of(&[
            ("a", "Alpha", "0.2.0", b"alpha"),
            ("b", "Beta", "0.3.0", b"beta"),
            ("c", "Gamma", "0.1.0", b"gamma"),
        ])
    }

    #[test]
    fn a_first_run_ticks_everything_and_a_later_one_only_what_is_there() {
        let bytes = pack_bytes();
        let pack = Pack::read(&bytes).unwrap();
        assert_eq!(ticked_at_first(&pack, &BTreeMap::new()), ["a", "b", "c"]);
        let installed = [("b".to_string(), "0.2.9".to_string())].into();
        assert_eq!(ticked_at_first(&pack, &installed), ["b"]);
    }

    #[test]
    fn the_list_says_what_will_happen_to_each_plugin_and_on_the_button() {
        let bytes = pack_bytes();
        let pack = Pack::read(&bytes).unwrap();
        let layout = Layout::user(Path::new("/local"));
        let installed: BTreeMap<String, String> = [("b", "0.2.9"), ("c", "0.1.0")]
            .map(|(id, v)| (id.to_string(), v.to_string()))
            .into();
        let told = state(&pack, &installed, &["a".into(), "b".into()], false, &layout);
        let rows = told["rows"].as_array().unwrap();
        let read = |i: usize, key: &str| rows[i][key].clone();
        assert_eq!(read(0, "will"), "Will install");
        assert_eq!(read(1, "version"), "0.2.9 to 0.3.0");
        assert_eq!(read(2, "will"), "Will be removed");
        assert_eq!(read(2, "alarm"), true);
        assert_eq!(read(2, "ticked"), false);
        assert_eq!(told["button"], "Install 1, update 1, remove 1");
        assert_eq!(told["made"], "2026-12-03");
        // Nothing to do: the button has no words.
        let all: Vec<String> = vec!["b".into(), "c".into()];
        let installed: BTreeMap<String, String> = [("b", "0.3.0"), ("c", "0.1.0")]
            .map(|(id, v)| (id.to_string(), v.to_string()))
            .into();
        assert!(state(&pack, &installed, &all, true, &layout)["button"].is_null());
    }

    #[test]
    fn the_last_screen_names_what_was_done_and_why_anything_was_not() {
        let bytes = pack_bytes();
        let pack = Pack::read(&bytes).unwrap();
        let layout = Layout::user(Path::new("/local"));
        let outcomes = [
            ("a".to_string(), Outcome::Installed),
            (
                "b".to_string(),
                Outcome::Failed("Beta.clap is in use.".into()),
            ),
            ("c".to_string(), Outcome::Left),
        ];
        let told = done(&pack, &outcomes, &layout);
        assert_eq!(told["title"], "Done, with one left over");
        let rows = told["rows"].as_array().unwrap();
        assert_eq!(rows.len(), 2);
        assert_eq!(rows[0]["said"], "Installed 0.2.0");
        assert_eq!(rows[1]["why"], "Beta.clap is in use.");
        assert_eq!(done(&pack, &outcomes[..1], &layout)["title"], "Done");
    }
}
