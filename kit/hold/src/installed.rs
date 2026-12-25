//! What there is to hold, by the names of the files alone. No library
//! is opened to make the list: a scan is where a host is brought down
//! by a plugin nobody asked for.

use std::path::{Path, PathBuf};

// Makers keep theirs in a folder of their own, and some a folder in
// that. Not deeper, so a link that leads back to itself ends.
const DEEPEST: usize = 4;

/// A plugin's file, found and not opened.
#[derive(Debug, Clone, PartialEq)]
pub struct Installed {
    /// The file's name, which is nearly always the plugin's.
    pub name: String,
    pub file: PathBuf,
}

/// Where CLAPs are kept on this machine, as the format says, and
/// anywhere `CLAP_PATH` adds.
pub fn folders() -> Vec<PathBuf> {
    let under = |name: &str, rest: &str| Some(PathBuf::from(std::env::var_os(name)?).join(rest));
    let mut all: Vec<PathBuf> = match cfg!(windows) {
        true => [
            under("COMMONPROGRAMFILES", "CLAP"),
            under("LOCALAPPDATA", "Programs/Common/CLAP"),
        ],
        false => [under("HOME", ".clap"), Some(PathBuf::from("/usr/lib/clap"))],
    }
    .into_iter()
    .flatten()
    .collect();
    let more = std::env::var_os("CLAP_PATH").unwrap_or_default();
    all.extend(std::env::split_paths(&more).filter(|p| !p.as_os_str().is_empty()));
    all
}

/// Every CLAP under `folders`, by name, each file once.
pub fn installed(folders: &[PathBuf]) -> Vec<Installed> {
    let mut files = Vec::new();
    for folder in folders {
        gather(folder, DEEPEST, &mut files);
    }
    let mut all: Vec<Installed> = files
        .into_iter()
        .filter_map(|file| {
            let name = file.file_stem()?.to_string_lossy().into_owned();
            Some(Installed { name, file })
        })
        .collect();
    all.sort_by(|a, b| (a.name.to_lowercase(), &a.file).cmp(&(b.name.to_lowercase(), &b.file)));
    all.dedup_by(|a, b| a.file == b.file);
    all
}

fn gather(folder: &Path, deeper: usize, files: &mut Vec<PathBuf>) {
    // A folder that is not there, or may not be read, has none.
    let Ok(inside) = std::fs::read_dir(folder) else {
        return;
    };
    for path in inside.flatten().map(|one| one.path()) {
        let is_one = path
            .extension()
            .is_some_and(|x| x.eq_ignore_ascii_case("clap"));
        match path.is_dir() {
            false if is_one => files.push(path),
            true if deeper > 1 => gather(&path, deeper - 1, files),
            _ => {}
        }
    }
}
