//! Writes `docs/scenes.json`: `cargo run -p brimful --example
//! brimful-scenes`. The glass draws the meters' last four seconds, so
//! each scene that shows sound is told them as the plugin itself read
//! them, a block of a thirtieth of a second at a time, playing the
//! made mix the demos play.

use brimful::{Brimful, DITHER, GAIN_IN, HOLD, MIX, OUTPUT, PLAYING, PUSH, RIDE, ROUND};
use kit::level::fraction_to_db;
use kit::{Plugin, Runner};
use std::fmt::Write;

mod sounds;

use sounds::{RATE, made_mix};

// The page keeps a meter reading for each thirtieth of a second, and a
// hundred and twenty of them.
const BLOCK: usize = 1600;
const MOMENTS: usize = 120;

// The `tell` steps for the last four seconds up to `until` seconds of
// the made mix at `settings`, louder by `louder` dB.
fn tells(until: f32, louder: f32, settings: &[(usize, f64)]) -> String {
    let gain = 10f32.powf(louder / 20.0);
    let mix: Vec<f32> = made_mix(until).into_iter().map(|v| v * gain).collect();
    let mut runner = Runner::<Brimful>::new(RATE, BLOCK);
    for &(index, plain) in LOUD_SET.iter().chain(settings) {
        runner.params[index] = Brimful::PARAMS[index].normalized(plain);
    }
    runner.settle();
    let blocks = mix.len() / BLOCK;
    let mut said = Vec::new();
    for b in 0..blocks {
        let piece = mix[b * BLOCK..(b + 1) * BLOCK].to_vec();
        runner.render(&[piece.clone(), piece], BLOCK, BLOCK);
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

// The first preset's pushes and ceiling, which the scenes are drawn
// at: as it opens nothing is pushed, and there is little to see.
const LOUD: &str = r#""push_low":4.1,"push_middle":-0.5,"push_top":2.2,"output":-1"#;
const LOUD_SET: [(usize, f64); 4] = [
    (PUSH, 4.1),
    (PUSH + 1, -0.5),
    (PUSH + 2, 2.2),
    (OUTPUT, -1.0),
];

fn main() -> std::fmt::Result {
    // The made mix 6 dB down, driven 9 dB into it: louder than it came,
    // as a limiter is for.
    let rest = tells(10.0, -6.0, &[(GAIN_IN, 9.0)]);
    let ride = tells(10.0, -6.0, &[(GAIN_IN, 9.0), (RIDE, 90.0)]);
    let hold = tells(10.0, -6.0, &[(GAIN_IN, 9.0), (HOLD, 100.0)]);
    let plain = tells(10.0, -6.0, &[(GAIN_IN, 9.0), (RIDE, 0.0), (ROUND, 100.0)]);
    let mixed = tells(10.0, -6.0, &[(GAIN_IN, 9.0), (MIX, 60.0)]);
    let dithered = tells(10.0, -6.0, &[(GAIN_IN, 9.0), (DITHER, 5.0)]);
    let fine = tells(10.0, -6.0, &[(GAIN_IN, 9.0), (PLAYING, 2.0)]);
    let fair = tells(10.0, -6.0, &[(GAIN_IN, 9.0), (PLAYING, 1.0)]);
    let press = |key: &str| format!(r#"["press","[data-key=\"{key}\"] .kit-scrub",0]"#);
    let tab = |n: usize| format!(r#"["click",".kit-tab:nth-child({n})"]"#);
    let mut out = String::new();
    let scenes = [
        format!(r#"{{"name":"editor","values":{{{LOUD},"gain_in":9}},"steps":[{rest}]}}"#),
        format!(r#"{{"name":"light","theme":"light","values":{{{LOUD},"gain_in":9}},"steps":[{rest}]}}"#),
        format!(
            r#"{{"name":"ride","values":{{{LOUD},"gain_in":9,"ride":90}},"steps":[{ride},{}]}}"#,
            press("ride")
        ),
        format!(
            r#"{{"name":"ride-light","theme":"light","values":{{{LOUD},"gain_in":9,"ride":90}},"steps":[{ride},{}]}}"#,
            press("ride")
        ),
        format!(
            r#"{{"name":"hold","values":{{{LOUD},"gain_in":9,"hold":100}},"steps":[{hold},{},{}]}}"#,
            tab(2),
            press("hold")
        ),
        format!(
            r#"{{"name":"ceiling","values":{{{LOUD},"gain_in":9}},"steps":[{rest},{},{}]}}"#,
            tab(3),
            press("output")
        ),
        format!(
            r#"{{"name":"held","values":{{{LOUD},"gain_in":9,"playing":2}},"steps":[{fine},{}]}}"#,
            tab(3)
        ),
        format!(
            r#"{{"name":"apart","values":{{{LOUD},"gain_in":9,"playing":1,"follow":0,"file":3}},"steps":[{fair},{}]}}"#,
            tab(3)
        ),
        format!(
            r#"{{"name":"apart-light","theme":"light","values":{{{LOUD},"gain_in":9,"follow":0,"file":3}},"steps":[{rest},{}]}}"#,
            tab(3)
        ),
        format!(
            r#"{{"name":"plain","values":{{{LOUD},"gain_in":9,"ride":0,"round":100}},"steps":[{plain}]}}"#
        ),
        format!(
            r#"{{"name":"finish","values":{{{LOUD},"gain_in":9,"dither":5}},"steps":[{dithered},{},{}]}}"#,
            tab(4),
            press("target")
        ),
        format!(
            r#"{{"name":"finish-light","theme":"light","values":{{{LOUD},"gain_in":9,"dither":5}},"steps":[{dithered},{}]}}"#,
            tab(4)
        ),
        format!(
            r#"{{"name":"mix","values":{{{LOUD},"gain_in":9,"mix":60}},"steps":[{mixed},{}]}}"#,
            press("mix")
        ),
        r#"{"name":"resting","values":{}}"#.to_string(),
        r#"{"name":"resting-light","theme":"light","values":{}}"#.to_string(),
        r#"{"name":"controls","theme":"light","values":{},"steps":[["hover","[data-key=\"ride\"] .kit-scrub"]],"crop":[".kit-sheet"]}"#.to_string(),
        r#"{"name":"dense","theme":"light","values":{},"steps":[["click",".kit-density"],["click",".kit-density"],["away"]]}"#.to_string(),
        r#"{"name":"held-dense","values":{"playing":1,"follow":0,"file":0},"steps":[["click",".kit-density"],["click",".kit-density"],["click",".kit-tab:nth-child(3)"],["away"]]}"#.to_string(),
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
