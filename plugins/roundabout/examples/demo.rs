//! Renders the demos someone listens to before trusting the tests:
//! `cargo run -p roundabout --example roundabout-demo -- OUT_DIR`
//! writes one WAV a setting worth hearing, each the dry sound then
//! the same through the plugin. Listen on headphones or two
//! speakers: where the sound is, is the effect.
//!
//! The sounds are ones with beats in them: a pad whose every note is
//! three voices a few cents apart, and a twelve-string's chords, each
//! course two strings not quite in tune. Both are mono going in.

use kit::{Plugin, Runner};
use kit_test::wav;
use roundabout::{FROM, HOLD, LOUDEST, PARTS, Roundabout, SLOWEST, SWELL, SWING, WAY};
use std::path::PathBuf;

const RATE: f32 = 48_000.0;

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
    for k in 1..=most.min(40) {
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

const CHORDS: [[i32; 4]; 3] = [[45, 57, 64, 72], [41, 57, 60, 69], [48, 55, 64, 71]];

fn pad() -> Vec<f32> {
    let mut out = vec![0.0; (RATE * 16.0) as usize];
    for (c, chord) in CHORDS.iter().enumerate() {
        for (n, key) in chord.iter().enumerate() {
            for cents in [-5.0, 0.0, 4.0 + n as f64] {
                let at = hz(*key) * 2f64.powf(cents / 1200.0);
                note(&mut out, at, c as f64 * 5.0, 5.4, 0.6, 0.0, 0.024);
            }
        }
    }
    out
}

fn twelve_string() -> Vec<f32> {
    let mut out = vec![0.0; (RATE * 14.0) as usize];
    for (c, chord) in CHORDS.iter().cycle().take(4).enumerate() {
        for (n, key) in chord.iter().enumerate() {
            // A course: the string, and its fellow beside it or, on
            // the low two, an octave up.
            let over = if n < 2 { 12 } else { 0 };
            let from = c as f64 * 3.2 + n as f64 * 0.035;
            let cents = 3.0 + n as f64 * 1.3;
            note(&mut out, hz(*key), from, 3.1, 0.003, 0.45, 0.063);
            let fellow = hz(key + over) * 2f64.powf(cents / 1200.0);
            note(&mut out, fellow, from + 0.006, 3.1, 0.003, 0.45, 0.049);
        }
    }
    out
}

fn main() -> std::io::Result<()> {
    let out = std::env::args()
        .nth(1)
        .unwrap_or_else(|| "target/demos/roundabout".into());
    let (pad, strings) = (pad(), twelve_string());
    type Demo<'a> = (&'a str, &'a [f32], &'a [(usize, f64)]);
    let demos: [Demo; 6] = [
        ("pad-goes-round-by-itself", &pad, &[]),
        (
            "pad-level-held-beats-are-only-movement",
            &pad,
            &[(SWELL, -100.0), (SWING, 100.0)],
        ),
        (
            "pad-in-six-big-slow-parts",
            &pad,
            &[(PARTS, 0.0), (WAY, 1.0), (SLOWEST, 0.1), (SWING, 100.0)],
        ),
        ("twelve-string-opens-after-each-strum", &strings, &[]),
        (
            "twelve-string-top-only-deeper-beats",
            &strings,
            &[(FROM, 500.0), (SWELL, 60.0), (SWING, 100.0)],
        ),
        (
            "twelve-string-swells-left-hits-thrown",
            &strings,
            &[(LOUDEST, -60.0), (HOLD, 0.0), (SWING, 100.0)],
        ),
    ];

    for (name, mono, settings) in demos {
        let mut runner = Runner::<Roundabout>::new(RATE, 512);
        for &(index, plain) in settings {
            runner.params[index] = Roundabout::PARAMS[index].normalized(plain);
        }
        runner.settle();
        // Long enough for the last of it, which comes out late.
        let late = runner.latency() as usize;
        let dry = vec![[mono, &vec![0.0; late]].concat(); 2];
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
