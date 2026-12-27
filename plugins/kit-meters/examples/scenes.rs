//! Writes `docs/scenes.json`: `cargo run --release -p kit-meters
//! --example kit-meters-scenes`. A made-up song is played through the
//! plugin and what it then says is what the pictures show: every
//! figure, and how the loudness went.

use kit::{Desk, Keep, Plugin, Runner, Shared, Spec, Transport};
use kit_meters::KitMeters;
use std::sync::Arc;

const RATE: f32 = 48_000.0;
const BEAT: f32 = 0.5;

// The song, part by part: how many beats, and how loud in dB.
const SONG: [(usize, f32); 8] = [
    (16, -13.0),
    (64, -6.5),
    (64, -2.0),
    (48, -7.0),
    (64, -1.5),
    (32, -17.0),
    (16, -9.0),
    (80, -0.5),
];

// A beat under a wash of noise: a hit on every beat that dies away,
// every other one brighter, with a slow lift over each eight.
fn song(gain_db: f32) -> Vec<f32> {
    let mut seed = 7u32;
    let mut noise = move || {
        seed ^= seed << 13;
        seed ^= seed >> 17;
        seed ^= seed << 5;
        seed as f32 / u32::MAX as f32 * 2.0 - 1.0
    };
    let each = (BEAT * RATE) as usize;
    let mut out = Vec::new();
    for (beats, db) in SONG {
        for beat in 0..beats {
            let lift = (beat % 8) as f32 * 0.25 - 1.0;
            let gain = 10f32.powf((gain_db + db + lift) / 20.0);
            for i in 0..each {
                let t = i as f32 / RATE;
                let hit = (-t * 14.0).exp() * (std::f32::consts::TAU * 62.0 * t).sin();
                let snap = (beat % 2) as f32 * (-t * 22.0).exp() * noise();
                let wash = 0.12 * noise();
                // Squashed as a finished song is.
                out.push(gain * (2.4 * (0.5 * hit + 0.28 * snap + wash)).tanh());
            }
        }
    }
    out
}

// What the plugin says once `song` is over: its meters by key, and
// what its side tells an editor just opened.
fn heard(song: &[f32]) -> (String, String) {
    let shared = Arc::new(Shared::new(&Spec::of::<KitMeters>()));
    let keep = Arc::new(Keep::of::<KitMeters>());
    let desk = Desk::of::<KitMeters>(&shared, &keep).expect("it has a side");
    let mut runner = Runner::<KitMeters>::joined(RATE, 512, desk.common().as_ref());
    for block in song.chunks(512) {
        runner.run(
            block.len(),
            Transport {
                playing: true,
                ..Transport::default()
            },
            |_, s, into| into.copy_from_slice(&block[s..s + into.len()]),
            |_, _, _| {},
            |_| {},
        );
    }
    desk.reach().hear(r#"{"have":[0,0,0]}"#);
    let values: Vec<String> = KitMeters::METERS
        .iter()
        .zip(runner.meters())
        .map(|(meter, value)| format!(r#""{}":{value:.4}"#, meter.key))
        .collect();
    (
        values.join(","),
        desk.reach().said().expect("the side answers"),
    )
}

fn main() -> std::io::Result<()> {
    // Loud enough for a streaming service, over it, and under.
    let [well, hot, under] = [-2.9, 2.5, -7.6].map(|db| heard(&song(db)));
    let nothing: Vec<String> = KitMeters::METERS
        .iter()
        .map(|meter| format!(r#""{}":0"#, meter.key))
        .collect();
    let over = r#"["hover",".kit-picture"]"#;
    let dense = r#"["click",".kit-density"],["click",".kit-density"],["away"]"#;
    let held = r#"["press","[data-key=\"target\"] .kit-scrub",-23]"#;
    let scenes = [
        ("editor", "", Some(&well), ""),
        ("light", r#""theme":"light","#, Some(&well), ""),
        ("at", "", Some(&well), over),
        ("empty", "", None, ""),
        ("held", "", Some(&under), held),
        ("hot", r#""theme":"light","#, Some(&hot), ""),
        ("dense", r#""theme":"light","#, Some(&well), dense),
    ];
    let lines: Vec<String> = scenes
        .iter()
        .map(|(name, theme, heard, step)| {
            let (values, steps) = match heard {
                None => (nothing.join(","), step.to_string()),
                Some((values, told)) => {
                    let tell = format!(r#"["tell",{{"type":"side","data":{told}}}]"#);
                    let after = if step.is_empty() { "" } else { "," };
                    (values.clone(), format!("{tell}{after}{step}"))
                }
            };
            format!(r#"  {{"name":"{name}",{theme}"values":{{{values}}},"steps":[{steps}]}}"#)
        })
        .collect();
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/docs/scenes.json");
    std::fs::write(path, format!("[\n{}\n]\n", lines.join(",\n")))?;
    println!("{path}");
    Ok(())
}
