//! What Kit Introspect promises: that it changes nothing itself, and
//! that what it says of another is so. The others here are small
//! plugins whose effect is known beforehand, run as a host runs them,
//! each an instance with links and memory of its own.

mod common;

use common::{BLOCK, Looker, RATE, Seat, plays};
use kit::{Block, Info, Param, Plugin, Role, Runner, Spec};
use kit_introspect::KitIntrospect;
use kit_test::signals;
use serde_json::{Value, json};
use std::path::PathBuf;

/// Turns it up or down, and can bend it.
struct Louder;

const DB: usize = 0;
const BEND: usize = 1;

impl Plugin for Louder {
    const INFO: &'static Info = info!("Louder");
    const PARAMS: &'static [Param] = &[
        kit::range(0, "gain", "Gain", "", (-24.0, 24.0, 0.0), "dB"),
        kit::toggle(1, "bend", "Bend", "", false),
    ];

    fn new() -> Self {
        Self
    }

    fn prepare(&mut self, _: f32, _: usize) {}

    fn process(&mut self, block: &mut Block) {
        let gain = 10f32.powf(block.value(DB) / 20.0);
        let bends = block.on(BEND);
        for ch in 0..2 {
            let (from, to) = block.io(ch);
            for (to, x) in to.iter_mut().zip(from) {
                let x = x * gain;
                *to = if bends { x - x * x * x } else { x };
            }
        }
    }
}

/// Passes it on, and can be told to play a test.
struct Head;

impl Plugin for Head {
    const INFO: &'static Info = info!("Head");
    const SENDER: bool = true;
    const PARAMS: &'static [Param] = &[kit::bypass(0)];

    fn new() -> Self {
        Self
    }

    fn prepare(&mut self, _: f32, _: usize) {}

    fn process(&mut self, block: &mut Block) {
        for ch in 0..2 {
            let (from, to) = block.io(ch);
            to.copy_from_slice(from);
        }
    }
}

fn number(value: &Value) -> f64 {
    value.as_f64().unwrap_or(f64::NAN)
}

fn over_all(line: &Value, near: f64, by: f64) -> bool {
    let line = line.as_array().expect("a line");
    // The very lowest have few turns to be told by.
    line.iter().skip(20).all(|x| (number(x) - near).abs() < by)
}

#[test]
fn the_sound_goes_out_as_it_came_in_to_the_bit() {
    let left = signals::sung(RATE);
    let right: Vec<f32> = signals::white(RATE, left.len() as f32 / RATE)[..left.len()].to_vec();
    let mut runner = Runner::<KitIntrospect>::new(RATE, 256);
    let out = runner.render(&[left.clone(), right.clone()], left.len(), 256);
    for (out, came) in out.iter().zip([&left, &right]) {
        assert!(
            out.iter()
                .zip(came)
                .all(|(a, b)| a.to_bits() == b.to_bits())
        );
    }
    assert_eq!(runner.latency(), 0);
}

#[test]
fn what_it_says_of_another_is_what_that_one_does() {
    let mut other = Seat::<Louder>::new("Drums");
    other.set(DB, 6.0);
    let mut looker = Looker::new();
    let mut at = 0;
    let uid = other.uid();

    // It is there to pick, by its plugin and its track.
    plays(
        &mut looker,
        &mut at,
        |at, sound| other.run(at, sound),
        |l| {
            let all = l.told("who")["all"].as_array().cloned();
            all.is_some_and(|all| all.iter().any(|one| one["uid"] == uid.as_str()))
        },
    );
    let all = looker.told("who")["all"].as_array().cloned().unwrap();
    let one = all.iter().find(|one| one["uid"] == uid.as_str()).unwrap();
    assert_eq!(one["label"], "Louder on Drums");
    assert_eq!(looker.told("who")["stands"], "none");

    // Picked, the music tells its gain, and a copy tells the rest.
    looker.tells(json!({ "look": uid }));
    plays(
        &mut looker,
        &mut at,
        |at, sound| other.run(at, sound),
        |l| {
            l.told("live")["told"] == true
                && l.told("test")["now"].is_null()
                && l.told("test")["swept"].is_array()
                && number(&l.told("live")["loudness"][1]) > -40.0
        },
    );
    let live = looker.told("live");
    for side in 0..2 {
        let curve = &live["curves"][side];
        assert!(over_all(&curve["gain"], 6.0, 0.05), "{}", curve["gain"]);
        assert!(over_all(&curve["sure"], 1.0, 0.02), "{}", curve["sure"]);
    }
    let louder = number(&live["loudness"][1]) - number(&live["loudness"][0]);
    assert!((louder - 6.0).abs() < 0.2, "{louder}");
    let test = looker.told("test");
    assert!(over_all(&test["swept"][0]["gain"], 6.0, 0.05));
    assert_eq!(test["blocks"].as_array().unwrap().len(), 7);
    assert!(number(&test["blocks_apart_db"]) < -120.0);
    assert!(number(&test["tones"][4]["rest_db"]) < -100.0);
    let found = looker.told("found")["found"].as_array().unwrap();
    let kinds: Vec<_> = found.iter().map(|one| one["kind"].clone()).collect();
    assert_eq!(kinds, ["level"], "{found:?}");

    // A setting moved is told of, tested again, and what it did said.
    other.set(BEND, 1.0);
    plays(
        &mut looker,
        &mut at,
        |at, sound| other.run(at, sound),
        |l| l.told("moves")["moves"][0]["did"].is_object(),
    );
    let moved = &looker.told("moves")["moves"][0];
    assert_eq!(moved["title"], "Bend");
    assert_eq!(
        (&moved["from_text"], &moved["to_text"]),
        (&json!("Off"), &json!("On"))
    );
    let said = moved["did"]["said"].as_str().unwrap();
    assert!(said.contains("more distortion"), "{said}");
    // The other never knew: it plays what it plays.
    let mut sound = [vec![0.01; BLOCK], vec![0.01; BLOCK]];
    other.run(at, &mut sound);
    let x = 0.01 * 10f32.powf(0.3);
    assert!((sound[0][BLOCK - 1] - (x - x * x * x)).abs() < 1e-6);

    // Asked for, it plays only what it changes, and then all of it
    // again: here 6 dB of gain with no bend, so as loud as it came.
    other.set(BEND, 0.0);
    let steady = |other: &mut Seat<Louder>, at: usize| {
        let mut sound = [vec![0.01; BLOCK], vec![0.01; BLOCK]];
        other.run(at, &mut sound);
        sound[1][BLOCK - 1]
    };
    let whole = 0.01 * 10f32.powf(0.3);
    looker.tells(json!({ "differs": true }));
    plays(
        &mut looker,
        &mut at,
        |at, sound| other.run(at, sound),
        |_| true,
    );
    let mut heard = 0.0;
    for _ in 0..100 {
        std::thread::sleep(std::time::Duration::from_millis(10));
        heard = steady(&mut other, at);
        if (heard - (whole - 0.01)).abs() < 1e-6 {
            break;
        }
    }
    assert!((heard - (whole - 0.01)).abs() < 1e-6, "{heard}");
    looker.tells(json!({ "differs": false }));
    for _ in 0..100 {
        std::thread::sleep(std::time::Duration::from_millis(10));
        heard = steady(&mut other, at);
        if (heard - whole).abs() < 1e-6 {
            break;
        }
    }
    assert!((heard - whole).abs() < 1e-6, "{heard}");

    // One setting, five ways.
    looker.tells(json!({ "do": "fan", "row": 0 }));
    plays(
        &mut looker,
        &mut at,
        |at, sound| other.run(at, sound),
        |l| {
            l.told("test")["fan"]["lines"]
                .as_array()
                .is_some_and(|all| all.len() == 5)
        },
    );
}

#[test]
fn a_chain_with_another_makers_in_it_is_read_between_its_ends_and_tested_out_loud() {
    let (mut head, mut ours) = (Seat::<Head>::new("Bus"), Seat::<Louder>::new("Bus"));
    ours.set(DB, -3.0);
    let chain = json!({ "form": 1, "end": { "kind": "here" }, "steps": [
        { "kind": "ours", "uid": ours.uid(), "id": "0", "plugin": "Louder" },
        { "kind": "other", "name": "Somebody's delay", "settings": "Time: 1 ms\nMix: 100%" }
    ] });
    head.keep
        .put(kit::look::CHAIN, chain.to_string().as_bytes());
    let mut looker = Looker::new();
    looker.seat.set(kit_introspect::TEST_LEVEL, -20.0);
    let mut at = 0;
    // Somebody's: 48 frames late, and half as loud, and it tells nobody.
    let mut late = [vec![0.0; 48], vec![0.0; 48]];
    let mut run = move |at: usize, sound: &mut [Vec<f32>; 2]| {
        head.run(at, sound);
        ours.run(at, sound);
        for (held, sound) in late.iter_mut().zip(sound) {
            held.extend(sound.iter().map(|x| x * 0.5));
            *sound = held.drain(..BLOCK).collect();
        }
    };
    let bus = |l: &Looker| {
        let all = l.told("who")["all"].as_array().cloned().unwrap_or_default();
        let head = all.iter().find(|one| one["plugin"] == "Head");
        head.map(|one| one["uid"].clone())
    };
    plays(&mut looker, &mut at, &mut run, |l| bus(l).is_some());
    let uid = bus(&looker).unwrap();
    looker.tells(json!({ "look": uid }));

    plays(&mut looker, &mut at, &mut run, |l| {
        l.told("live")["told"] == true
            && number(&l.told("live")["late_ms"]) != 0.0
            && over_all(&l.told("live")["curves"][0]["sure"], 1.0, 0.1)
    });
    assert_eq!(looker.told("live")["late_ms"], 1.0);
    let gain = &looker.told("live")["curves"][0]["gain"];
    assert!(over_all(gain, -9.02, 0.1), "{gain}");
    assert_eq!(looker.told("who")["silent"], false, "not all of it is ours");
    let told = looker.told("chain");
    assert_eq!(
        (&told["whole"], &told["ended"]),
        (&json!(true), &json!(true))
    );
    assert_eq!(told["steps"][1]["settings"][0]["text"], "1 ms");
    assert!(
        (number(&told["steps"][0]["louder"]) + 3.0).abs() < 0.2,
        "{told}"
    );

    looker.tells(json!({ "do": "aloud" }));
    plays(&mut looker, &mut at, &mut run, |l| {
        l.told("test")["now"].is_null() && l.told("test")["burst"].is_object()
    });
    let test = looker.told("test");
    assert_eq!(test["aloud"], true);
    let gain = &test["swept"][0]["gain"];
    assert!(over_all(gain, -9.02, 0.1), "{gain}");
    assert!(
        number(&test["tones"][4]["rest_db"]) < -90.0,
        "{}",
        test["tones"]
    );
}

#[test]
fn a_chain_of_nothing_but_ours_is_tested_with_nobody_hearing_it() {
    let mut head = Seat::<Head>::new("Lead");
    let (mut one, mut other) = (Seat::<Louder>::new("Lead"), Seat::<Louder>::new("Lead"));
    one.set(DB, -6.0);
    other.set(DB, 2.0);
    let step = |uid: String| json!({ "kind": "ours", "uid": uid, "plugin": "Louder" });
    let chain = json!({ "form": 1, "steps": [step(one.uid()), step(other.uid())] });
    head.keep
        .put(kit::look::CHAIN, chain.to_string().as_bytes());
    let uid = head.uid();
    let mut looker = Looker::new();
    let mut at = 0;
    let mut run = |at: usize, sound: &mut [Vec<f32>; 2]| {
        head.run(at, sound);
        one.run(at, sound);
        other.run(at, sound);
        let loudest = sound[0].iter().fold(0.0f32, |m, x| m.max(x.abs()));
        assert!(loudest < 0.2, "a test was heard");
    };
    plays(&mut looker, &mut at, &mut run, |l| {
        let all = l.told("who")["all"].as_array().cloned();
        all.is_some_and(|all| all.iter().any(|one| one["uid"] == uid.as_str()))
    });
    looker.tells(json!({ "look": uid }));
    plays(&mut looker, &mut at, &mut run, |l| {
        l.told("test")["now"].is_null() && l.told("test")["swept"].is_array()
    });
    let test = looker.told("test");
    assert_eq!(test["aloud"], false);
    assert!(
        over_all(&test["swept"][0]["gain"], -4.0, 0.05),
        "{}",
        test["swept"][0]["gain"]
    );
}

#[test]
fn a_capture_holds_all_that_was_there_and_can_be_run_again() {
    // Its own folder to keep things in: never a person's.
    let home = std::env::temp_dir().join(format!("dap-introspect-{}", std::process::id()));
    // Safety: set before anything in this test reads it, and the other
    // tests here keep nothing.
    unsafe {
        std::env::set_var("APPDATA", &home);
        std::env::set_var("XDG_CONFIG_HOME", &home);
    }
    let mut other = Seat::<Louder>::new("Keys");
    let mut looker = Looker::new();
    let mut at = 0;
    let uid = other.uid();
    plays(
        &mut looker,
        &mut at,
        |at, sound| other.run(at, sound),
        |l| {
            let all = l.told("who")["all"].as_array().cloned();
            all.is_some_and(|all| all.iter().any(|one| one["uid"] == uid.as_str()))
        },
    );
    looker.tells(json!({ "look": uid }));
    let settled = |l: &mut Looker| {
        l.told("live")["told"] == true
            && l.told("test")["now"].is_null()
            && l.told("test")["swept"].is_array()
    };
    plays(
        &mut looker,
        &mut at,
        |at, sound| other.run(at, sound),
        settled,
    );
    other.set(DB, 12.0);
    plays(
        &mut looker,
        &mut at,
        |at, sound| other.run(at, sound),
        |l| l.told("moves")["moves"][0]["did"].is_object(),
    );
    looker.tells(json!({ "do": "capture", "note": "Louder is louder" }));
    plays(
        &mut looker,
        &mut at,
        |at, sound| other.run(at, sound),
        |l| l.said.contains_key("captured"),
    );
    let told = looker.told("captured");
    let dir = PathBuf::from(told["folder"].as_str().unwrap_or_else(|| panic!("{told}")));
    assert!(dir.starts_with(&home));
    let text = std::fs::read_to_string(dir.join("capture.json")).unwrap();
    let said: Value = serde_json::from_str(&text).unwrap();
    assert_eq!(said["schema"], kit_introspect::SCHEMA);
    assert_eq!(said["note"], "Louder is louder");
    let gain = &said["what"]["settings"][DB];
    assert_eq!(
        (&gain["key"], &gain["moved"]),
        (&json!("gain"), &json!(true))
    );
    assert_eq!(gain["text"], "12.00 dB");

    // The sound that went in, through a new one opened from the state
    // beside it, is the sound that came out, from the move on.
    let read = |file| kit_probe::wav::read(&dir.join(file)).unwrap().1;
    let (before, after) = (read("before.wav"), read("after.wav"));
    let frame = said["moves"][0]["frame"].as_u64().unwrap() as usize;
    assert!(frame > 0 && frame < before[0].len(), "{frame}");
    let state = std::fs::read(dir.join(said["what"]["state"].as_str().unwrap())).unwrap();
    let values = kit::state::decode(&Spec::of::<Louder>(), &state).expect("its state");
    let mut again = Runner::<Louder>::new(RATE, BLOCK);
    again.params.copy_from_slice(&values);
    again.settle();
    let came = again.render(&before, before[0].len(), BLOCK);
    assert_eq!(came[0][frame..], after[0][frame..]);
    assert_ne!(
        came[0][..frame],
        after[0][..frame],
        "it was quieter before that"
    );
    // The kit's own way of doing that knows the move, and finds no
    // difference at all.
    let whole = kit_test::again::run::<Louder>(&dir).expect("it can be run again");
    assert_eq!((whole.moved, whole.unplaced), (1, 0));
    assert!(
        whole.off_db.iter().all(Option::is_none),
        "{:?}",
        whole.off_db
    );
    let summary = std::fs::read_to_string(dir.join("summary.md")).unwrap();
    assert!(summary.contains("- Gain: 12.00 dB (`gain`)"), "{summary}");
    std::fs::remove_dir_all(home).unwrap();
}
