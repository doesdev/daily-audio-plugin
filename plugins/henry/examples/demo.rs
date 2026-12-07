//! Renders the demos someone listens to before trusting the tests:
//! `cargo run -p henry --example henry-demo -- OUT_DIR` writes one WAV a
//! setting worth hearing, each the dry signal then the same through
//! the plugin.

use henry::{DRIVE, GAIN_IN, Henry, IRON, Q, REST, UPPER};
use kit::{Plugin, Runner};
use kit_test::{signals, wav};
use std::path::PathBuf;

const RATE: f32 = 48_000.0;

fn main() -> std::io::Result<()> {
    let out = std::env::args()
        .nth(1)
        .unwrap_or_else(|| "target/demos/henry".into());
    let dry = signals::sung(RATE);
    // As it starts; with no drive, where nothing moves, to hear the
    // difference; one peak; on steel; and pushed, low and narrow.
    let demos: [(&str, &[(usize, f64)]); 5] = [
        ("as-it-starts", &[]),
        ("no-drive-nothing-moves", &[(DRIVE, 0.0)]),
        ("one-peak", &[(UPPER, 0.0)]),
        ("on-steel", &[(IRON, 100.0)]),
        (
            "low-narrow-and-pushed",
            &[(REST, 280.0), (Q, 8.0), (DRIVE, 90.0), (GAIN_IN, 6.0)],
        ),
    ];

    for (name, settings) in demos {
        let mut runner = Runner::<Henry>::new(RATE, 512);
        for &(index, plain) in settings {
            runner.params[index] = Henry::PARAMS[index].normalized(plain);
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
