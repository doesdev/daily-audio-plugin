//! Renders the demos someone listens to before trusting the tests:
//! `cargo run -p out-wide --example out-wide-demo -- OUT_DIR` writes
//! one WAV a setting worth hearing, each the dry sound then the same
//! through the plugin.

use kit_test::wav;
use out_wide::{CLOSE, FILLS, MARGIN, STRAYS, USUAL};
use std::path::PathBuf;

mod sounds;

use sounds::{RATE, bass, drums, play, with};

// A demo: its name, the sound it plays and the settings.
type Demo<'a> = (&'a str, &'a [f32], &'a [(usize, f64)]);

fn main() -> std::io::Result<()> {
    let out = std::env::args()
        .nth(1)
        .unwrap_or_else(|| "target/demos/out-wide".into());
    let (filled, beat, line) = (drums(10, true), drums(10, false), bass(10));
    let demos: [Demo; 5] = [
        // The groove stays in the middle; only the fill in the ninth
        // bar bursts out across the speakers.
        ("drums-only-the-fill-goes-wide", &filled, &[]),
        // The same fill, opened all the way and let close slowly.
        (
            "drums-the-fill-wide-and-slow-to-close",
            &filled,
            &[(STRAYS, 100.0), (CLOSE, 1_500.0)],
        ),
        // The groove a little wide already, and the fill further.
        (
            "drums-a-wide-groove-and-a-wider-fill",
            &filled,
            &[(USUAL, 30.0), (STRAYS, 100.0)],
        ),
        // Accents only: what the drummer hit harder than usual.
        (
            "drums-only-the-harder-hits-go-wide",
            &beat,
            &[(FILLS, 0.0), (MARGIN, 2.0)],
        ),
        // A bass line whose notes played out of the ordinary open.
        ("bass-the-notes-pushed-harder", &line, &[(MARGIN, 2.0)]),
    ];
    for (name, dry, settings) in demos {
        let mut runner = with(settings);
        let [left, right] = play(&mut runner, dry, dry.len());
        let top = left
            .iter()
            .chain(&right)
            .fold(0.0f32, |m, x| m.max(x.abs()));
        let file = PathBuf::from(&out).join(format!("{name}.wav"));
        let chain = |wet: &[f32]| dry.iter().chain(wet).copied().collect();
        wav::write(&file, RATE as u32, &[chain(&left), chain(&right)])?;
        println!("{} (peak {top:.2})", file.display());
    }
    Ok(())
}
