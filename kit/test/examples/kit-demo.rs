//! Renders the kit's own blocks for someone to listen to, since a
//! measure is not an ear: `cargo run -p kit-test --example kit-demo --
//! OUT_DIR` writes a few WAVs of the reverb and of the pitch mover.
//!
//! Each reverb file is the dry sound, then the same with the room at
//! an even mix, then the room alone. Each pitch file is the sung
//! phrase as it is and then moved.

use kit_dsp::{Decay, Reverb, Room, Shape, Shift, Style};
use kit_test::{signals, wav};
use std::path::PathBuf;

const RATE: f32 = 48_000.0;

// Four hits a second apart, each a thump with a crack on top: a room
// is easiest to judge on something short.
fn hits() -> Vec<f32> {
    let mut seed = 0x1234_5678u32;
    (0..(RATE * 4.0) as usize)
        .map(|n| {
            seed ^= seed << 13;
            seed ^= seed >> 17;
            seed ^= seed << 5;
            let noise = seed as f32 / u32::MAX as f32 * 2.0 - 1.0;
            let t = (n % RATE as usize) as f32 / RATE;
            let thump = (std::f32::consts::TAU * (60.0 + 90.0 * (-t * 40.0).exp()) * t).sin();
            0.6 * thump * (-t * 18.0).exp() + 0.35 * noise * (-t * 45.0).exp()
        })
        .collect()
}

// The sound, then the sound in the room, then the room alone, with
// its tail left to die.
fn in_room(sound: &[f32], room: &Room) -> Vec<Vec<f32>> {
    let mut reverb = Reverb::new(RATE);
    reverb.set(room);
    reverb.reset();
    let longest = room
        .decay
        .points()
        .iter()
        .fold(0.0f32, |a, point| a.max(point.secs));
    let tail = (RATE * (longest + 0.5)) as usize;
    let gap = (RATE * 0.5) as usize;
    let wet: (Vec<f32>, Vec<f32>) = sound
        .iter()
        .copied()
        .chain(std::iter::repeat_n(0.0, tail))
        .map(|x| reverb.next(x, x))
        .unzip();
    let dry_at = |i: usize| sound.get(i).copied().unwrap_or(0.0);
    let n = sound.len() + tail;
    let mut out = [Vec::new(), Vec::new()];
    for (side, wet) in [&wet.0, &wet.1].into_iter().enumerate() {
        out[side].extend((0..sound.len() + gap).map(dry_at));
        out[side].extend((0..n).map(|i| 0.6 * dry_at(i) + 0.6 * wet[i]));
        out[side].extend((0..n).map(|i| wet[i]));
    }
    out.into()
}

fn moved(sound: &[f32], ratio: f32) -> Vec<f32> {
    let mut shift = Shift::new(RATE, 70.0, 1100.0);
    let tail = shift.late();
    sound
        .iter()
        .copied()
        .chain(std::iter::repeat_n(0.0, tail))
        .map(|x| shift.next(x, ratio))
        .collect()
}

// A room heard from near enough for its walls to be told apart.
fn walls(shape: Shape) -> Room {
    Room {
        distance: 0.4,
        decay: [1.6, 1.5, 1.4, 1.1, 0.6].into(),
        shape: Some(shape),
        ..Room::default()
    }
}

fn main() -> std::io::Result<()> {
    let out = PathBuf::from(std::env::args().nth(1).unwrap_or_else(|| ".".to_string()));
    std::fs::create_dir_all(&out)?;
    let rooms = [
        ("hall", Room::default()),
        (
            "small-bright",
            Room {
                size: 0.4,
                decay: [0.5, 0.6, 0.6, 0.6, 0.5].into(),
                ..Room::default()
            },
        ),
        (
            "long-dark",
            Room {
                size: 1.5,
                decay: [5.0, 4.0, 3.0, 1.2, 0.5].into(),
                ..Room::default()
            },
        ),
        (
            // Ten points an octave apart: a long, even room with the
            // boom round 125 Hz and the ring round 2 kHz taken out.
            "drawn",
            Room {
                decay: Decay::at(&[
                    (31.5, 2.6),
                    (63.0, 2.6),
                    (125.0, 1.2),
                    (250.0, 2.6),
                    (500.0, 2.6),
                    (1000.0, 2.6),
                    (2000.0, 1.3),
                    (4000.0, 2.4),
                    (8000.0, 1.8),
                    (16_000.0, 1.0),
                ]),
                ..Room::default()
            },
        ),
        (
            "hall-still",
            Room {
                wander: 0.0,
                ..Room::default()
            },
        ),
        (
            "plate",
            Room {
                decay: [2.4, 2.4, 2.2, 1.6, 0.8].into(),
                style: Style::Plate,
                ..Room::default()
            },
        ),
        (
            "seventies",
            Room {
                style: Style::Seventies,
                ..Room::default()
            },
        ),
        (
            "eighties",
            Room {
                style: Style::Eighties,
                ..Room::default()
            },
        ),
        ("walls-box", walls(Shape::Box)),
        ("walls-long", walls(Shape::Long)),
        ("walls-fan", walls(Shape::Fan)),
        ("walls-round", walls(Shape::Round)),
        ("walls-passage", walls(Shape::Passage)),
    ];
    let voice = signals::sung(RATE);
    for (name, room) in &rooms {
        for (what, sound) in [("hits", hits()), ("voice", voice.clone())] {
            let path = out.join(format!("reverb-{name}-{what}.wav"));
            wav::write(&path, RATE as u32, &in_room(&sound, room))?;
            println!("{}", path.display());
        }
    }
    let gap = vec![0.0; (RATE * 0.4) as usize];
    for (name, ratio) in [
        ("fifth-up", 1.4983),
        ("fourth-down", 0.7492),
        ("octave-up", 2.0),
    ] {
        let both = [voice.clone(), gap.clone(), moved(&voice, ratio)].concat();
        let path = out.join(format!("pitch-{name}.wav"));
        wav::write(&path, RATE as u32, &[both.clone(), both])?;
        println!("{}", path.display());
    }
    Ok(())
}
