//! Renders the demos someone listens to before trusting the tests:
//! `cargo run -p grit-iron --example grit-iron-demo -- OUT_DIR` writes
//! one WAV a setting worth hearing, each the dry sound then the same
//! through the plugin.
//!
//! The sound is made to show what Grit Iron is for: a bass line that
//! swells from quiet to loud and back, with a hi-hat over it as loud
//! as the bass at its loudest. The grit comes in only once the bass's
//! swing passes Pinning, rides each swing of it, and leaves the hat
//! alone.

use grit_iron::{ALONE, CRACKLE, GRAIN, GritIron, IRON_DRIVE, IRON_MATERIAL, MIX, PINNING, TONE};
use kit::{Plugin, Runner};
use kit_test::wav;
use std::path::PathBuf;

const RATE: f32 = 48_000.0;

// Eight bars of two seconds: a bass note a bar (a root and a little
// of its third harmonic) whose level swells up to the fifth bar and
// back, and a short hat on every eighth.
fn source() -> Vec<Vec<f32>> {
    let roots = [55.0, 55.0, 65.4, 49.0, 55.0, 73.4, 65.4, 55.0];
    let swell = [0.08, 0.15, 0.25, 0.35, 0.45, 0.35, 0.2, 0.1];
    let bar = (RATE * 2.0) as usize;
    let eighth = bar / 8;
    let mono: Vec<f32> = (0..bar * roots.len())
        .map(|n| {
            let (b, at) = (n / bar, n % bar);
            let t = at as f32 / RATE;
            let fade = (t / 0.05).min(1.0) * ((bar - at) as f32 / 2400.0).min(1.0);
            let p = std::f32::consts::TAU * roots[b] * t;
            let bass = (p.sin() + 0.2 * (3.0 * p).sin()) * swell[b] * fade;
            // The hat: a short burst of a high tone, the same each time.
            let since = (at % eighth) as f32 / RATE;
            let hat = 0.3 * (std::f32::consts::TAU * 7300.0 * since).sin() * (-since * 120.0).exp();
            bass + hat
        })
        .collect();
    vec![mono.clone(), mono]
}

fn main() -> std::io::Result<()> {
    let out = std::env::args()
        .nth(1)
        .unwrap_or_else(|| "target/demos/grit-iron".into());
    let dry = source();
    let demos: [(&str, &[(usize, f64)]); 5] = [
        ("the-bass-crackles-the-hat-does-not", &[]),
        (
            "the-grit-alone",
            &[(ALONE, 1.0), (MIX, 100.0), (CRACKLE, 60.0)],
        ),
        (
            "few-big-pops",
            &[(GRAIN, 100.0), (CRACKLE, 45.0), (TONE, 1500.0)],
        ),
        (
            "fine-fizz-on-steel",
            &[
                (GRAIN, 0.0),
                (CRACKLE, 55.0),
                (TONE, 7000.0),
                (IRON_MATERIAL, 100.0),
                (IRON_DRIVE, 70.0),
            ],
        ),
        ("only-the-loudest-bars", &[(PINNING, 0.8), (CRACKLE, 60.0)]),
    ];

    for (name, settings) in demos {
        let mut runner = Runner::<GritIron>::new(RATE, 512);
        for &(index, plain) in settings {
            runner.params[index] = GritIron::PARAMS[index].normalized(plain);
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
