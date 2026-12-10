//! Renders the demos someone listens to before trusting the tests:
//! `cargo run -p lamina --example lamina-demo -- OUT_DIR` writes one
//! WAV a setting worth hearing, each the dry sound then the same
//! through the plugin.
//!
//! The sound is made to show what Lamina is for: a bass line that
//! swells from quiet to loud and back, with a hi-hat over it as loud
//! as the bass at its loudest. The iron sings at twice each bass note
//! once the swell fills the core, rattles only on the loudest bars,
//! and leaves the hat alone.

use kit::{Plugin, Runner};
use kit_test::wav;
use lamina::{ALONE, DECAY, IRON_DRIVE, IRON_MATERIAL, LOOSE, Lamina, MIX, SING, STACK};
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
        .unwrap_or_else(|| "target/demos/lamina".into());
    let dry = source();
    let demos: [(&str, &[(usize, f64)]); 5] = [
        ("the-bass-sings-the-hat-does-not", &[]),
        (
            "the-iron-alone",
            &[(ALONE, 1.0), (MIX, 100.0), (SING, 70.0)],
        ),
        (
            "tight-plates-a-clean-hum",
            &[(LOOSE, 0.0), (SING, 60.0), (STACK, 240.0), (DECAY, 400.0)],
        ),
        (
            "loose-plates-on-the-loud-bars",
            &[(LOOSE, 80.0), (SING, 55.0), (IRON_DRIVE, 80.0)],
        ),
        (
            "steel-full-and-ringing",
            &[
                (IRON_MATERIAL, 100.0),
                (IRON_DRIVE, 100.0),
                (STACK, 1200.0),
                (DECAY, 600.0),
                (SING, 50.0),
            ],
        ),
    ];

    for (name, settings) in demos {
        let mut runner = Runner::<Lamina>::new(RATE, 512);
        for &(index, plain) in settings {
            runner.params[index] = Lamina::PARAMS[index].normalized(plain);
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
