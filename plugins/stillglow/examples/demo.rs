//! Renders the demos someone listens to before trusting the tests:
//! `cargo run -p stillglow --example stillglow-demo -- OUT_DIR`
//! writes one WAV a setting worth hearing, each the dry sound then
//! the same through the plugin.
//!
//! The sound is made to show what Stillglow is for: a lead line of
//! quick runs and long held notes, with vibrato on the held ones. The
//! runs should come through nearly clean and the held notes thicken
//! into the valve's even bloom a little after they start, and
//! "one-push-throughout" is the same line through the same valve
//! pushed alike everywhere, to set it against.

use kit::{Plugin, Runner};
use kit_test::wav;
use std::path::PathBuf;
use stillglow::{AS_HELD, HELD, LEAN, MOVING, RESTS, STEADY, Stillglow, TUBE_STAGE};

const RATE: f32 = 48_000.0;

// The line as (note in semitones from A3, seconds, vibrato in
// cents): runs of sixteenths, then a held note, twice, then silence
// to end on.
fn phrase() -> Vec<(i32, f32, f32)> {
    let run_up = [0, 2, 4, 5, 7, 9, 11, 12].map(|n| (n, 0.13, 0.0));
    let run_down = [12, 11, 9, 7, 5, 4, 2, 0, -1, 0, 2, 4].map(|n| (n, 0.11, 0.0));
    let mut line: Vec<(i32, f32, f32)> = run_up.to_vec();
    line.push((12, 2.6, 30.0));
    line.extend(run_down);
    line.push((4, 2.2, 30.0));
    line.extend([7, 5, 4, 2].map(|n| (n, 0.16, 0.0)));
    line.push((0, 3.0, 30.0));
    line.push((i32::MIN, 1.0, 0.0));
    line
}

// A plucked, bowed sort of tone: a few harmonics falling away, each
// note shaped in and out so no click is heard.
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
            let depth = vibrato * ((t - 0.4) / 0.4).clamp(0.0, 1.0);
            let bend = 2f32.powf(depth / 1200.0 * (std::f32::consts::TAU * 5.3 * t).sin());
            phase = (phase + hz * bend / RATE).fract();
            let p = std::f32::consts::TAU * phase;
            let tone = p.sin() + 0.35 * (2.0 * p).sin() + 0.2 * (3.0 * p).sin();
            let edge = (t / 0.01).min((n - i) as f32 / RATE / 0.03).min(1.0);
            out.push(0.2 * tone * edge);
        }
    }
    out
}

fn main() -> std::io::Result<()> {
    let out = std::env::args()
        .nth(1)
        .unwrap_or_else(|| "target/demos/stillglow".into());
    let mono = source();
    let dry = vec![mono.clone(), mono];
    let demos: [(&str, &[(usize, f64)]); 5] = [
        ("runs-clean-held-notes-glow", &[]),
        (
            "held-notes-burn",
            &[(HELD, 22.0), (LEAN, 80.0), (TUBE_STAGE, 0.0)],
        ),
        (
            "one-push-throughout",
            &[(MOVING, 12.0), (HELD, 12.0), (LEAN, 25.0)],
        ),
        ("vibrato-counts-as-moving", &[(STEADY, 10.0)]),
        ("rests-keep-glowing", &[(RESTS, AS_HELD as f64)]),
    ];

    for (name, settings) in demos {
        let mut runner = Runner::<Stillglow>::new(RATE, 512);
        for &(index, plain) in settings {
            runner.params[index] = Stillglow::PARAMS[index].normalized(plain);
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
