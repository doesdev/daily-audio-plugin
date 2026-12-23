//! Renders the demos someone listens to before trusting the tests:
//! `cargo run -p rough-patch --example rough-patch-demo -- OUT_DIR`
//! writes one WAV a setting worth hearing, each the dry sound then the
//! same through the plugin.
//!
//! The sound is an organ of five harmonics playing chords that turn
//! sweet and sour by turns: a major chord, a cluster, a fifth, a minor
//! second, a seventh with a ninth flattened, and back home. With the
//! valve pushed the same throughout, every chord would be as gritty as
//! every other; here the grit comes and goes with the harmony.

use kit::{Plugin, Runner};
use kit_test::wav;
use rough_patch::{FALL, KEY, RISE, ROUGH, RoughPatch, SMOOTH};
use std::path::PathBuf;

const RATE: f32 = 48_000.0;

// MIDI note to Hz.
fn hz(note: f32) -> f32 {
    440.0 * 2f32.powf((note - 69.0) / 12.0)
}

// One chord of organ notes for `secs`, with a short fade at each end.
fn chord(notes: &[f32], secs: f32) -> Vec<f32> {
    let n = (secs * RATE) as usize;
    let fade = (0.01 * RATE) as usize;
    (0..n)
        .map(|i| {
            let t = i as f32 / RATE;
            let edge = (i.min(n - 1 - i) as f32 / fade as f32).min(1.0);
            let sum: f32 = notes
                .iter()
                .flat_map(|note| {
                    (1..=5).map(move |k| {
                        (std::f32::consts::TAU * hz(*note) * k as f32 * t).sin() / k as f32
                    })
                })
                .sum();
            0.12 * edge * sum
        })
        .collect()
}

fn progression() -> Vec<f32> {
    let chords: [&[f32]; 6] = [
        &[60.0, 64.0, 67.0],
        &[60.0, 61.0, 62.0, 63.0],
        &[55.0, 62.0],
        &[64.0, 65.0],
        &[55.0, 59.0, 65.0, 68.0],
        &[60.0, 64.0, 67.0, 72.0],
    ];
    chords.iter().flat_map(|c| chord(c, 1.5)).collect()
}

fn main() -> std::io::Result<()> {
    let out = std::env::args()
        .nth(1)
        .unwrap_or_else(|| "target/demos/rough-patch".into());
    let dry = progression();
    let demos: [(&str, &[(usize, f64)]); 4] = [
        ("sour-notes-bite", &[]),
        ("sweet-chords-bloom", &[(SMOOTH, 15.0), (ROUGH, -6.0)]),
        (
            "all-the-same-for-comparison",
            &[(SMOOTH, 15.0), (ROUGH, 15.0)],
        ),
        ("quick-to-bite", &[(RISE, 5.0), (FALL, 60.0), (ROUGH, 20.0)]),
    ];

    for (name, settings) in demos {
        let mut runner = Runner::<RoughPatch>::new(RATE, 512);
        runner.params[KEY] = 0.0;
        for &(index, plain) in settings {
            runner.params[index] = RoughPatch::PARAMS[index].normalized(plain);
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
