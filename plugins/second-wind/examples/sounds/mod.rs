//! The sounds the demos play and the pictures are taken from.

use std::f32::consts::TAU;

pub const RATE: f32 = 48_000.0;

// A seeded noise, so the demos are the same every time.
pub fn noise(seed: u32) -> impl FnMut() -> f32 {
    let mut state = seed;
    move || {
        state = state.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        (state >> 8) as f32 / (1u32 << 23) as f32 - 1.0
    }
}

pub fn add(out: &mut [f32], at: f32, sound: &[f32]) {
    let start = (at * RATE) as usize;
    for (i, x) in sound.iter().enumerate() {
        if let Some(o) = out.get_mut(start + i) {
            *o += x;
        }
    }
}

// A plucked string (Karplus and Strong): a burst of noise round a loop
// one period long, losing a little of its top each time round. `keep`
// sets how long it rings.
pub fn string(hz: f32, keep: f32, seconds: f32, seed: u32) -> Vec<f32> {
    let period = (RATE / hz) as usize;
    let mut n = noise(seed);
    let mut line: Vec<f32> = (0..period).map(|_| 0.5 * n()).collect();
    let mut last = 0.0;
    (0..(seconds * RATE) as usize)
        .map(|i| {
            let x = line[i % period];
            let next = keep * 0.5 * (x + last);
            last = x;
            line[i % period] = next;
            x
        })
        .collect()
}

// Kick, snare and hat, made from tones and noise.
pub fn kick() -> Vec<f32> {
    let mut phase = 0.0;
    (0..(0.6 * RATE) as usize)
        .map(|i| {
            let t = i as f32 / RATE;
            phase += TAU * (48.0 + 100.0 * (-t / 0.03).exp()) / RATE;
            0.8 * phase.sin() * (-t / 0.18).exp()
        })
        .collect()
}

pub fn snare(seed: u32) -> Vec<f32> {
    let mut n = noise(seed);
    (0..(0.4 * RATE) as usize)
        .map(|i| {
            let t = i as f32 / RATE;
            let body = (TAU * 185.0 * t).sin() * (-t / 0.09).exp();
            0.35 * body + 0.3 * n() * (-t / 0.05).exp()
        })
        .collect()
}

pub fn hat(seed: u32) -> Vec<f32> {
    let mut n = noise(seed);
    let mut last = 0.0;
    (0..(0.1 * RATE) as usize)
        .map(|i| {
            let t = i as f32 / RATE;
            let x = n();
            let high = x - last;
            last = x;
            0.15 * high * (-t / 0.02).exp()
        })
        .collect()
}

// Four bars of a plain beat at 90 beats a minute.
pub fn beat() -> Vec<f32> {
    let beat = 60.0 / 90.0;
    let mut out = vec![0.0; (17.0 * beat * RATE) as usize];
    for bar in 0..4 {
        let at = bar as f32 * 4.0 * beat;
        for k in [0.0, 2.5] {
            add(&mut out, at + k * beat, &kick());
        }
        for s in [1.0, 3.0] {
            add(&mut out, at + s * beat, &snare(bar * 7 + s as u32));
        }
        for h in 0..8 {
            add(&mut out, at + h as f32 * beat / 2.0, &hat(bar * 31 + h));
        }
    }
    // The kick and the snare together reach full scale; brought down
    // so the beat itself never does.
    out.iter().map(|x| x * 0.6).collect()
}

// A short line of plucks, some left to ring and some damped.
pub fn plucks() -> Vec<f32> {
    // Hz, how long it rings, when, in seconds.
    // 0.996 round the loop at these pitches dies about 7 dB a second,
    // 0.98 about 35.
    let notes = [
        (196.0, 0.996, 0.0),
        (246.9, 0.98, 2.0),
        (293.7, 0.996, 2.5),
        (196.0, 0.985, 4.5),
        (220.0, 0.985, 4.75),
        (246.9, 0.997, 5.0),
    ];
    let mut out = vec![0.0; (8.0 * RATE) as usize];
    for (k, (hz, keep, at)) in notes.iter().enumerate() {
        add(&mut out, *at, &string(*hz, *keep, 4.0, 11 + k as u32));
    }
    out
}
