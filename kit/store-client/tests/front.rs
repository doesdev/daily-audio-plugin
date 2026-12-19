//! The store through its front door: the library built and loaded as
//! a plugin loads it, by more than one opener and more than one
//! process.

use kit_store_client::testing::library;
use kit_store_client::{ABI, Client, LIBRARY, Missing, agrees, home_in};
use std::path::{Path, PathBuf};
use std::process::Command;

fn fresh(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("kit-store-front-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir.join("store.db")
}

fn open(file: &Path) -> Client {
    Client::load(&library(), file).unwrap_or_else(|e| panic!("{e}"))
}

#[test]
fn what_one_plugin_keeps_another_reads_however_long_it_is() {
    let file = fresh("keeps");
    let (brimful, lamina) = (open(&file), open(&file));
    // Longer than the room a reader first brings.
    let long: Vec<u8> = (0..100_000).map(|i| (i % 251) as u8).collect();
    brimful.put("song", "key", b"A minor", "brimful").unwrap();
    brimful.put("song", "long", &long, "brimful").unwrap();
    assert_eq!(
        lamina.get("song", "key").unwrap().as_deref(),
        Some(&b"A minor"[..])
    );
    assert_eq!(lamina.get("song", "long").unwrap(), Some(long));
    assert_eq!(lamina.get("song", "nothing").unwrap(), None);
    assert_eq!(lamina.keys("song").unwrap(), ["key", "long"]);
    assert!(lamina.remove("song", "long").unwrap());
    assert!(!lamina.remove("song", "long").unwrap());
    assert_eq!(brimful.keys("song").unwrap(), ["key"]);
}

#[test]
fn a_plugin_is_told_cheaply_when_another_has_changed_something() {
    let file = fresh("told");
    let (mine, theirs) = (open(&file), open(&file));
    let before = mine.changed().unwrap();
    mine.put("song", "key", b"mine", "a").unwrap();
    assert_eq!(mine.changed().unwrap(), before);
    theirs.put("song", "key", b"theirs", "b").unwrap();
    assert_ne!(mine.changed().unwrap(), before);
}

#[test]
fn several_values_are_kept_together_or_not_at_all_and_a_refusal_says_why() {
    let store = open(&fresh("together"));
    store
        .put_all("song", &[("one", &b"1"[..]), ("two", &b"2"[..])], "a")
        .unwrap();
    let refused = store.put_all("song", &[("three", &b"3"[..]), ("", &b"4"[..])], "a");
    let why = refused.unwrap_err();
    assert!(why.contains("must each have a name"), "{why}");
    assert_eq!(store.keys("song").unwrap(), ["one", "two"]);
}

// Not a test of its own: the other process of the test below, which
// runs this binary again with the file to write to.
#[test]
fn the_other_process() {
    let Some(file) = std::env::var_os("KIT_STORE_OTHER") else {
        return;
    };
    let store = open(Path::new(&file));
    for n in 0..200 {
        store
            .put("race", &format!("other.{n:03}"), b"x", "other")
            .unwrap();
    }
}

#[test]
fn two_processes_writing_at_once_lose_nothing() {
    let file = fresh("processes");
    let store = open(&file);
    let mut other = Command::new(std::env::current_exe().unwrap())
        .args(["--exact", "the_other_process"])
        .env("KIT_STORE_OTHER", &file)
        .spawn()
        .unwrap();
    for n in 0..200 {
        store
            .put("race", &format!("this.{n:03}"), b"x", "this")
            .unwrap();
    }
    assert!(other.wait().unwrap().success());
    assert_eq!(store.keys("race").unwrap().len(), 400);
}

#[test]
fn with_no_library_or_a_wrong_one_a_plugin_is_told_and_nothing_breaks() {
    let file = fresh("missing");
    let nowhere = file.with_file_name(LIBRARY);
    let missing = Client::load(&nowhere, &file)
        .err()
        .expect("no library there");
    assert!(matches!(missing, Missing::NoLibrary(_)), "{missing:?}");
    // A file with the right name that is no library.
    std::fs::write(&nowhere, b"not a library").unwrap();
    let wrong = Client::load(&nowhere, &file).err().expect("not a library");
    assert!(matches!(wrong, Missing::NoLibrary(_)), "{wrong:?}");
    assert!(
        !file.exists(),
        "a store was made with no library to make it"
    );
}

#[test]
fn the_store_lives_in_a_folder_of_its_own_under_this_machine_s_data() {
    let home = home_in(Path::new("C:/Users/you/AppData/Local"));
    assert!(home.ends_with("AppData/Local/doesdev/Store"), "{home:?}");
}

#[test]
fn a_library_that_speaks_another_front_is_stood_back_from() {
    assert_eq!(agrees(ABI), Ok(()));
    let other = Missing::OtherFront {
        found: ABI + 1,
        wanted: ABI,
    };
    assert_eq!(agrees(ABI + 1), Err(other));
    assert!(agrees(0).is_err());
}

#[test]
fn a_store_a_later_version_wrote_is_not_opened_and_says_so() {
    let file = fresh("later");
    drop(open(&file));
    // As a later store would leave it: the schema's number is the
    // four bytes at 60 in the file's header, kept when it is closed.
    let mut raw = std::fs::read(&file).unwrap();
    raw[60..64].copy_from_slice(&99u32.to_be_bytes());
    std::fs::write(&file, raw).unwrap();
    for gone in ["store.db-wal", "store.db-shm"] {
        let _ = std::fs::remove_file(file.with_file_name(gone));
    }
    let refused = Client::load(&library(), &file)
        .err()
        .expect("a later store");
    assert!(
        matches!(&refused, Missing::WouldNotOpen(why) if why.contains("later version")),
        "{refused:?}"
    );
}
