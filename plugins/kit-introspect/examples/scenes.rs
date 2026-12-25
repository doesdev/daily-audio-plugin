//! Makes `docs/scenes.json`, which the manual's pictures are drawn
//! from: `cargo run --release -p kit-introspect --example
//! kit-introspect-scenes`. Nothing in the pictures is made up. A small
//! plugin that tilts, holds down and bends a voice is run as a host
//! runs it, Kit Introspect looks at it, and what it told its page is
//! written down.

#[path = "../tests/common/mod.rs"]
mod common;

use common::{BLOCK, Looker, RATE, Seat, plays};
use kit::{Block, Info, Param, Plugin, Role};
use kit_introspect::{FOLLOW, FROM, TEST_LEVEL, VIEW};
use serde_json::{Value, json};
use std::path::Path;

/// Tilts the tone, holds down what is loud, and bends the rest.
#[derive(Default)]
struct Warm {
    low: [f32; 2],
    down: f32,
}

const TILT: usize = 0;
const HOLD: usize = 1;
const DRIVE: usize = 2;

impl Plugin for Warm {
    const INFO: &'static Info = info!("Warm Press");
    const PARAMS: &'static [Param] = &[
        kit::range(0, "tilt", "Tilt", "", (-12.0, 12.0, 3.0), "dB").decimals(1),
        kit::range(1, "hold", "Hold", "", (0.0, 100.0, 60.0), "%").decimals(0),
        kit::range(2, "drive", "Drive", "", (0.0, 24.0, 9.0), "dB").decimals(1),
    ];

    fn new() -> Self {
        Self::default()
    }

    fn prepare(&mut self, _: f32, _: usize) {}

    fn process(&mut self, block: &mut Block) {
        let gain = |db: f32| 10f32.powf(db / 20.0);
        let (tilt, drive) = (block.value(TILT), gain(block.value(DRIVE)));
        let hold = block.value(HOLD) / 100.0 * 0.75;
        let (low, high) = (gain(tilt), gain(-tilt));
        let of = |hz: f32| 1.0 - (-std::f32::consts::TAU * hz / RATE).exp();
        let (border, on, off) = (of(700.0), of(20.0), of(1.2));
        for i in 0..block.frames() {
            let x = [block.input(0)[i], block.input(1)[i]];
            let loud = x[0].abs().max(x[1].abs()).max(1e-6);
            let over = (20.0 * loud.log10() + 30.0).max(0.0) * hold;
            self.down += (over - self.down) * if over > self.down { on } else { off };
            let down = gain(-self.down);
            for (ch, (x, low_of)) in x.iter().zip(&mut self.low).enumerate() {
                *low_of += (x - *low_of) * border;
                let tilted = *low_of * low + (x - *low_of) * high;
                block.output(ch)[i] = (tilted * down * drive).tanh() / drive.sqrt();
            }
        }
    }
}

/// Passes it on: what stands at the head of a chain.
struct Head;

impl Plugin for Head {
    const INFO: &'static Info = info!("Kit Send");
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

// A line of the page's needs no more than this to be drawn from.
fn plain(value: &mut Value) {
    match value {
        Value::Number(number) if number.is_f64() => {
            let x = number.as_f64().unwrap_or(0.0);
            let by = if x.abs() < 1.0 { 1e4 } else { 100.0 };
            *value = json!((x * by).round() / by);
        }
        Value::Array(all) => all.iter_mut().for_each(plain),
        Value::Object(all) => all.values_mut().for_each(plain),
        _ => {}
    }
}

// What the page was told, as it stands, for a scene to tell it again.
fn told(looker: &Looker, but: &[&str]) -> Vec<Value> {
    ["who", "chain", "held", "live", "test", "moves", "found"]
        .iter()
        .filter(|kind| !but.contains(kind))
        .filter_map(|kind| looker.said.get(*kind))
        .map(|said| {
            let mut said = said.clone();
            plain(&mut said);
            json!(["tell", { "type": "side", "data": said }])
        })
        .collect()
}

fn main() -> std::io::Result<()> {
    let mut warm = Seat::<Warm>::new("Vocal");
    let mut head = Seat::<Head>::new("Vocal");
    let mut looker = Looker::new();
    let mut at = 0;
    let chain = json!({ "form": 1, "steps": [
        { "kind": "ours", "uid": warm.uid(), "plugin": "Warm Press", "track": "Vocal" },
        { "kind": "other", "name": "The desk's equaliser", "maker": "Somebody else",
          "settings": "High shelf: 2 dB at 8 kHz", "notes": "", "pictures": [] }
    ] });
    head.keep
        .put(kit::look::CHAIN, chain.to_string().as_bytes());
    let voice = kit_test::signals::sung(RATE);
    let (uid, first) = (warm.uid(), head.uid());
    let mut desk = [0.0f32; 2];
    let mut run = |warm: &mut Seat<Warm>, from: usize, sound: &mut [Vec<f32>; 2]| {
        // The voice over a little of the noise the host plays, so that
        // no pitch is empty, and a phrase in two is quieter.
        let i = from % (voice.len() - BLOCK);
        let quiet = if (from / 40_000).is_multiple_of(2) {
            0.9
        } else {
            0.25
        };
        for ch in sound.iter_mut() {
            for (k, x) in ch.iter_mut().enumerate() {
                *x = *x * 0.12 * quiet + voice[i + k] * quiet;
            }
        }
        head.run(from, sound);
        warm.run(from, sound);
        for (low, ch) in desk.iter_mut().zip(sound.iter_mut()) {
            for x in ch.iter_mut() {
                *low += (*x - *low) * 0.65;
                *x += (*x - *low) * 0.26;
            }
        }
    };
    let mut scenes = Vec::new();
    let mut scene =
        |name: &str, theme: &str, values: Value, steps: Vec<Value>, more: Vec<Value>| {
            let steps: Vec<Value> = steps.into_iter().chain(more).collect();
            scenes.push(json!({ "name": name, "theme": theme, "values": values, "steps": steps }));
        };
    let away = || vec![json!(["away"])];

    scene("start", "dark", json!({}), Vec::new(), away());

    // The one plugin, read from the music and then by tests.
    plays(
        &mut looker,
        &mut at,
        |at, s| run(&mut warm, at, s),
        |l| {
            let all = l.told("who")["all"].as_array().map_or(0, Vec::len);
            all == 2
        },
    );
    looker.tells(json!({ "look": uid }));
    let read = |l: &mut Looker| {
        l.told("live")["told"] == true
            && l.told("test")["now"].is_null()
            && l.told("test")["blocks"]
                .as_array()
                .is_some_and(|b| b.len() == 7)
    };
    plays(&mut looker, &mut at, |at, s| run(&mut warm, at, s), read);
    let mut rest = |looker: &mut Looker, at: &mut usize, warm: &mut Seat<Warm>, seconds: f32| {
        let began = std::time::Instant::now();
        plays(
            looker,
            at,
            |at, s| run(warm, at, s),
            |_| began.elapsed().as_secs_f32() > seconds,
        );
    };
    rest(&mut looker, &mut at, &mut warm, 5.0);
    let steps = told(&looker, &[]);
    scene("editor", "dark", json!({}), steps.clone(), away());
    scene("light", "light", json!({}), steps, away());

    looker.seat.set(VIEW, 1.0);
    rest(&mut looker, &mut at, &mut warm, 3.0);
    let steps = told(&looker, &[]);
    scene(
        "level",
        "dark",
        json!({ "view": "Level" }),
        steps.clone(),
        away(),
    );
    scene(
        "level-tested",
        "light",
        json!({ "view": "Level", "from": "Tests" }),
        steps.clone(),
        away(),
    );
    scene(
        "distortion",
        "dark",
        json!({ "view": "Distortion" }),
        steps.clone(),
        away(),
    );
    scene("cost", "dark", json!({ "view": "Cost" }), steps, away());

    looker.seat.set(VIEW, 3.0);
    rest(&mut looker, &mut at, &mut warm, 1.0);
    scene(
        "wave",
        "dark",
        json!({ "view": "Wave" }),
        told(&looker, &[]),
        away(),
    );

    // A line held, one setting five ways, and what was changed.
    looker.tells(json!({ "do": "hold" }));
    looker.tells(json!({ "do": "fan", "row": TILT }));
    looker.seat.set(VIEW, 0.0);
    // Until the last of the five is in, on a machine however slow.
    let lines = |l: &Looker| {
        let test = l.told("test");
        test["fan"]["lines"].as_array().map_or(0, Vec::len)
    };
    while lines(&looker) < 5 || !looker.told("test")["now"].is_null() {
        rest(&mut looker, &mut at, &mut warm, 0.5);
    }
    scene(
        "fan",
        "dark",
        json!({ "from": "Tests" }),
        told(&looker, &["held"]),
        away(),
    );
    looker.tells(json!({ "do": "fan" }));
    for (index, plain) in [(DRIVE, 15.0), (HOLD, 80.0), (TILT, -4.0)] {
        warm.set(index, plain);
        rest(&mut looker, &mut at, &mut warm, 3.0);
    }
    let steps = told(&looker, &[]);
    scene(
        "held",
        "dark",
        json!({ "from": "Tests" }),
        steps.clone(),
        away(),
    );
    scene(
        "changes",
        "light",
        json!({ "view": "Changes" }),
        steps,
        away(),
    );

    // And the chain it is in, tested out loud.
    looker.tells(json!({ "do": "hold" }));
    looker.tells(json!({ "do": "let-go" }));
    looker.tells(json!({ "look": first }));
    looker.seat.set(FROM, 0.0);
    looker.seat.set(FOLLOW, 1.0);
    looker.seat.set(TEST_LEVEL, -18.0);
    rest(&mut looker, &mut at, &mut warm, 8.0);
    scene("chain", "dark", json!({}), told(&looker, &[]), away());
    let uid = warm.uid();
    looker.tells(json!({ "look": uid, "of": first }));
    rest(&mut looker, &mut at, &mut warm, 6.0);
    scene("step", "light", json!({}), told(&looker, &[]), away());

    let file = Path::new(env!("CARGO_MANIFEST_DIR")).join("docs/scenes.json");
    std::fs::write(&file, format!("{}\n", serde_json::to_string(&scenes)?))?;
    println!("{}", file.display());
    Ok(())
}
