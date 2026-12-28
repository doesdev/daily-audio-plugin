//! Renders the demos someone listens to before trusting the tests:
//! `cargo run -p sore-spot --example sore-spot-demo -- OUT_DIR` writes
//! one WAV a setting worth hearing, each the dry sound then the same
//! through the plugin.
//!
//! The sound is an organ in three registers, a bass, chords and a high
//! line, and the rub moves between them: first the bass leans a whole
//! tone against its root under clean chords and a clean high note; then
//! the bass is clean and the chords are a cluster; then the high line
//! is two voices a little apart; then everything agrees. Pushed the
//! same throughout, every register would be as gritty as every other;
//! here only the register that rubs bites, and in the third part the
//! bass and chords are as clean as at the end.

use kit::{Plugin, Runner};
use kit_test::wav;
use sore_spot::{FALL, KEY, RISE, ROUGH, SMOOTH, SoreSpot};
use std::path::PathBuf;

const RATE: f32 = 48_000.0;

// MIDI note to Hz.
fn hz(note: f32) -> f32 {
    440.0 * 2f32.powf((note - 69.0) / 12.0)
}

// Organ notes for `secs`, `harmonics` each, with a short fade at each
// end.
fn notes(notes: &[f32], harmonics: usize, level: f32, secs: f32) -> Vec<f32> {
    let n = (secs * RATE) as usize;
    let fade = (0.01 * RATE) as usize;
    (0..n)
        .map(|i| {
            let t = i as f64 / RATE as f64;
            let edge = (i.min(n - 1 - i) as f32 / fade as f32).min(1.0);
            let sum: f64 = notes
                .iter()
                .flat_map(|note| {
                    (1..=harmonics).map(move |k| {
                        (std::f64::consts::TAU * hz(*note) as f64 * k as f64 * t).sin() / k as f64
                    })
                })
                .sum();
            level * edge * sum as f32
        })
        .collect()
}

fn mixed(parts: &[Vec<f32>]) -> Vec<f32> {
    (0..parts[0].len())
        .map(|i| parts.iter().map(|p| p[i]).sum())
        .collect()
}

fn piece() -> Vec<f32> {
    // Bass, chord and high line in each part.
    let parts: [(&[f32], &[f32], &[f32]); 4] = [
        (&[33.0, 35.0], &[57.0, 64.0, 69.0], &[105.0]),
        (&[33.0], &[60.0, 61.0, 62.0, 63.0], &[105.0]),
        (&[33.0], &[57.0, 64.0, 69.0], &[105.0, 105.4]),
        (&[33.0], &[57.0, 61.0, 64.0, 69.0], &[105.0]),
    ];
    parts
        .iter()
        .flat_map(|(bass, chord, high)| {
            mixed(&[
                notes(bass, 4, 0.18, 2.5),
                notes(chord, 5, 0.08, 2.5),
                notes(high, 2, 0.08, 2.5),
            ])
        })
        .collect()
}

fn main() -> std::io::Result<()> {
    let out = std::env::args()
        .nth(1)
        .unwrap_or_else(|| "target/demos/sore-spot".into());
    let dry = piece();
    let demos: [(&str, &[(usize, f64)]); 4] = [
        ("only-where-it-rubs", &[]),
        (
            "every-band-pushed-alike-for-comparison",
            &[(SMOOTH, 15.0), (ROUGH, 15.0)],
        ),
        ("sweet-bands-bloom", &[(SMOOTH, 15.0), (ROUGH, -6.0)]),
        ("quick-to-bite", &[(RISE, 5.0), (FALL, 60.0), (ROUGH, 20.0)]),
    ];

    for (name, settings) in demos {
        let mut runner = Runner::<SoreSpot>::new(RATE, 512);
        runner.params[KEY] = 0.0;
        for &(index, plain) in settings {
            runner.params[index] = SoreSpot::PARAMS[index].normalized(plain);
        }
        runner.settle();
        let late = runner.latency() as usize;
        let padded: Vec<f32> = dry.iter().copied().chain(vec![0.0; late]).collect();
        let wet = runner.render(&[padded.clone(), padded.clone()], padded.len(), 512);
        let both: Vec<Vec<f32>> = wet
            .iter()
            .map(|ch| dry.iter().chain(&ch[late..]).copied().collect())
            .collect();
        let file = PathBuf::from(&out).join(format!("{name}.wav"));
        wav::write(&file, RATE as u32, &both)?;
        println!("{}", file.display());
    }
    Ok(())
}
