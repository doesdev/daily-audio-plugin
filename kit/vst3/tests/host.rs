//! A small plugin loaded through its VST3 factory, the way a host
//! loads it: what the kit's VST3 side must do for any plugin.

use kit::{Block, Event, Info, Param, Plugin, Role, level, list, meter, range};
use kit_vst3::testing::{Host, conforms};
use std::sync::atomic::{AtomicBool, Ordering};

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
fn conforms_as_a_vst3() {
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
fn notes_and_meters_come_back_out() {
    let mut host = Host::load::<Gain>(48_000.0, 64);
    (0..2).for_each(|ch| host.input(ch).fill(0.5));
    host.send(Event {
        offset: 9,
        data: [0x90, 60, 100],
    });
    host.block(64);

    assert_eq!(host.sent().iter().map(|e| e.1).collect::<Vec<_>>(), [9]);
    let reported = host.reported();
    assert_eq!(reported.len(), 1);
    let (id, value) = reported[0];
    assert_eq!(id, 12);
    assert!((value - level::to_fraction(0.5)).abs() < 1e-9, "{value}");

    host.block(64);
    assert!(host.sent().is_empty(), "the note is not sent twice");
    assert!(host.reported().is_empty(), "a meter that has not moved");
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
fn a_learned_controller_moves_its_setting_and_the_host_is_told() {
    let spec = kit::Spec::of::<Gain>();
    let mut host = Host::load::<Gain>(48_000.0, 64);
    // Gain (id 10) learned controller 74 in some earlier session.
    let learnt: Vec<Option<u8>> = spec
        .params
        .iter()
        .map(|p| (p.id == 10).then_some(74))
        .collect();
    let saved = kit::state::encode_learnt(&spec, &spec.defaults(), &learnt);
    assert!(host.restore(&saved));

    // A controller no setting has learned moves nothing.
    host.set(kit_vst3::CC_PARAMS + 20, 1.0);
    host.block(64);
    assert!(host.reported().iter().all(|&(id, _)| id != 10));

    // The host turns controller 74 into its stand-in parameter; the
    // setting follows, and the host hears where it went.
    host.set(kit_vst3::CC_PARAMS + 74, 1.0);
    host.block(64);
    assert!(
        host.reported().contains(&(10, 1.0)),
        "{:?}",
        host.reported()
    );

    // And what was learned is saved again.
    assert_eq!(kit::state::learnt(&spec, &host.save()), learnt);
}

// Gain passes on whatever MIDI it is handed, so what comes out is
// what went in.
#[test]
fn controllers_pressure_and_bend_reach_a_plugin_with_their_channel_and_sample() {
    let mut host = Host::load::<Gain>(48_000.0, 64);
    let midi = |offset: u32, data: [u8; 3]| Event { offset, data };
    // As a host hands each to a VST3: not as an event, but by moving
    // the parameter that stands in for it.
    assert!(host.play(midi(40, [0xB2, 7, 100])));
    assert!(host.play(midi(5, [0xE0, 0x00, 0x40])));
    assert!(host.play(midi(5, [0xE9, 0x7F, 0x7F])));
    assert!(host.play(midi(63, [0xDF, 90, 0])));
    assert!(host.play(midi(0, [0xB0, 1, 0])));
    host.block(64);
    let mut sent = host.sent_played();
    sent.sort();
    assert_eq!(
        sent,
        [
            (0, 0, 1, 0, 0),
            // Bend at rest on one channel, and all the way up on
            // another: fourteen bits, both halves.
            (5, 0, 129, 0x00, 0x40),
            (5, 9, 129, 0x7F, 0x7F),
            (40, 2, 7, 100, 0),
            (63, 15, 128, 90, 0),
        ]
    );
    // Nothing is played twice, and nothing lingers.
    host.block(64);
    assert_eq!(host.sent_played(), []);
    // What is not a controller, pressure or bend is not for this road.
    assert!(!host.play(midi(0, [0x90, 60, 100])));
}

#[test]
fn pressure_on_a_key_and_how_fast_it_is_let_go_are_carried_in_and_out() {
    let mut host = Host::load::<Gain>(48_000.0, 64);
    let midi = |offset: u32, data: [u8; 3]| Event { offset, data };
    let played = [
        midi(0, [0x93, 60, 100]),
        midi(9, [0xA3, 60, 45]),
        midi(30, [0x83, 60, 88]),
        midi(31, [0x83, 62, 0]),
    ];
    for one in played {
        host.send(one);
    }
    host.block(64);
    assert_eq!(host.sent_notes(), played);
}

#[test]
fn a_controller_played_on_any_channel_still_moves_the_setting_that_learned_it() {
    let spec = kit::Spec::of::<Gain>();
    let mut host = Host::load::<Gain>(48_000.0, 64);
    let learnt: Vec<Option<u8>> = spec
        .params
        .iter()
        .map(|p| (p.id == 10).then_some(74))
        .collect();
    let saved = kit::state::encode_learnt(&spec, &spec.defaults(), &learnt);
    assert!(host.restore(&saved));
    assert!(host.play(Event {
        offset: 0,
        data: [0xB5, 74, 127],
    }));
    host.block(64);
    assert!(
        host.reported().contains(&(10, 1.0)),
        "{:?}",
        host.reported()
    );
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

#[test]
fn a_plugin_says_what_kind_it_is_in_steinbergs_own_words() {
    use kit::{Category, Role};
    let cases = [
        (Category::Distortion, Role::Effect, "Fx|Distortion"),
        (Category::Eq, Role::Effect, "Fx|EQ"),
        (Category::PitchShift, Role::Effect, "Fx|Pitch Shift"),
        (Category::Synth, Role::Instrument, "Instrument|Synth"),
        (Category::Drum, Role::Instrument, "Instrument|Drum"),
        // Unsaid, it is only an effect or an instrument: "Other".
        (Category::Other, Role::Effect, "Fx"),
        (Category::Other, Role::Instrument, "Instrument"),
    ];
    for (kind, role, want) in cases {
        assert_eq!(kind.vst3(role), want);
    }
    assert!(Category::Synth.plays() && !Category::Delay.plays());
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

    assert!(host.name_track("Drum Bus"), "the plugin listens");
    assert_eq!(first().as_deref(), Some("Drum Bus"));
    // And when the track is renamed.
    assert!(host.name_track("Kit"));
    assert_eq!(renamed().as_deref(), Some("Kit"));
}

#[test]
fn the_colour_a_host_has_the_track_in_is_what_other_instances_hear() {
    let host = Host::load::<Gain>(48_000.0, 64);
    // A name no other test here gives a track: each hears them all.
    let heard = heard_peer("Painted");
    assert!(host.colour_track("Painted", 0xFF_E0_40_7F));
    assert_eq!(heard().and_then(|p| p.colour), Some(0xE0_40_7F));
}

#[test]
fn where_the_host_puts_a_track_is_what_other_instances_hear() {
    let host = Host::load::<Gain>(48_000.0, 64);
    let spec = kit::Spec::of::<Gain>();
    let shared = std::sync::Arc::new(kit::Shared::new(&spec));
    let running = kit::link::start(&shared, spec);
    assert!(running.is_some(), "a port to link on");
    let order = || {
        let peers = shared.scope().links.peers();
        peers.into_iter().find(|p| p.track == "Third bus")?.order
    };
    // The format counts channels from one.
    assert!(host.place_track("Third bus", Some(3)));
    let from = std::time::Instant::now();
    while order() != Some(2) {
        assert!(from.elapsed().as_secs() < 5, "it was never told");
        std::thread::sleep(std::time::Duration::from_millis(5));
    }
}

#[test]
fn meters_are_told_to_the_host_at_an_editors_pace_whatever_the_buffer() {
    // A level that never stops moving, at the smallest buffers a
    // person runs: told every block it would be thousands a second.
    for block in [16, 32, 64, 1024] {
        let mut host = Host::load::<Gain>(48_000.0, block);
        let mut told = 0;
        let mut last = None;
        for i in 0..48_000 / block {
            let level = 0.1 + 0.8 * (i * block) as f32 / 48_000.0;
            (0..2).for_each(|ch| host.input(ch).fill(level));
            host.block(block);
            let now = host.reported();
            told += now.len();
            last = now.last().copied().or(last);
        }
        assert!(
            // A large buffer rounds the pace down to whole blocks.
            (20..=31).contains(&told),
            "{told} tellings in a second at a buffer of {block}"
        );
        // And what was last told is near where the meter ended.
        let (_, value) = last.expect("told");
        assert!((value - level::to_fraction(0.9)).abs() < 0.02, "{value}");
    }
}

#[test]
fn a_host_is_told_a_level_from_0_to_1_and_the_editor_how_far_over_it_was() {
    let mut host = Host::load::<Gain>(48_000.0, 1600);
    let scope = host.scope();
    let mut play = |db: f32| {
        (0..2).for_each(|ch| host.input(ch).fill(level::db_to_gain(db)));
        host.block(1600);
        (host.reported(), scope.loudest(0).expect("a block"))
    };

    assert_eq!(play(3.2).0, [(12, 1.0)], "full, and no more");
    let over = play(3.2).1;
    assert!((level::fraction_to_db(over) - 3.2).abs() < 0.001, "{over}");
    // Further over is as full to the host, which hears nothing new.
    let (said, over) = play(12.0);
    assert_eq!(said, []);
    assert!((level::fraction_to_db(over) - 12.0).abs() < 0.001, "{over}");
    // Under full scale again, and both say so.
    let (said, over) = play(-30.0);
    assert!((said[0].1 - 0.5).abs() < 1e-6, "{said:?}");
    assert!((level::fraction_to_db(over) + 30.0).abs() < 0.001, "{over}");
    // A hair under full scale and then just over it is too small a move
    // to be told of for itself, but the host must hear that it is full.
    assert!(play(-0.01).0[0].1 < 1.0);
    assert_eq!(play(0.01).0, [(12, 1.0)]);
}

#[test]
fn a_clip_a_block_long_is_told_to_the_host_and_the_editor_whatever_the_buffer() {
    for block in [16, 64, 256, 1024] {
        let mut host = Host::load::<Gain>(48_000.0, block);
        let scope = host.scope();
        // A level that keeps moving, with one block over full scale
        // twenty times, each at another place in the telling.
        let every = 4800 / block + 1;
        let (mut told, mut seen, mut last) = (0, 0, 0.0);
        for i in 0..20 * every {
            let over = i % every == 7 % every;
            let level = if over {
                1.4
            } else {
                0.1 + 0.001 * (i % 97) as f32
            };
            (0..2).for_each(|ch| host.input(ch).fill(level));
            host.block(block);
            for (_, value) in host.reported() {
                told += usize::from(value >= 1.0 && last < 1.0);
                last = value;
            }
            // An editor that looks thirty times a second.
            if i % (1600 / block).max(1) == 0 {
                seen += usize::from(scope.loudest(0).is_some_and(|most| most > 1.0));
            }
        }
        assert_eq!((told, seen), (20, 20), "at a buffer of {block}");
    }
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
    assert_eq!(host.restarts_asked(), 0);

    // The setting is automated to 30. Until the host has started the
    // plugin again it is no later than it said it was.
    host.set(20, 0.3);
    let out = host.render(&ramp, 256, 64);
    assert_eq!(out[0], ramp[0]);
    assert_eq!(
        host.restarts_asked(),
        0,
        "nobody has told the controller yet"
    );

    // The host tells the controller of the value, on its own thread:
    // that is when it is asked, once, to start the plugin again.
    host.tell_controller(20, 0.3);
    host.tell_controller(20, 0.3);
    assert_eq!(host.restarts_asked(), 1);

    // It does, and is told the new latency, which is the true one.
    assert_eq!(host.restart(), 30);
    let out = host.render(&ramp, 256, 64);
    assert_eq!(out[0][30..], ramp[0][..226]);
    host.tell_controller(20, 0.3);
    assert_eq!(host.restarts_asked(), 1, "it has what it asked for");
}

#[test]
fn a_sidechain_that_is_waited_for_has_the_host_told_how_long() {
    let (sent, wait) = (kit::send::SEND_IDS + 0x80, kit::send::SEND_IDS + 0x90);
    let ramp: Vec<f32> = (1..=256).map(|i| i as f32).collect();
    let sound = [ramp.clone(), ramp.clone()];
    let mut host = Host::load::<Gain>(48_000.0, 64);
    for (id, norm) in [(sent, 1.0), (wait, 1.0)] {
        host.set(id, norm);
        host.block(64);
        host.tell_controller(id, norm);
    }
    assert_eq!(host.restarts_asked(), 1);
    assert_eq!(host.restart(), 64, "a block");
    let out = host.render(&sound, 256, 64);
    assert_eq!(out[0][64..], ramp[..192]);

    // Set to wait in a render alone, only a render is later.
    host.set(wait, 0.5);
    host.block(64);
    host.tell_controller(wait, 0.5);
    assert_eq!(host.restarts_asked(), 2);
    assert_eq!(host.restart(), 0);
    host.offline(true);
    assert_eq!(host.latency(), 8192 + 5);
}

#[test]
fn a_saved_latency_is_there_from_the_start_and_asked_for_when_restored() {
    let mut host = Host::load::<Follows>(48_000.0, 64);
    host.set(20, 0.4);
    host.block(64);
    let saved = host.save();

    // Restored into a running plugin, the host is asked to start it
    // again, and then it is as late as it was saved.
    let mut other = Host::load::<Follows>(48_000.0, 64);
    assert!(other.restore(&saved));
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

// Plays the scale the song is in: the root out of the left, the notes
// above it out of the right, and silence while it knows of none.
struct Tells;

impl Plugin for Tells {
    const INFO: &'static Info = &Info {
        name: "Tells",
        clap_id: "dev.kit.tells",
        vst3_processor: [0x1111_0021, 0x2222_0022, 0x3333_0023, 0x4444_0024],
        vst3_controller: [0x5555_0025, 0x6666_0026, 0x7777_0027, 0x8888_0028],
        ..*Gain::INFO
    };
    const PARAMS: &'static [Param] = Gain::PARAMS;

    fn new() -> Self {
        Self
    }

    fn prepare(&mut self, _rate: f32, _max_block: usize) {}

    fn process(&mut self, block: &mut Block) {
        let told = block.transport.scale;
        let said = told.map_or([0.0; 2], |s| [f32::from(s.root), f32::from(s.steps)]);
        for (ch, said) in said.into_iter().enumerate() {
            block.io(ch).1.fill(said);
        }
    }
}

#[test]
fn a_scale_the_host_sends_is_told_until_another_is() {
    let mut host = Host::load::<Tells>(48_000.0, 64);
    let still = vec![vec![0.0; 64]; 2];
    let heard = |host: &mut Host| {
        let out = host.render(&still, 64, 64);
        [out[0][0], out[1][0]]
    };
    assert_eq!(heard(&mut host), [0.0, 0.0], "none sent");
    // D minor pentatonic, its root sent as a note.
    host.send_scale(62, 0x4A9);
    assert_eq!(heard(&mut host), [2.0, f32::from(0x4A9u16)]);
    assert_eq!(heard(&mut host), [2.0, f32::from(0x4A9u16)], "it holds");
    // One with no notes is no scale.
    host.send_scale(5, 0);
    assert_eq!(heard(&mut host), [2.0, f32::from(0x4A9u16)], "let by");
    host.send_scale(0, 0xAB5);
    assert_eq!(heard(&mut host), [0.0, f32::from(0xAB5u16)], "another");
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

// And those whose plugin has asked for the host's thread.
static ASKED: std::sync::Mutex<Vec<std::thread::ThreadId>> = std::sync::Mutex::new(Vec::new());

// Lets it begin, and waits until it has asked, however long a busy
// machine takes to come to that.
fn grow() {
    let me = std::thread::current().id();
    GROWING.lock().unwrap().push(me);
    for _ in 0..1000 {
        if ASKED.lock().unwrap().contains(&me) {
            return;
        }
        std::thread::sleep(std::time::Duration::from_millis(10));
    }
    panic!("it never asked for the host's thread");
}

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
        ASKED.lock().unwrap().push(host);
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

// Off Windows a VST3 has no way to the host's thread but the host's
// own calls: see below.
#[cfg(windows)]
#[test]
fn what_a_side_makes_on_the_hosts_thread_can_make_the_plugin_later() {
    let ramp = vec![(1..=256).map(|i| i as f32).collect::<Vec<f32>>()];
    let mut host = Host::load::<Grown>(48_000.0, 64);
    grow();
    assert_eq!(host.restarts_asked(), 0, "the host is not yet free");
    // As long as a busy machine takes to come to it.
    for _ in 0..40 {
        kit_webui::testing::pump(50);
        if host.restarts_asked() > 0 {
            break;
        }
    }
    // With nothing playing the host is asked all the same, once.
    assert_eq!(host.restarts_asked(), 1);
    assert_eq!(host.render(&ramp, 256, 64)[0], ramp[0]);

    assert_eq!(host.restart(), 30);
    let out = host.render(&ramp, 256, 64);
    assert_eq!(out[0][30..], ramp[0][..226]);
    kit_webui::testing::pump(20);
    assert_eq!(host.restarts_asked(), 1, "it has what it asked for");
}

// Setting up comes to what waits first.
#[test]
fn one_already_later_when_it_is_set_up_is_as_late_from_the_start() {
    let mut host = Host::load::<Grown>(48_000.0, 64);
    assert_eq!(host.latency(), 0);
    grow();
    host.set_up_again();
    assert_eq!(host.restarts_asked(), 0);
    assert_eq!(host.latency(), 30);
}

#[test]
fn what_waits_for_the_hosts_thread_is_done_when_the_host_saves() {
    let mut host = Host::load::<Grown>(48_000.0, 64);
    grow();
    host.save();
    assert_eq!(host.restart(), 30);
}

// Holds something there is one of, from being made to being let go of,
// as one that holds other plugins does.
struct Holds {
    has: bool,
}

static TAKEN: AtomicBool = AtomicBool::new(false);

impl Plugin for Holds {
    const INFO: &'static Info = &Info {
        name: "Holds",
        clap_id: "dev.kit.holds",
        ..*Gain::INFO
    };
    const PARAMS: &'static [Param] = &[];

    fn new() -> Self {
        Self { has: false }
    }

    fn prepare(&mut self, _rate: f32, _max_block: usize) {
        self.has |= !TAKEN.swap(true, Ordering::AcqRel);
    }

    fn process(&mut self, block: &mut Block) {
        for ch in 0..block.outputs() {
            block.output(ch).fill(f32::from(u8::from(self.has)));
        }
    }
}

impl Drop for Holds {
    fn drop(&mut self) {
        if self.has {
            TAKEN.store(false, Ordering::Release);
        }
    }
}

#[test]
fn set_up_again_the_one_before_has_let_go_of_what_it_held() {
    let mut host = Host::load::<Holds>(48_000.0, 64);
    let mut has = |now: &str, set: &dyn Fn(&mut Host)| {
        set(&mut host);
        host.block(64);
        assert_eq!(host.output(0)[0], 1.0, "{now}");
    };
    has("loaded", &|_| ());
    has("rendering", &|host| host.offline(true));
    has("playing again", &|host| host.offline(false));
    has("set up again", &Host::set_up_again);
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

#[test]
fn what_was_changed_with_no_sound_running_is_saved_and_heard() {
    // (how it was changed, by whom)
    type Change = fn(&Host);
    let cases: [(&str, Change); 2] = [
        ("in the editor", |host| host.edit(10, 0.25)),
        ("by the host", |host| host.tell_controller(10, 0.25)),
    ];
    for (whose, change) in cases {
        let mut host = Host::load::<Gain>(48_000.0, 64);
        change(&host);
        let saved = host.save();

        let mut again = Host::load::<Gain>(48_000.0, 64);
        assert!(again.restore(&saved));
        assert_eq!(again.value(10), 0.25, "{whose}, opened again");
        let tone = vec![0.5; 64];
        let out = again.render(std::slice::from_ref(&tone), 64, 64);
        assert_eq!(out[0][63], 0.25, "{whose}, heard once opened again");

        host.restart();
        let out = host.render(std::slice::from_ref(&tone), 64, 64);
        assert_eq!(out[0][63], 0.25, "{whose}, heard once started");
    }
}

#[test]
fn an_edit_the_host_never_passes_on_is_heard_all_the_same() {
    let mut host = Host::load::<Gain>(48_000.0, 64);
    host.edit(10, 0.25);
    let tone = vec![0.5; 48_000];
    let out = host.render(std::slice::from_ref(&tone), 48_000, 64);
    assert_eq!(out[0][63], 0.5, "the host has its chance first");
    assert_eq!(out[0][47_999], 0.25, "as the editor shows it");
}

// What the host asked, a line to each, with the first number of it.
fn asked(host: &Host) -> Vec<String> {
    let line = |called: &kit::Called| {
        let whose = if called.shown { "shown " } else { "" };
        format!("{whose}{} {}", called.call.word(), called.numbers[0])
    };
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
    let play = ["active 1", "processing 1", "blocks 4"];
    let stop = ["processing 0", "active 0"];
    let want = [
        &["begin 0", "shown begin 0", "connect 0", "shown connect 0"][..],
        &["setup 48000"],
        &play,
        &["save 596"],
        &stop,
        &["setup 48000"],
        &play,
        &stop,
        &["setup 48000", "active 1", "processing 1"],
        &["load 596", "shown load-shown 596", "blocks 4"],
        // This test's own way of reading it.
        &["connect 0"],
    ];
    assert_eq!(asked(&host), want.concat());
}
