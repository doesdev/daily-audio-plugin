//! Renders the demos someone listens to before trusting the tests:
//! `cargo run -p elbow-room --example elbow-room-demo -- OUT_DIR`
//! writes one WAV a setting worth hearing, each the dry sound then the
//! same through the plugin.
//!
//! The sound is an organ of five harmonics playing chords that turn
//! sweet and sour by turns: a major chord, a cluster, a fifth, a minor
//! second, a seventh with a ninth flattened, and back home. Listen on
//! two speakers or headphones: with one width throughout, every chord
//! would stand as wide as every other; here the sour ones open out and
//! the sweet ones come back in, and summed to mono each demo is the
//! dry sound again.

use elbow_room::{ElbowRoom, FALL, KEY, RISE, ROUGH, SMOOTH};
use kit::{Plugin, Runner};
use kit_test::wav;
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
        .unwrap_or_else(|| "target/demos/elbow-room".into());
    let dry = progression();
    let demos: [(&str, &[(usize, f64)]); 4] = [
        ("sour-chords-open-out", &[]),
        ("sweet-chords-wide", &[(SMOOTH, 70.0), (ROUGH, 10.0)]),
        (
            "all-as-wide-for-comparison",
            &[(SMOOTH, 60.0), (ROUGH, 60.0)],
        ),
        (
            "quick-to-open",
            &[(RISE, 10.0), (FALL, 150.0), (ROUGH, 100.0)],
        ),
    ];

    for (name, settings) in demos {
        let mut runner = Runner::<ElbowRoom>::new(RATE, 512);
        runner.params[KEY] = 0.0;
        for &(index, plain) in settings {
            runner.params[index] = ElbowRoom::PARAMS[index].normalized(plain);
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
