//! The sound the demos and the pictures play: a loud bar of a mix,
//! made here so nothing recorded is in the repository. A kick on every
//! beat over a held bass, a snare on two and four, hats on the half
//! beat and two notes held, its highest sample at full scale.

pub const RATE: f32 = 48_000.0;

pub fn made_mix(seconds: f32) -> Vec<f32> {
    let n = (seconds * RATE) as usize;
    let mut seed = 0x2545_F491u32;
    let mut noise = move || {
        seed ^= seed << 13;
        seed ^= seed >> 17;
        seed ^= seed << 5;
        seed as f32 / u32::MAX as f32 * 2.0 - 1.0
    };
    let tau = std::f32::consts::TAU;
    let x: Vec<f32> = (0..n)
        .map(|i| {
            let t = i as f32 / RATE;
            let beat = (t * 2.0).fract() / 2.0;
            let half = (t * 4.0).fract() / 4.0;
            let bar = (t / 2.0).fract() * 2.0;
            let kick = (tau * 55.0 * beat).sin() * (-beat * 25.0).exp();
            let bass = 0.45 * (tau * 41.2 * t).sin();
            let snare = if (0.5..1.0).contains(&bar) || bar >= 1.5 {
                0.35 * noise() * (-(bar.fract() * 2.0).fract() * 30.0).exp()
            } else {
                0.0
            };
            let hats = 0.12 * noise() * (-half * 60.0).exp();
            let keys = 0.15 * ((tau * 440.0 * t).sin() + (tau * 659.3 * t).sin());
            kick + bass + snare + hats + keys
        })
        .collect();
    let top = x.iter().fold(0.0f32, |m, v| m.max(v.abs()));
    x.into_iter().map(|v| v / top).collect()
}
