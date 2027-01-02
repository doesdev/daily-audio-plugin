//! Writes `docs/scenes.json`: `cargo run -p kit-limiter --example
//! kit-limiter-scenes`. Each scene that shows sound is told what the
//! plugin itself read of the made mix (`kit_test::scenes`).

use kit_limiter::{AUTO, CATCH, GAIN_IN, HOLD, KitLimiter, OUTPUT, PUSH, RIDE, TOGETHER};
use kit_test::{learn, scenes, signals};

const RATE: f32 = 48_000.0;
// The first preset's pushes and ceiling: as it opens nothing is pushed,
// and there is little to see.
const LOUD: &str = r#""push_low":4.1,"push_middle":-0.5,"push_top":2.2,"output":-1,"gain_in":9"#;
const LOUD_SET: [(usize, f64); 5] = [
    (PUSH, 4.1),
    (PUSH + 1, -0.5),
    (PUSH + 2, 2.2),
    (OUTPUT, -1.0),
    (GAIN_IN, 9.0),
];

fn main() -> std::io::Result<()> {
    // The made mix 6 dB down, driven 9 dB into it: louder than it came.
    let mix: Vec<f32> = signals::made_mix(RATE, 10.0)
        .into_iter()
        .map(|v| v * 0.501)
        .collect();
    let tells = |settings: &[(usize, f64)]| {
        let all: Vec<(usize, f64)> = LOUD_SET.iter().chain(settings).copied().collect();
        scenes::tells::<KitLimiter>(RATE, &mix, &all)
    };
    let press = |key: &str| format!(r#"["press","[data-key=\"{key}\"] .kit-scrub",0]"#);
    let tab = r#"["click",".kit-tab:nth-child(3)"]"#;
    let rest = tells(&[]);
    let ride = tells(&[(RIDE, 90.0)]);
    let hold = tells(&[(HOLD, 100.0)]);
    let together = tells(&[(TOGETHER, 100.0)]);
    let timing = r#"["click",".kit-tab:nth-child(4)"]"#;
    let auto = tells(&[(AUTO, 1.0)]);
    let loose = tells(&[(CATCH, 0.0)]);
    let scene = |name: &str, more: &str, values: &str, steps: &str| {
        format!(r#"  {{"name":"{name}"{more},"values":{{{values}}},"steps":[{steps}]}}"#)
    };
    let light = r#","theme":"light""#;
    let dense = r#"["click",".kit-density"],["click",".kit-density"],["away"]"#;
    let rows = [
        scene("editor", "", LOUD, &rest),
        scene("light", light, LOUD, &rest),
        scene(
            "ride",
            "",
            &format!(r#"{LOUD},"ride":90"#),
            &format!("{ride},{}", press("ride")),
        ),
        scene(
            "hold",
            "",
            &format!(r#"{LOUD},"hold":100"#),
            &format!("{hold},{tab},{}", press("hold")),
        ),
        scene(
            "bands-light",
            light,
            &format!(r#"{LOUD},"hold":100"#),
            &format!("{hold},{tab}"),
        ),
        scene(
            "timing",
            "",
            &format!(r#"{LOUD},"together":100"#),
            &format!("{together},{timing},{}", press("together")),
        ),
        scene(
            "timing-light",
            light,
            &format!(r#"{LOUD},"together":100"#),
            &format!("{together},{timing}"),
        ),
        scene(
            "catch",
            "",
            &format!(r#"{LOUD},"auto_release":1"#),
            &format!(r#"{auto},["click",".kit-tab:nth-child(5)"]"#),
        ),
        scene("loose", "", &format!(r#"{LOUD},"catch":0"#), &loose),
        scene(
            "loose-light",
            light,
            &format!(r#"{LOUD},"catch":0"#),
            &loose,
        ),
        format!("  {}", learn::scene::<KitLimiter>("learned", "")),
        format!("  {}", learn::scene::<KitLimiter>("learned-light", light)),
        scene("resting", "", "", ""),
        scene("dense", light, LOUD, &format!("{rest},{dense}")),
    ];
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/docs/scenes.json");
    std::fs::write(path, format!("[\n{}\n]\n", rows.join(",\n")))?;
    println!("{path}");
    Ok(())
}
