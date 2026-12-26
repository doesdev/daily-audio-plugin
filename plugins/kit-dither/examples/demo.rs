//! Renders the demos someone listens to before trusting the tests:
//! `cargo run -p kit-dither --example kit-dither-demo -- OUT_DIR`
//! writes one WAV a setting worth hearing, each the made mix as it came
//! and then the same through the plugin.

use kit::{Plugin, Runner};
use kit_dither::{DITHER, HEAR, HEAR_HISS, KitDither, SHAPE};
use kit_test::{signals, wav};
use std::path::PathBuf;

const RATE: f32 = 48_000.0;

fn main() -> std::io::Result<()> {
    let out = std::env::args()
        .nth(1)
        .unwrap_or_else(|| "target/demos/kit-dither".into());
    // Quiet, so that turned up what 16 bits do to it can be heard.
    let dry: Vec<f32> = signals::made_mix(RATE, 8.0)
        .into_iter()
        .map(|v| v * 0.003)
        .collect();
    let to_16 = [(DITHER, 5.0)];
    let demos: [(&str, &[(usize, f64)]); 4] = [
        ("strong", &[(SHAPE, 2.0)]),
        ("gentle", &[(SHAPE, 1.0)]),
        ("flat", &[(SHAPE, 0.0)]),
        ("the-hiss-alone", &[(HEAR, HEAR_HISS as f64)]),
    ];

    for (name, settings) in demos {
        let mut runner = Runner::<KitDither>::new(RATE, 512);
        for &(index, plain) in to_16.iter().chain(settings) {
            runner.params[index] = KitDither::PARAMS[index].normalized(plain);
        }
        runner.settle();
        let wet = runner.render(&[dry.clone(), dry.clone()], dry.len(), 512);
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
