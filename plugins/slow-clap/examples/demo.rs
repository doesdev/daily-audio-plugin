//! Renders the demos someone listens to before trusting the tests:
//! `cargo run -p slow-clap --example slow-clap-demo -- OUT_DIR` writes
//! one WAV a setting worth hearing, each the dry sound then the same
//! through the plugin.

use kit::{Plugin, Runner};
use kit_test::{signals, wav};
use slow_clap::{
    BEAT, CAMPS, FALL, FIRST, GATHER, LEAD, PACE, PULL, REPEATS, SCATTER, SlowClap, VOICES, WIDTH,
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

// A pair of hands: a few quick slaps of noise through a resonance.
fn hands() -> Vec<f32> {
    let mut noise = signals::noise(7);
    let (mut low, mut band) = (0.0f32, 0.0f32);
    (0..(0.25 * RATE) as usize)
        .map(|i| {
            let t = i as f32 / RATE;
            let slap = |at: f32, fall: f32| match t >= at {
                true => (-(t - at) / fall).exp(),
                false => 0.0,
            };
            let loud = 0.5 * slap(0.0, 0.003) + 0.5 * slap(0.009, 0.004) + slap(0.019, 0.03);
            // A two-pole band pass near 1.3 kHz.
            let f = 2.0 * (std::f32::consts::PI * 1300.0 / RATE).sin();
            let high = noise() * loud - low - 0.7 * band;
            band += f * high;
            low += f * band;
            band * 2.4
        })
        .collect()
}

fn pluck(hz: f32, loud: f32) -> impl Iterator<Item = f32> {
    (0..(1.2 * RATE) as usize).map(move |i| {
        let t = i as f32 / RATE;
        let tone: f32 = (1..=8)
            .map(|k| {
                let k = k as f32;
                (TAU * hz * k * t).sin() * (-t * (3.0 + 2.5 * k)).exp() / k
            })
            .sum();
        loud * (t / 0.002).min(1.0) * tone
    })
}

// One clap, and time to hear the whole crowd answer.
fn one_clap() -> Vec<f32> {
    let mut out = vec![0.0; (6.0 * RATE) as usize];
    put(&mut out, 0.1, hands().into_iter());
    out
}

// A slow figure of plucks with room between them.
fn figure() -> Vec<f32> {
    let mut out = vec![0.0; (12.0 * RATE) as usize];
    for (k, hz) in [220.0, 329.6, 261.6, 392.0].into_iter().enumerate() {
        put(&mut out, 0.1 + 2.4 * k as f32, pluck(hz, 0.35));
    }
    out
}

// A kick and a clap in turn, at 100 beats a minute.
fn beat() -> Vec<f32> {
    let mut out = vec![0.0; (9.6 * RATE) as usize];
    for k in 0..12 {
        let at = 0.1 + 0.6 * k as f32;
        match k % 4 {
            2 => put(&mut out, at, hands().into_iter()),
            0 => put(
                &mut out,
                at,
                (0..(0.3 * RATE) as usize).map(|i| {
                    let t = i as f32 / RATE;
                    0.6 * (TAU * (50.0 * t + 2.0 * (1.0 - (-t / 0.02).exp()))).sin()
                        * (-t / 0.09).exp()
                }),
            ),
            _ => {}
        }
    }
    out
}

// A demo: its name, the sound it plays and the settings.
type Demo<'a> = (&'a str, &'a [f32], &'a [(usize, f64)]);

fn main() -> std::io::Result<()> {
    let out = std::env::args()
        .nth(1)
        .unwrap_or_else(|| "target/demos/slow-clap".into());
    let (one, tune, drums) = (one_clap(), figure(), beat());
    let demos: [Demo; 5] = [
        // One pair of hands; a crowd clatters and falls into step.
        ("one-clap-answered", &one, &[(REPEATS, 12.0)]),
        // The same, and the crowd settles into three to the beat.
        (
            "one-clap-in-threes",
            &one,
            &[
                (CAMPS, 2.0),
                (VOICES, 12.0),
                (SCATTER, 100.0),
                (PULL, 100.0),
                (PACE, 0.0),
                (REPEATS, 12.0),
                (BEAT, 450.0),
            ],
        ),
        // Plucks whose loose flurry closes to one echo in the middle.
        (
            "plucks-close-up",
            &tune,
            &[(BEAT, 300.0), (WIDTH, 100.0), (GATHER, 100.0), (FALL, -2.0)],
        ),
        // The other way: one echo that frays until it is a cloud.
        (
            "plucks-fray",
            &tune,
            &[
                (SCATTER, 5.0),
                (PULL, -40.0),
                (PACE, 4.0),
                (LEAD, 0.0),
                (BEAT, 250.0),
                (REPEATS, 10.0),
            ],
        ),
        // Under a beat, on its eighths, quickly in step.
        (
            "beat-with-a-crowd",
            &drums,
            &[
                (BEAT, 300.0),
                (PULL, 80.0),
                (REPEATS, 6.0),
                (FIRST, -8.0),
                (FALL, -3.0),
            ],
        ),
    ];

    for (name, dry, settings) in demos {
        let mut runner = Runner::<SlowClap>::new(RATE, 512);
        for &(index, plain) in settings {
            runner.params[index] = SlowClap::PARAMS[index].normalized(plain);
        }
        let wet = runner.render(&[dry.to_vec(), dry.to_vec()], dry.len(), 512);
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
