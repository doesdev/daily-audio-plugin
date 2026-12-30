//! Renders the demos someone listens to before trusting the tests:
//! `cargo run -p kit-eq --example kit-eq-demo -- OUT_DIR` writes one WAV a
//! setting worth hearing, each the dry signal then the same through
//! the plugin.

use kit::{EQ_BAND_SETTINGS, EQ_GAIN, EQ_HZ, EQ_ON, EQ_Q, EQ_SHAPE, EQ_SLOPE};
use kit::{Plugin, Runner};
use kit_eq::{BANDS, KitEq, LENGTH, PHASE};
use kit_test::{signals, wav};
use std::path::PathBuf;

const RATE: f32 = 48_000.0;

// One setting of band `n`, from 0.
const fn of(n: usize, field: usize) -> usize {
    BANDS + n * EQ_BAND_SETTINGS + field
}

fn main() -> std::io::Result<()> {
    let out = std::env::args()
        .nth(1)
        .unwrap_or_else(|| "target/demos/kit-eq".into());
    let dry = signals::sung(RATE);
    // A low cut and a lift of air; a narrow cut in the middle; and
    // the first again in linear phase, which is 85 ms late.
    let air: [(usize, f64); 8] = [
        (of(0, EQ_ON), 1.0),
        (of(0, EQ_SHAPE), 3.0),
        (of(0, EQ_HZ), 120.0),
        (of(0, EQ_SLOPE), 18.0),
        (of(1, EQ_ON), 1.0),
        (of(1, EQ_SHAPE), 2.0),
        (of(1, EQ_HZ), 8000.0),
        (of(1, EQ_GAIN), 6.0),
    ];
    let notch: [(usize, f64); 4] = [
        (of(0, EQ_ON), 1.0),
        (of(0, EQ_HZ), 700.0),
        (of(0, EQ_GAIN), -12.0),
        (of(0, EQ_Q), 6.0),
    ];
    let linear: Vec<(usize, f64)> = air
        .iter()
        .copied()
        .chain([(PHASE, 1.0), (LENGTH, 1.0)])
        .collect();
    let demos: [(&str, &[(usize, f64)]); 3] = [
        ("low-cut-and-air", &air),
        ("a-narrow-cut", &notch),
        ("low-cut-and-air-linear", &linear),
    ];

    for (name, settings) in demos {
        let mut runner = Runner::<KitEq>::new(RATE, 512);
        for &(index, plain) in settings {
            runner.params[index] = KitEq::PARAMS[index].normalized(plain);
        }
        runner.settle();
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
