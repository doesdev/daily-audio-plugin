//! Renders the demos someone listens to before trusting the tests:
//! `cargo run -p kit-room --example kit-room-demo -- OUT_DIR` writes one WAV a
//! setting worth hearing, each the dry signal then the same through
//! the plugin.

use kit::{Plugin, Runner};
use kit_room::{DECAY, KitRoom, MIX, SIZE};
use kit_test::{signals, wav};
use std::path::PathBuf;

const RATE: f32 = 48_000.0;

fn main() -> std::io::Result<()> {
    let out = std::env::args()
        .nth(1)
        .unwrap_or_else(|| "target/demos/kit-room".into());
    let dry = signals::sung(RATE);
    // Each at a Mix a room is used at, the voice first and then in
    // the room.
    let demos: [(&str, &[(usize, f64)]); 4] = [
        ("a-hall", &[(MIX, 35.0)]),
        (
            "a-small-bright-room",
            &[
                (SIZE, 40.0),
                (DECAY, 0.5),
                (DECAY + 1, 0.6),
                (DECAY + 2, 0.6),
                (DECAY + 3, 0.6),
                (DECAY + 4, 0.5),
                (MIX, 35.0),
            ],
        ),
        (
            "long-and-dark",
            &[
                (SIZE, 160.0),
                (DECAY, 5.0),
                (DECAY + 1, 4.0),
                (DECAY + 2, 3.0),
                (DECAY + 3, 1.2),
                (DECAY + 4, 0.5),
                (MIX, 35.0),
            ],
        ),
        ("the-room-alone", &[(MIX, 100.0)]),
    ];

    for (name, settings) in demos {
        let mut runner = Runner::<KitRoom>::new(RATE, 512);
        for &(index, plain) in settings {
            runner.params[index] = KitRoom::PARAMS[index].normalized(plain);
        }
        let wet = runner.render(std::slice::from_ref(&dry), dry.len(), 512);
        let both: Vec<Vec<f32>> = wet
            .iter()
            .map(|ch| dry.iter().chain(ch).copied().collect())
            .collect();
        let file = PathBuf::from(&out).join(format!("{name}.wav"));
        wav::write(&file, RATE as u32, &both)?;
        println!("{}", file.display());
    }
    Ok(())
}
