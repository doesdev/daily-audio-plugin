//! Renders the demos someone listens to before trusting the tests:
//! `cargo run -p quench --example quench-demo -- OUT_DIR` writes one
//! WAV a setting worth hearing. Each plays the same phrase twice: first
//! with a leak too short to quench, so every note holds steady, then
//! with the settings that make it quench and build again.

use kit::{Event, Plugin, Runner};
use kit_test::wav;
use quench::{CHARGE, LEAK, Quench, REGEN, RELEASE, RING, SPREAD, TIE, TOUCH, TUBE_STAGE};
use std::path::PathBuf;

const RATE: f32 = 48_000.0;
const BLOCK: usize = 512;

// Seconds from the start, key, velocity, seconds held.
type Note = (f32, u8, u8, f32);

// Held notes, so the quench has time to be heard, a soft one and a
// hard one on the same key, and a chord left to pulse.
const PHRASE: &[Note] = &[
    (0.0, 45, 70, 2.5),
    (3.0, 57, 40, 1.5),
    (4.75, 57, 127, 1.5),
    (6.5, 64, 90, 1.5),
    (8.5, 45, 100, 4.0),
    (8.5, 52, 90, 4.0),
    (8.5, 57, 85, 4.0),
    (8.5, 64, 80, 4.0),
];
const LENGTH: f32 = 13.5;

fn render(settings: &[(usize, f64)]) -> Vec<Vec<f32>> {
    let mut runner = Runner::<Quench>::new(RATE, BLOCK);
    for &(index, plain) in settings {
        runner.params[index] = Quench::PARAMS[index].normalized(plain);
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
        .unwrap_or_else(|| "target/demos/quench".into());
    let steady = render(&[(LEAK, 5.0)]);
    let demos: [(&str, &[(usize, f64)]); 4] = [
        ("quench", &[]),
        (
            "motorboat",
            &[(REGEN, 400.0), (LEAK, 70.0), (CHARGE, 1.0), (TOUCH, 30.0)],
        ),
        (
            "walking-sides",
            &[(TIE, 0.0), (SPREAD, 100.0), (LEAK, 250.0), (RELEASE, 1.0)],
        ),
        (
            "slow-triode",
            &[
                (TUBE_STAGE, 0.0),
                (LEAK, 700.0),
                (RING, 60.0),
                (TOUCH, 100.0),
            ],
        ),
    ];

    for (name, settings) in demos {
        let wet = render(settings);
        let both: Vec<Vec<f32>> = (0..2)
            .map(|ch| steady[ch].iter().chain(&wet[ch]).copied().collect())
            .collect();
        let file = PathBuf::from(&out).join(format!("{name}.wav"));
        wav::write(&file, RATE as u32, &both)?;
        println!("{}", file.display());
    }
    Ok(())
}
