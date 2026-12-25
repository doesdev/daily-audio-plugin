//! Renders the demos someone listens to before trusting the tests:
//! `cargo run -p brimful --example brimful-demo -- OUT_DIR` writes one
//! WAV a setting worth hearing, each the made mix as it came and then
//! the same through the plugin.

use brimful::{Brimful, GAIN_IN, HEAR, HEAR_TAKEN, HOLD, RIDE, ROUND};
use kit::{Plugin, Runner};
use kit_test::signals::made_mix;
use kit_test::wav;
use std::path::PathBuf;

const RATE: f32 = 48_000.0;

fn main() -> std::io::Result<()> {
    let out = std::env::args()
        .nth(1)
        .unwrap_or_else(|| "target/demos/brimful".into());
    let dry = made_mix(RATE, 8.0);
    let demos: [(&str, &[(usize, f64)]); 6] = [
        ("driven-6-db", &[(GAIN_IN, 6.0)]),
        ("driven-12-db", &[(GAIN_IN, 12.0)]),
        (
            "driven-12-db-ridden-hard",
            &[(GAIN_IN, 12.0), (RIDE, 90.0), (ROUND, 0.0)],
        ),
        ("driven-12-db-held", &[(GAIN_IN, 12.0), (HOLD, 100.0)]),
        (
            "driven-12-db-the-ceiling-alone",
            &[(GAIN_IN, 12.0), (RIDE, 0.0), (ROUND, 100.0)],
        ),
        (
            "driven-12-db-what-is-taken",
            &[(GAIN_IN, 12.0), (HEAR, HEAR_TAKEN as f64)],
        ),
    ];

    for (name, settings) in demos {
        let mut runner = Runner::<Brimful>::new(RATE, 512);
        for &(index, plain) in settings {
            runner.params[index] = Brimful::PARAMS[index].normalized(plain);
        }
        runner.settle();
        let input = vec![dry.clone(), dry.clone()];
        let wet = runner.render(&input, dry.len(), 512);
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
