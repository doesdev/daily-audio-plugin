//! What there is to hold, by the names of the files alone. No library
//! is opened to make the list: a scan is where a host is brought down
//! by a plugin nobody asked for.

use std::path::{Path, PathBuf};

// Makers keep theirs in a folder of their own, and some a folder in
// that. Not deeper, so a link that leads back to itself ends.
const DEEPEST: usize = 4;

/// The two ways a plugin is made that can be held.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Format {
    #[default]
    Clap,
    Vst3,
}

impl Format {
    /// What a file is by its name, if it is either.
    pub fn of(file: &Path) -> Option<Self> {
        let kind = file.extension()?;
        let is = |name: &str| kind.eq_ignore_ascii_case(name);
        match (is("clap"), is("vst3")) {
            (true, _) => Some(Self::Clap),
            (_, true) => Some(Self::Vst3),
            _ => None,
        }
    }

    /// As a person knows it.
    pub fn name(self) -> &'static str {
        match self {
            Self::Clap => "CLAP",
            Self::Vst3 => "VST3",
        }
    }
}

/// A plugin's file, found and not opened.
#[derive(Debug, Clone, PartialEq)]
pub struct Installed {
    /// The file's name, which is nearly always the plugin's.
    pub name: String,
    pub format: Format,
    pub file: PathBuf,
}

/// Where plugins are kept on this machine, as each format says, and
/// anywhere `CLAP_PATH` adds.
pub fn folders() -> Vec<PathBuf> {
    let under = |name: &str, rest: &str| Some(PathBuf::from(std::env::var_os(name)?).join(rest));
    let mut all: Vec<PathBuf> = match cfg!(windows) {
        true => [
            under("COMMONPROGRAMFILES", "CLAP"),
            under("LOCALAPPDATA", "Programs/Common/CLAP"),
            under("COMMONPROGRAMFILES", "VST3"),
            under("LOCALAPPDATA", "Programs/Common/VST3"),
            None,
        ],
        false => [
            under("HOME", ".clap"),
            Some(PathBuf::from("/usr/lib/clap")),
            under("HOME", ".vst3"),
            Some(PathBuf::from("/usr/lib/vst3")),
            Some(PathBuf::from("/usr/local/lib/vst3")),
        ],
    }
    .into_iter()
    .flatten()
    .collect();
    let more = std::env::var_os("CLAP_PATH").unwrap_or_default();
    all.extend(std::env::split_paths(&more).filter(|p| !p.as_os_str().is_empty()));
    all
}

/// Every plugin under `folders`, by name, each file once and a CLAP
/// before a VST3 of the same name.
pub fn installed(folders: &[PathBuf]) -> Vec<Installed> {
    let mut files = Vec::new();
    for folder in folders {
        gather(folder, DEEPEST, &mut files);
    }
    let mut all: Vec<Installed> = files
        .into_iter()
        .filter_map(|file| {
            let name = file.file_stem()?.to_string_lossy().into_owned();
            let format = Format::of(&file)?;
            Some(Installed { name, format, file })
        })
        .collect();
    all.sort_by_cached_key(|one| (one.name.to_lowercase(), one.format, one.file.clone()));
    all.dedup_by(|a, b| a.file == b.file);
    all
}

fn gather(folder: &Path, deeper: usize, files: &mut Vec<PathBuf>) {
    // A folder that is not there, or may not be read, has none.
    let Ok(inside) = std::fs::read_dir(folder) else {
        return;
    };
    for path in inside.flatten().map(|one| one.path()) {
        match (path.is_dir(), Format::of(&path)) {
            // A VST3 may be a folder with its library somewhere in it,
            // and that is not another.
            (false, Some(_)) | (true, Some(Format::Vst3)) => files.push(path),
            (true, _) if deeper > 1 => gather(&path, deeper - 1, files),
            _ => {}
        }
    }
}
