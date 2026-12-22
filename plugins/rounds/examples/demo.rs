//! Renders the demos someone listens to before trusting the tests:
//! `cargo run -p rounds --example rounds-demo -- OUT_DIR` writes one
//! WAV a setting worth hearing, each the dry sound then the same
//! through the plugin.

use kit::{Plugin, Runner};
use kit_test::{signals, wav};
use rounds::{
    BELLS, BOB, EDGES, FALL, FREEZE, HELD, HUNT, METHOD, MIX, OUTPUT, Rounds, STROKE, STROKE_MS,
};
use std::f32::consts::TAU;
use std::path::PathBuf;

const RATE: f32 = 48_000.0;

// Adds `sound` to `out` from `at` seconds.
fn put(out: &mut [f32], at: f32, sound: impl Iterator<Item = f32>) {
    let from = (at * RATE) as usize;
    for (o, s) in out[from..].iter_mut().zip(sound) {
        *o += s;
    }
}

// A struck bell: a hum, a strike and the partials a bell's are near.
fn bell(hz: f32, loud: f32, long: f32) -> impl Iterator<Item = f32> {
    let partials = [
        (0.5, 1.0, 1.2),
        (1.0, 0.8, 2.0),
        (1.19, 0.5, 3.0),
        (1.5, 0.4, 4.0),
        (2.0, 0.5, 5.0),
        (2.5, 0.25, 7.0),
    ];
    (0..(long * RATE) as usize).map(move |i| {
        let t = i as f32 / RATE;
        let tone: f32 = partials
            .iter()
            .map(|&(k, a, fall)| a * (TAU * hz * k * t).sin() * (-t * fall / long).exp())
            .sum();
        loud * (t / 0.001).min(1.0) * tone / 3.0
    })
}

// Rounds on `bells`: the scale down from the highest, one a stroke.
fn rounds(bells: usize, stroke: f32, seconds: f32) -> Vec<f32> {
    let scale = [1.0, 0.8909, 0.7937, 0.7492, 0.6674, 0.5946, 0.5297, 0.5];
    let mut out = vec![0.0; (seconds * RATE) as usize];
    for (k, step) in scale.iter().take(bells).enumerate() {
        put(
            &mut out,
            stroke * k as f32,
            bell(880.0 * step, 0.5, stroke * 1.6),
        );
    }
    out
}

// Two bars of a beat at 120 beats a minute, eighths: kick, hat, snare.
fn beat(seconds: f32) -> Vec<f32> {
    let mut out = vec![0.0; (seconds * RATE) as usize];
    let mut noise = signals::noise(3);
    let hat: Vec<f32> = (0..(0.06 * RATE) as usize)
        .map(|i| 0.25 * noise() * (-(i as f32) / (0.012 * RATE)).exp())
        .collect();
    let snare: Vec<f32> = (0..(0.2 * RATE) as usize)
        .map(|i| {
            let t = i as f32 / RATE;
            (0.4 * noise() + 0.3 * (TAU * 190.0 * t).sin()) * (-t / 0.05).exp()
        })
        .collect();
    for k in 0..16 {
        let at = 0.25 * k as f32;
        match k % 8 {
            0 | 5 => put(
                &mut out,
                at,
                (0..(0.3 * RATE) as usize).map(|i| {
                    let t = i as f32 / RATE;
                    0.7 * (TAU * (48.0 * t + 2.5 * (1.0 - (-t / 0.02).exp()))).sin()
                        * (-t / 0.12).exp()
                }),
            ),
            2 | 6 => put(&mut out, at, snare.iter().copied()),
            _ => put(&mut out, at, hat.iter().copied()),
        }
    }
    out
}

// A demo: its name, the sound, the settings, and when Freeze goes on.
type Demo<'a> = (&'a str, Vec<f32>, &'a [(usize, f64)], Option<f32>);

fn main() -> std::io::Result<()> {
    let out = std::env::args()
        .nth(1)
        .unwrap_or_else(|| "target/demos/rounds".into());
    let demos: [Demo; 5] = [
        // Rounds on eight, then frozen: the whole plain course, sixteen
        // changes, and back to the scale as it was rung.
        (
            "eight-bells-plain-hunt",
            rounds(8, 0.25, 34.5),
            &[
                (METHOD, HUNT as f64),
                (BELLS, 8.0),
                (STROKE_MS, 250.0),
                (MIX, 100.0),
            ],
            Some(2.0),
        ),
        // The same scale held: a plain echo of it, to hear against.
        (
            "eight-bells-held",
            rounds(8, 0.25, 12.0),
            &[
                (METHOD, HELD as f64),
                (BELLS, 8.0),
                (STROKE_MS, 250.0),
                (FALL, -2.0),
            ],
            None,
        ),
        // Plain bob on six, falling slowly: each lead the treble hunts
        // and the others dodge round it.
        (
            "six-bells-plain-bob",
            rounds(6, 0.2, 30.0),
            &[
                (METHOD, BOB as f64),
                (BELLS, 6.0),
                (STROKE_MS, 200.0),
                (FALL, -0.6),
            ],
            None,
        ),
        // A beat rung on its own eighths, four to a row, so the kick,
        // the hats and the snare trade places under the beat as played.
        (
            "beat-on-four",
            beat(16.0),
            &[
                (METHOD, BOB as f64),
                (BELLS, 4.0),
                (STROKE, 0.0),
                (STROKE_MS, 250.0),
                (FALL, -4.0),
                (EDGES, 2.0),
                (MIX, 60.0),
                (OUTPUT, -3.0),
            ],
            None,
        ),
        // The same beat, rung once and frozen on eight: a bar that
        // turns itself over, and is its own again after sixteen.
        (
            "beat-frozen-on-eight",
            beat(34.0),
            &[
                (METHOD, HUNT as f64),
                (BELLS, 8.0),
                (STROKE_MS, 250.0),
                (EDGES, 2.0),
            ],
            Some(2.0),
        ),
    ];

    for (name, dry, settings, freeze) in demos {
        let mut runner = Runner::<Rounds>::new(RATE, 512);
        for &(index, plain) in settings {
            runner.params[index] = Rounds::PARAMS[index].normalized(plain);
        }
        let split = freeze.map_or(dry.len(), |s| (s * RATE) as usize);
        let first = [dry[..split].to_vec(), dry[..split].to_vec()];
        let mut wet = runner.render(&first, split, 512);
        if split < dry.len() {
            runner.params[FREEZE] = 1.0;
            let rest = [dry[split..].to_vec(), dry[split..].to_vec()];
            let more = runner.render(&rest, dry.len() - split, 512);
            for (ch, more) in wet.iter_mut().zip(more) {
                ch.extend(more);
            }
        }
        let both: Vec<Vec<f32>> = wet
            .iter()
            .map(|ch| dry.iter().chain(ch).copied().collect())
            .collect();
        let top = wet.iter().flatten().fold(0.0f32, |m, x| m.max(x.abs()));
        let file = PathBuf::from(&out).join(format!("{name}.wav"));
        wav::write(&file, RATE as u32, &both)?;
        println!("{} (peak {top:.2})", file.display());
    }
    Ok(())
}
