//! Makes `docs/scenes.json`, which the manual's pictures are drawn
//! from. It holds the plugins as they were last built:
//! `cargo build --release -p kit-eq -p kit-valve -p ballast -p kit-room
//! -p shiver -p wound-bells`, then `cargo run --release -p kit-chain --example
//! kit-chain-scenes`. Nothing in the pictures is made up: a voice is
//! played through a chain of them, and what the page was told is
//! written down.

#[path = "../tests/common/mod.rs"]
mod common;

use common::Open;
use kit::Event;
use kit_hold::Library;
use serde_json::{Value, json};
use std::path::{Path, PathBuf};

const USED: [&str; 6] = [
    "Kit EQ",
    "Kit Valve",
    "Ballast",
    "Kit Room",
    "Shiver",
    "Wound Bells",
];

// The plugins the pictures are of, by themselves: they are not to join
// whatever else of ours is open on this computer.
fn folder() -> PathBuf {
    kit::send::alone();
    let folder = std::env::temp_dir().join(format!("kit-chain-scenes-{}", std::process::id()));
    std::fs::create_dir_all(&folder).unwrap();
    let built = kit::built::folder();
    for name in USED {
        let crate_of = name.to_lowercase().replace(' ', "-");
        let one = built.join(kit_hold::file_of(&crate_of));
        // As both, which is how each of ours comes.
        for kind in ["clap", "vst3"] {
            let to = folder.join(format!("{name}.{kind}"));
            std::fs::copy(&one, &to).unwrap_or_else(|_| panic!("{name} is not built"));
            assert!(Library::open(&to).unwrap().alone());
        }
    }
    folder
}

// What the page was last told of each kind, for a scene to tell again.
fn told(open: &Open, kinds: &[&str]) -> Vec<Value> {
    // The river is told as it goes by, and is shown by what it has been.
    let last = |kind: &&str| {
        let of_kind = open.said.iter().filter(|said| said["kind"] == **kind);
        let all: Vec<&Value> = of_kind.collect();
        let enough = if *kind == "river" { 24 } else { 1 };
        all[all.len().saturating_sub(enough)..].to_vec()
    };
    let all = kinds.iter().flat_map(last);
    all.map(|said| json!(["tell", { "type": "side", "data": said }]))
        .collect()
}

fn pick(open: &mut Open, name: &str) -> Value {
    open.say(json!({ "pick": name, "for": name }));
    open.until("picked", |_| true)["all"][0].clone()
}

// Moves a setting of a step, by the name it goes by, `to` of the way
// from its least to its most.
fn set(open: &mut Open, step: u32, title: &str, to: f64) -> Value {
    open.say(json!({ "settings": step }));
    let rows = open.until("settings", |said| said["step"] == step);
    let rows = rows["rows"].as_array().unwrap();
    let row = rows.iter().find(|row| row["title"] == title);
    let row = row.unwrap_or_else(|| {
        let all: Vec<_> = rows.iter().map(|row| &row["title"]).collect();
        panic!("{title}: {all:?}")
    });
    let end = |key: &str| row[key].as_f64().unwrap();
    let to = end("lo") + (end("hi") - end("lo")) * to;
    open.say(json!({ "set": { "step": step, "id": row["id"], "to": to } }));
    open.until("said", |_| true);
    row.clone()
}

// A bass, a chord and a drum, so that there is something at every
// pitch.
fn band() -> Vec<Vec<f32>> {
    let rate = 48_000.0f32;
    let mut noise = kit_test::signals::noise(7);
    let saw = |t: f32, hz: f32| 2.0 * (t * hz).fract() - 1.0;
    let mut dull = [0.0f32; 2];
    let both = (0..4 * 48_000).map(|i| {
        let t = i as f32 / rate;
        let beat = t % 0.5;
        let drum = (-beat * 14.0).exp() * (300.0 * (1.0 - (-beat * 30.0).exp())).sin();
        let hat = (-(t % 0.25) * 40.0).exp() * noise() * 0.25;
        let bass = saw(t, 55.0) * 0.16;
        let chord = [220.0, 277.2, 329.6, 440.9];
        let side = |off: f32| -> f32 { chord.iter().map(|hz| saw(t, hz * off) * 0.05).sum() };
        let mut out = [side(0.998), side(1.003)];
        for (out, dull) in out.iter_mut().zip(&mut dull) {
            *dull += (*out - *dull) * 0.45;
            *out = 0.6 * (*dull + bass + hat + drum * 0.4);
        }
        out
    });
    let (l, r) = both.map(|[l, r]| (l, r)).unzip();
    vec![l, r]
}

// A chord of three struck again every half a second.
fn played(at: usize) -> Vec<Event> {
    let beat = 24_000 / common::BLOCK * common::BLOCK;
    let keys = [64, 71, 76];
    let all = |on: u8, hard: u8| keys.map(|key| [on, key, hard]).to_vec();
    let data = match at % beat {
        0 => all(0x90, 96),
        gone if gone == beat / 2 / common::BLOCK * common::BLOCK => all(0x80, 0),
        _ => Vec::new(),
    };
    data.into_iter()
        .map(|data| Event { offset: 0, data })
        .collect()
}

fn main() -> std::io::Result<()> {
    let mut open = Open::new(&folder());
    open.sound = band();
    let mut scenes = Vec::new();
    let mut scene = |name: &str, theme: &str, steps: Vec<Value>, more: Vec<Value>| {
        let steps: Vec<Value> = steps.into_iter().chain(more).collect();
        scenes.push(json!({ "name": name, "theme": theme, "values": { "input": 0.62, "level": 0.6 }, "steps": steps }));
    };
    let away = || json!(["away"]);
    let press = |key: u32| {
        vec![
            json!(["click", format!("[data-step='{key}'] .chain-name")]),
            away(),
        ]
    };

    open.say(json!({ "open": true, "list": true }));
    open.until("there", |_| true);
    open.until("chain", |_| true);
    scene("start", "dark", told(&open, &["there"]), vec![away()]);

    let all: Vec<Value> = USED.iter().map(|name| pick(&mut open, name)).collect();
    let one = |k: usize, key: u32| {
        let mut one = all[k].clone();
        one["key"] = json!(key);
        one
    };
    let mut plain = json!({ "form": 1, "last": 4, "hands": [], "steps": [
        one(0, 1), one(1, 2), one(2, 3), one(3, 4),
    ] });
    open.say(json!({ "chain": plain.clone() }));
    open.stay(3.0);
    for (key, title, to) in [
        (1, "Band 1", 1.0),
        (1, "Band 1 frequency", 0.1),
        (1, "Band 1 gain", 0.8),
        (2, "Input", 0.8),
    ] {
        set(&mut open, key, title, to);
    }
    // One Hand, on how the valve is set.
    let bias = set(&mut open, 2, "Bias", 0.5);
    plain["hands"] = json!([{
        "hand": 0, "step": 2, "id": bias["id"], "from": bias["lo"], "to": bias["hi"],
    }]);
    open.say(json!({ "chain": plain.clone() }));
    open.stay(3.0);
    open.say(json!({ "settings": 2, "open": true }));
    open.stay(1.0);
    let steps = told(&open, &["chain", "river", "settings"]);
    scene("editor", "dark", steps.clone(), vec![away()]);
    scene("light", "light", steps.clone(), press(2));
    scene(
        "settings",
        "dark",
        steps.clone(),
        [
            press(2),
            vec![json!(["click", { "sel": ".kit-starts", "text": "Its settings" }])],
            told(&open, &["settings"]),
            vec![away()],
        ]
        .concat(),
    );
    // One in hand on its way along the road.
    let held = vec![json!(["press", "[data-step='4'] .chain-name", -430])];
    scene("moving", "dark", steps.clone(), held);

    // What each is worth to this sound.
    open.say(json!({ "missed": true }));
    let missed = open.until("missed", |_| true);
    println!("{missed}");
    let missed = vec![
        json!(["click", { "sel": ".kit-starts", "text": "What would be missed" }]),
        json!(["tell", { "type": "side", "data": missed }]),
        away(),
    ];
    scene("missed", "dark", steps.clone(), missed.clone());
    scene("missed-light", "light", steps.clone(), missed);

    // What there is to put in, and what the Hands hold.
    open.say(json!({ "list": true }));
    let there = open.until("there", |_| true);
    let add = vec![json!(["click", ".chain-gap"])];
    let there = vec![json!(["tell", { "type": "side", "data": there }])];
    scene(
        "add",
        "light",
        steps.clone(),
        [add, there, vec![away()]].concat(),
    );
    let hands = vec![json!(["click", { "sel": ".kit-starts", "text": "Hands" }])];
    let of_valve = steps
        .iter()
        .filter(|step| step[1]["data"]["kind"] == "settings");
    let of_valve: Vec<Value> = of_valve.cloned().collect();
    scene(
        "hands",
        "dark",
        steps.clone(),
        [hands, of_valve, vec![away()]].concat(),
    );

    // A person's own presets, and what songs used, with what is in each.
    let mine = json!({ "type": "presets", "dir": "Presets", "list": [
        { "name": "Bass, thick", "holds": "Kit EQ, Kit Valve, Ballast", "more": "1",
          "values": { "mix": 0.8 } },
        { "name": "Drum room", "holds": "Kit Valve, Ballast, Kit Room", "more": "2",
          "values": { "mix": 0.6, "output": 0.4 } },
        { "name": "Quieter", "values": { "output": 0.3 } },
    ] });
    let presets = vec![json!(["tell", mine]), json!(["click", ".kit-preset"])];
    // Of a time to come, which is said as today whenever it is drawn.
    let at = 4e9;
    let used = |song: &str, channel: &str, holds: &str, ago: f64| {
        json!({
            "id": format!("{song}/{channel}/Kit Chain.vstpreset"),
            "song": song, "channel": channel, "name": "Kit Chain",
            "plugin": "Kit Chain", "at": at - ago, "holds": holds, "more": channel,
            "moved": holds, "values": { "mix": 0.8 },
        })
    };
    let songs = json!({ "type": "songs", "back": false, "list": [
        used("Slow Water", "Bass", "Kit EQ, Kit Valve, Ballast", 0.0),
        used("Slow Water", "Drum Bus", "Ballast, Kit Room", 0.0),
        used("Glass Hour", "Voice", "Kit EQ, Shiver, Kit Room", 9e5),
    ] });
    let in_songs = vec![
        json!(["click", { "sel": ".kit-option", "text": "Songs" }]),
        json!(["tell", songs]),
    ];
    let picks = |more: Vec<Value>| [presets.clone(), more, vec![away()]].concat();
    scene("presets", "dark", steps.clone(), picks(vec![]));
    scene("songs", "light", steps.clone(), picks(in_songs));

    // The sound parted by pitch, one lane driven and one shaken.
    let parted = json!({ "form": 1, "last": 7, "hands": [], "steps": [
        one(0, 1),
        { "kind": "split", "key": 6, "split": "pitch", "at": [900.0], "lanes": [
            { "steps": [one(1, 2), one(2, 3)] },
            { "steps": [one(4, 5)] },
        ] },
        one(3, 4),
    ] });
    open.say(json!({ "chain": parted, "open": true }));
    open.stay(6.0);
    let steps = told(&open, &["chain", "river"]);
    let split = vec![json!(["click", ".chain-split"]), away()];
    scene("split", "dark", steps.clone(), split.clone());
    scene("split-light", "light", steps, split);

    // As many lanes as there can be, most with something of their own.
    let lanes = [&[1][..], &[2], &[], &[1, 2], &[4], &[2], &[4], &[]];
    let mut keys = 11..;
    let lanes = lanes.map(|lane| {
        let steps = lane.iter().zip(&mut keys);
        json!({ "steps": steps.map(|(k, key)| one(*k, key)).collect::<Vec<_>>() })
    });
    let parted = json!({ "form": 1, "last": 30, "hands": [], "steps": [
        one(0, 1),
        { "kind": "split", "key": 6, "split": "pitch", "lanes": lanes,
          "at": [60.0, 120.0, 300.0, 700.0, 1800.0, 4500.0, 10_000.0] },
        one(3, 4),
    ] });
    open.say(json!({ "chain": parted, "open": true }));
    open.stay(3.0);
    for (key, title, to) in [(11, "Input", 0.8), (13, "Input", 0.75)] {
        set(&mut open, key, title, to);
    }
    open.say(json!({ "open": true }));
    open.stay(6.0);
    let steps = told(&open, &["chain", "river"]);
    let split = vec![json!(["click", ".chain-split"]), away()];
    scene("lanes", "dark", steps.clone(), split.clone());
    scene("lanes-light", "light", steps, split);

    // An instrument after an equaliser, played to, and what follows
    // hears the two together.
    let played_to = json!({ "form": 1, "last": 9, "hands": [], "steps": [
        one(0, 1), one(5, 9), one(2, 3), one(3, 4),
    ] });
    open.notes = Some(played);
    open.say(json!({ "chain": played_to, "open": true }));
    open.stay(6.0);
    let steps = told(&open, &["chain", "river"]);
    scene("instrument", "dark", steps.clone(), press(9));
    scene("instrument-light", "light", steps, press(9));
    open.notes = None;

    // More than there is room for on the glass: a lot of small moves.
    let order = [0, 1, 2, 0, 1, 2, 0, 4, 2, 0, 1, 2, 0, 1, 2, 0, 1, 3, 0, 2];
    let long: Vec<Value> = (11..).zip(order).map(|(key, k)| one(k, key)).collect();
    let long = json!({ "form": 1, "last": 30, "hands": [], "steps": long });
    open.say(json!({ "chain": long, "open": true }));
    open.stay(4.0);
    for (key, band, up) in [
        (11, 1, 0.75),
        (14, 2, 0.3),
        (17, 3, 0.7),
        (20, 1, 0.3),
        (23, 4, 0.72),
        (26, 2, 0.62),
        (29, 1, 0.6),
    ] {
        set(&mut open, key, &format!("Band {band}"), 1.0);
        set(&mut open, key, &format!("Band {band} gain"), up);
    }
    open.say(json!({ "open": true }));
    open.stay(6.0);
    let mut steps = told(&open, &["chain", "river"]);
    // The first is the chain. A few looks are enough of so many joints.
    steps.drain(1..steps.len() - 6);
    let along = vec![json!(["clickAt", ".chain-whole", [0.4, 0.5]])];
    let picked = "[data-step='18'] .chain-name";
    let picked = vec![json!(["click", picked]), away()];
    scene("long", "dark", steps.clone(), along.clone());
    scene("long-light", "light", steps, [along, picked].concat());

    // A step whose plugin is not on this computer.
    let gone = json!({
        "kind": "clap", "file": "Attic", "clap": "nobody.attic",
        "plugin": "Attic", "maker": "Somebody else",
    });
    let mut missing = plain.clone();
    missing["last"] = json!(8);
    missing["hands"] = json!([]);
    missing["steps"][2] = gone;
    missing["steps"][2]["key"] = json!(8);
    open.say(json!({ "chain": missing, "open": true }));
    open.stay(4.0);
    let steps = told(&open, &["chain", "river"]);
    scene("missing", "dark", steps, press(8));

    let file = Path::new(env!("CARGO_MANIFEST_DIR")).join("docs/scenes.json");
    std::fs::write(&file, format!("{}\n", serde_json::to_string(&scenes)?))?;
    println!("{}", file.display());
    Ok(())
}
