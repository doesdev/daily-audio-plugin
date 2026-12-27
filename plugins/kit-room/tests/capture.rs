//! A recorded room let go of on the editor, as the page and the project
//! see it: what goes to the side and what it says back. What is read of
//! one is `kit_dsp::likeness`'s to keep, and its own tests hold it.

use kit::{Desk, Keep, Param, Plugin, Shared, Spec, state};
use kit_dsp::{Decay, Reverb, Room, Shape};
use kit_probe::pictures::packed;
use kit_room::{DECAY, KitRoom, TIMES};
use serde_json::{Value, json};
use std::sync::Arc;
use std::time::{Duration, Instant};

const RATE: f32 = 48_000.0;

struct Open {
    spec: Spec,
    shared: Arc<Shared>,
    keep: Arc<Keep>,
    desk: Desk,
}

fn open() -> Open {
    let spec = Spec::of::<KitRoom>();
    let shared = Arc::new(Shared::new(&spec));
    let keep = Arc::new(Keep::of::<KitRoom>());
    let desk = Desk::of::<KitRoom>(&shared, &keep).expect("it has a side");
    Open {
        spec,
        shared,
        keep,
        desk,
    }
}

impl Open {
    // What it says next, within ten seconds.
    fn next(&self) -> Value {
        let since = Instant::now();
        while since.elapsed() < Duration::from_secs(10) {
            if let Some(said) = self.desk.reach().said() {
                return serde_json::from_str::<Value>(&said).unwrap()["capture"].take();
            }
            std::thread::sleep(Duration::from_millis(5));
        }
        panic!("it said nothing");
    }

    fn tell(&self, what: Value) {
        self.desk
            .reach()
            .hear(&json!({ "capture": what }).to_string());
    }
}

// A click in `room`, as it is recorded: the click itself, and what the
// room makes of it, left and right in turn at 16 bits.
fn recorded(room: &Room, secs: f32) -> String {
    let mut reverb = Reverb::new(RATE);
    reverb.set(room);
    let out: Vec<(f32, f32)> = (0..(secs * RATE) as usize)
        .map(|i| {
            let x = if i == 0 { 1.0 } else { 0.0 };
            let (l, r) = reverb.next(x, x);
            (l + 0.5 * x, r + 0.5 * x)
        })
        .collect();
    let tall = out
        .iter()
        .fold(0.0, |most: f32, (l, r)| most.max(l.abs()).max(r.abs()));
    let bytes: Vec<u8> = out
        .iter()
        .flat_map(|(l, r)| [*l, *r])
        .flat_map(|x| ((x / tall * 32_767.0) as i16).to_le_bytes())
        .collect();
    packed(&bytes)
}

fn hall() -> Room {
    Room {
        size: 0.8,
        decay: Decay::from([2.4, 2.2, 1.8, 1.3, 0.8]),
        ..Room::default()
    }
}

#[test]
fn a_recorded_room_comes_back_as_what_to_set() {
    let open = open();
    open.tell(json!({"take": {"name": "Hall", "channels": 2, "data": recorded(&hall(), 3.0)}}));
    let busy = open.next();
    assert_eq!(
        (&busy["busy"], &busy["now"]),
        (&json!("Hall"), &Value::Null)
    );
    let came = open.next();
    assert_eq!((&came["took"], &came["busy"]), (&json!(true), &Value::Null));
    let now = &came["now"];
    assert_eq!(now["name"], "Hall");
    assert!((now["size"].as_f64().unwrap() - 80.0).abs() < 16.0, "{now}");
    let points = now["points"].as_array().unwrap();
    assert_eq!(points.len(), TIMES);
    // Every one of them is a setting it has.
    for (k, point) in points.iter().enumerate() {
        let secs = point[1].as_f64().unwrap();
        let time: &Param = &KitRoom::PARAMS[DECAY + k];
        assert!((time.plain(time.normalized(secs)) - secs).abs() < 1e-6);
        assert!((0.5..3.2).contains(&secs), "{now}");
    }
    assert!(now["out"].as_f64().unwrap() < 0.08, "{now}");
    assert!(now["rung"].as_array().unwrap().len() > 20);
    assert!(now["loud"].as_array().unwrap().len() > 20);

    // An editor opened later is told of it, and not to set it again.
    open.tell(json!({}));
    let again = open.next();
    assert_eq!((&again["took"], &again["now"]), (&json!(false), now));
    open.tell(json!({"drop": true}));
    assert_eq!(open.next()["now"], Value::Null);
}

#[test]
fn what_is_no_room_is_said_in_words_and_changes_nothing() {
    let open = open();
    open.tell(json!({"take": {"name": "Hall", "channels": 2, "data": recorded(&hall(), 3.0)}}));
    open.next();
    let was = open.next()["now"].take();
    let hum: Vec<u8> = (0..2 * RATE as usize)
        .flat_map(|i| (((i as f32 * 0.05).sin() * 9_000.0) as i16).to_le_bytes())
        .collect();
    for (what, data) in [
        ("a hum", json!(packed(&hum))),
        ("silence", json!(packed(&[0; 96_000]))),
        ("nothing", json!("")),
        ("not even that", json!("?!")),
    ] {
        open.tell(json!({"take": {"name": what, "channels": 1, "data": data}}));
        assert_eq!(open.next()["busy"], what);
        let said = open.next();
        assert!(said["trouble"].is_string(), "{what}: {said}");
        assert_eq!(
            (&said["took"], &said["now"]),
            (&json!(false), &was),
            "{what}"
        );
    }
}

#[test]
fn one_let_go_of_while_another_is_read_is_the_one_that_counts() {
    let open = open();
    let data = recorded(&hall(), 3.0);
    for name in ["One", "Two", "Three"] {
        open.tell(json!({"take": {"name": name, "channels": 2, "data": data}}));
        assert_eq!(open.next()["busy"], name);
    }
    assert_eq!(open.next()["now"]["name"], "Three");
    std::thread::sleep(Duration::from_millis(200));
    assert_eq!(open.desk.reach().said(), None);
}

#[test]
fn it_closes_at_once_while_one_is_being_read() {
    let open = open();
    open.tell(json!({"take": {"name": "Hall", "channels": 2, "data": recorded(&hall(), 8.0)}}));
    open.next();
    std::thread::sleep(Duration::from_millis(100));
    let since = Instant::now();
    drop(open);
    assert!(
        since.elapsed() < Duration::from_millis(700),
        "{:?}",
        since.elapsed()
    );
}

#[test]
fn a_song_saved_when_times_were_tenths_rings_as_it_did() {
    // Between two tenths, as a drag leaves it: it was heard at 0.3.
    let time: &Param = &KitRoom::PARAMS[DECAY + 1];
    let between = time.normalized(0.34);
    let spec = Spec::of::<KitRoom>();
    let shared = Shared::new(&spec);
    shared.set(DECAY + 1, between);
    // Saved with no side, there is no mark in it, as there was not then.
    let old = state::save(&spec, &shared, &Keep::of::<KitRoom>());
    let loaded = state::load(&spec, KitRoom::adopt, &old).unwrap();
    assert!((time.plain(loaded.values[DECAY + 1]) - 0.3).abs() < 1e-9);
    assert!((time.plain(loaded.values[DECAY]) - 2.6).abs() < 1e-9);

    // And one saved now has what was set.
    let open = open();
    open.shared.set(DECAY + 1, between);
    let new = state::save(&open.spec, &open.shared, &open.keep);
    let loaded = state::load(&open.spec, KitRoom::adopt, &new).unwrap();
    assert_eq!(loaded.values[DECAY + 1], between);
    assert!((time.plain(between) - 0.34).abs() < 1e-9);
}

#[test]
fn every_shape_said_is_the_one_the_list_has() {
    // The page is told a place in the list, which starts with None.
    let kit::Kind::List(names) = KitRoom::PARAMS[kit_room::SHAPE].kind else {
        panic!("a list");
    };
    assert_eq!(names.len(), Shape::ALL.len() + 1);
    assert_eq!(names[0], "None");
}

// A room that is none of ours: four thousand pitches, each ringing for a
// time of its own that wanders about over pitch as a real room's does,
// with less of the top, after a click and what its nearest walls send.
fn stone_room() -> String {
    let mut chance = 0x2545_F491u32;
    let mut next = || {
        chance ^= chance << 13;
        chance ^= chance >> 17;
        chance ^= chance << 5;
        chance as f32 / u32::MAX as f32
    };
    let frames = (2.5 * RATE) as usize;
    let mut out = vec![[0.0f32; 2]; frames];
    for _ in 0..4_000 {
        let octaves = 9.6 * next();
        let hz = 25.0 * 2f32.powf(octaves);
        let secs = (1.5 - 0.11 * octaves) * (1.0 + 0.16 * (1.9 * octaves).sin());
        // Spread evenly by octave, so the higher the taller to be even.
        let tall = 0.02 * (hz / 1000.0).sqrt() * 10f32.powf(-0.5 * (octaves - 6.0).max(0.0) / 3.0);
        let falls = 0.001f32.powf(1.0 / (secs * RATE));
        for side in 0..2 {
            let turn = std::f32::consts::TAU * hz / RATE;
            let (mut re, mut im) = (tall * (next() - 0.5), tall * (next() - 0.5));
            let (sin, cos) = turn.sin_cos();
            for frame in out.iter_mut().skip(700) {
                (re, im) = ((re * cos - im * sin) * falls, (re * sin + im * cos) * falls);
                frame[side] += re;
            }
        }
    }
    for (at, [l, r]) in [
        (0, [1.0, 1.0]),
        (310, [0.4, 0.2]),
        (420, [0.2, 0.35]),
        (560, [0.25, 0.2]),
    ] {
        out[at][0] += l;
        out[at][1] += r;
    }
    let tall = out
        .iter()
        .flatten()
        .fold(0.0, |most: f32, x| most.max(x.abs()));
    let bytes: Vec<u8> = out
        .iter()
        .flatten()
        .flat_map(|x| ((x / tall * 32_767.0) as i16).to_le_bytes())
        .collect();
    packed(&bytes)
}

#[test]
#[ignore = "says what the manual's picture of one is told: docs/scenes.json"]
fn what_the_manual_shows() {
    let open = open();
    open.tell(json!({"take": {"name": "Stone room", "channels": 2, "data": stone_room()}}));
    open.next();
    println!("TOLD {}", open.next());
}
