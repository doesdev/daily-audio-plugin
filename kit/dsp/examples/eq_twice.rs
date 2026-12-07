// A measurement, not a test: the equaliser run at twice the rate
// through the kit's oversampler, for docs/eq.md.
use kit_dsp::{Bend, Eq, EqBand, EqShape, Oversampled};
use std::time::Instant;

#[derive(Clone, Copy)]
struct Nothing;
impl Bend for Nothing {
    fn retune(&mut self, _rate: f32) {}
}

fn bands(eq: &mut Eq, n: usize) {
    for i in 0..n {
        eq.set(
            i,
            &EqBand {
                on: true,
                shape: EqShape::Bell,
                hz: 100.0 * 2.0f32.powf(i as f32 * 7.0 / n as f32),
                gain_db: if i % 2 == 0 { 4.0 } else { -3.0 },
                q: 1.5,
                ..EqBand::default()
            },
        );
    }
    eq.settle();
}

fn level(y: &[f32], rate: f32, hz: f32) -> f32 {
    let (mut s, mut c) = (0.0f64, 0.0f64);
    for (i, v) in y.iter().enumerate() {
        let p = std::f64::consts::TAU * hz as f64 * i as f64 / rate as f64;
        s += *v as f64 * p.sin();
        c += *v as f64 * p.cos();
    }
    (2.0 * (s * s + c * c).sqrt() / y.len() as f64) as f32
}

fn main() {
    for rate in [44_100.0f32, 48_000.0] {
        let mut over = Oversampled::new(rate, false, Nothing);
        println!("rate {rate}: late by {} samples at twice", {
            // Run once so the delay is the one for twice.
            let _ = over.next(0.0, 0.0, 1, |_, x, _| x);
            over.delay()
        });
        // What the way up and back does to a tone, with nothing between.
        for hz in [1000.0f32, 10_000.0, 16_000.0, 18_000.0, 19_000.0, 20_000.0] {
            let mut over = Oversampled::new(rate, false, Nothing);
            let n = rate as usize;
            let y: Vec<f32> = (0..n)
                .map(|i| {
                    let x = (std::f32::consts::TAU * hz * i as f32 / rate).sin();
                    over.next(x, 0.0, 1, |_, x, _| x)
                })
                .collect();
            let db = 20.0 * level(&y[n / 2..], rate, hz).log10();
            println!("  up and back at {hz} Hz: {db:.2} dB");
        }
        // A band near the top three ways: as it is, at twice the
        // rate through the way up and back, and as it would be with
        // no rate to bend it (run at eight times the rate).
        let shapes = [
            (
                "high shelf +6 at 8 kHz",
                EqShape::HighShelf,
                8000.0,
                6.0,
                0.71,
            ),
            ("bell +6 at 15 kHz", EqShape::Bell, 15_000.0, 6.0, 2.0),
            ("bell -9 at 18 kHz", EqShape::Bell, 18_000.0, -9.0, 4.0),
            ("high cut at 12 kHz", EqShape::HighCut, 12_000.0, 0.0, 0.71),
        ];
        for (name, shape, at, gain_db, q) in shapes {
            let band = EqBand {
                on: true,
                shape,
                hz: at,
                gain_db,
                q,
                ..EqBand::default()
            };
            print!("  {name}:");
            for hz in [10_000.0f32, 16_000.0, 18_000.0, 19_000.0, 20_000.0] {
                let n = rate as usize;
                let tone = |r: f32, i: usize| (std::f32::consts::TAU * hz * i as f32 / r).sin();
                let db = |y: &[f32], r: f32| 20.0 * level(&y[y.len() / 2..], r, hz).log10();
                let mut eq = Eq::new(rate);
                eq.set(0, &band);
                eq.settle();
                let plain: Vec<f32> = (0..n).map(|i| eq.next(tone(rate, i), 0.0).0).collect();
                let mut eq = Eq::new(rate * 2.0);
                eq.set(0, &band);
                eq.settle();
                let mut over = Oversampled::new(rate, false, Nothing);
                let twice: Vec<f32> = (0..n)
                    .map(|i| over.next(tone(rate, i), 0.0, 1, |_, x, _| eq.next(x, 0.0).0))
                    .collect();
                let mut eq = Eq::new(rate * 8.0);
                eq.set(0, &band);
                eq.settle();
                let ideal: Vec<f32> = (0..n * 8)
                    .map(|i| eq.next(tone(rate * 8.0, i), 0.0).0)
                    .collect();
                let want = db(&ideal, rate * 8.0);
                print!(
                    " {:.0}k {:+.2}/{:+.2}",
                    hz / 1000.0,
                    db(&plain, rate) - want,
                    db(&twice, rate) - want
                );
            }
            println!("  (as it is / at twice, dB from true)");
        }
        // What it costs: eight bells, as they are and at twice.
        let n = 2_000_000usize;
        let x: Vec<f32> = (0..n)
            .map(|i| ((i * 7919) % 2001) as f32 / 1000.0 - 1.0)
            .collect();
        for count in [1usize, 8] {
            let mut eq = Eq::new(rate);
            bands(&mut eq, count);
            let t = Instant::now();
            let mut sum = 0.0f32;
            for v in &x {
                sum += eq.next(*v, *v).0;
            }
            let plain = t.elapsed().as_nanos() as f64 / n as f64;
            let mut eq = Eq::new(rate * 2.0);
            bands(&mut eq, count);
            let mut over = [Oversampled::new(rate, false, Nothing); 2];
            let mut other = Eq::new(rate * 2.0);
            bands(&mut other, count);
            let t = Instant::now();
            for v in &x {
                // Two sides, each up and back, as a stereo plugin would.
                sum += over[0].next(*v, 0.0, 1, |_, x, _| eq.next(x, x).0);
                sum += over[1].next(*v, 0.0, 1, |_, x, _| other.next(x, x).1);
            }
            let twice = t.elapsed().as_nanos() as f64 / n as f64;
            let core = |ns: f64| 100.0 * ns * rate as f64 / 1e9;
            println!(
                "  {count} bands: {plain:.0} ns a sample ({:.2}% of a core) as it is, {twice:.0} ns ({:.2}%) at twice [{sum}]",
                core(plain),
                core(twice)
            );
        }
    }
}
