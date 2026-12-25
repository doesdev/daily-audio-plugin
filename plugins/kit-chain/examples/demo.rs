//! Writes the voice the other demos use as it goes through a chain:
//! `cargo run --release -p kit-chain --example kit-chain-demo --
//! OUT_DIR`. With nothing in it a chain gives back what it was given,
//! which is always written. The rest hold the plugins built beside this
//! one (`cargo build --release -p kit-valve -p kit-room -p shiver`), and
//! are left out, and said to be, where those are not there.

#[path = "../tests/common/mod.rs"]
mod common;

use common::Open;
use kit_hold::Library;
use kit_test::wav;
use serde_json::{Value, json};
use std::path::{Path, PathBuf};

const USED: [&str; 3] = ["Kit Valve", "Kit Room", "Shiver"];

// The plugins built beside this one, by themselves, so that they join
// nothing else of ours that is open on this computer.
fn folder() -> Option<PathBuf> {
    let folder = std::env::temp_dir().join(format!("kit-chain-demo-{}", std::process::id()));
    std::fs::create_dir_all(&folder).ok()?;
    let built = std::env::current_exe().ok()?;
    let built = built.parent().and_then(Path::parent)?;
    for name in USED {
        let from = built.join(kit_hold::file_of(&name.to_lowercase().replace(' ', "-")));
        let to = folder.join(format!("{name}.clap"));
        std::fs::copy(from, &to).ok()?;
        Library::open(&to).ok()?.alone().then_some(())?;
    }
    Some(folder)
}

fn picked(open: &mut Open, name: &str, key: u32) -> Value {
    open.say(json!({ "pick": name, "for": name }));
    let mut one = open.until("picked", |_| true)["all"][0].clone();
    one["key"] = json!(key);
    one["match"] = json!(true);
    one
}

fn main() -> std::io::Result<()> {
    kit::send::alone();
    let out = std::env::args()
        .nth(1)
        .unwrap_or_else(|| "target/demos/kit-chain".into());
    let write = |name: &str, sound: Vec<Vec<f32>>| {
        let file = PathBuf::from(&out).join(name);
        wav::write(&file, 48_000, &sound)?;
        println!("{}", file.display());
        std::io::Result::Ok(())
    };
    let nowhere = std::env::temp_dir();
    write("empty.wav", Open::new(&nowhere).all())?;

    let Some(folder) = folder() else {
        println!("no chains: {} are not built here", USED.join(", "));
        return Ok(());
    };
    let mut open = Open::new(&folder);
    open.say(json!({ "open": true }));
    let valve = picked(&mut open, "Kit Valve", 1);
    let room = picked(&mut open, "Kit Room", 2);
    let shiver = picked(&mut open, "Shiver", 3);
    let row = json!([valve, room]);
    let turned = json!([room, valve]);
    let hits = json!([
        { "kind": "split", "key": 4, "split": "hits", "at": [], "lanes": [
            { "steps": [valve] }, { "steps": [shiver, room] },
        ] },
    ]);
    for (name, steps) in [
        ("valve-then-room.wav", row),
        ("room-then-valve.wav", turned),
        ("hits-to-the-valve.wav", hits),
    ] {
        open.say(json!({ "chain": {
            "form": 1, "last": 4, "hands": [], "steps": steps,
        } }));
        open.stay(4.0);
        write(name, open.all())?;
    }
    Ok(())
}
