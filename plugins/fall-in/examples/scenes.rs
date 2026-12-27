//! Writes `docs/scenes.json`: `cargo run -p fall-in --example
//! fall-in-scenes`. Each scene that shows a note struck is told the
//! meters the plugin itself wrote, playing it.

use fall_in::law::{BAR, DRUM, WIRE};
use fall_in::{BODY, BRIGHT, DECAY, FallIn, HOLD, OWN, PULL, SETTLE, STRAY};
use kit::level::says;
use kit::{Event, Keep, Plugin, Runner, Transport};
use kit_sound::{card, starter, starters};
use std::fmt::Write;
use std::sync::Arc;

const RATE: f32 = 48_000.0;
const BLOCK: usize = 480;

// The `tell` step for `key` struck and heard for `seconds`.
fn tell(key: u8, seconds: f64, settings: &[(usize, f64)]) -> String {
    tell_of(None, key, seconds, settings)
}

// The step that says one of the kit's own sounds is in.
fn brought(key: &str) -> String {
    let sound = starter(key).expect("one of the kit's own").sound();
    let said = serde_json::json!({
        "now": card(key, &sound), "busy": false, "starters": starters(),
    });
    format!(r#"["tell",{{"type":"side","data":{{"sound":{said}}}}}]"#)
}

// The same with one of the kit's own sounds brought in.
fn tell_of(sound: Option<&str>, key: u8, seconds: f64, settings: &[(usize, f64)]) -> String {
    let mut runner = Runner::<FallIn>::new(RATE, BLOCK);
    if let Some(one) = sound.and_then(starter) {
        let keep = Arc::new(Keep::of::<FallIn>());
        keep.load(one.sound().parts());
        runner.keep(keep);
    }
    for &(index, plain) in settings {
        runner.params[index] = FallIn::PARAMS[index].normalized(plain);
    }
    runner.push(Event {
        offset: 0,
        data: [0x90, key, 100],
    });
    for _ in 0..(seconds * RATE as f64 / BLOCK as f64) as usize {
        runner.run(
            BLOCK,
            Transport::default(),
            |_, _, _| {},
            |_, _, _| {},
            |_| {},
        );
    }
    let m = runner.meters();
    let levels: Vec<String> = m.iter().map(|v| format!("{v:.5}")).collect();
    let texts: Vec<String> = m
        .iter()
        .enumerate()
        .map(|(i, v)| match FallIn::METERS[i].key {
            "level" | "mid" | "side" => format!("\"{}\"", says(*v)),
            _ => "\"\"".to_string(),
        })
        .collect();
    format!(
        "[\"tell\",{{\"type\":\"meters\",\"levels\":[{}],\"levelTexts\":[{}]}}]",
        levels.join(","),
        texts.join(",")
    )
}

fn main() -> std::fmt::Result {
    let falling = tell(57, 0.9, &[]);
    let early = tell(57, 0.15, &[]);
    let settled = tell(57, 3.6, &[]);
    let bar = tell(
        45,
        1.6,
        &[(BODY, BAR as f64), (PULL, 100.0), (SETTLE, 3000.0)],
    );
    let drum = tell(
        57,
        0.45,
        &[
            (BODY, DRUM as f64),
            (PULL, 100.0),
            (SETTLE, 900.0),
            (BRIGHT, 75.0),
        ],
    );
    let wire = tell(
        57,
        1.8,
        &[
            (BODY, WIRE as f64),
            (PULL, 45.0),
            (SETTLE, 2500.0),
            (STRAY, 80.0),
        ],
    );
    let hard = tell(
        57,
        1.2,
        &[
            (PULL, 100.0),
            (SETTLE, 700.0),
            (HOLD, 100.0),
            (BRIGHT, 70.0),
        ],
    );

    let of_a_gong = [
        (OWN, 1.0),
        (PULL, 100.0),
        (SETTLE, 5000.0),
        (DECAY, 14.0),
        (STRAY, 100.0),
    ];
    let gong = format!(
        "{},{}",
        brought("gong"),
        tell_of(Some("gong"), 57, 2.4, &of_a_gong)
    );

    let press = |key: &str| format!(r#"["press","[data-key=\"{key}\"] .kit-scrub",30]"#);
    let tab = |n: usize| format!(r#"["click",".kit-tab:nth-child({n})"]"#);
    let dense = r#"["click",".kit-density"],["click",".kit-density"],["away"]"#;
    let light = r#""theme":"light","#;
    let sheet = r#","crop":[".kit-sheet"]"#;
    let scene = |name: &str, theme: &str, values: &str, steps: &str, more: &str| {
        format!(r#"{{"name":"{name}",{theme}"values":{{{values}}},"steps":[{steps}]{more}}}"#)
    };
    let scenes = [
        scene("editor", "", "", &falling, ""),
        scene("light", light, "", &falling, ""),
        scene("struck", "", "", &early, ""),
        scene("settled", light, "", &settled, ""),
        scene(
            "bar",
            "",
            r#""body":"Bar","pull":100,"settle":3000"#,
            &bar,
            "",
        ),
        scene(
            "drum",
            light,
            r#""body":"Drum","pull":100,"settle":900,"bright":75"#,
            &drum,
            "",
        ),
        scene(
            "wire",
            "",
            r#""body":"Wire","pull":45,"settle":2500,"stray":80"#,
            &wire,
            "",
        ),
        scene(
            "hard",
            light,
            r#""pull":100,"settle":700,"hold":100,"bright":70"#,
            &hard,
            "",
        ),
        scene(
            "gong",
            "",
            r#""own":true,"pull":100,"settle":5000,"decay":14,"stray":100"#,
            &gong,
            "",
        ),
        scene(
            "gong-light",
            light,
            r#""own":true,"pull":100,"settle":5000,"decay":14,"stray":100"#,
            &gong,
            "",
        ),
        scene("reach", "", "", &format!("{falling},{}", press("pull")), ""),
        scene(
            "reach-light",
            light,
            "",
            &format!("{falling},{}", press("pull")),
            "",
        ),
        scene("ring", light, "", &tab(2), sheet),
        scene("level", "", "", &tab(3), sheet),
        scene("resting", "", "", r#"["away"]"#, ""),
        scene("dense", light, "", &format!("{falling},{dense}"), ""),
    ];
    let mut out = String::new();
    writeln!(out, "[")?;
    for (i, scene) in scenes.iter().enumerate() {
        let comma = if i + 1 < scenes.len() { "," } else { "" };
        writeln!(out, "  {scene}{comma}")?;
    }
    writeln!(out, "]")?;
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/docs/scenes.json");
    std::fs::write(path, out).map_err(|_| std::fmt::Error)?;
    println!("{path}");
    Ok(())
}
