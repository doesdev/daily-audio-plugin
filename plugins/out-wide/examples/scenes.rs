//! Writes `docs/scenes.json`: `cargo run -p out-wide --example
//! out-wide-scenes`. The glass draws the round as the plugin's own
//! side tells it, so each scene that shows sound is given what the
//! plugin itself sent, playing the sounds the demos play.

use kit::{Back, Plugin};
use out_wide::{MARGIN, OutWide, picture_json};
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
    let values = OutWide::METERS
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
    let (filled, line) = (drums(10, true), bass(10));
    // In the bar with the fill, just past it.
    let (drummed, round) = read(&filled, 8.99, &[]);
    let (bassed, low) = read(&line, 6.9, &[(MARGIN, 2.0)]);
    let (early, first) = read(&filled, 0.6, &[]);
    let strays = r#"["press","[data-key=\"strays\"] .kit-scrub",-20]"#;
    let margin = r#"["press","[data-key=\"margin\"] .kit-scrub",-20]"#;
    let scenes = [
        format!(r#"{{"name":"editor","values":{{{drummed}}},"steps":[{round}]}}"#),
        format!(r#"{{"name":"light","theme":"light","values":{{{drummed}}},"steps":[{round}]}}"#),
        format!(r#"{{"name":"bass","values":{{"margin":2,{bassed}}},"steps":[{low}]}}"#),
        format!(
            r#"{{"name":"bass-light","theme":"light","values":{{"margin":2,{bassed}}},"steps":[{low}]}}"#
        ),
        format!(r#"{{"name":"first","theme":"light","values":{{{early}}},"steps":[{first}]}}"#),
        format!(r#"{{"name":"strays","values":{{{drummed}}},"steps":[{round},{strays}]}}"#),
        format!(
            r#"{{"name":"strays-light","theme":"light","values":{{{drummed}}},"steps":[{round},{strays}]}}"#
        ),
        format!(
            r#"{{"name":"margin","theme":"light","values":{{{drummed}}},"steps":[{round},{margin}]}}"#
        ),
        r#"{"name":"resting"}"#.to_string(),
        r#"{"name":"resting-light","theme":"light","values":{"usual":30,"strays":100,"close":900}}"#.to_string(),
        r#"{"name":"habit","theme":"light","steps":[["click",".kit-tab:nth-child(2)"],["away"]],"crop":[".kit-sheet"]}"#.to_string(),
        r#"{"name":"output","steps":[["click",".kit-tab:nth-child(3)"],["away"]],"crop":[".kit-sheet"]}"#.to_string(),
        format!(
            r#"{{"name":"dense","theme":"light","values":{{{drummed}}},"steps":[{round},["click",".kit-density"],["click",".kit-density"],["away"]]}}"#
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
