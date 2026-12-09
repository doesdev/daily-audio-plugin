//! The sounds the demos and the scenes play, made as in
//! `tests/sound.rs`: a chord, a held bass note and kicks and snares,
//! squeezed together by a compressor as a master chain would squeeze
//! them. The hits as they were before it are the first side input and
//! the bass note as it was is the second.

pub const RATE: f32 = 48_000.0;
pub const LONG: usize = 8 * RATE as usize;

/// The mix after its chain, and the two buses as they went into it,
/// the hits `late` samples behind where the mix has them.
pub fn made(late: usize) -> (Vec<f32>, Vec<f32>, Vec<f32>) {
    let tone = |hz: f64, level: f64, i: usize| {
        (level * (std::f64::consts::TAU * hz * i as f64 / RATE as f64).sin()) as f32
    };
    let chord: Vec<f32> = (0..LONG)
        .map(|i| {
            [220.0, 277.18, 329.63, 880.0]
                .iter()
                .map(|hz| tone(*hz, 0.06, i))
                .sum()
        })
        .collect();
    let bass: Vec<f32> = (0..LONG)
        .map(|i| tone(55.0, 0.25, i) + tone(110.0, 0.08, i))
        .collect();
    let mut seed = 0x2545_F491u32;
    let mut noise = move || {
        seed ^= seed << 13;
        seed ^= seed >> 17;
        seed ^= seed << 5;
        seed as f32 / u32::MAX as f32 * 2.0 - 1.0
    };
    let mut hits = vec![0.0f32; LONG];
    let every = (0.6 * RATE) as usize;
    let mut at = (0.25 * RATE) as usize;
    while at + every < LONG {
        let mut turn = 0.0f64;
        for i in 0..(0.3 * RATE) as usize {
            let t = i as f64 / RATE as f64;
            turn += std::f64::consts::TAU * (50.0 + 100.0 * (-t / 0.02).exp()) / RATE as f64;
            let click = 0.3 * noise() as f64 * (-t / 0.0007).exp();
            hits[at + i] += (turn.sin() * (-t / 0.04).exp() + click) as f32;
        }
        let snare = at + every / 2;
        for i in 0..(0.2 * RATE) as usize {
            let t = i as f64 / RATE as f64;
            hits[snare + i] += 0.5 * noise() * (-t / 0.025).exp() as f32;
        }
        at += every;
    }
    // Four to one over a threshold the hits are well over, 1 ms to
    // bite and 80 ms to let go.
    let pace = |ms: f64| (-1.0 / (ms * 0.001 * RATE as f64)).exp();
    let (bites, lets_go, threshold) = (pace(1.0), pace(80.0), 0.35f64);
    let mut level = 0.0f64;
    let mix = (0..LONG)
        .map(|i| {
            let sum = chord[i] + bass[i] + hits[i];
            let now = sum.abs() as f64;
            let pace = if now > level { bites } else { lets_go };
            level = pace * level + (1.0 - pace) * now;
            sum * (level / threshold).max(1.0).powf(-0.75) as f32
        })
        .collect();
    let hits = (0..LONG)
        .map(|i| if i >= late { hits[i - late] } else { 0.0 })
        .collect();
    (mix, hits, bass)
}
