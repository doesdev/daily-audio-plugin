//! Renders the demos someone listens to before trusting the tests:
//! `cargo run -p switchgear --example switchgear-demo -- OUT_DIR` writes
//! one WAV a setting worth hearing, each the dry sound then the same
//! through the plugin.
//!
//! The sound is made to show what Switchgear is for: drum hits of
//! different strengths, a run of them close together, each followed by
//! a quiet bass note and a gap of silence. So what each hit leans is
//! heard on the note after it, a run is heard leaning further than one,
//! and the gaps show how long the lean takes to settle away.

use kit::{Plugin, Runner};
use kit_test::wav;
use std::path::PathBuf;
use switchgear::{INRUSH, IRON_DRIVE, SETTLE, Switchgear};

const RATE: f32 = 48_000.0;

// One bar: a hit of `strength`, then a bass note at `hz`, then silence.
fn bar(strength: f32, hz: f32) -> Vec<f32> {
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
                strength * phase.sin().max(0.0) * (-t * 90.0).exp()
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

// A run: `count` hits a heartbeat apart, then a bass note to hear the
// lean they add up to on.
fn run(count: usize, hz: f32) -> Vec<f32> {
    let beat = (RATE * 1.4) as usize;
    let gap = (RATE * 0.18) as usize;
    let thump = (RATE * 0.03) as usize;
    let start = (count - 1) * gap;
    let rest = (RATE * 0.3) as usize;
    (0..beat)
        .map(|n| {
            let t = n as f32 / RATE;
            // The hits: the same swing, each where its beat falls.
            let mut drum = 0.0;
            for k in 0..count {
                let at = k * gap;
                if n >= at && n < at + thump {
                    let within = (n - at) as f32;
                    let phase = std::f32::consts::TAU * 100.0 * within / RATE;
                    drum += 0.9 * phase.sin().max(0.0) * (-within / RATE * 90.0).exp();
                }
            }
            // The note after them, quiet and faded in.
            let note = if n >= start + thump && n < beat - rest {
                let since = (n - start - thump) as f32 / RATE;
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
    let mono: Vec<f32> = bar(0.95, 55.0)
        .iter()
        .chain(&bar(0.2, 55.0))
        .chain(&run(4, 65.4))
        .chain(&bar(0.95, 49.0))
        .chain(&bar(0.0, 49.0))
        .copied()
        .collect();
    vec![mono.clone(), mono]
}

fn main() -> std::io::Result<()> {
    let out = std::env::args()
        .nth(1)
        .unwrap_or_else(|| "target/demos/switchgear".into());
    let dry = source();
    let demos: [(&str, &[(usize, f64)]); 4] = [
        (
            "a-hit-swings-the-core",
            &[(INRUSH, 100.0), (SETTLE, 2000.0)],
        ),
        (
            "a-short-settle-snaps-back",
            &[(INRUSH, 100.0), (SETTLE, 50.0)],
        ),
        (
            "a-long-settle-carries",
            &[(INRUSH, 100.0), (SETTLE, 4000.0)],
        ),
        (
            "the-core-driven-hard",
            &[(INRUSH, 100.0), (SETTLE, 2000.0), (IRON_DRIVE, 90.0)],
        ),
    ];

    for (name, settings) in demos {
        let mut runner = Runner::<Switchgear>::new(RATE, 512);
        for &(index, plain) in settings {
            runner.params[index] = Switchgear::PARAMS[index].normalized(plain);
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
