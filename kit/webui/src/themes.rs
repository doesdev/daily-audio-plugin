//! A person's own themes (`docs/themes.md`): plain JSON files in a
//! folder beside the choices, each naming colours by the job they do.
//! This reads the folder defensively, since anyone may put anything
//! there: only so many files, each only so large, every colour six
//! hex digits and nothing else, and a theme whose words could not be
//! read on its own ground is refused with the reason said. What comes
//! out is the page's own names with their values, ready to set.
//!
//! Nothing here is asked for when a plugin is made or scanned. The
//! folder is read on the editor's own thread, with the choices.

use crate::presets::file_name;
use serde_json::{Map, Value, json};
use std::path::{Path, PathBuf};

/// The folder's name, beside the choices file.
pub const FOLDER: &str = "themes";
const MOST: usize = 64;
const LARGEST: u64 = 16 * 1024;
const LONGEST_NAME: usize = 32;
// What ours are called: a file cannot take their names.
// "Auto" is the settings' word for following the computer, and "Match"
// was, which editors already out there still say.
const OURS: [&str; 5] = ["light", "dark", "system", "auto", "match"];
// How far apart two colours must be to read one on the other, as the
// usual measure has it: words, and then labels and large marks.
const WORDS: f64 = 4.5;
const MARKS: f64 = 3.0;
const WIDEST_GLOW: f64 = 40.0;

/// Which of ours fills in what a theme does not name.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Base {
    Dark,
    Light,
}

type Rgb = [u8; 3];

// What ours set for the jobs a theme is checked against, which a
// test holds to `look.css`: sheet, ink, soft, glass, the glass's ink.
const DARK: [Rgb; 5] = [
    [0x28, 0x28, 0x2D],
    [0xF4, 0xF4, 0xF6],
    [0xA3, 0xA3, 0xAE],
    [0x17, 0x17, 0x1A],
    [0xF4, 0xF4, 0xF6],
];
const LIGHT: [Rgb; 5] = [
    [0xF6, 0xF6, 0xF8],
    [0x15, 0x15, 0x18],
    [0x5B, 0x5B, 0x66],
    [0x15, 0x15, 0x18],
    [0xF4, 0xF4, 0xF6],
];

// A theme's word for a colour, and the page's names it sets.
const JOBS: [(&str, &[&str]); 15] = [
    ("ground", &["--ground"]),
    ("glass", &["--glass"]),
    ("sheet", &["--sheet"]),
    ("ink", &["--ink"]),
    ("soft", &["--soft"]),
    ("chosen", &["--chosen", "--g-chosen"]),
    ("touch", &["--touch", "--g-touch"]),
    ("live", &["--live"]),
    ("alert", &["--alert"]),
    // The finer ones, for a theme that wants them.
    ("track", &["--track"]),
    ("edge", &["--edge"]),
    ("glass-ink", &["--g-ink"]),
    ("glass-soft", &["--g-soft"]),
    ("glass-line", &["--g-line"]),
    ("glass-pill", &["--g-pill"]),
];

/// One theme, as the page takes it.
#[derive(Debug, Clone, PartialEq)]
pub struct Theme {
    pub name: String,
    pub base: Base,
    /// The page's names and what each is set to, in a fixed order.
    pub vars: Vec<(&'static str, String)>,
    /// Its colours and its glow as its writer put them, for the page to
    /// start from when a person changes it. Nothing for one the product
    /// ships, which is not theirs to change.
    pub made: Value,
}

/// A file that was not taken, and why, in words for its writer.
#[derive(Debug, Clone, PartialEq)]
pub struct Refused {
    pub file: String,
    pub why: String,
}

fn hex(text: &str) -> Option<Rgb> {
    let digits = text.strip_prefix('#')?;
    if digits.len() != 6 || !digits.bytes().all(|b| b.is_ascii_hexdigit()) {
        return None;
    }
    let at = |i: usize| u8::from_str_radix(&digits[i..i + 2], 16).ok();
    Some([at(0)?, at(2)?, at(4)?])
}

fn said([r, g, b]: Rgb) -> String {
    format!("#{r:02X}{g:02X}{b:02X}")
}

// How bright a colour is to the eye, from nothing to one.
fn light(rgb: Rgb) -> f64 {
    let part = |c: u8| {
        let c = f64::from(c) / 255.0;
        if c <= 0.04045 {
            c / 12.92
        } else {
            ((c + 0.055) / 1.055).powf(2.4)
        }
    };
    0.2126 * part(rgb[0]) + 0.7152 * part(rgb[1]) + 0.0722 * part(rgb[2])
}

/// How far apart two colours are to the eye, from 1 (the same) to 21
/// (black on white).
pub fn apart(a: Rgb, b: Rgb) -> f64 {
    let (a, b) = (light(a), light(b));
    (a.max(b) + 0.05) / (a.min(b) + 0.05)
}

// Whichever of two reads better on `ground`, if either reads at all.
fn written_on(ground: Rgb, either: [Rgb; 2]) -> Option<Rgb> {
    let best = match apart(ground, either[0]) >= apart(ground, either[1]) {
        true => either[0],
        false => either[1],
    };
    (apart(ground, best) >= MARKS).then_some(best)
}

fn named(name: &str) -> bool {
    (1..=LONGEST_NAME).contains(&name.chars().count())
        && !name.chars().any(char::is_control)
        && name.trim() == name
        && !OURS.contains(&name.to_lowercase().as_str())
}

fn glow(all: &Map<String, Value>, chosen: Rgb) -> Result<Option<String>, String> {
    let Some(glow) = all.get("glow") else {
        return Ok(None);
    };
    let glow = glow
        .as_object()
        .ok_or("\"glow\" is not a size and a strength")?;
    if let Some(odd) = glow
        .keys()
        .find(|k| !["size", "strength"].contains(&k.as_str()))
    {
        return Err(format!(
            "\"glow\" has \"{odd}\", which is not a size or a strength"
        ));
    }
    let number = |key: &str, most: f64| match glow.get(key) {
        None => Ok(0.0),
        Some(v) => v
            .as_f64()
            .filter(|n| (0.0..=most).contains(n))
            .ok_or(format!("the glow's {key} is not a number from 0 to {most}")),
    };
    let (size, strength) = (number("size", WIDEST_GLOW)?, number("strength", 1.0)?);
    if size == 0.0 || strength == 0.0 {
        return Ok(None);
    }
    let [r, g, b] = chosen;
    Ok(Some(format!(
        "0 0 {size}px rgba({r}, {g}, {b}, {strength})"
    )))
}

/// The theme a file's text makes, or why it makes none.
pub fn read(text: &str) -> Result<Theme, String> {
    let all: Value = serde_json::from_str(text).map_err(|e| format!("it is not JSON: {e}"))?;
    let all = all
        .as_object()
        .ok_or("it is not a theme: no names in braces")?;
    if let Some(odd) = all
        .keys()
        .find(|k| !["name", "base", "colours", "glow"].contains(&k.as_str()))
    {
        return Err(format!("it has \"{odd}\", which is not part of a theme"));
    }
    let name = all.get("name").and_then(Value::as_str).unwrap_or_default();
    if !named(name) {
        return Err(format!(
            "its name must be 1 to {LONGEST_NAME} letters and not one of ours"
        ));
    }
    let base = match all.get("base").and_then(Value::as_str) {
        Some("dark") => Base::Dark,
        Some("light") => Base::Light,
        _ => return Err("its base must be \"dark\" or \"light\"".into()),
    };
    let none = Map::new();
    let colours = match all.get("colours") {
        None => &none,
        Some(c) => c.as_object().ok_or("\"colours\" is not a list of names")?,
    };
    if let Some(odd) = colours
        .keys()
        .find(|k| !JOBS.iter().any(|(job, _)| job == k))
    {
        return Err(format!("it has a colour \"{odd}\", which is not a job"));
    }
    let mut set: Vec<(&'static str, Rgb)> = Vec::new();
    for (job, _) in JOBS {
        if let Some(value) = colours.get(job) {
            let rgb = value
                .as_str()
                .and_then(hex)
                .ok_or(format!("its {job} is not a colour like \"#1A2B3C\""))?;
            set.push((job, rgb));
        }
    }
    let ours = match base {
        Base::Dark => DARK,
        Base::Light => LIGHT,
    };
    let of = |job: &str, or: Rgb| set.iter().find(|(j, _)| *j == job).map_or(or, |(_, c)| *c);
    let (sheet, ink, soft) = (
        of("sheet", ours[0]),
        of("ink", ours[1]),
        of("soft", ours[2]),
    );
    let (glass, glass_ink) = (of("glass", ours[3]), of("glass-ink", ours[4]));
    let checks = [
        (ink, sheet, WORDS, "its ink cannot be read on its sheet"),
        (soft, sheet, MARKS, "its soft cannot be read on its sheet"),
        (
            glass_ink,
            glass,
            WORDS,
            "the glass's ink cannot be read on its glass",
        ),
    ];
    if let Some((a, b, _, why)) = checks
        .iter()
        .find(|(a, b, least, _)| apart(*a, *b) < *least)
    {
        return Err(format!("{why} ({:.1} to 1)", apart(*a, *b)));
    }
    let chosen = of("chosen", ink);
    let nothing = "nothing of this theme's can be read on its chosen colour";
    let on_chosen = written_on(chosen, [ink, sheet]).ok_or(nothing)?;
    let glass_chosen = of("chosen", glass_ink);
    let on_glass_chosen = written_on(glass_chosen, [glass_ink, glass]).ok_or(nothing)?;

    let mut vars: Vec<(&'static str, String)> = JOBS
        .iter()
        .flat_map(|(job, names)| {
            let rgb = set.iter().find(|(j, _)| j == job).map(|(_, c)| *c);
            names
                .iter()
                .filter_map(move |name| Some((*name, said(rgb?))))
        })
        .collect();
    if set.iter().any(|(job, _)| *job == "chosen") {
        vars.push(("--on-chosen", said(on_chosen)));
        vars.push(("--on-g-chosen", said(on_glass_chosen)));
    }
    if let Some(glow) = glow(all, chosen)? {
        vars.push(("--glow", glow));
    }
    Ok(Theme {
        name: name.to_string(),
        base,
        vars,
        made: json!({ "colours": colours, "glow": all.get("glow") }),
    })
}

// What a theme the product ships is called where a file's name would
// be, if it is refused: its maker reads that, not a person.
const BUILT_IN: &str = "built in";

// Every file in `dir` that says it is a theme, by name.
fn files(dir: &Path) -> Vec<PathBuf> {
    let json = |path: &PathBuf| {
        path.extension()
            .is_some_and(|e| e.eq_ignore_ascii_case("json"))
    };
    let all = std::fs::read_dir(dir).into_iter().flatten().flatten();
    let mut all: Vec<_> = all.map(|entry| entry.path()).filter(json).collect();
    all.sort();
    all
}

/// The themes a product ships as its own (`Plugin::THEMES`), then
/// every theme in `dir` that can be taken, by file name; and each
/// that cannot, with why. A folder that is not there holds none. A
/// file cannot take the name of a theme the product ships.
pub fn scan(dir: &Path, own: &[&str]) -> (Vec<Theme>, Vec<Refused>) {
    let files = files(dir);
    let (mut themes, mut refused): (Vec<Theme>, Vec<Refused>) = (Vec::new(), Vec::new());
    for text in own {
        match read(text) {
            Ok(theme) if themes.iter().all(|t: &Theme| t.name != theme.name) => {
                themes.push(Theme {
                    made: Value::Null,
                    ..theme
                });
            }
            Ok(theme) => refused.push(Refused {
                file: BUILT_IN.into(),
                why: format!("another theme here is already called {}", theme.name),
            }),
            Err(why) => refused.push(Refused {
                file: BUILT_IN.into(),
                why,
            }),
        }
    }
    for (n, path) in files.iter().enumerate() {
        let file = path
            .file_name()
            .map(|f| f.to_string_lossy().chars().take(64).collect::<String>())
            .unwrap_or_default();
        let small = std::fs::metadata(path).is_ok_and(|m| m.is_file() && m.len() <= LARGEST);
        let made = match (n < MOST, small) {
            (false, _) => Err(format!("there are more than {MOST} themes here")),
            (_, false) => Err("it is too large to be a theme".into()),
            _ => std::fs::read_to_string(path)
                .map_err(|_| "it could not be read as text".to_string())
                .and_then(|text| read(&text)),
        };
        match made {
            Ok(theme) if themes.iter().any(|t| t.name == theme.name) => refused.push(Refused {
                file,
                why: format!("another theme here is already called {}", theme.name),
            }),
            Ok(theme) => themes.push(theme),
            Err(why) => refused.push(Refused { file, why }),
        }
    }
    (themes, refused)
}

/// Something that differs whenever the folder's files do, without
/// reading any: each file's name, size and time. Cheap enough to ask
/// every couple of seconds while an editor is open.
pub fn stamp(dir: &Path) -> Vec<(std::ffi::OsString, u64, Option<std::time::SystemTime>)> {
    let mut all: Vec<_> = std::fs::read_dir(dir)
        .into_iter()
        .flatten()
        .flatten()
        .take(MOST * 4)
        .filter_map(|entry| {
            let about = entry.metadata().ok()?;
            Some((entry.file_name(), about.len(), about.modified().ok()))
        })
        .collect();
    all.sort();
    all
}

// How a theme is told to the page.
fn told(theme: &Theme) -> Value {
    let vars: Map<String, Value> = theme
        .vars
        .iter()
        .map(|(name, value)| (name.to_string(), json!(value)))
        .collect();
    let base = match theme.base {
        Base::Dark => "dark",
        Base::Light => "light",
    };
    let mut said = json!({ "name": theme.name, "base": base, "vars": vars });
    if !theme.made.is_null() {
        said["made"] = theme.made.clone();
    }
    said
}

// Writes `theme` to a file of its own in `folder`, or over the theme
// called `over`, which a person is changing. One cannot take the name
// of another, nor a file that is something else.
fn save(folder: &Path, own: &[&str], theme: &Value, over: Option<&str>) -> Result<(), String> {
    let text = serde_json::to_string_pretty(theme).unwrap_or_default() + "\n";
    let made = read(&text)?;
    let file = file_name(&made.name).ok_or("its name has no letter a file can have")?;
    let same = |text: &str| read(text).is_ok_and(|theme| theme.name == made.name);
    let taken = format!("another theme here is already called {}", made.name);
    if own.iter().any(|text| same(text)) {
        return Err(taken);
    }
    let there = files(folder)
        .into_iter()
        .find(|path| std::fs::read_to_string(path).is_ok_and(|text| same(&text)));
    let path = match there {
        Some(path) if over == Some(made.name.as_str()) => path,
        Some(_) => return Err(taken),
        None => folder.join(file),
    };
    if over != Some(made.name.as_str()) && path.exists() {
        return Err("a file of that name is there already and is no theme".into());
    }
    std::fs::create_dir_all(folder)
        .and_then(|()| std::fs::write(&path, text))
        .map_err(|e| format!("it could not be written: {e}"))
}

/// What to tell the page when `text` is about a theme it is making:
/// one being tried, which comes back as it would be drawn or with why
/// it cannot be, and one to keep. `None` when it is neither.
pub fn handle(folder: Option<&Path>, own: &[&str], text: &str) -> Option<Vec<String>> {
    let msg: Value = serde_json::from_str(text).ok()?;
    let kind = msg.get("type")?.as_str()?;
    let theme = msg.get("theme").cloned().unwrap_or_default();
    let answer = |said: Value| {
        let mut all = json!({ "type": "theme-tried" });
        for (key, value) in said.as_object().into_iter().flatten() {
            all[key] = value.clone();
        }
        all.to_string()
    };
    match kind {
        "theme-try" => {
            // It may not have a name yet, which is asked for when it is
            // kept.
            let mut theme = theme;
            theme["name"] = json!("Being made");
            Some(vec![match read(&theme.to_string()) {
                Ok(theme) => answer(told(&theme)),
                Err(why) => answer(json!({ "why": why })),
            }])
        }
        "theme-save" => {
            let folder = folder.ok_or("there is nowhere to keep it".to_string());
            let over = msg.get("over").and_then(Value::as_str);
            Some(
                match folder.and_then(|dir| save(dir, own, &theme, over).map(|()| dir)) {
                    Ok(dir) => {
                        let (taken, refused) = scan(dir, own);
                        let all = message(Some(dir), &taken, &refused, standing(own).as_deref());
                        vec![all, answer(json!({ "saved": theme["name"] }))]
                    }
                    Err(why) => vec![answer(json!({ "why": why }))],
                },
            )
        }
        _ => None,
    }
}

/// The name of the theme a product opens in: the first it ships, if
/// that one could be taken.
pub fn standing(own: &[&str]) -> Option<String> {
    own.first()
        .and_then(|text| read(text).ok())
        .map(|theme| theme.name)
}

/// What the page is told there is: the themes, what was left out,
/// where the folder is for a person who wants to put a theme there
/// (nothing where there is no folder), and the theme the product
/// opens in until a person chooses, if it has one.
pub fn message(
    folder: Option<&Path>,
    themes: &[Theme],
    refused: &[Refused],
    standing: Option<&str>,
) -> String {
    let themes: Vec<Value> = themes.iter().map(told).collect();
    let refused: Vec<Value> = refused
        .iter()
        .map(|r| json!({ "file": r.file, "why": r.why }))
        .collect();
    let folder = folder.map(|f| f.display().to_string());
    json!({
        "type": "themes", "themes": themes, "refused": refused,
        "folder": folder.unwrap_or_default(), "default": standing.unwrap_or_default()
    })
    .to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    const DUSK: &str = r##"{
      "name": "Dusk",
      "base": "dark",
      "colours": {
        "ground": "#0a0b0e", "glass": "#101117", "sheet": "#1d1813",
        "ink": "#ece8f0", "soft": "#a39a90", "chosen": "#c86bff",
        "touch": "#c86bff", "live": "#ffad5c", "alert": "#ff6b57"
      },
      "glow": { "size": 18, "strength": 0.55 }
    }"##;

    fn var<'a>(theme: &'a Theme, name: &str) -> Option<&'a str> {
        let found = theme.vars.iter().find(|(n, _)| *n == name);
        found.map(|(_, value)| value.as_str())
    }

    fn fresh(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("kit-themes-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn a_theme_sets_the_pages_names_for_the_jobs_it_names_and_no_others() {
        let dusk = read(DUSK).unwrap_or_else(|why| panic!("{why}"));
        assert_eq!((dusk.name.as_str(), dusk.base), ("Dusk", Base::Dark));
        let cases = [
            ("--ground", Some("#0A0B0E")),
            ("--sheet", Some("#1D1813")),
            ("--chosen", Some("#C86BFF")),
            ("--g-chosen", Some("#C86BFF")),
            ("--g-touch", Some("#C86BFF")),
            ("--live", Some("#FFAD5C")),
            ("--alert", Some("#FF6B57")),
            // Written on orchid, the dark sheet reads and the pale ink
            // does not.
            ("--on-chosen", Some("#1D1813")),
            ("--on-g-chosen", Some("#101117")),
            ("--glow", Some("0 0 18px rgba(200, 107, 255, 0.55)")),
            // Not named, so left to the base.
            ("--track", None),
            ("--g-ink", None),
        ];
        for (name, want) in cases {
            assert_eq!(var(&dusk, name), want, "{name}");
        }
        // The least a theme can be changes nothing at all.
        let bare = read(r#"{"name":"Bare","base":"light"}"#).unwrap();
        assert_eq!(bare.vars, []);
    }

    #[test]
    fn a_theme_being_made_is_shown_as_it_would_be_or_says_why_not() {
        let tried = |colours: Value| -> Value {
            let theme = json!({ "name": "", "base": "dark", "colours": colours });
            let said = json!({ "type": "theme-try", "theme": theme }).to_string();
            let all = handle(None, &[], &said).unwrap();
            assert_eq!(all.len(), 1);
            serde_json::from_str(&all[0]).unwrap()
        };
        let good = tried(json!({ "chosen": "#C86BFF" }));
        assert_eq!(good["type"], "theme-tried");
        assert_eq!(good["vars"]["--chosen"], "#C86BFF");
        assert_eq!(good["vars"]["--on-chosen"], "#28282D");
        assert_eq!(good["why"], Value::Null);

        let bad = tried(json!({ "ink": "#333333" }));
        assert!(bad["why"].as_str().unwrap().contains("ink cannot be read"));
        assert_eq!(bad["vars"], Value::Null);
        assert_eq!(handle(None, &[], r#"{"type":"choice"}"#), None);
        assert_eq!(handle(None, &[], "not JSON"), None);
    }

    #[test]
    fn a_theme_made_on_the_page_is_kept_as_a_file_and_can_be_changed() {
        let dir = fresh("kept").join("themes");
        let own = [r#"{"name":"House","base":"dark"}"#];
        let save = |name: &str, ink: &str, over: Value| -> Result<Vec<Value>, String> {
            let theme = json!({ "name": name, "base": "dark", "colours": { "ink": ink } });
            let said = json!({ "type": "theme-save", "theme": theme, "over": over });
            let all = handle(Some(&dir), &own, &said.to_string()).unwrap();
            let all: Vec<Value> = all
                .iter()
                .map(|m| serde_json::from_str(m).unwrap())
                .collect();
            match all.last().unwrap()["why"].as_str() {
                Some(why) => Err(why.into()),
                None => Ok(all),
            }
        };
        // The folder is made for it, and the page is told of all there
        // are and then that it was kept.
        let all = save("Dusk", "#FFFFFF", Value::Null).unwrap();
        assert_eq!(all[0]["themes"][1]["name"], "Dusk");
        assert_eq!(all[0]["themes"][1]["made"]["colours"]["ink"], "#FFFFFF");
        assert_eq!(all[1]["saved"], "Dusk");
        assert!(dir.join("Dusk.json").is_file());

        // Another of its name is not written over it; it changed is.
        assert!(save("Dusk", "#EEEEEE", Value::Null).is_err());
        assert!(save("Dusk", "#EEEEEE", json!("House")).is_err());
        let all = save("Dusk", "#EEEEEE", json!("Dusk")).unwrap();
        assert_eq!(all[0]["themes"][1]["made"]["colours"]["ink"], "#EEEEEE");
        // Under a new name it is one more, and the first is as it was.
        let all = save("Dawn", "#DDDDDD", json!("Dusk")).unwrap();
        assert_eq!(all[0]["themes"].as_array().unwrap().len(), 3);

        // A name that is ours, the product's, no name, or no file's.
        for bad in ["", "Light", "House", "???"] {
            assert!(save(bad, "#FFFFFF", Value::Null).is_err(), "{bad}");
        }
        // Nor does it take the place of a file that is no theme.
        std::fs::write(dir.join("Notes.json"), "mine").unwrap();
        assert!(save("Notes", "#FFFFFF", Value::Null).is_err());
        assert_eq!(
            std::fs::read_to_string(dir.join("Notes.json")).unwrap(),
            "mine"
        );
        let _ = std::fs::remove_dir_all(dir.parent().unwrap());
    }

    #[test]
    fn only_a_plain_colour_ever_reaches_the_page() {
        let cases = [
            "red",
            "#fff",
            "#12345g",
            "#1234567",
            "rgb(1,2,3)",
            "#123456; background: url(x)",
            "var(--ink)",
            "",
        ];
        for odd in cases {
            let text = json!({ "name": "Odd", "base": "dark", "colours": { "ink": odd } });
            let why = read(&text.to_string()).unwrap_err();
            assert!(why.contains("its ink is not a colour"), "{odd}: {why}");
        }
        let text = r#"{"name":"Odd","base":"dark","colours":{"ink":7}}"#;
        assert!(read(text).is_err());
        // And whatever is taken is said back in one plain form.
        let dusk = read(DUSK).unwrap();
        let plain = |v: &str| hex(v).is_some() || v.starts_with("0 0 ");
        assert!(dusk.vars.iter().all(|(_, value)| plain(value)));
    }

    #[test]
    fn a_theme_that_is_not_one_is_refused_and_told_why() {
        let cases = [
            ("nonsense", "it is not JSON"),
            ("[1]", "it is not a theme"),
            (r#"{"base":"dark"}"#, "its name must be"),
            (r#"{"name":"Dark","base":"dark"}"#, "not one of ours"),
            // Following the computer, as Settings says it now and as the
            // editors already out there do.
            (r#"{"name":"Auto","base":"dark"}"#, "not one of ours"),
            (r#"{"name":"Match","base":"dark"}"#, "not one of ours"),
            (r#"{"name":" x","base":"dark"}"#, "its name must be"),
            (r#"{"name":"X"}"#, "its base must be"),
            (r#"{"name":"X","base":"dim"}"#, "its base must be"),
            (r#"{"name":"X","base":"dark","font":"Papyrus"}"#, "\"font\""),
            (
                r##"{"name":"X","base":"dark","colours":{"page":"#000000"}}"##,
                "\"page\", which is not a job",
            ),
            (r#"{"name":"X","base":"dark","colours":[]}"#, "\"colours\""),
            (
                r#"{"name":"X","base":"dark","glow":{"size":400}}"#,
                "the glow's size",
            ),
            (
                r#"{"name":"X","base":"dark","glow":{"strength":"lots"}}"#,
                "the glow's strength",
            ),
            (
                r#"{"name":"X","base":"dark","glow":{"blur":3}}"#,
                "\"blur\"",
            ),
        ];
        for (text, want) in cases {
            let why = read(text).unwrap_err();
            assert!(why.contains(want), "{text}: {why}");
        }
        let long = "x".repeat(LONGEST_NAME + 1);
        assert!(read(&json!({ "name": long, "base": "dark" }).to_string()).is_err());
    }

    #[test]
    fn a_theme_whose_words_could_not_be_read_is_refused_with_how_far_apart_they_are() {
        let theme = |colours: Value| {
            read(&json!({ "name": "X", "base": "dark", "colours": colours }).to_string())
        };
        let cases = [
            // Against what it names itself.
            (
                json!({ "ink": "#777777", "sheet": "#808080" }),
                "its ink cannot be read on its sheet (1.1 to 1)",
            ),
            // Against what the base gives: a pale sheet under the dark
            // base's pale ink.
            (
                json!({ "sheet": "#F0F0F0" }),
                "its ink cannot be read on its sheet",
            ),
            (json!({ "soft": "#2E2E33" }), "its soft cannot be read"),
            (
                json!({ "glass": "#E0E0E0" }),
                "the glass's ink cannot be read",
            ),
            (
                json!({ "glass-ink": "#202024" }),
                "the glass's ink cannot be read",
            ),
        ];
        for (colours, want) in cases {
            let why = theme(colours.clone()).unwrap_err();
            assert!(why.contains(want), "{colours}: {why}");
        }
        // A grey that neither the ink nor the sheet shows on, as what
        // is chosen: nothing could be written on the picked option.
        let grey = json!({
            "ink": "#FFFFFF", "soft": "#FFFFFF", "sheet": "#666666", "chosen": "#A8A8A8"
        });
        assert!(theme(grey).unwrap_err().contains("chosen colour"));
        assert!(theme(json!({ "ink": "#FFFFFF", "sheet": "#000000" })).is_ok());
    }

    #[test]
    fn black_on_white_is_as_far_apart_as_colours_get() {
        let cases = [
            ([0, 0, 0], [255, 255, 255], 21.0),
            ([255, 255, 255], [255, 255, 255], 1.0),
            ([0x77, 0x77, 0x77], [255, 255, 255], 4.48),
        ];
        for (a, b, want) in cases {
            assert!((apart(a, b) - want).abs() < 0.01, "{a:?} {b:?}");
            assert_eq!(apart(a, b), apart(b, a));
        }
    }

    #[test]
    fn what_ours_set_is_what_a_theme_is_checked_against() {
        let css = include_str!("../../ui/look.css");
        let (light, rest) = css.split_once(":root[data-theme='dark']").unwrap();
        let dark = rest.split_once('}').unwrap().0;
        let set = |block: &str, name: &str| {
            let at = block
                .find(&format!("  {name}: #"))
                .unwrap_or_else(|| panic!("{name}"));
            let from = at + name.len() + 4;
            hex(&block[from..from + 7]).unwrap()
        };
        let names = ["--sheet", "--ink", "--soft", "--glass", "--g-ink"];
        for (n, name) in names.iter().enumerate() {
            assert_eq!(LIGHT[n], set(light, name), "light {name}");
            // The dark theme changes the page's and keeps the glass's
            // ink.
            let want = match dark.contains(&format!("  {name}: #")) {
                true => set(dark, name),
                false => set(light, name),
            };
            assert_eq!(DARK[n], want, "dark {name}");
        }
        // And every name a theme sets is one the page has.
        let page: Vec<_> = JOBS.iter().flat_map(|(_, names)| names.iter()).collect();
        let missing: Vec<_> = page
            .iter()
            .filter(|name| **name != &"--live" && !css.contains(&format!("  {name}: ")))
            .collect();
        assert_eq!(missing, Vec::<&&&str>::new());
    }

    #[test]
    fn a_folder_gives_its_themes_by_file_name_and_says_what_it_would_not_take() {
        let dir = fresh("folder");
        let put = |file: &str, text: &str| std::fs::write(dir.join(file), text).unwrap();
        put("b-dusk.json", DUSK);
        put("a-plain.JSON", r#"{"name":"Plain","base":"light"}"#);
        put("c-again.json", DUSK);
        put("d-broken.json", "{");
        put("notes.txt", "not a theme, and not looked at");
        std::fs::write(dir.join("e-huge.json"), vec![b' '; LARGEST as usize + 1]).unwrap();
        std::fs::create_dir(dir.join("f-folder.json")).unwrap();

        let (themes, refused) = scan(&dir, &[]);
        let names: Vec<_> = themes.iter().map(|t| t.name.as_str()).collect();
        assert_eq!(names, ["Plain", "Dusk"]);
        let said: Vec<_> = refused.iter().map(|r| (r.file.as_str(), &r.why)).collect();
        assert_eq!(said.len(), 4, "{said:?}");
        assert!(said[0].1.contains("already called Dusk"));
        assert!(said[1].1.contains("it is not JSON"));
        assert!(said[2].1.contains("too large"));
        assert!(said[3].1.contains("too large"), "a folder is not a file");

        // No folder at all is no themes, and nothing wrong.
        assert_eq!(scan(&dir.join("nowhere"), &[]), (vec![], vec![]));
    }

    #[test]
    fn the_themes_a_product_ships_come_first_and_keep_their_names() {
        let dir = fresh("own");
        std::fs::write(dir.join("a-dusk.json"), DUSK).unwrap();
        let plain = r#"{"name":"Plain","base":"light"}"#;
        std::fs::write(dir.join("b-plain.json"), plain).unwrap();
        let other = r#"{"name":"Other","base":"dark"}"#;

        let (themes, refused) = scan(&dir, &[DUSK, other, "{", DUSK]);
        let names: Vec<_> = themes.iter().map(|t| t.name.as_str()).collect();
        assert_eq!(names, ["Dusk", "Other", "Plain"]);
        let said: Vec<_> = refused.iter().map(|r| r.file.as_str()).collect();
        // Its own broken one and its own doubled one, said to its
        // maker, then the person's file that took a name it ships.
        assert_eq!(said, [BUILT_IN, BUILT_IN, "a-dusk.json"]);
        assert!(refused[2].why.contains("already called Dusk"));

        // It opens in the first it ships, if that is a theme at all.
        assert_eq!(standing(&[DUSK, other]).as_deref(), Some("Dusk"));
        assert_eq!(standing(&["{", DUSK]), None);
        assert_eq!(standing(&[]), None);
        // With no folder there are still its own.
        assert_eq!(scan(&dir.join("nowhere"), &[other]).0.len(), 1);
    }

    #[test]
    fn a_folder_of_any_size_is_read_only_so_far() {
        let dir = fresh("many");
        for n in 0..MOST + 5 {
            let text = json!({ "name": format!("T{n:03}"), "base": "dark" }).to_string();
            std::fs::write(dir.join(format!("t{n:03}.json")), text).unwrap();
        }
        let (themes, refused) = scan(&dir, &[]);
        assert_eq!((themes.len(), refused.len()), (MOST, 5));
        assert!(refused[0].why.contains("more than"));
    }

    #[test]
    fn a_folder_is_known_to_have_changed_without_being_read() {
        let dir = fresh("stamp");
        assert_eq!(stamp(&dir.join("nowhere")), []);
        let empty = stamp(&dir);
        std::fs::write(dir.join("a.json"), "{}").unwrap();
        let one = stamp(&dir);
        assert_ne!(one, empty);
        assert_eq!(stamp(&dir), one);
        std::fs::write(dir.join("a.json"), "{ }").unwrap();
        assert_ne!(stamp(&dir), one);
    }

    #[test]
    fn the_page_is_told_each_theme_and_each_refusal() {
        let (themes, refused) = (
            vec![read(DUSK).unwrap()],
            vec![Refused {
                file: "x.json".into(),
                why: "it is not JSON".into(),
            }],
        );
        let folder = Path::new("somewhere").join(FOLDER);
        let said = message(Some(&folder), &themes, &refused, Some("Dusk"));
        let msg: Value = serde_json::from_str(&said).unwrap();
        assert_eq!(msg["folder"], folder.display().to_string());
        assert_eq!(msg["default"], "Dusk");
        // With no folder and no theme of its own, both are said as
        // nothing rather than left out.
        let bare: Value = serde_json::from_str(&message(None, &[], &[], None)).unwrap();
        assert_eq!(
            (&bare["folder"], &bare["default"]),
            (&json!(""), &json!(""))
        );
        assert_eq!(msg["type"], "themes");
        assert_eq!(msg["themes"][0]["name"], "Dusk");
        assert_eq!(msg["themes"][0]["base"], "dark");
        assert_eq!(msg["themes"][0]["vars"]["--chosen"], "#C86BFF");
        assert_eq!(msg["refused"][0]["file"], "x.json");
    }
}
