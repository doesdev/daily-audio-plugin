//! One plugin's sound taken by another as its sidechain, through the
//! runner as a host drives it, on a board nothing else can reach.

use kit::send::{SEND_IDS, Stands};
use kit::{
    Asset, Block, Board, Info, Keep, Param, Plugin, Role, Runner, Shared, Spec, Transport, bypass,
    key, state,
};
use std::sync::Arc;

const RATE: f32 = 48_000.0;
const BLOCK: usize = 64;

const fn info(name: &'static str) -> Info {
    Info {
        name,
        vendor: "kit",
        url: "",
        description: "",
        version: "0.0.0",
        clap_id: "dev.kit.sends",
        vst3_processor: [1, 2, 3, 4],
        vst3_controller: [5, 6, 7, 8],
        role: Role::Effect,
        audio_in: 2,
        audio_out: 2,
        midi_in: false,
        midi_out: false,
        size: (400, 300),
        min_size: (200, 100),
    }
}

// Halves what it is given.
struct Halves;

impl Plugin for Halves {
    const INFO: &'static Info = &info("Halves");
    const PARAMS: &'static [Param] = &[bypass(3)];
    const ASSETS: &'static [Asset] = &[];
    fn new() -> Self {
        Self
    }
    fn prepare(&mut self, _: f32, _: usize) {}
    fn process(&mut self, block: &mut Block) {
        for ch in 0..2 {
            let (from, to) = block.io(ch);
            to.iter_mut().zip(from).for_each(|(o, i)| *o = i * 0.5);
        }
    }
}

// Sends and does nothing else.
struct Only;

impl Plugin for Only {
    const INFO: &'static Info = &info("Only");
    const PARAMS: &'static [Param] = &[bypass(3)];
    const SENDER: bool = true;
    fn new() -> Self {
        Self
    }
    fn prepare(&mut self, _: f32, _: usize) {}
    fn process(&mut self, block: &mut Block) {
        for ch in 0..2 {
            let (from, to) = block.io(ch);
            to.copy_from_slice(from);
        }
    }
}

// Puts out its sidechain, where it is set to one.
struct Follows;

impl Plugin for Follows {
    const INFO: &'static Info = &info("Follows");
    const PARAMS: &'static [Param] = &[key(5)];
    const KEY_IN: u32 = 2;
    fn new() -> Self {
        Self
    }
    fn prepare(&mut self, _: f32, _: usize) {}
    fn process(&mut self, block: &mut Block) {
        for ch in 0..2 {
            let (_, key, to) = block.keyed_io(ch);
            to.copy_from_slice(key);
        }
    }
}

struct Instance<P: Plugin> {
    shared: Arc<Shared>,
    runner: Runner<P>,
    count: usize,
}

impl<P: Plugin> Instance<P> {
    fn on(board: &Arc<Board>, set: &[(&str, f64)]) -> Self {
        let spec = Spec::of::<P>();
        let shared = Arc::new(Shared::new(&spec));
        shared.scope().sends.open_on(board.clone());
        let mut it = Self {
            runner: Runner::new(RATE, BLOCK),
            shared,
            count: 0,
        };
        set.iter().for_each(|(key, plain)| it.set(key, *plain));
        it.runner.settle();
        it.runner.watch(it.shared.scope());
        it.tend();
        it
    }

    fn set(&mut self, key: &str, plain: f64) {
        let spec = Spec::of::<P>();
        let at = spec.params.iter().position(|p| p.key == key);
        let at = at.unwrap_or_else(|| panic!("no {key}"));
        self.shared.set(at, spec.params[at].normalized(plain));
        self.shared.snapshot(&mut self.runner.params);
    }

    fn tend(&self) {
        self.shared.scope().sends.tend(&self.shared);
    }

    fn told(&self) -> kit::send::Told {
        self.shared.scope().sends.told(&self.shared.scope().links)
    }

    // One block of `sound`, or of a count that never repeats, with
    // the song at `at`.
    fn block(&mut self, at: Option<i64>, sound: impl Fn(usize) -> f32) -> Vec<f32> {
        let mut out = vec![0.0; BLOCK];
        let start = self.count;
        self.runner.run(
            BLOCK,
            Transport {
                playing: at.is_some(),
                sample: at,
                ..Transport::default()
            },
            |ch, s, into| {
                for (i, x) in into.iter_mut().enumerate() {
                    // Only the first two are its own input.
                    *x = if ch < 2 { sound(start + s + i) } else { 0.7 };
                }
            },
            |ch, s, from| {
                if ch == 0 {
                    out[s..s + from.len()].copy_from_slice(from);
                }
            },
            |_| {},
        );
        self.count += BLOCK;
        out
    }
}

fn ramp(i: usize) -> f32 {
    (i % 4096) as f32 / 4096.0
}

fn chosen<P: Plugin>(board: &Arc<Board>, from: &Instance<P>) -> Instance<Follows> {
    let taker = Instance::<Follows>::on(board, &[("key", 1.0), ("key_sent", 1.0)]);
    let me = from.shared.scope().links.uid();
    taker
        .shared
        .scope()
        .sends
        .choose(0, me, &taker.shared.scope().links);
    taker.tend();
    taker
}

#[test]
fn every_plugin_has_the_kits_settings_after_its_own() {
    let halves = Spec::of::<Halves>();
    assert_eq!((halves.own, halves.params.len()), (1, 16));
    assert_eq!(halves.params[1].id, SEND_IDS);
    assert!(halves.by_key("key_sent").is_none(), "it takes no sidechain");
    let follows = Spec::of::<Follows>();
    assert_eq!(follows.by_key("key_sent").unwrap().id, SEND_IDS + 0x80);
    for spec in [halves, follows, Spec::of::<Only>()] {
        assert_eq!(spec.problems(), Vec::<String>::new());
    }
    assert_eq!(halves.by_key("send").unwrap().default, 0.0);
    assert_eq!(Spec::of::<Only>().by_key("send").unwrap().default, 1.0);
}

#[test]
fn what_one_sends_is_the_others_sidechain_at_the_same_moment() {
    let board = Arc::new(Board::own(4));
    let mut sender = Instance::<Halves>::on(&board, &[("send", 1.0)]);
    let mut taker = chosen(&board, &sender);
    for k in 0..40i64 {
        let at = Some(k * BLOCK as i64);
        let made = sender.block(at, ramp);
        let took = taker.block(at, |_| 0.0);
        // The first few are the send coming in.
        if k > 4 {
            assert_eq!(took, made, "block {k}");
        }
    }
    let told = taker.told();
    assert_eq!(told.taken[0].stands, Stands::Taking);
    assert_eq!(told.taken[0].owner, told.offered[0].owner);
    assert_eq!(told.taken[0].late, 0);
    assert_eq!(told.taken[0].named.plugin, "Halves");
}

#[test]
fn a_copy_sends_nothing_and_takes_what_it_took() {
    let board = Arc::new(Board::own(4));
    let sender = Instance::<Halves>::on(&board, &[("send", 1.0)]);
    let copy = Instance::<Halves>::on(&board, &[]);
    copy.shared.scope().links.keep_quiet();
    let mut copy = copy;
    copy.set("send", 1.0);
    copy.tend();
    assert!(!copy.told().sending);

    let taker = Instance::<Follows>::on(&board, &[("key", 1.0), ("key_sent", 1.0)]);
    taker.shared.scope().links.keep_quiet();
    let me = sender.shared.scope().links.uid();
    let sends = &taker.shared.scope().sends;
    sends.choose(0, me, &taker.shared.scope().links);
    taker.tend();
    assert_eq!(
        taker.told().offered.len(),
        1,
        "only the one that is no copy"
    );
    assert_eq!(taker.told().taken[0].owner, me);
}

#[test]
fn a_taker_run_before_its_sender_is_one_block_late_and_stays_so() {
    for playing in [true, false] {
        let board = Arc::new(Board::own(4));
        let mut sender = Instance::<Halves>::on(&board, &[("send", 1.0)]);
        let mut taker = chosen(&board, &sender);
        let mut was = Vec::new();
        for k in 0..60i64 {
            let at = playing.then_some(k * BLOCK as i64);
            let took = taker.block(at, |_| 0.0);
            if k > 8 {
                assert_eq!(took, was, "block {k}, playing {playing}");
            }
            was = sender.block(at, ramp);
        }
    }
}

#[test]
fn a_host_that_runs_them_in_either_order_by_turns_costs_one_block_and_no_jitter() {
    let board = Arc::new(Board::own(4));
    let mut sender = Instance::<Halves>::on(&board, &[("send", 1.0)]);
    let mut taker = chosen(&board, &sender);
    let mut was = Vec::new();
    for k in 0..200i64 {
        let at = Some(k * BLOCK as i64);
        let first = (k * 7 % 5) < 2;
        let (took, made) = match first {
            true => {
                let took = taker.block(at, |_| 0.0);
                (took, sender.block(at, ramp))
            }
            false => {
                let made = sender.block(at, ramp);
                (taker.block(at, |_| 0.0), made)
            }
        };
        if k > 12 {
            assert_eq!(took, was, "block {k}");
        }
        was = made;
    }
    assert_eq!(taker.told().taken[0].late, BLOCK as u32);
}

#[test]
fn a_loop_is_taken_round_with_the_sender() {
    let board = Arc::new(Board::own(4));
    let mut sender = Instance::<Halves>::on(&board, &[("send", 1.0)]);
    let mut taker = chosen(&board, &sender);
    for k in 0..100i64 {
        let at = Some((k % 30) * BLOCK as i64);
        let made = sender.block(at, ramp);
        let took = taker.block(at, |_| 0.0);
        if k > 4 {
            assert_eq!(took, made, "block {k}");
        }
    }
}

#[test]
fn a_sidechain_that_is_routed_is_the_hosts_whatever_is_sent() {
    let board = Arc::new(Board::own(4));
    let mut sender = Instance::<Halves>::on(&board, &[("send", 1.0)]);
    let mut taker = chosen(&board, &sender);
    taker.set("key_sent", 0.0);
    sender.block(Some(0), ramp);
    assert_eq!(taker.block(Some(0), |_| 0.0), vec![0.7; BLOCK]);
}

#[test]
fn with_its_sender_gone_it_hears_silence_and_says_so() {
    let board = Arc::new(Board::own(4));
    let mut sender = Instance::<Halves>::on(&board, &[("send", 1.0)]);
    let mut taker = chosen(&board, &sender);
    (0..20).for_each(|_| drop(sender.block(None, ramp)));
    // It has stopped: nothing it last sent goes round and round.
    (0..4).for_each(|_| drop(taker.block(None, |_| 0.0)));
    assert_eq!(taker.block(None, |_| 0.0), vec![0.0; BLOCK]);
    assert_eq!(taker.told().taken[0].stands, Stands::Quiet);
    drop(sender);
    taker.tend();
    assert_eq!(taker.block(None, |_| 0.0), vec![0.0; BLOCK]);
    let told = taker.told();
    assert_eq!(told.taken[0].stands, Stands::Away);
    assert_eq!(told.taken[0].named.plugin, "Halves", "what it was called");
}

#[test]
fn the_mix_is_between_what_came_in_and_what_was_made() {
    for (mix, want) in [(0.0, 0.8), (100.0, 0.4), (50.0, 0.6)] {
        let board = Arc::new(Board::own(4));
        let set = [("send", 1.0), ("send_mix", mix)];
        let mut sender = Instance::<Halves>::on(&board, &set);
        let mut taker = chosen(&board, &sender);
        let mut took = Vec::new();
        for _ in 0..40 {
            sender.block(None, |_| 0.8);
            took = taker.block(None, |_| 0.0);
        }
        assert!((took[0] - want).abs() < 1e-4, "mix {mix}: {}", took[0]);
    }
}

#[test]
fn a_plugin_that_only_sends_mixes_with_silence_and_rests_in_bypass() {
    for (key, plain, want) in [
        ("send_mix", 100.0, 0.8),
        ("send_mix", 25.0, 0.2),
        ("send_level", -6.0206, 0.4),
        ("bypass", 1.0, 0.0),
        ("send", 0.0, 0.0),
    ] {
        let board = Arc::new(Board::own(4));
        let mut sender = Instance::<Only>::on(&board, &[]);
        let mut taker = chosen(&board, &sender);
        sender.set(key, plain);
        let mut took = Vec::new();
        for _ in 0..200 {
            let heard = sender.block(None, |_| 0.8)[0];
            assert!((heard - 0.8).abs() < 1e-6, "what is heard: {heard}");
            took = taker.block(None, |_| 0.0);
        }
        assert!((took[0] - want).abs() < 1e-3, "{key} {plain}: {}", took[0]);
    }
}

#[test]
fn a_send_by_band_leaves_out_the_band_it_is_told_to_and_says_how_late_that_is() {
    let level = |hz: f32| {
        let board = Arc::new(Board::own(4));
        let mut sender = Instance::<Only>::on(&board, &[]);
        let mut taker = chosen(&board, &sender);
        // Set while it runs, as a person does: the filters are made
        // off the audio thread and handed over.
        for (key, plain) in [
            ("send_bands", 2.0),
            ("send_border_1", 1000.0),
            ("send_mix_1", 100.0),
            ("send_mix_2", 0.0),
        ] {
            sender.set(key, plain);
        }
        let sine = |i: usize| (i as f32 * hz * std::f32::consts::TAU / RATE).sin();
        let mut peak = 0.0f32;
        for k in 0..400 {
            if k == 2 {
                sender.tend();
            }
            sender.block(None, sine);
            let took = taker.block(None, |_| 0.0);
            if k > 200 {
                peak = took.iter().fold(peak, |p, x| p.max(x.abs()));
            }
        }
        sender.tend();
        taker.block(None, |_| 0.0);
        (peak, taker.told().taken[0].late)
    };
    let (low, late) = level(200.0);
    let (high, _) = level(5000.0);
    assert!((low - 1.0).abs() < 0.02, "the band kept: {low}");
    assert!(high < 0.01, "the band left out: {high}");
    assert_eq!(late, 240, "5 ms, as the bands need");
}

#[test]
fn a_project_brings_back_who_it_is_what_it_is_called_and_who_it_takes_from() {
    let saved = |shared: &Shared, spec: &Spec, keep: &Keep| state::save(spec, shared, keep);
    let board = Arc::new(Board::own(4));
    let sender = Instance::<Halves>::on(&board, &[("send", 1.0)]);
    sender.shared.scope().sends.call("  Kick \n in ");
    sender.tend();
    let taker = chosen(&board, &sender);
    let keep = Keep::of::<Halves>();
    let (one, two) = (
        saved(&sender.shared, &Spec::of::<Halves>(), &keep),
        saved(&taker.shared, &Spec::of::<Follows>(), &keep),
    );
    drop((sender, taker));

    // Opened again with the taker first, as a host may.
    let taker = Instance::<Follows>::on(&board, &[]);
    let sender = Instance::<Halves>::on(&board, &[]);
    let load = |shared: &Shared, spec: &Spec, bytes: &[u8]| {
        let loaded = state::load(spec, |_| None, bytes).unwrap();
        assert!(loaded.parts.is_empty(), "the kit's own is not the plugin's");
        state::take(shared, &Keep::of::<Halves>(), loaded);
    };
    load(&taker.shared, &Spec::of::<Follows>(), &two);
    assert_eq!(taker.told().taken[0].stands, Stands::Away);
    assert_eq!(taker.told().taken[0].named.name, "Kick   in");
    load(&sender.shared, &Spec::of::<Halves>(), &one);
    assert_eq!(sender.told().name, "Kick   in");

    // The very next block has it, with nobody having looked since.
    let (mut taker, mut sender) = (taker, sender);
    for it in 0..10 {
        sender.shared.snapshot(&mut sender.runner.params);
        taker.shared.snapshot(&mut taker.runner.params);
        if it == 0 {
            sender.runner.settle();
        }
        sender.block(Some(it * BLOCK as i64), |_| 0.8);
        let took = taker.block(Some(it * BLOCK as i64), |_| 0.0);
        assert!(it == 0 || took[BLOCK - 1] > 0.0, "block {it}");
    }
}

#[test]
fn a_plugin_that_never_sent_saves_what_it_always_saved() {
    let board = Arc::new(Board::own(4));
    let it = Instance::<Halves>::on(&board, &[]);
    let spec = Spec::of::<Halves>();
    let bytes = state::save(&spec, &it.shared, &Keep::of::<Halves>());
    let settings = it.shared.values();
    let alone = state::encode_whole(&spec, &settings, &[], &[], &kit::Parts::new());
    assert_eq!(bytes, alone, "its settings and nothing of sending");
}

#[test]
fn a_duplicated_sender_can_be_chosen_apart_from_the_first() {
    let board = Arc::new(Board::own(4));
    let first = Instance::<Halves>::on(&board, &[("send", 1.0)]);
    let bytes = state::save(&Spec::of::<Halves>(), &first.shared, &Keep::of::<Halves>());
    let copy = Instance::<Halves>::on(&board, &[]);
    let loaded = state::load(&Spec::of::<Halves>(), |_| None, &bytes).unwrap();
    state::take(&copy.shared, &Keep::of::<Halves>(), loaded);

    let of_first = chosen(&board, &first);
    let id = of_first.told().taken[0].id;
    let of_copy = chosen(&board, &copy);
    copy.tend();
    of_copy.tend();
    assert_ne!(of_copy.told().taken[0].id, id, "it has a number of its own");
    assert_eq!(copy.told().taken_by.len(), 1);
    of_first.tend();
    assert_eq!(of_first.told().taken[0].id, id, "and the first keeps its");
    assert_eq!(first.told().taken_by.len(), 1);
}

#[test]
fn one_that_is_not_sending_is_waited_for_and_taken_once_it_does() {
    let board = Arc::new(Board::own(4));
    let mut other = Instance::<Halves>::on(&board, &[]);
    // It is known by who it is before it has room.
    other.set("send", 1.0);
    other.tend();
    other.set("send", 0.0);
    other.tend();
    let taker = chosen(&board, &other);
    assert_eq!(taker.told().taken[0].id, 0);
    assert_eq!(taker.told().taken[0].stands, Stands::Away);
    other.set("send", 1.0);
    other.tend();
    taker.tend();
    assert_ne!(taker.told().taken[0].id, 0);
    assert_eq!(other.told().taken_by.len(), 1);
}

#[test]
fn it_is_never_its_own_sidechain() {
    let board = Arc::new(Board::own(4));
    let mut it = Instance::<Follows>::on(&board, &[("key", 1.0), ("key_sent", 1.0), ("send", 1.0)]);
    let me = it.shared.scope().links.uid();
    assert!(it.told().offered.is_empty());
    it.shared
        .scope()
        .sends
        .choose(0, me, &it.shared.scope().links);
    it.tend();
    (0..20).for_each(|_| drop(it.block(None, |_| 0.5)));
    assert_eq!(it.told().taken[0].stands, Stands::Away);
}

#[test]
fn nothing_is_reached_until_a_hosts_wrapper_says_it_may_be() {
    let spec = Spec::of::<Only>();
    let shared = Arc::new(Shared::new(&spec));
    let mut runner = Runner::<Only>::new(RATE, BLOCK);
    runner.watch(shared.scope());
    shared.scope().sends.tend(&shared);
    let out = runner.render(&[vec![0.5; 256], vec![0.5; 256]], 256, BLOCK);
    assert_eq!(out[0], vec![0.5; 256]);
    let told = shared.scope().sends.told(&shared.scope().links);
    assert!(!told.sending && told.offered.is_empty());
}
