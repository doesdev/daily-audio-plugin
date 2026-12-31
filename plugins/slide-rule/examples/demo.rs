//! Renders the demos someone listens to before trusting the tests:
//! `cargo run -p slide-rule --example slide-rule-demo -- OUT_DIR` writes one WAV a
//! setting worth hearing, each the dry signal then the same through
//! the plugin.

use kit::{Plugin, Runner};
use kit_test::{signals, wav};
use slide_rule::{CORE, GAIN_IN, HIGH, HIGH_AT, LOW, LOW_AT, OUTPUT, SlideRule};
use std::path::PathBuf;

const RATE: f32 = 48_000.0;

fn main() -> std::io::Result<()> {
    let out = std::env::args()
        .nth(1)
        .unwrap_or_else(|| "target/demos/slide-rule".into());
    let dry = signals::sung(RATE);
    // Both ends up as it was used; the low coil on steel, worked hard;
    // and the high pair on nickel past where they give way.
    let demos: [(&str, &[(usize, f64)]); 3] = [
        ("both-ends-up", &[(LOW, 6.0), (HIGH, 6.0), (HIGH_AT, 3.0)]),
        (
            "low-on-steel",
            &[
                (LOW, 10.0),
                (LOW_AT, 1.0),
                (CORE, 2.0),
                (GAIN_IN, 12.0),
                (OUTPUT, -12.0),
            ],
        ),
        (
            "high-on-nickel",
            &[
                (HIGH, 12.0),
                (HIGH_AT, 0.0),
                (CORE, 1.0),
                (GAIN_IN, 21.0),
                (OUTPUT, -21.0),
            ],
        ),
    ];

    for (name, settings) in demos {
        let mut runner = Runner::<SlideRule>::new(RATE, 512);
        for &(index, plain) in settings {
            runner.params[index] = SlideRule::PARAMS[index].normalized(plain);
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
