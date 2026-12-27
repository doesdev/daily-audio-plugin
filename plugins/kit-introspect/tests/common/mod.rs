//! Instances of small plugins in one process, run as a host runs them,
//! with Kit Introspect among them and its editor open: for the tests,
//! and for the pictures in the manual, which show what it really read.
#![allow(dead_code)]

use kit::link::Running;
use kit::{Desk, Keep, Plugin, Reach, Runner, Shared, Spec, Transport};
use kit_introspect::KitIntrospect;
use kit_test::signals;
use serde_json::{Value, json};
use std::collections::HashMap;
use std::sync::Arc;
use std::time::{Duration, Instant};

pub const RATE: f32 = 48_000.0;
pub const BLOCK: usize = 512;

#[macro_export]
macro_rules! info {
    ($name:literal) => {
        &Info {
            name: $name,
            vendor: kit::VENDOR,
            url: "",
            description: "",
            version: "1.2.3",
            clap_id: concat!("dev.doesdev.test.", $name),
            vst3_processor: [1, 2, 3, 4],
            vst3_controller: [1, 2, 3, 5],
            role: Role::Effect,
            audio_in: 2,
            audio_out: 2,
            midi_in: false,
            midi_out: false,
            size: (400, 300),
            min_size: (400, 300),
        }
    };
}

/// One in a host.
pub struct Seat<P: Plugin> {
    pub shared: Arc<Shared>,
    pub keep: Arc<Keep>,
    pub runner: Runner<P>,
    _running: Option<Running>,
}

impl<P: Plugin> Seat<P> {
    pub fn new(track: &str) -> Self {
        kit::send::alone();
        let spec = Spec::of::<P>();
        let shared = Arc::new(Shared::new(&spec));
        let keep = Arc::new(Keep::of::<P>());
        shared.scope().looks.open(spec, &keep);
        shared.scope().links.set_track(track);
        shared.scope().set_rate(RATE);
        let running = kit::link::start(&shared, spec);
        let mut runner = Runner::<P>::new(RATE, BLOCK);
        shared.snapshot(&mut runner.params);
        runner.settle();
        runner.watch(shared.scope());
        Self {
            shared,
            keep,
            runner,
            _running: running,
        }
    }

    pub fn uid(&self) -> String {
        self.shared.scope().links.uid().to_string()
    }

    pub fn set(&self, index: usize, plain: f64) {
        self.shared.set(index, P::PARAMS[index].normalized(plain));
    }

    pub fn run(&mut self, at: usize, sound: &mut [Vec<f32>; 2]) {
        self.shared.snapshot(&mut self.runner.params);
        let song = Transport {
            playing: true,
            sample: Some(at as i64),
            ..Transport::default()
        };
        let given = sound.clone();
        self.runner.run(
            BLOCK,
            song,
            |ch, s, into| match given.get(ch) {
                Some(from) => into.copy_from_slice(&from[s..s + into.len()]),
                None => into.fill(0.0),
            },
            |ch, s, from| {
                if let Some(to) = sound.get_mut(ch) {
                    to[s..s + from.len()].copy_from_slice(from);
                }
            },
            |_| {},
        );
    }
}

/// Kit Introspect in the same host, with its editor open.
pub struct Looker {
    pub seat: Seat<KitIntrospect>,
    desk: Desk,
    pub said: HashMap<String, Value>,
    opened: Instant,
}

impl Looker {
    pub fn new() -> Self {
        Self::opened("")
    }

    /// One in a project that kept `looking` as what it looks at.
    pub fn opened(looking: &str) -> Self {
        let seat = Seat::new("Master");
        if !looking.is_empty() {
            seat.keep.put("looking", looking.as_bytes());
        }
        let desk = Desk::of::<KitIntrospect>(&seat.shared, &seat.keep).expect("a side");
        let looker = Self {
            seat,
            desk,
            said: Default::default(),
            opened: Instant::now(),
        };
        if !looking.is_empty() {
            let (spec, seat) = (Spec::of::<KitIntrospect>(), &looker.seat);
            let saved = kit::state::save(&spec, &seat.shared, &seat.keep);
            let loaded = kit::state::load(&spec, KitIntrospect::adopt, &saved);
            kit::state::take(&seat.shared, &seat.keep, loaded.expect("its own"));
        }
        looker.tells(json!({ "open": true }));
        looker
    }

    fn reach(&self) -> Reach {
        self.desk.reach()
    }

    pub fn tells(&self, message: Value) {
        self.reach().hear(&message.to_string());
    }

    pub fn hears(&mut self) {
        if self.opened.elapsed() > Duration::from_secs(1) {
            self.opened = Instant::now();
            self.tells(json!({}));
        }
        for text in self.reach().all_said() {
            let value: Value = serde_json::from_str(&text).expect("JSON");
            let kind = value["kind"].as_str().expect("a kind").to_string();
            self.said.insert(kind, value);
        }
    }

    pub fn told(&self, kind: &str) -> &Value {
        self.said.get(kind).unwrap_or(&Value::Null)
    }
}

/// Plays noise through `chain` and then the looker, about as fast as it
/// would be heard, until `done`.
pub fn plays(
    looker: &mut Looker,
    at: &mut usize,
    mut chain: impl FnMut(usize, &mut [Vec<f32>; 2]),
    mut done: impl FnMut(&mut Looker) -> bool,
) {
    let noise = signals::white(RATE, 4.0);
    let from = Instant::now();
    let began = *at;
    loop {
        looker.hears();
        if done(looker) {
            return;
        }
        assert!(
            from.elapsed() < Duration::from_secs(40),
            "it never came to that: {}, {}",
            looker.told("who")["stands"],
            looker.told("test")["trouble"]
        );
        let due = (from.elapsed().as_secs_f32() * RATE * 1.5) as usize;
        while *at - began < due {
            let i = *at % (noise.len() - 2 * BLOCK);
            let mut sound = [
                noise[i..i + BLOCK].iter().map(|x| x * 0.2).collect(),
                noise[i + BLOCK..i + 2 * BLOCK]
                    .iter()
                    .map(|x| x * 0.2)
                    .collect(),
            ];
            chain(*at, &mut sound);
            looker.seat.run(*at, &mut sound);
            *at += BLOCK;
        }
        std::thread::sleep(Duration::from_millis(3));
    }
}
