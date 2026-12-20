//! Writes `docs/scenes.json`: `cargo run -p force-of-habit --example
//! force-of-habit-scenes`. The glass draws the round as the plugin's
//! own side tells it, so each scene that shows sound is given what the
//! plugin itself sent, playing the sounds the demos play.

use force_of_habit::{ForceOfHabit, KEEP, LIFT, ROUND, TAME, picture_json};
use kit::{Back, Plugin};
use std::fmt::Write;
use std::sync::Arc;

mod sounds;

use sounds::{BAR, bass, drums, play, with};

// The last picture sent and the meters, `until` bars into `dry`: the
// scene's values, and the step that tells the page the round.
fn read(dry: &[f32], until: f32, settings: &[(usize, f64)]) -> (String, String) {
    let mut runner = with(settings);
    let back = Arc::new(Back::new(1 << 24));
    runner.send_back_to(back.clone());
    play(&mut runner, dry, (until * BAR as f32) as usize);
    let values = ForceOfHabit::METERS
        .iter()
        .zip(runner.meters())
        .map(|(m, v)| format!(r#""{}":{v:.4}"#, m.key))
        .collect::<Vec<_>>()
        .join(",");
    let (mut message, mut last) = (Vec::new(), None);
    while back.take(&mut message) {
        last = picture_json(&message).or(last);
    }
    let round = last.expect("a picture was sent");
    let tell = format!(r#"["tell",{{"type":"side","data":{round}}}]"#);
    (values, tell)
}

fn main() -> std::fmt::Result {
    let (beat, line) = (drums(8, true), bass(8));
    let held = [(TAME, 100.0), (LIFT, 100.0)];
    let full = r#""tame":100,"lift":100"#;
    // In the bar with the fill, past it.
    let (drummed, round) = read(&beat, 6.9, &held);
    let (bassed, low) = read(&line, 6.56, &held);
    let (early, first) = read(&beat, 0.6, &held);
    let long = [held[0], held[1], (ROUND, 3.0), (KEEP, 0.0)];
    let (two, pair) = read(&beat, 7.4, &long);
    let drag = r#"["press","[data-key=\"tame\"] .kit-scrub",-12]"#;
    let caps =
        r#"["click",".kit-tab:nth-child(2)"],["press","[data-key=\"memory\"] .kit-scrub",30]"#;
    let scenes = [
        format!(r#"{{"name":"editor","values":{{{full},{drummed}}},"steps":[{round}]}}"#),
        format!(
            r#"{{"name":"light","theme":"light","values":{{{full},{drummed}}},"steps":[{round}]}}"#
        ),
        format!(r#"{{"name":"bass","values":{{{full},{bassed}}},"steps":[{low}]}}"#),
        format!(
            r#"{{"name":"bass-light","theme":"light","values":{{{full},{bassed}}},"steps":[{low}]}}"#
        ),
        format!(
            r#"{{"name":"first","theme":"light","values":{{{full},{early}}},"steps":[{first}]}}"#
        ),
        format!(
            r#"{{"name":"two-bars","values":{{{full},"round":"2 bars",{two}}},"steps":[{pair}]}}"#
        ),
        format!(r#"{{"name":"held","values":{{{full},{bassed}}},"steps":[{low},{drag}]}}"#),
        format!(
            r#"{{"name":"held-light","theme":"light","values":{{{full},{bassed}}},"steps":[{low},{drag}]}}"#
        ),
        format!(r#"{{"name":"memory","values":{{{full},{drummed}}},"steps":[{round},{caps}]}}"#),
        r#"{"name":"resting"}"#.to_string(),
        r#"{"name":"resting-light","theme":"light"}"#.to_string(),
        r#"{"name":"habit","theme":"light","steps":[["click",".kit-tab:nth-child(2)"],["away"]],"crop":[".kit-sheet"]}"#.to_string(),
        r#"{"name":"output","steps":[["click",".kit-tab:nth-child(3)"],["away"]],"crop":[".kit-sheet"]}"#.to_string(),
        format!(
            r#"{{"name":"dense","theme":"light","values":{{{full},{drummed}}},"steps":[{round},["click",".kit-density"],["click",".kit-density"],["away"]]}}"#
        ),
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
