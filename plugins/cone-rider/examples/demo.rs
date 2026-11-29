//! Renders the demos someone listens to before trusting the tests:
//! `cargo run -p cone-rider --example cone-rider-demo -- OUT_DIR`
//! writes one WAV a setting worth hearing, each the dry sound then
//! the same through the plugin.
//!
//! The sound is a bass line in the middle under a wide chord and
//! hats in the sides, so what the cone does to the sides is heard
//! against a middle that it leaves alone.

use cone_rider::{BOTH, CONE, ConeRider, DAMPING, PUSH, RIDES, THROW};
use kit::{Plugin, Runner};
use kit_test::{signals, wav};
use std::f32::consts::TAU;
use std::path::PathBuf;

const RATE: f32 = 48_000.0;

// Eight seconds: a bass note a half second, a held chord wide across
// the sides, and a hat on every eighth.
fn music() -> Vec<Vec<f32>> {
    let n = (RATE * 8.0) as usize;
    let bass = [41.2, 41.2, 49.0, 55.0, 41.2, 61.7, 55.0, 49.0];
    let chord = [220.0, 277.2, 329.6, 440.0, 554.4];
    let mut hiss = signals::noise(7);
    let (mut left, mut right) = (vec![0.0f32; n], vec![0.0f32; n]);
    for i in 0..n {
        let t = i as f32 / RATE;
        let note = bass[(t * 2.0) as usize % bass.len()];
        let into = (t * 2.0).fract();
        let pluck = (-into * 3.0).exp() * (1.0 - (-into * 200.0).exp());
        let low = (TAU * note * t).sin() * 0.45 * pluck;
        // The chord's voices a little apart on each side.
        let (mut l, mut r) = (0.0, 0.0);
        for (k, hz) in chord.iter().enumerate() {
            let pan = k as f32 / (chord.len() - 1) as f32;
            let tone = (TAU * hz * t).sin() * 0.05;
            l += tone * (1.0 - pan);
            r += tone * pan;
        }
        let eighth = (t * 4.0).fract();
        let hat = hiss() * (-eighth * 60.0).exp() * 0.15;
        let (hat_l, hat_r) = match (t * 4.0) as usize % 2 {
            0 => (hat, hat * 0.3),
            _ => (hat * 0.3, hat),
        };
        left[i] = low + l + hat_l;
        right[i] = low + r + hat_r;
    }
    vec![left, right]
}

fn main() -> std::io::Result<()> {
    let out = std::env::args()
        .nth(1)
        .unwrap_or_else(|| "target/demos/cone-rider".into());
    let dry = music();
    let demos: [(&str, &[(usize, f64)]); 4] = [
        ("gentle-ride", &[(THROW, 2.0)]),
        ("far-throw", &[(THROW, 10.0), (PUSH, 6.0)]),
        (
            "ringing-cone",
            &[(THROW, 6.0), (CONE, 45.0), (DAMPING, 10.0)],
        ),
        ("both-ride", &[(THROW, 4.0), (RIDES, BOTH as f64)]),
    ];

    for (name, settings) in demos {
        let mut runner = Runner::<ConeRider>::new(RATE, 512);
        for &(index, plain) in settings {
            runner.params[index] = ConeRider::PARAMS[index].normalized(plain);
        }
        let wet = runner.render(&dry, dry[0].len(), 512);
        let both: Vec<Vec<f32>> = wet
            .iter()
            .zip(&dry)
            .map(|(wet, dry)| dry.iter().chain(wet).copied().collect())
            .collect();
        let file = PathBuf::from(&out).join(format!("{name}.wav"));
        wav::write(&file, RATE as u32, &both)?;
        println!("{}", file.display());
    }
    Ok(())
}
