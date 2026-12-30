//! Renders the demos someone listens to before trusting the tests:
//! `cargo run -p party-line --example party-line-demo -- OUT_DIR` writes one WAV a
//! setting worth hearing, each the dry signal then the same through
//! the plugin.

use kit::{Plugin, Runner};
use kit_test::{signals, wav};
use party_line::{BAND, DRIVE, GAIN_IN, HZ, OUTPUT, PAD, PartyLine, SOURCE};
use std::path::PathBuf;

const RATE: f32 = 48_000.0;
const LOW: usize = BAND;
const MIDDLE: usize = BAND + 2;
const TOP: usize = BAND + 4;

fn main() -> std::io::Result<()> {
    let out = std::env::args()
        .nth(1)
        .unwrap_or_else(|| "target/demos/party-line".into());
    let dry = signals::sung(RATE);
    // Two lifts side by side, which come to little more than one; the
    // coils worked hard; and the whole module pushed through its mic
    // side with the pad in.
    let demos: [(&str, &[(usize, f64)]); 3] = [
        (
            "two-on-one-line",
            &[
                (LOW, 0.0),
                (MIDDLE, 12.0),
                (MIDDLE + HZ, 3.0),
                (TOP, 12.0),
                (TOP + HZ, 0.0),
            ],
        ),
        (
            "full-coils",
            &[(LOW, 10.0), (DRIVE, 90.0), (MIDDLE, -6.0), (TOP, 8.0)],
        ),
        (
            "mic-side-pushed",
            &[(SOURCE, 1.0), (PAD, 1.0), (GAIN_IN, 24.0), (OUTPUT, -3.0)],
        ),
    ];

    for (name, settings) in demos {
        let mut runner = Runner::<PartyLine>::new(RATE, 512);
        for &(index, plain) in settings {
            runner.params[index] = PartyLine::PARAMS[index].normalized(plain);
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
