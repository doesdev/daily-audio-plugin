//! Renders the demos someone listens to before trusting the tests:
//! `cargo run -p pecking-order --example pecking-order-demo -- OUT_DIR`
//! writes one WAV a setting worth hearing, each the dry sound then the
//! same through the plugin.

use kit::{Plugin, Runner};
use kit_test::wav;
use pecking_order::{
    BRIGHTNESS, DIRECTION, FALL, FAN, FIRST, KEEP, KEY, NOTES, ORDER, PeckingOrder, REPEATS, TURN,
};
use std::path::PathBuf;

mod sounds;

use sounds::{RATE, beat, melody, pad};

// A demo: its name, the sound it plays, what is routed to its
// sidechain and the settings it plays it at.
type Demo<'a> = (&'a str, &'a [f32], Option<&'a [f32]>, &'a [(usize, f64)]);

fn main() -> std::io::Result<()> {
    let out = std::env::args()
        .nth(1)
        .unwrap_or_else(|| "target/demos/pecking-order".into());
    let (tune, drums, held) = (melody(), beat(), pad());
    let demos: [Demo; 4] = [
        // Each bar's four notes answered lowest to highest, left to
        // right, in the bar's own rhythm.
        ("melody-climbs", &tune, None, &[]),
        // The same, answered three times: up, down and up.
        (
            "melody-turns",
            &tune,
            None,
            &[
                (DIRECTION, TURN as f64),
                (REPEATS, 3.0),
                (FALL, -5.0),
                (FAN, 100.0),
            ],
        ),
        // A beat with its drums lined up after it: kicks, snares, hats.
        (
            "beat-sorted",
            &drums,
            None,
            &[(NOTES, 8.0), (FIRST, -6.0), (KEEP, 70.0)],
        ),
        // A pad with no notes in it, cut by the beat, and its pieces
        // answered from the dullest to the brightest.
        (
            "pad-cut-by-the-beat",
            &held,
            Some(&drums),
            &[
                (KEY, 1.0),
                (ORDER, BRIGHTNESS as f64),
                (KEEP, 60.0),
                (FIRST, 0.0),
                (FAN, 100.0),
            ],
        ),
    ];

    for (name, dry, key, settings) in demos {
        let mut runner = Runner::<PeckingOrder>::new(RATE, 512);
        for &(index, plain) in settings {
            runner.params[index] = PeckingOrder::PARAMS[index].normalized(plain);
        }
        let key = key.map_or(vec![0.0; dry.len()], <[f32]>::to_vec);
        let input = [dry.to_vec(), dry.to_vec(), key.clone(), key];
        let wet = runner.render(&input, dry.len(), 512);
        let both: Vec<Vec<f32>> = wet
            .iter()
            .map(|ch| dry.iter().chain(ch).copied().collect())
            .collect();
        let top = wet.iter().flatten().fold(0.0f32, |m, x| m.max(x.abs()));
        let file = PathBuf::from(&out).join(format!("{name}.wav"));
        wav::write(&file, RATE as u32, &both)?;
        println!("{} (peak {top:.2})", file.display());
    }
    Ok(())
}
