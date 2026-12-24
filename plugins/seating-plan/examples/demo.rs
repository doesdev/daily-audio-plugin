//! Renders the demos someone listens to before trusting the tests:
//! `cargo run -p seating-plan --example seating-plan-demo -- OUT_DIR`
//! writes one WAV a setting worth hearing, each the dry sound then
//! the same through the plugin. Listen on headphones or two
//! speakers: where each note is, is the effect.
//!
//! The sounds are mono going in: an organ's held chords, which open
//! into the field and walk when the chord changes, and a harp's
//! chords struck as arpeggios, each note sitting down as it comes.

use kit::{Plugin, Runner};
use kit_test::wav;
use seating_plan::{FROM_THE_MIDDLE, GLIDE, HIGH_TO_LOW, LOW_TO_HIGH, ORDER, SPREAD, SeatingPlan};
use std::path::PathBuf;

const RATE: f32 = 48_000.0;

// A demo: its name, the sound going in, and the settings it is heard at.
type Demo<'a> = (&'a str, &'a [f32], &'a [(usize, f64)]);

fn hz(note: i32) -> f64 {
    440.0 * 2f64.powf((note - 69) as f64 / 12.0)
}

// One note of many harmonics from `from` seconds, added to `out`:
// harmonic k is `1 / k` as loud, and dies `dies` times a second the
// faster the higher it is, if it dies at all.
fn note(out: &mut [f32], at: f64, from: f64, secs: f64, rise: f64, dies: f64, loud: f64) {
    let start = (from * RATE as f64) as usize;
    let n = (secs * RATE as f64) as usize;
    let most = (9000.0 / at) as usize;
    for k in 1..=most.min(24) {
        let turn = std::f64::consts::TAU * at * k as f64 / RATE as f64;
        // Each begins somewhere of its own in its turn.
        let begin = (k as f64 * at * 0.618).fract() * std::f64::consts::TAU;
        for i in 0..n.min(out.len().saturating_sub(start)) {
            let t = i as f64 / RATE as f64;
            let edge = (t / rise).min(1.0) * ((secs - t) / 0.15).clamp(0.0, 1.0);
            let dying = (-t * dies * (1.0 + 0.25 * k as f64)).exp();
            let x = loud / k as f64 * edge * dying * (turn * i as f64 + begin).sin();
            out[start + i] += x as f32;
        }
    }
}

// Four chords that move by step, so a note keeps its seat, moves
// one over, or gives it up.
const CHORDS: [[i32; 4]; 4] = [
    [48, 55, 64, 72],
    [45, 57, 64, 72],
    [41, 57, 60, 69],
    [43, 55, 62, 71],
];

fn organ() -> Vec<f32> {
    let mut out = vec![0.0; (RATE * 17.0) as usize];
    for (c, chord) in CHORDS.iter().enumerate() {
        for key in chord {
            note(&mut out, hz(*key), c as f64 * 4.0, 4.2, 0.05, 0.0, 0.05);
        }
    }
    out
}

fn harp() -> Vec<f32> {
    let mut out = vec![0.0; (RATE * 14.0) as usize];
    for (c, chord) in CHORDS.iter().enumerate() {
        for (n, key) in chord.iter().enumerate() {
            let from = c as f64 * 3.2 + n as f64 * 0.18;
            note(&mut out, hz(*key), from, 3.1, 0.004, 0.5, 0.08);
        }
    }
    out
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let out = std::env::args()
        .nth(1)
        .unwrap_or_else(|| "target/demos/seating-plan".to_string());
    std::fs::create_dir_all(&out)?;
    let (organ, harp) = (organ(), harp());
    let demos: [Demo; 5] = [
        (
            "organ-low-to-high",
            &organ,
            &[(ORDER, LOW_TO_HIGH as f64), (SPREAD, 90.0), (GLIDE, 400.0)],
        ),
        (
            "organ-from-the-middle",
            &organ,
            &[
                (ORDER, FROM_THE_MIDDLE as f64),
                (SPREAD, 100.0),
                (GLIDE, 400.0),
            ],
        ),
        (
            "organ-slow-walk",
            &organ,
            &[
                (ORDER, HIGH_TO_LOW as f64),
                (SPREAD, 100.0),
                (GLIDE, 1500.0),
            ],
        ),
        ("harp-low-to-high", &harp, &[(SPREAD, 90.0), (GLIDE, 150.0)]),
        ("all-the-same-for-comparison", &harp, &[(SPREAD, 0.0)]),
    ];

    for (name, dry, settings) in demos {
        let mut runner = Runner::<SeatingPlan>::new(RATE, 512);
        for &(index, plain) in settings {
            runner.params[index] = SeatingPlan::PARAMS[index].normalized(plain);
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
