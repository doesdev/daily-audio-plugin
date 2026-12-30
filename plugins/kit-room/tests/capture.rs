//! A recorded room let go of on the editor, as the page and the project
//! see it: what goes to the side and what it says back. What is read of
//! one is `kit_dsp::likeness`'s to keep, and its own tests hold it. And
//! the line across the picture, which the side has from the room itself.

use kit::{Desk, Keep, Param, Parts, Plugin, Runner, Shared, Spec, Transport, state};
use kit_dsp::{Decay, NEAREST, Point, Reverb, Room, Shape, Stands, Style};
use kit_probe::pictures::packed;
use kit_room::side::{ACROSS, LINE, ROOMS, Rooms};
use kit_room::{CLOSE, DECAY, ECHOES, KitRoom, SHAPE, SIZE, STYLE, TIMES, point_at};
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
        self.said()["capture"].take()
    }

    fn said(&self) -> Value {
        let since = Instant::now();
        while since.elapsed() < Duration::from_secs(10) {
            if let Some(said) = self.desk.reach().said() {
                return serde_json::from_str(&said).unwrap();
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
    taken(room, secs, 0.5)
}

// The same with nothing of the click, as a plate's own pickups have it.
fn wet(room: &Room, secs: f32) -> String {
    taken(room, secs, 0.0)
}

fn taken(room: &Room, secs: f32, click: f32) -> String {
    let mut reverb = Reverb::new(RATE);
    reverb.set(room);
    let out: Vec<(f32, f32)> = (0..(secs * RATE) as usize)
        .map(|i| {
            let x = if i == 0 { 1.0 } else { 0.0 };
            let (l, r) = reverb.next(x, x);
            (l + click * x, r + click * x)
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
        lows: 0.0,
        lows_under: 600.0,
        ..Room::default()
    }
}

#[test]
fn a_recorded_room_comes_back_as_what_to_set() {
    let open = open();
    open.tell(json!({"take": {"name": "Hall", "channels": 2, "data": recorded(&hall(), 3.0)}}));
    let busy = open.next();
    assert_eq!((&busy["busy"], &busy["at"]), (&json!("Hall"), &Value::Null));
    let came = open.next();
    assert_eq!((&came["took"], &came["busy"]), (&json!(true), &Value::Null));
    assert_eq!(came["at"], 0);
    let now = &came["rooms"][0];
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

    // As narrow in its lows, in the settings' own terms.
    let [wide, lows, under] = [0, 1, 2].map(|k| now["breadth"][k].as_f64().unwrap());
    assert!(wide > 85.0 && lows < 25.0, "{now}");
    assert!((400.0..900.0).contains(&under), "{now}");

    // And what follows its own echoes, in the same terms.
    let after = &now["echoed"];
    assert_eq!(after["points"].as_array().unwrap().len(), TIMES);
    assert!(after["out"].as_f64().unwrap() < 0.08, "{now}");
    assert!((25.0..=120.0).contains(&after["size"].as_f64().unwrap()));
    // How loud they are, a thousandth of a second at a time.
    let heard = after["heard"].as_array().unwrap();
    assert!((20..=200).contains(&heard.len()), "{}", heard.len());
    let most = heard.iter().map(|x| x.as_i64().unwrap()).max();
    assert_eq!(most, Some(0));

    // An editor opened later is told of it, and not to set it again.
    open.tell(json!({}));
    let again = open.next();
    assert_eq!((&again["took"], &again["at"]), (&json!(false), &json!(0)));
    assert_eq!(&again["rooms"][0], now);
    // Let go of, it is still there for an undo to come back to.
    open.tell(json!({"drop": true}));
    let gone = open.next();
    assert_eq!((&gone["at"], &gone["rooms"][0]), (&Value::Null, now));
}

#[test]
fn a_recorded_plate_comes_back_as_one() {
    let plate = Room {
        style: Style::Plate,
        size: 0.5,
        ..Room::default()
    };
    for (room, style) in [(&plate, 1), (&hall(), 0)] {
        let open = open();
        open.tell(json!({"take": {"name": "It", "channels": 2, "data": wet(room, 3.0)}}));
        open.next();
        let came = open.next();
        assert_eq!(came["rooms"][0]["style"], style, "{}", came["rooms"][0]);
    }
}

// The echoes the audio thread would play from what is kept now.
fn built(parts: &Parts) -> Rooms {
    let built = KitRoom::build(parts).expect("always something");
    *built.downcast::<Rooms>().expect("the rooms")
}

fn uses(open: &Open, which: usize) {
    let list = &KitRoom::PARAMS[ECHOES];
    open.shared.set(ECHOES, list.normalized(which as f64));
}

#[test]
fn a_song_opened_again_has_the_echoes_it_was_saved_with() {
    let open = open();
    open.tell(json!({"take": {"name": "Hall", "channels": 2, "data": recorded(&hall(), 3.0)}}));
    open.next();
    open.next();
    uses(&open, 1);
    let echoes = built(&open.keep.parts());
    let first = echoes.of(1).expect("the first").clone();
    assert!(first.sides()[0].len() > 1000);
    let saved = state::save(&open.spec, &open.shared, &open.keep);
    // Some forty thousand bytes, and not the recording.
    assert!(saved.len() < 60_000, "{}", saved.len());

    let again = self::open();
    let loaded = state::load(&again.spec, KitRoom::adopt, &saved).unwrap();
    state::take(&again.shared, &again.keep, loaded);
    assert_eq!(built(&again.keep.parts()).of(1), Some(&first));
    again.tell(json!({}));
    let said = again.next();
    assert_eq!((&said["at"], &said["took"]), (&json!(0), &json!(false)));
    assert_eq!(said["rooms"][0]["name"], "Hall");
}

#[test]
fn another_recording_leaves_the_one_in_use_for_an_undo() {
    let open = open();
    let data = recorded(&hall(), 1.5);
    let mut last = Vec::new();
    for turn in 0..ROOMS + 2 {
        let name = format!("Room {turn}");
        open.tell(json!({"take": {"name": name, "channels": 2, "data": data}}));
        open.next();
        let said = open.next();
        let at = said["at"].as_u64().unwrap() as usize;
        assert_eq!(said["rooms"][at]["name"], name.as_str());
        // The three before it are where they were.
        for (was, at) in last.iter().rev().take(ROOMS - 1) {
            let name: &String = was;
            let at: usize = *at;
            assert_eq!(said["rooms"][at]["name"], name.as_str(), "{said}");
        }
        uses(&open, at + 1);
        last.push((name, at));
    }
    // One gone back to is not the next to go.
    let kept = last[last.len() - 3].1;
    uses(&open, kept + 1);
    for _ in 0..ROOMS {
        open.tell(json!({"take": {"name": "New", "channels": 2, "data": data}}));
        open.next();
        assert_ne!(open.next()["at"], kept);
    }
}

#[test]
fn a_preset_brings_its_echoes_and_an_undo_has_the_old_ones_back() {
    let theirs = open();
    theirs.tell(json!({"take": {"name": "Hall", "channels": 2, "data": recorded(&hall(), 1.5)}}));
    theirs.next();
    theirs.next();
    // One it does not play is no part of a preset.
    let carried = || theirs.spec.carried(&theirs.desk.reach().kept().unwrap());
    assert_eq!(carried(), None);
    theirs.tell(json!({"take": {"name": "Other", "channels": 2, "data": recorded(&hall(), 1.0)}}));
    theirs.next();
    theirs.next();
    uses(&theirs, 1);
    let carried = carried().expect("the one it plays");
    assert_eq!(theirs.spec.carried_words(&theirs.keep.parts()), "Hall");
    assert!(carried.get("echoes-1").is_some() && carried.get("echoes-2").is_none());
    // A preset's file is asked again what it carries when it is loaded.
    assert_eq!(theirs.spec.carried(&carried), Some(carried.clone()));

    let open = open();
    let small = Room {
        size: 0.4,
        ..hall()
    };
    open.tell(json!({"take": {"name": "Mine", "channels": 2, "data": recorded(&small, 1.5)}}));
    open.next();
    open.next();
    let mine = built(&open.keep.parts());
    assert!(open.desk.reach().give(&carried));
    let said = open.next();
    let given = &said["given"];
    assert_eq!(built(&open.keep.parts()), mine, "nothing is put yet");
    for (which, name) in [("after", "Hall"), ("before", "Mine"), ("after", "Hall")] {
        open.tell(json!({"lay": given[which]}));
        assert_eq!(open.next()["rooms"][0]["name"], name);
        let now = built(&open.keep.parts());
        assert_eq!(now == mine, which == "before");
    }
    // One nobody was given is no harm.
    open.tell(json!({"lay": "99"}));
    assert_eq!(open.next()["rooms"][0]["name"], "Hall");
}

#[test]
fn what_is_spoiled_in_a_song_is_no_echoes_and_no_harm() {
    let whole = {
        let open = open();
        open.tell(json!({"take": {"name": "Hall", "channels": 2, "data": recorded(&hall(), 1.5)}}));
        open.next();
        open.next();
        open.keep.get("echoes-1").unwrap()
    };
    for cut in [0, 3, 10, whole.len() / 2, whole.len() - 1] {
        let mut parts = Parts::new();
        parts.put("echoes-1", &whole[..cut]);
        assert_eq!(built(&parts).of(1), None, "{cut}");
    }
    let mut parts = Parts::new();
    parts.put("echoes-3", &whole);
    assert!(built(&parts).of(3).is_some() && built(&parts).of(1).is_none());
    assert_eq!(built(&parts).of(0), None);
    assert_eq!(built(&parts).of(99), None);
}

#[test]
fn the_setting_plays_them_and_a_shape_has_its_walls_instead() {
    let open = open();
    open.tell(json!({"take": {"name": "Hall", "channels": 2, "data": recorded(&hall(), 1.5)}}));
    open.next();
    open.next();
    let echoes = built(&open.keep.parts()).of(1).unwrap().clone();
    let list = |index: usize, which: f64| KitRoom::PARAMS[index].normalized(which);
    // A click, wet alone, a hundredth of a second of what comes back,
    // which is before the room itself has begun.
    let heard = |which: f64, shape: f64| -> Vec<f32> {
        let mut runner = Runner::<KitRoom>::new(RATE, 480);
        runner.keep(open.keep.clone());
        runner.params[ECHOES] = list(ECHOES, which);
        runner.params[SHAPE] = list(SHAPE, shape);
        runner.params[kit_room::MIX] = list(kit_room::MIX, 100.0);
        runner.settle();
        let mut out = Vec::new();
        runner.run(
            480,
            Transport::default(),
            |_, s, into| {
                into.fill(0.0);
                if s == 0 {
                    into[0] = 1.0;
                }
            },
            |ch, _, from| {
                if ch == 0 {
                    out.extend_from_slice(from);
                }
            },
            |_| {},
        );
        out
    };
    let played = heard(1.0, 0.0);
    let off = played
        .iter()
        .zip(echoes.sides()[0])
        .fold(0.0f32, |most, (a, b)| most.max((a - b).abs()));
    assert!(off < 1e-5, "{off}");
    let quiet = |out: &[f32]| out.iter().all(|x| x.abs() < 1e-9);
    assert!(quiet(&heard(0.0, 0.0)));
    // An empty place is none.
    assert!(quiet(&heard(2.0, 0.0)));
    // A plan of ours has walls of its own, and these stand aside.
    let walled = heard(1.0, 1.0);
    let plain = heard(0.0, 1.0);
    assert_eq!(walled, plain);
}

#[test]
fn what_is_no_room_is_said_in_words_and_changes_nothing() {
    let open = open();
    open.tell(json!({"take": {"name": "Hall", "channels": 2, "data": recorded(&hall(), 3.0)}}));
    open.next();
    let was = open.next()["rooms"].take();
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
            (&said["took"], &said["rooms"], &said["at"]),
            (&json!(false), &was, &json!(0)),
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
    let said = open.next();
    assert_eq!(said["rooms"][0]["name"], "Three");
    assert_eq!(said["rooms"][1], Value::Null);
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

#[test]
fn an_undo_of_a_match_has_the_places_as_they_stood() {
    let open = open();
    open.tell(json!({}));
    let empty = open.next()["stands"].take();
    open.tell(json!({"take": {"name": "Hall", "channels": 2, "data": recorded(&hall(), 1.5)}}));
    open.next();
    let full = open.next()["stands"].take();
    assert_ne!(empty, full);
    open.tell(json!({"lay": empty}));
    let back = open.next();
    assert_eq!((&back["stands"], &back["at"]), (&empty, &Value::Null));
    assert_eq!(back["rooms"], json!([null, null, null, null]));
    open.tell(json!({"lay": full}));
    let again = open.next();
    assert_eq!((&again["stands"], &again["at"]), (&full, &json!(0)));
}

// ---- the line across the picture

#[test]
fn the_line_the_page_is_given_is_the_room_s_own() {
    // Two bells close beside a dot on the line, which the page's own sums
    // draw two thirds out between them.
    let points = [
        (63.0, 2.0, 0.0),
        (350.0, 1.0, 0.3),
        (400.0, 2.0, 0.0),
        (450.0, 0.8, 0.3),
        (4000.0, 1.6, 0.0),
    ]
    .map(|(hz, secs, wide)| Point {
        wide,
        ..Point::at(hz, secs)
    });
    let shelved = points.map(|point| match point.hz == 400.0 {
        true => Point {
            stands: Stands::Shelf,
            ..point
        },
        false => point,
    });
    let open = open();
    let mut settings: Vec<f64> = KitRoom::PARAMS.iter().map(Param::default_norm).collect();
    // Asked with too few settings to be a room, it says nothing, so the
    // first thing said is the first room's.
    let ask = |n: usize, settings: &[f64]| {
        let asked = json!({ "line": n, "settings": settings });
        open.desk.reach().hear(&asked.to_string());
    };
    ask(9, &settings[1..]);
    let rooms = [
        (points, true, 1.0, 0),
        (shelved, true, 0.6, 0),
        (points, false, 1.0, 1),
    ];
    for (n, (points, close, size, style)) in rooms.into_iter().enumerate() {
        let mut set = |index: usize, plain: f64| {
            settings[index] = KitRoom::PARAMS[index].normalized(plain);
        };
        for (k, point) in points.iter().enumerate() {
            let at = point_at(k);
            set(at.hz, point.hz.into());
            set(at.secs, point.secs.into());
            set(at.wide, f64::from(point.wide).max(0.2));
            set(
                at.stands,
                if point.stands == Stands::Shelf {
                    2.0
                } else {
                    0.0
                },
            );
        }
        set(CLOSE, if close { 1.0 } else { 0.0 });
        set(SIZE, 100.0 * f64::from(size));
        set(STYLE, style as f64);
        ask(n, &settings);
        let line = open.said()["line"].take();
        assert_eq!(line["of"], n);
        let secs = line["secs"].as_array().unwrap();
        assert_eq!(secs.len(), LINE);

        let mut room = Reverb::new(RATE);
        let decay = Decay::of(&points);
        room.set(&Room {
            size,
            style: Style::ALL[style],
            decay: match close {
                true => decay.as_near_as(NEAREST),
                false => decay,
            },
            ..Room::default()
        });
        for (k, secs) in secs.iter().enumerate() {
            let along = k as f32 / (LINE - 1) as f32;
            let hz = ACROSS.0 * (ACROSS.1 / ACROSS.0).powf(along);
            let (is, want) = (secs.as_f64().unwrap(), f64::from(room.time_at(hz)));
            assert!(
                (is - want).abs() < 0.01,
                "{n}: {is} s at {hz} Hz, not {want}"
            );
        }
    }
}
