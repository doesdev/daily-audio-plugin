//! Renders the demos someone listens to before trusting the tests:
//! `cargo run -p hindsight --example hindsight-demo -- OUT_DIR` writes one WAV a
//! setting worth hearing, each the mix as a chain left it and then the
//! same through the plugin.
//!
//! The mix is made (`sounds/mod.rs`).

use hindsight::{ABOVE, BACK, EDGE, HEAR, HEAR_FOUND, HEAR_REST, Hindsight, PER_KEY};
use kit::{Plugin, Runner};
use kit_test::wav;
use std::path::PathBuf;

mod sounds;

use sounds::{RATE, made};

fn main() -> std::io::Result<()> {
    let out = std::env::args()
        .nth(1)
        .unwrap_or_else(|| "target/demos/hindsight".into());
    let (mix, hits, bass) = made(0);
    let second = PER_KEY;
    let demos: [(&str, &[(usize, f64)]); 6] = [
        ("the-hits-given-back", &[(BACK, 100.0)]),
        ("the-hits-given-back-and-more", &[(BACK, 150.0)]),
        (
            "the-bass-filled-in-under-the-kick",
            &[(second + BACK, 100.0)],
        ),
        ("an-edge-on-the-hits", &[(EDGE, 9.0), (ABOVE, 4.0)]),
        ("the-hits-as-found", &[(HEAR, HEAR_FOUND as f64)]),
        ("all-but-the-hits", &[(HEAR, HEAR_REST as f64)]),
    ];

    for (name, settings) in demos {
        let mut runner = Runner::<Hindsight>::new(RATE, 512);
        for &(index, plain) in settings {
            runner.params[index] = Hindsight::PARAMS[index].normalized(plain);
        }
        let input: Vec<Vec<f32>> = [&mix, &mix, &hits, &hits, &bass, &bass]
            .iter()
            .map(|x| x.to_vec())
            .collect();
        let wet = runner.render(&input, mix.len(), 512);
        let both: Vec<Vec<f32>> = wet
            .iter()
            .map(|ch| mix.iter().chain(ch).copied().collect())
            .collect();
        let file = PathBuf::from(&out).join(format!("{name}.wav"));
        wav::write(&file, RATE as u32, &both)?;
        println!("{}", file.display());
    }
    Ok(())
}
