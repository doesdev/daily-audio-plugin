//! Writes `docs/scenes.json`: `cargo run -p kit-ceiling --example
//! kit-ceiling-scenes`. Each scene that shows sound is told what the
//! plugin itself read of the made mix (`kit_test::scenes`).

use kit_ceiling::{AUTO, GAIN_IN, KitCeiling, OUTPUT, PLAYING, RELEASE, STRIKES};
use kit_test::{learn, scenes, signals};

const RATE: f32 = 48_000.0;
const LOUD: &str = r#""output":-1,"gain_in":9"#;
const LOUD_SET: [(usize, f64); 2] = [(OUTPUT, -1.0), (GAIN_IN, 9.0)];

fn main() -> std::io::Result<()> {
    // The made mix 4 dB down, driven 9 dB into it.
    let mix: Vec<f32> = signals::made_mix(RATE, 6.0)
        .into_iter()
        .map(|v| v * 0.63)
        .collect();
    let tells = |settings: &[(usize, f64)]| {
        let all: Vec<(usize, f64)> = LOUD_SET.iter().chain(settings).copied().collect();
        scenes::tells::<KitCeiling>(RATE, &mix, &all)
    };
    let press = |key: &str| format!(r#"["press","[data-key=\"{key}\"] .kit-scrub",0]"#);
    let tab = r#"["click",".kit-tab:nth-child(3)"]"#;
    let gains = r#"["click",".kit-tab:nth-child(4)"]"#;
    let rest = tells(&[]);
    let slow = tells(&[(RELEASE, 150.0)]);
    let auto = tells(&[(AUTO, 1.0)]);
    let strikes = tells(&[(STRIKES, 20.0)]);
    let fine = tells(&[(PLAYING, 2.0)]);
    let scene = |name: &str, more: &str, values: &str, steps: &str| {
        format!(r#"  {{"name":"{name}"{more},"values":{{{values}}},"steps":[{steps}]}}"#)
    };
    let light = r#","theme":"light""#;
    let dense = r#"["click",".kit-density"],["click",".kit-density"],["away"]"#;
    let apart = format!(r#"{LOUD},"follow":0,"file":3"#);
    let rows = [
        scene("editor", "", LOUD, &rest),
        scene("light", light, LOUD, &rest),
        scene("ceiling", "", LOUD, &format!("{rest},{}", press("output"))),
        scene(
            "release",
            "",
            &format!(r#"{LOUD},"release":150"#),
            &format!("{slow},{tab},{}", press("release")),
        ),
        scene(
            "auto",
            "",
            &format!(r#"{LOUD},"auto_release":1"#),
            &format!("{auto},{tab}"),
        ),
        scene(
            "gains",
            "",
            &format!(r#"{LOUD},"link_strikes":20"#),
            &format!("{strikes},{gains},{}", press("link_strikes")),
        ),
        scene("gains-light", light, LOUD, &format!("{rest},{gains}")),
        scene("fine", "", &format!(r#"{LOUD},"playing":2"#), &fine),
        scene("apart", "", &apart, &rest),
        scene("apart-light", light, &apart, &rest),
        format!("  {}", learn::scene::<KitCeiling>("learned", "")),
        format!("  {}", learn::scene::<KitCeiling>("learned-light", light)),
        scene("resting", "", "", ""),
        scene("dense", light, LOUD, &format!("{rest},{dense}")),
    ];
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/docs/scenes.json");
    std::fs::write(path, format!("[\n{}\n]\n", rows.join(",\n")))?;
    println!("{path}");
    Ok(())
}
