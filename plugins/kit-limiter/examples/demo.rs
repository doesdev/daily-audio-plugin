//! Renders the demos someone listens to before trusting the tests:
//! `cargo run -p kit-limiter --example kit-limiter-demo -- OUT_DIR`
//! writes one WAV a setting worth hearing, each the made mix as it came
//! and then the same through the plugin.

use kit::{Plugin, Runner};
use kit_limiter::{CATCH, GAIN_IN, HEAR, HEAR_TAKEN, HOLD, KitLimiter, OUTPUT, PUSH, RIDE};
use kit_test::{signals, wav};
use std::path::PathBuf;

const RATE: f32 = 48_000.0;

fn main() -> std::io::Result<()> {
    let out = std::env::args()
        .nth(1)
        .unwrap_or_else(|| "target/demos/kit-limiter".into());
    let dry = signals::made_mix(RATE, 8.0);
    let loud = [
        (PUSH, 4.1),
        (PUSH + 1, -0.5),
        (PUSH + 2, 2.2),
        (OUTPUT, -1.0),
        (GAIN_IN, 9.0),
    ];
    let demos: [(&str, &[(usize, f64)]); 5] = [
        ("driven-9-db", &[]),
        ("ridden-hard", &[(RIDE, 100.0)]),
        ("the-balance-held", &[(HOLD, 100.0)]),
        ("nothing-caught", &[(CATCH, 0.0), (GAIN_IN, 3.0)]),
        ("what-is-taken", &[(HEAR, HEAR_TAKEN as f64)]),
    ];

    for (name, settings) in demos {
        let mut runner = Runner::<KitLimiter>::new(RATE, 512);
        for &(index, plain) in loud.iter().chain(settings) {
            runner.params[index] = KitLimiter::PARAMS[index].normalized(plain);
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
