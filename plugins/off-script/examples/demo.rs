//! Renders the demos someone listens to before trusting the tests:
//! `cargo run -p off-script --example off-script-demo -- OUT_DIR`
//! writes one WAV a setting worth hearing, each the dry sound then the
//! same through the plugin.

use kit_test::wav;
use off_script::{FEEDBACK, FILLS, MARGIN, TIME, TONE};
use std::path::PathBuf;

mod sounds;

use sounds::{RATE, bass, drums, play, with};

// A demo: its name, the sound it plays and the settings.
type Demo<'a> = (&'a str, &'a [f32], &'a [(usize, f64)]);

fn main() -> std::io::Result<()> {
    let out = std::env::args()
        .nth(1)
        .unwrap_or_else(|| "target/demos/off-script".into());
    let (filled, beat, line) = (drums(10, true), drums(10, false), bass(10));
    let demos: [Demo; 5] = [
        // The groove passes dry; only the fill in the ninth bar comes
        // back, a dotted eighth later.
        ("drums-only-the-fill-is-echoed", &filled, &[]),
        // The same fill thrown long, a quarter, ringing on and darker.
        (
            "drums-the-fill-thrown-long",
            &filled,
            &[(TIME, 4.0), (FEEDBACK, 70.0), (TONE, 3_500.0)],
        ),
        // The same groove with no fill: next to nothing comes back.
        ("drums-with-no-fill-nothing-to-answer", &beat, &[]),
        // Accents only: what the drummer hit harder than usual.
        (
            "drums-only-the-harder-hits",
            &beat,
            &[(FILLS, 0.0), (MARGIN, 2.0), (TIME, 2.0)],
        ),
        // A bass line whose notes played out of the ordinary answer.
        (
            "bass-the-notes-pushed-harder",
            &line,
            &[(MARGIN, 2.0), (TIME, 3.0), (FEEDBACK, 55.0)],
        ),
    ];
    for (name, dry, settings) in demos {
        let mut runner = with(settings);
        let wet = play(&mut runner, dry, dry.len());
        let both: Vec<f32> = dry.iter().chain(&wet).copied().collect();
        let top = wet.iter().fold(0.0f32, |m, x| m.max(x.abs()));
        let file = PathBuf::from(&out).join(format!("{name}.wav"));
        wav::write(&file, RATE as u32, &[both.clone(), both])?;
        println!("{} (peak {top:.2})", file.display());
    }
    Ok(())
}
