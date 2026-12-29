//! One plugin's sound taken by another as its sidechain, through the
//! runner as a host drives it, on a board nothing else can reach.

use kit::send::{SEND_IDS, Stands};
use kit::{
    Asset, Block, Board, Event, Info, Keep, Param, Plugin, Role, Runner, Shared, Spec, Transport,
    bypass, key, state,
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

// What a place in the song is told over, for a reading from 0 to 1.
const PLACES: f64 = 4096.0;

// Puts out what it was given on the left and its sidechain on the
// right, and says where in the song it was told it is.
struct Beside;

impl Plugin for Beside {
    const INFO: &'static Info = &Info {
        midi_in: true,
        midi_out: true,
        ..info("Beside")
    };
    const PARAMS: &'static [Param] = &[key(5)];
    const KEY_IN: u32 = 2;
    const METERS: &'static [Param] = &[kit::meter(6, "at", "At").fraction()];
    fn new() -> Self {
        Self
    }
    fn prepare(&mut self, _: f32, _: usize) {}
    fn process(&mut self, block: &mut Block) {
        let at = block.transport.sample.unwrap_or(0);
        block.meter(0, at as f64 / PLACES);
        for i in 0..block.events.len() {
            let e = block.events[i];
            block.send(e.offset as usize, e.data);
        }
        let (main, _, to) = block.keyed_io(0);
        to.copy_from_slice(main);
        let (_, key, to) = block.keyed_io(1);
        to.copy_from_slice(key);
    }
}

struct Instance<P: Plugin> {
    shared: Arc<Shared>,
    runner: Runner<P>,
    count: usize,
    // What went out on the right, and as notes, in the last block.
    right: Vec<f32>,
    notes: Vec<Event>,
}

impl<P: Plugin> Instance<P> {
    fn on(board: &Arc<Board>, set: &[(&str, f64)]) -> Self {
        Self::at(RATE, board, set)
    }

    fn at(rate: f32, board: &Arc<Board>, set: &[(&str, f64)]) -> Self {
        let spec = Spec::of::<P>();
        let shared = Arc::new(Shared::new(&spec));
        shared.scope().sends.open_on(board.clone());
        let mut it = Self {
            runner: Runner::new(rate, BLOCK),
            shared,
            count: 0,
            right: Vec::new(),
            notes: Vec::new(),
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
        let mut right = vec![0.0; BLOCK];
        self.notes.clear();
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
                let into = if ch == 0 { &mut out } else { &mut right };
                into[s..s + from.len()].copy_from_slice(from);
            },
            |note| self.notes.push(note),
        );
        self.right = right;
        self.count += BLOCK;
        out
    }
}

fn ramp(i: usize) -> f32 {
    (i % 4096) as f32 / 4096.0
}

fn chosen<P: Plugin>(board: &Arc<Board>, from: &Instance<P>) -> Instance<Follows> {
    let taker = Instance::<Follows>::on(board, &[("key", 1.0), ("key_sent", 1.0)]);
    taking(taker, from)
}

fn taking<P: Plugin, T: Plugin>(taker: Instance<T>, from: &Instance<P>) -> Instance<T> {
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

// How far `sound` is from a sine of `hz` at `rate`, whatever its phase
// and level: what is left of it, against what it is, in dB.
fn off_a_sine(sound: &[f32], hz: f64, rate: f64) -> f64 {
    let turn = std::f64::consts::TAU * hz / rate;
    let (mut ss, mut cc, mut sc, mut xs, mut xc) = (0.0, 0.0, 0.0, 0.0, 0.0);
    for (i, x) in sound.iter().enumerate() {
        let (s, c) = (i as f64 * turn).sin_cos();
        let x = f64::from(*x);
        (ss, cc, sc) = (ss + s * s, cc + c * c, sc + s * c);
        (xs, xc) = (xs + x * s, xc + x * c);
    }
    let under = ss * cc - sc * sc;
    let (a, b) = ((xs * cc - xc * sc) / under, (xc * ss - xs * sc) / under);
    let (mut left, mut all) = (0.0, 1e-30);
    for (i, x) in sound.iter().enumerate() {
        let (s, c) = (i as f64 * turn).sin_cos();
        left += (f64::from(*x) - a * s - b * c).powi(2);
        all += f64::from(*x).powi(2);
    }
    10.0 * (left / all).log10()
}

#[test]
fn a_sender_at_another_rate_is_heard_at_the_takers() {
    for (from, to) in [
        (44_100.0f32, 48_000.0f32),
        (48_000.0, 44_100.0),
        (96_000.0, 48_000.0),
        (48_000.0, 192_000.0),
        (192_000.0, 44_100.0),
    ] {
        for playing in [true, false] {
            let board = Arc::new(Board::own(4));
            let mut sender = Instance::<Halves>::at(from, &board, &[("send", 1.0)]);
            let mut taker = Instance::at(to, &board, &[("key", 1.0), ("key_sent", 1.0)]);
            taker = taking::<_, Follows>(taker, &sender);
            let hz = 997.0f64;
            let turn = std::f64::consts::TAU * hz / f64::from(from);
            let mut took = Vec::new();
            for k in 0..(to as usize / BLOCK) {
                // Each is run once its next block begins, as two that
                // go on together are.
                let now = ((k + 1) * BLOCK) as f64 / f64::from(to);
                while (sender.count as f64) < now * f64::from(from) {
                    let at = playing.then_some(sender.count as i64);
                    sender.block(at, |i| (i as f64 * turn).sin() as f32);
                }
                let at = playing.then_some(taker.count as i64);
                took.extend(taker.block(at, |_| 0.0));
            }
            let said = format!("{from} to {to}, playing {playing}");
            // Past the send coming in, and settling.
            let sound = &took[took.len() / 4..];
            let peak = sound.iter().fold(0.0f32, |p, x| p.max(x.abs()));
            assert!((peak - 0.5).abs() < 2e-3, "{said}: {peak} loud");
            let off = off_a_sine(sound, hz, f64::from(to));
            assert!(off < -80.0, "{said}: {off:.1} dB of something else");
            let told = &taker.told().taken[0];
            assert_eq!(told.stands, Stands::Taking, "{said}");
            // The song says when it was, so it is where it is said to be.
            if playing {
                let late = f64::from(told.late) / f64::from(to);
                let first = (took.len() / 4) as f64 / f64::from(to);
                let turn = std::f64::consts::TAU * hz;
                let worst = sound.iter().enumerate().fold(0.0f64, |worst, (i, x)| {
                    let then = first + i as f64 / f64::from(to) - late;
                    worst.max(((then * turn).sin() * 0.5 - f64::from(*x)).abs())
                });
                assert!(worst < 0.04, "{said}: {worst} off where it says it is");
                assert!(late < 0.004, "{said}: {late} s late");
            }
        }
    }
}

#[test]
fn what_a_taker_at_a_lower_rate_could_not_hold_does_not_fold_into_it() {
    let board = Arc::new(Board::own(4));
    let mut sender = Instance::<Halves>::at(96_000.0, &board, &[("send", 1.0)]);
    let taker = Instance::at(48_000.0, &board, &[("key", 1.0), ("key_sent", 1.0)]);
    let mut taker = taking::<_, Follows>(taker, &sender);
    let turn = std::f64::consts::TAU * 30_000.0 / 96_000.0;
    let mut peak = 0.0f32;
    for k in 0..400 {
        for _ in 0..2 {
            let at = Some(sender.count as i64);
            sender.block(at, |i| (i as f64 * turn).sin() as f32);
        }
        let took = taker.block(Some(taker.count as i64), |_| 0.0);
        if k > 100 {
            peak = took.iter().fold(peak, |p, x| p.max(x.abs()));
        }
    }
    assert!(peak < 1e-4, "a note over its top comes through at {peak}");
}

#[test]
fn waited_for_what_is_sent_is_on_time_whichever_the_host_runs_first() {
    // Set to wait in a render, playing has no more latency than it had.
    // A render waits a good while longer than it might have to.
    let long = 8192;
    for (wait, rendering, held) in [
        (0.0, false, 0),
        (0.0, true, 0),
        (1.0, false, 0),
        (1.0, true, long),
        (2.0, false, BLOCK),
        (2.0, true, long),
    ] {
        for taker_first in [true, false] {
            let board = Arc::new(Board::own(4));
            let mut sender = Instance::<Halves>::on(&board, &[("send", 1.0)]);
            let set = [("key", 1.0), ("key_sent", 1.0), ("key_wait", wait)];
            let mut taker = taking(Instance::<Beside>::on(&board, &set), &sender);
            taker.runner.set_rendering(rendering);
            let said = format!("wait {wait}, rendering {rendering}, first {taker_first}");
            assert_eq!(taker.runner.latency(), held as u32, "{said}");
            for k in 0..300i64 {
                let at = Some(k * BLOCK as i64);
                if !taker_first {
                    sender.block(at, ramp);
                }
                let main = taker.block(at, ramp);
                if taker_first {
                    sender.block(at, ramp);
                }
                if k < 150 {
                    continue;
                }
                let now = k as usize * BLOCK;
                assert_eq!(main[0], ramp(now - held), "{said}: its own sound");
                let late = if taker_first && held == 0 { BLOCK } else { 0 };
                let key: Vec<f32> = (0..BLOCK)
                    .map(|i| ramp(now - held - late + i) * 0.5)
                    .collect();
                assert_eq!(taker.right, key, "{said}, block {k}");
            }
        }
    }
}

#[test]
fn a_host_that_works_tracks_ahead_is_waited_for_as_long_as_it_takes() {
    let board = Arc::new(Board::own(4));
    let mut sender = Instance::<Halves>::on(&board, &[("send", 1.0)]);
    let set = [("key", 1.0), ("key_sent", 1.0), ("key_wait", 2.0)];
    let mut taker = taking(Instance::<Beside>::on(&board, &set), &sender);
    taker.runner.settle();
    let scope = taker.shared.scope();
    let ahead = 6;
    let mut started = 0;
    for k in 0..4000i64 {
        let main = taker.block(Some(k * BLOCK as i64), ramp);
        if k >= ahead {
            sender.block(Some((k - ahead) * BLOCK as i64), ramp);
        }
        taker.tend();
        // As a host does when it is asked to.
        if scope.restart_due() {
            started += 1;
            taker.runner.settle();
            continue;
        }
        if k > 3900 {
            assert_eq!(taker.right[0], main[0] * 0.5, "block {k}");
        }
    }
    assert_eq!(started, 1, "asked for once");
    assert_eq!(taker.runner.latency(), (ahead as u32 + 1) * BLOCK as u32);
    assert_eq!(taker.told().taken[0].late, 0);
}

#[test]
fn a_render_is_on_time_from_its_start_though_the_host_works_tracks_ahead() {
    for ahead in [0i64, 1, 20, 100] {
        let board = Arc::new(Board::own(4));
        let mut sender = Instance::<Halves>::on(&board, &[("send", 1.0)]);
        let set = [("key", 1.0), ("key_sent", 1.0), ("key_wait", 1.0)];
        let mut taker = taking(Instance::<Beside>::on(&board, &set), &sender);
        taker.runner.set_rendering(true);
        for k in 0..600i64 {
            let main = taker.block(Some(k * BLOCK as i64), ramp);
            if k >= ahead {
                sender.block(Some((k - ahead) * BLOCK as i64), ramp);
            }
            // The first of the song is the send fading in.
            if k * BLOCK as i64 > 8192 + 480 {
                let want: Vec<f32> = main.iter().map(|x| x * 0.5).collect();
                assert_eq!(taker.right, want, "{ahead} ahead, block {k}");
            }
        }
    }
}

// A host that makes up for how late a track is by giving it its sound
// that much sooner, and tells it so by its place in the song. `after`
// is how late what follows each is on its track: the sender's, and the
// taker's.
struct Early {
    after: [usize; 2],
    taker_first: bool,
    at: usize,
    started: [usize; 2],
}

impl Early {
    fn new(after: [usize; 2], taker_first: bool) -> Self {
        Self {
            after,
            taker_first,
            at: 0,
            started: [0; 2],
        }
    }

    fn give<P: Plugin>(&self, to: &mut Instance<P>, after: usize) {
        to.count = self.at + to.runner.latency() as usize + after;
        to.block(Some(to.count as i64), ramp);
    }

    // One block of each, and then what they ask for between two.
    fn block<P: Plugin, T: Plugin>(&mut self, sender: &mut Instance<P>, taker: &mut Instance<T>) {
        if self.taker_first {
            self.give(taker, self.after[1]);
        }
        self.give(sender, self.after[0]);
        if !self.taker_first {
            self.give(taker, self.after[1]);
        }
        self.at += BLOCK;
        if sender.is_started_again() {
            self.started[0] += 1;
        }
        if taker.is_started_again() {
            self.started[1] += 1;
        }
    }

    // What should be on the right of a taker that is on time.
    fn on_time(&self) -> Vec<f32> {
        let from = self.at - BLOCK + self.after[1];
        (from..from + BLOCK).map(|i| ramp(i) * 0.5).collect()
    }
}

impl<P: Plugin> Instance<P> {
    // As a host does when it is asked to.
    fn is_started_again(&mut self) -> bool {
        self.tend();
        let due = self.shared.scope().restart_due();
        if due {
            self.runner.settle();
        }
        due
    }
}

const WAITING: [(&str, f64); 3] = [("key", 1.0), ("key_sent", 1.0), ("key_wait", 2.0)];

#[test]
fn a_host_that_makes_up_for_a_late_track_by_starting_it_sooner_is_on_time_too() {
    // How late what follows each is, how often each is started again
    // at the most, and how late each then is.
    for (after, started, late) in [
        ([0, 0], [1, 0], [BLOCK, BLOCK]),
        // Enough of its own: no more is asked of it than a block.
        ([5 * BLOCK, 0], [1, 0], [BLOCK, BLOCK]),
        // What follows the taker has it further ahead than either knew.
        ([0, 600], [2, 1], [BLOCK + 600, BLOCK + 600]),
    ] {
        for taker_first in [true, false] {
            let board = Arc::new(Board::own(4));
            let mut sender = Instance::<Halves>::on(&board, &[("send", 1.0)]);
            let mut taker = taking(Instance::<Beside>::on(&board, &WAITING), &sender);
            taker.runner.settle();
            let mut host = Early::new(after, taker_first);
            let said = format!("{after:?} after, first {taker_first}");
            for k in 0..6000 {
                host.block(&mut sender, &mut taker);
                if k > 4000 {
                    assert_eq!(taker.right, host.on_time(), "{said}, block {k}");
                }
            }
            for (is, most) in host.started.iter().zip(started) {
                assert!(*is <= most, "{said}: started {:?}", host.started);
            }
            let is = [sender.runner.latency(), taker.runner.latency()];
            for (is, most) in is.iter().zip(late) {
                assert!(*is as usize <= most, "{said}: {is} late");
            }
            assert_eq!(taker.told().taken[0].late, 0, "{said}");
        }
    }
}

#[test]
fn a_sender_that_does_not_hold_back_is_not_waited_for_longer_and_longer() {
    let board = Arc::new(Board::own(4));
    let mut sender = Instance::<Halves>::on(&board, &[("send", 1.0)]);
    let mut taker = taking(Instance::<Beside>::on(&board, &WAITING), &sender);
    taker.runner.settle();
    let mut started = 0;
    // One from before it could be asked to: it is never told.
    for k in 0..40_000 {
        let at = k * BLOCK;
        taker.count = at + taker.runner.latency() as usize;
        taker.block(Some(taker.count as i64), ramp);
        sender.count = at;
        sender.block(Some(at as i64), ramp);
        started += taker.is_started_again() as usize;
    }
    assert!(started <= 1, "asked for {started} times");
    assert!(taker.runner.latency() as usize <= 3 * BLOCK);
    // It says how late it is, and does not say it is not.
    assert_eq!(taker.told().taken[0].late as usize, BLOCK);
    let from = 39_998 * BLOCK;
    let late: Vec<f32> = (from..from + BLOCK).map(|i| ramp(i) * 0.5).collect();
    assert_eq!(taker.right, late);
}

#[test]
fn a_render_is_on_time_from_its_start_in_a_host_that_starts_a_late_track_sooner() {
    for wait in [1.0, 2.0] {
        let board = Arc::new(Board::own(4));
        let mut sender = Instance::<Halves>::on(&board, &[("send", 1.0)]);
        let set = [("key", 1.0), ("key_sent", 1.0), ("key_wait", wait)];
        let mut taker = taking(Instance::<Beside>::on(&board, &set), &sender);
        sender.tend();
        sender.runner.set_rendering(true);
        taker.runner.set_rendering(true);
        let mut host = Early::new([0, 39], true);
        for k in 0..600 {
            host.block(&mut sender, &mut taker);
            // The send fades in at the first of the song.
            if k * BLOCK > 8192 + 480 {
                assert_eq!(taker.right, host.on_time(), "wait {wait}, block {k}");
            }
        }
        assert_eq!(host.started, [0, 0], "never in the middle of one");
    }
}

#[test]
fn a_sender_holds_back_only_while_it_is_waited_for() {
    let board = Arc::new(Board::own(4));
    let mut sender = Instance::<Halves>::on(&board, &[("send", 1.0)]);
    let mut taker = taking(Instance::<Beside>::on(&board, &WAITING[..2]), &sender);
    let mut host = Early::new([0, 0], false);
    // What it is asked for when, and how late it then is.
    for (wait, late) in [(0.0, 0), (1.0, 0), (2.0, BLOCK), (1.0, 0), (2.0, BLOCK)] {
        taker.set("key_wait", wait);
        (0..20).for_each(|_| host.block(&mut sender, &mut taker));
        assert_eq!(sender.runner.latency() as usize, late, "wait {wait}");
    }
    // The taker has gone, with its plugin.
    drop(taker);
    sender.block(Some(0), ramp);
    sender.is_started_again();
    sender.block(Some(0), ramp);
    sender.is_started_again();
    assert_eq!(sender.runner.latency(), 0);
}

// Two sidechains, and nothing of its own to hear.
struct Twice;

impl Plugin for Twice {
    const INFO: &'static Info = &info("Twice");
    const PARAMS: &'static [Param] = &[key(5)];
    const KEY_IN: u32 = 2;
    const KEYS: u32 = 2;
    fn new() -> Self {
        Self
    }
    fn prepare(&mut self, _: f32, _: usize) {}
    fn process(&mut self, _: &mut Block) {}
}

#[test]
fn one_that_takes_from_two_has_both_hold_back() {
    let board = Arc::new(Board::own(4));
    let mut senders = [0, 1].map(|_| Instance::<Halves>::on(&board, &[("send", 1.0)]));
    let taker = Instance::<Twice>::on(
        &board,
        &[("key_sent", 1.0), ("key_sent_2", 1.0), ("key_wait", 2.0)],
    );
    for (k, sender) in senders.iter().enumerate() {
        let who = sender.shared.scope().links.uid();
        let scope = taker.shared.scope();
        scope.sends.choose(k, who, &scope.links);
    }
    taker.tend();
    for sender in &mut senders {
        assert_eq!(sender.told().taken_by.len(), 1);
        assert!(sender.is_started_again());
        assert_eq!(sender.runner.latency() as usize, BLOCK);
    }
    drop(taker);
    for sender in &mut senders {
        assert_eq!(sender.told().taken_by, []);
    }
}

#[test]
fn a_sender_that_holds_back_does_so_with_its_notes_and_to_the_bit_in_doubles() {
    let board = Arc::new(Board::own(4));
    let mut sender = Instance::<Beside>::on(&board, &[("send", 1.0)]);
    let _taker = taking(Instance::<Beside>::on(&board, &WAITING), &sender);
    sender.tend();
    sender.runner.settle();
    let held = sender.runner.latency() as usize;
    assert_eq!(held, BLOCK);
    sender.runner.push(Event {
        offset: 10,
        data: [0x90, 60, 100],
    });
    let first = sender.block(Some(0), |i| ramp(i) + 0.1);
    assert_eq!(first, vec![0.0; BLOCK], "nothing yet");
    assert!(sender.notes.is_empty(), "not before its sound");
    let then = sender.block(Some(BLOCK as i64), ramp);
    let want: Vec<f32> = (0..BLOCK).map(|i| ramp(i) + 0.1).collect();
    assert_eq!(then, want);
    let came: Vec<u32> = sender.notes.iter().map(|e| e.offset).collect();
    assert_eq!(came, [10]);

    let fine = |i: usize| (i as f64 * 0.37).sin() / 3.0;
    let mut out = Vec::new();
    for k in 0..4 {
        sender.runner.run_fine(
            BLOCK,
            Transport::default(),
            |_, s, into| {
                let from = k * BLOCK + s;
                into.iter_mut()
                    .enumerate()
                    .for_each(|(i, x)| *x = fine(from + i));
            },
            |ch, _, from| {
                if ch == 0 {
                    out.extend_from_slice(from);
                }
            },
            |_| {},
        );
    }
    let want: Vec<f64> = (0..3 * BLOCK).map(fine).collect();
    assert_eq!(out[BLOCK..], want);
}

#[test]
fn a_sender_that_comes_and_goes_does_not_have_a_taker_wait_longer() {
    let board = Arc::new(Board::own(4));
    let mut sender = Instance::<Halves>::on(&board, &[("send", 1.0)]);
    let set = [("key", 1.0), ("key_sent", 1.0), ("key_wait", 2.0)];
    let mut taker = taking(Instance::<Beside>::on(&board, &set), &sender);
    taker.runner.settle();
    let scope = taker.shared.scope();
    for k in 0..12_000i64 {
        taker.block(Some(k * BLOCK as i64), ramp);
        // Rested by its host now and then, as a silent track may be.
        if k / 1000 % 2 == 0 {
            sender.block(Some(k * BLOCK as i64), ramp);
        }
        taker.tend();
        assert!(!scope.restart_due(), "block {k}");
    }
    assert_eq!(taker.runner.latency(), BLOCK as u32);
}

#[test]
fn a_sound_that_is_held_back_takes_its_notes_and_its_place_in_the_song_with_it() {
    let board = Arc::new(Board::own(4));
    let set = [("key", 1.0), ("key_sent", 1.0), ("key_wait", 2.0)];
    let mut taker = Instance::<Beside>::on(&board, &set);
    taker.runner.settle();
    taker.runner.push(Event {
        offset: 10,
        data: [0x90, 60, 100],
    });
    taker.block(Some(1000), ramp);
    assert!(taker.notes.is_empty(), "not before its sound");
    assert_eq!(taker.runner.meters()[0] * PLACES, 1000.0 - BLOCK as f64);
    taker.block(Some(1000 + BLOCK as i64), ramp);
    let came: Vec<u32> = taker.notes.iter().map(|e| e.offset).collect();
    assert_eq!(came, [10]);
}

#[test]
fn a_state_without_what_it_sent_is_the_same_otherwise() {
    let spec = Spec::of::<Beside>();
    let sent = |spec: &Spec| {
        let ids = spec.params.iter().map(|p| p.id & !0xff);
        ids.map(|id| id == kit::send::SEND_IDS).collect::<Vec<_>>()
    };
    let values: Vec<f64> = spec.params.iter().map(|_| 1.0).collect();
    let ccs = vec![Some(7); spec.params.len()];
    let mut parts = kit::Parts::new();
    parts.put(kit::send::PART, b"who");
    parts.put("chain", b"its own");
    let whole = state::encode_whole(&spec, &values, &ccs, &[], &parts);
    let bare = state::without_sending(&whole);
    let loaded = state::load(&spec, |_| None, &bare).unwrap();
    assert_eq!(loaded.sends, None);
    assert_eq!(loaded.parts.get("chain"), Some(&b"its own"[..]));
    assert_eq!(loaded.parts.iter().count(), 1);
    for (i, sent) in sent(&spec).into_iter().enumerate() {
        let p = &spec.params[i];
        let (value, cc) = match sent {
            true => (p.default_norm(), None),
            false => (1.0, Some(7)),
        };
        assert_eq!(
            (loaded.values[i], loaded.learnt[i]),
            (value, cc),
            "{}",
            p.key
        );
    }
    assert_eq!(state::without_sending(b"not one"), b"not one");
}

// The number of a short pulse this far apart.
fn pulse(apart: &str) -> u64 {
    let all = kit::made::all().pulses;
    let one = all.iter().find(|(name, _)| *name == apart);
    one.unwrap_or_else(|| panic!("no {apart}")).1[0]
}

impl<P: Plugin> Instance<P> {
    // One block at `beats` of a song at 120, with `played` in it.
    fn beat(&mut self, beats: Option<f64>, played: &[Event]) -> [Vec<f32>; 2] {
        played.iter().for_each(|e| self.runner.push(*e));
        let mut out = [vec![0.0; BLOCK], vec![0.0; BLOCK]];
        self.notes.clear();
        self.runner.run(
            BLOCK,
            Transport {
                playing: beats.is_some(),
                beats,
                tempo: Some(120.0),
                sample: beats.map(|b| (b * 24_000.0).round() as i64),
                ..Transport::default()
            },
            |_, s, into| {
                for (i, x) in into.iter_mut().enumerate() {
                    *x = ramp(self.count + s + i);
                }
            },
            |ch, s, from| out[ch][s..s + from.len()].copy_from_slice(from),
            |note| self.notes.push(note),
        );
        self.count += BLOCK;
        out
    }

    fn choose(&self, id: u64) {
        let scope = self.shared.scope();
        scope.sends.choose(0, id, &scope.links);
        self.tend();
    }
}

#[test]
fn a_pulse_at_the_tempo_is_a_sidechain_with_no_track_behind_it() {
    let board = Arc::new(Board::own(4));
    let mut taker = Instance::<Follows>::on(&board, &[("key", 1.0), ("key_sent", 1.0)]);
    taker.choose(pulse("1/4"));
    // A block that begins ten samples before the second beat.
    let from = 1.0 - 10.0 / 24_000.0;
    let [left, right] = taker.beat(Some(from), &[]);
    assert!(left[..10].iter().all(|x| *x == 0.0));
    assert!(left[10] != 0.0, "it falls on the beat");
    assert_eq!(left, right);
    let told = taker.told();
    assert_eq!(told.taken[0].stands, Stands::Taking);
    assert_eq!(told.taken[0].named.name, "Pulse, 1/4");
    assert_eq!(told.taken[0].late, 0);
    // Stopped, there is no beat to fall on, and it says so.
    for _ in 0..20 {
        taker.beat(None, &[]);
    }
    let [left, _] = taker.beat(None, &[]);
    assert_eq!(left, vec![0.0; BLOCK]);
    assert_eq!(taker.told().taken[0].stands, Stands::Quiet);
    // With the host's own routing chosen it is gone.
    taker.set("key_sent", 0.0);
    let [left, _] = taker.beat(Some(from), &[]);
    assert_ne!(left[10], 0.0, "the host's own sidechain");
}

#[test]
fn notes_played_to_an_effect_are_its_sidechain_and_nothing_else_of_its() {
    let board = Arc::new(Board::own(4));
    let note = |offset, data| Event { offset, data };
    let mut taker = Instance::<Beside>::on(&board, &[("key", 1.0), ("key_sent", 1.0)]);
    taker.choose(kit::made::NOTES);
    let [_, key] = taker.beat(None, &[note(20, [0x90, 48, 100])]);
    assert!(key[..20].iter().all(|x| *x == 0.0));
    assert!(key[20] != 0.0, "on its own sample, with no song playing");
    // One that plays notes still has them.
    assert_eq!(taker.notes.len(), 1);
}

#[test]
fn waited_for_what_is_made_here_falls_with_the_sound_it_is_for() {
    // The sound is held back for a sidechain that is sent. One made
    // here is held back with it, and so is what is played.
    let board = Arc::new(Board::own(4));
    let set = [("key", 1.0), ("key_sent", 1.0), ("key_wait", 2.0)];
    let mut taker = Instance::<Beside>::on(&board, &set);
    taker.choose(pulse("1/4"));
    taker.runner.settle();
    let mut heard = Vec::new();
    for b in 0..40 {
        let beats = 1.0 + (b as f64 * BLOCK as f64 - 1000.0) / 24_000.0;
        let [main, key] = taker.beat(Some(beats), &[]);
        heard.extend(main.into_iter().zip(key));
    }
    // What was in the song at the beat, and where the pulse starts.
    let first = heard.iter().position(|(_, key)| *key != 0.0).expect("one");
    assert!(first >= 1000 + BLOCK, "{first}: held back");
    assert_eq!(heard[first].0, ramp(1000));
}

#[test]
fn a_project_keeps_what_is_made_here_and_an_older_release_hears_nobody() {
    let board = Arc::new(Board::own(4));
    let set = [("key", 1.0), ("key_sent", 1.0)];
    let taker = Instance::<Follows>::on(&board, &set);
    taker.choose(pulse("1/8T"));
    let kept = taker.shared.scope().sends.save(&taker.shared);
    let text = String::from_utf8(kept.clone().expect("something")).unwrap();
    assert!(text.contains("Pulse, 1/8T"), "{text}");
    let mut other = Instance::<Follows>::on(&board, &set);
    other.shared.scope().sends.load(kept.as_deref());
    other.tend();
    let [left, _] = other.beat(Some(1.0), &[]);
    assert!(left.iter().any(|x| *x != 0.0));
    assert_eq!(other.told().taken[0].named.name, "Pulse, 1/8T");
}

#[test]
fn a_sidechain_is_taken_as_loud_as_it_is_set_to_be_wherever_it_comes_from() {
    let board = Arc::new(Board::own(4));
    // The host's: 0.7 throughout, and no other setting touches it.
    let mut routed = Instance::<Follows>::on(&board, &[("key", 1.0)]);
    assert_eq!(routed.block(None, ramp), vec![0.7; BLOCK], "to the bit");
    // A change is a line over the block, and then it is there.
    routed.set("key_taken", 12.0);
    let moving = routed.block(None, ramp);
    assert!(moving.windows(2).all(|w| w[0] < w[1]), "no step");
    let want = 0.7 * 10f32.powf(12.0 / 20.0);
    let there = routed.block(None, ramp);
    assert!(there.iter().all(|x| (x - want).abs() < 1e-5));
    // One set before it is first heard is there from the first sample.
    let set = [("key", 1.0), ("key_sent", 1.0), ("key_taken", -6.0)];
    let mut half = Instance::<Follows>::on(&board, &set);
    let mut whole = Instance::<Follows>::on(&board, &set[..2]);
    for taker in [&half, &whole] {
        taker.choose(pulse("1/4"));
    }
    let [quieter, _] = half.beat(Some(1.0), &[]);
    let [as_made, _] = whole.beat(Some(1.0), &[]);
    let by = 10f32.powf(-6.0 / 20.0);
    assert!(as_made.iter().any(|x| *x != 0.0));
    for (a, b) in quieter.iter().zip(&as_made) {
        assert!((a - b * by).abs() < 1e-6);
    }
}
