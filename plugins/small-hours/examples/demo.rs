//! Renders the demos someone listens to before trusting the tests:
//! `cargo run -p small-hours --example small-hours-demo -- OUT_DIR` writes
//! one WAV a setting worth hearing, each the dry signal then the same
//! through the plugin: a voice played quietly and then loud.

use kit::{Plugin, Runner};
use kit_test::{signals, wav};
use small_hours::{DRIVE, IRON, SmallHours, TOP};
use std::path::PathBuf;

const RATE: f32 = 48_000.0;

fn main() -> std::io::Result<()> {
    let out = std::env::args()
        .nth(1)
        .unwrap_or_else(|| "target/demos/small-hours".into());
    // The same voice at a tenth of the level and then at all of it.
    let voice = signals::sung(RATE);
    let dry: Vec<f32> = voice
        .iter()
        .map(|x| x * 0.1)
        .chain(voice.iter().copied())
        .collect();
    let demos: [(&str, &[(usize, f64)]); 4] = [
        ("as-it-starts", &[]),
        ("no-drive-two-plain-shelves", &[(DRIVE, 0.0)]),
        ("pushed-on-steel", &[(DRIVE, 95.0), (IRON, 100.0)]),
        ("bass-only", &[(TOP, 0.0)]),
    ];

    for (name, settings) in demos {
        let mut runner = Runner::<SmallHours>::new(RATE, 512);
        for &(index, plain) in settings {
            runner.params[index] = SmallHours::PARAMS[index].normalized(plain);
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
