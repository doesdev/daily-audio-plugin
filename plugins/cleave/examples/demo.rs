//! Renders the demos someone listens to before trusting the tests:
//! `cargo run -p cleave --example cleave-demo -- OUT_DIR` writes one
//! WAV a setting worth hearing, each the dry sound then the same
//! through the plugin.
//!
//! The sound is made to show what Cleave is for: a bass line and a
//! lead line of held notes, each with a full set of harmonics. Heard
//! on headphones, one ear should have the even harmonics, an octave
//! up and glassy with the valve's sheen, and the other the note
//! itself, hollow like a clarinet and thick with iron; in mono the
//! note is whole. "no-split" is the same colours with both halves in
//! the middle, to set it against.

use cleave::{Cleave, EVENS, GLIDE, IRON_DRIVE, RIGHT, SPLIT, TUBE_STAGE, VALVE};
use kit::{Plugin, Runner};
use kit_test::wav;
use std::path::PathBuf;

const RATE: f32 = 48_000.0;

// A line as (note in semitones from `root`, seconds), `i32::MIN` a
// rest.
fn line(root: f32, notes: &[(i32, f32)], gain: f32, glide: bool) -> Vec<f32> {
    let mut out = Vec::new();
    let mut phase = 0.0f32;
    let mut hz_was = 0.0f32;
    for &(note, secs) in notes {
        let n = (secs * RATE) as usize;
        if note == i32::MIN {
            out.extend(std::iter::repeat_n(0.0, n));
            hz_was = 0.0;
            continue;
        }
        let hz = root * 2f32.powf(note as f32 / 12.0);
        for i in 0..n {
            let t = i as f32 / RATE;
            // A legato line slides into its next note over 60 ms.
            let now = match glide && hz_was > 0.0 {
                true => hz_was + (hz - hz_was) * (t / 0.06).min(1.0),
                false => hz,
            };
            phase = (phase + now / RATE).fract();
            let p = std::f32::consts::TAU * phase;
            // Twelve harmonics falling away as a bowed or blown note's
            // do: every one of them there, even and odd.
            let tone: f32 = (1..=12)
                .map(|k| (k as f32 * p).sin() / (k as f32).powf(1.2))
                .sum();
            let edge = (t / 0.015).min((n - i) as f32 / RATE / 0.04).min(1.0);
            out.push(gain * tone * edge);
        }
        hz_was = hz;
    }
    out
}

fn bass() -> Vec<f32> {
    let rest = (i32::MIN, 0.25);
    let notes = [
        (0, 1.2),
        rest,
        (3, 0.9),
        (5, 0.9),
        rest,
        (-2, 1.6),
        rest,
        (0, 2.4),
        (i32::MIN, 1.0),
    ];
    line(55.0 * 2f32.powf(10.0 / 12.0), &notes, 0.18, false)
}

fn lead() -> Vec<f32> {
    let notes = [
        (0, 1.4),
        (2, 0.6),
        (3, 1.8),
        (7, 0.5),
        (5, 0.5),
        (3, 2.2),
        (i32::MIN, 1.0),
    ];
    line(220.0 * 2f32.powf(3.0 / 12.0), &notes, 0.12, true)
}

fn main() -> std::io::Result<()> {
    let out = std::env::args()
        .nth(1)
        .unwrap_or_else(|| "target/demos/cleave".into());
    let sources = [("bass", bass()), ("lead", lead())];
    let demos: [(&str, &[(usize, f64)]); 4] = [
        ("cut", &[]),
        (
            "cut-pushed-hard",
            &[(VALVE, 18.0), (IRON_DRIVE, 90.0), (TUBE_STAGE, 0.0)],
        ),
        (
            "evens-right-slow-glide",
            &[(EVENS, RIGHT as f64), (GLIDE, 120.0)],
        ),
        ("no-split", &[(SPLIT, 0.0)]),
    ];

    for (source, mono) in &sources {
        let dry = vec![mono.clone(), mono.clone()];
        for (name, settings) in demos {
            let mut runner = Runner::<Cleave>::new(RATE, 512);
            for &(index, plain) in settings {
                runner.params[index] = Cleave::PARAMS[index].normalized(plain);
            }
            runner.settle();
            let wet = runner.render(&dry, dry[0].len(), 512);
            let both: Vec<Vec<f32>> = wet
                .iter()
                .zip(&dry)
                .map(|(w, d)| d.iter().chain(w).copied().collect())
                .collect();
            let file = PathBuf::from(&out).join(format!("{source}-{name}.wav"));
            wav::write(&file, RATE as u32, &both)?;
            println!("{}", file.display());
        }
    }
    Ok(())
}
