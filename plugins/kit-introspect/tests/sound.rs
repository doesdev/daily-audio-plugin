//! What Kit Introspect promises: that it changes nothing itself, and
//! that what it says of another is so. The others here are small
//! plugins whose effect is known beforehand, run as a host runs them,
//! each an instance with links and memory of its own.

mod common;

use common::{BLOCK, Looker, RATE, Seat, plays};
use kit::look::{Guest, GuestIs, GuestSetting, Trial, Tried};
use kit::{Block, Info, Param, Plugin, Role, Runner, Spec, Wants};
use kit_introspect::{CHANGES, KitIntrospect, VIEW};
use kit_test::signals;
use serde_json::{Value, json};
use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::AtomicBool;
use std::time::Duration;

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

// Kit Introspect, looking at one that is on `track` and is run by
// `run`, once all of the tests are in.
fn looks_at(
    looker: &mut Looker,
    at: &mut usize,
    uid: &str,
    run: &mut impl FnMut(usize, &mut [Vec<f32>; 2]),
) {
    plays(looker, at, &mut *run, |l| {
        let all = l.told("who")["all"].as_array().cloned();
        all.is_some_and(|all| all.iter().any(|one| one["uid"] == uid))
    });
    looker.tells(json!({ "look": uid }));
    plays(looker, at, &mut *run, |l| {
        l.told("live")["told"] == true
            && l.told("test")["now"].is_null()
            && l.told("test")["swept"].is_array()
    });
}

#[test]
fn a_bend_is_shown_as_a_shape_as_powers_by_level_and_note_by_note() {
    let mut other = Seat::<Louder>::new("Drums");
    other.set(BEND, 1.0);
    let uid = other.uid();
    let mut looker = Looker::new();
    looker.seat.set(kit_introspect::TEST_LEVEL, -6.0);
    let mut at = 0;
    let mut run = |at: usize, sound: &mut [Vec<f32>; 2]| other.run(at, sound);
    looks_at(&mut looker, &mut at, &uid, &mut run);

    // It takes x and gives x - x^3, at every height of the wave.
    let test = looker.told("test");
    let shape = test["shapes"]
        .as_array()
        .and_then(|all| all.iter().find(|one| number(&one["hz"]) > 900.0))
        .expect("a note at 1 kHz");
    let amp = number(&shape["amp"]);
    let out = shape["out"].as_array().unwrap();
    for (i, share) in out.iter().enumerate() {
        let x = amp * (i as f64 / out.len() as f64 * std::f64::consts::TAU).sin();
        let want = x - x.powi(3);
        assert!((number(share) * amp - want).abs() < 2e-4, "{i}: {share}");
    }
    // Which is one power, the third, as strong at every pitch.
    let first = 1.0 - 0.75 * amp * amp;
    let want = 20.0 * (amp * amp / first).log10();
    let powers = &test["powers"];
    let middle = |line: &Value| number(&line.as_array().unwrap()[130]);
    assert!(
        (middle(&powers[1]) - want).abs() < 0.6,
        "{} {want}",
        powers[1]
    );
    assert!(middle(&powers[0]) < -60.0, "{}", powers[0]);

    // What takes longest has not been run: nobody is looking at it.
    assert_eq!(looker.told("deep")["map"], json!([]));
    looker.tells(json!({ "deep": "map" }));
    plays(&mut looker, &mut at, &mut run, |l| {
        l.told("deep")["map"]
            .as_array()
            .is_some_and(|all| all.len() == 11)
    });
    for level in looker.told("deep")["map"].as_array().unwrap() {
        let amp = 10f64.powf(number(&level["level_db"]) / 20.0);
        let third = 20.0 * (0.25 * amp * amp / (1.0 - 0.75 * amp * amp)).log10();
        let read = number(&level["harmonics"][1].as_array().unwrap()[30]);
        // The softest are under what a sound in singles can tell.
        if third > -90.0 {
            assert!((read - third).abs() < 1.5, "at {amp}: {read} {third}");
        }
    }

    looker.tells(json!({ "deep": "scan" }));
    plays(&mut looker, &mut at, &mut run, |l| {
        l.told("deep")["scan"]
            .as_array()
            .is_some_and(|all| all.len() > 60)
    });
    let scan = looker.told("deep")["scan"].as_array().unwrap();
    // The third of nine thousand is past the top of this rate.
    let folds = |note: &&Value| !note["folded"].as_array().unwrap().is_empty();
    assert!(scan.iter().filter(folds).count() > 5);
    assert!(
        scan.iter()
            .filter(folds)
            .all(|note| number(&note["hz"]) > 8000.0)
    );
}

#[test]
fn how_much_a_low_note_moves_a_high_one_is_told_with_every_pitch_it_moves_it_to() {
    let mut other = Seat::<Louder>::new("Drums");
    other.set(BEND, 1.0);
    let uid = other.uid();
    let mut looker = Looker::new();
    looker.seat.set(kit_introspect::TEST_LEVEL, -6.0);
    let mut at = 0;
    let mut run = |at: usize, sound: &mut [Vec<f32>; 2]| other.run(at, sound);
    looks_at(&mut looker, &mut at, &uid, &mut run);
    let pair = &looker.told("test")["pair"];
    let sides = pair["sides"].as_array().expect("either side of it");
    assert_eq!(sides.len(), 20);
    // Cubed, two of the low one go with the high one and no other
    // number of them: 0.75 a^2, against 1 less 1.5 a^2 and 0.75 b^2.
    let (low, high) = (0.8 * 0.501_187, 0.2 * 0.501_187);
    let want = 0.75 * low * low / (1.0 - 1.5 * low * low - 0.75 * high * high);
    let want = 20.0 * f64::log10(want);
    for (i, db) in sides.iter().enumerate() {
        match i == 8 || i == 11 {
            true => assert!((number(db) - want).abs() < 0.2, "{i}: {db} {want}"),
            false => assert!(number(db) < -80.0, "{i}: {db}"),
        }
    }
    let both = want + 20.0 * 2f64.sqrt().log10();
    assert!((number(&pair["high_hz"]) - 7000.0).abs() < 5.0);
    assert!((number(&looker.told("test")["pair_db"]) - both).abs() < 0.2);
}

// A file as the page hands it over, in as many pieces.
fn hands_over(looker: &Looker, name: &str, sound: &[Vec<f32>; 2], pieces: usize) {
    let frames = sound[0].len();
    looker.tells(json!({
        "mine": { "name": name, "rate": RATE, "frames": frames, "from": 1.0, "of": 30.0 },
        "reads_mine": true
    }));
    for from in (0..frames).step_by(frames.div_ceil(pieces)) {
        let to = (from + frames.div_ceil(pieces)).min(frames);
        let bytes: Vec<u8> = (from..to)
            .flat_map(|i| [sound[0][i].to_le_bytes(), sound[1][i].to_le_bytes()].concat())
            .collect();
        looker.tells(json!({ "mine_part": kit_probe::pictures::packed(&bytes) }));
    }
}

// Loud in the first half, quiet in the second, and like nothing that
// is played.
fn own_sound() -> [Vec<f32>; 2] {
    let noise = signals::white(RATE, 3.0);
    let side = |from: usize| {
        let long = RATE as usize;
        let level = |i: usize| if i < long / 2 { 0.5 } else { 0.05 };
        (0..long).map(|i| noise[from + i] * level(i)).collect()
    };
    [side(0), side(RATE as usize)]
}

#[test]
fn a_sound_of_ones_own_is_tried_on_a_copy_read_as_the_music_is_and_never_heard() {
    let mut other = Seat::<Louder>::new("Drums");
    other.set(DB, 6.0);
    let uid = other.uid();
    let mut looker = Looker::new();
    let mut at = 0;
    // The music is noise at a fifth, twice as loud once it has been
    // through: with the file heard it would be more.
    let mut loudest = 0.0f32;
    {
        let mut run = |at: usize, sound: &mut [Vec<f32>; 2]| {
            other.run(at, sound);
            loudest = sound[0].iter().fold(loudest, |m, x| m.max(x.abs()));
        };
        looks_at(&mut looker, &mut at, &uid, &mut run);
        assert_eq!(looker.told("live")["mine"], false);
        hands_over(&looker, "loop.wav", &own_sound(), 7);
        plays(&mut looker, &mut at, &mut run, |l| {
            l.told("live")["mine"] == true && l.told("mine")["read"] == true
        });
    }
    assert!(loudest < 0.41, "{loudest}");
    let said = &looker.told("mine")["mine"];
    assert_eq!(said["name"], "loop.wav");
    assert_eq!((&said["from"], &said["long"]), (&json!(1.0), &json!(1.0)));

    // Its curve, its levels from end to end, its wave and how loud it
    // is are of the file, though the music goes on.
    let live = looker.told("live");
    assert_eq!(live["told"], true);
    assert!(over_all(&live["curves"][0]["gain"], 6.0, 0.05));
    let louder = number(&live["loudness"][1]) - number(&live["loudness"][0]);
    assert!((louder - 6.0).abs() < 0.1, "{louder}");
    looker.seat.set(kit_introspect::VIEW, 1.0);
    let mut run = |at: usize, sound: &mut [Vec<f32>; 2]| other.run(at, sound);
    plays(&mut looker, &mut at, &mut run, |l| {
        l.told("live")["levels"].is_array()
    });
    let levels = looker.told("live")["levels"].as_array().unwrap().clone();
    assert_eq!(levels.len(), 100);
    let fell = number(&levels[20][0]) - number(&levels[80][0]);
    assert!((fell - 20.0).abs() < 1.5, "{fell}");

    // A setting that moves has it tried again, and let go it is the
    // music that is read.
    other.set(DB, -3.0);
    let mut run = |at: usize, sound: &mut [Vec<f32>; 2]| other.run(at, sound);
    plays(&mut looker, &mut at, &mut run, |l| {
        let live = l.told("live");
        let louder = number(&live["loudness"][1]) - number(&live["loudness"][0]);
        live["mine"] == true && (louder + 3.0).abs() < 0.1
    });
    looker.seat.set(kit_introspect::VIEW, 0.0);
    looker.tells(json!({ "reads_mine": false }));
    plays(&mut looker, &mut at, &mut run, |l| {
        l.told("live")["mine"] == false && l.told("live")["curves"].is_array()
    });
    looker.tells(json!({ "mine": null }));
    plays(&mut looker, &mut at, &mut run, |l| {
        l.told("mine")["mine"].is_null()
    });
}

#[test]
fn a_sound_of_ones_own_is_never_played_for_all_to_hear() {
    // A chain that can only be tested out loud, and one that was.
    let mut head = Seat::<Head>::new("Bus");
    let chain = json!({ "form": 1, "end": { "kind": "here" }, "steps": [
        { "kind": "other", "name": "Somebody's delay" }
    ] });
    head.keep
        .put(kit::look::CHAIN, chain.to_string().as_bytes());
    let uid = head.uid();
    let mut looker = Looker::new();
    looker.seat.set(kit_introspect::TEST_LEVEL, -30.0);
    let mut at = 0;
    let own = own_sound();
    let mut loudest = 0.0f32;
    let mut run = |at: usize, sound: &mut [Vec<f32>; 2]| {
        head.run(at, sound);
        loudest = sound[0].iter().fold(loudest, |m, x| m.max(x.abs()));
    };
    plays(&mut looker, &mut at, &mut run, |l| {
        let all = l.told("who")["all"].as_array().cloned();
        all.is_some_and(|all| all.iter().any(|one| one["uid"] == uid.as_str()))
    });
    looker.tells(json!({ "look": uid }));
    plays(&mut looker, &mut at, &mut run, |l| {
        l.told("live")["told"] == true
    });
    hands_over(&looker, "loop.wav", &own, 1);
    looker.tells(json!({ "do": "aloud" }));
    plays(&mut looker, &mut at, &mut run, |l| {
        l.told("test")["now"].is_null() && l.told("test")["burst"].is_object()
    });
    // Given again once Kit Send is there to play one.
    hands_over(&looker, "loop.wav", &own, 1);
    let until = std::time::Instant::now() + Duration::from_secs(2);
    plays(&mut looker, &mut at, &mut run, |_| {
        std::time::Instant::now() > until
    });
    assert_eq!(looker.told("mine")["read"], false);
    // The music is at a fifth and the tests under it. The file is not.
    assert!(loudest < 0.21, "{loudest}");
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
    let uid = head.uid();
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
    // By its own number: other tests have one on a bus too.
    plays(&mut looker, &mut at, &mut run, |l| {
        let all = l.told("who")["all"].as_array().cloned();
        all.is_some_and(|all| all.iter().any(|one| one["uid"] == uid.as_str()))
    });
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

/// One that holds another maker's plugin, which halves the sound where
/// its one setting is half way, and says so of it as Kit Chain does.
struct Holds {
    seat: Seat<Louder>,
    guest: Arc<Guest>,
    is: GuestIs,
    at: f64,
}

impl Holds {
    fn new(track: &str) -> Self {
        let guest = Guest::new(Arc::new(|trial: &Trial, _: &AtomicBool| {
            let much = trial.values[0] as f32;
            Some(Tried {
                sound: trial
                    .sound
                    .clone()
                    .map(|ch| ch.iter().map(|x| x * much).collect()),
                late: 0,
                took: Duration::from_micros(40),
            })
        }));
        let seat = Seat::<Louder>::new(track);
        let chain = json!({ "form": 1, "end": { "kind": "itself" }, "steps": [{
            "kind": "other", "name": "Old Faithful", "maker": "Somebody",
            "uid": guest.uid().to_string(), "key": 3,
        }] });
        seat.keep
            .put(kit::look::CHAIN, chain.to_string().as_bytes());
        seat.shared
            .scope()
            .looks
            .host_to(std::slice::from_ref(&guest));
        let is = GuestIs {
            name: "Old Faithful".into(),
            maker: "Somebody".into(),
            version: "3.1".into(),
            known_by: "com.somebody.faithful".into(),
            kept_as: 3,
            wide: [2, 2],
            settings: vec![GuestSetting {
                key: "40".into(),
                title: "Much".into(),
                hi: 1.0,
                words: vec![(0.5, "half of it".into()), (0.25, "a quarter".into())],
                ..GuestSetting::default()
            }],
            ..GuestIs::default()
        };
        Self {
            seat,
            guest,
            is,
            at: 0.5,
        }
    }

    fn run(&mut self, at: usize, sound: &mut [Vec<f32>; 2]) {
        self.seat.run(at, sound);
        let settings = [self.at];
        self.guest
            .tend(&self.is, &settings, RATE, || b"its own".to_vec());
        let came = sound.clone();
        let much = self.at as f32;
        sound.iter_mut().flatten().for_each(|x| *x *= much);
        let took = Duration::from_micros(107);
        self.guest.write(
            RATE,
            Some(at as i64),
            0,
            took,
            [&came[0], &came[1]],
            [&sound[0], &sound[1]],
        );
    }

    // Has `looker` look at what it holds, by way of the chain.
    fn picked(&mut self, looker: &mut Looker, at: &mut usize) {
        let holder = self.seat.uid();
        plays(
            looker,
            at,
            |at, sound| self.run(at, sound),
            |l| {
                let all = l.told("who")["all"].as_array().cloned();
                all.is_some_and(|all| all.iter().any(|one| one["uid"] == holder.as_str()))
            },
        );
        looker.tells(json!({ "look": holder }));
        let there = |l: &mut Looker| l.told("chain")["steps"][0]["here"] == true;
        plays(looker, at, |at, sound| self.run(at, sound), there);
        let step = looker.told("chain")["steps"][0]["uid"].clone();
        assert_eq!(step, self.guest.uid().to_string());
        looker.tells(json!({ "look": step, "of": holder }));
    }
}

#[test]
fn one_of_another_makers_that_is_held_is_looked_at_as_one_of_ours_is() {
    let mut chain = Holds::new("Bass");
    let mut looker = Looker::new();
    let mut at = 0;
    chain.picked(&mut looker, &mut at);
    let read = |l: &mut Looker| {
        l.told("who")["stands"] == "on"
            && l.told("live")["told"] == true
            && l.told("test")["now"].is_null()
            && l.told("test")["blocks"]
                .as_array()
                .is_some_and(|all| all.len() == 7)
            && number(&l.told("chain")["steps"][0]["cost"]) > 0.0
    };
    plays(&mut looker, &mut at, |at, sound| chain.run(at, sound), read);
    let who = looker.told("who");
    assert_eq!(who["picked"]["label"], "Old Faithful on Bass");
    assert_eq!(who["picked"]["maker"], "Somebody");
    assert_eq!(
        (&who["silent"], &who["whole"]),
        (&json!(true), &json!(false))
    );
    let set = &who["picked"]["settings"][0];
    assert_eq!(
        (&set["title"], &set["text"]),
        (&json!("Much"), &json!("half of it"))
    );
    let gain = &looker.told("live")["curves"][0]["gain"];
    assert!(over_all(gain, -6.02, 0.1), "{gain}");
    // What it costs, as it plays and in a test: 107 of the 10667
    // microseconds there are.
    let step = &looker.told("chain")["steps"][0];
    assert!((number(&step["cost"]) - 0.01).abs() < 0.001, "{step}");
    assert!((number(&step["louder"]) + 6.0).abs() < 0.2, "{step}");
    let test = looker.told("test");
    assert_eq!(test["aloud"], false);
    let gain = &test["swept"][0]["gain"];
    assert!(over_all(gain, -6.02, 0.05), "{gain}");

    chain.at = 0.25;
    let moved = |l: &mut Looker| l.told("moves")["moves"][0]["did"].is_object();
    plays(
        &mut looker,
        &mut at,
        |at, sound| chain.run(at, sound),
        moved,
    );
    let one = &looker.told("moves")["moves"][0];
    assert_eq!(
        (&one["who"], &one["from_text"], &one["to_text"]),
        (
            &json!("Old Faithful"),
            &json!("half of it"),
            &json!("a quarter")
        )
    );
    assert!(
        (number(&one["did"]["louder_db"]) + 6.0).abs() < 0.1,
        "{one}"
    );

    // Another has the project open: the number it is looked at by is
    // not what it was.
    let kept = looker.seat.keep.get("looking").expect("what was picked");
    let kept = String::from_utf8(kept).unwrap();
    assert!(kept.contains("Old Faithful"), "{kept}");
    drop((looker, chain));
    let mut again = Holds::new("Bass");
    let mut picked: Value = serde_json::from_str(&kept).unwrap();
    picked["of"]["uid"] = json!(again.seat.uid());
    let mut looker = Looker::opened(&picked.to_string());
    plays(
        &mut looker,
        &mut at,
        |at, sound| again.run(at, sound),
        |l| l.told("who")["stands"] == "on",
    );
}

#[test]
fn only_what_is_changed_is_heard_as_loud_of_one_that_is_held_and_of_all_that_hold_it() {
    let mut chain = Holds::new("Drums");
    let mut looker = Looker::new();
    let mut at = 0;
    chain.picked(&mut looker, &mut at);
    let on = |l: &mut Looker| l.told("who")["stands"] == "on";
    plays(&mut looker, &mut at, |at, sound| chain.run(at, sound), on);
    for (as_loud, wants) in [(true, Wants::AsLoud), (false, Wants::AsItIs)] {
        looker.tells(json!({ "differs": true, "as_loud": as_loud }));
        let guest = chain.guest.clone();
        plays(
            &mut looker,
            &mut at,
            |at, sound| chain.run(at, sound),
            |_| guest.differs() == Some(wants),
        );
    }
    // All of a chain that holds its own is one place to do it.
    looker.tells(json!({ "look": chain.seat.uid(), "differs": true, "as_loud": true }));
    let quiet = std::cell::Cell::new(false);
    plays(
        &mut looker,
        &mut at,
        |at, sound| {
            chain.seat.run(at, sound);
            quiet.set(sound[0].iter().all(|x| x.abs() < 1e-4));
        },
        |l| {
            l.tells(json!({ "differs": true, "as_loud": true }));
            l.told("chain")["whole"] == true && quiet.get()
        },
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
    // What its host asked is told while that is on the glass.
    let calls = other.shared.calls();
    calls.is_held_by("A host 12");
    drop(calls.asked(kit::Call::Setup, &[48_000.0, 512.0, 2.0]));
    looker.seat.set(VIEW, CHANGES as f64);
    let export = "Set it up to write a file at 48 kHz, up to 512 samples at once";
    plays(
        &mut looker,
        &mut at,
        |at, sound| other.run(at, sound),
        |l| l.told("asked")["calls"][0]["said"] == export,
    );
    assert_eq!(looker.told("asked")["host"], "A host 12");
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
    assert!(summary.contains(&format!("- {export}")), "{summary}");
    assert_eq!(said["host"]["host"], "A host 12");
    // And the record is there as a script, to be run again, named as
    // the state beside it is, in small letters: Windows finds a file by
    // either, and Linux only by the name it has.
    let kept = std::fs::read_to_string(dir.join("1-louder.calls.txt")).unwrap();
    assert_eq!(said["host"]["record"], kept);
    let record = kit::Record::read(&kept).expect("a record");
    assert_eq!(record.calls.last().unwrap().call, kit::Call::Setup);

    // One of another maker's that is held is in it as what it is, with
    // what it would save, so nobody takes it for one of ours.
    let mut chain = Holds::new("Bass");
    drop((looker, other));
    let mut looker = Looker::new();
    chain.picked(&mut looker, &mut at);
    let mut run = |at: usize, sound: &mut [Vec<f32>; 2]| chain.run(at, sound);
    plays(&mut looker, &mut at, &mut run, |l| settled(l));
    looker.tells(json!({ "do": "capture", "note": "" }));
    plays(&mut looker, &mut at, &mut run, |l| {
        l.said.contains_key("captured")
    });
    let dir = PathBuf::from(looker.told("captured")["folder"].as_str().unwrap());
    let text = std::fs::read_to_string(dir.join("capture.json")).unwrap();
    let said: Value = serde_json::from_str(&text).unwrap();
    let step = &said["chain"]["steps"][0];
    for one in [&said["what"], step] {
        assert_eq!(one["maker"], "Somebody", "{one}");
        assert_eq!(one["settings"][0]["text"], "half of it");
        let state = std::fs::read(dir.join(one["state"].as_str().unwrap())).unwrap();
        assert_eq!(state, b"its own");
    }
    assert_eq!(
        (&step["kind"], &step["name"]),
        (&json!("other"), &json!("Old Faithful"))
    );
    std::fs::remove_dir_all(home).unwrap();
}
