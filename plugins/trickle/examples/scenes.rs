//! Writes `docs/scenes.json`: `cargo run -p trickle --example
//! trickle-scenes`. The glass draws the meters' last four seconds, so
//! each scene that shows sound is told them as the plugin itself read
//! them, a thirtieth of a second at a time, playing the sounds the
//! demos play.

use kit::level::fraction_to_db;
use std::fmt::Write;
use trickle::{KEY, LOUD, LOUDER, OPEN, RATE as EVERY, SETTLE, SIXTEENTH, WILDER};

mod sounds;

use sounds::{RATE, drums_softly_then_hard, pad, play, with};

// The page keeps a meter reading for each thirtieth of a second, and a
// hundred and twenty of them.
const EVERY_S: f32 = 1.0 / 30.0;
const MOMENTS: usize = 120;

// The `tell` steps for the last four seconds of `dry` up to `until`
// seconds, with `key` on the sidechain, at `settings`.
fn tells(dry: &[f32], key: &[f32], until: f32, settings: &[(usize, f64)]) -> String {
    let n = (until * RATE) as usize;
    let mut runner = with(settings);
    let mut said: Vec<String> = Vec::new();
    let mut next = 0.0f32;
    play(&mut runner, &dry[..n], &key[..n], |at, m| {
        let now = at as f32 / RATE;
        if now < next {
            return;
        }
        next += EVERY_S;
        let text = |f: f64| format!("{:.0}", fraction_to_db(f));
        let levels: Vec<String> = m.iter().map(|v| format!("{v:.4}")).collect();
        said.push(format!(
            "[\"tell\",{{\"type\":\"meters\",\"levels\":[{}],\"levelTexts\":[\"{}\",\"{}\",\"\",\"\",\"\",\"\",\"\",\"\",\"\",\"\"]}}]",
            levels.join(","),
            text(m[0]),
            text(m[1])
        ));
    });
    let from = said.len().saturating_sub(MOMENTS);
    said[from..].join(",")
}

fn main() -> std::fmt::Result {
    let (chord, held, beat) = (pad(12, true), pad(12, false), drums_softly_then_hard(12));
    let none = vec![0.0; chord.len()];
    let fast = [(EVERY, SIXTEENTH as f64), (OPEN, 65.0), (LOUD, -18.0)];
    let wild = [
        (EVERY, SIXTEENTH as f64),
        (OPEN, 65.0),
        (LOUD, -18.0),
        (LOUDER, WILDER as f64),
    ];
    let keyed = [
        (EVERY, SIXTEENTH as f64),
        (OPEN, 90.0),
        (KEY, 1.0),
        (SETTLE, 1500.0),
        (LOUD, -24.0),
    ];
    let quiet = tells(&chord, &none, 7.0, &fast);
    let loud = tells(&chord, &none, 14.4, &fast);
    let wilder = tells(&chord, &none, 14.4, &wild);
    let poured = tells(&held, &beat, 22.0, &keyed);
    let fast_v = r#""rate":"1/16","open":65,"loud":-18"#;
    let scenes = [
        format!(r#"{{"name":"editor","values":{{{fast_v}}},"steps":[{quiet}]}}"#),
        format!(r#"{{"name":"light","theme":"light","values":{{{fast_v}}},"steps":[{quiet}]}}"#),
        format!(r#"{{"name":"loud","values":{{{fast_v}}},"steps":[{loud}]}}"#),
        format!(r#"{{"name":"loud-light","theme":"light","values":{{{fast_v}}},"steps":[{loud}]}}"#),
        format!(r#"{{"name":"wilder","values":{{{fast_v},"louder":"Wilder"}},"steps":[{wilder}]}}"#),
        format!(
            r#"{{"name":"wilder-light","theme":"light","values":{{{fast_v},"louder":"Wilder"}},"steps":[{wilder}]}}"#
        ),
        format!(
            r#"{{"name":"poured","values":{{"rate":"1/16","open":90,"key":1,"settle":1500,"loud":-24}},"steps":[{poured}]}}"#
        ),
        format!(
            r#"{{"name":"held","values":{{{fast_v}}},"steps":[{quiet},["click",".kit-tab:nth-child(2)"],["press","[data-key=\"open\"] .kit-scrub",30]]}}"#
        ),
        format!(
            r#"{{"name":"held-light","theme":"light","values":{{{fast_v}}},"steps":[{quiet},["click",".kit-tab:nth-child(2)"],["press","[data-key=\"open\"] .kit-scrub",30]]}}"#
        ),
        r#"{"name":"resting","values":{}}"#.to_string(),
        r#"{"name":"resting-light","theme":"light","values":{}}"#.to_string(),
        r#"{"name":"gate","theme":"light","values":{},"steps":[["click",".kit-tab:nth-child(2)"],["away"]],"crop":[".kit-sheet"]}"#.to_string(),
        r#"{"name":"level","steps":[["click",".kit-tab:nth-child(3)"],["away"]],"crop":[".kit-sheet"]}"#.to_string(),
        r#"{"name":"dense","theme":"light","values":{},"steps":[["click",".kit-density"],["click",".kit-density"],["away"]]}"#.to_string(),
        r#"{"name":"follow","values":{"key":1},"steps":[["click",".kit-follow-open"],["sound",0.3,0.13,0.13,{"followed":true}],["away"]]}"#.to_string(),
        r#"{"name":"mix-bands","values":{},"steps":[["click",".kit-tab:nth-child(3)"],["click",".kit-bands-open"],["bands",[120,800,5000],[20,100,60,0]],["away"]]}"#.to_string(),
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
