//! Writes `docs/scenes.json`: `cargo run -p roshambo --example
//! roshambo-scenes`. The glass draws the meters' last four seconds, so
//! each scene that shows keys is told them as the plugin itself read
//! them, a block of a thirtieth of a second at a time, playing a
//! phrase.

use kit::level::fraction_to_db;
use kit::{Event, Plugin, Runner};
use roshambo::{OVERLAP, OVERTONES, RESTS, Roshambo, STRIKE, TURN, WEIGHT};
use std::fmt::Write;

const RATE: f32 = 48_000.0;
// The page keeps a meter reading for each thirtieth of a second, and
// a hundred and twenty of them.
const BLOCK: usize = 1600;
const MOMENTS: usize = 120;

// Seconds from the start, key, velocity, seconds held.
type Note = (f32, u8, u8, f32);

// A chord struck at once and held, then one more key joining it.
const JOINED: &[Note] = &[
    (0.1, 57, 100, 9.0),
    (0.1, 60, 100, 9.0),
    (0.1, 64, 100, 9.0),
    (0.1, 67, 100, 9.0),
];

// Three, for the triangle, the middle one struck harder.
const THREE: &[Note] = &[(0.1, 57, 80, 9.0), (0.1, 61, 127, 9.0), (0.1, 64, 80, 9.0)];

const FIVE: &[Note] = &[
    (0.1, 50, 100, 9.0),
    (0.1, 57, 100, 9.0),
    (0.1, 60, 100, 9.0),
    (0.1, 65, 100, 9.0),
    (0.1, 69, 100, 9.0),
];

// The `tell` steps for the last four seconds of `notes` up to `until`
// seconds, at `settings`.
fn tells(notes: &[Note], until: f32, settings: &[(usize, f64)]) -> String {
    let mut runner = Runner::<Roshambo>::new(RATE, BLOCK);
    for &(index, plain) in settings {
        runner.params[index] = Roshambo::PARAMS[index].normalized(plain);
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
    let four = tells(JOINED, 6.2, &[]);
    let hard = tells(THREE, 7.0, &[(WEIGHT, 60.0), (OVERLAP, 0.0), (TURN, 500.0)]);
    let melting = tells(FIVE, 8.0, &[(OVERLAP, 100.0), (TURN, 900.0), (STRIKE, 0.0)]);
    let rests = tells(THREE, 6.0, &[(RESTS, 2.0), (TURN, 300.0), (OVERLAP, 10.0)]);
    let alone = tells(&THREE[..1], 5.0, &[(OVERTONES, 100.0)]);

    let hard_at = r#""weight":60,"overlap":0,"turn":500"#;
    let melting_at = r#""overlap":100,"turn":900,"strike":0"#;
    let rests_at = r#""rests":2,"turn":300,"overlap":10"#;
    let drag = r#"["press","[data-key=\"overlap\"] .kit-scrub",30]"#;
    let notes = r#"["click",".kit-tab:nth-child(2)"]"#;
    let sound = r#"["click",".kit-tab:nth-child(3)"]"#;
    let dense = r#"["click",".kit-density"],["click",".kit-density"],["away"]"#;
    let light = r#""theme":"light","#;
    let scene = |name: &str, theme: &str, values: &str, steps: &str, more: &str| {
        format!(r#"{{"name":"{name}",{theme}"values":{{{values}}},"steps":[{steps}]{more}}}"#)
    };
    let sheet = r#","crop":[".kit-sheet"]"#;
    let scenes = [
        scene("editor", "", "", &four, ""),
        scene("light", light, "", &four, ""),
        scene("hard", "", hard_at, &hard, ""),
        scene("melting", light, melting_at, &melting, ""),
        scene("rests", "", rests_at, &rests, ""),
        scene("held", "", "", &format!("{four},{drag}"), ""),
        scene("held-light", light, "", &format!("{four},{drag}"), ""),
        scene(
            "alone",
            light,
            r#""overtones":100"#,
            &format!("{alone},{sound},[\"hover\",\"[data-key=\\\"overtones\\\"] .kit-scrub\"]"),
            "",
        ),
        scene("notes", light, "", notes, sheet),
        scene("sound", "", "", sound, sheet),
        scene("resting", "", "", r#"["away"]"#, ""),
        scene("dense", light, "", &format!("{four},{dense}"), ""),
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
