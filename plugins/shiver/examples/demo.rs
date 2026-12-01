//! Renders the demos someone listens to before trusting the tests:
//! `cargo run -p shiver --example shiver-demo -- OUT_DIR` writes one
//! WAV a setting worth hearing, each the dry sound then the same
//! through the plugin.
//!
//! The sound is made to show what Shiver is for: a held chord with a
//! snare-like hit on two and four, and a sung line over it. The hits
//! shake the grid wire, so the chord and the voice shimmer after each
//! one and settle as the wire rings down; the voice's own brighter
//! notes shake it too.

use kit::{Plugin, Runner};
use kit_test::{signals, wav};
use shiver::{PING, PITCH, RING, SHAKE, SPREAD, SWAY, Shiver};
use std::f32::consts::TAU;
use std::path::PathBuf;

const RATE: f32 = 48_000.0;

// Four bars of a chord at 90 beats a minute, a hit on two and four,
// and the kit's sung phrase laid over the first eight seconds.
fn source() -> Vec<Vec<f32>> {
    let beat = (RATE * 60.0 / 90.0) as usize;
    let length = beat * 16;
    let chord = [110.0, 164.8, 220.0, 277.2];
    let voice = signals::sung(RATE);
    let mut seed = 0x1234_5678u32;
    let mut noise = move || {
        seed ^= seed << 13;
        seed ^= seed >> 17;
        seed ^= seed << 5;
        seed as f32 / u32::MAX as f32 * 2.0 - 1.0
    };
    let mono: Vec<f32> = (0..length)
        .map(|n| {
            let t = n as f32 / RATE;
            let in_beat = n % beat;
            let which = n / beat;
            // The chord: each note a little sawtooth, struck each bar.
            let since = (n % (beat * 4)) as f32 / RATE;
            let swell = (since / 0.01).min(1.0) * (-since * 0.6).exp();
            let chord: f32 = chord
                .iter()
                .map(|hz| {
                    let p = (hz * t).fract();
                    (0.5 - p) * 0.08
                })
                .sum::<f32>()
                * swell;
            // The hit, on two and four: a burst of noise, falling fast.
            let hit = if which % 2 == 1 && in_beat < (RATE * 0.12) as usize {
                let s = in_beat as f32 / RATE;
                noise() * 0.45 * (-s * 40.0).exp()
                    + (TAU * 190.0 * s).sin() * 0.2 * (-s * 30.0).exp()
            } else {
                0.0
            };
            let sung = voice.get(n).copied().unwrap_or(0.0) * 0.6;
            chord + hit + sung
        })
        .collect();
    vec![mono.clone(), mono]
}

fn main() -> std::io::Result<()> {
    let out = std::env::args()
        .nth(1)
        .unwrap_or_else(|| "target/demos/shiver".into());
    let dry = source();
    let demos: [(&str, &[(usize, f64)]); 5] = [
        ("the-hits-shake-the-valve", &[]),
        (
            "a-loose-wire",
            &[(SWAY, 100.0), (SHAKE, 70.0), (RING, 1.2), (PING, 20.0)],
        ),
        (
            "a-low-wire-wide-apart",
            &[(PITCH, 900.0), (SPREAD, 100.0), (SWAY, 80.0)],
        ),
        ("on-the-edge", &[(SHAKE, 70.0), (PING, 55.0), (RING, 0.6)]),
        ("howling", &[(SHAKE, 100.0), (PING, 70.0), (SWAY, 30.0)]),
    ];

    for (name, settings) in demos {
        let mut runner = Runner::<Shiver>::new(RATE, 512);
        for &(index, plain) in settings {
            runner.params[index] = Shiver::PARAMS[index].normalized(plain);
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
