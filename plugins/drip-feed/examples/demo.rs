//! Renders the demos someone listens to before trusting the tests:
//! `cargo run -p drip-feed --example drip-feed-demo -- OUT_DIR` writes
//! one WAV a thing worth hearing. There is no dry sound to set one
//! against: where it helps, the same keys come first with no Unrest,
//! every drop falling evenly, and then with the Unrest that is shown.

use drip_feed::{
    APART, DripFeed, EIGHTH, GIVE, RATE, RING, RISE, RUNG, SIXTEENTH, SLICED, SPLASH, TOUCH,
    UNREST, VOICE, WIDTH,
};
use kit::{Event, Keep, Plugin, Runner, Transport};
use kit_sound::starter;
use kit_test::wav;
use std::path::PathBuf;
use std::sync::Arc;

const HZ: f32 = 48_000.0;
const BLOCK: usize = 512;
const BPM: f64 = 100.0;

// Seconds from the start, how long it is held, the key, how hard.
type Note = (f64, f64, u8, u8);
type Demo = (&'static str, Vec<(usize, f64)>, &'static [Note], bool);

const ONE: &[Note] = &[(0.0, 7.0, 69, 100)];
const CHORD: &[Note] = &[
    (0.0, 10.0, 57, 95),
    (0.0, 10.0, 64, 90),
    (0.0, 10.0, 69, 95),
    (0.0, 10.0, 72, 85),
];
const SOFT_THEN_HARD: &[Note] = &[(0.0, 4.0, 62, 45), (4.5, 4.0, 62, 125)];
const LOW: &[Note] = &[(0.0, 8.0, 45, 110), (0.0, 8.0, 52, 90)];

fn played(settings: &[(usize, f64)], notes: &[Note], sound: Option<&str>) -> [Vec<f32>; 2] {
    let mut runner = Runner::<DripFeed>::new(HZ, BLOCK);
    if let Some(one) = sound.and_then(starter) {
        let keep = Arc::new(Keep::of::<DripFeed>());
        keep.load(one.sound().parts());
        runner.keep(keep);
    }
    for &(index, plain) in settings {
        runner.params[index] = DripFeed::PARAMS[index].normalized(plain);
    }
    let at = |s: f64| (s * HZ as f64) as usize;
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
    let end = notes.iter().fold(0.0f64, |m, n| m.max(n.0 + n.1)) + 2.0;
    let frames = at(end);
    let mut out = [Vec::new(), Vec::new()];
    let mut start = 0;
    let transport = Transport {
        tempo: Some(BPM),
        ..Transport::default()
    };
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
            transport,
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
            .unwrap_or_else(|| "target/demos/drip-feed".into()),
    );
    std::fs::create_dir_all(&out)?;
    let eighth = (RATE, EIGHTH as f64);
    let demos: Vec<Demo> = vec![
        ("long-short-short", vec![eighth, (UNREST, 25.0)], ONE, true),
        ("dotted-pairs", vec![eighth, (UNREST, 60.0)], ONE, true),
        ("never-alike", vec![eighth, (UNREST, 40.0)], ONE, true),
        (
            "a-chord-drifting-apart",
            vec![
                eighth,
                (UNREST, 60.0),
                (APART, 4.0),
                (RING, 700.0),
                (WIDTH, 100.0),
            ],
            CHORD,
            true,
        ),
        (
            "harder-is-more-unrest",
            vec![eighth, (UNREST, 25.0), (TOUCH, 100.0)],
            SOFT_THEN_HARD,
            false,
        ),
        (
            "rain-on-a-low-chord",
            vec![
                (RATE, SIXTEENTH as f64),
                (UNREST, 95.0),
                (RISE, 7.0),
                (GIVE, 120.0),
                (SPLASH, 40.0),
            ],
            LOW,
            true,
        ),
    ];
    for (name, settings, notes, beside) in demos {
        let mut whole = [Vec::new(), Vec::new()];
        if beside {
            let mut even = settings.clone();
            even.push((UNREST, 0.0));
            for (whole, x) in whole.iter_mut().zip(played(&even, notes, None)) {
                whole.extend(x);
            }
        }
        for (whole, x) in whole.iter_mut().zip(played(&settings, notes, None)) {
            whole.extend(x);
        }
        let file = out.join(format!("{name}.wav"));
        wav::write(&file, HZ as u32, &whole)?;
        println!("{}", file.display());
    }
    // What the drops can be made of: the same keys as water, then as
    // each of the kit's sounds rung, then in slices.
    for one in &kit_sound::STARTERS {
        let mut whole = [Vec::new(), Vec::new()];
        for voice in [0, RUNG, SLICED] {
            let settings = [
                eighth,
                (UNREST, 60.0),
                (RING, 600.0),
                (RISE, 0.0),
                (VOICE, voice as f64),
            ];
            let made = played(&settings, SOFT_THEN_HARD, Some(one.key));
            for (whole, x) in whole.iter_mut().zip(made) {
                whole.extend(x);
            }
        }
        let file = out.join(format!("water-then-{}.wav", one.key));
        wav::write(&file, HZ as u32, &whole)?;
        println!("{}", file.display());
    }
    Ok(())
}
