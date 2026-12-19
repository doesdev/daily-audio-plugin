//! Renders the demos someone listens to before trusting the tests:
//! `cargo run -p roshambo --example roshambo-demo -- OUT_DIR` writes one
//! WAV a thing worth hearing. There is no dry sound to set one against:
//! where it helps, the same keys come first with Losers at 0, which is
//! the chord with nobody losing.

use kit::{Event, Plugin, Runner};
use kit_test::wav;
use roshambo::{
    INNER, LOSERS, ORDER, OVERLAP, OVERTONES, RELEASE, RESTS, Roshambo, STRIKE, TONE, TURN, WEIGHT,
    WIDTH,
};
use std::path::PathBuf;

const RATE: f32 = 48_000.0;
const BLOCK: usize = 512;

// A key down at one time and up at another, in seconds.
type Note = (f32, f32, u8, u8);
type Demo = (&'static str, Vec<(usize, f64)>, Vec<Note>, bool);

fn chord(from: f32, to: f32, keys: &[u8], velocity: u8) -> Vec<Note> {
    keys.iter().map(|k| (from, to, *k, velocity)).collect()
}

fn played(settings: &[(usize, f64)], notes: &[Note], seconds: f32) -> Vec<Vec<f32>> {
    let mut runner = Runner::<Roshambo>::new(RATE, BLOCK);
    for &(index, plain) in settings {
        runner.params[index] = Roshambo::PARAMS[index].normalized(plain);
    }
    let mut events: Vec<(usize, [u8; 3])> = notes
        .iter()
        .flat_map(|(from, to, key, velocity)| {
            [
                ((from * RATE) as usize, [0x90, *key, *velocity]),
                ((to * RATE) as usize, [0x80, *key, 0]),
            ]
        })
        .collect();
    events.sort_by_key(|e| e.0);
    let frames = (seconds * RATE) as usize;
    let mut out = vec![Vec::new(), Vec::new()];
    let mut start = 0;
    while start < frames {
        let n = (frames - start).min(BLOCK);
        for (at, data) in events.iter().filter(|e| (start..start + n).contains(&e.0)) {
            runner.push(Event {
                offset: (at - start) as u32,
                data: *data,
            });
        }
        for (ch, made) in runner.render(&[], n, n).into_iter().enumerate() {
            out[ch].extend(made);
        }
        start += n;
    }
    out
}

fn main() -> std::io::Result<()> {
    let out = std::env::args()
        .nth(1)
        .unwrap_or_else(|| "target/demos/roshambo".into());
    let changes = [
        chord(0.0, 4.8, &[45, 57, 60, 64, 71], 90),
        chord(5.0, 9.8, &[41, 57, 60, 65, 72], 90),
        chord(10.0, 15.0, &[43, 55, 59, 62, 69], 90),
    ]
    .concat();
    let demos: Vec<Demo> = vec![
        ("nobody-wins", vec![(TURN, 300.0)], changes.clone(), true),
        (
            "melting",
            vec![
                (TURN, 1400.0),
                (OVERLAP, 100.0),
                (STRIKE, 20.0),
                (RELEASE, 2500.0),
                (WIDTH, 100.0),
            ],
            changes,
            false,
        ),
        (
            "quick-with-rests",
            vec![
                (TURN, 110.0),
                (OVERLAP, 10.0),
                (RESTS, 2.0),
                (LOSERS, -60.0),
                (TONE, 65.0),
                (OVERTONES, 0.0),
            ],
            chord(0.0, 9.0, &[50, 57, 62, 65, 69, 76], 100),
            false,
        ),
        (
            "a-hard-key-holds-on",
            vec![(TURN, 260.0), (WEIGHT, 55.0), (OVERLAP, 20.0)],
            vec![
                (0.0, 10.0, 52, 70),
                (0.0, 10.0, 59, 127),
                (0.0, 10.0, 64, 70),
                (0.0, 10.0, 67, 90),
            ],
            false,
        ),
        (
            "a-soft-key-stops-it-and-lets-go",
            vec![(TURN, 220.0), (WEIGHT, 100.0), (OVERLAP, 20.0)],
            vec![
                (0.0, 10.0, 57, 127),
                (3.0, 6.5, 59, 12),
                (0.0, 10.0, 61, 120),
                (0.0, 10.0, 64, 120),
            ],
            false,
        ),
        (
            "one-note-and-its-overtones",
            vec![(OVERTONES, 100.0), (INNER, 420.0), (TONE, 70.0)],
            vec![
                (0.0, 3.8, 45, 100),
                (4.0, 7.8, 52, 100),
                (8.0, 11.0, 50, 100),
            ],
            false,
        ),
        (
            "joining-one-at-a-time",
            vec![(TURN, 240.0), (ORDER, 2.0), (OVERLAP, 25.0)],
            vec![
                (0.0, 11.0, 57, 100),
                (1.5, 11.0, 69, 100),
                (3.5, 11.0, 64, 100),
                (5.5, 11.0, 72, 100),
                (7.5, 11.0, 62, 100),
            ],
            false,
        ),
    ];

    for (name, settings, notes, beside) in demos {
        let seconds = notes.iter().fold(0.0f32, |m, n| m.max(n.1)) + 2.5;
        let mut whole = vec![Vec::new(), Vec::new()];
        if beside {
            let still = [settings.as_slice(), &[(LOSERS, 0.0)]].concat();
            for (ch, x) in played(&still, &notes, seconds).into_iter().enumerate() {
                whole[ch].extend(x);
            }
        }
        for (ch, x) in played(&settings, &notes, seconds).into_iter().enumerate() {
            whole[ch].extend(x);
        }
        let file = PathBuf::from(&out).join(format!("{name}.wav"));
        wav::write(&file, RATE as u32, &whole)?;
        println!("{}", file.display());
    }
    Ok(())
}
