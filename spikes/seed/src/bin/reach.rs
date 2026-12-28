//! How far Drip Feed's own settings take its tone today, as a measure
//! of how far a sound takes it.

use drip_feed::{DripFeed, GIVE, RING, RISE, SPLASH, TOUCH, UNREST};
use seed_spike::heard::{apart, spread, tone};
use seed_spike::sounds::RATE;
use seed_spike::stock::played;
use seed_spike::tap::Note;

const PHRASE: &[Note] = &[(0.0, 4.4, 57, 100), (1.2, 3.2, 64, 85), (2.4, 2.0, 72, 95)];

fn heard(set: &[(usize, f64)]) -> [f64; seed_spike::heard::BANDS] {
    let x = played::<DripFeed>(set, PHRASE, 5.2);
    let x: Vec<f64> = x[0]
        .iter()
        .zip(&x[1])
        .map(|(l, r)| (*l + *r) as f64 * 0.5)
        .collect();
    tone(&x, RATE)
}

fn main() {
    let presets: [&[(usize, f64)]; 8] = [
        &[],
        &[(UNREST, 0.0), (RISE, 2.0), (GIVE, 20.0)],
        &[(UNREST, 25.0)],
        &[(UNREST, 40.0), (RING, 450.0)],
        &[(UNREST, 60.0), (RING, 700.0)],
        &[(UNREST, 20.0), (TOUCH, 100.0)],
        &[
            (UNREST, 95.0),
            (RISE, 7.0),
            (GIVE, 120.0),
            (SPLASH, 40.0),
            (RING, 120.0),
        ],
        &[
            (UNREST, 10.0),
            (RISE, 0.0),
            (GIVE, 0.0),
            (SPLASH, 0.0),
            (RING, 1600.0),
        ],
    ];
    let shipped: Vec<_> = presets.iter().map(|p| heard(p)).collect();
    let (mean, most) = spread(&shipped);
    println!("its eight presets: apart {mean:.1} dB on average, {most:.1} at most");
    let mut seed = 5u32;
    let mut any = |from: f64, to: f64| {
        seed ^= seed << 13;
        seed ^= seed >> 17;
        seed ^= seed << 5;
        from + (to - from) * seed as f64 / u32::MAX as f64
    };
    let tried: Vec<_> = (0..64)
        .map(|_| {
            heard(&[
                (UNREST, any(0.0, 100.0)),
                (RING, 5.0 * 400f64.powf(any(0.0, 1.0))),
                (RISE, any(0.0, 12.0)),
                (GIVE, any(0.0, 200.0)),
                (SPLASH, any(0.0, 100.0)),
            ])
        })
        .collect();
    let (mean, most) = spread(&tried);
    let from = tried.iter().map(|t| apart(t, &shipped[0])).sum::<f64>() / tried.len() as f64;
    println!(
        "64 settings at random: apart {mean:.1} dB on average, {most:.1} at most, {from:.1} from how it opens"
    );
}
