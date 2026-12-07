// A measurement, not a test: the equaliser run at twice the rate
// through the kit's `Twice`, as a render at Best runs it, for
// docs/eq.md.
use kit_dsp::{Eq, EqBand, EqShape, Twice};
use std::time::Instant;

fn bands(eq: &mut Eq, n: usize) {
    for i in 0..n {
        let band = EqBand {
            on: true,
            shape: EqShape::Bell,
            hz: 100.0 * 2.0f32.powf(i as f32 * 7.0 / n as f32),
            gain_db: if i % 2 == 0 { 4.0 } else { -3.0 },
            q: 1.5,
            ..EqBand::default()
        };
        eq.set(i, &band);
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
    for rate in [44_100.0f32, 48_000.0] {
        println!("rate {rate}: late by {} samples", Twice::new(true).delay());
        // A band near the top three ways: as it is, at twice the
        // rate, and as it would be with no rate to bend it (run at
        // eight times the rate). In dB from that last.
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
                let made = |r: f32| {
                    let mut eq = Eq::new(r);
                    eq.set(0, &band);
                    eq.settle();
                    eq
                };
                let mut eq = made(rate);
                let plain: Vec<f32> = (0..n).map(|i| eq.next(tone(rate, i), 0.0).0).collect();
                let (mut eq, mut twice) = (made(rate * 2.0), Twice::new(true));
                let two: Vec<f32> = (0..n)
                    .map(|i| twice.next((tone(rate, i), 0.0), |l, r| eq.next(l, r)).0)
                    .collect();
                let mut eq = made(rate * 8.0);
                let ideal: Vec<f32> = (0..n * 8)
                    .map(|i| eq.next(tone(rate * 8.0, i), 0.0).0)
                    .collect();
                let want = db(&ideal, rate * 8.0);
                let (a, b) = (db(&plain, rate) - want, db(&two, rate) - want);
                print!(" {:.0}k {a:+.2}/{b:+.2}", hz / 1000.0);
            }
            println!("  (as it is / at twice)");
        }
        // What it costs, both sides: bells, as they are and at twice.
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
                sum += eq.next(*v, -*v).0;
            }
            let plain = t.elapsed().as_nanos() as f64 / n as f64;
            let (mut eq, mut twice) = (Eq::new(rate * 2.0), Twice::new(true));
            bands(&mut eq, count);
            let t = Instant::now();
            for v in &x {
                sum += twice.next((*v, -*v), |l, r| eq.next(l, r)).0;
            }
            let two = t.elapsed().as_nanos() as f64 / n as f64;
            let core = |ns: f64| 100.0 * ns * rate as f64 / 1e9;
            println!(
                "  {count} bands: {plain:.0} ns a sample ({:.2}% of a core) as it is, {two:.0} ns ({:.2}%) at twice [{sum}]",
                core(plain),
                core(two)
            );
        }
    }
}
