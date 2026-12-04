//! A meter makes no sound to listen to, so this renders nothing to
//! hear: `cargo run -p kit-meters --example kit-meters-demo -- OUT_DIR`
//! writes the voice the other demos use, as it came out of the meter
//! (which is as it went in), and prints what the meter read.

use kit::Runner;
use kit_meters::{INTEGRATED, KitMeters, LOUDEST, QUIETEST};
use kit_test::{signals, wav};
use std::path::PathBuf;

const RATE: f32 = 48_000.0;

fn main() -> std::io::Result<()> {
    let out = std::env::args()
        .nth(1)
        .unwrap_or_else(|| "target/demos/kit-meters".into());
    let dry = signals::sung(RATE);
    let mut runner = Runner::<KitMeters>::new(RATE, 512);
    let through = runner.render(std::slice::from_ref(&dry), dry.len(), 512);
    let read = QUIETEST + runner.meters()[INTEGRATED] as f32 * (LOUDEST - QUIETEST);
    let file = PathBuf::from(&out).join("unchanged.wav");
    wav::write(&file, RATE as u32, &through)?;
    println!("{}", file.display());
    println!("integrated: {read:.1} LUFS");
    Ok(())
}
