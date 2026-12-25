//! What Kit Chain itself promises, as a host and its page have it.

#[path = "../examples/held-step.rs"]
mod held_step;

use held_step::{DRIVE, LATE};
use kit::look::CHAIN;
use kit::{Desk, Keep, Param, Plugin, Reach, Shared, Spec};
use kit_chain::crew::Shop;
use kit_chain::layout::{Item, Layout, Step, Which};
use kit_chain::side::{Keeper, SHOP};
use kit_chain::worn::Wear;
use kit_chain::{GAIN_IN, KitChain, MATCH, MIX, OUTPUT};
use kit_clap::testing::Host;
use kit_hold::{Library, file_of};
use kit_test::signals;
use serde_json::{Value, json};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, MutexGuard, OnceLock};
use std::time::{Duration, Instant};

const RATE: f32 = 48_000.0;
const BLOCK: usize = 128;

// The one folder every chain here finds plugins in, with one plugin.
fn folder() -> &'static Path {
    static FOLDER: OnceLock<PathBuf> = OnceLock::new();
    FOLDER.get_or_init(|| {
        kit::send::alone();
        let folder = std::env::temp_dir().join(format!("kit-chain-{}", std::process::id()));
        std::fs::create_dir_all(&folder).unwrap();
        let built = std::env::current_exe().unwrap();
        let built = built.parent().and_then(Path::parent).unwrap();
        let built = built.join("examples").join(file_of("kit-chain-held-step"));
        std::fs::copy(built, folder.join("Chain Step.clap"))
            .expect("`cargo test -p kit-chain` builds it, with no `--test`");
        let shop = folder.clone();
        let _ = SHOP.set(Box::new(move || Shop {
            folders: vec![shop.clone()],
            wire: None,
        }));
        assert!(library_in(&folder).alone());
        folder
    })
}

fn library_in(folder: &Path) -> &'static Library {
    Library::open(&folder.join("Chain Step.clap")).unwrap()
}

// How many of the plugins in the folder are alive is counted, so no two
// tests that have any run at once.
fn alone() -> MutexGuard<'static, ()> {
    static ONE: Mutex<()> = Mutex::new(());
    folder();
    ONE.lock().unwrap_or_else(|e| e.into_inner())
}

fn alive() -> usize {
    let file = folder().join("Chain Step.clap");
    let library = unsafe { libloading::Library::new(file) }.unwrap();
    let count = unsafe { library.get::<extern "C" fn() -> usize>(b"steps_alive\0") };
    count.unwrap()()
}

// What one of them saves, set so.
fn state(settings: &[(u32, f64)]) -> Vec<u8> {
    let library = library_in(folder());
    let mut held = library.make("dev.kit.chain-step").unwrap();
    let mut runs = held.start(RATE as f64, BLOCK).unwrap();
    for (id, value) in settings {
        runs.set(*id, *value, 0);
    }
    assert!(runs.block(BLOCK, None));
    held.save().unwrap()
}

fn step(key: u32) -> Item {
    Item::Step(Step {
        key,
        which: Which {
            file: "Chain Step".into(),
            id: "dev.kit.chain-step".into(),
            name: "Chain Step".into(),
            maker: "kit".into(),
            version: "0.1.0".into(),
        },
        wear: Wear {
            matched: false,
            ..Wear::default()
        },
        ..Step::default()
    })
}

fn chain(steps: usize) -> Layout {
    Layout {
        items: (1..=steps as u32).map(step).collect(),
        last: steps as u32,
        ..Layout::default()
    }
}

// A project with a chain in it, each step saved as `states` has it.
fn project(settings: &[(usize, f64)], states: &[Vec<u8>]) -> Vec<u8> {
    let spec = Spec::of::<KitChain>();
    let shared = Shared::new(&spec);
    let keep = Keep::of::<KitChain>();
    for (index, plain) in settings {
        let param: &Param = &KitChain::PARAMS[*index];
        shared.set(*index, param.normalized(*plain));
    }
    let layout = chain(states.len()).write().to_string();
    keep.put(CHAIN, layout.as_bytes());
    for (k, state) in states.iter().enumerate() {
        keep.put(&format!("step.{}", k + 1), state);
    }
    kit::state::save(&spec, &shared, &keep)
}

fn sung() -> Vec<Vec<f32>> {
    let x = signals::sung(RATE);
    let mut y = x.clone();
    y.reverse();
    vec![x, y]
}

fn furthest(a: &[Vec<f32>], late: usize, want: impl Fn(usize, usize) -> f32) -> f32 {
    let off = a.iter().enumerate().flat_map(|(ch, a)| {
        let want = &want;
        let heard = a.iter().enumerate().skip(late);
        heard.map(move |(i, x)| (x - want(ch, i - late)).abs())
    });
    off.fold(0.0, f32::max)
}

fn driven(x: f32, by: f32) -> f32 {
    (x * by).tanh() / by.tanh()
}

#[test]
fn with_nothing_in_it_the_sound_goes_by() {
    let _one = alone();
    let sound = sung();
    let mut host = Host::load::<KitChain>(RATE, BLOCK);
    let out = host.render(&sound, sound[0].len(), BLOCK);
    assert_eq!(host.latency(), 0);
    assert_eq!(furthest(&out, 0, |ch, i| sound[ch][i]), 0.0);
}

#[test]
fn a_project_opens_with_its_plugins_in_it_and_is_saved_the_same() {
    let _one = alone();
    let sound = sung();
    let states = [state(&[(DRIVE, 3.0)]), state(&[(DRIVE, 1.5)])];
    let project = project(&[], &states);
    let before = alive();
    {
        let mut host = Host::load::<KitChain>(RATE, BLOCK);
        assert!(host.restore(&project));
        assert_eq!(alive(), before + 2);
        // From the first sample, as a host that renders at once has it.
        let out = host.render(&sound, sound[0].len(), BLOCK);
        let want = |ch: usize, i: usize| driven(driven(sound[ch][i], 3.0), 1.5);
        let off = furthest(&out, 0, want);
        assert!(off < 1e-6, "{off}");
        assert_eq!(host.save(), project);

        // Stopped and started by the host, they are the ones they were.
        host.restart();
        assert_eq!(alive(), before + 2);
        let again = host.render(&sound, sound[0].len(), BLOCK);
        assert!(furthest(&again, 0, want) < 1e-6);
    }
    assert_eq!(alive(), before, "none is left behind");
}

#[test]
fn a_chain_that_is_late_has_the_host_told_and_its_mix_lines_up() {
    let _one = alone();
    let sound = sung();
    let late = state(&[(LATE, 300.0)]);
    let project = project(&[(MIX, 50.0)], &[late]);
    let mut host = Host::load::<KitChain>(RATE, BLOCK);
    assert!(host.restore(&project));
    host.render(&sound, 4096, BLOCK);
    assert_eq!(host.restarts_asked(), 1);
    assert_eq!(host.restart(), 300);
    host.render(&[vec![0.0; 9600], vec![0.0; 9600]], 9600, BLOCK);
    let out = host.render(&sound, sound[0].len(), BLOCK);
    let off = furthest(&out, 300, |ch, i| sound[ch][i]);
    assert!(off < 1e-6, "{off}");
    assert_eq!(host.restarts_asked(), 1);
}

#[test]
fn its_levels_push_and_trim_and_it_is_matched_to_what_came_in() {
    let _one = alone();
    let tone: Vec<f32> = (0..96_000)
        .map(|i| 0.1 * (i as f32 * 440.0 / RATE * std::f32::consts::TAU).sin())
        .collect();
    let rms = |x: &[f32]| (x.iter().map(|x| x * x).sum::<f32>() / x.len() as f32).sqrt();
    let play = |settings: &[(usize, f64)]| {
        let mut host = Host::load::<KitChain>(RATE, BLOCK);
        assert!(host.restore(&project(settings, &[state(&[(DRIVE, 4.0)])])));
        let out = host.render(&[tone.clone(), tone.clone()], tone.len(), BLOCK);
        20.0 * (rms(&out[0][48_000..]) / rms(&tone[48_000..])).log10()
    };
    let louder = play(&[]);
    assert!(louder > 10.0, "{louder}");
    assert!((play(&[(OUTPUT, -6.0)]) - louder + 6.0).abs() < 0.05);
    let pushed = play(&[(GAIN_IN, 12.0)]);
    assert!(pushed > louder + 3.0 && pushed < louder + 12.0, "{pushed}");
    for settings in [&[(MATCH, 1.0)][..], &[(MATCH, 1.0), (GAIN_IN, 12.0)]] {
        let off = play(settings);
        assert!(off.abs() < 0.2, "{off}");
    }
    assert!((play(&[(MATCH, 1.0), (OUTPUT, 3.0)]) - 3.0).abs() < 0.2);
}

// An instance with its page open, played as the page waits.
struct Open {
    _desk: Desk,
    reach: Reach,
    host: kit::Runner<KitChain>,
    said: Vec<Value>,
}

impl Open {
    fn new() -> Self {
        let spec = Spec::of::<KitChain>();
        let shared = Arc::new(Shared::new(&spec));
        let keep = Arc::new(Keep::of::<KitChain>());
        let shop = Shop {
            folders: vec![folder().to_path_buf()],
            wire: None,
        };
        let desk = Desk::start(Box::new(Keeper::new(shop)), &shared, &keep, 0);
        let host = kit::Runner::joined(RATE, BLOCK, desk.common().as_ref());
        // What it holds goes with it, and it is asked for only while it
        // is here.
        std::mem::forget((shared, keep));
        Self {
            reach: desk.reach(),
            _desk: desk,
            host,
            said: Vec::new(),
        }
    }

    // What the page is told of `kind` once `is` says so.
    fn until(&mut self, kind: &str, is: impl Fn(&Value) -> bool) -> Value {
        let until = Instant::now() + Duration::from_secs(20);
        let sound = sung();
        loop {
            self.reach.errands();
            self.host.render(&sound, 4800, BLOCK);
            while let Some(said) = self.reach.said() {
                self.said.push(serde_json::from_str(&said).unwrap());
            }
            let found = self
                .said
                .iter()
                .rposition(|said| said["kind"] == kind && is(said));
            if let Some(found) = found {
                return self.said.remove(found);
            }
            assert!(
                Instant::now() < until,
                "never told of {kind}: {:?}",
                self.said
            );
            std::thread::sleep(Duration::from_millis(5));
        }
    }

    fn say(&mut self, said: Value) {
        self.said.clear();
        self.reach.hear(&said.to_string());
    }
}

#[test]
fn the_page_finds_a_plugin_puts_it_in_and_moves_its_settings() {
    let _one = alone();
    let mut open = Open::new();
    open.say(json!({ "open": true, "list": true }));
    let there = open.until("there", |_| true);
    assert_eq!(there["all"], json!(["Chain Step"]));

    open.say(json!({ "pick": "Chain Step", "for": 7 }));
    let picked = open.until("picked", |_| true);
    assert_eq!(picked["for"], 7);
    let which = &picked["all"][0];
    assert_eq!(
        (&which["name"], &which["version"]),
        (&json!("Chain Step"), &json!("0.1.0"))
    );

    open.say(json!({ "chain": { "steps": [which] } }));
    let chain = open.until("chain", |said| said["chain"]["steps"][0]["key"] == 1);
    assert_eq!(chain["not"], json!({}));
    assert_eq!(
        chain["chain"]["steps"][0]["match"], true,
        "matched, as a new step is"
    );

    open.until("river", |said| {
        said["joints"].as_array().is_some_and(|all| all.len() == 2)
    });
    open.say(json!({ "settings": 1 }));
    let rows = open.until("settings", |_| true);
    let row = |rows: &Value, id: u32| {
        let all = rows["rows"].as_array().unwrap().clone();
        all.into_iter().find(|row| row["id"] == id).unwrap()
    };
    assert_eq!(row(&rows, DRIVE)["title"], "Drive");
    open.say(json!({ "set": { "step": 1, "id": DRIVE, "to": 7.5 } }));
    open.until("river", |_| true);
    open.say(json!({ "settings": 1 }));
    let rows = open.until("settings", |_| true);
    assert_eq!(row(&rows, DRIVE)["at"], 7.5);
}

#[test]
fn a_plugin_that_is_not_there_is_named_and_says_why() {
    let _one = alone();
    let mut open = Open::new();
    open.say(json!({ "open": true, "pick": "Gone", "for": 1 }));
    let picked = open.until("picked", |_| true);
    assert_eq!(picked["trouble"], "It is not on this computer");

    let mut layout = chain(1);
    let Item::Step(gone) = &mut layout.items[0] else {
        panic!("a step");
    };
    gone.which.file = "Gone".into();
    open.say(json!({ "chain": layout.write() }));
    let told = open.until("chain", |said| said["not"]["1"].is_string());
    assert_eq!(told["not"]["1"], "It is not on this computer");
}
