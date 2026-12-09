//! Writes `docs/scenes.json`: `cargo run -p hindsight --example
//! hindsight-scenes`. The glass draws the meters' last four seconds,
//! so each scene that shows sound is told them as the plugin itself
//! read them, a block of a thirtieth of a second at a time, playing
//! the sounds the demos play.

use hindsight::{BACK, EDGE, Hindsight, PER_KEY};
use kit::level::fraction_to_db;
use kit::{Plugin, Runner};
use std::fmt::Write;

mod sounds;

use sounds::{RATE, made};

// The page keeps a meter reading for each thirtieth of a second, and
// a hundred and twenty of them.
const BLOCK: usize = 1600;
const MOMENTS: usize = 120;

// The `tell` steps for the last four seconds up to `until` seconds of
// the made mix, its hits `late` samples behind it, at `settings`; the
// second side input left empty if `one`.
fn tells(late: usize, one: bool, until: f32, settings: &[(usize, f64)]) -> String {
    let (mix, hits, bass) = made(late);
    let bass = if one { vec![0.0; bass.len()] } else { bass };
    let mut runner = Runner::<Hindsight>::new(RATE, BLOCK);
    for &(index, plain) in settings {
        runner.params[index] = Hindsight::PARAMS[index].normalized(plain);
    }
    let blocks = (until * RATE) as usize / BLOCK;
    let mut said = Vec::new();
    for b in 0..blocks {
        let piece = |x: &[f32]| x[b * BLOCK..(b + 1) * BLOCK].to_vec();
        let input = [
            piece(&mix),
            piece(&mix),
            piece(&hits),
            piece(&hits),
            piece(&bass),
            piece(&bass),
        ];
        runner.render(&input, BLOCK, BLOCK);
        if b + MOMENTS >= blocks {
            let m = runner.meters();
            let text = |f: f64| format!("\"{:.0}\"", fraction_to_db(f));
            let levels: Vec<String> = m.iter().map(|v| format!("{v:.5}")).collect();
            let mut texts = vec![text(m[0]), text(m[1])];
            texts.resize(m.len(), "\"\"".to_string());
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
    let second = PER_KEY;
    let rest = tells(0, false, 7.0, &[]);
    let back = tells(0, false, 7.0, &[(BACK, 70.0)]);
    let edge = tells(0, false, 7.0, &[(BACK, 70.0), (EDGE, 6.0)]);
    let bass = tells(
        0,
        false,
        7.0,
        &[(BACK, 70.0), (EDGE, 6.0), (second + BACK, 100.0)],
    );
    let late = tells(11, true, 7.0, &[]);
    let press = |key: &str| format!(r#"["press","[data-key=\"{key}\"] .kit-scrub",0]"#);
    let mut out = String::new();
    let scenes = [
        format!(r#"{{"name":"editor","values":{{}},"steps":[{rest}]}}"#),
        format!(r#"{{"name":"light","theme":"light","values":{{}},"steps":[{rest}]}}"#),
        format!(
            r#"{{"name":"back","values":{{"back_1":70}},"steps":[{back},{}]}}"#,
            press("back_1")
        ),
        format!(
            r#"{{"name":"back-light","theme":"light","values":{{"back_1":70}},"steps":[{back},{}]}}"#,
            press("back_1")
        ),
        format!(
            r#"{{"name":"edge","values":{{"back_1":70,"edge_1":6}},"steps":[{edge},{}]}}"#,
            press("edge_1")
        ),
        format!(
            r#"{{"name":"bass","values":{{"back_1":70,"edge_1":6,"back_2":100}},"steps":[{bass},["click",".kit-tab:nth-child(2)"],{}]}}"#,
            press("back_2")
        ),
        format!(r#"{{"name":"late","values":{{}},"steps":[{late}]}}"#),
        format!(r#"{{"name":"late-light","theme":"light","values":{{}},"steps":[{late}]}}"#),
        r#"{"name":"resting","values":{"back_1":70,"edge_1":6}}"#.to_string(),
        r#"{"name":"resting-light","theme":"light","values":{"back_1":70,"edge_1":6}}"#.to_string(),
        r#"{"name":"controls","theme":"light","values":{"back_1":70},"steps":[["hover","[data-key=\"back_1\"] .kit-scrub"]],"crop":[".kit-sheet"]}"#.to_string(),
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
