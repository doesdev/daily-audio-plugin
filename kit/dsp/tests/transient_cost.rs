//! What the kit's reading of transients and its split cost, as a
//! plugin would have them: built without the tests' own extras.
//! `cargo test --release -p kit-dsp --test transient_cost -- --ignored --nocapture`

use kit_dsp::{TransientSplit, Transients};

const RATE: f32 = 48_000.0;

// The same noise every time.
struct Noise(u64);
impl Noise {
    fn next(&mut self) -> f32 {
        self.0 = self
            .0
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        ((self.0 >> 40) as f32 / (1u64 << 23) as f32) - 1.0
    }
}

// A second of sound: a chord, some hiss, and a burst of noise every
// fifth of a second.
fn sound() -> Vec<f32> {
    let mut noise = Noise(3);
    (0..RATE as usize)
        .map(|i| {
            let t = i as f32 / RATE;
            let chord: f32 = [220.0, 277.18, 329.63, 880.0]
                .iter()
                .map(|hz| 0.08 * (std::f32::consts::TAU * hz * t).sin())
                .sum();
            let since = (i % 9_600) as f32 / RATE;
            chord + noise.next() * (0.02 + 0.5 * (-since / 0.02).exp())
        })
        .collect()
}

// The quickest of twenty passes, in ns a sample, and the slowest
// 16 samples of the pass that was paused least, as a share of the
// time 16 samples last.
fn timed(mut next: impl FnMut(f32) -> f32) -> (f64, f64) {
    let sound = sound();
    let (mut best, mut worst, mut sum) = (f64::MAX, f64::MAX, 0.0f32);
    for _ in 0..20 {
        let began = std::time::Instant::now();
        let mut slowest = 0.0f64;
        for block in sound.chunks(16) {
            let at = std::time::Instant::now();
            for x in block {
                sum += next(*x);
            }
            slowest = slowest.max(at.elapsed().as_secs_f64());
        }
        best = best.min(began.elapsed().as_secs_f64());
        worst = worst.min(slowest);
    }
    assert!(sum.is_finite());
    (
        best * 1e9 / sound.len() as f64,
        worst * 100.0 * RATE as f64 / 16.0,
    )
}

#[test]
#[ignore]
fn what_they_cost() {
    let mut reading = Transients::new(RATE);
    let (ns, worst) = timed(|x| reading.next(x, -x * 0.5).share);
    println!(
        "the reading: {ns:.0} ns a sample, {:.2}% of a core; slowest 16 samples {worst:.1}% of their time",
        ns * RATE as f64 / 1e7
    );
    for within in [1.0, 5.0] {
        let mut split = TransientSplit::new(RATE, within);
        let (ns, worst) = timed(|x| split.next(x, -x * 0.5).strikes[0]);
        println!(
            "the split within {within} ms: {ns:.0} ns a sample, {:.2}% of a core; slowest 16 samples {worst:.1}% of their time",
            ns * RATE as f64 / 1e7
        );
        // With two keys fitted to the sound: the sound itself, a
        // little softer, and its other side.
        let mut split = TransientSplit::new(RATE, within);
        let (ns, worst) = timed(|x| {
            let keys = [[0.7 * x, -0.35 * x], [-0.2 * x, 0.4 * x]];
            split.next_fitted(x, -x * 0.5, keys).strikes[0]
        });
        println!(
            "the split within {within} ms, two keys fitted: {ns:.0} ns a sample, {:.2}% of a core; slowest 16 samples {worst:.1}% of their time",
            ns * RATE as f64 / 1e7
        );
    }
}
