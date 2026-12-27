//! Where cargo has put what it built, for a test or a demo that opens
//! a library of ours as a host would. Nothing that ships asks.
//!
//! Cargo calls the folder it builds in its own affair, and has changed
//! it once (Rust 1.100): a test ran from `deps`, with every library it
//! uses beside it, and now runs from `build/PACKAGE/HASH/out`, with
//! each in a folder of its own. What it leaves in the profile's folder
//! and in `examples` is where it was.

use std::fs;
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

const BUILT_IN: [&str; 3] = ["deps", "build", "examples"];

fn folder_of(program: &Path) -> Option<&Path> {
    let within = |folder: &&Path| {
        let name = folder.file_name().and_then(|name| name.to_str());
        name.is_some_and(|name| BUILT_IN.contains(&name))
    };
    program.ancestors().skip(1).find(within)?.parent()
}

fn made(file: &Path) -> Option<SystemTime> {
    fs::metadata(file).ok()?.modified().ok()
}

fn library_for(program: &Path, package: &str, file: &str) -> Option<PathBuf> {
    let beside = program.with_file_name(file);
    if beside.exists() {
        return Some(beside);
    }
    // There can be several, from other versions and other settings. It
    // was made before the program that uses it, and any made since is
    // some other build's.
    let by = made(program)?;
    let each = fs::read_dir(folder_of(program)?.join("build").join(package)).ok()?;
    let all = each.flatten().filter_map(|one| {
        let library = one.path().join("out").join(file);
        Some((made(&library)?, library))
    });
    let last = all.filter(|(at, _)| *at <= by).max();
    last.map(|(_, library)| library)
}

/// The folder of the profile this program was built for, such as
/// `target/debug`: what cargo was asked for by name is in it, and
/// examples are in its `examples`.
pub fn folder() -> PathBuf {
    let program = std::env::current_exe().expect("a program knows where it runs from");
    let folder = folder_of(&program).map(Path::to_path_buf);
    folder.unwrap_or_else(|| panic!("{program:?} is not where cargo builds"))
}

// What `each` was last touched more than `AN_HOUR` ago goes, as far as
// it will.
const AN_HOUR: Duration = Duration::from_secs(60 * 60);

fn clear_old(folder: &Path, now: SystemTime) {
    let each = fs::read_dir(folder).into_iter().flatten().flatten();
    let old = each.map(|one| one.path()).filter(|one| {
        let since = made(one).and_then(|at| now.duration_since(at).ok());
        since.is_some_and(|since| since > AN_HOUR)
    });
    for one in old {
        let _ = fs::remove_dir_all(one);
    }
}

/// A new folder called `name`, for a test to put a library in and open
/// it from there. It is among what cargo builds and not with the
/// system's own, since Windows lets go of an open library only when the
/// program ends, and each would be left behind for good. Those of an
/// hour ago and more go when the next is asked for.
pub fn scratch(name: &str) -> PathBuf {
    let all = folder().join("scratch");
    clear_old(&all, SystemTime::now());
    let folder = all.join(format!("{name}-{}", std::process::id()));
    fs::create_dir_all(&folder).expect("a folder among what cargo builds");
    folder
}

/// The library `file` of `package`, as it was built for this test of
/// that package.
pub fn library(package: &str, file: &str) -> PathBuf {
    let program = std::env::current_exe().expect("a program knows where it runs from");
    let library = library_for(&program, package, file);
    library.unwrap_or_else(|| panic!("no {file} was built for {program:?}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_profiles_folder_is_found_from_wherever_cargo_runs_a_program() {
        let cases = [
            ("t/debug/deps/suite-1.exe", Some("t/debug")),
            ("t/debug/build/thing/ab12/out/suite-1.exe", Some("t/debug")),
            ("t/release/examples/demo.exe", Some("t/release")),
            // Of a person who keeps their work in a folder called that.
            (
                "build/work/t/debug/deps/suite-1.exe",
                Some("build/work/t/debug"),
            ),
            ("somewhere/else/suite.exe", None),
        ];
        for (program, folder) in cases {
            assert_eq!(
                folder_of(Path::new(program)),
                folder.map(Path::new),
                "{program}"
            );
        }
    }

    #[test]
    fn a_tests_folder_stays_an_hour_and_goes_when_the_next_is_asked_for() {
        let folder = scratch("kit-built-old");
        fs::write(folder.join("a.dll"), "x").unwrap();
        let all = folder.parent().unwrap();
        assert!(all.ends_with("scratch"));
        // Another folder of the same kind, so no other test's is cleared.
        let root = all.join(format!("kit-built-root-{}", std::process::id()));
        let one = root.join("one");
        fs::create_dir_all(&one).unwrap();
        let now = SystemTime::now();
        for (minutes, stays) in [(0, true), (59, true), (61, false)] {
            clear_old(&root, now + Duration::from_secs(60 * minutes));
            assert_eq!(one.exists(), stays, "after {minutes} minutes");
        }
        // A folder that is not there yet is nothing to clear.
        clear_old(&root.join("none"), now);
        for one in [folder, root] {
            fs::remove_dir_all(one).unwrap();
        }
    }

    #[test]
    fn a_tests_own_library_is_found_and_no_other_builds() {
        let root = std::env::temp_dir().join(format!("kit-built-{}", std::process::id()));
        let start = SystemTime::now() - Duration::from_secs(600);
        let put = |at: &str, minute: u64| {
            let path = root.join(at);
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            let file = fs::File::create(&path).unwrap();
            let at = start + Duration::from_secs(60 * minute);
            file.set_modified(at).unwrap();
            path
        };
        put("debug/build/thing/a/out/thing.dll", 1);
        let ours = put("debug/build/thing/b/out/thing.dll", 2);
        put("debug/build/thing/c/out/other.dll", 3);
        let suite = put("debug/build/thing/d/out/suite.exe", 4);
        put("debug/build/thing/e/out/thing.dll", 5);
        // Left by a Rust before the change.
        put("debug/deps/thing.dll", 0);
        assert_eq!(library_for(&suite, "thing", "thing.dll"), Some(ours));
        assert_eq!(library_for(&suite, "thing", "gone.dll"), None);

        let before = put("debug/deps/suite.exe", 0);
        let beside = root.join("debug/deps/thing.dll");
        assert_eq!(library_for(&before, "thing", "thing.dll"), Some(beside));
        let _ = fs::remove_dir_all(&root);
    }
}
