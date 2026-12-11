//! Renders the demos someone listens to before trusting the tests:
//! `cargo run -p inrush --example inrush-demo -- OUT_DIR` writes one
//! WAV a setting worth hearing. Each plays the same phrase twice:
//! first with every key switched on at the peak of its voltage and no
//! memory, so each note is its hum and nothing more, then with the
//! settings that show the inrush.

use inrush::{
    FILL, INRUSH, Inrush, LOOSE, MEMORY, OUTPUT, RELEASE, SETTLE, STACK, STACK_DECAY, TOUCH,
};
use kit::{Event, Plugin, Runner};
use kit_test::wav;
use std::path::PathBuf;

const RATE: f32 = 48_000.0;
const BLOCK: usize = 512;

// Seconds from the start, key, velocity, seconds held.
type Note = (f32, u8, u8, f32);

// A low line, each note held a while, then the same key struck again
// and again, short, so the core's memory is heard, and a chord that
// is held to the end.
const PHRASE: &[Note] = &[
    (0.0, 33, 110, 0.9),
    (1.0, 36, 90, 0.9),
    (2.0, 40, 120, 0.9),
    (3.0, 31, 127, 1.4),
    (4.6, 45, 100, 0.13),
    (4.85, 45, 100, 0.13),
    (5.1, 45, 100, 0.13),
    (5.35, 45, 100, 0.13),
    (5.6, 45, 100, 0.13),
    (5.85, 45, 100, 0.13),
    (6.4, 45, 110, 3.0),
    (6.4, 52, 90, 3.0),
    (6.4, 57, 80, 3.0),
    (6.4, 61, 80, 3.0),
];
const LENGTH: f32 = 10.0;

fn render(settings: &[(usize, f64)]) -> Vec<Vec<f32>> {
    let mut runner = Runner::<Inrush>::new(RATE, BLOCK);
    for &(index, plain) in settings {
        runner.params[index] = Inrush::PARAMS[index].normalized(plain);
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
        .unwrap_or_else(|| "target/demos/inrush".into());
    // Every demo is turned up: a held hum sits far under its inrush.
    let demos: [(&str, &[(usize, f64)]); 4] = [
        ("switched-on", &[(OUTPUT, 12.0)]),
        (
            "long-growl",
            &[(OUTPUT, 12.0), (INRUSH, 100.0), (SETTLE, 1500.0)],
        ),
        (
            "full-and-rattling",
            &[
                (OUTPUT, 0.0),
                (FILL, 100.0),
                (LOOSE, 70.0),
                (STACK, 1200.0),
                (STACK_DECAY, 80.0),
            ],
        ),
        (
            "remembering",
            &[
                (OUTPUT, 12.0),
                (INRUSH, 40.0),
                (MEMORY, 100.0),
                (TOUCH, 0.0),
                (RELEASE, 40.0),
            ],
        ),
    ];

    for (name, settings) in demos {
        let plain = [settings, &[(INRUSH, 0.0), (MEMORY, 0.0)]].concat();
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
