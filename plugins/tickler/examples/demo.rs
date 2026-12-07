//! Renders the demos someone listens to before trusting the tests:
//! `cargo run -p tickler --example tickler-demo -- OUT_DIR` writes one
//! WAV a setting worth hearing, each the dry sound then the same
//! through the plugin.

use kit::{Plugin, Runner};
use kit_test::{signals, wav};
use std::path::PathBuf;
use tickler::{GAIN_IN, LEAK, MIX, REGEN, RING, SPREAD, TIE, TUNED, Tickler};

const RATE: f32 = 48_000.0;

// A demo: its name, the sound it plays and the settings it plays it at.
type Demo<'a> = (&'a str, &'a [f32], &'a [(usize, f64)]);

// A bass line that sits on A (110 Hz) and leaves it: the tank tuned
// to A pulses quicker on the A and loses its hurry on the others.
fn bass() -> Vec<f32> {
    // Hz, seconds.
    let notes = [
        (110.0, 2.0),
        (82.41, 1.0),
        (98.0, 1.0),
        (110.0, 2.0),
        (146.83, 2.0),
        (110.0, 2.0),
    ];
    let mut out = Vec::new();
    for (hz, secs) in notes {
        let n = (secs * RATE) as usize;
        for i in 0..n {
            let t = i as f32 / RATE;
            // A rounded saw, plucked and let ring.
            let phase = (hz * t).fract();
            let saw = (2.0 * phase - 1.0) * 0.6 + (std::f32::consts::TAU * hz * t).sin() * 0.4;
            let env = (-t * 1.2).exp() * (1.0 - (-t * 400.0).exp());
            out.push(0.5 * saw * env);
        }
    }
    out
}

fn main() -> std::io::Result<()> {
    let out = std::env::args()
        .nth(1)
        .unwrap_or_else(|| "target/demos/tickler".into());
    let voice = signals::sung(RATE);
    let line = bass();
    let demos: [Demo; 4] = [
        // Tuned to the bass's A: the pulse hurries on every A.
        ("on-the-a", &line, &[(TUNED, 110.0), (MIX, 50.0)]),
        // The same, played harder: the A holds the tank up into a
        // steady tone and the other notes let it pulse.
        (
            "held-on-the-a",
            &line,
            &[(TUNED, 110.0), (MIX, 50.0), (GAIN_IN, 12.0)],
        ),
        // A voice, the tank at A below middle C, slow and swelling.
        (
            "voice-slow",
            &voice,
            &[
                (TUNED, 220.0),
                (LEAK, 400.0),
                (RING, 40.0),
                (REGEN, 400.0),
                (MIX, 40.0),
            ],
        ),
        // The two sides untied and their leaks apart: the pulses walk.
        (
            "walking",
            &line,
            &[(TUNED, 110.0), (TIE, 0.0), (SPREAD, 100.0), (MIX, 50.0)],
        ),
    ];

    for (name, dry, settings) in demos {
        let mut runner = Runner::<Tickler>::new(RATE, 512);
        for &(index, plain) in settings {
            runner.params[index] = Tickler::PARAMS[index].normalized(plain);
        }
        let sides = [dry.to_vec(), dry.to_vec()];
        let wet = runner.render(&sides, dry.len(), 512);
        let both: Vec<Vec<f32>> = wet
            .iter()
            .map(|ch| dry.iter().chain(ch).copied().collect())
            .collect();
        let file = PathBuf::from(&out).join(format!("{name}.wav"));
        wav::write(&file, RATE as u32, &both)?;
        println!("{}", file.display());
    }
    Ok(())
}
