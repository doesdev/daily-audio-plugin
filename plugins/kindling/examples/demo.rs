//! Renders the demos someone listens to before trusting the tests:
//! `cargo run -p kindling --example kindling-demo -- OUT_DIR` writes one
//! WAV a setting worth hearing. Each plays the same phrase twice:
//! first with every cathode warming in a twentieth of a second and
//! cooling in a tenth, so each key is a plain valve oscillator switched
//! on and off, then with the settings that show the warming.

use kindling::{COOL, HEATER, Kindling, OUTPUT, PLATE, REGEN, SUPPLY, TOUCH, WARM};
use kit::{Event, Plugin, Runner};
use kit_test::wav;
use std::path::PathBuf;

const RATE: f32 = 48_000.0;
const BLOCK: usize = 512;

// Seconds from the start, key, velocity, seconds held.
type Note = (f32, u8, u8, f32);

// A slow line on cold keys, then the same few keys again while they
// are still warm, short notes on one key, and a chord held to the end.
const PHRASE: &[Note] = &[
    (0.0, 57, 100, 1.4),
    (1.5, 60, 90, 1.4),
    (3.0, 64, 110, 1.4),
    (4.5, 57, 100, 0.3),
    (4.9, 60, 90, 0.3),
    (5.3, 64, 110, 0.6),
    (6.2, 52, 120, 0.15),
    (6.5, 52, 120, 0.15),
    (6.8, 52, 120, 0.15),
    (7.1, 52, 120, 0.15),
    (7.8, 45, 110, 3.5),
    (7.8, 52, 90, 3.5),
    (7.8, 57, 80, 3.5),
    (7.8, 61, 80, 3.5),
];
const LENGTH: f32 = 14.0;

fn render(settings: &[(usize, f64)]) -> Vec<Vec<f32>> {
    let mut runner = Runner::<Kindling>::new(RATE, BLOCK);
    for &(index, plain) in settings {
        runner.params[index] = Kindling::PARAMS[index].normalized(plain);
    }
    let mut events: Vec<(usize, [u8; 3])> = PHRASE
        .iter()
        .flat_map(|&(at, key, velocity, held)| {
            let on = ((at * RATE) as usize, [0x90, key, velocity]);
            let off = (((at + held) * RATE) as usize, [0x80, key, 0]);
            [on, off]
        })
        .collect();
    events.sort_by_key(|e| e.0);
    let frames = (LENGTH * RATE) as usize;
    let mut out: Vec<Vec<f32>> = (0..2).map(|_| Vec::with_capacity(frames)).collect();
    let mut start = 0;
    while start < frames {
        let n = (frames - start).min(BLOCK);
        for &(at, data) in events.iter().filter(|e| (start..start + n).contains(&e.0)) {
            runner.push(Event {
                offset: (at - start) as u32,
                data,
            });
        }
        let piece = runner.render(&[], n, n);
        out[0].extend_from_slice(&piece[0]);
        out[1].extend_from_slice(&piece[1]);
        start += n;
    }
    out
}

fn main() -> std::io::Result<()> {
    let out = std::env::args()
        .nth(1)
        .unwrap_or_else(|| "target/demos/kindling".into());
    let demos: [(&str, &[(usize, f64)]); 4] = [
        ("warming", &[(OUTPUT, 6.0)]),
        (
            "slow-and-starved",
            &[(OUTPUT, 8.0), (WARM, 2.0), (PLATE, 100.0), (HEATER, 85.0)],
        ),
        (
            "sagging-supply",
            &[(OUTPUT, 6.0), (SUPPLY, 100.0), (WARM, 1.0), (TOUCH, 100.0)],
        ),
        (
            "lingering",
            &[(OUTPUT, 6.0), (COOL, 8.0), (REGEN, 240.0), (WARM, 0.3)],
        ),
    ];

    for (name, settings) in demos {
        let plain = [settings, &[(WARM, 0.05), (COOL, 0.1), (SUPPLY, 0.0)]].concat();
        let (before, after) = (render(&plain), render(settings));
        let both: Vec<Vec<f32>> = (0..2)
            .map(|ch| before[ch].iter().chain(&after[ch]).copied().collect())
            .collect();
        let file = PathBuf::from(&out).join(format!("{name}.wav"));
        wav::write(&file, RATE as u32, &both)?;
        println!("{}", file.display());
    }
    Ok(())
}
