//! Renders the demos someone listens to before trusting the tests:
//! `cargo run -p wound-bells --example wound-bells-demo -- OUT_DIR`
//! writes one WAV a setting worth hearing. Each plays the same phrase
//! twice: first with no drive, so every key rings at its pitch however
//! hard it is struck, then with the settings that show the core. Then
//! one for each of the kit's sounds: the bars as it opens, the sound
//! with no drive, and the sound on the core.

use kit::{Event, Keep, Plugin, Runner};
use kit_sound::{STARTERS, starter};
use kit_test::wav;
use std::path::PathBuf;
use std::sync::Arc;
use wound_bells::{BELL, BODY, DRIVE, DRUM, IRON, MALLET, OWN, PLAIN, RING, SHARE, WoundBells};

const RATE: f32 = 48_000.0;
const BLOCK: usize = 512;

// Seconds from the start, key, velocity, seconds held.
type Note = (f32, u8, u8, f32);

// A soft high chord left to ring, a hard low note under it that pulls
// it up and lets it back down, the same key soft then hard, and a run
// that ends on a hard low note under a ringing chord.
const PHRASE: &[Note] = &[
    (0.0, 72, 50, 4.0),
    (0.0, 76, 45, 4.0),
    (0.0, 79, 45, 4.0),
    (1.2, 36, 127, 3.0),
    (4.5, 57, 40, 1.0),
    (5.5, 57, 127, 1.5),
    (7.5, 60, 70, 0.3),
    (7.8, 64, 70, 0.3),
    (8.1, 67, 70, 0.3),
    (8.4, 72, 70, 2.5),
    (8.4, 76, 60, 2.5),
    (9.0, 40, 120, 2.5),
];
const LENGTH: f32 = 12.0;

fn render(settings: &[(usize, f64)], sound: Option<&str>) -> Vec<Vec<f32>> {
    let mut runner = Runner::<WoundBells>::new(RATE, BLOCK);
    if let Some(one) = sound.and_then(starter) {
        let keep = Arc::new(Keep::of::<WoundBells>());
        keep.load(one.sound().parts());
        runner.keep(keep);
    }
    for &(index, plain) in settings {
        runner.params[index] = WoundBells::PARAMS[index].normalized(plain);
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
        .unwrap_or_else(|| "target/demos/wound-bells".into());
    let demos: [(&str, &[(usize, f64)]); 4] = [
        ("bars-on-one-core", &[]),
        (
            "bells-pulled-hard",
            &[(BODY, BELL as f64), (DRIVE, 35.0), (RING, 5.0)],
        ),
        (
            "drums-on-steel",
            &[
                (BODY, DRUM as f64),
                (IRON, 60.0),
                (DRIVE, 40.0),
                (RING, 1.2),
                (MALLET, 3.0),
            ],
        ),
        (
            "plain-each-its-own",
            &[(BODY, PLAIN as f64), (SHARE, 0.0), (DRIVE, 35.0)],
        ),
    ];

    for (name, settings) in demos {
        let still = [settings, &[(DRIVE, 0.0)]].concat();
        let (before, after) = (render(&still, None), render(settings, None));
        let both: Vec<Vec<f32>> = (0..2)
            .map(|ch| before[ch].iter().chain(&after[ch]).copied().collect())
            .collect();
        let file = PathBuf::from(&out).join(format!("{name}.wav"));
        wav::write(&file, RATE as u32, &both)?;
        println!("{}", file.display());
    }
    for one in &STARTERS {
        let own = [(OWN, 1.0)];
        let parts = [
            render(&[], None),
            render(&[own.as_slice(), &[(DRIVE, 0.0)]].concat(), Some(one.key)),
            render(&own, Some(one.key)),
        ];
        let whole: Vec<Vec<f32>> = (0..2)
            .map(|ch| parts.iter().flat_map(|p| p[ch].iter().copied()).collect())
            .collect();
        let file = PathBuf::from(&out).join(format!("bars-then-{}.wav", one.key));
        wav::write(&file, RATE as u32, &whole)?;
        println!("{}", file.display());
    }
    Ok(())
}
