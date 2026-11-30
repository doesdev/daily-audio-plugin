//! Renders the demos someone listens to before trusting the tests:
//! `cargo run -p lodestone --example lodestone-demo -- OUT_DIR` writes
//! one WAV a setting worth hearing, each the dry sound then the same
//! through the plugin.
//!
//! The sound is made to show what Lodestone is for: a low drum hit at
//! different strengths, sometimes pushed one way and sometimes the
//! other, each followed by a quiet bass note and a gap of silence. So
//! what each hit leaves is heard on the note after it, and the gaps
//! show the memory held.

use kit::{Plugin, Runner};
use kit_test::wav;
use lodestone::{HOLD, IRON_DRIVE, IRON_MATERIAL, Lodestone, MEMORY, WIPE};
use std::path::PathBuf;

const RATE: f32 = 48_000.0;

// One bar: a hit of `strength` swung `way` (1 or -1), then a bass note
// at `hz`, then silence.
fn bar(strength: f32, way: f32, hz: f32) -> Vec<f32> {
    let beat = (RATE * 1.0) as usize;
    let thump = (RATE * 0.03) as usize;
    let rest = (RATE * 0.35) as usize;
    (0..beat)
        .map(|n| {
            let t = n as f32 / RATE;
            // The drum: one swing that falls from 120 Hz, dying fast.
            let drum = if n < thump {
                let fall = 120.0 - 60.0 * n as f32 / thump as f32;
                let phase = std::f32::consts::TAU * fall * t;
                way * strength * phase.sin().max(0.0) * (-t * 90.0).exp()
            } else {
                0.0
            };
            // The bass note, quiet, faded in so it is not a hit itself,
            // and gone before the gap.
            let note = if n >= thump && n < beat - rest {
                let since = (n - thump) as f32 / RATE;
                let fade = (since / 0.08).min(1.0) * ((beat - rest - n) as f32 / 2400.0).min(1.0);
                let p = std::f32::consts::TAU * hz * t;
                (p.sin() + 0.2 * (3.0 * p).sin()) * 0.12 * fade
            } else {
                0.0
            };
            drum + note
        })
        .collect()
}

fn source() -> Vec<Vec<f32>> {
    let bars = [
        (0.95, 1.0, 55.0),
        (0.2, 1.0, 55.0),
        (0.95, -1.0, 65.4),
        (0.3, 1.0, 65.4),
        (0.0, 1.0, 49.0),
        (0.95, 1.0, 49.0),
        (0.0, 1.0, 55.0),
        (0.6, -1.0, 55.0),
    ];
    let mono: Vec<f32> = bars
        .iter()
        .flat_map(|&(strength, way, hz)| bar(strength, way, hz))
        .collect();
    vec![mono.clone(), mono]
}

fn main() -> std::io::Result<()> {
    let out = std::env::args()
        .nth(1)
        .unwrap_or_else(|| "target/demos/lodestone".into());
    let dry = source();
    let demos: [(&str, &[(usize, f64)]); 4] = [
        ("a-hard-hit-colours-the-next-note", &[(IRON_DRIVE, 70.0)]),
        (
            "kept-through-silence",
            &[
                (IRON_DRIVE, 70.0),
                (MEMORY, 100.0),
                (WIPE, 0.0),
                (HOLD, 60.0),
            ],
        ),
        (
            "wiped-as-it-rings",
            &[(IRON_DRIVE, 70.0), (MEMORY, 100.0), (WIPE, 90.0)],
        ),
        (
            "steel-remembers",
            &[(IRON_DRIVE, 60.0), (IRON_MATERIAL, 100.0), (MEMORY, 90.0)],
        ),
    ];

    for (name, settings) in demos {
        let mut runner = Runner::<Lodestone>::new(RATE, 512);
        for &(index, plain) in settings {
            runner.params[index] = Lodestone::PARAMS[index].normalized(plain);
        }
        let wet = runner.render(&dry, dry[0].len(), 512);
        let both: Vec<Vec<f32>> = wet
            .iter()
            .zip(&dry)
            .map(|(w, d)| d.iter().chain(w).copied().collect())
            .collect();
        let file = PathBuf::from(&out).join(format!("{name}.wav"));
        wav::write(&file, RATE as u32, &both)?;
        println!("{}", file.display());
    }
    Ok(())
}
