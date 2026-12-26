//! Which song a plugin is in (`docs/decisions/0022`). No format makes
//! a host say, so whoever will is asked in turn: the state's own path,
//! a CLAP host that tells where a plugin is, and the title of the
//! host's own window.

use std::path::Path;

// What a host saves a project as, for telling a project's path from a
// preset's, and a title that has the file's name from one that has
// words of the host's own.
const PROJECTS: &[&str] = &[
    "cpr",
    "npr",
    "rpp",
    "als",
    "bwproject",
    "flp",
    "song",
    "ptx",
    "reason",
    "logicx",
    "dorico",
    "mon",
    "cwp",
    "vip",
];

// The hosts whose title is known, by the start of their program's
// name; what of their own is in it, before the song's name or after.
const HOSTS: &[(&str, Side, &str)] = &[
    ("cubase", Side::After, " project"),
    ("nuendo", Side::After, " project"),
    ("reaper", Side::Before, " - reaper"),
    ("ableton", Side::Before, " - ableton live"),
    ("bitwig", Side::Before, " - bitwig studio"),
    ("fl", Side::Before, " - fl studio"),
    ("studio one", Side::After, "studio one"),
    ("studio pro", Side::After, "studio pro"),
];

#[derive(Clone, Copy, PartialEq)]
enum Side {
    // The song comes before the host's own words, or after them.
    Before,
    After,
}

// Without what marks a project as changed, and the file's extension.
fn trimmed(name: &str) -> Option<String> {
    let name = name.split(" [").next().unwrap_or(name);
    let name = name.trim_matches(|c: char| c.is_whitespace() || "*•-:".contains(c));
    let name = match name.rsplit_once('.') {
        Some((stem, end)) if PROJECTS.contains(&end.to_lowercase().as_str()) => stem.trim_end(),
        _ => name,
    };
    (!name.is_empty()).then(|| name.to_string())
}

/// The song saved at `path`, if that is a project and not a preset.
pub fn of_path(path: &str) -> Option<String> {
    let path = Path::new(path.trim());
    let end = path.extension()?.to_str()?.to_lowercase();
    PROJECTS.contains(&end.as_str()).then_some(())?;
    trimmed(path.file_stem()?.to_str()?)
}

/// The song in a window's `title`, for the host whose program is
/// `program`. `None` for a host or a title that is not known: a wrong
/// name is worse than none.
pub fn of_title(program: &str, title: &str) -> Option<String> {
    let (program, lower) = (program.to_lowercase(), title.to_lowercase());
    // Lower case can be another length in some scripts, and a place
    // found in one is then no place in the other.
    if lower.len() != title.len() {
        return None;
    }
    let (_, side, mark) = HOSTS.iter().find(|(name, ..)| program.starts_with(name))?;
    match side {
        Side::Before => trimmed(title.get(..lower.rfind(mark)?)?),
        Side::After => {
            let after = title.get(lower.find(mark)? + mark.len()..)?;
            // Past whose copy it is, where the title says.
            let (_, song) = after.split_once(" - ")?;
            trimmed(song)
        }
    }
}

/// The song open in the program this is running in, by its windows.
#[cfg(windows)]
pub fn open() -> Option<String> {
    let program = std::env::current_exe().ok()?;
    let program = program.file_stem()?.to_str()?.to_string();
    // Nothing is asked of a program that is not a host we know.
    HOSTS
        .iter()
        .any(|(name, ..)| program.to_lowercase().starts_with(name))
        .then_some(())?;
    windows::titles()
        .iter()
        .find_map(|title| of_title(&program, title))
}

#[cfg(not(windows))]
pub fn open() -> Option<String> {
    None
}

#[cfg(windows)]
mod windows {
    use crate::window::Hwnd;

    windows_link::link!("user32.dll" "system" fn EnumWindows(
        each: unsafe extern "system" fn(Hwnd, isize) -> i32, with: isize
    ) -> i32);
    windows_link::link!("user32.dll" "system" fn GetWindowThreadProcessId(hwnd: Hwnd, process: *mut u32) -> u32);
    // Not `GetWindowTextW`, which asks the window's own thread and
    // waits for it: this reads what the system has.
    windows_link::link!("user32.dll" "system" fn InternalGetWindowText(hwnd: Hwnd, text: *mut u16, room: i32) -> i32);

    unsafe extern "system" fn each(hwnd: Hwnd, with: isize) -> i32 {
        let all = unsafe { &mut *(with as *mut Vec<String>) };
        let mut process = 0;
        unsafe { GetWindowThreadProcessId(hwnd, &mut process) };
        if process == std::process::id() {
            let mut text = [0u16; 512];
            let got = unsafe { InternalGetWindowText(hwnd, text.as_mut_ptr(), 512) };
            if got > 0 {
                all.push(String::from_utf16_lossy(&text[..got as usize]));
            }
        }
        1
    }

    /// The titles of this program's own top windows, front first.
    pub fn titles() -> Vec<String> {
        let mut all = Vec::new();
        unsafe { EnumWindows(each, &mut all as *mut Vec<String> as isize) };
        all
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_song_is_named_by_its_projects_file_and_not_by_a_presets() {
        let cases = [
            (r"D:\Songs\Slow Water\Slow Water.cpr", Some("Slow Water")),
            ("Slow Water v1.2.rpp", Some("Slow Water v1.2")),
            (r"C:\Presets\Warm.vstpreset", None),
            ("Slow Water", None),
            ("", None),
        ];
        for (path, want) in cases {
            // A path is read by the rules of the system it is on.
            let path = path.replace('\\', "/");
            assert_eq!(of_path(&path).as_deref(), want, "{path:?}");
        }
    }

    #[test]
    fn a_hosts_title_gives_the_song_without_the_hosts_own_words() {
        let cases = [
            (
                "Cubase16",
                "Cubase Pro Project - Slow Water.cpr",
                Some("Slow Water"),
            ),
            (
                "Cubase16",
                "Cubase Pro Project by Someone - Slow Water",
                Some("Slow Water"),
            ),
            (
                "Cubase16",
                "Cubase Version 14.0.10 Project - Slow - Water *",
                Some("Slow - Water"),
            ),
            ("Cubase16", "MixConsole", None),
            (
                "reaper",
                "Slow Water.rpp [modified] - REAPER v7.30 - Licensed",
                Some("Slow Water"),
            ),
            (
                "Ableton Live 12 Suite",
                "Slow Water*  [Slow Water] - Ableton Live 12 Suite",
                Some("Slow Water"),
            ),
            ("FL64", "Slow Water.flp - FL Studio 21", Some("Slow Water")),
            ("Studio One", "Studio One - Slow Water", Some("Slow Water")),
            ("reaper", "REAPER v7.30", None),
            // Not a host we know, whatever its window says.
            ("pluginval", "Slow Water.cpr - pluginval", None),
            // Longer in lower case than as it is written.
            ("reaper", "İ - REAPER v7", None),
        ];
        for (program, title, want) in cases {
            assert_eq!(of_title(program, title).as_deref(), want, "{title:?}");
        }
    }

    #[test]
    fn a_program_that_is_no_host_we_know_has_no_song() {
        assert_eq!(open(), None);
    }
}
