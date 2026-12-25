//! What Kit Send promises: that the track it is on is left alone, and
//! that what it sends is what was asked for. Written before the code
//! that keeps each promise.

use kit::{Asset, Block, Board, Info, Param, Plugin, Role, Runner, Shared, Spec, Transport, key};
use kit_send::KitSend;
use kit_test::signals;
use std::sync::Arc;

const RATE: f32 = 48_000.0;
const BLOCK: usize = 256;

// Puts out what it takes as its sidechain, so it can be looked at.
struct Taker;

impl Plugin for Taker {
    const INFO: &'static Info = &Info {
        name: "Taker",
        vendor: kit::VENDOR,
        url: "",
        description: "",
        version: "0.0.0",
        clap_id: "dev.doesdev.kit-send-taker",
        vst3_processor: [1, 2, 3, 4],
        vst3_controller: [5, 6, 7, 8],
        role: Role::Effect,
        audio_in: 2,
        audio_out: 2,
        midi_in: false,
        midi_out: false,
        size: (400, 300),
        min_size: (200, 150),
    };
    const PARAMS: &'static [Param] = &[key(0)];
    const ASSETS: &'static [Asset] = &[];
    const KEY_IN: u32 = 2;
    fn new() -> Self {
        Self
    }
    fn prepare(&mut self, _: f32, _: usize) {}
    fn process(&mut self, block: &mut Block) {
        for ch in 0..block.outputs() {
            let (_, key, to) = block.keyed_io(ch);
            to.copy_from_slice(key);
        }
    }
}

// A plugin as a host runs it, on a board nothing else can reach.
struct Open<P: Plugin> {
    shared: Arc<Shared>,
    runner: Runner<P>,
}

impl<P: Plugin> Open<P> {
    fn on(board: &Arc<Board>, settings: &[(&str, f64)]) -> Self {
        let spec = Spec::of::<P>();
        let shared = Arc::new(Shared::new(&spec));
        shared.scope().sends.open_on(board.clone());
        for (key, plain) in settings {
            let at = spec.params.iter().position(|p| p.key == *key);
            let at = at.unwrap_or_else(|| panic!("no {key}"));
            shared.set(at, spec.params[at].normalized(*plain));
        }
        let mut runner = Runner::new(RATE, BLOCK);
        shared.snapshot(&mut runner.params);
        runner.settle();
        runner.watch(shared.scope());
        shared.scope().sends.tend(&shared);
        Self { shared, runner }
    }

    fn block(&mut self, at: usize, sound: &[f32]) -> Vec<f32> {
        let mut out = vec![0.0; BLOCK];
        self.runner.run(
            BLOCK,
            Transport {
                playing: true,
                sample: Some(at as i64),
                ..Transport::default()
            },
            |ch, s, into| {
                for (i, x) in into.iter_mut().enumerate() {
                    *x = if ch < 2 { sound[at + s + i] } else { 0.0 };
                }
            },
            |ch, s, from| {
                if ch == 0 {
                    out[s..s + from.len()].copy_from_slice(from);
                }
            },
            |_| {},
        );
        out
    }
}

// What goes out of Kit Send, and what a plugin set to take from it
// hears, for `sound` with these settings.
fn sent(settings: &[(&str, f64)], sound: &[f32]) -> (Vec<f32>, Vec<f32>) {
    let board = Arc::new(Board::own(4));
    let mut from = Open::<KitSend>::on(&board, settings);
    let mut to = Open::<Taker>::on(&board, &[("key", 1.0), ("key_sent", 1.0)]);
    let sends = &to.shared.scope().sends;
    let me = from.shared.scope().links.uid();
    sends.choose(0, me, &to.shared.scope().links);
    sends.tend(&to.shared);
    let (mut out, mut took) = (Vec::new(), Vec::new());
    for at in (0..sound.len() / BLOCK).map(|k| k * BLOCK) {
        out.extend(from.block(at, sound));
        took.extend(to.block(at, sound));
    }
    (out, took)
}

// How loud the second half of `x` is, once everything has settled.
fn settled(x: &[f32]) -> f32 {
    let late = &x[x.len() / 2..];
    (late.iter().map(|s| s * s).sum::<f32>() / late.len() as f32).sqrt()
}

// A second of it, in whole blocks.
fn tone(hz: f32) -> Vec<f32> {
    let mut tone = signals::sine(RATE, 1.0, hz, 0.5);
    tone.truncate(tone.len() / BLOCK * BLOCK);
    tone
}

#[test]
fn the_track_goes_on_as_it_came_whatever_is_sent() {
    let sound = signals::sung(RATE);
    let cases: [&[(&str, f64)]; 3] = [
        &[],
        &[("send_level", -24.0), ("send_mix", 0.0)],
        &[
            ("send_bands", 2.0),
            ("send_border_1", 150.0),
            ("send_mix_2", 0.0),
        ],
    ];
    for settings in cases {
        let (out, _) = sent(settings, &sound);
        assert!(
            out.iter()
                .zip(&sound)
                .all(|(a, b)| a.to_bits() == b.to_bits()),
            "{settings:?}"
        );
    }
    assert_eq!(Runner::<KitSend>::new(RATE, BLOCK).latency(), 0);
}

#[test]
fn put_on_a_track_it_sends_the_track_at_once_and_on_time() {
    let sound = tone(200.0);
    let (_, took) = sent(&[], &sound);
    let worst = took[4800..]
        .iter()
        .zip(&sound[4800..])
        .map(|(a, b)| (a - b).abs())
        .fold(0.0f32, f32::max);
    assert!(worst < 1e-5, "off what was sent by up to {worst}");
}

#[test]
fn only_the_bands_that_are_up_are_sent() {
    let lows = [
        ("send_bands", 2.0),
        ("send_border_1", 200.0),
        ("send_mix_2", 0.0),
    ];
    let share = |hz: f32| settled(&sent(&lows, &tone(hz)).1) / settled(&tone(hz));
    let (kick, hat) = (share(60.0), share(6000.0));
    // Within half a decibel: the crossing at 200 Hz is wide down there.
    let off = 20.0 * kick.log10();
    assert!(off.abs() < 0.5, "60 Hz came through at {off} dB");
    assert!(hat < 0.001, "6 kHz came through at {hat}");
}

#[test]
fn the_send_level_is_what_a_taker_hears_and_not_what_goes_on() {
    let sound = tone(500.0);
    let (out, took) = sent(&[("send_level", 6.0)], &sound);
    let up = 20.0 * (settled(&took) / settled(&sound)).log10();
    assert!((up - 6.0).abs() < 0.05, "sent {up} dB up");
    assert_eq!(settled(&out), settled(&sound));
}

#[test]
fn off_or_bypassed_it_sends_nothing() {
    for settings in [[("send", 0.0)], [("bypass", 1.0)]] {
        let (_, took) = sent(&settings, &tone(500.0));
        assert_eq!(settled(&took), 0.0, "{settings:?}");
    }
}
