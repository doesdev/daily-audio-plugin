//! Renders the demos someone listens to before trusting the tests:
//! `cargo run -p force-of-habit --example force-of-habit-demo --
//! OUT_DIR` writes one WAV a setting worth hearing, each the dry sound
//! then the same through the plugin.

use force_of_habit::{LIFT, MEMORY, NEW_HITS, RANGE, TAME};
use kit_test::wav;
use std::path::PathBuf;

mod sounds;

use sounds::{RATE, bass, drums, play, with};

// A demo: its name, the sound it plays and the settings.
type Demo<'a> = (&'a str, &'a [f32], &'a [(usize, f64)]);

fn main() -> std::io::Result<()> {
    let out = std::env::args()
        .nth(1)
        .unwrap_or_else(|| "target/demos/force-of-habit".into());
    let (beat, filled, line) = (drums(8, false), drums(8, true), bass(8));
    let held = [(TAME, 100.0), (LIFT, 100.0)];
    let demos: [Demo; 5] = [
        // An uneven drummer evened out, ghosts still ghosts.
        ("drums-held-to-their-habit", &beat, &held),
        // The same with a fill in the seventh bar, which is left be.
        ("drums-with-a-fill-left-alone", &filled, &held),
        // And with the fill pushed forward.
        (
            "drums-with-the-fill-pushed-up",
            &filled,
            &[(TAME, -70.0), (LIFT, 60.0), (NEW_HITS, 40.0), (RANGE, 5.0)],
        ),
        // Every slip made more of.
        (
            "drums-made-restless",
            &beat,
            &[(TAME, -100.0), (LIFT, -100.0), (RANGE, 9.0)],
        ),
        // A bass line whose accents are kept.
        (
            "bass-held-to-its-habit",
            &line,
            &[held[0], held[1], (MEMORY, 6.0)],
        ),
    ];
    for (name, dry, settings) in demos {
        let mut runner = with(settings);
        let late = runner.latency() as usize;
        let wet = play(&mut runner, dry, dry.len() + late).split_off(late);
        let both: Vec<f32> = dry.iter().chain(&wet).copied().collect();
        let top = wet.iter().fold(0.0f32, |m, x| m.max(x.abs()));
        let file = PathBuf::from(&out).join(format!("{name}.wav"));
        wav::write(&file, RATE as u32, &[both.clone(), both])?;
        println!("{} (peak {top:.2})", file.display());
    }
    Ok(())
}
