//! Renders the demos someone listens to before trusting the tests:
//! `cargo run -p bifilar --example bifilar-demo -- OUT_DIR` writes one WAV a
//! setting worth hearing, each the dry signal then the same through
//! the plugin: a voice in the middle with noise on the sides.

use bifilar::{Bifilar, DRIVE, IRON, ON, SHARE};
use kit::{Plugin, Runner};
use kit_test::{signals, wav};
use std::path::PathBuf;

const RATE: f32 = 48_000.0;

fn main() -> std::io::Result<()> {
    let out = std::env::args()
        .nth(1)
        .unwrap_or_else(|| "target/demos/bifilar".into());
    let mid = signals::sung(RATE);
    let mut hiss = signals::noise(7);
    let side: Vec<f32> = (0..mid.len()).map(|_| hiss() * 0.15).collect();
    let (left, right): (Vec<f32>, Vec<f32>) = mid
        .iter()
        .zip(&side)
        .map(|(m, s)| kit_dsp::decode(*m, *s))
        .unzip();
    let demos: [(&str, &[(usize, f64)]); 4] = [
        ("as-it-starts", &[]),
        ("each-on-a-core-of-its-own", &[(SHARE, 0.0)]),
        ("pushed", &[(DRIVE, 95.0)]),
        ("only-the-sides-band-on-steel", &[(ON, 0.0), (IRON, 100.0)]),
    ];

    for (name, settings) in demos {
        let mut runner = Runner::<Bifilar>::new(RATE, 512);
        for &(index, plain) in settings {
            runner.params[index] = Bifilar::PARAMS[index].normalized(plain);
        }
        let dry = [left.clone(), right.clone()];
        let wet = runner.render(&dry, left.len(), 512);
        let both: Vec<Vec<f32>> = wet
            .iter()
            .zip(&dry)
            .map(|(ch, dry)| dry.iter().chain(ch).copied().collect())
            .collect();
        let file = PathBuf::from(&out).join(format!("{name}.wav"));
        wav::write(&file, RATE as u32, &both)?;
        println!("{}", file.display());
    }
    Ok(())
}
