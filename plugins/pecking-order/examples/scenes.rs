//! Writes `docs/scenes.json`: `cargo run -p pecking-order --example
//! pecking-order-scenes`. The glass draws the phrase last answered
//! from the meters, so each scene that shows sound is given them as
//! the plugin itself read them, playing the sounds the demos play.

use kit::{Plugin, Runner};
use pecking_order::{BRIGHTNESS, KEEP, KEY, NOTES, ORDER, PeckingOrder};
use std::fmt::Write;

mod sounds;

use sounds::{RATE, beat, melody, pad};

const BLOCK: usize = 480;

// The meters `until` seconds into `dry`, at `settings`, as values.
fn read(dry: &[f32], key: &[f32], until: f32, settings: &[(usize, f64)]) -> String {
    let mut runner = Runner::<PeckingOrder>::new(RATE, BLOCK);
    for &(index, plain) in settings {
        runner.params[index] = PeckingOrder::PARAMS[index].normalized(plain);
    }
    for b in 0..(until * RATE) as usize / BLOCK {
        let piece = |x: &[f32]| x[b * BLOCK..(b + 1) * BLOCK].to_vec();
        let (d, k) = (piece(dry), piece(key));
        runner.render(&[d.clone(), d, k.clone(), k], BLOCK, BLOCK);
    }
    PeckingOrder::METERS
        .iter()
        .zip(runner.meters())
        .map(|(m, v)| format!(r#""{}":{v:.4}"#, m.key))
        .collect::<Vec<_>>()
        .join(",")
}

fn main() -> std::fmt::Result {
    let (tune, drums, held) = (melody(), beat(), pad());
    let nothing = vec![0.0; tune.len()];
    // In the second note of the second answer, and in a beat's and a
    // cut pad's.
    let line = read(&tune, &nothing, 7.65, &[]);
    let kit = read(&drums, &nothing, 6.15, &[(NOTES, 8.0), (KEEP, 60.0)]);
    let cut = [(KEY, 1.0), (ORDER, BRIGHTNESS as f64), (KEEP, 60.0)];
    let cut = read(&held, &drums, 6.9, &cut);
    let drummed = r#""notes":8,"keep":60,"first":-6,"fan":30"#;
    let padded = r#""key":1,"order":"Bright","keep":60,"first":0,"fan":100"#;
    let turned = r#""direction":"Turn","repeats":3,"fall":-5,"fan":100"#;
    let drag = r#""steps":[["click",".kit-tab:nth-child(2)"],["press","[data-key=\"fan\"] .kit-scrub",30]]"#;
    let held = r#""steps":[["press","[data-key=\"notes\"] .kit-scrub",20]]"#;
    let scenes = [
        format!(r#"{{"name":"editor","values":{{{line}}}}}"#),
        format!(r#"{{"name":"light","theme":"light","values":{{{line}}}}}"#),
        format!(r#"{{"name":"drums","values":{{{drummed},{kit}}}}}"#),
        format!(r#"{{"name":"drums-light","theme":"light","values":{{{drummed},{kit}}}}}"#),
        format!(r#"{{"name":"pad","theme":"light","values":{{{padded},{cut}}}}}"#),
        format!(r#"{{"name":"fan","values":{{{line}}},{drag}}}"#),
        format!(r#"{{"name":"fan-light","theme":"light","values":{{{line}}},{drag}}}"#),
        format!(r#"{{"name":"held","values":{{{line}}},{held}}}"#),
        format!(r#"{{"name":"resting","values":{{{turned}}}}}"#),
        format!(r#"{{"name":"resting-light","theme":"light","values":{{{turned}}}}}"#),
        r#"{"name":"answer","theme":"light","steps":[["click",".kit-tab:nth-child(2)"],["away"]],"crop":[".kit-sheet"]}"#.to_string(),
        r#"{"name":"level","steps":[["click",".kit-tab:nth-child(3)"],["away"]],"crop":[".kit-sheet"]}"#.to_string(),
        r#"{"name":"dense","theme":"light","steps":[["click",".kit-density"],["click",".kit-density"],["away"]]}"#.to_string(),
        r#"{"name":"follow","values":{"key":1},"steps":[["click",".kit-follow-open"],["sound",0.3,0.13,0.13,{"followed":true}],["away"]]}"#.to_string(),
        r#"{"name":"mix-bands","steps":[["click",".kit-tab:nth-child(3)"],["click",".kit-bands-open"],["bands",[120,800,5000],[20,100,60,0]],["away"]]}"#.to_string(),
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
