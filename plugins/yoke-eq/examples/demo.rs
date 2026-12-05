//! Renders the demos someone listens to before trusting the tests:
//! `cargo run -p yoke-eq --example yoke-eq-demo -- OUT_DIR` writes one WAV a
//! setting worth hearing, each the dry signal then the same through
//! the plugin.

use kit::{Plugin, Runner};
use kit_test::{signals, wav};
use std::path::PathBuf;
use yoke_eq::{DRIVE, GAIN_IN, IRON, SHARE, YokeEq};

const RATE: f32 = 48_000.0;

fn main() -> std::io::Result<()> {
    let out = std::env::args()
        .nth(1)
        .unwrap_or_else(|| "target/demos/yoke-eq".into());
    let dry = signals::sung(RATE);
    // The same three bands: each on a core of its own, all on one,
    // and all on one of steel, pushed.
    let demos: [(&str, &[(usize, f64)]); 3] = [
        ("apart", &[(DRIVE, 70.0), (SHARE, 0.0)]),
        ("on-one-core", &[(DRIVE, 70.0), (SHARE, 100.0)]),
        (
            "on-one-steel-core-pushed",
            &[(DRIVE, 80.0), (SHARE, 100.0), (IRON, 100.0), (GAIN_IN, 9.0)],
        ),
    ];

    for (name, settings) in demos {
        let mut runner = Runner::<YokeEq>::new(RATE, 512);
        for &(index, plain) in settings {
            runner.params[index] = YokeEq::PARAMS[index].normalized(plain);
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
