//! Renders the demos someone listens to before trusting the tests:
//! `cargo run -p kit-valve --example kit-valve-demo -- OUT_DIR` writes one WAV a
//! setting worth hearing, each the dry signal then the same through
//! the plugin.

use kit::{Plugin, Runner};
use kit_test::{signals, wav};
use kit_valve::{GAIN_IN, KitValve, MATCH, TUBE_BIAS, TUBE_GRID, TUBE_SAG, TUBE_STAGE};
use std::path::PathBuf;

const RATE: f32 = 48_000.0;

fn main() -> std::io::Result<()> {
    let out = std::env::args()
        .nth(1)
        .unwrap_or_else(|| "target/demos/kit-valve".into());
    let dry = signals::sung(RATE);
    // Each matched in level, so it is the tone that is compared.
    let demos: [(&str, &[(usize, f64)]); 4] = [
        ("a-little-warm", &[(GAIN_IN, 6.0), (MATCH, 1.0)]),
        (
            "open-pentode",
            &[
                (TUBE_STAGE, 2.0),
                (TUBE_BIAS, 0.0),
                (TUBE_GRID, 15.0),
                (GAIN_IN, 12.0),
                (MATCH, 1.0),
            ],
        ),
        (
            "starved",
            &[
                (TUBE_BIAS, -60.0),
                (TUBE_GRID, 70.0),
                (TUBE_SAG, 40.0),
                (GAIN_IN, 9.0),
                (MATCH, 1.0),
            ],
        ),
        (
            "pushed-hard",
            &[
                (TUBE_STAGE, 2.0),
                (TUBE_GRID, 60.0),
                (GAIN_IN, 24.0),
                (MATCH, 1.0),
            ],
        ),
    ];

    for (name, settings) in demos {
        let mut runner = Runner::<KitValve>::new(RATE, 512);
        for &(index, plain) in settings {
            runner.params[index] = KitValve::PARAMS[index].normalized(plain);
        }
        if name == "a-little-warm" {
            println!("late by {} samples", runner.latency());
        }
        let wet = runner.render(std::slice::from_ref(&dry), dry.len(), 512);
        let both: Vec<Vec<f32>> = wet
            .iter()
            .map(|ch| dry.iter().chain(ch).copied().collect())
            .collect();
        let file = PathBuf::from(&out).join(format!("{name}.wav"));
        wav::write(&file, RATE as u32, &both)?;
        println!("{}", file.display());
    }
    Ok(())
}
