//! A small plugin made through the CLAP entry, the way a host
//! loads it: what the kit's CLAP side must do for any plugin.

use kit::{Block, Event, Info, Param, Plugin, Role, level, list, meter, range};
use kit_clap::testing::{Host, Out, conforms};

const GAIN: usize = 0;
const INVERT: usize = 1;

// Adds whatever is on its sidechain, so a test can see it arrive.
// Scales what it hears, passes each note through, meters its output.
struct Gain(bool);

impl Plugin for Gain {
    const INFO: &'static Info = &Info {
        name: "Gain",
        vendor: "kit",
        url: "https://example.invalid",
        description: "Louder or quieter",
        version: "0.1.0",
        clap_id: "dev.kit.gain",
        vst3_processor: [0x1111_0001, 0x2222_0002, 0x3333_0003, 0x4444_0004],
        vst3_controller: [0x5555_0005, 0x6666_0006, 0x7777_0007, 0x8888_0008],
        role: Role::Effect,
        audio_in: 2,
        audio_out: 2,
        midi_in: true,
        midi_out: true,
        size: (480, 300),
        min_size: (320, 200),
    };
    const PARAMS: &'static [Param] = &[
        range(10, "gain", "Gain", "Level", (0.0, 2.0, 1.0), ""),
        list(11, "invert", "Invert", "Level", &["Off", "On"], 0),
    ];
    const METERS: &'static [Param] = &[meter(12, "out", "Output")];
    const KEY_IN: u32 = 2;
    const KEYS: u32 = 2;

    fn new() -> Self {
        Self(false)
    }

    fn prepare(&mut self, _rate: f32, _max_block: usize) {}

    // Later when rendering, as a plugin with finer filters would be.
    fn rendering(&mut self, on: bool) {
        self.0 = on;
    }

    fn latency(&self) -> u32 {
        if self.0 { 5 } else { 0 }
    }

    fn process(&mut self, block: &mut Block) {
        let sign = if block.on(INVERT) { -1.0 } else { 1.0 };
        let gain = block.value(GAIN) * sign;
        let mut peak = 0.0;
        for ch in 0..block.outputs() {
            let (input, key, output) = block.keyed_io(ch);
            output
                .iter_mut()
                .zip(input)
                .zip(key)
                .for_each(|((o, i), k)| *o = i * gain + k);
            // And half of whatever is on its second.
            let (_, second, output) = block.keyed_io_of(1, ch);
            output
                .iter_mut()
                .zip(second)
                .for_each(|(o, k)| *o += 0.5 * k);
            peak = level::peak(output).max(peak);
        }
        for i in 0..block.events.len() {
            let e = block.events[i];
            block.send(e.offset as usize, e.data);
        }
        block.meter(0, level::to_fraction(peak));
    }
}

#[test]
fn conforms_as_a_clap() {
    conforms::<Gain>();
}

#[test]
fn audio_follows_automation_by_host_id() {
    let mut host = Host::load::<Gain>(48_000.0, 64);
    let ramp: Vec<f32> = (0..200).map(|i| i as f32 / 200.0).collect();

    let plain = host.render(&[ramp.clone(), ramp.clone()], 200, 64);
    assert_eq!(plain[0], ramp, "unity at the default");

    host.set(10, 0.25);
    host.set(11, 1.0);
    let moved = host.render(std::slice::from_ref(&ramp), 200, 64);
    let want: Vec<f32> = ramp.iter().map(|s| s * -0.5).collect();
    assert_eq!(moved[1], want, "a mono input, halved and inverted, on both");
}

#[test]
fn notes_come_back_out_once() {
    let mut host = Host::load::<Gain>(48_000.0, 64);
    host.send(Event {
        offset: 9,
        data: [0x90, 60, 100],
    });
    host.block(64);
    assert_eq!(host.sent(), [Out::Midi(9, [0x90, 60, 100])]);

    host.block(64);
    assert!(host.sent().is_empty(), "the note is not sent twice");
}

#[test]
fn takes_more_than_the_promised_block() {
    // Promised 16, handed 64: in pieces, each read before written.
    let mut host = Host::load::<Gain>(48_000.0, 64);
    let mut small = Host::load_promised::<Gain>(48_000.0, 16, 64);
    let ramp: Vec<f32> = (0..64).map(|i| i as f32).collect();
    host.set(10, 1.0);
    small.set(10, 1.0);

    let want = host.render(std::slice::from_ref(&ramp), 64, 64);
    let got = small.render(std::slice::from_ref(&ramp), 64, 64);
    assert_eq!(got, want);
}

#[test]
fn pressure_on_a_key_and_how_fast_it_is_let_go_are_carried_however_they_are_said() {
    let mut host = Host::load::<Gain>(48_000.0, 64);
    let played = [
        (0, [0x93, 60, 100]),
        (9, [0xA3, 60, 45]),
        (30, [0x83, 60, 88]),
        (31, [0x83, 62, 0]),
    ];
    for says in [Host::send, Host::send_in_words] {
        for (offset, data) in played {
            says(&mut host, Event { offset, data });
        }
        host.block(64);
        assert_eq!(host.sent(), played.map(|(at, data)| Out::Midi(at, data)));
    }
}

#[test]
fn a_learned_controller_moves_its_setting() {
    let spec = kit::Spec::of::<Gain>();
    let mut host = Host::load::<Gain>(48_000.0, 64);
    let learnt: Vec<Option<u8>> = spec
        .params
        .iter()
        .map(|p| (p.id == 10).then_some(74))
        .collect();
    let saved = kit::state::encode_learnt(&spec, &spec.defaults(), &learnt);
    assert!(host.restore(&saved));
    let before = host.value(10);

    // A controller no setting has learned moves nothing.
    host.send(Event {
        offset: 0,
        data: [0xB0, 20, 127],
    });
    host.block(64);
    assert_eq!(host.value(10), before);

    host.send(Event {
        offset: 0,
        data: [0xB3, 74, 127],
    });
    host.block(64);
    // All the way up: Gain runs to 2, and CLAP speaks in plain values.
    assert_eq!(host.value(10), Some(2.0));
    assert_eq!(kit::state::learnt(&spec, &host.save()), learnt);
}

#[test]
fn a_sidechain_arrives_on_its_own_input_and_is_silent_when_not_fed() {
    let mut host = Host::load::<Gain>(48_000.0, 64);
    let ramp: Vec<f32> = (0..200).map(|i| i as f32 / 200.0).collect();
    let key = vec![0.25_f32; 200];

    // Two channels in and nothing else: the sidechain is silence, and
    // the second input channel is not mistaken for it.
    let alone = host.render(&[ramp.clone(), ramp.clone()], 200, 64);
    assert_eq!(alone[1], ramp);

    // Channels past the plugin's own input are its sidechain.
    let fed = host.render(&[ramp.clone(), ramp.clone(), key.clone(), key], 200, 64);
    let want: Vec<f32> = ramp.iter().map(|s| s + 0.25).collect();
    assert_eq!(fed[0], want);
    assert_eq!(fed[1], want);
}

#[test]
fn a_second_sidechain_arrives_on_its_own_input_and_is_not_taken_for_the_first() {
    let mut host = Host::load::<Gain>(48_000.0, 64);
    let ramp: Vec<f32> = (0..200).map(|i| i as f32 / 200.0).collect();
    let (first, second) = (vec![0.25_f32; 200], vec![0.5_f32; 200]);
    let silent = vec![0.0_f32; 200];

    // The second alone: the first is silence, and the plugin adds
    // half of its second.
    let fed = host.render(
        &[
            ramp.clone(),
            ramp.clone(),
            silent.clone(),
            silent,
            second.clone(),
            second.clone(),
        ],
        200,
        64,
    );
    let want: Vec<f32> = ramp.iter().map(|s| s + 0.25).collect();
    assert!(fed[0] == want && fed[1] == want);

    // Both, each on its own.
    let fed = host.render(
        &[
            ramp.clone(),
            ramp.clone(),
            first.clone(),
            first,
            second.clone(),
            second,
        ],
        200,
        64,
    );
    // The first added and then half the second, as the plugin
    // does it: to the last bit.
    let want: Vec<f32> = ramp.iter().map(|s| (s + 0.25) + 0.25).collect();
    assert!(fed[0] == want && fed[1] == want);
}

// Another instance on the machine, listening: what it hears of this
// one's track is what a person linking would be shown.
fn heard_track(of: &str) -> impl Fn() -> Option<String> {
    let heard = heard_peer(of);
    move || heard().map(|p| p.track)
}

fn heard_peer(of: &str) -> impl Fn() -> Option<kit::link::Peer> {
    use std::sync::Arc;
    let spec = kit::Spec::of::<Gain>();
    let shared = Arc::new(kit::Shared::new(&spec));
    let running = kit::link::start(&shared, spec);
    assert!(running.is_some(), "a port to link on");
    let of = of.to_string();
    move || {
        let _held = &running;
        (0..600).find_map(|_| {
            std::thread::sleep(std::time::Duration::from_millis(5));
            let peers = shared.scope().links.peers();
            peers.into_iter().find(|p| p.track == of)
        })
    }
}

#[test]
fn the_track_a_host_names_is_what_other_instances_hear() {
    let host = Host::load::<Gain>(48_000.0, 64);
    let first = heard_track("Drum Bus");
    let renamed = heard_track("Kit");

    host.name_track("Drum Bus");
    assert_eq!(first().as_deref(), Some("Drum Bus"));
    // And when the track is renamed.
    host.name_track("Kit");
    assert_eq!(renamed().as_deref(), Some("Kit"));
}

#[test]
fn the_colour_a_host_has_the_track_in_is_what_other_instances_hear() {
    let host = Host::load::<Gain>(48_000.0, 64);
    let heard = heard_peer("Kit");
    host.name_track("Kit");
    assert_eq!(heard().and_then(|p| p.colour), Some(0xE0_40_7F));
}

#[test]
fn a_host_about_to_render_is_told_how_late_the_plugin_is_then() {
    let mut host = Host::load::<Gain>(48_000.0, 64);
    assert_eq!(host.latency(), 0);
    host.offline(true);
    assert_eq!(host.latency(), 5);
    host.offline(false);
    assert_eq!(host.latency(), 0);
}

// Late by as many samples as its one setting says, as it was last
// settled: a delay and nothing else.
struct Follows {
    late: usize,
    kept: Vec<f32>,
    at: usize,
    rendering: bool,
}

impl Plugin for Follows {
    const INFO: &'static Info = &Info {
        name: "Follows",
        clap_id: "dev.kit.follows",
        vst3_processor: [0x1111_0011, 0x2222_0012, 0x3333_0013, 0x4444_0014],
        vst3_controller: [0x5555_0015, 0x6666_0016, 0x7777_0017, 0x8888_0018],
        audio_in: 1,
        audio_out: 1,
        midi_in: false,
        midi_out: false,
        ..*Gain::INFO
    };
    const PARAMS: &'static [Param] = &[
        range(20, "late", "Late", "", (0.0, 100.0, 0.0), "").step(1.0),
        // More latency still, but only when rendering, and not in the
        // key: read when the plugin is prepared and at no other time.
        range(21, "more", "More", "", (0.0, 100.0, 0.0), "").step(1.0),
    ];

    fn new() -> Self {
        Self {
            late: 0,
            kept: Vec::new(),
            at: 0,
            rendering: false,
        }
    }

    fn rendering(&mut self, on: bool) {
        self.rendering = on;
    }

    fn settle(&mut self, settings: &[f64]) {
        let more = Self::PARAMS[1].plain(settings[1]) as usize;
        self.late = Self::latency_key(settings) as usize + if self.rendering { more } else { 0 };
    }

    fn latency_key(settings: &[f64]) -> u32 {
        Self::PARAMS[0].plain(settings[0]) as u32
    }

    fn prepare(&mut self, _rate: f32, _max_block: usize) {
        self.kept = vec![0.0; self.late.max(1)];
        self.at = 0;
    }

    fn latency(&self) -> u32 {
        self.late as u32
    }

    fn process(&mut self, block: &mut Block) {
        let (input, output) = block.io(0);
        for (o, i) in output.iter_mut().zip(input) {
            match self.late {
                0 => *o = *i,
                _ => {
                    *o = std::mem::replace(&mut self.kept[self.at], *i);
                    self.at = (self.at + 1) % self.late;
                }
            }
        }
    }
}

#[test]
fn a_latency_that_follows_a_setting_is_asked_for_and_then_told() {
    let ramp = vec![(1..=256).map(|i| i as f32).collect::<Vec<f32>>()];
    let mut host = Host::load::<Follows>(48_000.0, 64);
    assert_eq!(host.latency(), 0);

    // The setting is automated to 30. The plugin asks, once, to be
    // started again, and until it has been it is no later than it
    // said it was.
    host.set(20, 0.3);
    let out = host.render(&ramp, 256, 64);
    assert_eq!(out[0], ramp[0]);
    assert_eq!(host.restarts_asked(), 1);
    assert_eq!(host.latency(), 0);

    // The host does, and is told the new latency, which is the true
    // one.
    assert_eq!(host.restart(), 30);
    let out = host.render(&ramp, 256, 64);
    assert_eq!(out[0][30..], ramp[0][..226]);
    assert_eq!(host.restarts_asked(), 1, "it has what it asked for");
}

#[test]
fn a_sidechain_that_is_waited_for_has_the_host_told_how_long() {
    let (sent, wait) = (kit::send::SEND_IDS + 0x80, kit::send::SEND_IDS + 0x90);
    let ramp: Vec<f32> = (1..=256).map(|i| i as f32).collect();
    let sound = [ramp.clone(), ramp.clone()];
    let mut host = Host::load::<Gain>(48_000.0, 64);
    host.set(sent, 1.0);
    host.set(wait, 1.0);
    host.block(64);
    host.block(64);
    assert_eq!(host.restarts_asked(), 1);
    assert_eq!(host.restart(), 64, "a block");
    let out = host.render(&sound, 256, 64);
    assert_eq!(out[0][64..], ramp[..192]);

    // Set to wait in a render alone, only a render is later.
    host.set(wait, 0.5);
    host.block(64);
    assert_eq!(host.restarts_asked(), 2);
    assert_eq!(host.restart(), 0);
    host.offline(true);
    assert_eq!(host.restart(), 8192 + 5);
}

#[test]
fn a_saved_latency_is_asked_for_when_restored_into_a_running_plugin() {
    let mut host = Host::load::<Follows>(48_000.0, 64);
    host.set(20, 0.4);
    host.block(64);
    let saved = host.save();

    let mut other = Host::load::<Follows>(48_000.0, 64);
    assert!(other.restore(&saved));
    other.block(64);
    assert_eq!(other.restarts_asked(), 1);
    assert_eq!(other.restart(), 40);
}

#[test]
fn a_render_is_prepared_for_the_settings_as_they_are_and_not_the_defaults() {
    let mut host = Host::load::<Follows>(48_000.0, 64);
    host.set(21, 0.05);
    host.block(64);
    assert_eq!(host.latency(), 0, "playing, it is no later for it");
    // About to render, the host stops it, says so and starts it
    // again: what it is told then is for the settings as they stand.
    host.offline(true);
    assert_eq!(host.latency(), 5);
    host.offline(false);
    assert_eq!(host.latency(), 0);
}

// A sound no single can hold.
fn fine_sound(frames: usize) -> Vec<Vec<f64>> {
    let side = |turn: f64| (0..frames).map(|i| 0.3 * (i as f64 * turn).sin()).collect();
    vec![side(0.0171), side(0.0233)]
}

#[test]
fn a_host_working_in_doubles_gets_its_sound_back_in_doubles() {
    let mut host = Host::load::<Gain>(48_000.0, 64);
    let sound = fine_sound(300);
    assert!(sound[0].iter().any(|x| *x as f32 as f64 != *x));
    // At unity nothing is changed, and nothing is rounded: promised
    // 16 and handed 64, so in pieces too.
    let mut small = Host::load_promised::<Gain>(48_000.0, 16, 64);
    assert_eq!(host.render_fine(&sound, 300, 64), sound);
    assert_eq!(small.render_fine(&sound, 300, 64), sound);

    // Halved and upside down: the change is as fine as a single.
    host.set(10, 0.25);
    host.set(11, 1.0);
    let moved = host.render_fine(&sound, 300, 64);
    for ch in 0..2 {
        for (got, x) in moved[ch].iter().zip(&sound[ch]) {
            assert!((got + 0.5 * x).abs() < 4e-8, "{got} for {}", -0.5 * x);
        }
    }

    // And in singles after, as before.
    let ramp: Vec<f32> = (0..200).map(|i| i as f32 / 200.0).collect();
    let want: Vec<f32> = ramp.iter().map(|s| s * -0.5).collect();
    assert_eq!(host.render(std::slice::from_ref(&ramp), 200, 64)[1], want);
}

#[test]
fn a_sidechain_in_doubles_is_heard() {
    let mut host = Host::load::<Gain>(48_000.0, 64);
    let mut sound = fine_sound(64);
    sound.push(vec![0.25; 64]);
    sound.push(vec![0.25; 64]);
    let out = host.render_fine(&sound, 64, 64);
    for (got, x) in out[0].iter().zip(&sound[0]) {
        assert!((got - (x + 0.25)).abs() < 4e-8, "{got}");
    }
}

// As late as its side says, which makes something on a thread of its
// own and may only say so on the host's.
struct Grown {
    late: usize,
    kept: Vec<f32>,
    at: usize,
}

// The threads of the hosts whose plugin may begin: a busy machine can
// be so long loading one that it would be done before it was set up,
// and then there is nothing left to ask the host for.
static GROWING: std::sync::Mutex<Vec<std::thread::ThreadId>> = std::sync::Mutex::new(Vec::new());

struct Grows {
    host: std::thread::ThreadId,
    given: bool,
}

impl kit::Side for Grows {
    fn tick(&mut self, hand: &kit::Hand) {
        let host = self.host;
        if self.given || !GROWING.lock().unwrap().contains(&host) {
            return;
        }
        self.given = true;
        hand.on_main(move |hand| {
            assert_eq!(std::thread::current().id(), host);
            hand.later(30);
        });
    }
}

impl Plugin for Grown {
    const INFO: &'static Info = &Info {
        name: "Grown",
        clap_id: "dev.kit.grown",
        vst3_processor: [0x1111_0021, 0x2222_0022, 0x3333_0023, 0x4444_0024],
        vst3_controller: [0x5555_0025, 0x6666_0026, 0x7777_0027, 0x8888_0028],
        ..*Follows::INFO
    };
    const PARAMS: &'static [Param] = &[];

    fn new() -> Self {
        Self {
            late: 0,
            kept: Vec::new(),
            at: 0,
        }
    }

    fn side() -> Option<Box<dyn kit::Side>> {
        Some(Box::new(Grows {
            host: std::thread::current().id(),
            given: false,
        }))
    }

    fn later(&mut self, frames: u32) {
        self.late = frames as usize;
    }

    fn prepare(&mut self, _rate: f32, _max_block: usize) {
        self.kept = vec![0.0; self.late.max(1)];
        self.at = 0;
    }

    fn latency(&self) -> u32 {
        self.late as u32
    }

    fn process(&mut self, block: &mut Block) {
        let (input, output) = block.io(0);
        for (o, i) in output.iter_mut().zip(input) {
            match self.late {
                0 => *o = *i,
                _ => {
                    *o = std::mem::replace(&mut self.kept[self.at], *i);
                    self.at = (self.at + 1) % self.late;
                }
            }
        }
    }
}

#[test]
fn what_a_side_makes_on_the_hosts_thread_can_make_the_plugin_later() {
    let ramp = vec![(1..=256).map(|i| i as f32).collect::<Vec<f32>>()];
    let mut host = Host::load::<Grown>(48_000.0, 64);
    let me = std::thread::current().id();
    GROWING.lock().unwrap().push(me);
    let until = std::time::Instant::now() + std::time::Duration::from_secs(5);
    // It asks to be called back, and until it is nothing is changed.
    let mut before = host.restarts_asked();
    while !host.free() {
        assert_eq!(before, 0);
        before = host.restarts_asked();
        assert!(std::time::Instant::now() < until, "it never asked");
        std::thread::sleep(std::time::Duration::from_millis(1));
    }
    // With nothing playing the host is asked all the same, once.
    assert_eq!(host.restarts_asked(), 1);
    assert_eq!(host.latency(), 0);
    assert_eq!(host.render(&ramp, 256, 64)[0], ramp[0]);
    assert_eq!(host.restarts_asked(), 1);

    assert_eq!(host.restart(), 30);
    let out = host.render(&ramp, 256, 64);
    assert_eq!(out[0][30..], ramp[0][..226]);
    assert_eq!(host.restarts_asked(), 1, "it has what it asked for");
}

// Takes no notes of its own, and puts out its sidechain.
struct Deaf;

impl Plugin for Deaf {
    const INFO: &'static Info = &Info {
        name: "Deaf",
        clap_id: "dev.kit.deaf",
        vst3_processor: [0x1111_0021, 0x2222_0022, 0x3333_0023, 0x4444_0024],
        vst3_controller: [0x5555_0025, 0x6666_0026, 0x7777_0027, 0x8888_0028],
        midi_in: false,
        midi_out: false,
        ..*Gain::INFO
    };
    const PARAMS: &'static [Param] = &[];
    const KEY_IN: u32 = 2;

    fn new() -> Self {
        Self
    }

    fn prepare(&mut self, _rate: f32, _max_block: usize) {}

    fn process(&mut self, block: &mut Block) {
        assert!(block.events.is_empty(), "it never asked for notes");
        for ch in 0..2 {
            let (_, key, output) = block.keyed_io(ch);
            output.copy_from_slice(key);
        }
    }
}

#[test]
fn notes_played_to_an_effect_that_takes_none_can_be_its_sidechain() {
    let mut host = Host::load::<Deaf>(48_000.0, 64);
    host.set(kit::send::SEND_IDS + 0x80, 1.0);
    let scope = host.scope();
    scope.sends.choose(0, kit::made::NOTES, &scope.links);
    host.block(64);
    assert!(host.output(0).iter().all(|x| *x == 0.0));
    host.send(Event {
        offset: 9,
        data: [0x90, 60, 100],
    });
    host.block(64);
    assert!(host.output(0)[..9].iter().all(|x| *x == 0.0));
    assert!(host.output(0)[9] != 0.0, "on its own sample");
    host.block(64);
    assert!(host.output(0).iter().any(|x| *x != 0.0), "while it is held");
}

// What the host asked, a line to each, with the first number of it.
fn asked(host: &Host) -> Vec<String> {
    let line = |called: &kit::Called| format!("{} {}", called.call.word(), called.numbers[0]);
    host.scope().calls.all().iter().map(line).collect()
}

#[test]
fn what_the_host_asked_for_is_written_down_in_its_order() {
    let mut host = Host::load::<Gain>(48_000.0, 64);
    let quiet = vec![vec![0.0; 256]; 2];
    host.render(&quiet, 256, 64);
    let bytes = host.save();
    host.offline(true);
    host.render(&quiet, 256, 64);
    host.offline(false);
    host.restore(&bytes);
    host.render(&quiet, 256, 64);
    let play = ["processing 1", "blocks 4"];
    let stop = ["processing 0", "active 0"];
    let want = [
        &["begin 0", "setup 48000"][..],
        &play,
        &["save 596"],
        &stop,
        &["render 1", "setup 48000"],
        &play,
        &stop,
        &[
            "render 0",
            "setup 48000",
            "processing 1",
            "load 596",
            "blocks 4",
        ],
    ];
    assert_eq!(asked(&host), want.concat());
}
