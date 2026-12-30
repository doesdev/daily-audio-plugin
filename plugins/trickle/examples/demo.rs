//! Renders the demos someone listens to before trusting the tests:
//! `cargo run -p trickle --example trickle-demo -- OUT_DIR` writes one
//! WAV a setting worth hearing, each the dry sound then the same
//! through the plugin.

use kit_test::wav;
use std::path::PathBuf;
use trickle::{
    CLOSED, EDGE, KEY, LOUD, LOUDER, OPEN, RATE as EVERY, SETTLE, SIXTEENTH, WEIGHT, WILDER,
};

mod sounds;

use sounds::{RATE, drums_softly_then_hard, pad, play, with};

// A demo: its name, the sound it plays, the sidechain and the settings.
type Demo<'a> = (&'a str, &'a [f32], &'a [f32], &'a [(usize, f64)]);

fn main() -> std::io::Result<()> {
    let out = std::env::args()
        .nth(1)
        .unwrap_or_else(|| "target/demos/trickle".into());
    let (chord, held, beat) = (pad(12, true), pad(12, false), drums_softly_then_hard(12));
    let none = vec![0.0; chord.len()];
    let sixteenths = [(EVERY, SIXTEENTH as f64), (OPEN, 65.0), (LOUD, -18.0)];
    let demos: [Demo; 5] = [
        // The chord swells and falls back: quiet, it drips long short
        // short and never alike; at its loudest, evenly on the
        // sixteenths.
        ("pad-steadier-as-it-swells", &chord, &none, &sixteenths),
        // The same the other way round: even when quiet, wild at its
        // loudest.
        (
            "pad-wilder-as-it-swells",
            &chord,
            &none,
            &[
                (EVERY, SIXTEENTH as f64),
                (OPEN, 65.0),
                (LOUD, -18.0),
                (LOUDER, WILDER as f64),
            ],
        ),
        // Big drops let more through.
        (
            "pad-big-drops-louder",
            &chord,
            &none,
            &[
                (EVERY, SIXTEENTH as f64),
                (OPEN, 45.0),
                (LOUD, -18.0),
                (WEIGHT, 100.0),
                (CLOSED, -24.0),
            ],
        ),
        // The drums pour the water: soft for six bars, the pad drips
        // unevenly; hard for six, it is cut on the beat.
        (
            "pad-the-drums-pour",
            &held,
            &beat,
            &[
                (KEY, 1.0),
                (EVERY, SIXTEENTH as f64),
                (OPEN, 90.0),
                (EDGE, 6.0),
                (SETTLE, 1500.0),
                (LOUD, -24.0),
            ],
        ),
        // The drums cut by their own water.
        ("drums-their-own-water", &beat, &none, &sixteenths),
    ];
    for (name, dry, key, settings) in demos {
        let mut runner = with(settings);
        let [left, right] = play(&mut runner, dry, key, |_, _| {});
        let file = PathBuf::from(&out).join(format!("{name}.wav"));
        let chain = |wet: &[f32]| dry.iter().chain(wet).copied().collect();
        wav::write(&file, RATE as u32, &[chain(&left), chain(&right)])?;
        println!("{}", file.display());
    }
    Ok(())
}
