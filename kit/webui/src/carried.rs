//! What a preset carries beside its settings, found where it is kept
//! (`docs/decisions/0023`). A page says which preset, and what is in it
//! goes from the file to the plugin's side without passing through the
//! page: it can be long, and the page has no use for it.

use crate::{listed, presets, songs};
use kit::state::Adopt;
use kit::{Parts, Spec};
use serde_json::Value;
use std::path::PathBuf;

/// Where a plugin's presets are, of each kind there is.
pub struct Shelves {
    pub own: Option<PathBuf>,
    pub songs: Option<PathBuf>,
    pub host: Option<PathBuf>,
    pub spec: Spec,
    pub adopt: Adopt,
}

impl Shelves {
    /// For whoever is running this.
    pub fn installed(spec: Spec, adopt: Adopt) -> Self {
        Self {
            own: presets::dir(&spec),
            songs: songs::dir(),
            host: listed::dir(&spec),
            spec,
            adopt,
        }
    }

    /// What the preset a page means carries: `{own}` by its name, or
    /// `{song}` or `{host}` by its place there. `None` where there is
    /// no such preset, or it carries nothing.
    pub fn parts(&self, from: &Value) -> Option<Parts> {
        let said = |kind: &str| from.get(kind).and_then(Value::as_str);
        let (spec, adopt) = (&self.spec, self.adopt);
        if let Some(name) = said("own") {
            return presets::parts_of(spec, self.own.as_deref()?, name);
        }
        if let Some(id) = said("song") {
            return songs::parts_at(self.songs.as_deref()?, id, spec, adopt);
        }
        listed::parts_at(self.host.as_deref()?, said("host")?, spec, adopt)
    }
}

/// Which preset `text` asks to have its parts given to the plugin, if
/// that is what it asks.
pub fn asked(text: &str) -> Option<Value> {
    let msg: Value = serde_json::from_str(text).ok()?;
    (msg.get("type")? == "preset-give").then(|| msg["from"].clone())
}

/// What a page is told where it cannot be done.
pub const REFUSED: &str = r#"{"type":"preset-refused"}"#;

#[cfg(test)]
mod tests {
    use super::*;
    use crate::listed::Shown;
    use crate::songs::tests::{THING, desk, moment, scratch};
    use kit::Carries;
    use serde_json::json;
    use std::fs;

    const PATTERNED: Spec = Spec {
        carries: Some(Carries {
            takes: |name, _| name == "pattern",
            words: |_| "A pattern".into(),
        }),
        ..THING
    };

    fn pattern(bytes: &[u8]) -> Parts {
        let mut parts = Parts::new();
        parts.put("pattern", bytes);
        parts
    }

    // Each kind of preset with a pattern of its own in it.
    fn shelves(name: &str) -> (PathBuf, Shelves) {
        let all = scratch(&format!("carried-{name}"));
        let [own, songs, host] = ["own", "songs", "host"].map(|of| all.join(of));
        let mine = pattern(b"mine");
        presets::save(&PATTERNED, &own, "Warm", &json!({}), Some(&mine)).unwrap();
        let mut moment = moment("Slow Water", "Bass", 0.5);
        let mut parts = pattern(b"song");
        parts.put("learned", b"of that song");
        moment.state = kit::state::encode_whole(&PATTERNED, &[0.5, 1.0], &[], &[], &parts);
        let mut desk = desk(&songs);
        desk.at_with(PATTERNED);
        desk.keep(1, &moment);
        let (own_dir, root) = (Some(own.as_path()), Some(songs.as_path()));
        listed::sync(&host, own_dir, root, Shown::Songs, &PATTERNED, |_| None);
        let shelves = Shelves {
            own: Some(own),
            songs: Some(songs),
            host: Some(host),
            spec: PATTERNED,
            adopt: |_| None,
        };
        (all, shelves)
    }

    #[test]
    fn what_each_kind_of_preset_carries_is_found_by_what_a_page_calls_it() {
        let (all, shelves) = shelves("found");
        let cases: [(Value, Option<&[u8]>); 8] = [
            (json!({ "own": "Warm" }), Some(b"mine")),
            (
                json!({ "song": "Slow Water/Bass/Thing.vstpreset" }),
                Some(b"song"),
            ),
            (json!({ "host": "Mine/Warm.vstpreset" }), Some(b"mine")),
            (
                json!({ "host": "Songs/Slow Water/Bass, Slow Water.vstpreset" }),
                Some(b"song"),
            ),
            (json!({ "own": "Cold" }), None),
            (json!({ "song": "../own/Warm.json" }), None),
            (json!({ "host": "../own/Warm.json" }), None),
            (json!({}), None),
        ];
        for (from, want) in cases {
            assert_eq!(shelves.parts(&from), want.map(pattern), "{from}");
        }
        let _ = fs::remove_dir_all(&all);
    }

    #[test]
    fn a_page_is_told_what_is_in_each_and_what_is_the_same_as_another() {
        let (all, shelves) = shelves("told");
        let song = &songs::list(shelves.songs.as_deref().unwrap(), &PATTERNED, |_| None)[0];
        assert_eq!(song["holds"], "A pattern");
        let moved = song["moved"].as_str().unwrap();
        assert!(moved.starts_with("A pattern. Drive"), "{moved}");
        // To another plugin it is only that there is more to it, which
        // is what keeps it from being tidied as one nothing was moved in.
        let other = Spec {
            info: &crate::songs::tests::OTHER,
            ..THING
        };
        let seen = &songs::list(shelves.songs.as_deref().unwrap(), &other, |_| None)[0];
        assert_eq!(seen["more"], song["more"]);
        assert_eq!((seen.get("holds"), &seen["moved"]), (None, &song["moved"]));
        let own = &presets::list(&PATTERNED, shelves.own.as_deref().unwrap())[0];
        assert_ne!(own["more"], song["more"]);
        let _ = fs::remove_dir_all(&all);
    }

    #[test]
    fn a_page_asks_for_it_in_one_way_only() {
        let ask = r#"{"type":"preset-give","from":{"own":"Warm"}}"#;
        assert_eq!(asked(ask), Some(json!({ "own": "Warm" })));
        for not in ["", "{}", r#"{"type":"preset-save"}"#, "7"] {
            assert_eq!(asked(not), None, "{not}");
        }
    }
}
