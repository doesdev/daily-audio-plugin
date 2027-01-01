//! What a held VST3 is owed that a held CLAP is not, asked for by a
//! plugin that minds (`awkward/mod.rs`).

// The SDK's enums are i32 on Windows and u32 elsewhere.
#![allow(clippy::unnecessary_cast)]

#[path = "awkward/mod.rs"]
mod awkward;

use awkward::{A_KEY, BEGINS, CLASS, LEVEL, METER, Maker, NOTHING, SHAPE, Seen, WHEEL};
use kit_hold::{Asked, Format, Held, Library, Moved, Refused, Runs, Song, What};
use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::Ordering::Relaxed;
use vst3::Steinberg::IPluginFactory;
use vst3::Steinberg::Vst::IComponentHandlerTrait;
use vst3::Steinberg::Vst::ProcessContext_::StatesAndFlags_ as State;
use vst3::Steinberg::Vst::RestartFlags_ as Restart;

#[global_allocator]
static ALLOC: kit_test::Counting = kit_test::Counting;

const RATE: f64 = 48_000.0;
const BLOCK: usize = 128;

fn made(seen: &Arc<Seen>) -> Result<Held, Refused> {
    let factory = Maker::made(seen);
    let factory: *mut IPluginFactory = factory.as_ptr();
    unsafe { Held::of_factory(factory.cast(), CLASS, false) }
}

fn one() -> (Arc<Seen>, Held) {
    let seen = Arc::new(Seen::default());
    let held = made(&seen).unwrap();
    (seen, held)
}

fn started() -> (Arc<Seen>, Held, Runs) {
    let (seen, mut held) = one();
    let runs = held.start(RATE, BLOCK).unwrap();
    seen.order();
    (seen, held, runs)
}

// Its level in dB, from where it is told it is.
fn db(told: f64) -> f64 {
    told * told * 48.0 - 24.0
}

fn near(a: f64, b: f64) -> bool {
    (a - b).abs() < 1e-9
}

#[test]
fn its_halves_are_begun_introduced_and_ended_in_order() {
    let (seen, mut held) = one();
    let begun = [
        "sound.initialize",
        "words.initialize",
        "sound.connect",
        "words.connect",
        "arrange",
    ];
    assert_eq!(seen.order(), begun);
    assert!(seen.spoke.load(Relaxed), "one was heard by the other");

    let mut runs = held.start(RATE, BLOCK).unwrap();
    assert_eq!(*seen.setup.lock().unwrap(), (0, BLOCK as i32, RATE));
    let runs = std::thread::spawn(move || {
        runs.block(BLOCK, None);
        runs.reset();
        runs.block(BLOCK, None);
        runs
    });
    drop(runs.join().unwrap());
    drop(held.start(RATE, BLOCK).unwrap());
    drop(held);
    let once = [
        "arrange", "setup", "on", "goes", "stops", "goes", "stops", "off",
    ];
    let unplayed = ["arrange", "setup", "on", "off"];
    let ended = [
        "sound.disconnect",
        "words.disconnect",
        "words.terminate",
        "sound.terminate",
    ];
    assert_eq!(seen.order(), [&once[..], &unplayed, &ended].concat());
    assert_eq!(seen.gone.load(Relaxed), 2, "and nothing is left of it");
}

#[test]
fn one_of_which_either_half_will_not_start_is_refused_and_let_go() {
    for (refuses, gone, order) in [
        (1, 1, &["sound.initialize"][..]),
        (
            2,
            2,
            &["sound.initialize", "words.initialize", "sound.terminate"],
        ),
    ] {
        let seen = Arc::new(Seen::default());
        seen.refuses.store(refuses, Relaxed);
        assert_eq!(made(&seen).err(), Some(Refused::WouldNotStart));
        assert_eq!(seen.gone.load(Relaxed), gone);
        assert_eq!(seen.order(), order);
    }
}

#[test]
fn one_let_go_while_it_plays_is_left_alive() {
    let (seen, held, mut runs) = started();
    drop(held);
    assert!(runs.block(BLOCK, None), "and plays on");
    drop(runs);
    assert_eq!(seen.gone.load(Relaxed), 0);
}

#[test]
fn the_half_with_the_words_is_shown_where_the_other_begins() {
    let (_seen, held) = one();
    assert!(near(held.value(LEVEL).unwrap(), db(BEGINS)));
}

#[test]
fn a_setting_is_in_its_own_units_and_its_groups_are_named() {
    let (_seen, held) = one();
    let all = held.settings();
    let find = |id| all.iter().find(|s| s.id == id).unwrap();
    let level = find(LEVEL);
    assert_eq!((&*level.title, &*level.group), ("Level", "Band 1/Output"));
    assert_eq!((level.lo, level.hi, level.default), (-24.0, 24.0, -12.0));
    assert!(level.can_be_moved && !level.stepped);
    // Its own words have no unit in them, and are shown with it.
    assert_eq!(held.words(LEVEL, 6.0).as_deref(), Some("6.0 dB"));
    for written in ["6", "6.0 dB", "6 dB"] {
        assert!(near(held.read(LEVEL, written).unwrap(), 6.0), "{written}");
    }
    assert_eq!(held.read(LEVEL, "loud"), None);
    assert!(near(held.to_play(LEVEL, 24.0), 1.0));
    assert!(near(held.to_play(LEVEL, -12.0), 0.5));

    let shape = find(SHAPE);
    assert_eq!((shape.lo, shape.hi, shape.stepped), (0.0, 4.0, true));
    assert_eq!(held.to_play(SHAPE, 3.0), 0.75);
    assert_eq!(held.step_in_play(shape), 0.25);
    let meter = find(METER);
    assert!(meter.shows && !meter.can_be_moved && !meter.hidden);
    assert!(find(WHEEL).hidden);
}

#[test]
fn what_a_block_is_told_is_in_the_order_it_happens() {
    let (seen, _held, mut runs) = started();
    for (id, at, value) in [
        (LEVEL, 90, 0.9),
        (SHAPE, 64, 0.5),
        (LEVEL, 10, 0.1),
        (LEVEL, 900, 1.0),
        (LEVEL, 10, 0.2),
    ] {
        assert!(runs.set(id, value, at));
    }
    assert!(runs.block(BLOCK, None));
    let level = vec![(10, 0.1), (10, 0.2), (90, 0.9), (127, 1.0)];
    let wanted = [(SHAPE, vec![(64, 0.5)]), (LEVEL, level)];
    assert_eq!(*seen.points.lock().unwrap(), wanted);
    runs.block(BLOCK, None);
    assert!(seen.points.lock().unwrap().is_empty(), "and only once");
}

#[test]
fn what_is_played_to_it_reaches_it_as_the_format_has_it() {
    let (seen, _held, mut runs) = started();
    for (data, at, takes) in [
        ([0x92, 60, 127], 5, true),
        ([0x82, 60, 0], 90, true),
        ([0x92, 61, 0], 91, true),
        ([0xA2, 60, 127], 20, true),
        // The one controller it has a setting for.
        ([0xB2, 1, 127], 30, true),
        ([0xB0, 1, 127], 30, false),
        ([0xC2, 1, 0], 30, false),
    ] {
        assert_eq!(runs.midi(data, at), takes, "{data:?}");
    }
    assert!(runs.block(BLOCK, None));
    let notes = [
        (0, 60, 1.0, 5),
        (3, 60, 1.0, 20),
        (1, 60, 0.0, 90),
        (1, 61, 0.0, 91),
    ];
    assert_eq!(*seen.notes.lock().unwrap(), notes);
    assert_eq!(*seen.points.lock().unwrap(), [(WHEEL, vec![(30, 1.0)])]);
}

#[test]
fn what_it_leaves_unsaid_is_silence_and_so_is_what_it_will_not_play() {
    let (seen, _held, mut runs) = started();
    runs.input(0).fill(0.5);
    assert!(runs.block(BLOCK, None));
    assert!(runs.output(0).iter().all(|x| *x == 0.0));
    seen.fails.store(true, Relaxed);
    assert!(!runs.block(BLOCK, None));
    assert!(runs.output(0).iter().all(|x| *x == 0.0));
}

fn turned(id: u32, to: f64) -> Vec<Moved> {
    let all = [What::Begin, What::To(to), What::End];
    all.map(|what| Moved { id, what }).to_vec()
}

#[test]
fn what_is_moved_in_its_editor_reaches_the_half_that_plays_and_is_told() {
    let (seen, mut held) = one();
    seen.turns(LEVEL, 0.5);
    let told = held.tend().moved;
    assert_eq!(told, turned(LEVEL, db(0.5)));
    assert!(held.tend().moved.is_empty(), "once");

    // The half that plays has yet to hear of it, and does first thing.
    let mut runs = held.start(RATE, BLOCK).unwrap();
    runs.block(BLOCK, None);
    assert_eq!(*seen.points.lock().unwrap(), [(LEVEL, vec![(0, 0.5)])]);
    assert!(runs.moved().is_empty(), "which was told already");

    seen.turns(LEVEL, 0.75);
    assert!(held.tend().moved.is_empty(), "the block tells of it");
    runs.block(BLOCK, None);
    assert_eq!(*seen.points.lock().unwrap(), [(LEVEL, vec![(0, 0.75)])]);
    let moved: Vec<_> = runs.moved().iter().map(|m| held.from_play(*m)).collect();
    assert_eq!(moved, turned(LEVEL, db(0.75)));
    runs.block(BLOCK, None);
    assert!(runs.moved().is_empty());
}

#[test]
fn what_is_moved_before_anything_plays_is_kept_with_a_project() {
    let (seen, held) = one();
    seen.turns(LEVEL, 0.5);
    held.tend();
    let saved = held.save().unwrap();

    let (seen, mut another) = one();
    another.open(&saved).unwrap();
    assert!(near(another.value(LEVEL).unwrap(), db(0.5)));
    assert_eq!(another.tend(), Asked::default(), "nobody moved it here");
    assert_eq!(another.save().unwrap(), saved);
    let mut runs = another.start(RATE, BLOCK).unwrap();
    runs.block(BLOCK, None);
    assert_eq!(*seen.points.lock().unwrap(), [(LEVEL, vec![(0, 0.5)])]);
    drop(runs);
    // The half that saves has it now, and it is kept as any other.
    assert_ne!(another.save().unwrap(), saved);
}

#[test]
fn what_it_moves_by_itself_is_told_and_what_it_only_shows_is_not() {
    let (seen, held, mut runs) = started();
    let mut says = |all: &[(u32, f64)]| {
        *seen.says.lock().unwrap() = all.to_vec();
        runs.block(BLOCK, None);
        runs.moved().to_vec()
    };
    assert_eq!(says(&[(METER, 0.5)]), []);
    assert_eq!(held.value(METER), Some(0.5), "and its editor is told");
    let to = |id, value| {
        let what = What::To(value);
        Moved { id, what }
    };
    assert_eq!(says(&[(LEVEL, 0.5), (METER, 0.6)]), [to(LEVEL, 0.5)]);
    assert!(near(held.value(LEVEL).unwrap(), db(0.5)));
    assert_eq!(says(&[(LEVEL, 0.5)]), [], "it was there");
    // One that says back what it was told has moved nothing.
    runs.set(LEVEL, 0.7, 0);
    *seen.says.lock().unwrap() = vec![(LEVEL, f64::from(0.7f32))];
    runs.block(BLOCK, None);
    assert_eq!(runs.moved(), []);
}

#[test]
fn what_a_chain_moves_is_what_its_editor_shows() {
    let (_seen, held, mut runs) = started();
    runs.set(SHAPE, held.to_play(SHAPE, 3.0), 0);
    runs.block(BLOCK, None);
    assert_eq!(held.value(SHAPE), Some(3.0));
}

#[test]
fn what_it_asks_of_its_host_is_what_is_to_be_done() {
    let (seen, held) = one();
    let nothing = Asked::default;
    let cases = [
        (
            Restart::kParamValuesChanged,
            Asked {
                values: true,
                ..nothing()
            },
        ),
        (
            Restart::kIoChanged,
            Asked {
                restart: true,
                ..nothing()
            },
        ),
        (
            Restart::kLatencyChanged,
            Asked {
                restart: true,
                latency: true,
                ..nothing()
            },
        ),
        (
            Restart::kParamTitlesChanged,
            Asked {
                settings: true,
                values: true,
                ..nothing()
            },
        ),
        (
            Restart::kReloadComponent,
            Asked {
                restart: true,
                settings: true,
                values: true,
                ..nothing()
            },
        ),
        (Restart::kNoteExpressionChanged, nothing()),
    ];
    for (flag, wanted) in cases {
        seen.at_the_editor(|host| unsafe {
            host.restartComponent(flag as i32);
        });
        assert_eq!(held.tend(), wanted, "{flag}");
        assert_eq!(held.tend(), nothing());
    }
}

#[test]
fn what_it_saves_is_a_preset_and_another_plugins_is_refused() {
    let (seen, held) = one();
    let saved = held.save().unwrap();
    assert!(saved.starts_with(b"VST3\x01\0\0\0AAAA0001000000020000000300000004"));
    held.open(&saved).unwrap();
    assert_eq!(seen.order().pop(), Some("words.setState"));
    let mut theirs = saved.clone();
    theirs[8] = b'B';
    for bad in [&theirs[..], &saved[..saved.len() - 1], b"", b"VST3"] {
        assert_eq!(held.open(bad), Err(Refused::NotItsState));
    }
    assert!(near(held.value(LEVEL).unwrap(), db(BEGINS)));
}

#[test]
fn it_is_told_that_it_is_rendered_as_it_is_started() {
    let (seen, mut held) = one();
    assert!(held.rendering(true));
    assert!(!held.tend().restart, "it is not started yet");
    let runs = held.start(RATE, BLOCK).unwrap();
    let offline = vst3::Steinberg::Vst::ProcessModes_::kOffline as i32;
    assert_eq!(seen.setup.lock().unwrap().0, offline);
    held.rendering(true);
    assert!(!held.tend().restart, "it is already");
    held.rendering(false);
    assert!(held.tend().restart);
    drop(runs);
}

#[test]
fn one_that_is_late_plays_none_of_its_old_sound_once_it_is_to_forget() {
    // Many forget nothing for being stopped: what they hold back, which is
    // as much as they are late, comes out first when they go on.
    let (seen, mut held) = one();
    seen.late.store(200, Relaxed);
    let mut runs = held.start(RATE, BLOCK).unwrap();
    let heard = |runs: &mut Runs, blocks: usize| {
        let each = (0..blocks).flat_map(|_| {
            assert!(runs.block(BLOCK, None));
            runs.output(1).to_vec()
        });
        each.collect::<Vec<_>>()
    };
    let begun = heard(&mut runs, 2);
    assert!(begun.iter().all(|x| *x == 0.25), "as it starts, all of it");
    for _ in 0..2 {
        runs.reset();
        let after = heard(&mut runs, 3);
        let silent = after.iter().take_while(|x| **x == 0.0).count();
        assert_eq!(silent, 200);
        assert!(after[200..].iter().all(|x| *x == 0.25));
    }
}

#[test]
fn it_is_told_where_the_song_is_and_nothing_that_is_not_known() {
    let (seen, _held, mut runs) = started();
    let song = Song {
        playing: true,
        recording: true,
        tempo: Some(127.3),
        beats: Some(1234.5),
        sample: Some(96_000),
        signature: Some((7, 8)),
        bar: Some(1232.0),
        bars: Some(352),
        looping: true,
        cycle: Some((1200.0, 1300.0)),
        frames: Some((30, true, false)),
        clock: Some(123_456_789),
    };
    let told = |runs: &mut Runs, song| {
        runs.block(BLOCK, song);
        *seen.context.lock().unwrap()
    };
    // But for a tempo and a bar, which there are always: some divide by
    // them without asking, and bring the host down.
    let counts = (State::kContTimeValid | State::kTempoValid | State::kTimeSigValid) as u32;
    let unknown = told(&mut runs, None).unwrap();
    assert_eq!((unknown.state, unknown.tempo), (counts, 120.0));
    assert_eq!(unknown.sampleRate, RATE);
    let all = told(&mut runs, Some(&song)).unwrap();
    assert_eq!((all.sampleRate, all.tempo), (RATE, 127.3));
    assert_eq!(
        (all.projectTimeMusic, all.barPositionMusic),
        (1234.5, 1232.0)
    );
    assert_eq!((all.cycleStartMusic, all.cycleEndMusic), (1200.0, 1300.0));
    assert_eq!((all.timeSigNumerator, all.timeSigDenominator), (7, 8));
    assert_eq!(
        (all.projectTimeSamples, all.systemTime),
        (96_000, 123_456_789)
    );
    assert_eq!(all.continousTimeSamples, BLOCK as i64, "one block before");
    // Two seconds in, at a thousandth part under 30 a second.
    assert_eq!(
        (all.frameRate.framesPerSecond, all.frameRate.flags),
        (30, 1)
    );
    assert_eq!(all.smpteOffsetSubframes, 4795);
    let none = told(&mut runs, Some(&Song::default())).unwrap();
    assert_eq!(none.state, counts);
    let signature = (none.timeSigNumerator, none.timeSigDenominator);
    assert_eq!((none.tempo, signature), (120.0, (4, 4)));
}

#[test]
fn it_is_told_its_track_cut_between_letters() {
    let (seen, held) = one();
    held.on_track("Drums, 3");
    assert_eq!(*seen.track.lock().unwrap(), ("Drums, 3".into(), 8));
    // Two units a letter, and an odd number of units of room.
    held.on_track(&"\u{1F941}".repeat(100));
    assert_eq!(seen.track.lock().unwrap().0, "\u{1F941}".repeat(63));
}

#[test]
fn one_that_rings_for_ever_says_so() {
    let (seen, held) = one();
    for (says, tail) in [(0, Some(0)), (4800, Some(4800)), (u32::MAX, None)] {
        seen.tail.store(says, Relaxed);
        assert_eq!(held.tail(), tail);
    }
}

#[test]
fn one_that_will_only_be_one_channel_is() {
    let seen = Arc::new(Seen::default());
    let mut held = made(&seen).unwrap();
    assert_eq!(held.channels(), (2, 2));
    // It may change its mind, and is asked again as it is started.
    seen.is_mono.store(true, Relaxed);
    let mut runs = held.start(RATE, BLOCK).unwrap();
    assert_eq!(held.channels(), (1, 1));
    assert!(runs.block(BLOCK, None));
}

#[test]
fn an_instruments_other_outputs_are_heard_only_once_they_are_asked_for() {
    let seen = Arc::new(Seen::default());
    seen.takes.store(NOTHING, Relaxed);
    *seen.more.lock().unwrap() = vec![("Kick", 2), ("Hat", 1)];
    let mut held = made(&seen).unwrap();
    let named: Vec<_> = held.outputs();
    let named: Vec<_> = named.iter().map(|o| (&o.name[..], o.channels)).collect();
    assert_eq!(named, [("Main", 2), ("Kick", 2), ("Hat", 1)]);
    // One may play into its first what nothing else is there to take, so
    // the rest are off until somebody says, and can be off again.
    for every in [false, true, false] {
        held.every_output(every);
        let mut runs = held.start(RATE, BLOCK).unwrap();
        let on = if every { vec![0, 1, 2] } else { vec![0] };
        assert_eq!(Vec::from_iter(seen.on_outs.lock().unwrap().clone()), on);
        assert!(runs.block(BLOCK, None));
        for (port, ch) in [(1, 0), (1, 1), (2, 0)] {
            let want = if every { port as f32 } else { 0.0 };
            let sound = runs.output_of(port, ch);
            assert!(sound.iter().all(|x| *x == want), "{every}: {port}, {ch}");
        }
        assert!(runs.output(0).iter().all(|x| *x == 0.0));
    }
}

#[test]
fn a_block_allocates_nothing() {
    let mut held = {
        let library = Library::open_as(&built("kit-hold-held"), Format::Vst3).unwrap();
        library.alone();
        library.make(&library.plugins()[0].id).unwrap()
    };
    let gain = held.settings()[0].id;
    let mut runs = held.start(RATE, BLOCK).unwrap();
    runs.block(BLOCK, None);
    let song = Song::default();
    let count = kit_test::allocations(|| {
        for k in 0..50u8 {
            for at in [90, 10, 50] {
                runs.set(gain, f64::from(k) / 50.0, at);
            }
            runs.midi([0x90, 60, k], 5);
            runs.midi([0xB0, 1, k], 5);
            runs.block(BLOCK, Some(&song));
            runs.reset();
        }
    });
    assert_eq!(count, 0);
}

fn built(name: &str) -> PathBuf {
    let examples = kit::built::folder().join("examples");
    let file = examples.join(kit_hold::file_of(name));
    assert!(
        file.exists(),
        "{file:?} is built by `cargo test -p kit-hold`, with no `--test`"
    );
    file
}

// A folder of a test's own, gone when it is.
struct Folder(PathBuf);

impl Folder {
    fn new(name: &str) -> Self {
        Self(kit::built::scratch(&format!("kit-hold-{name}")))
    }
}

impl Drop for Folder {
    fn drop(&mut self) {
        // One with a library open in it cannot go on Windows.
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

#[test]
fn both_formats_are_listed_and_a_bundle_is_one_file() {
    let folder = Folder::new("both");
    let inside = folder.0.join("A maker/Third.vst3/Contents/x86_64-win");
    std::fs::create_dir_all(&inside).unwrap();
    for file in [
        folder.0.join("First.vst3"),
        folder.0.join("First.clap"),
        folder.0.join("second.VST3"),
        inside.join("Third.vst3"),
        folder.0.join("Fourth.vst3.txt"),
    ] {
        std::fs::write(file, "").unwrap();
    }
    let found = kit_hold::installed(std::slice::from_ref(&folder.0));
    let found: Vec<_> = found.iter().map(|one| (&*one.name, one.format)).collect();
    let wanted = [
        ("First", Format::Clap),
        ("First", Format::Vst3),
        ("second", Format::Vst3),
        ("Third", Format::Vst3),
    ];
    assert_eq!(found, wanted);
}

#[test]
fn a_bundle_is_opened_by_what_it_has_for_this_computer() {
    // Beside what was built and not in a folder that goes: a library
    // that has been opened stays open, and its file with it.
    let folder = kit::built::folder().join("bundles");
    let (place, kind) = match cfg!(windows) {
        true => ("x86_64-win", "vst3"),
        false => ("x86_64-linux", "so"),
    };
    for (bundle, place, inner, opens) in [
        ("Named.vst3", place, "Named", true),
        ("Renamed.vst3", place, "Named", true),
        ("Other.vst3", "another-kind", "Other", false),
    ] {
        let bundle = folder.join(bundle);
        let inside = bundle.join("Contents").join(place);
        std::fs::create_dir_all(&inside).unwrap();
        let inner = inside.join(inner).with_extension(kind);
        std::fs::copy(built("kit-hold-held"), inner).unwrap();
        match Library::open(&bundle) {
            Ok(library) => {
                assert!(opens && library.alone());
                assert_eq!(library.plugins()[0].name, "Held Gain");
            }
            Err(why) => {
                let words = why.to_string();
                assert!(!opens && words.contains("this kind of computer"), "{words}");
            }
        }
    }
}

#[cfg(windows)]
#[test]
fn an_editor_is_put_in_a_window_sized_and_goes_with_its_plugin() {
    let (seen, mut held) = one();
    assert!(held.has_editor());
    seen.order();

    let editor = held.editor(1.5).unwrap();
    assert_eq!(held.editor(1.0).err(), Some(Refused::Showing));
    assert!(editor.put_in(0x1234 as _).is_ok());
    assert_eq!(*seen.window.lock().unwrap(), (0x1234, 1.5));
    assert_eq!(editor.size(), (600, 400));
    // No smaller than it can be, whatever its window is.
    assert_eq!(editor.resize((100, 700)), (300, 700));
    assert_eq!(*seen.size.lock().unwrap(), (300, 700));

    // It is not the size it asks to be until it is told that it is.
    assert_eq!(editor.wants(), None);
    seen.asks_for_size(800, 500);
    assert_eq!(*seen.size.lock().unwrap(), (300, 700));
    assert_eq!(editor.wants(), Some((800, 500)));
    assert_eq!(*seen.size.lock().unwrap(), (800, 500));
    assert_eq!(editor.wants(), None);

    // It is made ready to play, and again, with its editor open.
    drop(held.start(RATE, BLOCK).unwrap());
    drop(held.start(2.0 * RATE, BLOCK).unwrap());
    seen.calls
        .lock()
        .unwrap()
        .retain(|name| name.starts_with("view"));
    drop(held);
    assert!(editor.is_gone());
    assert_eq!(editor.resize((500, 500)), (640, 400), "there is nothing");
    drop(editor);
    let order = seen.order();
    let wanted = [
        "view.create",
        "view.attached",
        "view.onSize",
        "view.onSize",
        "view.removed",
        "view.gone",
        "off",
        "sound.disconnect",
        "words.disconnect",
        "words.terminate",
        "sound.terminate",
    ];
    assert_eq!(order, wanted);
}

#[cfg(windows)]
#[test]
fn one_that_turns_out_to_have_no_editor_is_not_asked_again() {
    let (seen, held) = one();
    seen.has_no_editor.store(true, Relaxed);
    assert_eq!(held.editor(1.0).err(), Some(Refused::NoEditor));
    assert!(!held.has_editor());
    // And one that has can be opened again.
    let (_seen, held) = one();
    drop(held.editor(1.0).unwrap());
    assert!(held.editor(1.0).is_ok());
}

#[test]
fn one_with_no_sound_in_is_an_instrument_and_its_sidechain_is_told_apart() {
    for (takes, channels, keys) in [
        (0, (2, 2), vec![]),
        (NOTHING, (0, 2), vec![]),
        (A_KEY, (0, 2), vec![2]),
    ] {
        let seen = Arc::new(Seen::default());
        seen.takes.store(takes, Relaxed);
        let mut held = made(&seen).unwrap();
        assert_eq!((held.channels(), held.keys()), (channels, keys.clone()));
        assert_eq!(held.is_instrument(), channels.0 == 0);
        assert!(held.takes_notes());
        let mut runs = held.start(RATE, BLOCK).unwrap();
        assert_eq!(runs.takes_sound(), channels.0 > 0);
        for key in 0..keys.len() {
            runs.key(key, 1)[0] = 1.0;
        }
        runs.midi([0x90, 60, 127], 5);
        assert!(runs.block(BLOCK, None));
        assert_eq!(*seen.notes.lock().unwrap(), [(0, 60, 1.0, 5)]);
    }
}
