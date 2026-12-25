//! Kit Introspect makes no sound to listen to, so this renders nothing
//! to hear: `cargo run -p kit-introspect --example kit-introspect-demo
//! -- OUT_DIR` writes the voice the other demos use as it came out,
//! which is as it went in.

use kit::Runner;
use kit_introspect::KitIntrospect;
use kit_test::{signals, wav};
use std::path::PathBuf;

const RATE: f32 = 48_000.0;

fn main() -> std::io::Result<()> {
    let out = std::env::args()
        .nth(1)
        .unwrap_or_else(|| "target/demos/kit-introspect".into());
    let dry = signals::sung(RATE);
    let mut runner = Runner::<KitIntrospect>::new(RATE, 512);
    let through = runner.render(std::slice::from_ref(&dry), dry.len(), 512);
    let file = PathBuf::from(&out).join("unchanged.wav");
    wav::write(&file, RATE as u32, &through)?;
    println!("{}", file.display());
    Ok(())
}
