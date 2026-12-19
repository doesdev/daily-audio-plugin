//! Writes `docs/scenes.json`: `cargo run -p well-timed --example
//! well-timed-scenes`. Each scene that shows keys is told the meters
//! the plugin itself wrote, playing them.

use kit::level::fraction_to_db;
use kit::{Event, Plugin, Runner, Transport};
use std::fmt::Write;
use well_timed::{ABOVE, AGAINST, APART, BEATS, REACH, TWIN, WellTimed};

const RATE: f32 = 48_000.0;
const BLOCK: usize = 480;
const TRIAD: &[u8] = &[48, 52, 55];
const WIDE: &[u8] = &[45, 52, 60, 64, 67];

// The `tell` step for `keys` held for `beats` quarter notes at `bpm`.
fn tell(keys: &[u8], bpm: f64, beats: f64, settings: &[(usize, f64)]) -> String {
    let mut runner = Runner::<WellTimed>::new(RATE, BLOCK);
    for &(index, plain) in settings {
        runner.params[index] = WellTimed::PARAMS[index].normalized(plain);
    }
    for key in keys {
        runner.push(Event {
            offset: 0,
            data: [0x90, *key, 100],
        });
    }
    let a_block = BLOCK as f64 / RATE as f64 * bpm / 60.0;
    for b in 0..(beats / a_block) as usize {
        let transport = Transport {
            playing: true,
            tempo: Some(bpm),
            beats: Some(b as f64 * a_block),
            sample: None,
            ..Transport::default()
        };
        runner.run(BLOCK, transport, |_, _, _| {}, |_, _, _| {}, |_| {});
    }
    let m = runner.meters();
    let levels: Vec<String> = m.iter().map(|v| format!("{v:.5}")).collect();
    let mut texts = vec![format!("\"{:.0}\"", fraction_to_db(m[0]))];
    texts.extend((1..m.len()).map(|_| "\"\"".to_string()));
    format!(
        "[\"tell\",{{\"type\":\"meters\",\"levels\":[{}],\"levelTexts\":[{}]}}]",
        levels.join(","),
        texts.join(",")
    )
}

fn main() -> std::fmt::Result {
    let triad = tell(TRIAD, 120.0, 5.4, &[]);
    let nearest = tell(WIDE, 96.0, 5.1, &[(BEATS, 0.0)]);
    let climbing = tell(
        WIDE,
        120.0,
        6.3,
        &[(BEATS, 2.0), (ABOVE, 1.0), (REACH, 30.0)],
    );
    let turns = tell(&[45, 52, 57], 120.0, 5.8, &[(BEATS, 3.0), (APART, 100.0)]);
    let below = tell(
        WIDE,
        120.0,
        4.9,
        &[(BEATS, 6.0), (AGAINST, 1.0), (REACH, 35.0)],
    );
    let alone = tell(&[57], 120.0, 5.4, &[(TWIN, 100.0), (REACH, 50.0)]);

    let press = |key: &str| format!(r#"["press","[data-key=\"{key}\"] .kit-scrub",30]"#);
    let tab = |n: usize| format!(r#"["click",".kit-tab:nth-child({n})"]"#);
    let dense = r#"["click",".kit-density"],["click",".kit-density"],["away"]"#;
    let light = r#""theme":"light","#;
    let sheet = r#","crop":[".kit-sheet"]"#;
    let scene = |name: &str, theme: &str, values: &str, steps: &str, more: &str| {
        format!(r#"{{"name":"{name}",{theme}"values":{{{values}}},"steps":[{steps}]{more}}}"#)
    };
    let held = format!("{triad},{}", press("reach"));
    let scenes = [
        scene("editor", "", "", &triad, ""),
        scene("light", light, "", &triad, ""),
        scene("nearest", "", r#""beats":"Nearest""#, &nearest, ""),
        scene(
            "climbing",
            light,
            r#""beats":"1/2","above":"Double","reach":30"#,
            &climbing,
            "",
        ),
        scene("turns", "", r#""beats":"1/4","apart":100"#, &turns, ""),
        scene(
            "below",
            light,
            r#""beats":"1/8T","against":"The note below","reach":35"#,
            &below,
            "",
        ),
        scene(
            "alone",
            "",
            r#""twin":100,"reach":50"#,
            &format!("{alone},{},{}", tab(2), press("twin")),
            "",
        ),
        scene("held", "", "", &held, ""),
        scene("held-light", light, "", &held, ""),
        scene("sound", light, "", &tab(2), sheet),
        scene("level", "", "", &tab(3), sheet),
        scene("resting", "", "", r#"["away"]"#, ""),
        scene("dense", light, "", &format!("{triad},{dense}"), ""),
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
