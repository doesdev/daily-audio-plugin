//! Renders the demos someone listens to before trusting the tests:
//! `cargo run -p at-odds --example at-odds-demo -- OUT_DIR` writes one
//! WAV a setting worth hearing, each the dry sound then the same
//! through the plugin. Listen on headphones or two speakers: which
//! partials leave the middle, and to which side, is the effect.
//!
//! The sounds are mono going in: an organ that plays a sweet chord,
//! then a cluster, then a minor second, then the sweet chord again,
//! so the rub comes and goes; and two voices of one note a little out
//! of tune with each other, whose upper partials rub where the lower
//! do not.

use at_odds::{APART, AtOdds, FALL, FROM, RISE, TO};
use kit::{Plugin, Runner};
use kit_test::wav;
use std::path::PathBuf;

const RATE: f32 = 48_000.0;

// A demo: its name, the sound going in, and the settings it is heard at.
type Demo<'a> = (&'a str, &'a [f32], &'a [(usize, f64)]);

fn hz(note: f64) -> f64 {
    440.0 * 2f64.powf((note - 69.0) / 12.0)
}

// One note of many harmonics from `from` seconds, added to `out`:
// harmonic k is `1 / k` as loud.
fn note(out: &mut [f32], at: f64, from: f64, secs: f64, loud: f64) {
    let start = (from * RATE as f64) as usize;
    let n = (secs * RATE as f64) as usize;
    let most = ((6000.0 / at) as usize).min(16);
    for k in 1..=most {
        let turn = std::f64::consts::TAU * at * k as f64 / RATE as f64;
        // Each begins somewhere of its own in its turn.
        let begin = (k as f64 * at * 0.618).fract() * std::f64::consts::TAU;
        for i in 0..n.min(out.len().saturating_sub(start)) {
            let t = i as f64 / RATE as f64;
            let edge = (t / 0.04).min(1.0) * ((secs - t) / 0.2).clamp(0.0, 1.0);
            let x = loud / k as f64 * edge * (turn * i as f64 + begin).sin();
            out[start + i] += x as f32;
        }
    }
}

// A sweet chord, a cluster, a minor second and the sweet chord again,
// four seconds each.
const CHORDS: [&[f64]; 4] = [
    &[60.0, 64.0, 67.0, 72.0],
    &[60.0, 61.0, 62.0, 63.0, 64.0],
    &[64.0, 65.0],
    &[60.0, 64.0, 67.0, 72.0],
];

fn organ() -> Vec<f32> {
    let mut out = vec![0.0; (RATE * 17.0) as usize];
    for (c, chord) in CHORDS.iter().enumerate() {
        for key in chord.iter() {
            note(&mut out, hz(*key), c as f64 * 4.0, 4.1, 0.05);
        }
    }
    out
}

// Two voices of A3, one 12 cents over the other: their low partials
// beat slowly and hardly rub, and their upper ones rub.
fn unison() -> Vec<f32> {
    let mut out = vec![0.0; (RATE * 10.0) as usize];
    note(&mut out, hz(57.0), 0.0, 10.0, 0.12);
    note(&mut out, hz(57.12), 0.0, 10.0, 0.12);
    out
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let out = std::env::args()
        .nth(1)
        .unwrap_or_else(|| "target/demos/at-odds".to_string());
    std::fs::create_dir_all(&out)?;
    let (organ, unison) = (organ(), unison());
    let demos: [Demo; 5] = [
        ("organ-at-the-defaults", &organ, &[]),
        (
            "organ-all-the-way-apart",
            &organ,
            &[(APART, 100.0), (FROM, 5.0), (TO, 35.0)],
        ),
        (
            "organ-slow-to-part-and-slower-back",
            &organ,
            &[(APART, 100.0), (RISE, 600.0), (FALL, 2500.0)],
        ),
        (
            "two-voices-out-of-tune",
            &unison,
            &[(APART, 100.0), (FROM, 5.0), (TO, 40.0)],
        ),
        ("all-the-same-for-comparison", &organ, &[(APART, 0.0)]),
    ];

    for (name, dry, settings) in demos {
        let mut runner = Runner::<AtOdds>::new(RATE, 512);
        for &(index, plain) in settings {
            runner.params[index] = AtOdds::PARAMS[index].normalized(plain);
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
