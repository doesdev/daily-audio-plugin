//! Kit Chain with an instrument in it, as a host and its page have it.

mod common;

use common::{BLOCK, Open};
use kit::Event;
use kit_hold::{Library, file_of};
use serde_json::{Value, json};
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

fn folder() -> &'static Path {
    static FOLDER: OnceLock<PathBuf> = OnceLock::new();
    FOLDER.get_or_init(|| {
        kit::send::alone();
        let folder = kit::built::scratch("kit-chain-played");
        let examples = kit::built::folder().join("examples");
        for (name, built) in [
            ("Held Voice", "kit-chain-held-voice"),
            ("Held Drums", "kit-chain-held-drums"),
            ("Chain Step", "kit-chain-held-step"),
        ] {
            for kind in ["clap", "vst3"] {
                let file = folder.join(format!("{name}.{kind}"));
                std::fs::copy(examples.join(file_of(built)), &file)
                    .expect("`cargo test -p kit-chain` builds it, with no `--test`");
                assert!(Library::open(&file).unwrap().alone());
            }
        }
        folder
    })
}

fn picked(open: &mut Open, name: &str, format: &str) -> Value {
    open.say(json!({ "open": true, "pick": name, "format": format, "for": 1 }));
    open.until("picked", |_| true)["all"][0].clone()
}

#[test]
fn the_page_is_told_what_the_outputs_of_one_with_several_are_called() {
    for (format, names) in [
        ("CLAP", ["Port 0", "Port 1", "Port 2"]),
        ("VST3", ["Main", "Kick", "Hat"]),
    ] {
        let mut open = Open::new(folder());
        let voice = picked(&mut open, "Held Voice", format);
        let mut drums = picked(&mut open, "Held Drums", format);
        drums["outs"] = json!([{ "level": -3.0, "on": false }]);
        open.say(json!({ "chain": { "steps": [voice, drums] } }));
        let chain = open.until("chain", |said| said["instruments"] == json!([1, 2]));
        assert_eq!(chain["not"], json!({}));
        assert_eq!(chain["outputs"], json!({ "2": names }));
        let kept = &chain["chain"]["steps"];
        assert_eq!(kept[0].get("outs"), None);
        assert_eq!(kept[1]["outs"], drums["outs"]);
    }
}

// A key that goes down and up 187 times a second, and so sounds.
fn trill(at: usize) -> Vec<Event> {
    let down = (at / BLOCK).is_multiple_of(2);
    let data = if down { [0x90, 60, 64] } else { [0x80, 60, 0] };
    vec![Event { offset: 0, data }]
}

#[test]
fn the_page_is_told_what_is_an_instrument_and_what_notes_can_be_played_to() {
    for format in ["CLAP", "VST3"] {
        let mut open = Open::new(folder());
        let voice = picked(&mut open, "Held Voice", format);
        assert_eq!(voice["instrument"], true, "{voice}");
        let step = picked(&mut open, "Chain Step", format);
        assert_eq!(step.get("instrument"), None, "{step}");
        open.say(json!({ "chain": { "steps": [step, voice] } }));
        let chain = open.until("chain", |said| said["instruments"] == json!([2]));
        assert_eq!(chain["not"], json!({}));
        // Any of ours takes them, for what a controller moves.
        assert_eq!(chain["noted"], json!([1, 2]));
        assert_eq!(chain["chain"]["steps"][1].get("notes"), None);
    }
}

#[test]
fn what_a_host_plays_to_the_chain_is_heard_and_counts_as_what_the_step_is_worth() {
    let mut open = Open::new(folder());
    open.sound.iter_mut().for_each(|ch| ch.fill(0.0));
    let voice = picked(&mut open, "Held Voice", "CLAP");
    let step = picked(&mut open, "Chain Step", "CLAP");
    open.say(json!({ "chain": { "steps": [voice, step] } }));
    open.until("chain", |said| said["instruments"] == json!([1]));
    open.notes = Some(trill);
    open.stay(3.0);
    let last = &open.gave[open.gave.len() - 4800..];
    let hard = 64.0 / 127.0;
    let (mut down, mut up) = (0, 0);
    for x in last {
        down += usize::from((x - hard).abs() < 1e-4);
        up += usize::from(x.abs() < 1e-4);
    }
    assert_eq!(down + up, 4800, "one or the other: {down} and {up}");
    assert!(down > 2000 && up > 2000, "{down} and {up}");

    open.say(json!({ "missed": true }));
    let missed = open.until("missed", |_| true);
    assert_eq!(missed["trouble"], Value::Null, "{missed}");
    let by = |k: usize| missed["steps"][k]["by"].as_f64().unwrap();
    assert!(by(0) > 5.0, "all there is is what it plays: {missed}");
    assert_eq!(by(1), 0.0, "and the other does nothing: {missed}");
}
