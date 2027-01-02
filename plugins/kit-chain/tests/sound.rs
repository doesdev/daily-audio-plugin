//! What Kit Chain itself promises, as a host and its page have it.

mod common;
mod step;

use common::Open;
use kit::look::{Answer, CHAIN, Look, Tried};
use kit::{Keep, Param, Plugin, Shared, Spec};
use kit_chain::crew::Shop;
use kit_chain::layout::{Item, Layout, Step, Which};
use kit_chain::side::SHOP;
use kit_chain::worn::Wear;
use kit_chain::{GAIN_IN, KitChain, MATCH, MIX, OUTPUT};
use kit_clap::testing::Host;
use kit_hold::{Format, Library, file_of};
use kit_test::signals;
use kit_webui::vstpreset::{self, Preset};
use serde_json::{Value, json};
use std::path::{Path, PathBuf};
use std::sync::{Mutex, MutexGuard, OnceLock};
use std::time::{Duration, Instant};
use step::{DRIVE, LATE, LATER, SLOW};

const RATE: f32 = 48_000.0;
const BLOCK: usize = 128;

// The one folder every chain here finds plugins in, with one plugin.
fn folder() -> &'static Path {
    static FOLDER: OnceLock<PathBuf> = OnceLock::new();
    FOLDER.get_or_init(|| {
        kit::send::alone();
        let folder = kit::built::scratch("kit-chain");
        let built = kit::built::folder()
            .join("examples")
            .join(file_of("kit-chain-held-step"));
        for name in ["Chain Step.clap", "Chain Step.vst3"] {
            std::fs::copy(&built, folder.join(name))
                .expect("`cargo test -p kit-chain` builds it, with no `--test`");
        }
        let shop = folder.clone();
        let _ = SHOP.set(Box::new(move || Shop {
            folders: vec![shop.clone()],
            wire: None,
            songs: None,
        }));
        assert!(library_in(&folder).alone());
        let other = Library::open(&folder.join("Chain Step.vst3"));
        assert!(other.unwrap().alone());
        folder
    })
}

fn library_in(folder: &Path) -> &'static Library {
    Library::open(&folder.join("Chain Step.clap")).unwrap()
}

// How many of the plugins in the folder are alive is counted, so no two
// tests that have any run at once.
fn alone() -> MutexGuard<'static, ()> {
    static ONE: Mutex<()> = Mutex::new(());
    folder();
    ONE.lock().unwrap_or_else(|e| e.into_inner())
}

fn alive() -> usize {
    let file = folder().join("Chain Step.clap");
    let library = unsafe { libloading::Library::new(file) }.unwrap();
    let count = unsafe { library.get::<extern "C" fn() -> usize>(b"steps_alive\0") };
    count.unwrap()()
}

// What one of them saves, set so.
fn state(settings: &[(u32, f64)]) -> Vec<u8> {
    let library = library_in(folder());
    let mut held = library.make("dev.kit.chain-step").unwrap();
    let mut runs = held.start(RATE as f64, BLOCK).unwrap();
    for (id, value) in settings {
        runs.set(*id, *value, 0);
    }
    assert!(runs.block(BLOCK, None));
    held.save().unwrap()
}

fn step(key: u32) -> Item {
    Item::Step(Step {
        key,
        which: Which {
            file: "Chain Step".into(),
            format: Format::Clap,
            id: "dev.kit.chain-step".into(),
            name: "Chain Step".into(),
            maker: "kit".into(),
            version: "0.1.0".into(),
        },
        wear: Wear {
            matched: false,
            ..Wear::default()
        },
        ..Step::default()
    })
}

fn chain(steps: usize) -> Layout {
    Layout {
        items: (1..=steps as u32).map(step).collect(),
        last: steps as u32,
        ..Layout::default()
    }
}

// The same as the page has it, of either format.
fn written(format: Format, steps: usize) -> Value {
    let mut layout = chain(steps);
    if format == Format::Vst3 {
        for item in &mut layout.items {
            let Item::Step(step) = item else { continue };
            step.which.format = format;
            step.which.id = step::VST3_ID.into();
        }
    }
    layout.write()
}

// A project with a chain in it, each step saved as `states` has it.
fn project(settings: &[(usize, f64)], states: &[Vec<u8>]) -> Vec<u8> {
    let spec = Spec::of::<KitChain>();
    let shared = Shared::new(&spec);
    let keep = Keep::of::<KitChain>();
    for (index, plain) in settings {
        let param: &Param = &KitChain::PARAMS[*index];
        shared.set(*index, param.normalized(*plain));
    }
    let layout = chain(states.len()).write().to_string();
    keep.put(CHAIN, layout.as_bytes());
    for (k, state) in states.iter().enumerate() {
        keep.put(&format!("step.{}", k + 1), state);
    }
    kit::state::save(&spec, &shared, &keep)
}

fn sung() -> Vec<Vec<f32>> {
    let x = signals::sung(RATE);
    let mut y = x.clone();
    y.reverse();
    vec![x, y]
}

fn furthest(a: &[Vec<f32>], late: usize, want: impl Fn(usize, usize) -> f32) -> f32 {
    let off = a.iter().enumerate().flat_map(|(ch, a)| {
        let want = &want;
        let heard = a.iter().enumerate().skip(late);
        heard.map(move |(i, x)| (x - want(ch, i - late)).abs())
    });
    off.fold(0.0, f32::max)
}

fn driven(x: f32, by: f32) -> f32 {
    (x * by).tanh() / by.tanh()
}

#[test]
fn with_nothing_in_it_the_sound_goes_by() {
    let _one = alone();
    let sound = sung();
    let mut host = Host::load::<KitChain>(RATE, BLOCK);
    let out = host.render(&sound, sound[0].len(), BLOCK);
    assert_eq!(host.latency(), 0);
    assert_eq!(furthest(&out, 0, |ch, i| sound[ch][i]), 0.0);
}

#[test]
fn a_project_opens_with_its_plugins_in_it_and_is_saved_the_same() {
    let _one = alone();
    let sound = sung();
    let states = [state(&[(DRIVE, 3.0)]), state(&[(DRIVE, 1.5)])];
    let project = project(&[], &states);
    let before = alive();
    {
        let mut host = Host::load::<KitChain>(RATE, BLOCK);
        assert!(host.restore(&project));
        assert_eq!(alive(), before + 2);
        // From the first sample, as a host that renders at once has it.
        let out = host.render(&sound, sound[0].len(), BLOCK);
        let want = |ch: usize, i: usize| driven(driven(sound[ch][i], 3.0), 1.5);
        let off = furthest(&out, 0, want);
        assert!(off < 1e-6, "{off}");
        assert_eq!(host.save(), project);

        // Stopped and started by the host, they are the ones they were.
        host.restart();
        assert_eq!(alive(), before + 2);
        let again = host.render(&sound, sound[0].len(), BLOCK);
        assert!(furthest(&again, 0, want) < 1e-6);
    }
    assert_eq!(alive(), before, "none is left behind");
}

#[test]
fn a_chain_that_is_late_has_the_host_told_and_its_mix_lines_up() {
    let _one = alone();
    let sound = sung();
    let late = state(&[(LATE, 300.0)]);
    let project = project(&[(MIX, 50.0)], &[late]);
    let mut host = Host::load::<KitChain>(RATE, BLOCK);
    assert!(host.restore(&project));
    host.render(&sound, 4096, BLOCK);
    assert_eq!(host.restarts_asked(), 1);
    assert_eq!(host.restart(), 300);
    host.render(&[vec![0.0; 9600], vec![0.0; 9600]], 9600, BLOCK);
    let out = host.render(&sound, sound[0].len(), BLOCK);
    let off = furthest(&out, 300, |ch, i| sound[ch][i]);
    assert!(off < 1e-6, "{off}");
    assert_eq!(host.restarts_asked(), 1);
}

#[test]
fn its_levels_push_and_trim_and_it_is_matched_to_what_came_in() {
    let _one = alone();
    let tone: Vec<f32> = (0..96_000)
        .map(|i| 0.1 * (i as f32 * 440.0 / RATE * std::f32::consts::TAU).sin())
        .collect();
    let rms = |x: &[f32]| (x.iter().map(|x| x * x).sum::<f32>() / x.len() as f32).sqrt();
    let play = |settings: &[(usize, f64)]| {
        let mut host = Host::load::<KitChain>(RATE, BLOCK);
        assert!(host.restore(&project(settings, &[state(&[(DRIVE, 4.0)])])));
        let out = host.render(&[tone.clone(), tone.clone()], tone.len(), BLOCK);
        20.0 * (rms(&out[0][48_000..]) / rms(&tone[48_000..])).log10()
    };
    let louder = play(&[]);
    assert!(louder > 10.0, "{louder}");
    assert!((play(&[(OUTPUT, -6.0)]) - louder + 6.0).abs() < 0.05);
    let pushed = play(&[(GAIN_IN, 12.0)]);
    assert!(pushed > louder + 3.0 && pushed < louder + 12.0, "{pushed}");
    for settings in [&[(MATCH, 1.0)][..], &[(MATCH, 1.0), (GAIN_IN, 12.0)]] {
        let off = play(settings);
        assert!(off.abs() < 0.2, "{off}");
    }
    assert!((play(&[(MATCH, 1.0), (OUTPUT, 3.0)]) - 3.0).abs() < 0.2);
}

#[test]
fn the_page_finds_a_plugin_puts_it_in_and_moves_its_settings() {
    let _one = alone();
    let mut open = Open::new(folder());
    open.say(json!({ "open": true, "list": true }));
    let there = open.until("there", |_| true);
    // Once, however many formats it is there in.
    let row = json!({ "name": "Chain Step", "formats": ["CLAP", "VST3"] });
    assert_eq!(there["all"], json!([row]));
    drop(open);
    puts_in("CLAP", "clap", "dev.kit.chain-step");
    puts_in("VST3", "vst3", step::VST3_ID);
}

fn puts_in(format: &str, key: &str, id: &str) {
    let mut open = Open::new(folder());
    open.say(json!({ "open": true, "pick": "Chain Step", "format": format, "for": 7 }));
    let picked = open.until("picked", |_| true);
    assert_eq!(picked["for"], 7);
    assert_eq!(picked["all"].as_array().map(Vec::len), Some(1), "{picked}");
    let which = &picked["all"][0];
    assert_eq!(which[key], id);
    assert_eq!(
        (&which["name"], &which["version"]),
        (&json!("Chain Step"), &json!("0.1.0"))
    );

    open.say(json!({ "chain": { "steps": [which] } }));
    let chain = open.until("chain", |said| said["chain"]["steps"][0]["key"] == 1);
    assert_eq!(chain["not"], json!({}));
    assert_eq!(
        chain["chain"]["steps"][0]["match"], true,
        "matched, as a new step is"
    );

    open.until("river", |said| {
        said["joints"].as_array().is_some_and(|all| all.len() == 2)
    });
    open.say(json!({ "settings": 1 }));
    let rows = open.until("settings", |_| true);
    let row = |rows: &Value, id: u32| {
        let all = rows["rows"].as_array().unwrap().clone();
        all.into_iter().find(|row| row["id"] == id).unwrap()
    };
    assert_eq!(row(&rows, DRIVE)["title"], "Drive");
    // Its own and none of what only stands in for something else: what the
    // kit adds to this plugin, but for how the bands of a Mix are told apart,
    // as it has no bands.
    let (all, shown) = (&rows["in_all"], rows["rows"].as_array().unwrap().len());
    let added = Spec::of::<KitChain>().params[KitChain::PARAMS.len()..].iter();
    let own = added.filter(|row| row.id != kit::BAND_SPLIT_ID).count() + 6;
    assert_eq!((all, shown), (&json!(own), own), "{format}");
    open.say(json!({ "set": { "step": 1, "id": DRIVE, "to": 7.5 } }));
    open.until("river", |_| true);
    open.say(json!({ "settings": 1 }));
    let rows = open.until("settings", |_| true);
    assert_eq!(row(&rows, DRIVE)["at"], 7.5);
}

#[test]
fn a_plugin_that_is_not_there_is_named_and_says_why() {
    let _one = alone();
    let mut open = Open::new(folder());
    open.say(json!({ "open": true, "pick": "Gone", "for": 1 }));
    let picked = open.until("picked", |_| true);
    assert_eq!(picked["trouble"], "It is not on this computer");

    let mut layout = chain(1);
    let Item::Step(gone) = &mut layout.items[0] else {
        panic!("a step");
    };
    gone.which.file = "Gone".into();
    open.say(json!({ "chain": layout.write() }));
    let told = open.until("chain", |said| said["not"]["1"].is_string());
    assert_eq!(told["not"]["1"], "It is not on this computer");
}

#[test]
fn what_is_moved_inside_the_chain_is_the_projects_a_moment_after() {
    let _one = alone();
    let mut open = Open::new(folder());
    open.say(json!({ "open": true, "chain": chain(1).write() }));
    open.until("chain", |said| said["chain"]["steps"][0]["key"] == 1);
    open.say(json!({ "set": { "step": 1, "id": DRIVE, "to": 7.0 } }));
    open.until("said", |_| true);
    assert_eq!(open.keep.get("step.1"), None, "not while it is moved");
    let until = Instant::now() + Duration::from_secs(5);
    while open.keep.get("step.1").is_none() {
        assert!(Instant::now() < until, "the project never had it");
        open.play();
    }
}

#[test]
fn a_preset_carries_the_plugins_and_how_each_was_set_to_another_chain() {
    let _one = alone();
    let mut theirs = Open::new(folder());
    theirs.say(json!({ "open": true, "chain": chain(2).write() }));
    let plays = |steps: usize| {
        move |said: &Value| {
            let joints = said["joints"].as_array();
            joints.is_some_and(|all| all.len() == steps + 1)
        }
    };
    theirs.until("river", plays(2));
    theirs.say(json!({ "set": { "step": 2, "id": DRIVE, "to": 7.0 } }));
    theirs.until("said", |_| true);
    // Whatever was moved last is in it, without waiting for a save.
    let carried = theirs.carried();
    assert_eq!(
        Spec::of::<KitChain>().carried_words(&carried),
        "Chain Step, Chain Step"
    );
    drop(theirs);

    let mut open = Open::new(folder());
    open.say(json!({ "open": true, "chain": chain(3).write() }));
    open.until("river", plays(3));
    open.give(&carried);
    let laid = open.until("laid", |_| true)["chain"].clone();
    let keys: Vec<&Value> = laid["steps"].as_array().unwrap().iter().collect();
    assert_eq!(
        [&keys[0]["key"], &keys[1]["key"], &laid["last"]],
        [&json!(4), &json!(5), &json!(5)]
    );
    // Nothing has changed until the page says so.
    open.stay(0.2);
    assert_eq!(open.carried().len(), 4);

    open.say(json!({ "chain": laid }));
    open.until("river", plays(2));
    open.say(json!({ "settings": 5 }));
    let rows = open.until("settings", |_| true);
    let drive = rows["rows"].as_array().unwrap().iter();
    let drive = drive.clone().find(|row| row["id"] == DRIVE).unwrap();
    assert_eq!(drive["at"], 7.0);
    let parts = open.carried();
    let names: Vec<&str> = parts.iter().map(|(name, _)| name).collect();
    assert_eq!(names, [CHAIN, "step.4", "step.5"]);
}

// What comes back from a trial of the chain with `values`.
fn tried(open: &mut Open, look: &Look, values: &[f64], sound: &[Vec<f32>]) -> Tried {
    let until = Instant::now() + Duration::from_secs(20);
    let mut asked = None;
    loop {
        assert!(Instant::now() < until, "it was never tried");
        open.play();
        asked = asked.or_else(|| look.try_out(512, false, values, [&sound[0], &sound[1]]));
        match asked.map(|asked| look.tried(asked)) {
            Some(Answer::Yes(tried)) => return tried,
            Some(Answer::No) => panic!("it would not be tried"),
            _ => (),
        }
    }
}

#[test]
fn a_test_is_put_through_a_copy_of_everything_in_the_chain() {
    let _one = alone();
    {
        let mut open = Open::new(folder());
        let look = open.look();
        open.say(json!({ "open": true, "chain": chain(2).write() }));
        open.until("chain", |said| said["chain"]["steps"][1]["key"] == 2);
        open.say(json!({ "set": { "step": 1, "id": DRIVE, "to": 3.0 } }));
        open.until("said", |_| true);
        open.stay(0.3);
        let playing = alive();

        // As the chain is now, and not as a project last kept it.
        let sound = sung();
        let values = open.values();
        let first = tried(&mut open, &look, &values, &sound);
        let want = |ch: usize, i: usize| driven(sound[ch][i], 3.0);
        let off = furthest(&first.sound, 0, want);
        assert!(off < 1e-6, "{off}");
        assert_eq!(alive(), playing + 2, "it is kept for the next");

        // The next finds nothing of the last in it, and the chain as it
        // has since become.
        open.say(json!({ "set": { "step": 2, "id": LATE, "to": 300.0 } }));
        open.until("said", |_| true);
        open.stay(0.5);
        let next = tried(&mut open, &look, &values, &sound);
        assert_eq!(next.late, 300);
        let off = furthest(&next.sound, 300, want);
        assert!(off < 1e-6, "{off}");
    }
    assert_eq!(alive(), 0, "none is left behind");
}

#[test]
fn whoever_looks_is_told_which_instance_each_step_is() {
    let _one = alone();
    [Format::Clap, Format::Vst3]
        .into_iter()
        .for_each(tells_which);
}

fn tells_which(format: Format) {
    let mut open = Open::new(folder());
    let look = open.look();
    let mut two = written(format, 2);
    let second = two["steps"][1].take();
    two["steps"] = json!([two["steps"][0], {
        "kind": "split", "key": 3, "split": "alike", "at": [],
        "lanes": [{ "steps": [second] }, { "steps": [] }],
    }]);
    open.say(json!({ "open": true, "chain": two }));
    let uid = |step: &Value| step["uid"].as_str().map(str::to_string);
    let until = Instant::now() + Duration::from_secs(10);
    let (first, second) = loop {
        assert!(Instant::now() < until, "nobody was told");
        open.play();
        let told = look.about().chain.clone().unwrap_or_default();
        let told: Value = serde_json::from_str(&told).unwrap_or(Value::Null);
        let lane = &told["steps"][1]["lanes"][0];
        if let Some(both) = uid(&told["steps"][0]).zip(uid(&lane["steps"][0])) {
            break both;
        }
    };
    assert_ne!(first, second);
    // A project is not changed by who they happen to be today.
    let kept = String::from_utf8(open.keep.get(CHAIN).unwrap()).unwrap();
    assert!(!kept.contains("uid"), "{kept}");
}

#[test]
fn what_each_step_is_worth_is_how_far_the_sound_is_without_it() {
    let _one = alone();
    {
        let mut open = Open::new(folder());
        open.say(json!({ "open": true, "chain": chain(3).write() }));
        open.until("chain", |said| said["chain"]["steps"][2]["key"] == 3);
        open.say(json!({ "set": { "step": 1, "id": DRIVE, "to": 6.0 } }));
        open.until("said", |_| true);
        open.say(json!({ "set": { "step": 3, "id": SLOW, "to": 0.95 } }));
        open.until("said", |_| true);
        open.stay(3.0);
        let playing = alive();
        open.say(json!({ "missed": true }));
        let missed = open.until("missed", |_| true);
        assert_eq!(missed["trouble"], Value::Null);
        let by = |k: usize| missed["steps"][k]["by"].as_f64().unwrap();
        assert_eq!(by(1), 0.0, "the one that does nothing: {missed}");
        assert!(by(0) > 0.5, "the one that bends it: {missed}");
        assert!(by(2) > 0.5, "the one that dulls it: {missed}");
        let until = Instant::now() + Duration::from_secs(5);
        while alive() > playing {
            assert!(Instant::now() < until, "the copies were kept");
            open.play();
        }
        // Asked again and gone at once, it is not waited for.
        open.say(json!({ "missed": true }));
        open.play();
    }
    assert_eq!(alive(), 0, "none is left behind");
}

#[cfg(windows)]
mod windows {
    use super::*;
    use kit_webui::testing::{HostWindow, pump};
    use std::ffi::c_void;

    type Hwnd = *mut c_void;
    #[link(name = "user32")]
    unsafe extern "system" {
        fn FindWindowW(class: *const u16, title: *const u16) -> Hwnd;
        fn GetWindow(hwnd: Hwnd, which: u32) -> Hwnd;
        fn SendMessageW(hwnd: Hwnd, msg: u32, w: usize, l: isize) -> isize;
    }
    const CHILD: u32 = 5;
    const WM_CLOSE: u32 = 0x0010;

    fn window() -> Option<Hwnd> {
        let wide = |s: &str| s.encode_utf16().chain([0]).collect::<Vec<u16>>();
        let (class, title) = (wide("kit-apart"), wide("Chain Step"));
        let hwnd = unsafe { FindWindowW(class.as_ptr(), title.as_ptr()) };
        (!hwnd.is_null()).then_some(hwnd)
    }

    fn until(open: &mut Open, what: &str, is: impl Fn() -> bool) {
        let until = Instant::now() + Duration::from_secs(20);
        while !is() {
            assert!(Instant::now() < until, "{what}");
            pump(10);
            open.play();
        }
    }

    // With a real webview in it, as ours have: run where there is one.
    #[test]
    #[ignore]
    fn a_steps_own_editor_opens_in_a_window_and_goes_with_the_step() {
        let _one = alone();
        [Format::Clap, Format::Vst3].into_iter().for_each(opens);
    }

    fn opens(format: Format) {
        let _host = HostWindow::open();
        let mut open = Open::new(folder());
        let say = |open: &mut Open, said: Value| {
            open.say(said);
            open.play();
        };
        say(
            &mut open,
            json!({ "open": true, "chain": written(format, 2) }),
        );
        let told = open.until("chain", |said| said["edited"] == json!([1, 2]));
        assert_eq!(told["not"], json!({}));

        say(&mut open, json!({ "edit": 1 }));
        assert_eq!(open.until("opened", |_| true)["trouble"], Value::Null);
        let first = window().expect("a window");
        assert!(!unsafe { GetWindow(first, CHILD) }.is_null(), "it is empty");

        // Asked for again, it is the same one.
        say(&mut open, json!({ "edit": 1 }));
        open.until("opened", |_| true);
        assert_eq!(window(), Some(first));

        // Shut by a person, it opens again.
        unsafe { SendMessageW(first, WM_CLOSE, 0, 0) };
        until(&mut open, "it stayed when it was shut", || {
            window().is_none()
        });
        say(&mut open, json!({ "edit": 1 }));
        assert_eq!(open.until("opened", |_| true)["trouble"], Value::Null);
        assert!(window().is_some());

        // Taken out of the chain, a step takes its window with it.
        let left = json!({ "last": 2, "steps": [written(format, 2)["steps"][1]] });
        say(&mut open, json!({ "chain": left }));
        until(&mut open, "it stayed without its step", || {
            window().is_none()
        });

        // And one that is open is no trouble to a chain that is let go.
        say(&mut open, json!({ "edit": 2 }));
        open.until("opened", |_| true);
        drop(open);
        assert!(window().is_none());
        assert_eq!(alive(), 0);
    }
}

// One plugin as a song's channel has it kept, by when it was made.
fn kept(root: &Path, name: &str, class: &str, made: u64, state: Vec<u8>) {
    let about = [("PlugInName", name), ("DapMade", &made.to_string())];
    let preset = Preset {
        class: class.into(),
        state,
        about: about.map(|(id, v)| (id.into(), v.into())).to_vec(),
    };
    let dir = root.join("Slow Water/Bass");
    std::fs::create_dir_all(&dir).unwrap();
    let file = dir.join(format!("{name}.vstpreset"));
    std::fs::write(file, vstpreset::encode(&preset)).unwrap();
}

#[test]
fn a_whole_channel_of_another_song_is_brought_in_as_steps() {
    let _one = alone();
    let songs = kit::built::scratch("kit-chain-songs");
    let both = kit::built::scratch("kit-chain-vst3");
    let file = "Chain Step.vst3";
    std::fs::copy(folder().join(file), both.join(file)).unwrap();
    assert!(Library::open(&both.join(file)).unwrap().alone());

    let sent = kit::send::SEND_IDS;
    let states = [state(&[(DRIVE, 3.0)]), state(&[(DRIVE, 5.0)])];
    let [a, b, c, d] = KitChain::INFO.vst3_processor;
    let own = format!("{a:08X}{b:08X}{c:08X}{d:08X}");
    kept(&songs, "Gone", "00", 30, Vec::new());
    kept(&songs, "Kit Chain", &own, 10, project(&[], &states));
    let last = state(&[(DRIVE, 7.0), (sent, 1.0)]);
    kept(&songs, "Chain Step", step::VST3_ID, 20, last);

    for shop in [folder(), &both] {
        let mut open = Open::beside(shop, Some(&songs));
        open.say(json!({ "open": true, "songs": true }));
        let told = open.until("channels", |_| true)["all"].clone();
        assert_eq!(told.as_array().map(Vec::len), Some(1), "{told}");
        assert_eq!(told[0]["id"], "Slow Water/Bass");
        let names = json!(["Kit Chain (Chain Step, Chain Step)", "Chain Step", "Gone"]);
        assert_eq!(
            (&told[0]["plugins"], &told[0]["ordered"]),
            (&names, &json!(true))
        );

        // Numbered past what the page has given out and this has yet to
        // hear of.
        open.say(json!({ "channel": "Slow Water/Bass", "past": 4 }));
        let brought = open.until("brought", |_| true);
        let gone = json!([{ "name": "Gone", "why": "It is not on this computer" }]);
        assert_eq!(brought["not"], gone);
        let mut chain = brought["chain"].clone();
        let steps = chain["steps"].as_array_mut().unwrap();
        let keys: Vec<Value> = steps.iter().map(|step| step["key"].clone()).collect();
        assert_eq!(keys, [5, 6, 7]);
        assert_eq!(steps[2]["match"], false, "as it was there");
        if shop == both {
            // What was in a chain is of the format it was there in.
            steps.drain(..2);
        }
        let there: Vec<u64> = steps.iter().map(|s| s["key"].as_u64().unwrap()).collect();
        open.say(json!({ "chain": chain }));
        open.until("river", |said| {
            let joints = said["joints"].as_array();
            joints.is_some_and(|all| all.len() == there.len() + 1)
        });
        for key in there {
            open.say(json!({ "settings": key }));
            let rows = open.until("settings", |said| said["step"] == key);
            let at = |id: u32| {
                let rows = rows["rows"].as_array().unwrap();
                rows.iter().find(|row| row["id"] == id).unwrap()["at"].clone()
            };
            let drive = [3.0, 5.0, 7.0][key as usize - 5];
            assert_eq!((at(DRIVE), at(sent)), (json!(drive), json!(0.0)), "{key}");
        }
    }

    // One nobody has is not brought, and nothing is said of it.
    let mut open = Open::beside(folder(), Some(&songs));
    open.say(json!({ "open": true, "channel": "Slow Water/Drums", "past": 0 }));
    open.stay(0.2);
    assert!(open.said.iter().all(|said| said["kind"] != "brought"));
}

#[test]
fn a_vst3_that_renders_and_then_plays_has_its_chain_in_both() {
    let _one = alone();
    let sound = sung();
    let states = [state(&[(DRIVE, 3.0)]), state(&[(DRIVE, 1.5)])];
    let project = project(&[], &states);
    let before = alive();
    {
        let mut host = kit_vst3::testing::Host::load::<KitChain>(RATE, BLOCK);
        assert!(host.restore(&project));
        let want = |ch: usize, i: usize| driven(driven(sound[ch][i], 3.0), 1.5);
        for (now, rendering) in [
            ("opened", None),
            ("rendering", Some(true)),
            ("playing again", Some(false)),
        ] {
            if let Some(on) = rendering {
                host.offline(on);
            }
            let out = host.render(&sound, sound[0].len(), BLOCK);
            let off = furthest(&out, 0, want);
            assert!(off < 1e-6, "{now}: {off}");
            assert_eq!(alive(), before + 2, "{now}: they are the ones they were");
        }
    }
    assert_eq!(alive(), before, "none is left behind");
}

#[test]
fn a_chain_comes_through_what_a_host_asks_of_it() {
    let _one = alone();
    // One is later in a render than as it plays, as anything of ours
    // that is at its best in one may be.
    let later = [(DRIVE, 3.0), (LATER, 37.0)];
    let states = [state(&later), state(&[(DRIVE, 1.5)])];
    let before = alive();
    kit_test::session::run::<KitChain>(Some(&project(&[], &states)));
    assert_eq!(alive(), before, "none is left behind");
}
