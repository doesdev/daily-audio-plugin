//! The host's own preset list (`docs/decisions/0022`). The VST3 format
//! fixes where a plugin's presets are, so copies of ours put there are
//! in the host's list too, and what a person saved with the host's own
//! button is there for our browser to list.
//!
//! Only what bears our mark is ever written over or taken away: the
//! folder is the host's and the person's before it is ours.

use crate::presets;
use crate::songs::{self, Kept};
use crate::vstpreset::{self, EXTENSION, Preset};
use kit::state::Adopt;
use kit::{Parts, Spec};
use serde_json::{Value, json};
use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};

/// Which choice says what of ours is there.
pub const CHOICE: &str = "host-presets";
const MARK: &str = "DapCopy";
const MINE: &str = "Mine";
const SONGS: &str = "Songs";

/// What of ours is in the host's list.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub enum Shown {
    /// Nothing: the folder is not touched.
    #[default]
    Nothing,
    /// A person's own presets.
    Mine,
    /// Those, and what each song used.
    Songs,
}

impl Shown {
    pub fn of(choice: &str) -> Self {
        match choice {
            "mine" => Self::Mine,
            "songs" => Self::Songs,
            _ => Self::Nothing,
        }
    }

    /// As the choices in `file` have it.
    pub fn kept(file: Option<&Path>) -> Self {
        let kept = file.map(crate::choices::kept).unwrap_or_default();
        let said = kept.iter().find(|(key, _)| key == CHOICE);
        said.map_or(Self::Nothing, |(_, value)| Self::of(value))
    }
}

// As the format has names in a path.
fn named(name: &str) -> String {
    let swap = |c: char| if "\\*?/:<>|\"".contains(c) { '_' } else { c };
    name.chars().map(swap).collect()
}

/// Where a host looks for this plugin's presets, for whoever is
/// running this.
pub fn dir(spec: &Spec) -> Option<PathBuf> {
    let presets = documents()?.join("VST3 Presets");
    Some(
        presets
            .join(named(spec.info.vendor))
            .join(named(spec.info.name)),
    )
}

// Asked of the system: it is often not under the home folder.
#[cfg(windows)]
fn documents() -> Option<PathBuf> {
    use std::ffi::{OsString, c_void};
    use std::os::windows::ffi::OsStringExt;
    #[repr(C)]
    struct Id(u32, u16, u16, [u8; 8]);
    windows_link::link!("shell32.dll" "system" fn SHGetKnownFolderPath(
        id: *const Id, flags: u32, token: *mut c_void, path: *mut *mut u16
    ) -> i32);
    windows_link::link!("ole32.dll" "system" fn CoTaskMemFree(memory: *const c_void));
    // FOLDERID_Documents.
    let id = Id(
        0xFDD3_9AD0,
        0x238F,
        0x46AF,
        [0xAD, 0xB4, 0x6C, 0x85, 0x48, 0x03, 0x69, 0xC7],
    );
    let mut path = std::ptr::null_mut();
    let got = unsafe { SHGetKnownFolderPath(&id, 0, std::ptr::null_mut(), &mut path) };
    let found = (got >= 0 && !path.is_null()).then(|| {
        let long = (0..).take_while(|n| unsafe { *path.add(*n) } != 0).count();
        PathBuf::from(OsString::from_wide(unsafe {
            std::slice::from_raw_parts(path, long)
        }))
    });
    unsafe { CoTaskMemFree(path.cast()) };
    found
}

#[cfg(not(windows))]
fn documents() -> Option<PathBuf> {
    None
}

// Where a preset is taken from another song, how it was sent and what
// it was keyed by is that song's: left as this plugin starts.
fn without_sending(spec: &Spec, values: &mut [f64]) {
    if !spec.sender {
        let kits = values.iter_mut().zip(spec.params).skip(spec.own);
        kits.for_each(|(value, row)| *value = row.default_norm());
    }
}

fn file_of(spec: &Spec, state: Vec<u8>, comment: &str) -> Vec<u8> {
    let about = [
        ("MediaType", "VstPreset"),
        ("PlugInName", spec.info.name),
        ("PlugInVendor", spec.info.vendor),
        ("MediaComment", comment),
        (MARK, "1"),
    ];
    vstpreset::encode(&Preset {
        class: vstpreset::class(spec.info),
        state,
        about: about
            .map(|(id, v)| (id.to_string(), v.to_string()))
            .to_vec(),
    })
}

fn mine(spec: &Spec, from: &Path) -> Vec<(PathBuf, Vec<u8>)> {
    let one = |preset: Value| {
        let name = presets::file_name(preset["name"].as_str()?)?;
        let name = name.trim_end_matches(".json");
        let given = |key: &str| preset["values"].get(key).and_then(Value::as_f64);
        let mut values: Vec<f64> = spec
            .params
            .iter()
            .map(|p| given(p.key).unwrap_or(p.default_norm()))
            .collect();
        without_sending(spec, &mut values);
        let parts = presets::parts_of(spec, from, name).unwrap_or_default();
        let state = kit::state::encode_whole(spec, &values, &[], &[], &parts);
        let bytes = file_of(spec, state, &songs::in_words(spec, &values, &parts));
        Some((Path::new(MINE).join(format!("{name}.{EXTENSION}")), bytes))
    };
    presets::list(spec, from)
        .into_iter()
        .filter_map(one)
        .collect()
}

// Its name says where it was as well as its folder does: a host may
// show the folders as one long list, where fifty of them would be
// called after the plugin.
fn used(spec: &Spec, adopt: Adopt, kept: Kept) -> Option<(PathBuf, Vec<u8>)> {
    let mut loaded = kit::state::load(spec, adopt, &kept.preset.state)?;
    without_sending(spec, &mut loaded.values);
    let (learnt, links) = (&loaded.learnt, &loaded.links);
    let state = kit::state::encode_whole(spec, &loaded.values, learnt, links, &loaded.parts);
    let own = match kept.name == spec.info.name {
        true => String::new(),
        false => format!(", {}", kept.name),
    };
    let name = format!("{}, {}{own}.{EXTENSION}", kept.channel, kept.song);
    let words = songs::in_words(spec, &loaded.values, &loaded.parts);
    let bytes = file_of(spec, state, &words);
    Some((Path::new(SONGS).join(&kept.song).join(name), bytes))
}

// Every preset file under `dir`, as deep as we make them.
fn under(dir: &Path, deep: usize) -> Vec<PathBuf> {
    let all = fs::read_dir(dir).into_iter().flatten().flatten();
    all.map(|entry| entry.path())
        .flat_map(|path| match path.is_dir() {
            true if deep > 0 => under(&path, deep - 1),
            true => Vec::new(),
            false => vec![path],
        })
        .filter(|path| path.extension().is_some_and(|e| e == EXTENSION))
        .collect()
}
const DEEP: usize = 3;

fn read(path: &Path) -> Option<Preset> {
    let small = fs::metadata(path).is_ok_and(|m| m.len() <= songs::LARGEST);
    vstpreset::decode(&small.then(|| fs::read(path).ok()).flatten()?)
}

/// Has the host's folder `dir` hold just what `shown` says of the
/// presets in `own` and the songs in `root`: what is new is written,
/// and what bears our mark and is there no more is taken away.
pub fn sync(
    dir: &Path,
    own: Option<&Path>,
    root: Option<&Path>,
    shown: Shown,
    spec: &Spec,
    adopt: Adopt,
) {
    let mut wanted: HashMap<PathBuf, Vec<u8>> = HashMap::new();
    if let Some(own) = own.filter(|_| shown != Shown::Nothing) {
        wanted.extend(mine(spec, own));
    }
    if let Some(root) = root.filter(|_| shown == Shown::Songs) {
        let all = songs::kept(root, Some(spec)).into_iter();
        wanted.extend(all.filter_map(|kept| used(spec, adopt, kept)));
    }
    let ours = |path: &Path| read(path).is_some_and(|p| p.about(MARK).is_some());
    for part in [MINE, SONGS] {
        for path in under(&dir.join(part), DEEP) {
            let still = path
                .strip_prefix(dir)
                .is_ok_and(|at| wanted.contains_key(at));
            if !still && ours(&path) && fs::remove_file(&path).is_ok() {
                songs::sweep(dir, path.parent());
            }
        }
    }
    for (at, bytes) in wanted {
        let path = dir.join(at);
        // One a person made their own by saving over it stays theirs.
        let is = fs::read(&path).ok();
        if is.is_none() || (is.as_ref() != Some(&bytes) && ours(&path)) {
            let _ = songs::write(&path, &bytes);
        }
    }
}

// Where a file of the host's is in its folder, as a page asks by it.
fn id_of(dir: &Path, path: &Path) -> Option<String> {
    Some(path.strip_prefix(dir).ok()?.to_str()?.replace('\\', "/"))
}

/// What the file a page knows as `id` carries.
pub fn parts_at(dir: &Path, id: &str, spec: &Spec, adopt: Adopt) -> Option<Parts> {
    // Looked for among those there are, so that a page can ask for
    // nothing else.
    let mut all = under(dir, DEEP).into_iter();
    let path = all.find(|path| id_of(dir, path).as_deref() == Some(id))?;
    let preset = read(&path).filter(|p| p.class == vstpreset::class(spec.info))?;
    spec.carried(&kit::state::load(spec, adopt, &preset.state)?.parts)
}

/// What a person saved there with the host's own button, as the page
/// is told of it.
pub fn message(dir: &Path, spec: &Spec, adopt: Adopt) -> String {
    let class = vstpreset::class(spec.info);
    let one = |path: PathBuf| {
        let preset = read(&path).filter(|p| p.class == class && p.about(MARK).is_none())?;
        let loaded = kit::state::load(spec, adopt, &preset.state)?;
        let mut row = json!({
            "id": id_of(dir, &path)?,
            "name": path.file_stem()?.to_str()?,
            "values": songs::values_of(spec, &loaded.values),
        });
        presets::told_of(&mut row, Some(spec), &loaded.parts);
        Some(row)
    };
    let mut list: Vec<Value> = under(dir, DEEP).into_iter().filter_map(one).collect();
    list.sort_by_key(|preset| preset["name"].as_str().map(str::to_lowercase));
    json!({ "type": "host-presets", "list": list }).to_string()
}

#[cfg(test)]
mod tests;
