//! Renders the demos someone listens to before trusting the tests:
//! `cargo run -p second-wind --example second-wind-demo -- OUT_DIR`
//! writes one WAV a setting worth hearing, each the dry sound then the
//! same through the plugin.

use kit::{Plugin, Runner};
use kit_test::wav;
use second_wind::{DEPTH, FALL, FIRST, LENGTH, MIX, REPEATS, SPREAD, SecondWind, TONE};
use std::path::PathBuf;

mod sounds;

use sounds::{RATE, beat, plucks};

// A demo: its name, the sound it plays and the settings it plays it at.
type Demo<'a> = (&'a str, &'a [f32], &'a [(usize, f64)]);

fn main() -> std::io::Result<()> {
    let out = std::env::args()
        .nth(1)
        .unwrap_or_else(|| "target/demos/second-wind".into());
    let (drums, line) = (beat(), plucks());
    let demos: [Demo; 4] = [
        // Each drum's hit comes again as its own ring falls: the kick
        // late, the snare sooner, the hats hardly at all.
        (
            "beat-ghosts",
            &drums,
            &[(DEPTH, 9.0), (REPEATS, 2.0), (FIRST, -6.0), (FALL, -6.0)],
        ),
        // Plucks: a string left to ring is picked again slowly, a
        // damped one in a quick flurry.
        (
            "plucks-picked-again",
            &line,
            &[(DEPTH, 6.0), (REPEATS, 6.0), (FIRST, -4.0), (FALL, -2.0)],
        ),
        // The same, each pick leaning the other way and darker.
        (
            "plucks-wide-and-dark",
            &line,
            &[
                (DEPTH, 8.0),
                (REPEATS, 8.0),
                (SPREAD, 100.0),
                (TONE, 3000.0),
                (FALL, -1.5),
            ],
        ),
        // The beat with a long piece of each hit kept, half in.
        (
            "beat-long-hits",
            &drums,
            &[(DEPTH, 12.0), (REPEATS, 3.0), (LENGTH, 180.0), (MIX, 50.0)],
        ),
    ];

    for (name, dry, settings) in demos {
        let mut runner = Runner::<SecondWind>::new(RATE, 512);
        for &(index, plain) in settings {
            runner.params[index] = SecondWind::PARAMS[index].normalized(plain);
        }
        let wet = runner.render(&[dry.to_vec()], dry.len(), 512);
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
