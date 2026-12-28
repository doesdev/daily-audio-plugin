//! A step that is another maker's is looked at as any of ours is: by
//! the chain, which holds it.

mod common;
mod stranger;

use common::Open;
use kit::Wants;
use kit::look::{Answer, Cost, Look, Tried};
use kit_hold::{Library, file_of};
use serde_json::{Value, json};
use std::path::{Path, PathBuf};
use std::sync::OnceLock;
use std::time::{Duration, Instant};
use stranger::{BENT, DRIVE, LATE, made};

fn folder() -> &'static Path {
    static FOLDER: OnceLock<PathBuf> = OnceLock::new();
    FOLDER.get_or_init(|| {
        kit::send::alone();
        let folder = kit::built::scratch("kit-chain-looked");
        let built = kit::built::folder()
            .join("examples")
            .join(file_of("kit-chain-held-stranger"));
        let to = folder.join("Old Faithful.clap");
        std::fs::copy(&built, &to).expect("`cargo test -p kit-chain` builds it, with no `--test`");
        Library::open(&to).expect("a plugin");
        folder
    })
}

// A chain of `more` over one step, opened and looked at.
fn opened(more: Value) -> (Open, Look) {
    let mut open = Open::new(folder());
    let look = open.look();
    let mut step = json!({
        "kind": "other", "name": "Old Faithful", "file": "Old Faithful",
        "clap": "com.somebody.faithful", "maker": "Somebody", "version": "3.1",
        "key": 5, "match": false,
    });
    let more = more.as_object().cloned().unwrap_or_default();
    step.as_object_mut().unwrap().extend(more);
    open.say(json!({ "open": true, "chain": {
        "form": 1, "last": 5, "hands": [], "steps": [step],
    } }));
    (open, look)
}

fn until<R>(open: &mut Open, what: &str, mut is: impl FnMut() -> Option<R>) -> R {
    let until = Instant::now() + Duration::from_secs(20);
    loop {
        if let Some(found) = is() {
            return found;
        }
        assert!(Instant::now() < until, "never {what}");
        open.play();
    }
}

// The look at the step itself, from what the chain says it is made of.
fn at_the_step(open: &mut Open, chain: &Look) -> Look {
    let uid = until(open, "told which it is", || {
        let told: Value = serde_json::from_str(chain.about().chain.as_deref()?).ok()?;
        told["steps"][0]["uid"].as_str()?.parse::<u64>().ok()
    });
    let look = Look::at(uid).expect("a room");
    let until = Instant::now() + Duration::from_secs(20);
    while !look.here() || look.rate() == 0.0 {
        assert!(Instant::now() < until, "it was never looked at");
        open.have_look(uid);
        open.play();
    }
    look
}

fn tried(open: &mut Open, look: &Look, values: &[f64], sound: [&[f32]; 2]) -> Option<Tried> {
    let until = Instant::now() + Duration::from_secs(20);
    let mut asked = None;
    loop {
        assert!(Instant::now() < until, "it was never tried");
        look.go_on();
        open.play();
        asked = asked.or_else(|| look.try_out(512, false, values, sound));
        match asked.map(|asked| look.tried(asked)) {
            Some(Answer::Yes(tried)) => return Some(tried),
            Some(Answer::No) => return None,
            _ => (),
        }
    }
}

// The last of what it wrote, and how loud what is in it is.
fn last(look: &Look, frames: usize) -> Vec<[f32; 4]> {
    let mut all = Vec::new();
    let from = look.written() - frames as u64;
    assert!(look.read(from, frames, |_, frame| all.push(frame)));
    assert!(
        all.iter().any(|frame| frame[0].abs() > 0.01),
        "it is silent"
    );
    all
}

#[test]
fn a_step_that_is_not_ours_shows_what_it_does_what_it_is_set_to_and_what_it_costs() {
    let (mut open, chain) = opened(json!({}));
    let look = at_the_step(&mut open, &chain);
    let about = look.about();
    assert_eq!(about.named.plugin, "Old Faithful");
    assert_eq!(
        (about.maker.as_str(), about.version.as_str()),
        ("Somebody", "3.1")
    );
    assert_eq!((about.id, about.inputs, about.outputs), (5, 2, 2));
    let rows: Vec<_> = about.rows.iter().zip(look.values()).collect();
    let texts: Vec<_> = rows
        .iter()
        .map(|(row, at)| (row.title.as_str(), row.text(*at)))
        .collect();
    assert_eq!(texts[1], ("Shape", BENT.to_string()));
    assert_eq!((texts[0].0, rows[0].1), ("Drive", 0.0));

    // What came in is as late as what went out, which it is twice of.
    (0..10).for_each(|_| open.play());
    for [l, r, ol, or] in last(&look, 40_000) {
        assert_eq!([ol, or], [made(l, 0.0), made(r, 0.0)]);
    }
    assert_eq!(look.late(), LATE as u32);
    let cost = look.cost();
    assert!(cost.mean > 0.0 && cost.worst >= cost.mean, "{cost:?}");
    assert_ne!(cost, Cost::default());

    // A setting that is moved is told of, in the words of its own.
    let first = look.moved();
    open.say(json!({ "set": { "step": 5, "id": DRIVE, "to": 4.0 } }));
    until(&mut open, "told of the move", || {
        look.go_on();
        look.moves(first)
            .iter()
            .any(|m| m.row == 0 && (m.to - 0.4).abs() < 1e-6)
            .then_some(())
    });
    let about = look.about();
    let said = about.rows[0].text(look.values()[0]);
    assert!(said.starts_with('4') && said.ends_with('x'), "{said}");
    (0..10).for_each(|_| open.play());
    for [l, _, ol, _] in last(&look, 40_000) {
        assert!((ol - made(l, 4.0)).abs() < 1e-6);
    }
}

#[test]
fn a_step_that_is_not_ours_is_tried_on_a_copy_at_any_setting() {
    // What the step adds of its own is not the plugin's.
    let (mut open, chain) = opened(json!({ "match": true, "trim": 6.0, "mix": {
        "bands": 1, "at": [], "much": [0.5],
    } }));
    let look = at_the_step(&mut open, &chain);
    let values = look.values();
    let sound: Vec<f32> = (0..9000).map(|i| (i as f32 * 0.03).sin() * 0.3).collect();
    let other: Vec<f32> = sound.iter().map(|x| -x).collect();
    for (at, drive) in [(0.0, 0.0), (0.8, 8.0), (0.3, 3.0), (0.0, 0.0)] {
        let mut asks = values.clone();
        asks[0] = at;
        let tried = tried(&mut open, &look, &asks, [&sound, &other]).expect("it can be");
        assert_eq!(tried.late, LATE as u32);
        assert!(tried.took > Duration::ZERO);
        for (i, x) in tried.sound[0].iter().enumerate().skip(LATE) {
            let want = made(sound[i - LATE], drive);
            assert!(
                (x - want).abs() < 1e-5,
                "{drive} at {i}: {x} and not {want}"
            );
        }
        assert_eq!(tried.sound[1][LATE + 50], -tried.sound[0][LATE + 50]);
    }
    // The one that plays was never touched, and it can be had whole.
    assert_eq!(look.values(), values);
    let asked = look.ask_state();
    let state = until(&mut open, "given what it saves", || {
        look.go_on();
        look.state(asked)
    });
    assert!(!state.is_empty());
}

#[test]
fn only_what_a_step_that_is_not_ours_changes_is_heard_when_asked() {
    let (mut open, chain) = opened(json!({}));
    let look = at_the_step(&mut open, &chain);
    let peak = |sound: Vec<Vec<f32>>| sound[0][4800..].iter().fold(0.0f32, |a, x| a.max(x.abs()));
    let whole = peak(open.all());
    for (wants, share) in [(Wants::AsItIs, 0.5), (Wants::AsLoud, 0.0)] {
        look.hear_change(Some(wants));
        let heard = peak(open.all());
        assert!(
            (heard - whole * share).abs() < 1e-3,
            "{wants:?}: {heard} of {whole}"
        );
    }
    look.hear_change(None);
    assert_eq!(peak(open.all()), whole);
}

#[test]
fn one_that_is_never_to_be_copied_is_not() {
    let (mut open, chain) = opened(json!({ "alone": true }));
    let look = at_the_step(&mut open, &chain);
    let sound = [0.1f32; 600];
    let values = look.values();
    assert!(tried(&mut open, &look, &values, [&sound, &sound]).is_none());
    // Nor is the chain that has it.
    let values = open.values();
    assert!(tried(&mut open, &chain, &values, [&sound, &sound]).is_none());
    open.say(json!({ "missed": true }));
    let said = open.until("missed", |_| true);
    assert_eq!(said["steps"], json!([]));
    let why = said["trouble"].as_str().unwrap();
    assert!(why.contains("Old Faithful"), "{why}");
}

// A host's own thread has a megabyte on Windows, of which the host has
// used some, and each plugin in the chain is made on what is left. A
// chain that took more than half of it for itself went down in the
// first large plugin it copied.
#[test]
fn a_chain_is_made_and_copied_on_a_quarter_of_a_hosts_stack() {
    let ran = std::thread::Builder::new()
        .stack_size(256 * 1024)
        .spawn(|| {
            let (mut open, chain) = opened(json!({}));
            at_the_step(&mut open, &chain);
            let (values, sound) = (open.values(), [0.1f32; 600]);
            tried(&mut open, &chain, &values, [&sound, &sound]).is_some()
        })
        .expect("a thread to run it on")
        .join();
    assert!(ran.unwrap(), "it was not copied");
}
