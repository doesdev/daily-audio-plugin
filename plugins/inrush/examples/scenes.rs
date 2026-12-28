//! Writes `docs/scenes.json`: `cargo run -p inrush --example
//! inrush-scenes`. The glass draws the meters' last four seconds, so
//! each scene that shows notes is told them as the plugin itself read
//! them, a block of a thirtieth of a second at a time, playing a
//! phrase.

use inrush::{FILL, INRUSH, Inrush, LOOSE, MEMORY, OWN, RELEASE, SETTLE, TOUCH};
use kit::level::says;
use kit::{Event, Keep, Plugin, Runner};
use kit_sound::{Sound, card, starter, starters};
use std::fmt::Write;
use std::sync::Arc;

const RATE: f32 = 48_000.0;
// The page keeps a meter reading for each thirtieth of a second, and
// a hundred and twenty of them.
const BLOCK: usize = 1600;
const MOMENTS: usize = 120;

// Seconds from the start, key, velocity, seconds held.
type Note = (f32, u8, u8, f32);

// A low line, each note switched on while the last still sounds.
const LINE: &[Note] = &[
    (0.2, 33, 110, 1.3),
    (1.3, 40, 100, 1.2),
    (2.4, 36, 127, 1.6),
    (3.4, 45, 90, 1.0),
];

// One key struck again and again, each held a little longer or
// shorter, so each is cut off at another point of its swing.
const AGAIN: &[Note] = &[
    (0.3, 45, 100, 0.3),
    (0.9, 45, 100, 0.309),
    (1.5, 45, 100, 0.322),
    (2.1, 45, 100, 0.296),
    (2.7, 45, 100, 0.315),
    (3.3, 45, 100, 0.6),
];

// A gong struck on one key after another, each left to ring.
const GONGS: &[Note] = &[
    (0.3, 33, 120, 3.7),
    (1.2, 45, 95, 2.8),
    (2.1, 52, 90, 1.9),
    (3.0, 57, 105, 1.0),
];
const GONG: &str = "gong";

// The `tell` steps for the last four seconds of `notes` up to `until`
// seconds, at `settings`.
fn tells(notes: &[Note], until: f32, settings: &[(usize, f64)], sound: Option<&Sound>) -> String {
    let mut runner = Runner::<Inrush>::new(RATE, BLOCK);
    if let Some(sound) = sound {
        let keep = Arc::new(Keep::of::<Inrush>());
        keep.load(sound.parts());
        runner.keep(keep);
    }
    for &(index, plain) in settings {
        runner.params[index] = Inrush::PARAMS[index].normalized(plain);
    }
    let mut events: Vec<(usize, [u8; 3])> = notes
        .iter()
        .flat_map(|&(at, key, velocity, held)| {
            let on = ((at * RATE) as usize, [0x90, key, velocity]);
            let off = (((at + held) * RATE) as usize, [0x80, key, 0]);
            [on, off]
        })
        .collect();
    events.sort_by_key(|e| e.0);
    let blocks = (until * RATE) as usize / BLOCK;
    let mut said = Vec::new();
    for b in 0..blocks {
        let start = b * BLOCK;
        for &(at, data) in events
            .iter()
            .filter(|e| (start..start + BLOCK).contains(&e.0))
        {
            runner.push(Event {
                offset: (at - start) as u32,
                data,
            });
        }
        runner.render(&[], BLOCK, BLOCK);
        if b + MOMENTS >= blocks {
            let m = runner.meters();
            let levels: Vec<String> = m.iter().map(|v| format!("{v:.4}")).collect();
            let mut texts = vec![format!("\"{}\"", says(m[0]))];
            texts.extend((1..m.len()).map(|_| "\"\"".to_string()));
            said.push(format!(
                "[\"tell\",{{\"type\":\"meters\",\"levels\":[{}],\"levelTexts\":[{}]}}]",
                levels.join(","),
                texts.join(",")
            ));
        }
    }
    said.join(",")
}

fn main() -> std::fmt::Result {
    let line = tells(LINE, 4.1, &[], None);
    let growl = tells(LINE, 4.1, &[(INRUSH, 100.0), (SETTLE, 1500.0)], None);
    let again = tells(
        AGAIN,
        4.0,
        &[
            (INRUSH, 40.0),
            (MEMORY, 100.0),
            (TOUCH, 0.0),
            (RELEASE, 40.0),
        ],
        None,
    );
    let gong = starter(GONG).expect("one of the kit's own").sound();
    let set = [
        (OWN, 1.0),
        (INRUSH, 100.0),
        (SETTLE, 1200.0),
        (FILL, 50.0),
        (RELEASE, 1200.0),
        (LOOSE, 10.0),
    ];
    let side = serde_json::json!(["tell", { "type": "side", "data": { "sound": {
        "now": card(GONG, &gong), "busy": false, "starters": starters(),
    } } }]);
    let gongs = format!("{side},{}", tells(GONGS, 4.1, &set, Some(&gong)));
    let gong_values =
        r#"{"own":true,"inrush":100,"settle":1200,"fill":50,"release":1200,"loose":10}"#;
    let scenes = [
        format!(r#"{{"name":"editor","values":{{}},"steps":[{line}]}}"#),
        format!(r#"{{"name":"light","theme":"light","values":{{}},"steps":[{line}]}}"#),
        format!(
            r#"{{"name":"growl","values":{{"inrush":100,"settle":1500}},"steps":[{growl}]}}"#
        ),
        format!(
            r#"{{"name":"growl-light","theme":"light","values":{{"inrush":100,"settle":1500}},"steps":[{growl}]}}"#
        ),
        format!(
            r#"{{"name":"memory","values":{{"inrush":40,"memory":100,"touch":0,"release":40}},"steps":[{again}]}}"#
        ),
        format!(
            r#"{{"name":"memory-light","theme":"light","values":{{"inrush":40,"memory":100,"touch":0,"release":40}},"steps":[{again}]}}"#
        ),
        format!(
            r#"{{"name":"held","theme":"light","values":{{}},"steps":[{line},["press","[data-key=\"inrush\"] .kit-scrub",30]]}}"#
        ),
        format!(
            r#"{{"name":"held-dark","values":{{}},"steps":[{line},["press","[data-key=\"inrush\"] .kit-scrub",30]]}}"#
        ),
        r#"{"name":"resting","values":{}}"#.to_string(),
        r#"{"name":"resting-light","theme":"light","values":{}}"#.to_string(),
        r#"{"name":"plates","theme":"light","values":{},"steps":[["click",".kit-tab:nth-child(3)"],["hover","[data-key=\"loose\"] .kit-scrub"]],"crop":[".kit-sheet"]}"#.to_string(),
        r#"{"name":"plates-dark","values":{},"steps":[["click",".kit-tab:nth-child(3)"],["hover","[data-key=\"loose\"] .kit-scrub"]],"crop":[".kit-sheet"]}"#.to_string(),
        r#"{"name":"dense","theme":"light","values":{},"steps":[["click",".kit-density"],["click",".kit-density"],["away"]]}"#.to_string(),
        format!(r#"{{"name":"gong","values":{gong_values},"steps":[{gongs}]}}"#),
        format!(
            r#"{{"name":"gong-light","theme":"light","values":{gong_values},"steps":[{gongs}]}}"#
        ),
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
