//! What a chain is made of, as the plugin at its head keeps it with
//! the project (`kit.chain`) and as a capture has it. Kit Send writes
//! one and Kit Introspect reads it. The words are JSON, and whoever
//! reads them passes over what it does not know, so another plugin may
//! say more.

use serde_json::{Value, json};

/// The most steps one is read with, and the most words in one of them.
pub const STEPS: usize = 32;
const WORDS: usize = 8_000;
/// The most pictures of one step.
pub const PICTURES: usize = 4;

/// One of our plugins, as a project remembers it.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Ours {
    /// The number it is known by. Two may hold one, a track having
    /// been copied: then what it was called tells them apart.
    pub id: u64,
    /// The number of the instance itself, which holds only until the
    /// host is shut: nought for not known.
    pub uid: u64,
    pub plugin: String,
    pub track: String,
    pub called: String,
}

/// Anything else, as a person describes it, or as one of ours that
/// holds it does.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Other {
    /// The number it can be looked at by where it is held, and nought
    /// where it is not (`kit::look::Guest`).
    pub uid: u64,
    /// The one its holder keeps it under with the project.
    pub key: u64,
    pub name: String,
    pub maker: String,
    pub version: String,
    /// How it is set, a line to a setting: `Attack: 10 ms`.
    pub settings: String,
    pub notes: String,
    /// The names of pictures of it (`pictures`).
    pub pictures: Vec<String>,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Step {
    Ours(Ours),
    Other(Other),
    /// What this was built too early to know, as it was written: the
    /// steps of any lanes it holds are still to be had.
    More(Value),
}

/// Where a chain ends.
#[derive(Debug, Clone, Default, PartialEq)]
pub enum End {
    /// Where whoever is looking stands.
    #[default]
    Here,
    /// In the plugin that says what the chain is, which holds it.
    Itself,
    /// At what comes out of another of ours.
    Ours(Ours),
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Chain {
    pub steps: Vec<Step>,
    /// Where it says it ends, if it does.
    pub end: Option<End>,
}

fn words(value: &Value, key: &str) -> String {
    let text = value.get(key).and_then(Value::as_str).unwrap_or("");
    let end = (0..=text.len().min(WORDS))
        .rev()
        .find(|n| text.is_char_boundary(*n))
        .unwrap_or(0);
    text[..end].to_string()
}

// Numbers are kept as text: a page's own are not exact enough.
fn number(value: &Value, key: &str) -> u64 {
    match value.get(key) {
        Some(Value::String(text)) => text.parse().unwrap_or(0),
        Some(other) => other.as_u64().unwrap_or(0),
        None => 0,
    }
}

impl Ours {
    pub fn read(value: &Value) -> Self {
        Self {
            id: number(value, "id"),
            uid: number(value, "uid"),
            plugin: words(value, "plugin"),
            track: words(value, "track"),
            called: words(value, "called"),
        }
    }

    pub fn write(&self) -> Value {
        json!({
            "kind": "ours",
            "id": self.id.to_string(),
            "uid": self.uid.to_string(),
            "plugin": self.plugin,
            "track": self.track,
            "called": self.called,
        })
    }

    /// What it goes by: a name of its own, or its plugin and its track.
    pub fn label(&self) -> String {
        match (self.called.as_str(), self.track.as_str()) {
            ("", "") => self.plugin.clone(),
            ("", track) => format!("{} on {track}", self.plugin),
            (called, _) => called.to_string(),
        }
    }
}

/// Whether `name` is one a picture may have: letters, digits and one
/// ending, so that no name leads out of the folder they are kept in.
pub fn is_picture(name: &str) -> bool {
    let Some((stem, kind)) = name.split_once('.') else {
        return false;
    };
    (1..=64).contains(&stem.len())
        && stem.bytes().all(|b| b.is_ascii_alphanumeric())
        && ["png", "jpg"].contains(&kind)
}

impl Step {
    pub fn read(value: &Value) -> Option<Self> {
        match value.get("kind").and_then(Value::as_str)? {
            "ours" => Some(Self::Ours(Ours::read(value))),
            // More than one is held in is no chain of anybody's.
            _ if value.to_string().len() > WORDS => None,
            "other" => Some(Self::Other(Other {
                uid: number(value, "uid"),
                key: number(value, "key"),
                name: words(value, "name"),
                maker: words(value, "maker"),
                version: words(value, "version"),
                settings: words(value, "settings"),
                notes: words(value, "notes"),
                pictures: value
                    .get("pictures")
                    .and_then(Value::as_array)
                    .into_iter()
                    .flatten()
                    .filter_map(Value::as_str)
                    .filter(|name| is_picture(name))
                    .take(PICTURES)
                    .map(str::to_string)
                    .collect(),
            })),
            _ => Some(Self::More(value.clone())),
        }
    }

    pub fn write(&self) -> Value {
        match self {
            Self::Ours(ours) => ours.write(),
            Self::Other(other) => {
                let mut out = json!({
                    "kind": "other",
                    "name": other.name,
                    "maker": other.maker,
                    "version": other.version,
                    "settings": other.settings,
                    "notes": other.notes,
                    "pictures": other.pictures,
                });
                // Of one that is held, and never of one described.
                if other.uid != 0 {
                    out["uid"] = json!(other.uid.to_string());
                    out["key"] = json!(other.key);
                }
                out
            }
            Self::More(value) => value.clone(),
        }
    }

    pub fn label(&self) -> String {
        match self {
            Self::Ours(ours) => ours.label(),
            Self::Other(other) if other.name.is_empty() => "Something else".into(),
            Self::Other(other) => other.name.clone(),
            Self::More(value) => match words(value, "name") {
                name if name.is_empty() => "Something else".into(),
                name => name,
            },
        }
    }

    // It, or the steps of its lanes, one lane after another.
    fn laid(&self, deep: usize, out: &mut Vec<Self>) {
        let lanes = match self {
            Self::More(value) if deep > 0 => value.get("lanes").and_then(Value::as_array),
            _ => None,
        };
        let Some(lanes) = lanes else {
            return out.push(self.clone());
        };
        let steps = lanes
            .iter()
            .filter_map(|lane| lane.get("steps")?.as_array())
            .flatten();
        steps
            .filter_map(Self::read)
            .for_each(|step| step.laid(deep - 1, out));
    }
}

impl Other {
    /// Its settings, each a name and a value: a line with no colon is
    /// all name.
    pub fn set(&self) -> Vec<(String, String)> {
        self.settings
            .lines()
            .map(str::trim)
            .filter(|line| !line.is_empty())
            .map(|line| match line.split_once(':') {
                Some((name, value)) => (name.trim().into(), value.trim().into()),
                None => (line.into(), String::new()),
            })
            .collect()
    }
}

impl Chain {
    pub fn read(value: &Value) -> Self {
        let steps = value.get("steps").and_then(Value::as_array);
        let end = value.get("end");
        Self {
            steps: steps
                .into_iter()
                .flatten()
                .filter_map(Step::read)
                .take(STEPS)
                .collect(),
            end: match end.and_then(|end| end.get("kind")).and_then(Value::as_str) {
                Some("itself") => Some(End::Itself),
                Some("ours") => Some(End::Ours(Ours::read(end.unwrap_or(&Value::Null)))),
                Some("here") => Some(End::Here),
                _ => None,
            },
        }
    }

    /// Where it ends: one that does not say, and is not told by a
    /// sender, is held whole by the plugin that tells it.
    pub fn ends(&self, by_a_sender: bool) -> End {
        self.end.clone().unwrap_or(match by_a_sender {
            true => End::Here,
            false => End::Itself,
        })
    }

    /// Its steps in one row, those of lanes one lane after another.
    pub fn laid_out(&self) -> Vec<Step> {
        let mut out = Vec::new();
        self.steps.iter().for_each(|step| step.laid(4, &mut out));
        out.truncate(STEPS);
        out
    }

    pub fn parse(text: &str) -> Self {
        Self::read(&serde_json::from_str(text).unwrap_or(Value::Null))
    }

    pub fn write(&self) -> Value {
        let mut out = json!({
            "form": 1,
            "steps": self.steps.iter().map(Step::write).collect::<Vec<_>>(),
        });
        if let Some(end) = &self.end {
            out["end"] = match end {
                End::Here => json!({ "kind": "here" }),
                End::Itself => json!({ "kind": "itself" }),
                End::Ours(ours) => ours.write(),
            };
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn kick() -> Ours {
        Ours {
            id: 4_503_599_627_370_495,
            uid: 7,
            plugin: "Undertow".into(),
            track: "Bass".into(),
            called: String::new(),
        }
    }

    #[test]
    fn a_chain_is_read_as_it_was_written() {
        let chain = Chain {
            steps: vec![
                Step::Ours(kick()),
                Step::Other(Other {
                    name: "An old compressor".into(),
                    maker: "Someone".into(),
                    version: "2".into(),
                    settings: "Ratio: 4:1\n\n Attack : 10 ms\nHard knee".into(),
                    notes: "Left of the EQ".into(),
                    pictures: vec!["a1b2.png".into()],
                    ..Other::default()
                }),
                Step::Other(Other {
                    uid: 4_503_599_627_370_493,
                    key: 3,
                    name: "One that is held".into(),
                    ..Other::default()
                }),
            ],
            end: Some(End::Ours(kick())),
        };
        assert_eq!(Chain::parse(&chain.write().to_string()), chain);
        let Step::Other(other) = &chain.steps[1] else {
            panic!("the second");
        };
        let set: Vec<_> = other.set();
        assert_eq!(set[0], ("Ratio".into(), "4:1".into()));
        assert_eq!(set[1], ("Attack".into(), "10 ms".into()));
        assert_eq!(set[2], ("Hard knee".into(), String::new()));
        assert_eq!(chain.steps[0].label(), "Undertow on Bass");
    }

    #[test]
    fn what_it_does_not_know_does_no_harm() {
        for (text, steps, end) in [
            ("", 0, None),
            ("[1]", 0, None),
            (
                r#"{"end":{"kind":"itself"},"lanes":2}"#,
                0,
                Some(End::Itself),
            ),
            (r#"{"end":{"kind":"moon"}}"#, 0, None),
            (r#"{"steps":[{"name":"no kind"}, 3]}"#, 0, None),
            (r#"{"steps":[{"kind":"other","more":1}]}"#, 1, None),
        ] {
            let chain = Chain::parse(text);
            assert_eq!((chain.steps.len(), chain.end), (steps, end), "{text}");
        }
        assert_eq!(Chain::default().ends(true), End::Here);
        assert_eq!(Chain::default().ends(false), End::Itself);
    }

    #[test]
    fn the_steps_of_lanes_are_not_lost() {
        let text = r#"{"form":1,"live":true,"steps":[
            {"kind":"ours","plugin":"Undertow","uid":"811","id":"52","on":true},
            {"kind":"split","name":"By pitch","at":[150],"lanes":[
                {"name":"Lows","steps":[{"kind":"other","name":"A"}]},
                {"name":"The rest","steps":[
                    {"kind":"other","name":"B"},{"kind":"hologram","name":"C"}]}]},
            {"kind":"other","name":"D"}]}"#;
        let chain = Chain::parse(text);
        assert_eq!(chain.steps.len(), 3);
        assert_eq!(chain.steps[1].label(), "By pitch");
        let names: Vec<String> = chain.laid_out().iter().map(Step::label).collect();
        assert_eq!(names, ["Undertow", "A", "B", "C", "D"]);
        assert_eq!(Chain::parse(&chain.write().to_string()), chain);
    }

    #[test]
    fn no_name_of_a_picture_leads_out_of_its_folder() {
        for (name, is) in [
            ("a1b2.png", true),
            ("A1.jpg", true),
            ("../a.png", false),
            ("a/b.png", false),
            ("a.b.png", false),
            (".png", false),
            ("a.exe", false),
            ("a", false),
        ] {
            assert_eq!(is_picture(name), is, "{name}");
        }
    }
}
