//! A capture: everything there was to see at one moment, as a folder
//! of plain files a person can read and a program can act on
//! (`docs/captures.md`). `capture.json` says it all, `summary.md` says
//! the most of it in words, and beside them lie the sound that went in
//! and came out, what each of our plugins would save, and pictures of
//! anyone else's.

use kit_probe::wav;
use serde_json::Value;
use std::io;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

pub const SCHEMA: &str = "dap-capture-1";
/// The folder they go in, under `kit::defaults::home`.
pub const FOLDER: &str = "Captures";

/// A time as people and programs both read it, in UTC.
pub fn stamp(at: SystemTime) -> String {
    let seconds = at.duration_since(UNIX_EPOCH).map_or(0, |d| d.as_secs());
    let (days, rest) = (seconds / 86_400, seconds % 86_400);
    // Counted in years that begin in March, so that a leap day is the
    // last of one.
    let z = days + 719_468;
    let era = z / 146_097;
    let day_of_era = z % 146_097;
    let year = (day_of_era - day_of_era / 1460 + day_of_era / 36_524 - day_of_era / 146_096) / 365;
    let day_of_year = day_of_era - (365 * year + year / 4 - year / 100);
    let month = (5 * day_of_year + 2) / 153;
    let day = day_of_year - (153 * month + 2) / 5 + 1;
    let month = if month < 10 { month + 3 } else { month - 9 };
    let year = year + era * 400 + u64::from(month <= 2);
    format!(
        "{year:04}-{month:02}-{day:02}T{:02}:{:02}:{:02}Z",
        rest / 3600,
        rest / 60 % 60,
        rest % 60
    )
}

/// Words as part of a file's name: what a file system might object to
/// left out.
pub fn plain(words: &str) -> String {
    let kept: String = words
        .chars()
        .map(|c| match c {
            c if c.is_ascii_alphanumeric() => c.to_ascii_lowercase(),
            _ => '-',
        })
        .collect();
    let parts: Vec<&str> = kept.split('-').filter(|part| !part.is_empty()).collect();
    parts.join("-").chars().take(48).collect()
}

/// One of ours, and what it would save.
pub struct State {
    pub file: String,
    pub bytes: Vec<u8>,
}

/// All that goes in one.
pub struct Capture {
    pub said: Value,
    pub summary: String,
    pub rate: u32,
    /// In left and right, then out.
    pub sound: [Vec<f32>; 4],
    pub states: Vec<State>,
    /// Where each picture is now.
    pub pictures: Vec<PathBuf>,
}

impl Capture {
    /// Writes it as a folder of its own in `home`, and gives back
    /// which. It is written under another name and only then given its
    /// own, so whatever finds one finds the whole of it.
    pub fn write(&self, home: &Path, name: &str) -> io::Result<PathBuf> {
        let all = home.join(FOLDER);
        std::fs::create_dir_all(&all)?;
        let free = (1..1000)
            .map(|n| match n {
                1 => all.join(name),
                n => all.join(format!("{name}-{n}")),
            })
            .find(|dir| !dir.exists())
            .ok_or(io::ErrorKind::AlreadyExists)?;
        let making = all.join(format!(".{name}.part"));
        if making.exists() {
            std::fs::remove_dir_all(&making)?;
        }
        std::fs::create_dir_all(&making)?;
        let put = |file: &str, bytes: &[u8]| std::fs::write(making.join(file), bytes);
        let text = serde_json::to_string_pretty(&self.said).map_err(io::Error::other)?;
        put("capture.json", text.as_bytes())?;
        put("summary.md", self.summary.as_bytes())?;
        if !self.sound[0].is_empty() {
            let [l, r, ol, or] = &self.sound;
            for (file, two) in [("before.wav", [l, r]), ("after.wav", [ol, or])] {
                wav::write(&making.join(file), self.rate, &two.map(Vec::clone))?;
            }
        }
        for state in &self.states {
            put(&state.file, &state.bytes)?;
        }
        for picture in &self.pictures {
            if let Some(name) = picture.file_name().filter(|_| picture.exists()) {
                std::fs::copy(picture, making.join(name))?;
            }
        }
        std::fs::rename(&making, &free)?;
        Ok(free)
    }
}

fn number(value: &Value, places: usize) -> String {
    value
        .as_f64()
        .map_or("?".into(), |x| format!("{x:.places$}"))
}

/// The most of it in words, from what `capture.json` says.
pub fn summary(said: &Value) -> String {
    let words = |value: &Value| value.as_str().unwrap_or("").to_string();
    let what = &said["what"];
    let mut out = vec![
        format!("# {}", words(&what["label"])),
        String::new(),
        format!(
            "Captured {} with {} {}, at {} Hz.",
            words(&said["made"]),
            words(&said["by"]["plugin"]),
            words(&said["by"]["version"]),
            number(&said["rate"], 0)
        ),
    ];
    let mut section = |title: &str, lines: Vec<String>| {
        if !lines.is_empty() {
            out.extend([String::new(), format!("## {title}"), String::new()]);
            out.extend(lines);
        }
    };
    let note = words(&said["note"]);
    if !note.is_empty() {
        section("What was said of it", vec![note]);
    }
    let list = |value: &Value| value.as_array().cloned().unwrap_or_default();
    section(
        "Found",
        list(&said["found"])
            .iter()
            .map(|found| {
                let wrong = if found["wrong"] == true {
                    "Wrong: "
                } else {
                    ""
                };
                format!(
                    "- {wrong}{} (`{}`)",
                    words(&found["said"]),
                    words(&found["kind"])
                )
            })
            .collect(),
    );
    section(
        "The chain",
        list(&said["chain"]["steps"])
            .iter()
            .enumerate()
            .map(|(i, step)| {
                let more = list(&step["settings"])
                    .iter()
                    .filter(|set| set["moved"] == true || step["kind"] == "other")
                    .map(|set| format!("{} {}", words(&set["title"]), words(&set["text"])))
                    .collect::<Vec<_>>()
                    .join(", ");
                let more = match more.is_empty() {
                    true => String::new(),
                    false => format!(": {more}"),
                };
                format!("{}. {}{more}", i + 1, words(&step["label"]))
            })
            .collect(),
    );
    section(
        "Settings away from where they start",
        list(&what["settings"])
            .iter()
            .filter(|set| set["moved"] == true)
            .map(|set| {
                format!(
                    "- {}: {} (`{}`)",
                    words(&set["title"]),
                    words(&set["text"]),
                    words(&set["key"])
                )
            })
            .collect(),
    );
    let host = &said["host"];
    let record = kit::Record::read(host["record"].as_str().unwrap_or(""));
    section(
        "What the host asked of it, the latest last",
        record
            .iter()
            .flat_map(|record| {
                let from = record.calls.len().saturating_sub(12);
                let who = match record.host.is_empty() {
                    true => "A host that gives no name".into(),
                    false => record.host.clone(),
                };
                let latest = record.calls[from..].iter();
                std::iter::once(format!("{who}, as a {}:", record.format))
                    .chain([String::new()])
                    .chain(latest.map(|called| format!("- {}", crate::asked::words(called))))
            })
            .collect(),
    );
    let live = &said["live"];
    if live.is_object() {
        section(
            "The music",
            vec![
                format!(
                    "- Loudness: {} LUFS in, {} LUFS out",
                    number(&live["loudness"][0], 1),
                    number(&live["loudness"][1], 1)
                ),
                format!(
                    "- True peak: {} dB in, {} dB out",
                    number(&live["true_peaks"][0], 1),
                    number(&live["true_peaks"][1], 1)
                ),
            ],
        );
    }
    let test = &said["test"];
    if test.is_object() {
        let mut lines = vec![format!(
            "- Tested at {} dB{}",
            number(&test["level_db"], 0),
            if test["aloud"] == true {
                ", out loud"
            } else {
                ", on a copy"
            }
        )];
        lines.extend(list(&test["tones"]).iter().map(|tone| {
            format!(
                "- {} Hz: {} dB, harmonics {} dB, folded back {} dB",
                number(&tone["hz"], 0),
                number(&tone["gain_db"], 1),
                number(&tone["harmonics_db"], 0),
                number(&tone["folded_db"], 0)
            )
        }));
        section("The tests", lines);
    }
    section(
        "What was moved",
        list(&said["moves"])
            .iter()
            .map(|moved| {
                format!(
                    "- {}, {}: {} to {}. {}",
                    words(&moved["who"]),
                    words(&moved["title"]),
                    words(&moved["from_text"]),
                    words(&moved["to_text"]),
                    words(&moved["did"]["said"])
                )
                .trim_end()
                .to_string()
            })
            .collect(),
    );
    out.push(String::new());
    out.join("\n")
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    use std::time::Duration;

    #[test]
    fn a_time_is_written_as_the_calendar_has_it() {
        for (seconds, said) in [
            (0, "1970-01-01T00:00:00Z"),
            (951_782_400, "2000-02-29T00:00:00Z"),
            (1_798_188_044, "2026-12-25T08:40:44Z"),
            (4_107_542_399, "2100-02-28T23:59:59Z"),
        ] {
            assert_eq!(stamp(UNIX_EPOCH + Duration::from_secs(seconds)), said);
        }
    }

    #[test]
    fn a_name_is_made_of_what_any_file_may_have() {
        for (words, name) in [
            ("Undertow on Bass", "undertow-on-bass"),
            ("../..\\x: <y>", "x-y"),
            ("  ", ""),
        ] {
            assert_eq!(plain(words), name);
        }
    }

    #[test]
    fn a_capture_is_whole_once_it_can_be_found_and_never_written_over() {
        let home = std::env::temp_dir().join(format!("dap-captures-{}", std::process::id()));
        let capture = Capture {
            said: json!({ "schema": SCHEMA }),
            summary: "# It\n".into(),
            rate: 48_000,
            sound: std::array::from_fn(|k| vec![k as f32 * 0.1; 32]),
            states: vec![State {
                file: "1-undertow.state".into(),
                bytes: vec![1, 2, 3],
            }],
            pictures: vec![home.join("nowhere.png")],
        };
        let one = capture.write(&home, "it").unwrap();
        let other = capture.write(&home, "it").unwrap();
        assert_ne!(one, other);
        let (rate, after) = wav::read(&one.join("after.wav")).unwrap();
        assert_eq!((rate, after[1][0]), (48_000, 0.3));
        assert_eq!(
            std::fs::read(one.join("1-undertow.state")).unwrap(),
            [1, 2, 3]
        );
        let left: Vec<_> = std::fs::read_dir(home.join(FOLDER)).unwrap().collect();
        assert_eq!(left.len(), 2, "nothing half made is left");
        std::fs::remove_dir_all(home).unwrap();
    }

    #[test]
    fn the_summary_says_what_a_person_would_look_for() {
        let said = json!({
            "made": "2026-12-25T08:40:44Z", "rate": 48000, "note": "Pumps on the kick",
            "by": { "plugin": "Kit Introspect", "version": "0.1.0" },
            "what": { "label": "Undertow on Bass", "settings": [
                { "key": "drive", "title": "Drive", "text": "12.0 dB", "moved": true },
                { "key": "mix", "title": "Mix", "text": "100%", "moved": false }
            ] },
            "found": [{ "kind": "standing", "wrong": true, "said": "It stands off nought" }],
            "moves": [{ "who": "Undertow", "title": "Drive", "from_text": "0 dB",
                "to_text": "12.0 dB", "did": { "said": "6.0 dB louder" } }]
        });
        let text = summary(&said);
        for line in [
            "# Undertow on Bass",
            "Pumps on the kick",
            "- Wrong: It stands off nought (`standing`)",
            "- Drive: 12.0 dB (`drive`)",
            "- Undertow, Drive: 0 dB to 12.0 dB. 6.0 dB louder",
        ] {
            assert!(text.lines().any(|l| l == line), "{line}\n{text}");
        }
        assert!(!text.contains("Mix"), "{text}");
    }
}
