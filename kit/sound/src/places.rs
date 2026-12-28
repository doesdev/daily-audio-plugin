//! Where on this computer the files are that sounds were cut from.
//!
//! A project and a preset keep a sound and never a path (0027): a path
//! breaks when a folder is moved, says whose computer it was, and means
//! nothing on another. So where each came from is written here, on this
//! computer alone, under the sound's own id. A sound from a project
//! that is opened again finds its file by it, and one that is not
//! listed, or whose file has gone, is what it was without.

use serde_json::{Value, json};
use std::cmp::Ordering;
use std::path::{Path, PathBuf};

/// The most that are remembered: past it the oldest goes.
const MOST: usize = 500;
/// What the page reads (`isSound` in `sound-file.js`).
const KINDS: [&str; 11] = [
    "wav", "wave", "aif", "aiff", "aifc", "flac", "mp3", "m4a", "ogg", "oga", "opus",
];

/// The part of a file that a sound is, in seconds.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Place {
    pub file: PathBuf,
    pub from: f64,
    pub long: f64,
}

/// The list of them, in a file of its own, read each time it is asked:
/// another instance, or another host, may have written since.
pub(crate) struct Places(Option<PathBuf>);

impl Default for Places {
    fn default() -> Self {
        Self::installed()
    }
}

impl Places {
    /// Beside what else is kept for every editor on this computer.
    pub fn installed() -> Self {
        let home = || std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".local/share"));
        let base = std::env::var_os("LOCALAPPDATA")
            .or_else(|| std::env::var_os("XDG_DATA_HOME"))
            .map(PathBuf::from)
            .or_else(home);
        Self(base.map(|base| base.join(kit::HOME).join("sounds.json")))
    }

    pub fn at(file: PathBuf) -> Self {
        Self(Some(file))
    }

    fn all(&self) -> Vec<Value> {
        let text = self.0.as_ref().and_then(|at| std::fs::read(at).ok());
        text.and_then(|text| serde_json::from_slice(&text).ok())
            .unwrap_or_default()
    }

    pub fn find(&self, id: &str) -> Option<Place> {
        let all = self.all();
        let one = all.iter().rev().find(|one| one["id"] == id)?;
        Some(Place {
            file: PathBuf::from(one["file"].as_str()?),
            from: one["from"].as_f64()?,
            long: one["long"].as_f64()?,
        })
    }

    /// One that cannot be written is one that is not found again, and
    /// nothing more.
    pub fn keep(&self, id: &str, place: &Place) {
        let (Some(at), Some(file)) = (self.0.as_ref(), place.file.to_str()) else {
            return;
        };
        let one = json!({ "id": id, "file": file, "from": place.from, "long": place.long });
        let mut all = self.all();
        if all.last() == Some(&one) {
            return;
        }
        all.retain(|had| had["id"] != id);
        all.push(one);
        all.drain(..all.len().saturating_sub(MOST));
        // Beside it and then in its place, so that nobody reads half.
        let beside = at.with_extension(format!("{}.new", std::process::id()));
        let _ = at.parent().map(std::fs::create_dir_all);
        if std::fs::write(&beside, Value::from(all).to_string()).is_ok()
            && std::fs::rename(&beside, at).is_err()
        {
            let _ = std::fs::remove_file(&beside);
        }
    }
}

/// Every sound in the folder `file` is in, in the order a person's own
/// list of them has.
pub(crate) fn beside(file: &Path) -> Vec<PathBuf> {
    let is_one = |file: &Path| {
        let kind = file.extension().map(|kind| kind.to_string_lossy());
        kind.is_some_and(|kind| KINDS.iter().any(|one| kind.eq_ignore_ascii_case(one)))
    };
    let folder = file.parent().and_then(|dir| std::fs::read_dir(dir).ok());
    let mut all: Vec<(String, PathBuf)> = folder
        .into_iter()
        .flatten()
        .flatten()
        .map(|one| one.path())
        // One a Mac left beside each of its own, which is no sound.
        .filter(|one| is_one(one) && !called(one).starts_with("._"))
        .map(|one| (called(&one).to_lowercase(), one))
        .collect();
    all.sort_by(|(a, _), (b, _)| in_order(a, b));
    all.into_iter().map(|(_, one)| one).collect()
}

pub(crate) fn called(file: &Path) -> String {
    file.file_name()
        .map_or_else(String::new, |name| name.to_string_lossy().into_owned())
}

// By letter, and by number where both have one, so 2 is before 10.
fn in_order(a: &str, b: &str) -> Ordering {
    let number = |x: &str| {
        let long = x.bytes().take_while(u8::is_ascii_digit).count();
        let plain = x[..long].trim_start_matches('0');
        (long, (plain.len(), plain.to_string()))
    };
    let (mut left, mut right) = (a, b);
    while let (Some(x), Some(y)) = (left.chars().next(), right.chars().next()) {
        let ((long_x, of_x), (long_y, of_y)) = (number(left), number(right));
        let (said, by) = match long_x > 0 && long_y > 0 {
            true => (of_x.cmp(&of_y), (long_x, long_y)),
            false => (x.cmp(&y), (x.len_utf8(), y.len_utf8())),
        };
        if said != Ordering::Equal {
            return said;
        }
        (left, right) = (&left[by.0..], &right[by.1..]);
    }
    // Alike to the end of one: the shorter first, and then as written.
    left.len().cmp(&right.len()).then_with(|| a.cmp(b))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_folder_is_in_the_order_a_person_reads_it_in() {
        let mut all = ["tap 10", "tap 2", "kick", "tap 02b", "tap", "tap 1", "élan"];
        all.sort_by(|a, b| in_order(a, b));
        let want = ["kick", "tap", "tap 1", "tap 2", "tap 02b", "tap 10", "élan"];
        assert_eq!(all, want);
    }

    #[test]
    fn what_was_kept_is_found_and_the_oldest_goes() {
        let dir = std::env::temp_dir().join(format!("kit-places-{}", std::process::id()));
        let places = Places::at(dir.join("here").join("sounds.json"));
        assert_eq!(places.find("1"), None);
        let place = |n: usize| Place {
            file: PathBuf::from(format!("C:/taps/{n}.wav")),
            from: 0.1 * n as f64,
            long: 1.5,
        };
        for n in 0..MOST + 2 {
            places.keep(&n.to_string(), &place(n));
        }
        places.keep("7", &place(8));
        assert_eq!(places.find("1"), None);
        assert_eq!(places.find("2"), Some(place(2)));
        assert_eq!(places.find("7"), Some(place(8)), "the newest of one id");
        assert_eq!(places.all().len(), MOST);
        // What is no list is as none, and is written over.
        std::fs::write(dir.join("here/sounds.json"), "{").unwrap();
        assert_eq!(places.find("2"), None);
        places.keep("2", &place(2));
        assert_eq!(places.find("2"), Some(place(2)));
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
