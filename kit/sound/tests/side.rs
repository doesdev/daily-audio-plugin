//! A sound from the page to what a project keeps, and back: the side
//! as an instance has it, with no window.

use kit::{Ask, Desk, Info, Keep, Param, Parts, Plugin, Role, Shared, Side, Spec, range, state};
use kit_probe::pictures::packed;
use kit_sound::{CARRIES, PART, RATE, Sound};
use serde_json::{Value, json};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::{Duration, Instant};

struct Holds;

impl Plugin for Holds {
    const INFO: &'static Info = &Info {
        name: "Sound test",
        vendor: "kit",
        url: "https://example.invalid",
        description: "Holds a sound",
        version: "0.1.0",
        clap_id: "dev.kit.sound-test",
        vst3_processor: [1, 2, 3, 21],
        vst3_controller: [5, 6, 7, 21],
        role: Role::Instrument,
        audio_in: 0,
        audio_out: 2,
        midi_in: true,
        midi_out: false,
        size: (480, 300),
        min_size: (320, 200),
    };
    const PARAMS: &'static [Param] = &[range(10, "gain", "Gain", "Level", (0.0, 2.0, 1.0), "")];
    const CARRIES: Option<kit::Carries> = Some(CARRIES);

    fn new() -> Self {
        Self
    }

    fn prepare(&mut self, _rate: f32, _max_block: usize) {}

    fn process(&mut self, _block: &mut kit::Block) {}

    fn side() -> Option<Box<dyn Side>> {
        Some(Box::new(kit_sound::Sounds::listing_in(list())))
    }
}

// Where these tests write down where files were, and keep the files.
fn here() -> PathBuf {
    PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("side")
}

// A list for each test, which each run on a thread named for them: a
// sound is the same one in all of them.
fn list() -> PathBuf {
    let test = std::thread::current();
    here().join(format!("{}.json", test.name().unwrap_or("one")))
}

// A folder of its own for a test, with an empty file for each of
// `names`: the page is who reads them.
fn folder(of: &str, names: &[&str]) -> PathBuf {
    let dir = here().join(of);
    std::fs::create_dir_all(&dir).expect("a folder");
    for name in names {
        std::fs::write(dir.join(name), "").expect("a file");
    }
    dir
}

struct Instance {
    desk: Desk,
    keep: Arc<Keep>,
    shared: Arc<Shared>,
}

fn instance() -> Instance {
    let shared = Arc::new(Shared::new(&Spec::of::<Holds>()));
    let keep = Arc::new(Keep::of::<Holds>());
    let desk = Desk::of::<Holds>(&shared, &keep).expect("a side");
    Instance { desk, keep, shared }
}

impl Instance {
    fn tell(&self, said: Value) {
        self.desk
            .reach()
            .hear(&json!({ "sound": said }).to_string());
    }

    // The next thing said to the page that `wanted` is true of.
    fn said(&self, wanted: impl Fn(&Value) -> bool) -> Value {
        let until = Instant::now() + Duration::from_secs(20);
        while Instant::now() < until {
            match self.desk.reach().said() {
                Some(said) => {
                    let said: Value = serde_json::from_str(&said).expect("JSON");
                    if wanted(&said["sound"]) {
                        return said["sound"].clone();
                    }
                }
                None => std::thread::sleep(Duration::from_millis(5)),
            }
        }
        panic!("the page was never told");
    }

    // As the window has it: a file of a person's, and then what the
    // page read of it.
    fn brings(&self, file: &Path, x: &[f64]) -> Value {
        self.desk.reach().came(file);
        self.reads(file, x);
        self.said(|s| s["took"] == true)["now"].clone()
    }

    fn reads(&self, file: &Path, x: &[f64]) {
        self.reads_again(file, x, false);
    }

    fn reads_again(&self, file: &Path, x: &[f64], again: bool) {
        let name = file.file_stem().and_then(|name| name.to_str());
        let take = json!({ "name": name, "data": sent_as(x), "again": again });
        self.tell(json!({ "take": take }));
    }

    // What the window is asked to give the page, answered with `went`.
    fn asked(&self, went: Result<(), String>) -> Vec<PathBuf> {
        let mut files = Vec::new();
        self.desk.reach().answer(|ask| {
            if let Ask::Give(file) = ask {
                files.push(file.clone());
            }
            went.clone()
        });
        files
    }

    fn kept(&self) -> Option<String> {
        Sound::kept(&self.keep.parts()).map(|sound| sound.name)
    }
}

fn tone(hz: f64) -> Vec<f64> {
    let one = |i: usize| {
        let t = i as f64 / RATE;
        (-20.0 * t).exp() * (std::f64::consts::TAU * hz * t).sin()
    };
    (0..12_000).map(one).collect()
}

fn sent(hz: f64) -> String {
    sent_as(&tone(hz))
}

fn sent_as(x: &[f64]) -> String {
    let short = |x: &f64| ((x * 32_000.0) as i16).to_le_bytes();
    packed(&x.iter().flat_map(short).collect::<Vec<u8>>())
}

// Four seconds: a fifth of silence, then a note a second, each gone by
// the next.
const NOTES: [f64; 4] = [500.0, 700.0, 900.0, 1100.0];
fn notes() -> Vec<f64> {
    let mut x = vec![0.0; (4.2 * RATE) as usize];
    for (k, hz) in NOTES.iter().enumerate() {
        let from = ((0.2 + k as f64) * RATE) as usize;
        for (into, x) in x[from..].iter_mut().zip(tone(*hz)) {
            *into = x;
        }
    }
    x
}

fn near(told: &Value, want: f64) -> bool {
    (told.as_f64().expect("a number") - want).abs() < 0.01
}

#[test]
fn a_file_let_go_of_on_the_page_is_kept_and_the_page_is_told_what_it_is() {
    let one = instance();
    one.tell(json!({ "take": { "name": "Tap", "data": sent(500.0) } }));
    assert_eq!(one.said(|s| s["busy"] == true)["now"], Value::Null);
    let told = one.said(|s| s["took"] == true);
    assert_eq!(told["now"]["name"], "Tap");
    assert_eq!(told["busy"], false);
    assert!(
        (told["now"]["root"].as_f64().unwrap() - 500.0).abs() < 1.0,
        "{told}"
    );
    assert_eq!(one.kept().as_deref(), Some("Tap"));
}

#[test]
fn undo_goes_back_to_a_sound_by_its_id_and_to_none() {
    let one = instance();
    let took = |name: &str, hz: f64| {
        one.tell(json!({ "take": { "name": name, "data": sent(hz) } }));
        one.said(|s| s["took"] == true)["now"]["id"].clone()
    };
    let first = took("First", 500.0);
    let second = took("Second", 700.0);
    assert_ne!(first, second);
    one.tell(json!({ "use": first }));
    assert_eq!(one.kept().as_deref(), Some("First"));
    one.tell(json!({ "use": null }));
    assert_eq!(one.kept(), None);
    assert_eq!(one.keep.parts().get(PART), None);
    one.tell(json!({ "use": second }));
    assert_eq!(one.kept().as_deref(), Some("Second"));
}

#[test]
fn one_of_the_kits_own_is_played_by_its_key() {
    let one = instance();
    one.tell(json!({ "use": "wood" }));
    let told = one.said(|s| s["now"]["id"] == "wood");
    assert_eq!(told["now"]["name"], "Wood");
    assert_eq!(told["took"], false, "a page knows that it asked");
    assert_eq!(one.kept().as_deref(), Some("Wood"));
}

#[test]
fn what_cannot_be_played_is_said_and_leaves_the_sound_there_was() {
    let one = instance();
    one.tell(json!({ "take": { "name": "Tap", "data": sent(500.0) } }));
    one.said(|s| s["took"] == true);
    let silence = packed(&[0; 20_000]);
    let long = packed(&vec![1; 2 * (61.0 * RATE) as usize]);
    let cases = [
        (
            json!({ "take": { "name": "x", "data": silence } }),
            "There is nothing to hear in it",
        ),
        (
            json!({ "take": { "name": "x", "data": long } }),
            "It could not be read",
        ),
        (
            json!({ "take": { "name": "x", "data": "!" } }),
            "It could not be read",
        ),
        (json!({ "take": {} }), "It could not be read"),
        (json!({ "use": "0123" }), "That sound is no longer here"),
    ];
    for (said, why) in cases {
        one.tell(said);
        let told = one.said(|s| s["trouble"].is_string());
        assert_eq!(told["trouble"], why);
        assert_eq!(told["now"]["name"], "Tap");
        assert_eq!(one.kept().as_deref(), Some("Tap"));
    }
}

#[test]
fn a_project_saved_while_a_sound_is_still_being_read_has_it() {
    let one = instance();
    one.tell(json!({ "take": { "name": "Tap", "data": sent(500.0) } }));
    let parts = one.desk.reach().kept().expect("an instance");
    assert_eq!(Sound::kept(&parts).unwrap().name, "Tap");
}

#[test]
fn a_project_opened_has_its_own_sound_and_not_one_still_on_its_way() {
    let one = instance();
    let spec = Spec::of::<Holds>();
    let saved = {
        let other = instance();
        other
            .keep
            .put(PART, &Sound::new("Theirs", &tone(300.0)).unwrap().written());
        state::save(&spec, &other.shared, &other.keep)
    };
    one.tell(json!({ "use": "glass" }));
    let loaded = state::load(&spec, |_| None, &saved).expect("a project");
    state::take(&one.shared, &one.keep, loaded);
    let told = one.said(|s| s["now"]["name"] == "Theirs");
    assert_eq!(told["busy"], false);
    std::thread::sleep(Duration::from_millis(1500));
    assert_eq!(one.kept().as_deref(), Some("Theirs"));
}

#[test]
fn a_preset_hands_the_page_the_sound_to_put_and_puts_nothing_itself() {
    let one = instance();
    let parts: Parts = Sound::new("Theirs", &tone(300.0)).unwrap().parts();
    assert!(one.desk.reach().give(&parts));
    let told = one.said(|s| s["given"].is_object());
    assert_eq!(told["given"]["name"], "Theirs");
    assert_eq!(one.kept(), None);
    one.tell(json!({ "use": told["given"]["id"] }));
    assert_eq!(one.kept().as_deref(), Some("Theirs"));
}

#[test]
fn a_long_file_is_shown_whole_with_the_part_that_is_played() {
    let one = instance();
    one.tell(json!({ "take": { "name": "Notes", "data": sent_as(&notes()) } }));
    let told = one.said(|s| s["took"] == true);
    let file = &told["now"]["file"];
    assert!(near(&file["seconds"], 4.2), "{file}");
    assert!(near(&file["from"], 0.2), "from where it starts: {file}");
    assert!(near(&file["long"], 1.5), "{file}");
    let shape = file["shape"].as_array().expect("a shape");
    let at = |seconds: f64| shape[(seconds / 4.2 * shape.len() as f64) as usize].as_f64();
    assert!(at(0.1) < Some(0.01) && at(0.21) > Some(0.5) && at(3.21) > Some(0.5));
    assert_eq!(told["part"], Value::Null);
}

#[test]
fn another_part_of_it_is_a_sound_of_its_own_and_undo_goes_back() {
    let one = instance();
    one.tell(json!({ "take": { "name": "Notes", "data": sent_as(&notes()) } }));
    let first = one.said(|s| s["took"] == true)["now"].clone();
    one.tell(json!({ "part": { "from": 2.15, "long": 0.6 } }));
    assert_eq!(one.said(|s| s["busy"] == true)["now"]["id"], first["id"]);
    let told = one.said(|s| s["took"] == true);
    assert_eq!(told["part"], true, "the page knows that it asked");
    let now = &told["now"];
    assert_eq!(now["name"], "Notes");
    assert_ne!(now["id"], first["id"]);
    assert!((now["root"].as_f64().unwrap() - 900.0).abs() < 3.0, "{now}");
    assert!(near(&now["file"]["from"], 2.15) && near(&now["file"]["long"], 0.6));
    let kept = Sound::kept(&one.keep.parts()).expect("a sound");
    assert!(kept.long() < 0.6 * RATE, "only the part is kept");

    one.tell(json!({ "use": first["id"] }));
    let back = one.said(|s| s["now"]["id"] == first["id"]);
    assert!(near(&back["now"]["file"]["from"], 0.2), "{back}");
}

#[test]
fn a_part_is_kept_inside_the_file_and_no_longer_than_is_played() {
    let one = instance();
    one.tell(json!({ "take": { "name": "Notes", "data": sent_as(&notes()) } }));
    one.said(|s| s["took"] == true);
    for (from, long, want) in [
        (9.0, 1.0, (3.2, 1.0)),
        (-4.0, 1.4, (0.0, 1.4)),
        (1.1, 30.0, (1.1, 1.5)),
        (1.2, 0.0, (1.2, 0.05)),
    ] {
        one.tell(json!({ "part": { "from": from, "long": long } }));
        let file = one.said(|s| s["took"] == true)["now"]["file"].clone();
        let is = near(&file["from"], want.0) && near(&file["long"], want.1);
        assert!(is, "{from} for {long}: {}, {}", file["from"], file["long"]);
    }
}

#[test]
fn an_empty_part_is_said_and_leaves_the_one_there_was() {
    let one = instance();
    one.tell(json!({ "take": { "name": "Notes", "data": sent_as(&notes()) } }));
    one.said(|s| s["took"] == true);
    one.tell(json!({ "part": { "from": 0.0, "long": 0.1 } }));
    let told = one.said(|s| s["trouble"].is_string());
    assert_eq!(told["trouble"], "There is nothing to hear in it");
    assert!(near(&told["now"]["file"]["from"], 0.2));
}

#[test]
fn the_file_is_there_for_a_window_opened_again_and_not_in_the_project() {
    let one = instance();
    one.tell(json!({ "take": { "name": "Notes", "data": sent_as(&notes()) } }));
    one.said(|s| s["took"] == true);
    one.tell(json!({}));
    assert!(one.said(|_| true)["now"]["file"].is_object());

    let spec = Spec::of::<Holds>();
    let saved = state::save(&spec, &one.shared, &one.keep);
    let open = |one: &Instance| {
        let loaded = state::load(&spec, |_| None, &saved).expect("a project");
        state::take(&one.shared, &one.keep, loaded);
    };
    // Gone back to in the same instance, it still has its file.
    open(&one);
    assert!(one.said(|_| true)["now"]["file"].is_object());

    let other = instance();
    open(&other);
    let told = other.said(|s| s["now"]["name"] == "Notes");
    assert_eq!(told["now"]["file"], Value::Null);
    other.tell(json!({ "part": { "from": 1.0, "long": 1.0 } }));
    assert_eq!(
        other.said(|s| s["trouble"].is_string())["trouble"],
        "Choose the file again to take another part of it"
    );
}

#[test]
fn the_last_four_files_are_held_whole_and_the_sounds_of_the_rest() {
    let one = instance();
    let ids: Vec<Value> = (0..5)
        .map(|k| {
            let data = sent(400.0 + 100.0 * f64::from(k));
            one.tell(json!({ "take": { "name": "Tap", "data": data } }));
            one.said(|s| s["took"] == true)["now"]["id"].clone()
        })
        .collect();
    for (k, id) in ids.iter().enumerate() {
        one.tell(json!({ "use": id }));
        let now = one.said(|s| s["now"]["id"] == *id)["now"].clone();
        assert_eq!(now["file"].is_object(), k > 0, "file {k}");
    }
}

#[test]
fn the_files_beside_one_are_a_step_away_in_the_order_they_are_read_in() {
    let one = instance();
    let names = [
        "Tap 10.wav",
        "tap 2.WAV",
        "Tap 1.aif",
        "notes.txt",
        "._Tap 1.aif",
    ];
    let dir = folder("beside", &names);
    let now = one.brings(&dir.join("Tap 1.aif"), &tone(500.0));
    let want = json!({ "at": 1, "many": 3, "last": null, "next": "tap 2.WAV" });
    assert_eq!(now["file"]["beside"], want);

    for none in [0, 4] {
        one.tell(json!({ "step": none }));
        assert_eq!(one.asked(Ok(())), Vec::<PathBuf>::new());
    }

    one.tell(json!({ "step": 2 }));
    assert_eq!(one.asked(Ok(())), [dir.join("tap 2.WAV")]);
    one.reads(&dir.join("tap 2.WAV"), &tone(700.0));
    let now = one.said(|s| s["took"] == true)["now"].clone();
    assert_eq!(now["name"], "tap 2");
    let want = json!({ "at": 2, "many": 3, "last": "Tap 1.aif", "next": "Tap 10.wav" });
    assert_eq!(now["file"]["beside"], want);
    // A part of it has the same ones beside it.
    one.tell(json!({ "part": { "from": 0.0, "long": 0.1 } }));
    let part = one.said(|s| s["took"] == true)["now"].clone();
    assert_eq!(part["file"]["beside"], want);
}

#[test]
fn a_file_that_is_gone_is_said_and_can_be_stepped_over() {
    let one = instance();
    let dir = folder("gone", &["a.wav", "b.wav", "c.wav", "d.wav"]);
    one.brings(&dir.join("a.wav"), &tone(500.0));

    one.tell(json!({ "step": 2 }));
    assert_eq!(one.asked(Err("b.wav is gone".into())), [dir.join("b.wav")]);
    let told = one.said(|s| s["trouble"].is_string());
    assert_eq!(
        (&told["trouble"], &told["now"]["name"]),
        (&json!("b.wav is gone"), &json!("a"))
    );
    // One after it is there to be had, and one the page could not read
    // is not said to be what the next is.
    one.tell(json!({ "step": 3 }));
    one.tell(json!({ "step": 4 }));
    assert_eq!(one.asked(Ok(())), [dir.join("c.wav"), dir.join("d.wav")]);
    one.reads(&dir.join("d.wav"), &tone(900.0));
    let now = one.said(|s| s["took"] == true)["now"].clone();
    assert_eq!(
        (&now["name"], &now["file"]["beside"]["at"]),
        (&json!("d"), &json!(4))
    );
}

#[test]
fn a_file_nobody_can_place_has_none_beside_it() {
    let one = instance();
    let dir = folder("placed", &["Kick.wav", "Snare.wav"]);
    // What came was another, which the page never read.
    one.desk.reach().came(&dir.join("Kick.wav"));
    one.reads(Path::new("Tap.wav"), &tone(500.0));
    let now = one.said(|s| s["took"] == true)["now"].clone();
    assert_eq!(now["file"]["beside"], Value::Null);
    one.tell(json!({ "step": 1 }));
    assert_eq!(one.asked(Ok(())), Vec::<PathBuf>::new());
}

// `one` saved and opened again in an instance with nothing else in it.
fn reopened(one: &Instance) -> Instance {
    let spec = Spec::of::<Holds>();
    let saved = state::save(&spec, &one.shared, &one.keep);
    let other = instance();
    let loaded = state::load(&spec, |_| None, &saved).expect("a project");
    state::take(&other.shared, &other.keep, loaded);
    other
}

#[test]
fn a_project_opened_again_finds_the_file_its_sound_was_cut_from() {
    let one = instance();
    let file = folder("again", &["Notes.wav", "Taps.wav"]).join("Notes.wav");
    one.brings(&file, &notes());
    one.tell(json!({ "part": { "from": 2.15, "long": 0.6 } }));
    let was = one.said(|s| s["took"] == true)["now"].clone();

    let other = reopened(&one);
    let told = other.said(|s| s["now"]["name"] == "Notes");
    assert_eq!(told["now"]["file"], Value::Null);
    assert_eq!(told["now"]["was"], true);
    let kept = other.keep.get(PART);

    other.tell(json!({ "again": true }));
    assert_eq!(other.asked(Ok(())), [&*file]);
    other.reads_again(&file, &notes(), true);
    let told = other.said(|s| s["now"]["file"].is_object());
    assert_eq!(told["took"], false, "nobody did anything to undo");
    assert_eq!(told["now"]["file"], was["file"]);
    assert_eq!(told["now"]["id"], was["id"]);
    assert_eq!(other.keep.get(PART), kept, "the sound is as it was");
    // And another part of it, or the next in its folder, can be had.
    other.tell(json!({ "part": { "from": 1.15, "long": 0.6 } }));
    let now = other.said(|s| s["took"] == true)["now"].clone();
    assert!((now["root"].as_f64().unwrap() - 700.0).abs() < 3.0, "{now}");
}

#[test]
fn a_file_that_is_another_now_or_has_gone_leaves_the_sound_with_none() {
    let one = instance();
    let file = folder("other", &["Notes.wav"]).join("Notes.wav");
    one.brings(&file, &notes());
    let none = |other: &Instance| {
        let told = other.said(|s| s["now"]["was"] == false);
        assert_eq!(told["now"]["file"], Value::Null);
        assert_eq!(told["trouble"], Value::Null, "nobody asked for it");
        assert_eq!(other.kept().as_deref(), Some("Notes"));
    };
    let other = reopened(&one);
    other.said(|s| s["now"]["was"] == true);
    other.tell(json!({ "again": true }));
    other.asked(Ok(()));
    let mut changed = notes();
    changed.reverse();
    other.reads_again(&file, &changed, true);
    none(&other);

    let other = reopened(&one);
    other.said(|s| s["now"]["was"] == true);
    other.tell(json!({ "again": true }));
    other.asked(Err("Notes.wav is gone".into()));
    none(&other);
}

#[test]
fn a_part_of_a_file_is_drawn_closer_for_whoever_looks() {
    let one = instance();
    one.tell(json!({ "take": { "name": "Notes", "data": sent_as(&notes()) } }));
    one.said(|s| s["took"] == true);
    one.tell(json!({ "look": { "from": 1.0, "long": 0.4 } }));
    let look = one.said(|s| s["look"].is_object())["look"].clone();
    assert!(near(&look["from"], 1.0) && near(&look["long"], 0.4));
    let shape = look["shape"].as_array().expect("a shape");
    assert_eq!(shape.len(), 960);
    // The second note begins half way along it.
    let tallest = |x: &[Value]| x.iter().filter_map(Value::as_f64).fold(0.0, f64::max);
    assert!(tallest(&shape[300..478]) < 0.02 && tallest(&shape[480..520]) > 0.5);
    // Asked for past its end it is the last of it.
    one.tell(json!({ "look": { "from": 9.0, "long": 0.4 } }));
    let look = one.said(|s| s["look"].is_object())["look"].clone();
    assert!(near(&look["from"], 3.8), "{look}");
}
