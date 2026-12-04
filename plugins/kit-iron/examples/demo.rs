//! Renders the demos someone listens to before trusting the tests:
//! `cargo run -p kit-iron --example kit-iron-demo -- OUT_DIR` writes one WAV a
//! setting worth hearing, each the dry signal then the same through
//! the plugin.

use kit::{Plugin, Runner};
use kit_iron::{
    GAIN_IN, IRON_DRIVE, IRON_GRIP, IRON_MATERIAL, IRON_SIZE, IRON_TOP, KitIron, MATCH,
};
use kit_test::{signals, wav};
use std::path::PathBuf;

const RATE: f32 = 48_000.0;

fn main() -> std::io::Result<()> {
    let out = std::env::args()
        .nth(1)
        .unwrap_or_else(|| "target/demos/kit-iron".into());
    let dry = signals::sung(RATE);
    let demos: [(&str, &[(usize, f64)]); 4] = [
        ("a-little-iron", &[(MATCH, 1.0)]),
        (
            "big-nickel-pushed",
            &[
                (IRON_DRIVE, 60.0),
                (IRON_SIZE, 40.0),
                (IRON_MATERIAL, 10.0),
                (GAIN_IN, 6.0),
                (MATCH, 1.0),
            ],
        ),
        (
            "small-steel",
            &[
                (IRON_DRIVE, 50.0),
                (IRON_SIZE, 200.0),
                (IRON_MATERIAL, 100.0),
                (MATCH, 1.0),
            ],
        ),
        (
            "gapped-with-a-peak",
            &[
                (IRON_DRIVE, 40.0),
                (IRON_GRIP, 60.0),
                (IRON_TOP, 50.0),
                (MATCH, 1.0),
            ],
        ),
    ];

    for (name, settings) in demos {
        let mut runner = Runner::<KitIron>::new(RATE, 512);
        for &(index, plain) in settings {
            runner.params[index] = KitIron::PARAMS[index].normalized(plain);
        }
        if name == "a-little-iron" {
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
