//! A send makes no sound where it is, so there is nothing of its own to
//! hear: `cargo run -p kit-send --example kit-send-demo -- OUT_DIR`
//! writes the voice the other demos use as it goes on from Kit Send,
//! which is as it came.

use kit::Runner;
use kit_send::KitSend;
use kit_test::{signals, wav};
use std::path::PathBuf;

const RATE: f32 = 48_000.0;

fn main() -> std::io::Result<()> {
    let out = std::env::args()
        .nth(1)
        .unwrap_or_else(|| "target/demos/kit-send".into());
    let dry = signals::sung(RATE);
    let mut runner = Runner::<KitSend>::new(RATE, 512);
    let through = runner.render(std::slice::from_ref(&dry), dry.len(), 512);
    let file = PathBuf::from(&out).join("unchanged.wav");
    wav::write(&file, RATE as u32, &through)?;
    println!("{}", file.display());
    Ok(())
}
