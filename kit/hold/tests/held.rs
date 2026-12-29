//! Holding a plugin: opened from its own file, run, moved, saved and
//! let go, as a chain that holds it will.

#[path = "../examples/held.rs"]
mod held;
mod strict;

use held::{GAIN, Gain, INVERT, LATE_IN_A_RENDER};
use kit_clap::testing::Host;
use kit_hold::{Format, Held, Library, Moved, Refused, Runs, What};
use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::Ordering;
use std::time::{Duration, Instant};
use strict::{Kind, Note, Seen};

#[global_allocator]
static ALLOC: kit_test::Counting = kit_test::Counting;

const RATE: f32 = 48_000.0;
const BLOCK: usize = 128;

// A library built beside these tests, as one of the crate's examples.
fn built(name: &str) -> PathBuf {
    let examples = kit::built::folder().join("examples");
    let file = examples.join(kit_hold::file_of(name));
    assert!(
        file.exists(),
        "{file:?} is built by `cargo test -p kit-hold`, with no `--test`"
    );
    file
}

// What a plugin of ours does is asked of it in each.
const BOTH: [Format; 2] = [Format::Clap, Format::Vst3];

fn library(format: Format) -> &'static Library {
    let library = Library::open_as(&built("kit-hold-held"), format).unwrap();
    assert!(library.alone(), "ours can be told to keep to itself");
    library
}

fn gain(format: Format) -> Held {
    let library = library(format);
    library.make(&library.plugins()[0].id).unwrap()
}

// Has a setting moved with the next block, in its own units.
fn set(held: &Held, runs: &mut Runs, id: u32, value: f64, at: u32) {
    assert!(runs.set(id, held.to_play(id, value), at));
}

fn sound() -> Vec<Vec<f32>> {
    let at = |k: usize, step: f32| (k as f32 * step).sin() * 0.4;
    vec![
        (0..4096).map(|k| at(k, 0.031)).collect(),
        (0..4096).map(|k| at(k, 0.047)).collect(),
    ]
}

fn play(runs: &mut Runs, sound: &[Vec<f32>], keys: &[Vec<f32>]) -> Vec<Vec<f32>> {
    let mut out = vec![Vec::new(); 2];
    for start in (0..sound[0].len()).step_by(BLOCK) {
        for (ch, from) in sound.iter().enumerate() {
            runs.input(ch).copy_from_slice(&from[start..start + BLOCK]);
        }
        for (ch, from) in keys.iter().enumerate() {
            runs.key(0, ch).copy_from_slice(&from[start..start + BLOCK]);
        }
        assert!(runs.block(BLOCK, None));
        for (ch, to) in out.iter_mut().enumerate() {
            to.extend_from_slice(&runs.output(ch)[..BLOCK]);
        }
    }
    out
}

#[test]
fn a_plugin_held_from_its_own_file_does_to_a_sound_what_it_does_run_directly() {
    let (sound, mut key) = (sound(), sound());
    key.reverse();
    let mut direct = Host::load::<Gain>(RATE, BLOCK);
    direct.set(GAIN, 0.3);
    let both: Vec<Vec<f32>> = sound.iter().chain(&key).cloned().collect();
    let wanted = direct.render(&both, 4096, BLOCK);

    for format in BOTH {
        let mut held = gain(format);
        let mut runs = held.start(RATE as f64, BLOCK).unwrap();
        set(&held, &mut runs, GAIN, 0.6, 0);
        assert!(play(&mut runs, &sound, &key) == wanted, "{format:?}");
    }
}

#[test]
fn a_library_says_what_is_in_it() {
    let ids = ["dev.kit.held-gain", "11110101222201023333010344440104"];
    for (format, id) in BOTH.into_iter().zip(ids) {
        let all = library(format).plugins();
        assert_eq!(all.len(), 1);
        let (one, words) = (&all[0], ["Held Gain", "kit", "0.3.0"]);
        assert_eq!([&*one.name, &*one.maker, &*one.version], words);
        assert_eq!((&*one.id, one.format), (id, format));
        assert!(one.is_effect() && !one.is_instrument());
    }
}

#[test]
fn a_library_is_opened_once_however_often_it_is_asked_for() {
    for format in BOTH {
        let again = Library::open_as(&built("kit-hold-held"), format).unwrap();
        assert!(std::ptr::eq(library(format), again));
    }
}

#[test]
fn what_is_no_plugin_is_refused_in_words() {
    let folder = std::env::temp_dir().join(format!("kit-hold-{}", std::process::id()));
    std::fs::create_dir_all(&folder).unwrap();
    let text = folder.join("Not one.clap");
    std::fs::write(&text, "This is not a plugin").unwrap();

    for format in BOTH {
        let refused = |file: &PathBuf| Library::open_as(file, format).err().unwrap();
        assert_eq!(refused(&folder.join("Gone.clap")), Refused::Missing);
        assert!(matches!(refused(&text), Refused::NotALibrary(_)));
        assert_eq!(refused(&built("kit-hold-plain")), Refused::NotAPlugin);
        assert!(matches!(refused(&folder), Refused::NotALibrary(_)));
        for id in ["nobody.has.this", &"0".repeat(32)] {
            let unknown = library(format).make(id).err();
            assert_eq!(unknown, Some(Refused::Unknown));
        }
    }
    std::fs::remove_dir_all(&folder).unwrap();

    for refused in [Refused::Missing, Refused::NotAPlugin, Refused::Unknown] {
        let words = refused.to_string();
        assert!(words.len() > 10 && !words.ends_with('.'), "{words}");
    }
}

#[test]
fn a_setting_is_named_and_read_in_the_plugins_own_words() {
    for format in BOTH {
        let held = gain(format);
        let all = held.settings();
        let gain = all.iter().find(|s| s.id == GAIN).unwrap();
        // Ours says nothing of its groups as a VST3.
        let group = ["Level", ""][format as usize];
        assert_eq!((&*gain.title, &*gain.group), ("Gain", group));
        assert_eq!((gain.lo, gain.hi, gain.default), (0.0, 2.0, 1.0));
        assert!(gain.can_be_moved && !gain.stepped);
        let invert = all.iter().find(|s| s.id == INVERT).unwrap();
        assert!(invert.stepped);
        assert_eq!(held.words(INVERT, 1.0).as_deref(), Some("On"));
        assert_eq!(held.read(INVERT, "On"), Some(1.0));
        assert_eq!(held.value(GAIN), Some(1.0));
        assert_eq!(held.value(987_654), None);
        for shown in [0.0, 0.7, 2.0] {
            let what = What::To(held.to_play(GAIN, shown));
            let back = held.from_play(Moved { id: GAIN, what }).what;
            assert!(matches!(back, What::To(x) if (x - shown).abs() < 1e-9));
        }
        assert_eq!(held.step_in_play(invert), 1.0);
    }
}

#[test]
fn what_one_saves_another_opens_with() {
    for format in BOTH {
        let mut held = gain(format);
        let mut runs = held.start(RATE as f64, BLOCK).unwrap();
        set(&held, &mut runs, GAIN, 0.25, 0);
        set(&held, &mut runs, INVERT, 1.0, 0);
        assert!(runs.block(BLOCK, None));
        let saved = held.save().unwrap();

        let another = gain(format);
        another.open(&saved).unwrap();
        assert_eq!(another.value(GAIN), Some(0.25));
        assert_eq!(another.value(INVERT), Some(1.0));
        assert_eq!(another.save().unwrap(), saved);
        assert_eq!(another.open(b"no state at all"), Err(Refused::NotItsState));
        assert_eq!(another.value(GAIN), Some(0.25), "and is as it was");
    }
}

#[test]
fn one_told_it_is_rendered_asks_to_be_started_again_and_is_later() {
    for format in BOTH {
        let mut held = gain(format);
        let runs = held.start(RATE as f64, BLOCK).unwrap();
        assert_eq!(held.latency(), 0);
        held.tend();
        assert!(held.rendering(true));
        assert!(held.tend().restart, "it asked");
        assert!(!held.tend().restart, "once");

        drop(runs);
        let runs = held.start(RATE as f64, BLOCK).unwrap();
        assert_eq!(held.latency(), LATE_IN_A_RENDER);
        let asked = held.tend();
        assert!(
            !asked.latency && !asked.restart,
            "it is started: how late it then is needs no other start"
        );
        drop(runs);
    }
}

#[test]
fn it_is_not_started_twice_at_once() {
    for format in BOTH {
        let mut held = gain(format);
        let runs = held.start(RATE as f64, BLOCK).unwrap();
        assert_eq!(held.start(RATE as f64, BLOCK).err(), Some(Refused::Running));
        drop(runs);
        assert!(held.start(RATE as f64, BLOCK).is_ok());
    }
}

#[test]
fn a_block_allocates_nothing() {
    for format in BOTH {
        let mut held = gain(format);
        let mut runs = held.start(RATE as f64, BLOCK).unwrap();
        runs.block(BLOCK, None);
        let count = kit_test::allocations(|| {
            for k in 0..50 {
                for at in [90, 10, 50] {
                    runs.set(GAIN, k as f64 / 50.0, at);
                }
                runs.midi([0xB0, 1, k], 5);
                runs.block(BLOCK, None);
            }
        });
        assert_eq!(count, 0);
    }
}

#[test]
fn more_than_it_was_started_for_is_not_run() {
    for format in BOTH {
        let mut held = gain(format);
        let mut runs = held.start(RATE as f64, BLOCK).unwrap();
        assert!(!runs.block(BLOCK + 1, None));
        assert!(runs.output(0).iter().all(|x| *x == 0.0));
    }
}

fn strict(seen: &Arc<Seen>) -> Result<Held, Refused> {
    Held::of(|host| strict::make(host, seen))
}

#[test]
fn a_plugin_is_told_which_thread_it_is_on() {
    let seen = Arc::new(Seen::default());
    let mut held = strict(&seen).unwrap();
    let mut runs = held.start(RATE as f64, BLOCK).unwrap();
    let runs = std::thread::spawn(move || {
        runs.block(BLOCK, None);
        runs.reset();
        runs.block(BLOCK, None);
        runs
    });
    drop(runs.join().unwrap());
    // Played on the thread that made it, as a host rendering to a file
    // may: that is the audio thread for as long as it plays.
    let mut runs = held.start(RATE as f64, BLOCK).unwrap();
    runs.block(BLOCK, None);
    drop(runs);
    drop(held);

    assert_eq!(seen.blocks.load(Ordering::Relaxed), 3);
    assert_eq!(seen.blocks_told.load(Ordering::Relaxed), 3);
    let calls = seen.calls.lock().unwrap();
    for (what, main, audio) in calls.iter() {
        let on_audio = ["start", "stop", "reset"].contains(what);
        assert_eq!((*main, *audio), (!on_audio, on_audio), "{what}");
    }
    let order: Vec<&str> = calls.iter().map(|(what, ..)| *what).collect();
    let once = ["activate", "start", "reset", "stop", "deactivate"];
    let twice = ["activate", "start", "stop", "deactivate"];
    let whole = [&["init"][..], &once, &twice, &["destroy"]].concat();
    assert_eq!(order, whole);
}

#[test]
fn one_that_asks_to_be_called_back_is_when_it_is_tended() {
    let seen = Arc::new(Seen::default());
    let held = strict(&seen).unwrap();
    assert_eq!(seen.called_back.load(Ordering::Relaxed), 0);
    held.tend();
    held.tend();
    assert_eq!(seen.called_back.load(Ordering::Relaxed), 1);
}

#[test]
fn one_that_will_not_start_is_refused_and_let_go() {
    let seen = Arc::new(Seen::default());
    seen.refuses.store(true, Ordering::Relaxed);
    assert_eq!(strict(&seen).err(), Some(Refused::WouldNotStart));
    assert_eq!(seen.destroyed.load(Ordering::Relaxed), 1);
    assert_eq!(
        Held::of(|_| std::ptr::null()).err(),
        Some(Refused::WouldNotStart)
    );
}

#[test]
fn one_let_go_while_it_plays_is_left_alive() {
    let seen = Arc::new(Seen::default());
    let mut held = strict(&seen).unwrap();
    let mut runs = held.start(RATE as f64, BLOCK).unwrap();
    drop(held);
    assert_eq!(seen.destroyed.load(Ordering::Relaxed), 0);
    assert!(runs.block(BLOCK, None), "and plays on");
}

#[test]
fn what_a_block_is_told_is_in_the_order_it_happens() {
    let seen = Arc::new(Seen::default());
    let mut held = strict(&seen).unwrap();
    let mut runs = held.start(RATE as f64, BLOCK).unwrap();
    for at in [90, 10, 50, 10, 900] {
        assert!(runs.set(1, 0.0, at));
    }
    runs.block(BLOCK, None);
    let last = BLOCK as u32 - 1;
    assert_eq!(*seen.offsets.lock().unwrap(), [10, 10, 50, 90, last]);
    runs.block(BLOCK, None);
    assert!(seen.offsets.lock().unwrap().is_empty(), "and only once");
}

#[test]
fn what_a_plugin_leaves_unsaid_is_silence() {
    let seen = Arc::new(Seen::default());
    let mut held = strict(&seen).unwrap();
    let mut runs = held.start(RATE as f64, BLOCK).unwrap();
    runs.input(0).fill(0.5);
    runs.block(BLOCK, None);
    assert!(runs.output(0).iter().all(|x| *x == 0.0));
}

#[test]
fn what_is_moved_in_its_own_editor_is_told_playing_or_not() {
    let seen = Arc::new(Seen::default());
    let mut host = std::ptr::null();
    let mut held = Held::of(|given| {
        host = given;
        strict::make(given, &seen)
    })
    .unwrap();
    let wanted = [What::Begin, What::To(0.75), What::End].map(|what| Moved { id: 7, what });
    let turn = || {
        seen.turning.store(true, Ordering::Relaxed);
        strict::asks_to_be_heard(host);
    };
    turn();
    assert_eq!(held.tend().moved, wanted);
    assert!(held.tend().moved.is_empty());

    let mut runs = held.start(RATE as f64, BLOCK).unwrap();
    turn();
    assert!(held.tend().moved.is_empty(), "the block tells of it");
    runs.block(BLOCK, None);
    assert_eq!(runs.moved(), wanted);
    runs.block(BLOCK, None);
    assert!(runs.moved().is_empty());
}

#[test]
fn it_is_told_its_track_cut_between_letters() {
    let seen = Arc::new(Seen::default());
    let held = strict(&seen).unwrap();
    held.on_track("Drums, 3");
    assert_eq!(*seen.track.lock().unwrap(), "Drums, 3");
    // Two bytes a letter, and an odd number of bytes of room.
    held.on_track(&"\u{e9}".repeat(400));
    assert_eq!(*seen.track.lock().unwrap(), "\u{e9}".repeat(127));
}

#[test]
fn one_that_rings_for_ever_says_so() {
    let seen = Arc::new(Seen::default());
    let held = strict(&seen).unwrap();
    for (says, tail) in [(0, Some(0)), (4800, Some(4800)), (u32::MAX, None)] {
        seen.tail.store(says, Ordering::Relaxed);
        assert_eq!(held.tail(), tail);
    }
}

#[test]
fn what_is_installed_is_listed_by_name_and_not_opened() {
    let folder = std::env::temp_dir().join(format!("kit-hold-list-{}", std::process::id()));
    let inner = folder.join("A maker");
    std::fs::create_dir_all(&inner).unwrap();
    for file in [
        folder.join("Second.clap"),
        inner.join("first.CLAP"),
        folder.join("Readme.txt"),
    ] {
        // None is a library, so opening one would be an error.
        std::fs::write(file, "").unwrap();
    }
    let gone = folder.join("not there");
    let found = kit_hold::installed(&[folder.clone(), gone, folder.clone()]);
    let names: Vec<&str> = found.iter().map(|one| one.name.as_str()).collect();
    assert_eq!(names, ["first", "Second"]);
    std::fs::remove_dir_all(&folder).unwrap();
}

#[test]
fn one_let_go_of_from_within_its_own_editor_is_ended_once_that_is_done() {
    type Does = fn(kit_hold::Editor);
    let cases: [(&str, Does); 3] = [
        ("gui.set_parent is over", |editor| {
            _ = editor.put_in(0x1234 as _)
        }),
        ("gui.set_size is over", |editor| {
            _ = editor.resize((700, 500))
        }),
        ("gui.destroy is over", drop),
    ];
    for (over, does) in cases {
        let seen = Arc::new(Seen::default());
        let held = strict(&seen).unwrap();
        let editor = held.editor(1.0).unwrap();
        seen.calls.lock().unwrap().clear();
        strict::MEANWHILE.set(Some(Box::new(move || drop(held))));
        does(editor);

        let calls: Vec<_> = seen.calls.lock().unwrap().iter().map(|c| c.0).collect();
        let at = |what: &str| calls.iter().position(|call| *call == what);
        assert!(at(over).is_some(), "{calls:?}");
        assert!(at("destroy") > at(over), "{over}: {calls:?}");
        assert_eq!(calls.last(), Some(&"destroy"), "and nothing is asked after");
        let shut = calls.iter().filter(|call| **call == "gui.destroy").count();
        assert_eq!(shut, 1, "{over}: {calls:?}");
        assert_eq!(seen.destroyed.load(Ordering::Relaxed), 1);
    }
}

#[test]
fn an_editor_is_put_in_a_window_sized_and_goes_with_its_plugin() {
    let seen = Arc::new(Seen::default());
    let mut behind = std::ptr::null();
    let mut held = Held::of(|host| {
        behind = host;
        strict::make(host, &seen)
    })
    .unwrap();
    assert!(held.has_editor());

    let editor = held.editor(1.5).unwrap();
    assert_eq!(held.editor(1.0).err(), Some(Refused::Showing));
    assert!(editor.put_in(0x1234 as _).is_ok());
    assert_eq!(*seen.window.lock().unwrap(), (0x1234, 1.5));
    assert_eq!(editor.size(), (600, 400));
    // No smaller than it can be, whatever its window is.
    assert_eq!(editor.resize((100, 700)), (300, 700));

    assert_eq!(editor.wants(), None);
    assert!(strict::asks_for_size(behind, 800, 500));
    assert_eq!(editor.wants(), Some((800, 500)));
    assert_eq!(editor.wants(), None);
    strict::says_it_shut(behind);
    assert!(editor.is_gone());

    // It is made ready to play, and again, with its editor open.
    drop(held.start(48_000.0, BLOCK).unwrap());
    drop(held.start(96_000.0, BLOCK).unwrap());
    seen.calls
        .lock()
        .unwrap()
        .retain(|(name, _, _)| name.starts_with("gui"));

    drop(held);
    assert_eq!(seen.destroyed.load(Ordering::Relaxed), 1);
    assert!(editor.is_gone());
    assert_eq!(
        editor.resize((500, 500)),
        (640, 400),
        "there is nothing to size"
    );
    drop(editor);
    let calls = seen.calls.lock().unwrap().clone();
    let names: Vec<_> = calls.iter().map(|(name, _, _)| *name).collect();
    assert_eq!(
        names[..],
        [
            "gui.create",
            "gui.set_parent",
            "gui.show",
            "gui.hide",
            "gui.destroy",
            "deactivate",
            "destroy"
        ]
    );
    assert!(calls.iter().all(|(_, main, audio)| *main && !*audio));
}

#[test]
fn an_editor_can_be_opened_again_and_starts_anew() {
    let seen = Arc::new(Seen::default());
    let mut behind = std::ptr::null();
    let make = |host| {
        behind = host;
        strict::make(host, &seen)
    };
    let held = Held::of(make).unwrap();

    let editor = held.editor(1.0).unwrap();
    strict::asks_for_size(behind, 800, 500);
    strict::says_it_shut(behind);
    drop(editor);
    let editor = held.editor(1.0).unwrap();
    assert_eq!((editor.is_gone(), editor.wants()), (false, None));
}

// The others are asked over the links, which no process keeps to
// itself: a plugin made for a test says it is here as any does.
#[test]
fn one_says_which_it_is_and_a_copy_of_it_says_nothing_to_the_others() {
    let spec = kit::Spec::of::<Gain>();
    let other = Arc::new(kit::Shared::new(&spec));
    let _linking = kit::link::start(&other, spec);
    let here = |uid| {
        let peers = other.scope().links.peers();
        peers.iter().any(|peer| peer.uid == uid)
    };
    for format in BOTH {
        let library = library(format);
        let copy = library.copy(&library.plugins()[0].id).unwrap();
        let real = gain(format);
        let (real_uid, copy_uid) = (real.uid().unwrap(), copy.uid().unwrap());
        assert_ne!(real_uid, copy_uid);
        let until = Instant::now() + Duration::from_secs(10);
        while !here(real_uid) {
            assert!(Instant::now() < until, "it never said it was here");
            std::thread::sleep(Duration::from_millis(10));
        }
        // Made first, it would have been heard of first.
        std::thread::sleep(Duration::from_millis(300));
        assert!(!here(copy_uid));
    }
}

#[test]
fn another_makers_plugin_is_nobody_the_others_know() {
    let seen = Arc::new(Seen::default());
    let held = Held::of(|host| strict::make(host, &seen)).unwrap();
    assert_eq!(held.uid(), None);
}

fn a_kind(kind: Kind) -> (Arc<Seen>, Held) {
    let seen = Arc::new(Seen::default());
    *seen.kind.lock().unwrap() = kind;
    let held = strict(&seen).unwrap();
    (seen, held)
}

const ON: u16 = clap_sys::events::CLAP_EVENT_NOTE_ON;
const OFF: u16 = clap_sys::events::CLAP_EVENT_NOTE_OFF;

#[test]
fn a_note_is_told_in_the_words_a_plugin_knows() {
    use clap_sys::ext::note_ports::*;
    let played = [
        ([0x92, 60, 127], 5),
        ([0x92, 60, 0], 40),
        ([0x92, 61, 127], 41),
        ([0x82, 61, 127], 90),
        // Notes are all it knows of.
        ([0xB2, 64, 127], 95),
    ];
    let bytes: Vec<Note> = played.map(|(data, at)| Note::Midi(data, at)).into();
    let own = vec![
        Note::Own(ON, 2, 60, 1.0, 5),
        Note::Own(OFF, 2, 60, 0.0, 40),
        Note::Own(ON, 2, 61, 1.0, 41),
        Note::Own(OFF, 2, 61, 1.0, 90),
    ];
    for (dialects, takes, wanted) in [
        (0, false, vec![]),
        (CLAP_NOTE_DIALECT_MIDI, true, bytes.clone()),
        (CLAP_NOTE_DIALECT_MIDI_MPE, true, bytes.clone()),
        // Three bytes say more than its own do.
        (CLAP_NOTE_DIALECT_CLAP | CLAP_NOTE_DIALECT_MIDI, true, bytes),
        (CLAP_NOTE_DIALECT_CLAP, true, own),
        (CLAP_NOTE_DIALECT_MIDI2, false, vec![]),
    ] {
        let (seen, mut held) = a_kind(Kind {
            dialects,
            ..Kind::default()
        });
        assert_eq!(held.takes_notes(), takes, "{dialects}");
        let mut runs = held.start(RATE as f64, BLOCK).unwrap();
        for (data, at) in played {
            runs.midi(data, at);
        }
        assert!(runs.block(BLOCK, None));
        assert_eq!(*seen.notes.lock().unwrap(), wanted, "{dialects}");
        runs.block(BLOCK, None);
        assert!(seen.notes.lock().unwrap().is_empty(), "and only once");
    }
}

#[test]
fn every_output_of_a_clap_is_named_and_can_be_heard() {
    let (_seen, mut held) = a_kind(Kind {
        ins: &[],
        more: &[2, 1],
        instrument: true,
        ..Kind::default()
    });
    let all = held.outputs();
    let named: Vec<_> = all.iter().map(|o| (&o.name[..], o.channels)).collect();
    assert_eq!(named, [("Port 0", 2), ("Port 1", 2), ("Port 2", 1)]);
    held.every_output(true);
    let mut runs = held.start(RATE as f64, BLOCK).unwrap();
    assert!(runs.block(BLOCK, None));
    for (port, ch) in [(0, 1), (1, 1), (2, 0)] {
        let sound = runs.output_of(port, ch);
        assert!(sound.iter().all(|x| *x == port as f32), "{port}");
    }
}

#[test]
fn an_input_that_is_not_the_main_one_is_a_sidechain_even_where_it_is_first() {
    let is = |ins: &'static [bool], instrument| {
        let (_seen, mut held) = a_kind(Kind {
            ins,
            instrument,
            ..Kind::default()
        });
        let mut runs = held.start(RATE as f64, BLOCK).unwrap();
        runs.takes_sound().then(|| runs.input(1)[0] = 1.0);
        for key in 0..held.keys().len() {
            runs.key(key, 1)[0] = 1.0;
        }
        assert!(runs.block(BLOCK, None));
        assert_eq!(runs.takes_sound(), held.channels().0 > 0);
        (held.channels(), held.keys(), held.is_instrument())
    };
    assert_eq!(is(&[true], false), ((2, 2), vec![], false));
    assert_eq!(is(&[true, false], false), ((2, 2), vec![2], false));
    assert_eq!(is(&[], false), ((0, 2), vec![], true));
    assert_eq!(is(&[false], true), ((0, 2), vec![2], true));
    assert_eq!(is(&[false, false], true), ((0, 2), vec![2, 2], true));
    // One that says it is an instrument is one, whatever it takes in.
    assert_eq!(is(&[true], true), ((2, 2), vec![], true));
    // An effect whose maker left the mark off is an effect still.
    assert_eq!(is(&[false], false), ((2, 2), vec![], false));
}

fn voice(format: Format) -> Held {
    let library = Library::open_as(&built("kit-hold-voice"), format).unwrap();
    assert!(library.alone());
    let one = &library.plugins()[0];
    assert!(!one.is_effect() && one.is_instrument(), "{one:?}");
    library.make(&one.id).unwrap()
}

#[test]
fn an_instrument_plays_what_is_struck_at_the_sample_it_was_struck() {
    for format in BOTH {
        let mut held = voice(format);
        assert!(held.is_instrument() && held.takes_notes());
        assert_eq!((held.channels(), held.keys()), ((0, 2), vec![]));
        let mut runs = held.start(RATE as f64, BLOCK).unwrap();
        runs.block(BLOCK, None);
        runs.midi([0x90, 60, 127], 17);
        runs.midi([0x80, 60, 0], 90);
        assert!(runs.block(BLOCK, None));
        for (i, x) in runs.output(1).iter().enumerate() {
            let wanted = if (17..90).contains(&i) { 1.0 } else { 0.0 };
            assert_eq!(*x, wanted, "{format:?} {i}");
        }
    }
}

#[test]
fn what_a_plugin_plays_of_its_own_is_heard_as_a_keyboard_would_send_it() {
    let seen = Arc::new(Seen::default());
    assert!(!strict(&seen).unwrap().gives_notes());
    seen.may_play.store(true, Ordering::Relaxed);
    let mut held = strict(&seen).unwrap();
    assert!(held.gives_notes());
    let mut runs = held.start(RATE as f64, BLOCK).unwrap();
    // Out of order, past the end, and what no keyboard sends.
    *seen.plays.lock().unwrap() = vec![
        Note::Own(ON, 2, 60, 1.0, 40),
        Note::Own(OFF, 2, 60, 0.0, 9_000),
        Note::Own(ON, 2, 61, 0.0, 5),
        Note::Midi([0xB2, 1, 9], 6),
        Note::Own(OFF, 2, -1, 0.0, 41),
        Note::Midi([0xF8, 0, 0], 7),
        Note::Own(ON, 2, -1, 1.0, 8),
    ];
    assert!(runs.block(BLOCK, None));
    let got: Vec<_> = runs.notes().iter().map(|n| (n.at, n.data)).collect();
    let wanted = [
        (5, [0x92, 61, 1]),
        (6, [0xB2, 1, 9]),
        (40, [0x92, 60, 127]),
        (41, [0xB2, 123, 0]),
        (BLOCK as u32 - 1, [0x82, 60, 0]),
    ];
    assert_eq!(got, wanted);
    runs.block(BLOCK, None);
    assert!(runs.notes().is_empty(), "and only once");
}

#[test]
fn notes_a_plugin_makes_of_those_played_to_it_come_back_from_either_format() {
    for format in BOTH {
        let library = Library::open_as(&built("kit-hold-octave"), format).unwrap();
        let mut held = library.make(&library.plugins()[0].id).unwrap();
        assert!(held.gives_notes() && held.takes_notes() && !held.is_instrument());
        let mut runs = held.start(RATE as f64, BLOCK).unwrap();
        runs.block(BLOCK, None);
        let played = [(17, [0x91, 60, 90]), (90, [0x81, 60, 0])];
        played.iter().for_each(|(at, data)| {
            runs.midi(*data, *at);
        });
        assert!(runs.block(BLOCK, None));
        let got: Vec<_> = runs.notes().iter().map(|n| (n.at, n.data)).collect();
        let wanted = [(17, [0x91, 72, 90]), (90, [0x81, 72, 0])];
        assert_eq!(got, wanted, "{format:?}");
    }
    assert!(!voice(Format::Clap).gives_notes());
}
