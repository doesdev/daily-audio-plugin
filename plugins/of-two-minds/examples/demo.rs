//! Renders the demos someone listens to before trusting the tests:
//! `cargo run -p of-two-minds --example of-two-minds-demo -- OUT_DIR`
//! writes one WAV a setting worth hearing, each the dry sound then the
//! same through the plugin. The crowds take a step a beat, so each is
//! long enough for them to part.

use kit::{Plugin, Runner};
use kit_test::{signals, wav};
use of_two_minds::{ACROSS, BEAT, FALL, FIRST, LAG, OfTwoMinds, REPEATS, SPREAD, VOICES, WIDTH};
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
            let f = 2.0 * (std::f32::consts::PI * 1300.0 / RATE).sin();
            let high = noise() * loud - low - 0.7 * band;
            band += f * high;
            low += f * band;
            band * 2.4
        })
        .collect()
}

fn pluck(hz: f32, loud: f32) -> impl Iterator<Item = f32> {
    (0..(0.9 * RATE) as usize).map(move |i| {
        let t = i as f32 / RATE;
        let tone: f32 = (1..=8)
            .map(|k| {
                let k = k as f32;
                (TAU * hz * k * t).sin() * (-t * (4.0 + 3.0 * k)).exp() / k
            })
            .sum();
        loud * (t / 0.002).min(1.0) * tone
    })
}

// A clap on every other beat of `beat_s`, for `seconds`.
fn claps(beat_s: f32, seconds: f32) -> Vec<f32> {
    let mut out = vec![0.0; (seconds * RATE) as usize];
    let mut at = 0.1;
    while at + 0.3 < seconds {
        put(&mut out, at, hands().into_iter());
        at += 2.0 * beat_s;
    }
    out
}

// A figure of plucks, one a bar of four beats, round and round.
fn figure(beat_s: f32, seconds: f32) -> Vec<f32> {
    let mut out = vec![0.0; (seconds * RATE) as usize];
    let notes = [220.0, 329.6, 261.6, 392.0];
    let mut k = 0;
    while 0.1 + 4.0 * beat_s * k as f32 + 1.0 < seconds {
        put(
            &mut out,
            0.1 + 4.0 * beat_s * k as f32,
            pluck(notes[k % 4], 0.35),
        );
        k += 1;
    }
    out
}

// A demo: its name, the sound it plays and the settings.
type Demo<'a> = (&'a str, &'a [f32], &'a [(usize, f64)]);

fn main() -> std::io::Result<()> {
    let out = std::env::args()
        .nth(1)
        .unwrap_or_else(|| "target/demos/of-two-minds".into());
    let (hands, tune) = (claps(0.3, 30.0), figure(0.3, 30.0));
    let demos: [Demo; 4] = [
        // Claps: the right soon claps back as one, the left never does.
        (
            "claps-of-two-minds",
            &hands,
            &[(BEAT, 300.0), (REPEATS, 2.0)],
        ),
        // The same claps with the two hearing each other as their own:
        // both come into step, for the difference.
        (
            "claps-of-one-mind",
            &hands,
            &[(BEAT, 300.0), (REPEATS, 2.0), (ACROSS, 100.0), (LAG, 80.0)],
        ),
        // Plucks, three a side, the side out of step wheeling.
        (
            "plucks-three-a-side",
            &tune,
            &[
                (BEAT, 300.0),
                (VOICES, 3.0),
                (LAG, 87.0),
                (REPEATS, 6.0),
                (FALL, -2.5),
                (SPREAD, 40.0),
            ],
        ),
        // Both crowds in the middle: the two minds as one cloud.
        (
            "claps-in-the-middle",
            &hands,
            &[(BEAT, 300.0), (REPEATS, 3.0), (WIDTH, 0.0), (FIRST, -6.0)],
        ),
    ];

    for (name, dry, settings) in demos {
        let mut runner = Runner::<OfTwoMinds>::new(RATE, 512);
        for &(index, plain) in settings {
            runner.params[index] = OfTwoMinds::PARAMS[index].normalized(plain);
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
