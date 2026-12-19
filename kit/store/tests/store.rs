//! The store as its own code uses it, before any library or front.

use dap_store::{Error, SCHEMA, Store};
use std::path::PathBuf;

fn fresh(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("kit-store-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir.join("store.db")
}

#[test]
fn what_is_put_is_there_for_the_next_to_open_it_whatever_its_bytes() {
    let path = fresh("put");
    let bytes: Vec<u8> = (0..=255).collect();
    {
        let store = Store::open(&path).unwrap();
        store.put("song", "key", b"A minor", "wispidi").unwrap();
        store.put("song", "bytes", &bytes, "brimful").unwrap();
        // The same key in another scope is another thing.
        store
            .put("presets/brimful", "key", b"other", "brimful")
            .unwrap();
        // Put again, it is replaced.
        store.put("song", "key", b"C major", "lamina").unwrap();
    }
    let store = Store::open(&path).unwrap();
    assert_eq!(
        store.get("song", "key").unwrap().as_deref(),
        Some(&b"C major"[..])
    );
    assert_eq!(store.get("song", "bytes").unwrap(), Some(bytes));
    assert_eq!(
        store.get("presets/brimful", "key").unwrap().as_deref(),
        Some(&b"other"[..])
    );
    assert_eq!(store.get("song", "nothing").unwrap(), None);
    assert_eq!(store.by("song", "key").unwrap().as_deref(), Some("lamina"));
}

#[test]
fn a_scope_lists_its_own_keys_in_order_and_a_key_removed_is_gone() {
    let store = Store::open(&fresh("list")).unwrap();
    for key in ["b", "a", "c"] {
        store.put("presets/lamina", key, b"x", "lamina").unwrap();
    }
    store.put("presets/brimful", "z", b"x", "brimful").unwrap();
    assert_eq!(store.keys("presets/lamina").unwrap(), ["a", "b", "c"]);
    assert!(store.remove("presets/lamina", "b").unwrap());
    assert!(!store.remove("presets/lamina", "b").unwrap());
    assert_eq!(store.keys("presets/lamina").unwrap(), ["a", "c"]);
    assert_eq!(store.keys("nothing").unwrap(), Vec::<String>::new());
}

#[test]
fn the_change_counter_moves_for_what_others_write_and_not_for_ones_own() {
    let path = fresh("changed");
    let (mine, theirs) = (Store::open(&path).unwrap(), Store::open(&path).unwrap());
    let before = mine.changed().unwrap();
    mine.put("song", "key", b"mine", "a").unwrap();
    assert_eq!(mine.changed().unwrap(), before, "moved for its own write");
    theirs.put("song", "key", b"theirs", "b").unwrap();
    assert_ne!(
        mine.changed().unwrap(),
        before,
        "did not move for another's"
    );
    assert_eq!(
        mine.get("song", "key").unwrap().as_deref(),
        Some(&b"theirs"[..])
    );
}

#[test]
fn several_things_put_together_are_all_there_or_none() {
    let path = fresh("together");
    let store = Store::open(&path).unwrap();
    store.put("song", "kept", b"before", "a").unwrap();
    store
        .put_all("song", &[("one", &b"1"[..]), ("two", &b"2"[..])], "a")
        .unwrap();
    assert_eq!(store.keys("song").unwrap(), ["kept", "one", "two"]);
    // One of them cannot be kept (a key may not be empty): none are.
    let refused = store.put_all("song", &[("three", &b"3"[..]), ("", &b"4"[..])], "a");
    assert!(matches!(refused, Err(Error::Refused(_))), "{refused:?}");
    assert_eq!(store.keys("song").unwrap(), ["kept", "one", "two"]);
}

#[test]
fn two_writing_at_once_from_two_threads_lose_nothing() {
    let path = fresh("race");
    let (a, b) = (Store::open(&path).unwrap(), Store::open(&path).unwrap());
    std::thread::scope(|scope| {
        for (store, who) in [(&a, "a"), (&b, "b")] {
            scope.spawn(move || {
                for n in 0..300 {
                    store
                        .put("race", &format!("{who}.{n:03}"), b"x", who)
                        .unwrap();
                }
            });
        }
    });
    assert_eq!(a.keys("race").unwrap().len(), 600);
}

#[test]
fn a_file_from_a_newer_store_is_left_alone_and_one_that_is_no_store_is_refused() {
    let path = fresh("newer");
    Store::open(&path)
        .unwrap()
        .put("song", "key", b"kept", "a")
        .unwrap();
    // As a later version would leave it.
    let raw = rusqlite::Connection::open(&path).unwrap();
    raw.pragma_update(None, "user_version", SCHEMA + 1).unwrap();
    drop(raw);
    let refused = Store::open(&path);
    assert!(
        matches!(refused, Err(Error::Newer(v)) if v == SCHEMA + 1),
        "{:?}",
        refused.err()
    );
    let raw = rusqlite::Connection::open(&path).unwrap();
    let kept: Vec<u8> = raw
        .query_row("SELECT value FROM kept WHERE key = 'key'", (), |r| r.get(0))
        .unwrap();
    assert_eq!(kept, b"kept");

    let not = fresh("not");
    std::fs::write(&not, b"this is a text file, not a store").unwrap();
    assert!(matches!(Store::open(&not), Err(Error::Engine(_))));
    assert_eq!(
        std::fs::read(&not).unwrap(),
        b"this is a text file, not a store"
    );
}

#[test]
fn a_store_made_before_the_schema_had_a_number_is_brought_up_to_it() {
    // An empty file is schema nought: opening it makes the tables.
    let path = fresh("empty");
    std::fs::write(&path, b"").unwrap();
    let store = Store::open(&path).unwrap();
    store.put("song", "key", b"x", "a").unwrap();
    let raw = rusqlite::Connection::open(&path).unwrap();
    let version: u32 = raw
        .query_row("PRAGMA user_version", (), |r| r.get(0))
        .unwrap();
    assert_eq!(version, SCHEMA);
}

// A host that opens a whole project makes every plugin's editor at
// once, and on a new machine none of them finds a file there.
#[test]
fn many_opening_a_file_that_is_not_there_yet_all_get_in() {
    for round in 0..8 {
        let path = fresh(&format!("at-once-{round}"));
        let gate = std::sync::Arc::new(std::sync::Barrier::new(8));
        let openers: Vec<_> = (0..8)
            .map(|n| {
                let (path, gate) = (path.clone(), gate.clone());
                std::thread::spawn(move || {
                    gate.wait();
                    let store = Store::open(&path).map_err(|e| e.to_string())?;
                    store
                        .put("song", &format!("k{n}"), b"x", "a test")
                        .map_err(|e| e.to_string())
                })
            })
            .collect();
        for opener in openers {
            assert_eq!(opener.join().unwrap(), Ok(()), "round {round}");
        }
        assert_eq!(Store::open(&path).unwrap().keys("song").unwrap().len(), 8);
    }
}
