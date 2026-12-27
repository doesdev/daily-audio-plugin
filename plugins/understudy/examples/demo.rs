//! Renders the demos someone listens to before trusting the tests:
//! `cargo run -p understudy --example understudy-demo -- OUT_DIR`
//! writes one WAV a setting worth hearing, each the sound as it was
//! played, then the same through the plugin.

use kit_test::wav;
use std::path::PathBuf;
use understudy::{LEARN, MISSING, STAND_IN};

mod sounds;

use sounds::{RATE, all, bass, drums, play, with};

// A demo: its name, the sound it plays and the settings.
type Demo<'a> = (&'a str, &'a [f32], &'a [(usize, f64)]);

const HELD: f64 = 1.0;

fn main() -> std::io::Result<()> {
    let out = std::env::args()
        .nth(1)
        .unwrap_or_else(|| "target/demos/understudy".into());
    // The backbeat's snare left out in the sixth bar, and the kick on
    // the "and" of two in the eighth.
    let dropped = drums(10, &|bar, at, drum| {
        (bar, at, drum) == (5, 12, 1) || (bar, at, drum) == (7, 7, 0)
    });
    // From the sixth bar on, the drummer plays no snare on four.
    let changed = drums(10, &|bar, at, drum| bar >= 5 && (at, drum) == (12, 1));
    // The drummer stops after five bars: a take that ran out.
    let stopped = drums(10, &|bar, _, _| bar >= 5);
    // Ghosts left out here and there: soft hits, a long way under.
    let ghosts = drums(10, &|bar, at, drum| drum == 1 && at == 9 && bar % 3 == 2);
    let line = bass(10, &|bar, k| (bar, k) == (4, 4) || (bar, k) == (7, 6));
    let even = drums(10, &all);
    let demos: [Demo; 6] = [
        // The snare and the kick come back where they were left out,
        // as they were played the bar before; nothing else changes.
        ("drums-two-hits-left-out", &dropped, &[]),
        // Learning: twice stood in for, then the part has changed and
        // is let go.
        ("drums-the-part-changes-and-is-let-go", &changed, &[]),
        // Held: the part goes on from what was kept once it stops.
        ("drums-held-the-part-plays-on", &stopped, &[(LEARN, HELD)]),
        // Ghosts left out stand in too, with Missing down far enough.
        ("drums-ghosts-left-out", &ghosts, &[(MISSING, 12.0)]),
        // A bass note dropped twice, played back softer.
        (
            "bass-notes-dropped",
            &line,
            &[(STAND_IN, -3.0), (MISSING, 15.0)],
        ),
        // The same groove played whole: nothing changes.
        ("drums-played-whole-nothing-to-do", &even, &[]),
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
