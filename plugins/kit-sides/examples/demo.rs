//! Renders the demos someone listens to before trusting the tests:
//! `cargo run -p kit-sides --example kit-sides-demo -- OUT_DIR` writes one WAV a
//! setting worth hearing, each the dry signal then the same through
//! the plugin.

use kit::{Plugin, Runner};
use kit_sides::{BALANCE, GUARD, KitSides, LISTEN};
use kit_test::{signals, wav};
use std::path::PathBuf;

const RATE: f32 = 48_000.0;

fn main() -> std::io::Result<()> {
    let out = std::env::args()
        .nth(1)
        .unwrap_or_else(|| "target/demos/kit-sides".into());
    // A voice in the middle and a low tone on the left alone, so each
    // half has something of its own to be heard by.
    let voice = signals::sung(RATE);
    let low = signals::sine(RATE, voice.len() as f32 / RATE, 80.0, 0.3);
    let dry: Vec<Vec<f32>> = vec![
        voice.iter().zip(&low).map(|(v, l)| v * 0.6 + l).collect(),
        voice.iter().map(|v| v * 0.6).collect(),
    ];
    let demos: [(&str, &[(usize, f64)]); 4] = [
        ("the-middle-alone", &[(LISTEN, 1.0)]),
        ("the-sides-alone", &[(LISTEN, 2.0)]),
        ("narrowed", &[(BALANCE, -60.0)]),
        ("bass-kept-in-the-middle", &[(GUARD, 200.0)]),
    ];

    for (name, settings) in demos {
        let mut runner = Runner::<KitSides>::new(RATE, 512);
        for &(index, plain) in settings {
            runner.params[index] = KitSides::PARAMS[index].normalized(plain);
        }
        let wet = runner.render(&dry, dry[0].len(), 512);
        let both: Vec<Vec<f32>> = dry
            .iter()
            .zip(&wet)
            .map(|(dry, wet)| dry.iter().chain(wet).copied().collect())
            .collect();
        let file = PathBuf::from(&out).join(format!("{name}.wav"));
        wav::write(&file, RATE as u32, &both)?;
        println!("{}", file.display());
    }
    Ok(())
}
