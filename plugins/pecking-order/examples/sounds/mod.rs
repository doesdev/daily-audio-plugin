//! The sounds the demos play and the pictures are taken from.

use std::f32::consts::TAU;

pub const RATE: f32 = 48_000.0;

// A seeded noise, so the demos are the same every time.
fn noise(seed: u32) -> impl FnMut() -> f32 {
    let mut state = seed;
    move || {
        state = state.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        (state >> 8) as f32 / (1u32 << 23) as f32 - 1.0
    }
}

fn add(out: &mut [f32], at: f32, sound: &[f32]) {
    let start = (at * RATE) as usize;
    sound.iter().enumerate().for_each(|(i, x)| {
        if let Some(o) = out.get_mut(start + i) {
            *o += x;
        }
    });
}

// A plucked string (Karplus and Strong): a burst of noise round a loop
// one period long, losing a little of its top each time round, and
// damped at its end.
fn string(hz: f32, keep: f32, seconds: f32, seed: u32) -> Vec<f32> {
    let period = RATE / hz;
    let whole = period as usize;
    let part = period - whole as f32;
    let mut n = noise(seed);
    let mut line: Vec<f32> = (0..whole + 2).map(|_| 0.5 * n()).collect();
    let size = line.len();
    let mut low = 0.0;
    let count = (seconds * RATE) as usize;
    (0..count)
        .map(|i| {
            // Read between samples, so it is in tune.
            let back = |k: usize| line[(i + size - k) % size];
            let x = back(whole) * (1.0 - part) + back(whole + 1) * part;
            low = 0.7 * x + 0.3 * low;
            line[i % size] = keep * low;
            x * ((count - i) as f32 / (0.02 * RATE)).min(1.0)
        })
        .collect()
}

// A line for a plucked string: four notes a bar and a rest, each bar
// falling or leaping, so that lining it up changes it.
pub fn melody() -> Vec<f32> {
    let bars = [
        [440.0, 261.6, 392.0, 329.6],
        [349.2, 220.0, 440.0, 261.6],
        [392.0, 293.7, 493.9, 246.9],
        [523.3, 329.6, 261.6, 392.0],
    ];
    // Where in a bar of 2.4 seconds each note is.
    let beats = [0.0, 0.3, 0.9, 1.2];
    let mut out = vec![0.0; (12.5 * RATE) as usize];
    bars.iter().enumerate().for_each(|(bar, hz)| {
        hz.iter().zip(beats).enumerate().for_each(|(k, (&hz, at))| {
            let long = if k == 3 { 0.9 } else { 0.55 };
            let note = string(hz, 0.994, long, (bar * 4 + k) as u32 + 11);
            add(&mut out, bar as f32 * 2.4 + at, &note);
        });
    });
    out
}

fn kick() -> Vec<f32> {
    let mut phase = 0.0;
    (0..(0.5 * RATE) as usize)
        .map(|i| {
            let t = i as f32 / RATE;
            phase += TAU * (48.0 + 100.0 * (-t / 0.03).exp()) / RATE;
            0.5 * phase.sin() * (-t / 0.15).exp()
        })
        .collect()
}

fn snare(seed: u32) -> Vec<f32> {
    let mut n = noise(seed);
    (0..(0.3 * RATE) as usize)
        .map(|i| {
            let t = i as f32 / RATE;
            let body = (TAU * 185.0 * t).sin() * (-t / 0.07).exp();
            0.22 * body + 0.18 * n() * (-t / 0.05).exp()
        })
        .collect()
}

fn hat(seed: u32) -> Vec<f32> {
    let mut n = noise(seed);
    let mut last = 0.0;
    (0..(0.08 * RATE) as usize)
        .map(|i| {
            let t = i as f32 / RATE;
            let x = n();
            let high = x - last;
            last = x;
            0.1 * high * (-t / 0.02).exp()
        })
        .collect()
}

// Four bars of a beat at 100, one drum at a time so each is a note.
pub fn beat() -> Vec<f32> {
    let step = 60.0 / 100.0 / 2.0;
    let bar = "khskhksh";
    let mut out = vec![0.0; (11.5 * RATE) as usize];
    (0..4).for_each(|b| {
        bar.chars().enumerate().for_each(|(k, drum)| {
            let seed = (b * 8 + k) as u32 + 3;
            let sound = match drum {
                'k' => kick(),
                's' => snare(seed),
                _ => hat(seed),
            };
            add(&mut out, (b * 8 + k) as f32 * step, &sound);
        });
    });
    out
}

// A pad of three saws that opens and closes, with no hit in it.
pub fn pad() -> Vec<f32> {
    let hz = [110.0, 164.8, 220.0];
    let mut low = [0.0f32; 2];
    (0..(11.5 * RATE) as usize)
        .map(|i| {
            let t = i as f32 / RATE;
            let saws: f32 = hz
                .iter()
                .map(|hz| 2.0 * (hz * t).fract() - 1.0)
                .sum::<f32>()
                / 3.0;
            let open = 0.5 - 0.5 * (TAU * t / 1.9).cos();
            let cut = 1.0 - (-TAU * 200.0 * 2f32.powf(4.5 * open) / RATE).exp();
            low[0] += (saws - low[0]) * cut;
            low[1] += (low[0] - low[1]) * cut;
            0.35 * low[1] * (t / 0.3).min(1.0)
        })
        .collect()
}
