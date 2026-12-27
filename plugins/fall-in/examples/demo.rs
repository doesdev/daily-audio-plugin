//! Renders the demos someone listens to before trusting the tests:
//! `cargo run -p fall-in --example fall-in-demo -- OUT_DIR` writes one
//! WAV a thing worth hearing. There is no dry sound to set one against:
//! where it helps, the same keys come first with no pull at all, the
//! body as it rings by itself, and then falling in.

use fall_in::law::{BAR, BOWL, DRUM, WIRE};
use fall_in::{BODY, BRIGHT, DECAY, FallIn, HOLD, OWN, PULL, SETTLE, STRAY};
use kit::{Event, Keep, Plugin, Runner, Transport};
use kit_sound::starter;
use kit_test::wav;
use std::path::PathBuf;
use std::sync::Arc;

const RATE: f32 = 48_000.0;
const BLOCK: usize = 512;

// Seconds from the start, how long it is held, the key, how hard.
type Note = (f64, f64, u8, u8);
type Demo = (&'static str, Vec<(usize, f64)>, &'static [Note], bool);

const LINE: &[Note] = &[
    (0.0, 4.0, 57, 100),
    (4.5, 4.0, 64, 100),
    (9.0, 4.0, 52, 100),
];
const LOW: &[Note] = &[(0.0, 7.0, 45, 110), (7.5, 7.0, 52, 110)];
const SOFT_THEN_HARD: &[Note] = &[(0.0, 4.5, 57, 40), (5.0, 4.5, 57, 127), (10.0, 4.5, 57, 70)];
const CHORD: &[Note] = &[
    (0.0, 9.0, 45, 105),
    (0.0, 9.0, 52, 95),
    (0.0, 9.0, 57, 95),
    (0.0, 9.0, 61, 90),
];
const RUN: &[Note] = &[
    (0.0, 0.4, 57, 100),
    (0.5, 0.4, 60, 95),
    (1.0, 0.4, 64, 100),
    (1.5, 0.4, 67, 95),
    (2.0, 4.0, 69, 110),
    (6.5, 0.4, 69, 100),
    (7.0, 0.4, 67, 95),
    (7.5, 0.4, 64, 100),
    (8.0, 4.0, 57, 110),
];

fn played(settings: &[(usize, f64)], notes: &[Note], sound: Option<&str>) -> [Vec<f32>; 2] {
    let mut runner = Runner::<FallIn>::new(RATE, BLOCK);
    if let Some(one) = sound.and_then(starter) {
        let keep = Arc::new(Keep::of::<FallIn>());
        keep.load(one.sound().parts());
        runner.keep(keep);
    }
    for &(index, plain) in settings {
        runner.params[index] = FallIn::PARAMS[index].normalized(plain);
    }
    let at = |s: f64| (s * RATE as f64) as usize;
    let mut events: Vec<(usize, [u8; 3])> = notes
        .iter()
        .flat_map(|&(from, held, key, velocity)| {
            [
                (at(from), [0x90, key, velocity]),
                (at(from + held), [0x80, key, 0]),
            ]
        })
        .collect();
    events.sort_by_key(|e| e.0);
    let end = notes.iter().fold(0.0f64, |m, n| m.max(n.0 + n.1)) + 1.5;
    let frames = at(end);
    let mut out = [Vec::new(), Vec::new()];
    let mut start = 0;
    while start < frames {
        let n = (frames - start).min(BLOCK);
        for (at, data) in events.iter().filter(|e| (start..start + n).contains(&e.0)) {
            runner.push(Event {
                offset: (at - start) as u32,
                data: *data,
            });
        }
        runner.run(
            n,
            Transport::default(),
            |_, _, _| {},
            |ch, _, from| out[ch].extend_from_slice(from),
            |_| {},
        );
        start += n;
    }
    out
}

fn main() -> std::io::Result<()> {
    let out = PathBuf::from(
        std::env::args()
            .nth(1)
            .unwrap_or_else(|| "target/demos/fall-in".into()),
    );
    std::fs::create_dir_all(&out)?;
    let body = |b: usize| (BODY, b as f64);
    let demos: Vec<Demo> = vec![
        ("a-bowl-falls-in", vec![body(BOWL)], LINE, true),
        (
            "a-bar-becomes-a-tone",
            vec![body(BAR), (PULL, 100.0), (SETTLE, 3000.0), (DECAY, 12.0)],
            LOW,
            true,
        ),
        (
            "a-drumhead-finds-its-note",
            vec![body(DRUM), (PULL, 100.0), (SETTLE, 900.0), (BRIGHT, 75.0)],
            LINE,
            true,
        ),
        (
            "a-wire-half-caught",
            vec![body(WIRE), (PULL, 45.0), (SETTLE, 2500.0)],
            LINE,
            true,
        ),
        (
            "harder-holds-out",
            vec![body(BOWL), (PULL, 100.0), (SETTLE, 700.0), (HOLD, 100.0)],
            SOFT_THEN_HARD,
            false,
        ),
        (
            "a-chord-comes-to-the-middle",
            vec![body(BOWL), (PULL, 90.0), (SETTLE, 4000.0), (STRAY, 100.0)],
            CHORD,
            true,
        ),
        (
            "some-never-caught",
            vec![body(BAR), (PULL, 55.0), (SETTLE, 1500.0), (STRAY, 100.0)],
            LINE,
            false,
        ),
        (
            "quick-notes-stay-bells",
            vec![body(BOWL), (SETTLE, 2500.0), (HOLD, 70.0)],
            RUN,
            false,
        ),
    ];
    for (name, settings, notes, beside) in demos {
        let mut whole = [Vec::new(), Vec::new()];
        if beside {
            let mut free = settings.clone();
            free.push((PULL, 0.0));
            for (whole, x) in whole.iter_mut().zip(played(&free, notes, None)) {
                whole.extend(x);
            }
        }
        for (whole, x) in whole.iter_mut().zip(played(&settings, notes, None)) {
            whole.extend(x);
        }
        let file = out.join(format!("{name}.wav"));
        wav::write(&file, RATE as u32, &whole)?;
        println!("{}", file.display());
    }
    // A bowl, then each of the kit's sounds: as it rings by itself, and
    // falling in.
    for one in &kit_sound::STARTERS {
        let settle = [(PULL, 100.0), (SETTLE, 3000.0), (DECAY, 10.0)];
        let own = [settle.as_slice(), &[(OWN, 1.0)]].concat();
        let free = [own.as_slice(), &[(PULL, 0.0)]].concat();
        let mut whole = played(&settle, LINE, None);
        for more in [&free, &own] {
            for (whole, x) in whole.iter_mut().zip(played(more, LINE, Some(one.key))) {
                whole.extend(x);
            }
        }
        let file = out.join(format!("a-bowl-then-{}.wav", one.key));
        wav::write(&file, RATE as u32, &whole)?;
        println!("{}", file.display());
    }
    Ok(())
}
