//! Writes `docs/scenes.json`: `cargo run -p second-wind --example
//! second-wind-scenes`. The glass draws the meters' last four seconds,
//! so each scene that shows sound is told them as the plugin itself
//! read them, a block of a thirtieth of a second at a time, playing
//! the sounds the demos play.

use kit::level::fraction_to_db;
use kit::{Plugin, Runner};
use second_wind::{DEPTH, FALL, FIRST, REPEATS, SecondWind};
use std::fmt::Write;

mod sounds;

use sounds::{RATE, beat, plucks};

// The page keeps a meter reading for each thirtieth of a second, and
// a hundred and twenty of them.
const BLOCK: usize = 1600;
const MOMENTS: usize = 120;

// The `tell` steps for the last four seconds of `dry` up to `until`
// seconds, at `settings`.
fn tells(dry: &[f32], until: f32, settings: &[(usize, f64)]) -> String {
    let mut runner = Runner::<SecondWind>::new(RATE, BLOCK);
    for &(index, plain) in settings {
        runner.params[index] = SecondWind::PARAMS[index].normalized(plain);
    }
    let blocks = (until * RATE) as usize / BLOCK;
    let mut said = Vec::new();
    for b in 0..blocks {
        let piece = dry[b * BLOCK..(b + 1) * BLOCK].to_vec();
        runner.render(&[piece], BLOCK, BLOCK);
        if b + MOMENTS >= blocks {
            let m = runner.meters();
            let text = |f: f64| format!("{:.0}", fraction_to_db(f));
            let levels: Vec<String> = m.iter().map(|v| format!("{v:.3}")).collect();
            said.push(format!(
                "[\"tell\",{{\"type\":\"meters\",\"levels\":[{}],\"levelTexts\":[\"{}\",\"{}\",\"\",\"\",\"\"]}}]",
                levels.join(","),
                text(m[0]),
                text(m[1])
            ));
        }
    }
    said.join(",")
}

fn main() -> std::fmt::Result {
    let (line, drums) = (plucks(), beat());
    let picked = tells(&line, 5.4, &[]);
    let ghosts = tells(
        &drums,
        7.0,
        &[(DEPTH, 9.0), (REPEATS, 2.0), (FIRST, -6.0), (FALL, -6.0)],
    );
    let mut out = String::new();
    let scenes = [
        format!(r#"{{"name":"editor","values":{{}},"steps":[{picked}]}}"#),
        format!(r#"{{"name":"light","theme":"light","values":{{}},"steps":[{picked}]}}"#),
        format!(
            r#"{{"name":"beat","values":{{"depth":9,"repeats":2,"first":-6,"fall":-6}},"steps":[{ghosts}]}}"#
        ),
        format!(
            r#"{{"name":"beat-light","theme":"light","values":{{"depth":9,"repeats":2,"first":-6,"fall":-6}},"steps":[{ghosts}]}}"#
        ),
        format!(
            r#"{{"name":"held","theme":"light","values":{{}},"steps":[{picked},["press","[data-key=\"depth\"] .kit-scrub",30]]}}"#
        ),
        format!(
            r#"{{"name":"held-dark","values":{{}},"steps":[{picked},["press","[data-key=\"depth\"] .kit-scrub",30]]}}"#
        ),
        r#"{"name":"resting","values":{"depth":9,"repeats":4}}"#.to_string(),
        r#"{"name":"resting-light","theme":"light","values":{"depth":9,"repeats":4}}"#.to_string(),
        r#"{"name":"controls","theme":"light","values":{},"steps":[["hover","[data-key=\"depth\"] .kit-scrub"]],"crop":[".kit-sheet"]}"#.to_string(),
        r#"{"name":"dense","theme":"light","values":{},"steps":[["click",".kit-density"],["click",".kit-density"],["away"]]}"#.to_string(),
        r#"{"name":"mix-bands","values":{},"steps":[["click",".kit-tab:nth-child(3)"],["click",".kit-bands-open"],["bands",[120,800,5000],[20,100,60,0]],["away"]]}"#.to_string(),
    ];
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
