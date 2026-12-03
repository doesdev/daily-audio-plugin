//! Renders the demos someone listens to before trusting the tests:
//! `cargo run -p stillroom --example stillroom-demo -- OUT_DIR`
//! writes one WAV a setting worth hearing, each the dry sound then
//! the same through the plugin.
//!
//! The sound is made to show what Stillroom is for: a sung line of
//! quick runs and long held notes, with vibrato on the held ones. The
//! runs should stay in a small room and the held notes bloom into a
//! long one, and "one-room-throughout" is the same line in an
//! ordinary reverb of one length, to set it against.

use kit::{Plugin, Runner};
use kit_test::wav;
use std::path::PathBuf;
use stillroom::{AS_HELD, HELD, MIX, MOVING, RESTS, STEADY, Stillroom};

const RATE: f32 = 48_000.0;

// The line as (note in semitones from A3, seconds, vibrato in
// cents): runs of sixteenths, then a held note, twice, then silence
// for the room to die away in.
fn phrase() -> Vec<(i32, f32, f32)> {
    let run_up = [0, 2, 4, 5, 7, 9, 11, 12].map(|n| (n, 0.13, 0.0));
    let run_down = [12, 11, 9, 7, 5, 4, 2, 0, -1, 0, 2, 4].map(|n| (n, 0.11, 0.0));
    let mut line: Vec<(i32, f32, f32)> = run_up.to_vec();
    line.push((12, 2.6, 35.0));
    line.extend(run_down);
    line.push((4, 2.2, 35.0));
    line.extend([7, 5, 4, 2].map(|n| (n, 0.16, 0.0)));
    line.push((0, 3.0, 35.0));
    line.push((i32::MIN, 5.0, 0.0));
    line
}

// A voice-like tone: a few harmonics through a soft vowel, each note
// shaped in and out so no click starts a tail of its own.
fn source() -> Vec<f32> {
    let mut out = Vec::new();
    let mut phase = 0.0f32;
    for (note, secs, vibrato) in phrase() {
        let n = (secs * RATE) as usize;
        if note == i32::MIN {
            out.extend(std::iter::repeat_n(0.0, n));
            continue;
        }
        let hz = 220.0 * 2f32.powf(note as f32 / 12.0);
        for i in 0..n {
            let t = i as f32 / RATE;
            // Vibrato comes in after the first half second.
            let depth = vibrato * ((t - 0.4) / 0.4).clamp(0.0, 1.0);
            let bend = 2f32.powf(depth / 1200.0 * (std::f32::consts::TAU * 5.3 * t).sin());
            phase = (phase + hz * bend / RATE).fract();
            let p = std::f32::consts::TAU * phase;
            let voice =
                p.sin() + 0.5 * (2.0 * p).sin() + 0.3 * (3.0 * p).sin() + 0.15 * (4.0 * p).sin();
            let edge = (t / 0.015).min((n - i) as f32 / RATE / 0.03).min(1.0);
            out.push(0.18 * voice * edge);
        }
    }
    out
}

fn main() -> std::io::Result<()> {
    let out = std::env::args()
        .nth(1)
        .unwrap_or_else(|| "target/demos/stillroom".into());
    let mono = source();
    let dry = vec![mono.clone(), mono];
    let demos: [(&str, &[(usize, f64)]); 5] = [
        ("runs-stay-small-held-notes-bloom", &[(MIX, 35.0)]),
        ("the-room-alone", &[]),
        (
            "one-room-throughout",
            &[(MOVING, 2.5), (HELD, 2.5), (MIX, 35.0)],
        ),
        ("vibrato-counts-as-moving", &[(STEADY, 10.0), (MIX, 50.0)]),
        (
            "rests-let-the-room-grow",
            &[(RESTS, AS_HELD as f64), (HELD, 30.0), (MIX, 50.0)],
        ),
    ];

    for (name, settings) in demos {
        let mut runner = Runner::<Stillroom>::new(RATE, 512);
        for &(index, plain) in settings {
            runner.params[index] = Stillroom::PARAMS[index].normalized(plain);
        }
        runner.settle();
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
