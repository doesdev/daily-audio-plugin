//! Renders the demos someone listens to before trusting the tests:
//! `cargo run -p ballast --example ballast-demo -- OUT_DIR` writes one WAV a
//! setting worth hearing, each the dry signal then the same through
//! the plugin with a low note in bursts routed to its sidechain.

use ballast::{Ballast, IRON, KEY, KEYED, ON};
use kit::{Plugin, Runner};
use kit_test::{signals, wav};
use std::path::PathBuf;

const RATE: f32 = 48_000.0;

fn main() -> std::io::Result<()> {
    let out = std::env::args()
        .nth(1)
        .unwrap_or_else(|| "target/demos/ballast".into());
    let dry = signals::sung(RATE);
    // The key: a 60 Hz note, on for a quarter of a second in every
    // half, as a kick might be.
    let key: Vec<f32> = (0..dry.len())
        .map(|i| {
            let t = i as f32 / RATE;
            let on = (t * 2.0).fract() < 0.5;
            let level = if on { 0.8 } else { 0.0 };
            level * (std::f32::consts::TAU * 60.0 * t).sin()
        })
        .collect();
    let demos: [(&str, &[(usize, f64)]); 4] = [
        ("one-band-keyed", &[(KEY, 1.0)]),
        ("key-not-pushed", &[(KEY, 1.0), (KEYED, 0.0)]),
        (
            "three-bands-keyed",
            &[(KEY, 1.0), (ON, 1.0), (ON + 2, 1.0), (KEYED, 90.0)],
        ),
        (
            "three-bands-keyed-on-steel",
            &[
                (KEY, 1.0),
                (ON, 1.0),
                (ON + 2, 1.0),
                (KEYED, 90.0),
                (IRON, 100.0),
            ],
        ),
    ];

    for (name, settings) in demos {
        let mut runner = Runner::<Ballast>::new(RATE, 512);
        for &(index, plain) in settings {
            runner.params[index] = Ballast::PARAMS[index].normalized(plain);
        }
        let input = vec![dry.clone(), dry.clone(), key.clone(), key.clone()];
        let wet = runner.render(&input, dry.len(), 512);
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
