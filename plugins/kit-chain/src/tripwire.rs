//! What a plugin that brings the host down leaves behind. Its name is
//! written to a small file before anything of its is run for the first
//! time, and taken out when that has gone well. A name that is still
//! there when nobody holds the file any more belongs to one that never
//! came back.

use std::fs::{File, OpenOptions};
use std::io::{Read, Seek, Write};
use std::path::{Path, PathBuf};
use std::sync::Mutex;

/// The names that brought a host down, a line each.
const STOPPED: &str = "Stopped.txt";

pub struct Tripwire {
    folder: PathBuf,
    // One for each host that runs, held for as long as it does: a
    // system lets go of it whatever way the host ends.
    mine: Mutex<Option<(PathBuf, File)>>,
}

fn names(path: &Path) -> Vec<String> {
    let text = std::fs::read_to_string(path).unwrap_or_default();
    let lines = text.lines().map(str::trim).filter(|line| !line.is_empty());
    lines.map(str::to_string).collect()
}

impl Tripwire {
    /// One that keeps its files in `folder`. What a host that is gone
    /// left there is gathered.
    pub fn new(folder: PathBuf) -> Self {
        let wire = Self {
            folder,
            mine: Mutex::new(None),
        };
        wire.gather();
        wire
    }

    fn gather(&self) {
        let left = std::fs::read_dir(&self.folder).into_iter().flatten();
        for path in left.flatten().map(|one| one.path()) {
            if path.extension().is_none_or(|kind| kind != "wire") {
                continue;
            }
            let Ok(mut file) = OpenOptions::new().read(true).write(true).open(&path) else {
                continue;
            };
            // Another host's, which is running.
            if file.try_lock().is_err() {
                continue;
            }
            let mut name = String::new();
            let _ = file.read_to_string(&mut name);
            drop(file);
            if !name.trim().is_empty() {
                self.stopped_by(name.trim());
            }
            let _ = std::fs::remove_file(&path);
        }
    }

    fn stopped_by(&self, name: &str) {
        let path = self.folder.join(STOPPED);
        let mut all = names(&path);
        if !all.iter().any(|has| has == name) {
            all.push(name.to_string());
            let _ = std::fs::write(path, all.join("\n") + "\n");
        }
    }

    /// Whether `name` stopped a host and has not been tried since.
    pub fn stopped(&self, name: &str) -> bool {
        names(&self.folder.join(STOPPED))
            .iter()
            .any(|has| has == name)
    }

    /// A person says to try it again.
    pub fn forgive(&self, name: &str) {
        let path = self.folder.join(STOPPED);
        let left: Vec<String> = names(&path).into_iter().filter(|has| has != name).collect();
        let _ = match left.is_empty() {
            true => std::fs::remove_file(path),
            false => std::fs::write(path, left.join("\n") + "\n"),
        };
    }

    // The file of this host's, made the first time it is wanted.
    fn say(&self, name: &str) -> std::io::Result<()> {
        let mut mine = self.mine.lock().unwrap_or_else(|e| e.into_inner());
        if mine.is_none() {
            std::fs::create_dir_all(&self.folder)?;
            // More than one chain in a host, and more than one host.
            let unlike = &raw const *self as usize;
            let name = format!("{}-{unlike:x}.wire", std::process::id());
            let path = self.folder.join(name);
            let file = OpenOptions::new()
                .create(true)
                .truncate(true)
                .write(true)
                .open(&path)?;
            file.try_lock()?;
            *mine = Some((path, file));
        }
        if let Some((_, file)) = mine.as_mut() {
            file.set_len(0)?;
            file.rewind()?;
            file.write_all(name.as_bytes())?;
            file.sync_data()?;
        }
        Ok(())
    }

    /// Does `with`, which runs something of `name`'s. Where the file
    /// cannot be written it is done all the same.
    pub fn over<R>(&self, name: &str, with: impl FnOnce() -> R) -> R {
        let _ = self.say(name);
        let done = with();
        let _ = self.say("");
        done
    }
}

impl Drop for Tripwire {
    fn drop(&mut self) {
        let mut mine = self.mine.lock().unwrap_or_else(|e| e.into_inner());
        if let Some((path, file)) = mine.take() {
            drop(file);
            let _ = std::fs::remove_file(path);
        }
    }
}
