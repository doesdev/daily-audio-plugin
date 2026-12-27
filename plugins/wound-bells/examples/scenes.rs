//! Writes the pictures of a sound brought in into `docs/scenes.json`:
//! `cargo run -p wound-bells --example wound-bells-scenes -- FILE`. The
//! meters in them are those the plugin itself wrote, playing it. The
//! other scenes in the file are left as they are.

use kit::level::says;
use kit::{Event, Keep, Plugin, Runner};
use kit_sound::{card, starter, starters};
use std::sync::Arc;
use wound_bells::{DRIVE, OWN, RELEASE, RING, WoundBells};

const RATE: f32 = 48_000.0;
// A reading, as a host is sent them: thirty a second.
const READING: usize = 1600;
const READINGS: usize = 108;
const SOUND: &str = "gong";
const SET: [(usize, f64); 4] = [(OWN, 1.0), (DRIVE, 30.0), (RING, 8.0), (RELEASE, 1.2)];
// A soft chord, and a hard low note under it: reading, key, velocity.
const NOTES: [(usize, u8, u8); 5] = [
    (26, 57, 62),
    (32, 64, 58),
    (38, 69, 56),
    (44, 72, 52),
    (84, 36, 92),
];

fn main() -> std::io::Result<()> {
    let file =
        (std::env::args().nth(1)).unwrap_or_else(|| "plugins/wound-bells/docs/scenes.json".into());
    let sound = starter(SOUND).expect("one of the kit's own").sound();
    let mut runner = Runner::<WoundBells>::new(RATE, READING);
    let keep = Arc::new(Keep::of::<WoundBells>());
    keep.load(sound.parts());
    runner.keep(keep);
    let mut values = serde_json::Map::new();
    for (index, plain) in SET {
        let row = &WoundBells::PARAMS[index];
        runner.params[index] = row.normalized(plain);
        let said = match index {
            OWN => serde_json::json!(true),
            _ => serde_json::json!(plain),
        };
        values.insert(row.key.into(), said);
    }

    let mut steps = vec![
        serde_json::json!(["tell", { "type": "side", "data": { "sound": {
        "now": card(SOUND, &sound), "busy": false, "starters": starters(),
    } } }]),
    ];
    for at in 0..READINGS {
        for &(_, key, velocity) in NOTES.iter().filter(|n| n.0 == at) {
            let data = [0x90, key, velocity];
            runner.push(Event { offset: 0, data });
        }
        runner.render(&[], READING, READING);
        let told = runner.meters();
        let levels: Vec<f64> = (told.iter()).map(|m| (m * 1e4).round() / 1e4).collect();
        let texts: Vec<String> = (WoundBells::METERS.iter().zip(told))
            .map(|(row, m)| match row.key {
                "level" => says(*m),
                _ => String::new(),
            })
            .collect();
        steps.push(serde_json::json!(["tell", {
            "type": "meters", "levels": levels, "levelTexts": texts,
        }]));
    }

    let made = [("gong", "dark"), ("gong-light", "light")].map(|(name, theme)| {
        let scene = serde_json::json!({
            "name": name, "theme": theme, "values": values, "steps": steps,
        });
        format!("  {scene}")
    });
    // A scene a line, and these two last.
    let was = std::fs::read_to_string(&file)?;
    let kept = (was.lines())
        .filter(|line| line.starts_with("  {") && !line.contains("\"name\":\"gong"))
        .map(|line| line.trim_end_matches(',').to_string());
    let all: Vec<String> = kept.chain(made).collect();
    std::fs::write(&file, format!("[\n{}\n]\n", all.join(",\n")))
}
