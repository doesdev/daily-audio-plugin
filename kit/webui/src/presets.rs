//! A person's own presets, as files: one JSON file a preset, in a
//! folder of the plugin's own, so they can be backed up, sent to
//! someone, and are still there after the host's cache is cleared.
//! The page asks for them to be saved and deleted; nothing here trusts
//! what it sends beyond a name and numbers from 0 to 1.
//!
//! A plugin whose sound is not in its settings alone has more in each
//! (`Plugin::CARRIES`, `docs/decisions/0023`): its own parts, which
//! are written here and never pass through the page.

use crate::sixty_four;
use kit::{Parts, Shared, Spec};
use serde_json::{Map, Value, json};
use std::cell::RefCell;
use std::collections::{BTreeMap, HashMap};
use std::fs;
use std::hash::{DefaultHasher, Hash, Hasher};
use std::io;
use std::path::{Path, PathBuf};

/// Where this plugin's presets are kept.
pub fn dir(spec: &Spec) -> Option<PathBuf> {
    Some(kit::defaults::home()?.join(spec.info.name).join("Presets"))
}

/// The file a preset called `name` is kept in: the name with anything
/// a file system might object to left out, or `None` if nothing is
/// left.
pub fn file_name(name: &str) -> Option<String> {
    let kept: String = name
        .chars()
        .filter(|c| c.is_alphanumeric() || " -_(),.'&+".contains(*c))
        .collect();
    let kept = kept.trim().trim_matches('.').trim();
    (!kept.is_empty()).then(|| format!("{kept}.json"))
}

// Every preset's file, and the folder within `dir` it is in where it is
// in one: a person may sort them so, and one folder deep is as far as is
// looked. Those in none come first, then by folder.
fn files(dir: &Path) -> Vec<(PathBuf, Option<String>)> {
    let within = |dir: &Path| {
        let mut all: Vec<_> = fs::read_dir(dir)
            .into_iter()
            .flatten()
            .flatten()
            .map(|entry| entry.path())
            .collect();
        all.sort();
        all
    };
    let presets = |dir: &Path, folder: Option<&str>| -> Vec<_> {
        let mut all = within(dir);
        all.retain(|path| path.extension().is_some_and(|e| e == "json"));
        all.into_iter()
            .map(|path| (path, folder.map(String::from)))
            .collect()
    };
    let mut all = presets(dir, None);
    for path in within(dir).iter().filter(|path| path.is_dir()) {
        let folder = path.file_name().and_then(|name| name.to_str());
        if let Some(folder) = folder.filter(|name| !name.starts_with('.')) {
            all.extend(presets(path, Some(folder)));
        }
    }
    all
}

// Where the preset called `name` is, in whichever folder, or where a
// new one of that name goes.
fn place(dir: &Path, name: &str) -> Option<PathBuf> {
    let file = file_name(name)?;
    let new = dir.join(&file);
    if new.exists() {
        return Some(new);
    }
    let is = |path: &PathBuf| path.file_name().is_some_and(|name| name == file.as_str());
    let found = files(dir).into_iter().map(|(path, _)| path).find(is);
    Some(found.unwrap_or(new))
}

/// The settings of a preset as the page may send them: by key, each a
/// number from 0 to 1. Anything else is left out.
fn settings(values: &Value) -> Map<String, Value> {
    values
        .as_object()
        .into_iter()
        .flatten()
        .filter_map(|(key, v)| {
            let norm = v.as_f64().filter(|n| n.is_finite())?.clamp(0.0, 1.0);
            Some((key.clone(), json!(norm)))
        })
        .collect()
}

// The settings of a preset in a file, each as it was meant when it was
// saved: the file has it in its own terms too (`Param::meant`), so a
// range that has been widened since does not move it.
fn settings_in(spec: &Spec, preset: &Value) -> Option<Map<String, Value>> {
    let mut found = settings(preset.get("values")?);
    for (key, value) in &mut found {
        let meant = &preset["meant"][key.as_str()];
        let named = meant["name"].as_str().map(kit::name_sum);
        if let (Some(param), Some(norm)) = (spec.by_key(key), value.as_f64()) {
            *value = json!(param.meant(norm, meant["is"].as_f64(), named));
        }
    }
    Some(found)
}

// What each of those is in its own terms.
fn terms(spec: &Spec, values: &Map<String, Value>) -> Map<String, Value> {
    let said = values.iter().filter_map(|(key, norm)| {
        let param = spec.by_key(key).filter(|param| param.has_terms())?;
        let norm = norm.as_f64()?;
        let mut said = json!({ "is": param.plain(norm) });
        if param.is_list() {
            said["name"] = json!(param.display(norm));
        }
        Some((key.clone(), said))
    });
    said.collect()
}

fn parts_in(preset: &Value) -> Parts {
    let mut parts = Parts::new();
    let all = preset.get("parts").and_then(Value::as_object);
    for (name, words) in all.into_iter().flatten() {
        if let Some(bytes) = words.as_str().and_then(sixty_four::read) {
            parts.put(name, &bytes);
        }
    }
    parts
}

/// What a page is told of parts it is not given: `more`, which is the
/// same for two that are, and where this plugin's presets carry them
/// `holds`, what is in them in words.
pub(crate) fn told_of(row: &mut Value, spec: Option<&Spec>, parts: &Parts) {
    if parts.is_empty() {
        return;
    }
    let mut all: Vec<_> = parts.iter().collect();
    all.sort();
    let mut sum = DefaultHasher::new();
    all.hash(&mut sum);
    row["more"] = json!(format!("{:016x}", sum.finish()));
    if let Some(spec) = spec.filter(|spec| spec.carried(parts).is_some()) {
        row["holds"] = json!(spec.carried_words(parts));
    }
}

/// Every preset in `dir` and the folders in it, by name. A file that is
/// not one is skipped, and so is a second of a name.
pub fn list(spec: &Spec, dir: &Path) -> Vec<Value> {
    let read = |(path, folder): (PathBuf, Option<String>)| {
        let preset: Value = serde_json::from_str(&fs::read_to_string(path).ok()?).ok()?;
        let name = preset.get("name")?.as_str()?.to_owned();
        let mut row = json!({ "name": name, "values": settings_in(spec, &preset)? });
        told_of(&mut row, Some(spec), &parts_in(&preset));
        if let Some(folder) = folder {
            row["folder"] = json!(folder);
        }
        Some(row)
    };
    let mut found: Vec<Value> = files(dir).into_iter().filter_map(read).collect();
    found.sort_by_key(|preset| preset["name"].as_str().map(str::to_lowercase));
    found.dedup_by(|b, a| a["name"] == b["name"]);
    found
}

/// What the preset called `name` carries.
pub fn parts_of(spec: &Spec, dir: &Path, name: &str) -> Option<Parts> {
    let words = fs::read_to_string(place(dir, name)?).ok()?;
    spec.carried(&parts_in(&serde_json::from_str(&words).ok()?))
}

fn write_pretty(path: &Path, value: &Value) -> io::Result<()> {
    fs::write(
        path,
        serde_json::to_string_pretty(value).unwrap_or_default(),
    )
}

pub fn save(
    spec: &Spec,
    dir: &Path,
    name: &str,
    values: &Value,
    parts: Option<&Parts>,
) -> io::Result<()> {
    let path = place(dir, name).ok_or(io::ErrorKind::InvalidInput)?;
    let values = settings(values);
    let mut preset = json!({
        "plugin": spec.info.name,
        "version": spec.info.version,
        "name": name,
        "meant": terms(spec, &values),
        "values": values,
    });
    if let Some(parts) = parts {
        let written = |(name, bytes): (&str, &[u8])| {
            let words = json!(sixty_four::written(bytes));
            (name.to_string(), words)
        };
        preset["parts"] = parts.iter().map(written).collect::<Map<_, _>>().into();
    }
    // Saved over, it is still tagged as it was.
    let tagged = read_preset(&path)
        .and_then(|was| tags_in(&was))
        .or_else(|| Some(tags(dir).into_iter().find(|(one, _)| one == name)?.1));
    if let Some(tagged) = tagged {
        preset["tags"] = json!(tagged);
    }
    fs::create_dir_all(dir)?;
    write_pretty(&path, &preset)
}

pub fn delete(dir: &Path, name: &str) -> io::Result<()> {
    fs::remove_file(place(dir, name).ok_or(io::ErrorKind::InvalidInput)?)
}

// Which are starred, a name to a line, beside them: the plugin's own
// presets can be starred as well as a person's.
const STARRED: &str = "Starred.txt";

fn starred(dir: &Path) -> Vec<String> {
    let all = fs::read_to_string(dir.join(STARRED)).unwrap_or_default();
    let names = all.lines().map(str::trim).filter(|name| !name.is_empty());
    names.map(Into::into).collect()
}

/// Has the preset called `name` starred, or not.
pub fn star(dir: &Path, name: &str, on: bool) -> io::Result<()> {
    if name.trim().is_empty() || name.contains(char::is_control) {
        return Err(io::ErrorKind::InvalidInput.into());
    }
    let mut all = starred(dir);
    all.retain(|one| one != name.trim());
    if on {
        all.push(name.trim().into());
    }
    fs::create_dir_all(dir)?;
    fs::write(dir.join(STARRED), all.join("\n") + "\n")
}

// A person's favourites in the lists a product has of its own (the
// plugins it can put in, say), a list's name and a tab before each, the
// newest last. Beside the folder of presets, which they are not.
const FAVOURITES: &str = "Favourites.txt";
// More than anyone finds again by looking.
const MOST_FAVOURITES: usize = 500;

fn favourites(dir: &Path) -> Vec<(String, String)> {
    let all = fs::read_to_string(dir.with_file_name(FAVOURITES)).unwrap_or_default();
    let pair = |line: &str| {
        let (of, name) = line.split_once('\t')?;
        Some((of.to_owned(), name.trim_end().to_owned()))
    };
    all.lines().filter_map(pair).collect()
}

/// Has `name` a favourite in the list called `of`, or not.
pub fn favour(dir: &Path, of: &str, name: &str, on: bool) -> io::Result<()> {
    let bad = |words: &str| words.trim().is_empty() || words.contains(char::is_control);
    if bad(of) || bad(name) {
        return Err(io::ErrorKind::InvalidInput.into());
    }
    let mut all = favourites(dir);
    all.retain(|(list, one)| list != of || one != name);
    if on {
        all.push((of.into(), name.into()));
    }
    let late = all.len().saturating_sub(MOST_FAVOURITES);
    let lines = all[late..]
        .iter()
        .map(|(of, name)| format!("{of}\t{name}\n"));
    fs::create_dir_all(dir)?;
    fs::write(dir.with_file_name(FAVOURITES), lines.collect::<String>())
}

// What each is tagged with. One of a person's own has its tags in its
// file, so they go where it is sent; the plugin's own, which have no
// file, are here, one to a line and a tab before each tag. So are the
// tags of one last tagged before its file held them.
const TAGS: &str = "Tags.txt";
// As many of them, and as long, as can be read under a name.
const MOST_TAGS: usize = 8;
const LONGEST_TAG: usize = 24;

// Those of `with` that are tags, each once however it is written. A
// preset's file may be anyone's.
fn few_and_short<'a>(with: impl Iterator<Item = &'a str>) -> Vec<String> {
    let mut kept: Vec<String> = Vec::new();
    for one in with.map(str::trim) {
        let one: String = one.chars().take(LONGEST_TAG).collect();
        let known = |had: &String| had.to_lowercase() == one.to_lowercase();
        let bad = one.is_empty() || one.contains(char::is_control);
        if !bad && kept.len() < MOST_TAGS && !kept.iter().any(known) {
            kept.push(one);
        }
    }
    kept
}

// The tags in a preset's own file, or `None` where it says nothing of
// them.
fn tags_in(preset: &Value) -> Option<Vec<String>> {
    let all = preset.get("tags")?.as_array()?;
    Some(few_and_short(all.iter().filter_map(Value::as_str)))
}

fn read_preset(path: &Path) -> Option<Value> {
    serde_json::from_str(&fs::read_to_string(path).ok()?).ok()
}

fn tags(dir: &Path) -> Vec<(String, Vec<String>)> {
    let all = fs::read_to_string(dir.join(TAGS)).unwrap_or_default();
    let line = |line: &str| {
        let mut words = line
            .split('\t')
            .map(str::trim)
            .filter(|w| !w.is_empty())
            .map(String::from);
        Some((words.next()?, words.collect::<Vec<_>>())).filter(|(_, tags)| !tags.is_empty())
    };
    all.lines().filter_map(line).collect()
}

// Every preset's tags, those in the files of a person's own first.
fn all_tags(dir: &Path) -> BTreeMap<String, Vec<String>> {
    let mut all: BTreeMap<_, _> = tags(dir).into_iter().collect();
    for (path, _) in files(dir) {
        let Some(preset) = read_preset(&path) else {
            continue;
        };
        let name = preset.get("name").and_then(Value::as_str);
        if let (Some(name), Some(tags)) = (name, tags_in(&preset)) {
            all.insert(name.into(), tags);
        }
    }
    all.retain(|_, tags| !tags.is_empty());
    all
}

/// Has the preset called `name` tagged with `with` and nothing else.
pub fn tag(dir: &Path, name: &str, with: &[&str]) -> io::Result<()> {
    let name = name.trim();
    if name.is_empty() || name.contains(char::is_control) {
        return Err(io::ErrorKind::InvalidInput.into());
    }
    let kept = few_and_short(with.iter().copied());
    let own = place(dir, name).and_then(|file| Some((read_preset(&file)?, file)));
    let own = own.filter(|(preset, _)| preset.get("name").and_then(Value::as_str) == Some(name));
    let mut all = tags(dir);
    all.retain(|(one, _)| one != name);
    match own {
        Some((mut preset, file)) => {
            preset["tags"] = json!(kept);
            write_pretty(&file, &preset)?;
        }
        None if !kept.is_empty() => all.push((name.into(), kept)),
        None => {}
    }
    write_tags(dir, &all)
}

fn write_tags(dir: &Path, all: &[(String, Vec<String>)]) -> io::Result<()> {
    let lines = all
        .iter()
        .map(|(name, tags)| format!("{name}\t{}\n", tags.join("\t")));
    fs::create_dir_all(dir)?;
    fs::write(dir.join(TAGS), lines.collect::<String>())
}

/// Has a person's own preset called `name` be called `to`, where it is:
/// its star, its tags and its being what a new instance opens with go
/// with it. Refused where there is one called that.
pub fn rename(dir: &Path, name: &str, to: &str) -> io::Result<()> {
    let to = to.trim();
    let was = place(dir, name).ok_or(io::ErrorKind::InvalidInput)?;
    let file = file_name(to).ok_or(io::ErrorKind::InvalidInput)?;
    let new = was.with_file_name(&file);
    // A name that differs only in its capitals is the same file here.
    let same = was
        .file_name()
        .and_then(|f| f.to_str())
        .map(str::to_lowercase)
        == Some(file.to_lowercase());
    let taken = place(dir, to).is_some_and(|path| path.exists());
    if to.contains(char::is_control) || (taken && !same) {
        return Err(io::ErrorKind::AlreadyExists.into());
    }
    let mut preset = read_preset(&was).ok_or(io::ErrorKind::InvalidData)?;
    preset["name"] = json!(to);
    write_pretty(&was, &preset)?;
    fs::rename(&was, new)?;
    if starred(dir).iter().any(|one| one == name) {
        star(dir, name, false)?;
        star(dir, to, true)?;
    }
    let mut lines = tags(dir);
    for (one, _) in &mut lines {
        if one == name {
            *one = to.into();
        }
    }
    write_tags(dir, &lines)?;
    let opens = opens_file(dir);
    if let Some(mut kept) = read_preset(&opens)
        && kept["name"] == name
        && kept.get("values").is_none()
    {
        kept["name"] = json!(to);
        write_pretty(&opens, &kept)?;
    }
    Ok(())
}

// Which preset a new instance opens with, kept beside the folder of
// them. One of a person's own is named and read where it is, so that
// saving over it changes what opens; one of the plugin's own is known
// only to the page, and is kept here with its settings.
const OPENS: &str = "Opens with.json";

fn opens_file(dir: &Path) -> PathBuf {
    dir.with_file_name(OPENS)
}

// Its name and settings. Nothing of one deleted, which opens again if
// it is put back, or of one that carries more than settings: a plugin
// that holds others would make them before its project was read, and
// one that held itself would never be done.
fn opens(spec: &Spec, dir: &Path) -> Option<(String, Map<String, Value>)> {
    let read = |path: PathBuf| -> Option<Value> {
        serde_json::from_str(&fs::read_to_string(path).ok()?).ok()
    };
    let kept = read(opens_file(dir))?;
    let name = kept.get("name")?.as_str()?;
    let values = match kept.get("values") {
        Some(_) => settings_in(spec, &kept)?,
        None => {
            let preset = read(place(dir, name)?)?;
            if preset.get("parts").is_some() {
                return None;
            }
            settings_in(spec, &preset)?
        }
    };
    Some((name.into(), values))
}

/// Has every new instance open with the preset called `name`: with
/// `values` for one of the plugin's own, or as the file of that name
/// is for one of a person's. `None` has it open as it was made.
pub fn open_with(
    spec: &Spec,
    dir: &Path,
    name: Option<&str>,
    values: Option<&Value>,
) -> io::Result<()> {
    let path = opens_file(dir);
    let Some(name) = name else {
        return match fs::remove_file(path) {
            Err(ex) if ex.kind() != io::ErrorKind::NotFound => Err(ex),
            _ => Ok(()),
        };
    };
    let mut kept = json!({ "name": name });
    if let Some(values) = values {
        let values = settings(values);
        kept["meant"] = terms(spec, &values).into();
        kept["values"] = values.into();
    }
    fs::create_dir_all(dir)?;
    fs::write(
        path,
        serde_json::to_string_pretty(&kept).unwrap_or_default(),
    )
}

/// Starts a new instance's settings from the preset it is to open
/// with, if there is one. A project's own come after and win.
pub fn start(spec: &Spec, dir: &Path, shared: &Shared) {
    let Some((_, values)) = opens(spec, dir) else {
        return;
    };
    for (index, param) in spec.params.iter().enumerate() {
        let norm = values.get(param.key).and_then(Value::as_f64);
        if let Some(norm) = norm.filter(|_| !param.is_bypass() && !param.read_only()) {
            shared.set(index, norm);
        }
    }
}

/// The presets in `dir`, as the page is told of them.
pub fn message(spec: &Spec, dir: &Path) -> String {
    let mut lists: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for (of, name) in favourites(dir) {
        lists.entry(of).or_default().push(name);
    }
    json!({
        "type": "presets",
        "list": list(spec, dir),
        "starred": starred(dir),
        "favourites": lists,
        "tags": all_tags(dir),
        "opens": opens(spec, dir).map(|(name, _)| name),
        "dir": dir.to_string_lossy(),
    })
    .to_string()
}

/// The presets deleted or saved over from one editor, each as its file
/// was and where, the last of a name on top, while the editor is open:
/// a page can have them back, and with all they carried, which it never
/// had itself.
pub type Deleted = RefCell<HashMap<String, Vec<(Vec<u8>, PathBuf)>>>;

/// Does what a preset message from the page asks and answers with the
/// presets as they now are; `None` if `text` is not a preset message.
/// `carried` finds what one about to be saved is to carry.
pub fn handle(
    spec: &Spec,
    dir: &Path,
    deleted: &Deleted,
    text: &str,
    carried: impl FnOnce(&Value) -> Option<Parts>,
) -> Option<String> {
    let msg: Value = serde_json::from_str(text).ok()?;
    let name = || msg.get("name").and_then(Value::as_str);
    let was = |name: &str| {
        let path = place(dir, name)?;
        Some((fs::read(&path).ok()?, path))
    };
    let remember = |name: &str, was: (Vec<u8>, PathBuf)| {
        deleted
            .borrow_mut()
            .entry(name.into())
            .or_default()
            .push(was);
    };
    // A failure leaves the files as they were, and the answer says so
    // by listing them unchanged.
    match msg.get("type")?.as_str()? {
        "preset-save" => {
            let (name, values) = (name()?, msg.get("values")?);
            let was = was(name);
            if save(spec, dir, name, values, carried(&msg).as_ref()).is_ok()
                && let Some(was) = was
            {
                remember(name, was);
            }
        }
        "preset-delete" => {
            let name = name()?;
            let was = was(name);
            if delete(dir, name).is_ok()
                && let Some(was) = was
            {
                remember(name, was);
            }
        }
        "preset-back" => {
            let name = name()?;
            let path = place(dir, name)?;
            // One saved over is put back over what took its place; one
            // deleted never is over one made since.
            let over = msg.get("over") == Some(&json!(true));
            if (over || !path.exists())
                && let Some((was, path)) = deleted.borrow_mut().get_mut(name).and_then(Vec::pop)
            {
                let _ = fs::write(path, was);
            }
        }
        "preset-rename" => {
            let _ = rename(dir, name()?, msg.get("to")?.as_str()?);
        }
        "preset-star" => {
            let on = msg.get("on") == Some(&json!(true));
            let _ = star(dir, name()?, on);
        }
        "favourite" => {
            let on = msg.get("on") == Some(&json!(true));
            let _ = favour(dir, msg.get("list")?.as_str()?, name()?, on);
        }
        "preset-tag" => {
            let with = msg.get("tags")?.as_array()?;
            let with: Vec<&str> = with.iter().filter_map(Value::as_str).collect();
            let _ = tag(dir, name()?, &with);
        }
        "preset-opens" => {
            let _ = open_with(spec, dir, name(), msg.get("values"));
        }
        _ => return None,
    }
    Some(message(spec, dir))
}

#[cfg(test)]
mod tests {
    use super::*;
    use kit::{Info, Role};

    const INFO: Info = Info {
        name: "Thing",
        vendor: "kit",
        url: "",
        description: "",
        version: "1.2.3",
        clap_id: "dev.kit.thing",
        vst3_processor: [0; 4],
        vst3_controller: [1; 4],
        role: Role::Effect,
        audio_in: 2,
        audio_out: 2,
        midi_in: false,
        midi_out: false,
        size: (1, 1),
        min_size: (1, 1),
    };

    fn spec() -> Spec {
        Spec {
            info: &INFO,
            params: &[],
            own: 0,
            sender: false,
            meters: &[],
            assets: &[],
            themes: &[],
            key_in: 0,
            keys: 0,
            category: kit::Category::Other,
            reopened: |_, _| {},
            try_out: |_, _| None,
            carries: None,
        }
    }

    // One whose presets carry its pattern and not what it learned.
    fn patterned() -> Spec {
        Spec {
            carries: Some(kit::Carries {
                takes: |name, _| name == "pattern",
                words: |parts| format!("{} steps", parts.get("pattern").unwrap_or(&[]).len()),
            }),
            ..spec()
        }
    }

    fn told(spec: &Spec, dir: &Path, deleted: &Deleted, text: &str) -> Value {
        let mut parts = Parts::new();
        parts.put("pattern", b"\0\x01\xff\x02");
        parts.put("learned", b"this song");
        let answer = handle(spec, dir, deleted, text, |_| spec.carried(&parts));
        serde_json::from_str(&answer.unwrap()).unwrap()
    }

    fn unasked(_: &Value) -> Option<Parts> {
        None
    }

    fn scratch(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("kit-presets-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        dir
    }

    #[test]
    fn a_name_becomes_a_file_a_file_system_will_take() {
        let cases = [
            ("Warm tape", Some("Warm tape.json")),
            ("Init (mine)", Some("Init (mine).json")),
            ("a/b\\c:d*e?", Some("abcde.json")),
            ("../..", None),
            ("   ", None),
        ];

        for (name, want) in cases {
            assert_eq!(file_name(name).as_deref(), want, "{name:?}");
        }
    }

    #[test]
    fn a_preset_saved_is_listed_and_one_deleted_is_gone() {
        let dir = scratch("round");
        let save =
            r#"{"type":"preset-save","name":"Mine","values":{"gain":0.25,"mode":7,"bad":"x"}}"#;

        let told = told(&spec(), &dir, &Deleted::default(), save);
        assert_eq!(told["type"], "presets");
        assert_eq!(told["list"][0]["name"], "Mine");
        // Kept from 0 to 1, and what is not a number is not kept.
        assert_eq!(
            told["list"][0]["values"],
            json!({ "gain": 0.25, "mode": 1.0 })
        );
        assert!(dir.join("Mine.json").is_file());

        // Of a plugin that is its settings nothing more is said.
        assert_eq!(told["list"][0].get("more"), None);
        let text = fs::read_to_string(dir.join("Mine.json")).unwrap();
        assert!(!text.contains("parts"));

        let delete = r#"{"type":"preset-delete","name":"Mine"}"#;
        let gone = handle(&spec(), &dir, &Deleted::default(), delete, unasked).unwrap();
        assert_eq!(
            serde_json::from_str::<Value>(&gone).unwrap()["list"],
            json!([])
        );
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_preset_carries_what_its_plugin_says_and_comes_back_whole() {
        let (dir, spec, deleted) = (scratch("whole"), patterned(), Deleted::default());
        let ask = |kind: &str| json!({ "type": kind, "name": "Mine", "values": {} }).to_string();
        let tell = |kind: &str| told(&spec, &dir, &deleted, &ask(kind))["list"].clone();

        let kept = tell("preset-save");
        assert_eq!(kept[0]["holds"], "4 steps");
        assert!(kept[0]["more"].is_string());
        let parts = parts_of(&spec, &dir, "Mine").unwrap();
        assert_eq!(parts.get("pattern"), Some(&b"\0\x01\xff\x02"[..]));
        assert_eq!(parts.get("learned"), None, "it is that song's");

        // Deleted and asked for again, it has what the page never had.
        assert_eq!(tell("preset-delete"), json!([]));
        assert_eq!(parts_of(&spec, &dir, "Mine"), None);
        assert_eq!(tell("preset-back"), kept);
        assert_eq!(parts_of(&spec, &dir, "Mine"), Some(parts));
        // Only what was deleted here, once, and over nothing.
        assert_eq!(tell("preset-back"), kept);
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn what_was_saved_over_can_be_had_again_and_each_time_it_was() {
        let (dir, spec, deleted) = (scratch("over"), spec(), Deleted::default());
        let tell = |said: Value| told(&spec, &dir, &deleted, &said.to_string())["list"].clone();
        let save = |gain: f64| json!({ "type": "preset-save", "name": "Mine", "values": { "gain": gain } });
        let back = |over: bool| json!({ "type": "preset-back", "name": "Mine", "over": over });
        let gone = json!({ "type": "preset-delete", "name": "Mine" });
        tell(save(0.1));
        tell(save(0.2));
        let third = tell(save(0.3));

        // One deleted is not put over one made since; one saved over is.
        assert_eq!(tell(back(false)), third);
        assert_eq!(tell(back(true))[0]["values"]["gain"], 0.2);
        assert_eq!(tell(gone), json!([]));
        assert_eq!(tell(back(false))[0]["values"]["gain"], 0.2);
        assert_eq!(tell(back(true))[0]["values"]["gain"], 0.1);
        assert_eq!(tell(back(true))[0]["values"]["gain"], 0.1, "no more");
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_new_instance_opens_with_the_preset_that_was_chosen() {
        const PARAMS: [kit::Param; 3] = [
            kit::bypass(0),
            kit::range(1, "drive", "Drive", "", (0.0, 10.0, 0.0), "dB"),
            kit::range(2, "tone", "Tone", "", (0.0, 1.0, 0.5), ""),
        ];
        let spec = Spec {
            params: &PARAMS,
            ..spec()
        };
        let top = scratch("opens");
        let (dir, deleted) = (top.join("Presets"), Deleted::default());
        let tell = |said: Value| told(&spec, &dir, &deleted, &said.to_string())["opens"].clone();
        let starts = || {
            let shared = Shared::new(&spec);
            start(&spec, &dir, &shared);
            [0, 1, 2].map(|index| shared.value(index).unwrap())
        };
        let made = [0.0, 0.0, 0.5];
        assert_eq!(starts(), made);

        // One of the plugin's own, whose settings only the page has. It
        // never opens bypassed, and a setting it does not name is as made.
        let values = json!({ "drive": 0.4, "bypass": 1.0, "gone": 0.3 });
        let said = json!({ "type": "preset-opens", "name": "Warm", "values": values });
        assert_eq!(tell(said), "Warm");
        assert_eq!(starts(), [0.0, 0.4, 0.5]);

        // One of a person's is as it was last saved, and while it is
        // deleted is not there.
        let save = |drive: f64| {
            save(
                &spec,
                &dir,
                "Mine",
                &json!({ "drive": drive, "tone": 1.0 }),
                None,
            )
            .unwrap();
        };
        save(0.7);
        assert_eq!(
            tell(json!({ "type": "preset-opens", "name": "Mine" })),
            "Mine"
        );
        assert_eq!(starts(), [0.0, 0.7, 1.0]);
        save(0.2);
        assert_eq!(starts(), [0.0, 0.2, 1.0]);
        let gone = json!({ "type": "preset-delete", "name": "Mine" });
        assert_eq!(tell(gone), Value::Null);
        assert_eq!(starts(), made);
        assert_eq!(
            tell(json!({ "type": "preset-back", "name": "Mine" })),
            "Mine"
        );
        assert_eq!(starts(), [0.0, 0.2, 1.0]);

        // One that holds more than settings is not made by itself.
        let mut parts = Parts::new();
        parts.put("pattern", b"1");
        super::save(&spec, &dir, "Mine", &json!({ "drive": 0.9 }), Some(&parts)).unwrap();
        assert_eq!(starts(), made);

        // It is no preset itself, and it can be put away.
        assert_eq!(list(&spec, &dir).len(), 1);
        assert_eq!(
            tell(json!({ "type": "preset-opens", "name": null })),
            Value::Null
        );
        assert_eq!(starts(), made);
        let _ = fs::remove_dir_all(&top);
    }

    #[test]
    fn a_preset_opens_at_what_it_was_saved_at_when_a_range_has_grown_since() {
        const WAS: [kit::Param; 2] = [
            kit::range(1, "gain", "Gain", "", (-12.0, 12.0, 0.0), "dB"),
            kit::list(2, "mode", "Mode", "", &["A", "B", "C"], 0),
        ];
        const NOW: [kit::Param; 2] = [
            kit::range(1, "gain", "Gain", "", (-24.0, 36.0, 0.0), "dB"),
            kit::list(2, "mode", "Mode", "", &["A", "New", "B", "C", "D"], 0),
        ];
        let was = Spec {
            params: &WAS,
            ..spec()
        };
        let now = Spec {
            params: &NOW,
            ..spec()
        };
        let top = scratch("grown");
        let (dir, deleted) = (top.join("Presets"), Deleted::default());
        // Six decibels and the last choice.
        let values = json!({ "gain": 0.75, "mode": 1.0 });
        save(&was, &dir, "Mine", &values, None).unwrap();

        assert_eq!(list(&was, &dir)[0]["values"], values);
        assert_eq!(
            list(&now, &dir)[0]["values"],
            json!({ "gain": 0.5, "mode": 0.75 })
        );
        // And so does a new instance told to open with one of the
        // plugin's own.
        let said = json!({ "type": "preset-opens", "name": "Warm", "values": values });
        told(&was, &dir, &deleted, &said.to_string());
        let shared = Shared::new(&now);
        start(&now, &dir, &shared);
        assert_eq!([shared.value(0), shared.value(1)], [Some(0.5), Some(0.75)]);
        // A file from before it was kept is where it was between the
        // ends.
        let path = dir.join("Mine.json");
        let mut file = read_preset(&path).unwrap();
        file.as_object_mut().unwrap().remove("meant");
        write_pretty(&path, &file).unwrap();
        assert_eq!(list(&now, &dir)[0]["values"], values);
        let _ = fs::remove_dir_all(&top);
    }

    #[test]
    fn a_star_is_kept_for_any_preset_and_taken_away_again() {
        let (dir, spec, deleted) = (scratch("star"), spec(), Deleted::default());
        let tell = |name: &str, on: bool| {
            let said = json!({ "type": "preset-star", "name": name, "on": on });
            told(&spec, &dir, &deleted, &said.to_string())["starred"].clone()
        };
        assert_eq!(tell("Warm tape", true), json!(["Warm tape"]));
        assert_eq!(tell("Mine", true), json!(["Warm tape", "Mine"]));
        assert_eq!(tell("Mine", true), json!(["Warm tape", "Mine"]), "once");
        assert_eq!(tell("Two\nlines", true), json!(["Warm tape", "Mine"]));
        assert_eq!(tell("Warm tape", false), json!(["Mine"]));
        // It is no preset itself.
        assert_eq!(list(&spec, &dir), Vec::<Value>::new());
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_favourite_is_kept_for_the_list_it_is_in() {
        let top = scratch("favourites");
        let (dir, spec, deleted) = (top.join("Presets"), spec(), Deleted::default());
        let tell = |list: &str, name: &str, on: bool| {
            let said = json!({ "type": "favourite", "list": list, "name": name, "on": on });
            told(&spec, &dir, &deleted, &said.to_string())["favourites"].clone()
        };
        assert_eq!(
            tell("plugins", "Echo.clap", true),
            json!({ "plugins": ["Echo.clap"] })
        );
        tell("plugins", "Room.clap", true);
        let both = json!({ "plugins": ["Echo.clap", "Room.clap"], "takes": ["Room.clap"] });
        assert_eq!(tell("takes", "Room.clap", true), both);
        assert_eq!(tell("takes", "Room.clap", true), both, "once");
        for bad in ["", "Two\nlines", "A\ttab"] {
            assert_eq!(tell("takes", bad, true), both, "{bad:?}");
            assert_eq!(tell(bad, "Room.clap", true), both, "{bad:?}");
        }
        assert_eq!(
            tell("plugins", "Echo.clap", false),
            json!({ "plugins": ["Room.clap"], "takes": ["Room.clap"] })
        );
        // It is no preset, nor beside them.
        assert_eq!(list(&spec, &dir), Vec::<Value>::new());
        assert_eq!(fs::read_dir(&dir).unwrap().count(), 0);

        // The oldest go first once there are more than can be kept.
        let many = |at: usize| format!("plugins\tNo {at}\n");
        fs::write(
            top.join(FAVOURITES),
            (0..MOST_FAVOURITES).map(many).collect::<String>(),
        )
        .unwrap();
        let kept = tell("plugins", "Newest", true)["plugins"].clone();
        let kept = kept.as_array().unwrap();
        assert_eq!((kept.len(), &kept[0]), (MOST_FAVOURITES, &json!("No 1")));
        let _ = fs::remove_dir_all(&top);
    }

    #[test]
    fn tags_are_kept_for_any_preset_and_are_few_and_short() {
        let (dir, spec, deleted) = (scratch("tags"), spec(), Deleted::default());
        let tell = |name: &str, tags: Value| {
            let said = json!({ "type": "preset-tag", "name": name, "tags": tags });
            told(&spec, &dir, &deleted, &said.to_string())["tags"].clone()
        };
        assert_eq!(
            tell("Warm tape", json!(["drums", " Dark "])),
            json!({ "Warm tape": ["drums", "Dark"] })
        );
        // Said again they take the place of what was said before, each
        // once however it is written; what is no tag is left out.
        assert_eq!(
            tell("Warm tape", json!(["Bass", "bass", "", "a\tb", 7])),
            json!({ "Warm tape": ["Bass"] })
        );
        let many: Vec<String> = (0..20).map(|n| format!("{n}{}", "x".repeat(40))).collect();
        let kept = tell("Mine", json!(many));
        let kept = kept["Mine"].as_array().unwrap();
        assert_eq!(kept.len(), MOST_TAGS);
        assert_eq!(kept[0].as_str().unwrap().len(), LONGEST_TAG);
        tell("Mine", json!([]));
        assert_eq!(
            tell("Two\nlines", json!(["x"])),
            json!({ "Warm tape": ["Bass"] })
        );
        assert_eq!(list(&spec, &dir), Vec::<Value>::new());
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn presets_sorted_into_folders_are_found_and_stay_where_they_are() {
        let (dir, spec, deleted) = (scratch("folders"), spec(), Deleted::default());
        let tell = |said: Value| told(&spec, &dir, &deleted, &said.to_string());
        let save = |name: &str, to: f64| {
            tell(json!({ "type": "preset-save", "name": name, "values": { "a": to } }))
        };
        save("Kick", 0.1);
        save("Snare", 0.2);
        // By hand, as a person does: into a folder, and one a level too
        // deep, and a copy of another left behind.
        fs::create_dir_all(dir.join("Drums/Old")).unwrap();
        fs::rename(dir.join("Kick.json"), dir.join("Drums/Kick.json")).unwrap();
        fs::copy(dir.join("Snare.json"), dir.join("Drums/Snare.json")).unwrap();
        fs::copy(dir.join("Snare.json"), dir.join("Drums/Old/Tom.json")).unwrap();
        let rows = |all: &Value| -> Vec<(String, Value, f64)> {
            let row = |row: &Value| {
                let name = row["name"].as_str().unwrap().to_owned();
                (
                    name,
                    row["folder"].clone(),
                    row["values"]["a"].as_f64().unwrap(),
                )
            };
            all["list"].as_array().unwrap().iter().map(row).collect()
        };
        let drums = json!("Drums");
        let snare = ("Snare".to_owned(), Value::Null, 0.2);
        // Saved over, tagged and deleted, and put back, where it is.
        let all = save("Kick", 0.7);
        assert_eq!(
            rows(&all),
            [("Kick".into(), drums.clone(), 0.7), snare.clone()]
        );
        assert!(!dir.join("Kick.json").exists());
        let all = tell(json!({ "type": "preset-tag", "name": "Kick", "tags": ["Low"] }));
        assert_eq!(all["tags"]["Kick"], json!(["Low"]));
        let all = tell(json!({ "type": "preset-opens", "name": "Kick" }));
        assert_eq!(all["opens"], "Kick");
        let all = tell(json!({ "type": "preset-delete", "name": "Kick" }));
        assert_eq!(rows(&all), std::slice::from_ref(&snare));
        let all = tell(json!({ "type": "preset-back", "name": "Kick" }));
        assert_eq!(rows(&all), [("Kick".into(), drums, 0.7), snare]);
        fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn a_preset_is_called_something_else_and_keeps_all_it_had() {
        let (dir, spec, deleted) = (scratch("rename"), spec(), Deleted::default());
        let tell = |said: Value| told(&spec, &dir, &deleted, &said.to_string());
        for name in ["Kick", "Snare"] {
            tell(json!({ "type": "preset-save", "name": name, "values": { "a": 0.3 } }));
        }
        tell(json!({ "type": "preset-star", "name": "Kick", "on": true }));
        tell(json!({ "type": "preset-tag", "name": "Kick", "tags": ["Low"] }));
        tell(json!({ "type": "preset-opens", "name": "Kick" }));
        let call = |name: &str, to: &str| {
            let all = tell(json!({ "type": "preset-rename", "name": name, "to": to }));
            let names = all["list"].as_array().unwrap().iter();
            let names: Vec<_> = names.map(|row| row["name"].as_str().unwrap()).collect();
            (names.join(" "), all.clone())
        };
        let (names, all) = call("Kick", "Boom");
        assert_eq!(names, "Boom Snare");
        assert_eq!(all["starred"], json!(["Boom"]));
        assert_eq!(all["tags"], json!({ "Boom": ["Low"] }));
        assert_eq!(all["opens"], "Boom");
        // Only its capitals; and not over another, or to no name.
        assert_eq!(call("Boom", "BOOM").0, "BOOM Snare");
        for to in ["Snare", " ", "///"] {
            assert_eq!(call("BOOM", to).0, "BOOM Snare", "{to}");
        }
        fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn a_presets_tags_go_where_its_file_is_sent() {
        let (mine, theirs) = (scratch("tags-mine"), scratch("tags-theirs"));
        let (spec, deleted) = (spec(), Deleted::default());
        let tell =
            |dir: &Path, said: Value| told(&spec, dir, &deleted, &said.to_string())["tags"].clone();
        let save = |dir: &Path| {
            let said = json!({ "type": "preset-save", "name": "Night drive", "values": {} });
            tell(dir, said)
        };
        let tag = |dir: &Path, tags: Value| {
            let said = json!({ "type": "preset-tag", "name": "Night drive", "tags": tags });
            tell(dir, said)
        };
        save(&mine);
        let tagged = json!({ "Night drive": ["bass", "Dark"] });
        assert_eq!(tag(&mine, json!(["bass", "Dark"])), tagged);
        // Saved over, it is tagged as it was.
        assert_eq!(save(&mine), tagged);

        // Someone else has it by its file alone, and can change them.
        fs::create_dir_all(&theirs).unwrap();
        fs::copy(mine.join("Night drive.json"), theirs.join("Sent.json")).unwrap();
        let there: Value = serde_json::from_str(&message(&spec, &theirs)).unwrap();
        assert_eq!(there["tags"], tagged);
        fs::rename(theirs.join("Sent.json"), theirs.join("Night drive.json")).unwrap();
        assert_eq!(tag(&theirs, json!([])), json!({}));

        // Deleted and put back, they come with it.
        let on = |what: &str| json!({ "type": what, "name": "Night drive" });
        assert_eq!(tell(&mine, on("preset-delete")), json!({}));
        assert_eq!(tell(&mine, on("preset-back")), tagged);

        // One tagged before its file held them has them still, and takes
        // them in with it the next time it is saved.
        fs::write(theirs.join(TAGS), "Night drive\tsoft\n").unwrap();
        fs::write(
            theirs.join("Night drive.json"),
            r#"{"name":"Night drive","values":{}}"#,
        )
        .unwrap();
        let soft = json!({ "Night drive": ["soft"] });
        assert_eq!(save(&theirs), soft);
        fs::remove_file(theirs.join(TAGS)).unwrap();
        assert_eq!(save(&theirs), soft);

        // A stranger's file says no more than a person could.
        let long = "x".repeat(99);
        let file = json!({ "name": "Odd", "values": {}, "tags": [7, "a\nb", "Lo", "lo", long] });
        fs::write(theirs.join("Odd.json"), file.to_string()).unwrap();
        let odd: Value = serde_json::from_str(&message(&spec, &theirs)).unwrap();
        assert_eq!(odd["tags"]["Odd"], json!(["Lo", "x".repeat(LONGEST_TAG)]));
        for dir in [mine, theirs] {
            let _ = fs::remove_dir_all(&dir);
        }
    }

    #[test]
    fn a_preset_whose_parts_are_spoiled_is_its_settings() {
        let (dir, spec) = (scratch("spoiled"), patterned());
        fs::create_dir_all(&dir).unwrap();
        let cases = [
            r#"{"pattern":"***"}"#,
            r#"{"Not A Name":"Zg=="}"#,
            "7",
            "{}",
        ];
        for parts in cases {
            let text = format!(r#"{{"name":"Mine","values":{{"a":0.5}},"parts":{parts}}}"#);
            fs::write(dir.join("Mine.json"), text).unwrap();
            let all = list(&spec, &dir);
            assert_eq!(all, [json!({ "name": "Mine", "values": { "a": 0.5 } })]);
            assert_eq!(parts_of(&spec, &dir, "Mine"), None, "{parts}");
        }
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn presets_come_back_by_name_and_other_files_are_skipped() {
        let dir = scratch("list");
        for name in ["beta", "Alpha"] {
            save(&spec(), &dir, name, &json!({ "gain": 0.5 }), None).unwrap();
        }
        fs::write(dir.join("notes.txt"), "not one").unwrap();
        fs::write(dir.join("broken.json"), "{").unwrap();

        let names: Vec<_> = list(&spec(), &dir)
            .iter()
            .map(|p| p["name"].as_str().unwrap().to_owned())
            .collect();
        assert_eq!(names, ["Alpha", "beta"]);
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn anything_but_a_preset_message_is_not_ours() {
        let dir = scratch("other");

        let not = [
            r#"{"type":"set","id":1,"value":0.5}"#,
            "nonsense",
            r#"{"type":"preset-save","name":"/"}"#,
        ];
        for text in not {
            let said = handle(&spec(), &dir, &Deleted::default(), text, unasked);
            assert_eq!(said, None, "{text}");
        }
        assert!(!dir.exists());
    }
}
