//! Renders the demos someone listens to before trusting the tests:
//! `cargo run -p well-timed --example well-timed-demo -- OUT_DIR` writes
//! one WAV a thing worth hearing, each with a soft tick on every beat so
//! that what is in time can be heard to be. There is no dry sound to set
//! one against: where it helps, the same keys come first as plain sines
//! added up in equal temperament, beating as they like.

use kit::{Event, Plugin, Runner, Transport};
use kit_test::wav;
use std::path::PathBuf;
use well_timed::tuning::hz_of;
use well_timed::{
    ABOVE, AGAINST, APART, ATTACK, BEATS, LANDS, MEET, REACH, RELEASE, TONE, TWIN, WellTimed,
};

const RATE: f32 = 48_000.0;
const BLOCK: usize = 512;

// Beats from the start, beats until it is let go, the keys.
type Chord = (f64, f64, &'static [u8]);
type Demo = (&'static str, f64, Vec<(usize, f64)>, &'static [Chord], bool);

const ONE: &[Chord] = &[(0.0, 15.5, &[45, 52, 57, 61, 64])];
const CHANGES: &[Chord] = &[
    (0.0, 7.8, &[45, 52, 60, 64, 67]),
    (8.0, 15.8, &[41, 53, 57, 60, 67]),
    (16.0, 23.8, &[48, 55, 59, 64, 67]),
    (24.0, 31.8, &[43, 55, 59, 62, 69]),
];
const LINE: &[Chord] = &[
    (0.0, 3.8, &[45]),
    (4.0, 7.8, &[48]),
    (8.0, 11.8, &[52]),
    (12.0, 17.0, &[50]),
];
const JOINING: &[Chord] = &[
    (0.0, 32.0, &[45]),
    (4.3, 32.0, &[52]),
    (12.7, 32.0, &[57]),
    (20.6, 32.0, &[61]),
];

fn played(tempo: f64, settings: &[(usize, f64)], chords: &[Chord], frames: usize) -> [Vec<f32>; 2] {
    let mut runner = Runner::<WellTimed>::new(RATE, BLOCK);
    for &(index, plain) in settings {
        runner.params[index] = WellTimed::PARAMS[index].normalized(plain);
    }
    let at = |beats: f64| (beats * 60.0 / tempo * RATE as f64) as usize;
    let mut events: Vec<(usize, [u8; 3])> = chords
        .iter()
        .flat_map(|&(from, to, keys)| {
            keys.iter()
                .flat_map(move |k| [(at(from), [0x90, *k, 95]), (at(to), [0x80, *k, 0])])
        })
        .collect();
    events.sort_by_key(|e| e.0);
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
        let transport = Transport {
            playing: true,
            tempo: Some(tempo),
            beats: Some(start as f64 / RATE as f64 * tempo / 60.0),
            sample: None,
            ..Transport::default()
        };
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

// The same keys as they stand on any keyboard: overtones falling by
// their number, and nothing moved.
fn tempered(tempo: f64, chords: &[Chord], frames: usize) -> [Vec<f32>; 2] {
    let x: Vec<f32> = (0..frames)
        .map(|i| {
            let t = i as f64 / RATE as f64;
            let beats = t * tempo / 60.0;
            let mut sum = 0.0;
            for &(from, to, keys) in chords {
                let up = ((beats - from) * 12.0).clamp(0.0, 1.0);
                let gone = ((beats - to) * 4.0).clamp(0.0, 1.0);
                if up * (1.0 - gone) <= 0.0 {
                    continue;
                }
                for key in keys {
                    let turn = std::f64::consts::TAU * hz_of(*key) * t;
                    let note: f64 = (1..=8)
                        .map(|k| (turn * k as f64).sin() / (k as f64).powf(1.3))
                        .sum();
                    sum += 0.07 * note * up * (1.0 - gone);
                }
            }
            sum as f32
        })
        .collect();
    [x.clone(), x]
}

fn ticked(mut sound: [Vec<f32>; 2], tempo: f64) -> [Vec<f32>; 2] {
    let beat = (60.0 / tempo * RATE as f64) as usize;
    for side in &mut sound {
        for (i, x) in side.iter_mut().enumerate() {
            let t = (i % beat) as f32 / RATE;
            *x += 0.05 * (std::f32::consts::TAU * 1800.0 * t).sin() * (-t * 220.0).exp();
        }
    }
    sound
}

fn main() -> std::io::Result<()> {
    let out = PathBuf::from(
        std::env::args()
            .nth(1)
            .unwrap_or_else(|| "target/demos/well-timed".into()),
    );
    std::fs::create_dir_all(&out)?;
    let demos: Vec<Demo> = vec![
        ("eighths", 112.0, vec![], ONE, true),
        (
            "nearest-through-changes",
            96.0,
            vec![
                (BEATS, 0.0),
                (MEET, 80.0),
                (ATTACK, 200.0),
                (RELEASE, 1200.0),
            ],
            CHANGES,
            true,
        ),
        (
            "each-twice-as-fast",
            120.0,
            vec![(BEATS, 2.0), (ABOVE, 1.0), (REACH, 30.0), (MEET, 90.0)],
            ONE,
            false,
        ),
        (
            "left-right-left",
            104.0,
            vec![(BEATS, 3.0), (APART, 100.0), (MEET, 95.0), (TONE, 35.0)],
            CHANGES,
            false,
        ),
        (
            "off-the-beat",
            120.0,
            vec![(BEATS, 3.0), (LANDS, 50.0), (MEET, 100.0), (APART, 0.0)],
            ONE,
            false,
        ),
        (
            "triplets-against-the-note-below",
            100.0,
            vec![(BEATS, 6.0), (AGAINST, 1.0), (REACH, 35.0), (MEET, 85.0)],
            CHANGES,
            false,
        ),
        (
            "one-key-at-a-time",
            110.0,
            vec![(TWIN, 100.0), (REACH, 50.0), (TONE, 62.0), (APART, 50.0)],
            LINE,
            false,
        ),
        (
            "joined-off-the-beat-and-still-on-it",
            120.0,
            vec![(BEATS, 3.0), (MEET, 90.0)],
            JOINING,
            false,
        ),
    ];
    for (name, tempo, settings, chords, beside) in demos {
        let beats = chords.iter().fold(0.0f64, |m, c| m.max(c.1)) + 4.0;
        let frames = (beats * 60.0 / tempo * RATE as f64) as usize;
        let mut whole = [Vec::new(), Vec::new()];
        if beside {
            let plain = ticked(tempered(tempo, chords, frames), tempo);
            for (whole, x) in whole.iter_mut().zip(plain) {
                whole.extend(x);
            }
        }
        let made = ticked(played(tempo, &settings, chords, frames), tempo);
        for (whole, x) in whole.iter_mut().zip(made) {
            whole.extend(x);
        }
        let file = out.join(format!("{name}.wav"));
        wav::write(&file, RATE as u32, &whole)?;
        println!("{}", file.display());
    }
    Ok(())
}
