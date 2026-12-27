//! A sound from the page to what a project keeps, and back: the side
//! as an instance has it, with no window.

use kit::{Desk, Info, Keep, Param, Parts, Plugin, Role, Shared, Side, Spec, range, state};
use kit_probe::pictures::packed;
use kit_sound::{CARRIES, PART, RATE, Sound};
use serde_json::{Value, json};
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
        Some(Box::new(kit_sound::Sounds::new()))
    }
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
    let short = |x: f64| ((x * 32_000.0) as i16).to_le_bytes();
    packed(&tone(hz).into_iter().flat_map(short).collect::<Vec<u8>>())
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
    let long = packed(&vec![1; 400_000]);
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
