//! Writes `docs/scenes.json`: `cargo run -p kindling --example
//! kindling-scenes`. The glass draws the meters' last four seconds, so
//! each scene that shows keys is told them as the plugin itself read
//! them, a block of a thirtieth of a second at a time, playing a
//! phrase.

use kindling::{Kindling, SUPPLY, TOUCH, WARM};
use kit::level::fraction_to_db;
use kit::{Event, Plugin, Runner};
use std::fmt::Write;

const RATE: f32 = 48_000.0;
// The page keeps a meter reading for each thirtieth of a second, and
// a hundred and twenty of them.
const BLOCK: usize = 1600;
const MOMENTS: usize = 120;

// Seconds from the start, key, velocity, seconds held.
type Note = (f32, u8, u8, f32);

// A line on cold keys, each let go as the next is held, and the first
// key again while it is still warm.
const LINE: &[Note] = &[
    (0.2, 57, 110, 1.0),
    (1.2, 60, 100, 1.0),
    (2.2, 64, 120, 0.9),
    (3.2, 57, 100, 0.9),
];

// One key held from cold on a sagging supply, and three more held
// beside it once it is warm: the supply sags, the first key is pulled
// back down and the three climb slower than it did.
const CHORD: &[Note] = &[
    (0.2, 57, 110, 3.9),
    (1.6, 61, 100, 2.5),
    (1.6, 64, 100, 2.5),
    (1.6, 69, 100, 2.5),
];

// The `tell` steps for the last four seconds of `notes` up to `until`
// seconds, at `settings`.
fn tells(notes: &[Note], until: f32, settings: &[(usize, f64)]) -> String {
    let mut runner = Runner::<Kindling>::new(RATE, BLOCK);
    for &(index, plain) in settings {
        runner.params[index] = Kindling::PARAMS[index].normalized(plain);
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
            let mut texts = vec![format!("\"{:.0}\"", fraction_to_db(m[0]))];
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
    let line = tells(LINE, 4.1, &[]);
    let chord = tells(CHORD, 4.1, &[(SUPPLY, 100.0), (WARM, 1.0), (TOUCH, 100.0)]);
    let scenes = [
        format!(r#"{{"name":"editor","values":{{}},"steps":[{line}]}}"#),
        format!(r#"{{"name":"light","theme":"light","values":{{}},"steps":[{line}]}}"#),
        format!(
            r#"{{"name":"chord","values":{{"supply":100,"warm":1,"touch":100}},"steps":[{chord}]}}"#
        ),
        format!(
            r#"{{"name":"chord-light","theme":"light","values":{{"supply":100,"warm":1,"touch":100}},"steps":[{chord}]}}"#
        ),
        format!(
            r#"{{"name":"held","theme":"light","values":{{}},"steps":[{line},["press","[data-key=\"warm\"] .kit-scrub",30]]}}"#
        ),
        format!(
            r#"{{"name":"held-dark","values":{{}},"steps":[{line},["press","[data-key=\"warm\"] .kit-scrub",30]]}}"#
        ),
        r#"{"name":"resting","values":{}}"#.to_string(),
        r#"{"name":"resting-light","theme":"light","values":{}}"#.to_string(),
        r#"{"name":"valve","theme":"light","values":{},"steps":[["click",".kit-tab:nth-child(2)"],["hover","[data-key=\"plate\"] .kit-scrub"]],"crop":[".kit-sheet"]}"#.to_string(),
        r#"{"name":"valve-dark","values":{},"steps":[["click",".kit-tab:nth-child(2)"],["hover","[data-key=\"plate\"] .kit-scrub"]],"crop":[".kit-sheet"]}"#.to_string(),
        r#"{"name":"dense","theme":"light","values":{},"steps":[["click",".kit-density"],["click",".kit-density"],["away"]]}"#.to_string(),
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
