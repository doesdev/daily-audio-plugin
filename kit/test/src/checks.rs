//! What every plugin is held to, whatever it does. `suite!` turns each
//! of these into a test; each panics with what is wrong.

use crate::budget::{self, allocations, cost};
use crate::signals;
use kit::{
    Block, Board, Event, Info, Keep, Named, Param, Plugin, Role, Runner, Shared, Spec, Transport,
};
use std::sync::Arc;

const RATE: f32 = 48_000.0;

// How far over what it settles at a note may go while the levels move,
// in dB. Eased as they should be, all but a few plugins measure nought;
// one that hisses of itself or that answers a change in what it hears
// is up to 0.45 over. Eased wrong, the least was 4.
const SWELL_DB: f32 = 0.5;
// How many settings between are looked at, 3 dB apart for most.
const STEPS_THERE: usize = 8;

// How a plugin is driven: an effect hears the signal, an instrument is
// played the phrase (and hears the signal too, if it has an input).
pub(crate) fn notes<P: Plugin>(rate: f32) -> Vec<Event> {
    match P::INFO.midi_in {
        true => signals::played(rate),
        false => Vec::new(),
    }
}

// Runs `audio` through `runner` in blocks of `block` with `notes`
// landing where they fall; the first output channel comes back.
fn play<P: Plugin>(
    runner: &mut Runner<P>,
    audio: &[f32],
    notes: &[Event],
    block: usize,
) -> Vec<f32> {
    let mut out = vec![0.0; audio.len()];
    let mut start = 0;
    while start < audio.len() {
        let n = (audio.len() - start).min(block);
        let here = start as u32..(start + n) as u32;
        for e in notes.iter().filter(|e| here.contains(&e.offset)) {
            runner.push(Event {
                offset: e.offset - start as u32,
                ..*e
            });
        }
        runner.run(
            n,
            Transport::default(),
            |_, s, into| into.copy_from_slice(&audio[start + s..start + s + into.len()]),
            |ch, s, from| {
                if ch == 0 {
                    out[start + s..start + s + from.len()].copy_from_slice(from);
                }
            },
            |_| {},
        );
        start += n;
    }
    out
}

// Every setting at `at` of its travel, snapped to a value it can hold.
fn all_at<P: Plugin>(mut at: impl FnMut(usize) -> f64) -> Vec<f64> {
    Spec::of::<P>()
        .params
        .iter()
        .enumerate()
        .map(|(i, p)| p.normalized(p.plain(at(i))))
        .collect()
}

/// The spec is one a host can load and a later build can keep.
pub fn spec_is_sound<P: Plugin>() {
    // A host files a plugin by its kind: unsaid, Cubase has it under
    // "Other" with everything else that did not say.
    let kind = P::CATEGORY;
    assert!(
        kind != kit::Category::Other,
        "say what kind of plugin this is: `const CATEGORY` in its `impl Plugin`"
    );
    assert_eq!(
        kind.plays(),
        P::INFO.role == kit::Role::Instrument,
        "{kind:?} is not a kind of {:?}",
        P::INFO.role
    );
    let problems = Spec::of::<P>().problems();
    assert!(problems.is_empty(), "{}", problems.join("\n"));
    for p in Spec::of::<P>().params.iter().filter(|p| !p.read_only()) {
        for norm in [0.0, 0.25, 0.5, 1.0] {
            let text = p.display(norm);
            let back = p.parse(&text).map(|n| p.plain(n));
            let want = p.plain(norm);
            let close = back.is_some_and(|v| (v - want).abs() <= (want.abs() * 0.01).max(0.01));
            assert!(
                close,
                "{}: shows {text:?}, reads it back as {back:?}",
                p.key
            );
        }
    }
}

/// The gain the kit's Input and Output ask for at `values`, where a
/// plugin has them (`kit::input_level`, `kit::output_level`), and
/// never under one: turning either down earns no room. No other
/// setting counts, so a setting of a plugin's own that makes the
/// sound louder is held to the bound as it stands.
pub fn asked_gain<P: Plugin>(values: &[f64]) -> f32 {
    Spec::of::<P>()
        .params
        .iter()
        .zip(values)
        .filter(|(p, norm)| {
            matches!(p.key, "gain_in" | "output") && p.display(**norm).ends_with("dB")
        })
        .map(|(p, &norm)| kit::level::db_to_gain(p.plain(norm) as f32).max(1.0))
        .product()
}

/// Whatever the settings and whatever it hears, the output is a
/// number, and not one that would blow a speaker: a peak under 16,
/// which is 24 dB over full scale, times whatever gain its Input and
/// Output were asked for (`asked_gain`). Both at +24 dB make a
/// full-scale sound 250 times over by right; a plugin is not asked to
/// refuse what its user set (`docs/decisions/0009`).
pub fn output_is_finite<P: Plugin>() {
    let mut wild = signals::noise(7);
    let settings: Vec<(&str, Vec<f64>)> = vec![
        ("the defaults", Spec::of::<P>().defaults()),
        ("everything down", all_at::<P>(|_| 0.0)),
        ("everything up", all_at::<P>(|_| 1.0)),
        ("a mix", all_at::<P>(|i| (i as f64 * 0.37).fract())),
        ("another", all_at::<P>(|_| (wild() + 0.5) as f64)),
    ];
    let signals: [(&str, Vec<f32>); 4] = [
        ("silence", vec![0.0; RATE as usize / 2]),
        ("a voice", signals::sung(RATE)),
        ("full-scale noise", signals::white(RATE, 0.5)),
        ("an impulse", signals::impulse(RATE, 0.5)),
    ];

    for (which, values) in &settings {
        for (name, audio) in &signals {
            for block in [1, 64, 480] {
                let mut runner = Runner::<P>::new(RATE, block);
                runner.params.copy_from_slice(values);
                let out = play(&mut runner, audio, &notes::<P>(RATE), block);
                let worst = out.iter().fold(0.0f32, |m, s| m.max(s.abs()));
                let finite = out.iter().all(|s| s.is_finite());
                let asked = asked_gain::<P>(values);
                assert!(
                    finite && worst < 16.0 * asked,
                    "{which}, {name}, blocks of {block}: peak {worst}, over the 16 its levels allow times the {asked} they ask for"
                );
            }
        }
    }
}

/// At any rate a host may ask for, from 1 kHz to 768 kHz and rates
/// with fractions, it starts, plays and stays a number, over the same
/// 8,192 samples at each. It is what
/// clap-validator's `process-varying-sample-rates` does on Windows,
/// here where the daily run is: Brimful 0.1.0 passed every check here
/// and was stopped by that test in CI, a border kept between 1 kHz
/// and less than half of a 1 kHz rate.
pub fn plays_at_any_rate_a_host_may_ask_for<P: Plugin>() {
    let rates = [
        1000.0f32, 1234.5678, 10_000.0, 22_050.0, 32_000.0, 44_100.0, 48_000.0, 88_200.0, 96_000.0,
        192_000.0, 384_000.0, 768_000.0,
    ];
    let settings: Vec<(&str, Vec<f64>)> = vec![
        ("the defaults", Spec::of::<P>().defaults()),
        ("everything up", all_at::<P>(|_| 1.0)),
    ];
    for rate in rates {
        // The same stretch at every rate, as many samples as a fifth of
        // a second at 44.1 kHz: a plugin that stops, or whose sums go
        // wrong at a rate, does within it. A quarter of a second at
        // each rate was 3 to 6 seconds of work, most of it at 384 and
        // 768 kHz, beside the first rates the budget times: on CI's
        // Windows machine Hindsight read 10.5% at 44.1 kHz in runs
        // where it read 6% at 48.
        let audio = signals::white(rate, (8192.0 / rate).min(0.25));
        for (which, values) in &settings {
            for block in [1, 512] {
                let mut runner = Runner::<P>::new(rate, block);
                runner.params.copy_from_slice(values);
                let out = play(&mut runner, &audio, &notes::<P>(rate), block);
                assert!(
                    out.iter().all(|s| s.is_finite()),
                    "{rate} Hz, {which}, blocks of {block}"
                );
            }
        }
    }
}

/// With every setting at one end of its range or the other, and the
/// ends changed every block, every sample out is a number. How loud
/// is left to `output_is_finite`: ends such as Input and Output both
/// at +24 dB, unlinked, are loud by right. It is what clap-validator's parameter fuzzing does
/// (`param-fuzz-bounds`), and a mix of ends that no one setting
/// alone reaches is where a plugin's sums meet what they cannot do:
/// Stillroom's room went NaN from its first sample with its Size at
/// the top, its Dark at the top and its Moving at the bottom, which
/// "everything up" and "everything down" above never put together.
pub fn settings_at_their_ends_stay_finite<P: Plugin>() {
    let channels = (P::INFO.audio_in + P::KEY_IN * Spec::of::<P>().keys) as usize;
    let mut wild = signals::noise(23);
    // A xorshift for which end each setting is at, seeded, so a
    // failure is found again on the next run.
    let mut seed = 0x2545_F491_4F6C_DD1Du64;
    let mut coin = move || {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        seed & 1 == 1
    };
    let block = 512;
    for round in 0..12 {
        let mut runner = Runner::<P>::new(RATE, block);
        for turn in 0..40 {
            let ends: Vec<f64> = Spec::of::<P>()
                .params
                .iter()
                .map(|_| if coin() { 1.0 } else { 0.0 })
                .collect();
            runner.params.copy_from_slice(&ends);
            let input: Vec<Vec<f32>> = (0..channels)
                .map(|_| (0..block).map(|_| wild()).collect())
                .collect();
            let out = runner.render(&input, block, block);
            let bad = out.iter().flatten().find(|s| !s.is_finite());
            let at: Vec<String> = Spec::of::<P>()
                .params
                .iter()
                .zip(&ends)
                .map(|(p, end)| format!("{} {}", p.key, if *end > 0.5 { "top" } else { "bottom" }))
                .collect();
            assert!(
                bad.is_none(),
                "round {round}, turn {turn}: {bad:?} out with {}",
                at.join(", ")
            );
        }
    }
}

/// At its defaults it does something: an effect given a voice, or an
/// instrument played a phrase, is heard.
pub fn sounds_at_its_defaults<P: Plugin>() {
    let mut runner = Runner::<P>::new(RATE, 256);
    let out = play(&mut runner, &signals::sung(RATE), &notes::<P>(RATE), 256);
    let peak = out.iter().fold(0.0f32, |m, s| m.max(s.abs()));
    let what = match P::INFO.role {
        Role::Effect => "a voice through it",
        Role::Instrument => "a phrase played on it",
    };
    assert!(peak > 0.001, "{what} came out at a peak of {peak}");
}

/// The stack a plugin is made and run on in this check: half a
/// megabyte, where a thread on Windows has one and a host may have
/// used a good deal of it before the plugin is asked for anything.
pub const SMALL_STACK: usize = 512 * 1024;

/// A plugin can be made and run on a small stack. One with two of
/// the kit's equalisers was a quarter of a megabyte, built on the
/// stack and moved about in it, and crashed both validators on
/// Windows while every test here passed on a thread with two
/// megabytes: what is large lives on the heap, put there as it is
/// made.
pub fn runs_on_a_small_stack<P: Plugin>() {
    let ran = std::thread::Builder::new()
        .stack_size(SMALL_STACK)
        .spawn(|| {
            let mut runner = Runner::<P>::new(RATE, 256);
            let audio = signals::sung(RATE);
            play(&mut runner, &audio[..4096], &notes::<P>(RATE), 256).len()
        })
        .expect("a thread to run it on")
        .join();
    assert!(ran.is_ok_and(|frames| frames > 0), "it did not run");
}

/// The stack a plugin's whole life is lived on in the check below. The
/// thread a host makes plugins on has a megabyte on Windows, for the
/// host itself, for whatever holds the plugin and for the plugin.
pub const LIFE_STACK: usize = 256 * 1024;

/// All that a host asks of a plugin on its own thread fits in a quarter
/// of the stack that thread has, from the file that ships and in each
/// format: it is made, opened with what was saved, started, played,
/// reset, started again at another rate, saved and let go of. One that
/// took more brought down a host that had it inside another plugin.
pub fn lives_on_a_small_stack<P: Plugin>(package: &str) {
    let file = library_of(package);
    let [a, b, c, d] = P::INFO.vst3_processor;
    let vst3 = format!("{a:08X}{b:08X}{c:08X}{d:08X}");
    for (format, id) in [
        (kit_hold::Format::Clap, P::INFO.clap_id.to_string()),
        (kit_hold::Format::Vst3, vst3),
    ] {
        let file = file.clone();
        let lived = std::thread::Builder::new()
            .stack_size(LIFE_STACK)
            .spawn(move || live(&file, format, &id))
            .expect("a thread to live on")
            .join();
        assert!(lived.is_ok(), "{}: it did not", format.name());
    }
}

fn live(file: &std::path::Path, format: kit_hold::Format, id: &str) {
    const BLOCK: usize = 256;
    let library = kit_hold::Library::open_as(file, format).expect("a plugin");
    assert!(library.alone(), "it can be told to keep to itself");
    let mut held = library.make(id).expect("it is made");
    let saved = held.save().expect("it saves");
    held.open(&saved).expect("it opens with what was saved");
    for rate in [RATE as f64, 2.0 * RATE as f64] {
        let mut runs = held.start(rate, BLOCK).expect("it starts");
        assert!(runs.block(BLOCK, None), "it plays");
        runs.reset();
        assert!(runs.block(BLOCK, None), "and goes on");
    }
    held.rendering(true);
    drop(held.start(RATE as f64, BLOCK).expect("it starts to render"));
    held.save().expect("it saves again");
}

/// The same input gives the same output, sample for sample: anything
/// random in it starts from the same seed every time.
pub fn is_deterministic<P: Plugin>() {
    let audio = signals::sung(RATE);
    let once = play(
        &mut Runner::<P>::new(RATE, 128),
        &audio,
        &notes::<P>(RATE),
        128,
    );
    let twice = play(
        &mut Runner::<P>::new(RATE, 128),
        &audio,
        &notes::<P>(RATE),
        128,
    );
    let differs = once
        .iter()
        .zip(&twice)
        .position(|(a, b)| a.to_bits() != b.to_bits());
    assert_eq!(differs, None, "two runs part at this sample");
}

// The kit's When playing setting and the plugin's When rendering, for
// a plugin that has both.
fn played_and_render<P: Plugin>() -> Option<(usize, usize)> {
    let render = setting::<P>("render").or_else(|| setting::<P>("eq_render"));
    setting::<P>("played").zip(render)
}

// The plugin as a host starts it: rendering or not, and its When
// playing and When rendering at these.
fn started<P: Plugin>(
    rate: f32,
    block: usize,
    rendering: bool,
    (played, render): ((usize, f64), (usize, f64)),
) -> Runner<P> {
    let mut runner = Runner::<P>::new(rate, block);
    for (index, value) in [played, render] {
        runner.params[index] = Spec::of::<P>().params[index].normalized(value);
    }
    runner.set_rendering(rendering);
    runner.settle();
    runner
}

/// A plugin with the kit's When playing setting (`kit::play_best`)
/// starts at Light. At As rendered it plays what a render at Best
/// gets, to the last bit and only as much later as it says, and then a
/// render is what was played, whatever When rendering is at. The host
/// is asked to start it again when the setting is moved, or nothing
/// would change until something else did. A plugin that oversamples has
/// it: at any rate it plays by filters a render at Best goes past.
pub fn played_as_rendered_is_what_a_render_gets<P: Plugin>() {
    assert!(
        setting::<P>("oversampling").is_none() || setting::<P>("played").is_some(),
        "it oversamples and has no way to play what a render at Best gets"
    );
    let Some((played, render)) = played_and_render::<P>() else {
        return;
    };
    assert_eq!(
        Spec::of::<P>().params[played].default_norm(),
        0.0,
        "When playing does not start at Light"
    );
    let mut settings: Vec<f64> = Spec::of::<P>()
        .params
        .iter()
        .map(|p| p.default_norm())
        .collect();
    let light = P::latency_key(&settings);
    settings[played] = 1.0;
    assert_ne!(
        P::latency_key(&settings),
        light,
        "the host is not asked to start it again for When playing"
    );

    // 96 kHz as well: what is cheaper while playing is often cheaper
    // only there.
    for rate in [44_100.0, 96_000.0] {
        let audio = signals::sung(rate);
        let through = |rendering, as_played: f64, render_as: f64| {
            let mut runner = started::<P>(
                rate,
                256,
                rendering,
                ((played, as_played), (render, render_as)),
            );
            let late = runner.latency() as usize;
            (late, play(&mut runner, &audio, &notes::<P>(rate), 256))
        };
        let same = |a: &[f32], b: &[f32]| a.iter().zip(b).all(|(a, b)| a.to_bits() == b.to_bits());

        let (late, best) = through(true, 0.0, 0.0);
        let (later, heard) = through(false, 1.0, 0.0);
        let more = later
            .checked_sub(late)
            .expect("played as rendered it says it is sooner than the render");
        assert!(
            same(&best, &heard[more..]),
            "at {rate} Hz, played as rendered is not what a render at Best gets"
        );
        for render_as in [0.0, 1.0] {
            let (told, out) = through(true, 1.0, render_as);
            assert!(
                told == later && same(&out, &heard),
                "at {rate} Hz, When rendering at {render_as}, a render is not what was played"
            );
        }
    }
}

// How alike two sounds are, 0 to 1, with the second taken `by` samples
// later on.
fn alike(one: &[f32], two: &[f32], by: isize) -> f64 {
    let (mut both, mut ones, mut twos) = (0.0, 0.0, 0.0);
    for (i, a) in one.iter().enumerate() {
        let Some(b) = i.checked_add_signed(by).and_then(|i| two.get(i)) else {
            continue;
        };
        let (a, b) = (*a as f64, *b as f64);
        (both, ones, twos) = (both + a * b, ones + a * a, twos + b * b);
    }
    both.abs() / (ones * twos).sqrt().max(f64::MIN_POSITIVE)
}

/// A render lies where playing did: a part exported fast and the same
/// part in real time are at the same moment once each has been moved by
/// what the plugin said, however much cheaper playing is. A host lines
/// the two up by that and by nothing else. At 96 and 192 kHz as well,
/// where what is cheaper runs through filters of its own.
///
/// A sound that feeds on itself is never the same wave twice, and has
/// no moment to be lined up by: under nineteen parts in twenty alike,
/// this says so and leaves it. Its delay is the oversampler's own word,
/// which has a test there.
pub fn a_render_lies_where_playing_did<P: Plugin>() {
    let Some((played, render)) = played_and_render::<P>() else {
        return;
    };
    for rate in [48_000.0, 96_000.0, 192_000.0] {
        let audio = signals::sung(rate);
        let through = |rendering| {
            let mut runner = started::<P>(rate, 256, rendering, ((played, 0.0), (render, 0.0)));
            let late = runner.latency() as usize;
            let out = play(&mut runner, &audio, &notes::<P>(rate), 256);
            out[late.min(out.len())..].to_vec()
        };
        let (rendered, heard) = (through(true), through(false));
        let by = crate::heard::lateness(rate, &rendered, &heard);
        let alike = alike(&rendered, &heard, by);
        if alike < 0.95 {
            println!("not lined up at {rate} Hz: {alike:.2} alike");
            continue;
        }
        let us = by as f32 * 1e6 / rate;
        // A sample at the plainest rate, which nobody hears and which
        // is as near as two rates of working can be lined up.
        assert!(
            us.abs() <= 21.0,
            "at {rate} Hz what is played is {by} samples after what is rendered"
        );
    }
}

/// What playing costs at Light and at As rendered, as lines to print:
/// the share of a core, mean and worst block, for a plugin with the
/// kit's When playing setting.
pub fn cost_of_playing_as_rendered<P: Plugin>(settings: &[(usize, f64)]) -> Vec<String> {
    let Some((played, render)) = played_and_render::<P>() else {
        return Vec::new();
    };
    let mut lines = Vec::new();
    for rate in [44_100.0f32, 48_000.0, 88_200.0, 96_000.0, 192_000.0] {
        for block in [64usize, 512] {
            for (as_played, name) in [(0.0, "Light"), (1.0, "As rendered")] {
                let mut late = 0;
                let cost = cost_of::<P>(rate, block, || {
                    let mut runner =
                        started::<P>(rate, block, false, ((played, as_played), (render, 0.0)));
                    for &(index, value) in settings {
                        runner.params[index] = Spec::of::<P>().params[index].normalized(value);
                    }
                    runner.settle();
                    late = runner.latency();
                    runner
                });
                lines.push(format!(
                    "{rate} Hz, blocks of {block}, {name}: {:.2}% of a core, worst block {:.1}%, {late} samples late",
                    cost.mean * 100.0,
                    cost.worst * 100.0
                ));
            }
        }
    }
    lines
}

/// The host's block size is not heard: a bounce at one buffer size
/// matches a bounce at another.
pub fn block_size_is_not_heard<P: Plugin>() {
    let audio = signals::sung(RATE);
    let small = play(
        &mut Runner::<P>::new(RATE, 32),
        &audio,
        &notes::<P>(RATE),
        32,
    );
    let large = play(
        &mut Runner::<P>::new(RATE, 1024),
        &audio,
        &notes::<P>(RATE),
        1024,
    );
    let worst = small
        .iter()
        .zip(&large)
        .map(|(a, b)| (a - b).abs())
        .fold(0.0f32, f32::max);
    assert!(
        worst < 1e-3,
        "blocks of 32 and of 1024 differ by up to {worst}"
    );
}

/// `process` never allocates or frees, with settings moving and notes
/// arriving. Needs `Counting` as the test binary's allocator, which
/// `suite!` sets.
pub fn never_allocates<P: Plugin>() {
    let audio = signals::sung(RATE);
    let notes = notes::<P>(RATE);
    for block in [64, 512] {
        let mut runner = Runner::<P>::new(RATE, block);
        // Past the first blocks, where a lazy start would show.
        play(&mut runner, &audio[..block * 4], &[], block);
        let low = all_at::<P>(|_| 0.1);
        let high = all_at::<P>(|_| 0.9);
        let mut out = vec![0.0; audio.len()];
        let count = allocations(|| {
            let mut start = 0;
            let mut turn = 0;
            while start + block <= audio.len() {
                let values = if turn % 2 == 0 { &low } else { &high };
                runner.params.copy_from_slice(values);
                let here = start as u32..(start + block) as u32;
                for e in notes.iter().filter(|e| here.contains(&e.offset)) {
                    runner.push(Event {
                        offset: e.offset - start as u32,
                        ..*e
                    });
                }
                runner.run(
                    block,
                    Transport::default(),
                    |_, s, into| into.copy_from_slice(&audio[start + s..start + s + into.len()]),
                    |_, s, from| out[start + s..start + s + from.len()].copy_from_slice(from),
                    |_| {},
                );
                start += block;
                turn += 1;
            }
        });
        assert_eq!(count, 0, "allocations or frees in blocks of {block}");
    }
}

/// How loud the hiss is under a 30 Hz note through the plugin at its
/// defaults, in dB under the note, on the left. A low note at a high
/// rate, and whatever a gentle effect adds to it, is smooth: each
/// sample is the mean of its neighbours. What is left after taking
/// each from that mean is what is not smooth, and rounding is not
/// smooth at all. A plugin that keeps a memory in singles where the
/// memory is large beside the steps it is made of is found out this
/// way (`docs/quality.md`, "Doubles"). It is a measure and not a
/// check: an effect that adds a bright sound of its own, as a ringing
/// string does, reads high here with nothing wrong.
pub fn hiss_under_a_low_note<P: Plugin>(rate: f32, rendering: bool) -> f64 {
    let mut runner = Runner::<P>::new(rate, 256);
    runner.set_rendering(rendering);
    runner.settle();
    let n = rate as usize;
    let level = 0.25f64;
    let note: Vec<f32> = (0..n)
        .map(|i| {
            let turn = std::f64::consts::TAU * 30.0 * i as f64 / rate as f64;
            (level * turn.sin()) as f32
        })
        .collect();
    let input = vec![note; (P::INFO.audio_in as usize).max(1)];
    let out = runner.render(&input, n, 256);
    let Some(left) = out.first() else {
        return f64::NEG_INFINITY;
    };
    let rough = left[n / 2..]
        .windows(3)
        .map(|w| (w[1] as f64 - (w[0] as f64 + w[2] as f64) * 0.5).powi(2))
        .sum::<f64>()
        / (n / 2 - 2) as f64;
    // White noise of size s leaves 1.5 s^2 of itself here.
    20.0 * ((rough / 1.5).sqrt() / level).max(1e-12).log10()
}

// What one instance costs while it sounds: an effect as it hears the
// signal, an instrument as it is played the phrase.
fn cost_of_the_sound<P: Plugin>(rate: f32, block: usize) -> budget::Cost {
    cost_of(rate, block, || Runner::<P>::new(rate, block))
}

// The same of an instance as `make` sets it.
fn cost_of<P: Plugin>(
    rate: f32,
    block: usize,
    mut make: impl FnMut() -> Runner<P>,
) -> budget::Cost {
    let audio = signals::sung(rate);
    let notes = notes::<P>(rate);
    // Where in the signal the instance being timed has got to.
    let at = std::cell::Cell::new(0usize);
    cost(
        rate,
        block,
        &audio,
        || {
            at.set(0);
            make()
        },
        |runner, chunk| {
            let start = at.get();
            let here = start as u32..(start + chunk.len()) as u32;
            for e in notes.iter().filter(|e| here.contains(&e.offset)) {
                runner.push(Event {
                    offset: e.offset - start as u32,
                    ..*e
                });
            }
            runner.run(
                chunk.len(),
                Transport::default(),
                |_, s, into| into.copy_from_slice(&chunk[s..s + into.len()]),
                |_, _, _| {},
                |_| {},
            );
            at.set(start + chunk.len());
        },
    )
}

/// One instance costs under a tenth of a core on average, and no block
/// takes over half its own length, at any rate and block size.
pub fn is_within_budget<P: Plugin>() {
    is_within_a_mean_of::<P>(budget::MEAN_CEILING);
}

/// The same with a mean ceiling of the plugin's own, where the owner
/// has given one more room than a tenth of a core and said why
/// (`docs/decisions/0013`). No block may take over half its own
/// length whatever the mean.
pub fn is_within_a_mean_of<P: Plugin>(mean: f64) {
    let over = budget::over_a_mean_of(mean, cost_of_the_sound::<P>);
    assert!(
        over.is_empty(),
        "over the realtime budget:\n{}",
        over.join("\n")
    );
}

/// A reset is over in a fraction of the smallest buffer. A host may
/// reset a plugin on the audio thread, as when the transport starts,
/// and whatever that takes comes out of one block: clearing seconds
/// of memory there is a dropout at a small buffer. What must be
/// cleared is marked as empty, not emptied.
pub fn a_reset_fits_in_a_small_buffer<P: Plugin>() {
    let rate = 96_000.0;
    // A buffer of 16 at 48 kHz, the smallest in the budget, lasts a
    // third of a millisecond: a reset may have a quarter of that.
    let most = std::time::Duration::from_micros(85);
    let mut runner = Runner::<P>::new(rate, 64);
    let sound = signals::sung(rate);
    let mut took: Vec<_> = (0..9)
        .map(|_| {
            // Sound first, so there is something to reset.
            for chunk in sound.chunks(64).take(200) {
                runner.run(
                    chunk.len(),
                    Transport::default(),
                    |_, s, into| into.copy_from_slice(&chunk[s..s + into.len()]),
                    |_, _, _| {},
                    |_| {},
                );
            }
            let at = std::time::Instant::now();
            runner.reset();
            at.elapsed()
        })
        .collect();
    took.sort();
    let middle = took[took.len() / 2];
    assert!(
        middle < most,
        "a reset takes {middle:?}, and a buffer of 16 lasts 333 microseconds"
    );
}

// What silence after a sound may cost. Three times the sound, and a
// floor under it, leave room for a machine that is busy; denormals cost
// eight times and more. An instrument costs far more played than left
// to ring, so eight times its tail could hide under its notes: it is
// held to those, and to six times what it costs with nothing ever
// played. An effect that also takes notes is fed the sound like any
// other, so it is held as one.
fn most_of_a_tail(info: &Info, loud: f64, idle: impl FnOnce() -> f64) -> f64 {
    match info.audio_in {
        0 => loud.min(idle() * 6.0),
        _ => loud * 3.0,
    }
    .max(0.002)
}

/// Silence after a sound costs no more than the sound did. What is
/// left ringing shrinks toward zero without reaching it, and a
/// processor left to work on numbers that small slows many times
/// over: the runner flushes them, and this holds it and the plugin to
/// that. An instrument is played a note and let go; an effect is fed
/// the signal and then nothing.
pub fn a_tail_costs_no_more_than_the_sound<P: Plugin>() {
    let rate = RATE;
    let block = 256;
    let sound = signals::sung(rate);
    // Long enough for whatever rings to shrink below what a float
    // holds whole: ten seconds.
    let silence = vec![0.0; rate as usize * 10];
    let notes = notes::<P>(rate);
    let run = |runner: &mut Runner<P>, chunk: &[f32]| {
        runner.run(
            chunk.len(),
            Transport::default(),
            |_, s, into| into.copy_from_slice(&chunk[s..s + into.len()]),
            |_, _, _| {},
            |_| {},
        );
    };
    let played = || {
        let mut runner = Runner::<P>::new(rate, block);
        let mut at = 0u32;
        for chunk in sound.chunks(block) {
            let here = at..at + chunk.len() as u32;
            for e in notes.iter().filter(|e| here.contains(&e.offset)) {
                runner.push(Event {
                    offset: e.offset - at,
                    ..*e
                });
            }
            run(&mut runner, chunk);
            at += chunk.len() as u32;
        }
        runner
    };
    let loud = cost_of_the_sound::<P>(rate, block).mean;
    let after = cost(rate, block, &silence, played, run).mean;
    let most = most_of_a_tail(P::INFO, loud, || {
        cost(rate, block, &sound, || Runner::<P>::new(rate, block), run).mean
    });
    assert!(
        after < most,
        "silence after a sound costs {:.2}% of a core, over {:.2}%, where the sound cost {:.2}%",
        after * 100.0,
        most * 100.0,
        loud * 100.0
    );
}

// A left and a right that are not alike: a voice in the middle and a
// tone of its own on each side, so both halves carry something.
fn wide(rate: f32) -> Vec<Vec<f32>> {
    let voice = signals::sung(rate);
    let side: Vec<f32> = (0..voice.len())
        .map(|i| 0.2 * (i as f32 * 0.071).sin() + 0.1 * (i as f32 * 0.93).sin())
        .collect();
    vec![
        voice.iter().zip(&side).map(|(m, s)| m + s).collect(),
        voice.iter().zip(&side).map(|(m, s)| m - s).collect(),
    ]
}

// The setting called `key`, if the plugin has one.
fn setting<P: Plugin>(key: &str) -> Option<usize> {
    Spec::of::<P>().params.iter().position(|p| p.key == key)
}

// `wide` through the plugin with `settings`, twice over: the first
// time for its settings to arrive, the second to be judged, lined up
// with what went in by the lateness the plugin reports: (in left, in
// right, out left, out right).
#[allow(clippy::type_complexity)]
fn settled<P: Plugin>(settings: &[(usize, f64)]) -> (Vec<f32>, Vec<f32>, Vec<f32>, Vec<f32>) {
    let mut runner = Runner::<P>::new(RATE, 256);
    for &(index, plain) in settings {
        runner.params[index] = Spec::of::<P>().params[index].normalized(plain);
    }
    // Started again for these settings, as a host would be asked to:
    // a plugin whose latency follows them is as late as they need.
    runner.settle();
    let input = wide(RATE);
    let n = input[0].len();
    let late = runner.latency() as usize;
    runner.render(&input, n, 256);
    let out = runner.render(&input, n, 256);
    (
        input[0][..n - late].to_vec(),
        input[1][..n - late].to_vec(),
        out[0][late..].to_vec(),
        out[1][late..].to_vec(),
    )
}

/// One of the two halves of a stereo sound.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Half {
    Mid,
    Side,
}

// A voice and a bass in the middle and two tones on the sides, with
// one half left out if asked: what a plugin that bends one half by
// the other is worked hardest by.
fn steered(rate: f32, without: Option<Half>) -> Vec<Vec<f32>> {
    let voice = signals::sung(rate);
    let n = voice.len();
    let tau = std::f64::consts::TAU;
    let tone =
        |hz: f64, gain: f64, i: usize| (gain * (tau * hz * i as f64 / rate as f64).sin()) as f32;
    let mid: Vec<f32> = (0..n)
        .map(|i| match without {
            Some(Half::Mid) => 0.0,
            _ => voice[i] * 0.5 + tone(55.0, 0.4, i),
        })
        .collect();
    let side: Vec<f32> = (0..n)
        .map(|i| match without {
            Some(Half::Side) => 0.0,
            _ => tone(310.0, 0.2, i) + tone(4100.0, 0.1, i),
        })
        .collect();
    vec![
        mid.iter().zip(&side).map(|(m, s)| m + s).collect(),
        mid.iter().zip(&side).map(|(m, s)| m - s).collect(),
    ]
}

// `input` through the plugin with `settings`, twice, and the second
// time's middle and sides, in and out, lined up: (in, out) of each.
#[allow(clippy::type_complexity)]
fn halves<P: Plugin>(
    settings: &[(usize, f64)],
    input: &[Vec<f32>],
) -> ((Vec<f32>, Vec<f32>), (Vec<f32>, Vec<f32>)) {
    let mut runner = Runner::<P>::new(RATE, 256);
    for &(index, plain) in settings {
        runner.params[index] = Spec::of::<P>().params[index].normalized(plain);
    }
    let n = input[0].len();
    let late = runner.latency() as usize;
    runner.render(input, n, 256);
    let out = runner.render(input, n, 256);
    let half = |x: &[Vec<f32>], from: usize, to: usize, sign: f32| -> Vec<f32> {
        (from..to)
            .map(|i| (x[0][i] + sign * x[1][i]) * 0.5)
            .collect()
    };
    (
        (half(input, 0, n - late, 1.0), half(&out, late, n, 1.0)),
        (half(input, 0, n - late, -1.0), half(&out, late, n, -1.0)),
    )
}

fn loudest(x: &[f32]) -> f32 {
    x.iter().fold(0.0f32, |a, b| a.max(b.abs()))
}

/// A plugin set by `settings` to bend one half leaves the other as it
/// found it: the same samples, as late as it says, to 100 dB. So
/// where the sides are what is bent, nothing it does is heard in
/// mono, which is the middle and nothing else (`docs/mid-side.md`).
/// The plugin's own levels must be at nought in `settings`.
pub fn the_half_not_bent_is_left_as_it_was<P: Plugin>(settings: &[(usize, f64)], bent: Half) {
    let ((mid_in, mid_out), (side_in, side_out)) = halves::<P>(settings, &steered(RATE, None));
    let (was, is, name) = match bent {
        Half::Side => (mid_in, mid_out, "middle"),
        Half::Mid => (side_in, side_out, "sides"),
    };
    let off = was
        .iter()
        .zip(&is)
        .map(|(a, b)| (a - b).abs())
        .fold(0.0f32, f32::max);
    assert!(
        off < 1e-5,
        "the {name} were not to be touched and are off by {off}"
    );
}

/// With nothing at all on the half it bends, a plugin puts nothing
/// there: no hum from whatever steers the bend, and no steady offset.
/// A valve whose bias is moved by the other half's bass is the one to
/// watch, since what it gives with nothing going in moves too.
pub fn nothing_is_put_on_a_half_that_was_silent<P: Plugin>(settings: &[(usize, f64)], bent: Half) {
    let (mid, side) = halves::<P>(settings, &steered(RATE, Some(bent)));
    let (out, name) = match bent {
        Half::Side => (side.1, "sides"),
        Half::Mid => (mid.1, "middle"),
    };
    assert!(
        loudest(&out) < 1e-5,
        "the {name} were silent going in and came out at {}",
        loudest(&out)
    );
}

/// A plugin set by `settings` to bend the sound leaves it standing on
/// nought. A curve that is not the same either way, or a sound that
/// is not, comes out of a bend with an offset that moves with how loud
/// it is: headroom gone, and a click wherever it is cut. The sound
/// here is lopsided and has no offset of its own, on both halves, at
/// three levels, and what comes out may have one 50 dB under itself
/// and no more (`docs/tone.md`, "The offset").
pub fn the_bend_leaves_no_offset<P: Plugin>(settings: &[(usize, f64)]) {
    let second = RATE as usize;
    let note = |gain: f64, turn: f64| -> Vec<f32> {
        (0..3 * second)
            .map(|i| {
                let w = std::f64::consts::TAU * 110.0 * i as f64 / RATE as f64;
                (gain * (w.sin() + 0.5 * (2.0 * w + turn).sin())) as f32
            })
            .collect()
    };
    for level in [-40.0f64, -20.0, -6.0] {
        let gain = 10f64.powf(level / 20.0);
        let mut runner = Runner::<P>::new(RATE, 256);
        for &(index, plain) in settings {
            runner.params[index] = Spec::of::<P>().params[index].normalized(plain);
        }
        let input = [note(gain, 0.9), note(gain * 0.7, 2.2)];
        let out = runner.render(&input, 3 * second, 256);
        for (side, x) in out.iter().enumerate().take(2) {
            // The last second, which holds a whole number of the notes.
            let late = &x[2 * second..];
            let n = late.len() as f64;
            let stands = late.iter().map(|v| *v as f64).sum::<f64>() / n;
            let loud = (late.iter().map(|v| (*v as f64).powi(2)).sum::<f64>() / n).sqrt();
            let under = 20.0 * (stands.abs() / loud.max(1e-9)).max(1e-9).log10();
            assert!(
                under < -50.0,
                "{settings:?} at {level} dB, side {side}: it stands at {stands:.5}, \
                 {under:.0} dB of the sound"
            );
        }
    }
}

/// An effect with a Mix, at no mix, gives back what it was given, as
/// late as it says and no later, on both sides. This is where a path
/// that is a sample out, a filter left on one half, or a dry sound
/// that was not made to wait shows: any of them moves the stereo
/// picture even with every setting at rest (`docs/mid-side.md`). What
/// is allowed is the rounding of a float and nothing else: 120 dB
/// down.
pub fn at_no_mix_it_gives_back_what_it_was_given<P: Plugin>() {
    let Some(mix) = setting::<P>("mix") else {
        return;
    };
    if P::INFO.audio_in < 2 || P::INFO.audio_out < 2 {
        return;
    }
    // A level is a level: where the plugin has its own, they are put
    // at nought so that only the path is in question. So is whatever
    // the plugin says comes after its Mix, put at rest as it says.
    let levels = ["output", "gain_in"].into_iter().filter_map(setting::<P>);
    let at_rest: Vec<(usize, f64)> = std::iter::once(mix)
        .chain(levels)
        .map(|i| (i, 0.0))
        .chain(past_the_mix::<P>())
        .collect();
    let (in_l, in_r, out_l, out_r) = settled::<P>(&at_rest);
    let off = |a: &[f32], b: &[f32]| {
        a.iter()
            .zip(b)
            .map(|(x, y)| (x - y).abs())
            .fold(0.0f32, f32::max)
    };
    let (left, right) = (off(&in_l, &out_l), off(&in_r, &out_r));
    assert!(
        left < 1e-6 && right < 1e-6,
        "at no mix the left is off by {left} and the right by {right}"
    );
}

// The most a 1 kHz note at `RATE` swings either side of its own middle
// in any one cycle, on either side.
fn swing(out: &[Vec<f32>]) -> f32 {
    out.iter()
        .flat_map(|x| x.chunks(RATE as usize / 1000))
        .map(|cycle| {
            let (low, high) = cycle
                .iter()
                .fold((f32::MAX, f32::MIN), |(l, h), x| (l.min(*x), h.max(*x)));
            (high - low) * 0.5
        })
        .fold(0.0, f32::max)
}

/// How far a steady note goes over what it settles at when a plugin's
/// Input is turned up and its Output down by as much, or the other way
/// about: what `turning_one_level_up_and_the_other_down_never_swells`
/// judges, a row a case, in dB. Nothing for a plugin that has not both.
///
/// What it is held against is the same plugin set there from long
/// before the note begins, over the whole of the note: a compressor
/// that lets the front of a note by before it takes hold is allowed as
/// much here. Turned while it plays, it goes by every setting between,
/// and a core may make more of a sound at one of those than at either
/// end, so it may be as loud as it is settled at any of them. How far
/// a cycle swings is measured and not how high it stands: a valve let
/// go takes a while to come back to where it rests, and the note is no
/// louder for that.
///
/// The turn is gone over again at no Mix, where a plugin has one: what
/// is mixed in goes a way of its own, and has to meet both levels too.
/// How it begins there is not told, since a Mix that starts at its
/// default and eases to where it is set is heard in it, which is not
/// the levels' doing.
pub fn swells<P: Plugin>() -> Vec<(String, f32)> {
    let (Some(gain_in), Some(output)) = (setting::<P>("gain_in"), setting::<P>("output")) else {
        return Vec::new();
    };
    if P::INFO.audio_in == 0 {
        return Vec::new();
    }
    let params = Spec::of::<P>().params;
    let half = RATE as usize / 2;
    let quiet = vec![vec![0.0; half]; 2];
    let ways = [
        (gain_in, output, "input up"),
        (output, gain_in, "output up"),
    ];
    let mixes = [None].into_iter().chain(setting::<P>("mix").map(Some));
    let cases = mixes
        .flat_map(|dry| [0.003, 0.1].map(|level| (dry, level)))
        .flat_map(|(dry, level)| ways.map(|way| (dry, level, way)));
    cases
        .flat_map(|(dry, level, (up, down, way))| {
            let note = vec![signals::sine(RATE, 0.5, 1000.0, level); 2];
            let far = params[up].plain(1.0).min(-params[down].plain(0.0));
            let turn = |runner: &mut Runner<P>, by: f64| {
                runner.params[up] = params[up].normalized(by);
                runner.params[down] = params[down].normalized(-by);
                if let Some(mix) = dry {
                    runner.params[mix] = params[mix].normalized(0.0);
                }
            };
            let settled = |by: f64| {
                let mut runner = Runner::<P>::new(RATE, 256);
                turn(&mut runner, by);
                runner.render(&quiet, half, 256);
                swing(&runner.render(&note, half, 256))
            };
            let there = settled(far);
            let on_the_way = (0..STEPS_THERE)
                .map(|k| settled(far * k as f64 / STEPS_THERE as f64))
                .fold(there, f32::max);

            let mut runner = Runner::<P>::new(RATE, 256);
            turn(&mut runner, far);
            let opened = swing(&runner.render(&note, half, 256));

            let mut runner = Runner::<P>::new(RATE, 256);
            turn(&mut runner, 0.0);
            runner.render(&note, half, 256);
            turn(&mut runner, far);
            let turned = swing(&runner.render(&note, half, 256));

            let db = kit::level::gain_to_db;
            let mixed = if dry.is_some() { "no mix, " } else { "" };
            let case = format!("{mixed}{way}, {:.0} dB", db(level));
            let begun = (format!("{case}, opened"), db(opened) - db(there));
            let moved = (format!("{case}, turned"), db(turned) - db(on_the_way));
            match dry {
                None => vec![begun, moved],
                Some(_) => vec![moved],
            }
        })
        .collect()
}

/// An effect whose Input is turned up and whose Output is turned down
/// by as much never plays a steady note louder on the way than it does
/// once it is there: not from the first sample after it is prepared,
/// as a song or a render begins, nor when a preset or the two linked
/// in the editor does it half way through (`kit_dsp::LevelPair`).
pub fn turning_one_level_up_and_the_other_down_never_swells<P: Plugin>() {
    let over: Vec<String> = swells::<P>()
        .into_iter()
        .filter(|(_, db)| *db > SWELL_DB)
        .map(|(case, db)| format!("{case}: {db:.1} dB too loud"))
        .collect();
    assert!(over.is_empty(), "{}", over.join("\n"));
}

/// A plugin with the guard for bass on the sides and a render at its
/// best (`kit::render_quality`), rendering so with the guard on, does
/// the guard with no turn of phase: the middle comes out as it went
/// in, only later, where playing it is turned to match the sides. It
/// is later for it than the same render with the guard off, and says
/// so. The plugin's own work is taken out with Mix at nought.
pub fn rendering_at_its_best_the_guard_turns_no_phase<P: Plugin>() {
    let (Some(guard), Some(mix), Some(_)) = (
        setting::<P>(kit::SIDES_FROM),
        setting::<P>("mix"),
        setting::<P>("render"),
    ) else {
        return;
    };
    let levels = ["output", "gain_in"].into_iter().filter_map(setting::<P>);
    let rest: Vec<usize> = std::iter::once(mix).chain(levels).collect();
    let slope = setting::<P>(kit::SIDES_SLOPE);
    let render = |hz: f64, steep: f64| {
        let mut runner = Runner::<P>::new(RATE, 256);
        runner.set_rendering(true);
        for &index in &rest {
            runner.params[index] = Spec::of::<P>().params[index].normalized(0.0);
        }
        runner.params[guard] = Spec::of::<P>().params[guard].normalized(hz);
        if let Some(slope) = slope {
            runner.params[slope] = steep;
        }
        runner.settle();
        let input = wide(RATE);
        let n = input[0].len();
        runner.render(&input, n, 256);
        let out = runner.render(&input, n, 256);
        (runner.latency() as usize, input, out)
    };
    let (unguarded, _, _) = render(0.0, 0.0);
    // The guard is as straight at any one slope as at the others.
    for steep in [0.0, 0.5, 1.0] {
        let (late, input, out) = render(200.0, steep);
        assert!(
            late > unguarded,
            "a guard with no turn of phase has latency, and none is told: {late} for {unguarded}"
        );
        let n = input[0].len();
        let mid = |x: &[Vec<f32>], i: usize| (x[0][i] + x[1][i]) * 0.5;
        let off = (late..n).fold(0.0f32, |off, i| {
            off.max((mid(&out, i) - mid(&input, i - late)).abs())
        });
        assert!(
            off < 1e-5,
            "rendering at its best the middle is turned: off by {off}"
        );
        // And the guard is still a guard: the sides have lost level.
        let side = |x: &[Vec<f32>], i: usize| (x[0][i] - x[1][i]) * 0.5;
        let power =
            |x: &[Vec<f32>], from: usize| (from..n).map(|i| side(x, i).powi(2)).sum::<f32>();
        assert!(
            power(&out, late) < power(&input, late),
            "the guard took nothing from the sides"
        );
    }
}

// What the plugin says puts the stage after its Mix at rest
// (`Plugin::PAST_THE_MIX`), by index. A key it does not have is a
// mistake in the plugin, and is said.
fn past_the_mix<P: Plugin>() -> Vec<(usize, f64)> {
    P::PAST_THE_MIX
        .iter()
        .map(|(key, plain)| {
            let index = setting::<P>(key)
                .unwrap_or_else(|| panic!("PAST_THE_MIX names {key}, which is not a setting"));
            (index, *plain)
        })
        .collect()
}

// The settings of a mix by band, where the plugin has one: the count,
// then each border and each band's mix as given, in the plugin's own
// terms. None for a plugin without one, or with one channel. `split` is
// which of `kit::BAND_SPLIT` tells them apart.
fn banded<P: Plugin>(split: f64, borders: &[f64], mixes: &[f64]) -> Option<Vec<(usize, f64)>> {
    let first = setting::<P>(kit::BANDS)?;
    let splits = setting::<P>(kit::BAND_SPLIT)?;
    setting::<P>("mix")?;
    if P::INFO.audio_in < 2 || P::INFO.audio_out < 2 {
        return None;
    }
    // Levels at nought and matching off, so only the mix is judged.
    let rest = ["output", "gain_in", kit::MATCH]
        .into_iter()
        .filter_map(setting::<P>)
        .map(|i| (i, 0.0));
    Some(
        [(first, mixes.len() as f64), (splits, split)]
            .into_iter()
            .chain(
                borders
                    .iter()
                    .enumerate()
                    .map(|(k, hz)| (first + 1 + k, *hz)),
            )
            .chain(
                mixes
                    .iter()
                    .enumerate()
                    .map(|(k, mix)| (first + 6 + k, *mix)),
            )
            .chain(rest)
            .chain(past_the_mix::<P>())
            .collect(),
    )
}

// The two ways the bands of a mix are told apart: in linear phase, and with
// no latency.
const LINEAR: f64 = 0.0;
const AT_ONCE: f64 = 1.0;

fn worst(a: &[f32], b: &[f32]) -> f32 {
    a.iter()
        .zip(b)
        .map(|(x, y)| (x - y).abs())
        .fold(0.0f32, f32::max)
}

/// An effect whose Mix can be set by band (`kit::band_count`), with
/// every band at nought, gives back what it was given, as late as it
/// says and no later, on both sides: nothing is filtered, whatever the
/// borders and however the bands are told apart. The latency it says is
/// more than with one band by what the bands need, and no other: in linear
/// phase by what the narrowest takes, and by nothing with no latency.
pub fn with_every_band_at_nought_it_gives_back_what_it_was_given<P: Plugin>() {
    let cuts = [&[1000.0][..], &[90.0, 190.0, 5000.0]];
    for (split, borders) in [LINEAR, AT_ONCE].iter().flat_map(|s| cuts.map(|c| (*s, c))) {
        let mixes = vec![0.0; borders.len() + 1];
        let Some(settings) = banded::<P>(split, borders, &mixes) else {
            return;
        };
        // The same settings with one band: what it is late by before
        // the bands add theirs, whatever else its latency follows.
        let first = setting::<P>(kit::BANDS).expect("a band count");
        let mut one = Runner::<P>::new(RATE, 256);
        let mut runner = Runner::<P>::new(RATE, 256);
        for &(index, value) in &settings {
            let value = if index == first { 1.0 } else { value };
            one.params[index] = Spec::of::<P>().params[index].normalized(value);
        }
        for &(index, value) in &settings {
            runner.params[index] = Spec::of::<P>().params[index].normalized(value);
        }
        one.settle();
        runner.settle();
        let plain = one.latency();
        // What the bands need, worked out here from the settings, and
        // a key that tells the host it has changed.
        let ms = kit::mix_by_band::<P>(&runner.params).latency_ms();
        let same = P::latency_key(&runner.params) == P::latency_key(&one.params);
        match split == AT_ONCE {
            true => assert!(
                same,
                "bands with no latency, and it asks to be started again"
            ),
            false => assert!(!same, "more than one band, and it says it needs no latency"),
        }
        assert!(
            split == LINEAR || runner.latency() == plain,
            "asked for bands with no latency, it is {} samples later",
            runner.latency() as i64 - plain as i64
        );
        assert_eq!(
            runner.latency() - plain,
            (ms as f32 * 0.001 * RATE).round() as u32,
            "the latency told for bands at {borders:?}"
        );
        let (in_l, in_r, out_l, out_r) = settled::<P>(&settings);
        let (left, right) = (worst(&in_l, &out_l), worst(&in_r, &out_r));
        assert!(
            left < 1e-6 && right < 1e-6,
            "with every band at nought the left is off by {left} and the right by {right}"
        );
    }
}

/// With every band at the same mix it is the plain Mix at that mix,
/// only later: nothing is filtered, so no border can be heard.
pub fn every_band_alike_is_the_plain_mix<P: Plugin>() {
    for split in [LINEAR, AT_ONCE] {
        alike_is_plain::<P>(split);
    }
}

fn alike_is_plain<P: Plugin>(split: f64) {
    let Some(by_band) = banded::<P>(split, &[200.0, 1000.0, 5000.0], &[40.0; 4]) else {
        return;
    };
    let mix = setting::<P>("mix").expect("a mix");
    let plain: Vec<(usize, f64)> = by_band
        .iter()
        .filter(|(i, _)| Spec::of::<P>().params[*i].key != kit::BANDS)
        .copied()
        .chain(std::iter::once((mix, 40.0)))
        .collect();
    let (_, _, plain_l, plain_r) = settled::<P>(&plain);
    let (_, _, band_l, band_r) = settled::<P>(&by_band);
    // Each is lined up with what went in, so with each other; the
    // later one is the shorter.
    let n = band_l.len();
    let (left, right) = (worst(&plain_l[..n], &band_l), worst(&plain_r[..n], &band_r));
    assert!(
        left < 1e-5 && right < 1e-5,
        "bands all at 40% are off the plain Mix at 40% by {left} and {right}"
    );
}

/// A band at nought is left as it came, and a band at the whole of
/// its mix is all effect. A low tone is put through with the border
/// well above it: with the low band at nought the tone comes out as
/// it went in, whatever the effect adds higher up; with the low band
/// whole and the high one at nought, the tone comes out as the plain
/// Mix at 100% gives it.
pub fn each_band_has_the_mix_it_was_given<P: Plugin>() {
    for split in [LINEAR, AT_ONCE] {
        each_has_its_own::<P>(split);
    }
}

fn each_has_its_own<P: Plugin>(split: f64) {
    let (Some(low_dry), Some(low_wet)) = (
        banded::<P>(split, &[1500.0], &[0.0, 100.0]),
        banded::<P>(split, &[1500.0], &[100.0, 0.0]),
    ) else {
        return;
    };
    let whole: Vec<(usize, f64)> = low_wet
        .iter()
        .filter(|(i, _)| Spec::of::<P>().params[*i].key != kit::BANDS)
        .copied()
        .collect();
    let n = RATE as usize;
    let turn = |i: usize| std::f32::consts::TAU * 200.0 * i as f32 / RATE;
    let tone: Vec<f32> = (0..n).map(|i| 0.25 * turn(i).sin()).collect();
    let input = vec![tone.clone(), tone];
    // How much of the tone is in what comes out, both sides together,
    // over the same stretch of the song as a host hears it: what comes
    // out is read as late as the plugin says it is, so a band that adds
    // latency is held to the same moment as the plain Mix. An effect
    // whose sound moves with time, as an echo whose repeats move every
    // beat does, is otherwise held to another moment of itself
    // (`docs/decisions/0031-a-band-heard-when-it-is-heard.md`).
    let much = |settings: &[(usize, f64)]| {
        let mut runner = Runner::<P>::new(RATE, 256);
        for &(index, value) in settings {
            runner.params[index] = Spec::of::<P>().params[index].normalized(value);
        }
        runner.settle();
        runner.render(&input, n, 256);
        let out = runner.render(&input, n, 256);
        let late = runner.latency() as usize;
        assert!(
            late < n / 4,
            "a Mix by band more than a quarter second late"
        );
        let (re, im) = (n / 4..3 * n / 4).fold((0.0f64, 0.0f64), |(re, im), i| {
            let (sin, cos) = (turn(i) as f64).sin_cos();
            let x = (out[0][i + late] + out[1][i + late]) as f64 * 0.5;
            (re + x * sin, im + x * cos)
        });
        re.hypot(im) / (n / 4) as f64
    };
    let kept = much(&low_dry);
    assert!(
        (kept / 0.25 - 1.0).abs() < 0.01,
        "a band at nought: a tone of 0.25 in it came out at {kept}"
    );
    let (banded, plain) = (much(&low_wet), much(&whole));
    assert!(
        (banded - plain).abs() < 0.01 * plain.max(0.01),
        "a band at the whole of its mix gave {banded} where the plain Mix gives {plain}"
    );
}

/// With its Mix set by band and running, `process` never allocates,
/// while the borders and the mixes are moved every block.
pub fn a_mix_by_band_never_allocates<P: Plugin>() {
    for split in [LINEAR, AT_ONCE] {
        moved_it_never_allocates::<P>(split);
    }
}

fn moved_it_never_allocates<P: Plugin>(split: f64) {
    let (Some(one), Some(other)) = (
        banded::<P>(split, &[90.0, 190.0, 5000.0], &[100.0, 0.0, 60.0, 0.0]),
        banded::<P>(split, &[300.0, 2000.0, 9000.0], &[0.0, 100.0, 20.0, 80.0]),
    ) else {
        return;
    };
    let audio = signals::sung(RATE);
    let block = 64;
    let mut runner = Runner::<P>::new(RATE, block);
    let set = |runner: &mut Runner<P>, settings: &[(usize, f64)]| {
        for &(index, value) in settings {
            runner.params[index] = Spec::of::<P>().params[index].normalized(value);
        }
    };
    // With no latency a band more or fewer is faded to, so that is tried too.
    let fewer: Vec<_> = match split == AT_ONCE {
        true => banded::<P>(split, &[700.0], &[30.0, 90.0]).unwrap_or_default(),
        false => one.clone(),
    };
    set(&mut runner, &one);
    runner.settle();
    play(&mut runner, &audio[..block * 4], &[], block);
    let mut out = vec![0.0; audio.len()];
    let count = allocations(|| {
        let mut start = 0;
        let mut turn = 0;
        while start + block <= audio.len() {
            let to = match turn % 2 {
                0 => &other,
                _ if turn / 64 % 2 == 1 => &fewer,
                _ => &one,
            };
            set(&mut runner, to);
            runner.run(
                block,
                Transport::default(),
                |_, s, into| into.copy_from_slice(&audio[start + s..start + s + into.len()]),
                |_, s, from| out[start + s..start + s + from.len()].copy_from_slice(from),
                |_| {},
            );
            start += block;
            turn += 1;
        }
    });
    assert_eq!(count, 0, "allocations or frees with the Mix set by band");
}

/// A plugin that lets the middle or the sides be heard alone gives
/// exactly that: the middle alone is the same on both sides, and the
/// sides alone are opposite on the two. Anything else in a solo is a
/// leak between the halves.
pub fn a_half_heard_alone_is_that_half_alone<P: Plugin>() {
    let Some(listen) = setting::<P>("listen") else {
        return;
    };
    if P::INFO.audio_out < 2 {
        return;
    }
    let loud = |x: &[f32]| x.iter().fold(0.0f32, |a, b| a.max(b.abs()));
    let (_, _, left, right) = settled::<P>(&[(listen, 1.0)]);
    let apart: Vec<f32> = left.iter().zip(&right).map(|(l, r)| l - r).collect();
    assert!(
        loud(&apart) < 1e-5 * loud(&left).max(1e-3),
        "the middle alone has {} of side in it",
        loud(&apart)
    );
    let (_, _, left, right) = settled::<P>(&[(listen, 2.0)]);
    let summed: Vec<f32> = left.iter().zip(&right).map(|(l, r)| l + r).collect();
    assert!(
        loud(&summed) < 1e-5 * loud(&left).max(1e-3),
        "the sides alone have {} of middle in them",
        loud(&summed)
    );
}

// The settings of a sidechain, where the plugin has one: the switch,
// which part is followed, the two edges and the switch that plays
// it. A plugin with the switch and not the rest has written its own,
// which is what the kit is for.
fn sidechain<P: Plugin>() -> Option<[usize; 5]> {
    let key = setting::<P>("key")?;
    let rest = [kit::KEY_OF, kit::KEY_FROM, kit::KEY_TO, kit::KEY_HEAR].map(|name| {
        setting::<P>(name).unwrap_or_else(|| {
            panic!("a plugin with a sidechain takes the kit's settings for it: no `{name}`")
        })
    });
    Some([key, rest[0], rest[1], rest[2], rest[3]])
}

// Bursts of a note, each coming up in 10 ms and dying away in a
// tenth of a second, both smoothly, so there is next to nothing in
// them but the note: something for a sidechain to be worked by,
// whether the effect follows a wave, a level or a hit.
fn bursts(rate: f32, n: usize, hz: f32) -> Vec<f32> {
    let (every, up, down) = (
        (rate * 0.25) as usize,
        (rate * 0.01) as usize,
        (rate * 0.1) as usize,
    );
    let ease = |t: f32| {
        (t.clamp(0.0, 1.0) * std::f32::consts::FRAC_PI_2)
            .sin()
            .powi(2)
    };
    (0..n)
        .map(|i| {
            let at = i % every;
            let fade = match at < up {
                true => ease(at as f32 / up as f32),
                false => ease(1.0 - (at - up) as f32 / down as f32),
            };
            0.7 * fade * (std::f32::consts::TAU * hz * i as f32 / rate).sin()
        })
        .collect()
}

// `wide` through the plugin with `settings` and `key` routed to its
// sidechain, twice, and what came out the second time.
fn keyed<P: Plugin>(settings: &[(usize, f64)], key: [&[f32]; 2]) -> Vec<Vec<f32>> {
    keyed_hearing::<P>(settings, key, 0)
}

// The same with an editor that asks to hear something alone
// (`kit::Scope::hear`), nought for nothing.
fn keyed_hearing<P: Plugin>(
    settings: &[(usize, f64)],
    key: [&[f32]; 2],
    hears: u32,
) -> Vec<Vec<f32>> {
    let mut runner = Runner::<P>::new(RATE, 256);
    let scope = std::sync::Arc::new(kit::Scope::default());
    if hears > 0 {
        runner.watch(scope.clone());
    }
    for &(index, plain) in settings {
        runner.params[index] = Spec::of::<P>().params[index].normalized(plain);
    }
    runner.settle();
    let mut input = wide(RATE);
    let n = input[0].len();
    input.extend(key.iter().map(|k| k[..n].to_vec()));
    // An editor asks again every second, and is believed for three.
    let mut once = || {
        scope.hear(hears);
        runner.render(&input, n, 256)
    };
    once();
    once()
}

/// A plugin with a sidechain plays what it follows when asked to
/// (`kit::key_hear`), and what it plays is what `kit_dsp::Follow`
/// makes of the sidechain with the same settings, sample for sample:
/// the part chosen, or the left or the right alone where that is asked
/// for, through the bands in front of it, a wall among them, between
/// the two edges, on both sides. So what is
/// set by ear is what the effect is worked by, and no plugin has a
/// filter of its own in the way.
pub fn hearing_what_is_followed_plays_it<P: Plugin>() {
    let Some([key, of, from, to, hear]) = sidechain::<P>() else {
        return;
    };
    if P::INFO.audio_out < 2 {
        return;
    }
    let n = wide(RATE)[0].len();
    // A sidechain with something of its own in each half.
    let routed = [
        signals::white(RATE, n as f32 / RATE),
        bursts(RATE, n, 100.0),
    ];
    let kit::Kind::List(choices) = Spec::of::<P>().params[of].kind else {
        panic!("`key_of` is a list");
    };
    // The first of the bands the kit puts in front, on the sides.
    let first = setting::<P>("key1_on").expect("the kit's own");
    let band = |field: usize| first + field;
    // Each part the plugin offers, and with the first of them each side
    // alone, which takes its place: the kit's own setting.
    let side = setting::<P>(kit::KEY_SIDE).expect("the kit's own");
    let wall = setting::<P>("key1_wall").expect("the kit's own");
    let offered = choices.iter().enumerate().map(|(choice, name)| {
        let part = match *name {
            "Stereo" => kit_dsp::OF_STEREO,
            "Middle" => kit_dsp::OF_MIDDLE,
            "Sides" => kit_dsp::OF_SIDES,
            other => panic!("`key_of` offers {other}"),
        };
        (*name, choice, 0.0, part, false)
    });
    let alone = [
        ("Left", 0, 1.0, kit_dsp::OF_LEFT, false),
        ("Right", 0, 2.0, kit_dsp::OF_RIGHT, false),
        ("Left, past a wall", 0, 1.0, kit_dsp::OF_LEFT, true),
    ];
    for (name, choice, of_side, part, walled) in offered.chain(alone) {
        // A lift on the sides, or a wall under all of it.
        let shape = if walled { 3.0 } else { 0.0 };
        let settings = [
            (key, 1.0),
            (of, choice as f64),
            (side, of_side),
            (from, 300.0),
            (to, 3000.0),
            (hear, 1.0),
            (band(0), 1.0),
            (band(kit::EQ_SHAPE), shape),
            (band(kit::EQ_HZ), 900.0),
            (band(kit::EQ_GAIN), 9.0),
            (band(kit::EQ_PLACE), 4.0),
            (wall, f64::from(u8::from(walled))),
        ];
        let out = keyed::<P>(&settings, [&routed[0], &routed[1]]);
        let edge = |index: usize, plain: f64| {
            let p = &Spec::of::<P>().params[index];
            p.plain(p.normalized(plain)) as f32
        };
        let mut follow = kit_dsp::Follow::new(RATE);
        follow.set(part, edge(from, 300.0), edge(to, 3000.0));
        let mut shaped = kit_dsp::FollowBands::default();
        shaped.bands[0] = kit_dsp::EqBand {
            on: true,
            hz: edge(band(kit::EQ_HZ), 900.0),
            gain_db: 9.0,
            q: edge(band(kit::EQ_Q), 0.71),
            place: kit_dsp::EqPlace::Side,
            shape: match walled {
                true => kit_dsp::EqShape::LowCut,
                false => kit_dsp::EqShape::Bell,
            },
            slope: if walled { kit_dsp::EQ_WALL } else { 12 },
            ..Default::default()
        };
        follow.shape(&shaped);
        let want: Vec<kit_dsp::Followed> = (0..2 * n)
            .map(|i| follow.next(routed[0][i % n], routed[1][i % n]))
            .collect();
        let off = (0..n)
            .map(|i| {
                let w = want[n + i];
                (out[0][i] - w.left).abs().max((out[1][i] - w.right).abs())
            })
            .fold(0.0f32, f32::max);
        assert!(
            off < 1e-6,
            "{name}: what is played is {off} off what is followed"
        );
        assert!(
            loudest(&out[0]) > 1e-3,
            "{name}: nothing is played of what is followed"
        );
    }
}

/// One of the bands in front of what is followed can be heard alone
/// from the editor, with Hear off: the plugin then plays what is
/// followed at that band's pitch, both sides alike where it works on
/// both, and with nothing more asked it plays its own sound again.
pub fn hearing_one_band_of_what_is_followed_plays_it_alone<P: Plugin>() {
    let Some([key, _, _, _, _]) = sidechain::<P>() else {
        return;
    };
    if P::INFO.audio_out < 2 {
        return;
    }
    let n = wide(RATE)[0].len();
    let first = setting::<P>("key1_on").expect("the kit's own");
    let settings = [
        (key, 1.0),
        (first, 1.0),
        (first + kit::EQ_HZ, 1000.0),
        (first + kit::EQ_Q, 4.0),
    ];
    let note = |hz: f64| -> Vec<f32> {
        (0..n)
            .map(|i| (0.25 * (std::f64::consts::TAU * hz * i as f64 / RATE as f64).sin()) as f32)
            .collect()
    };
    let level = |out: &[f32]| {
        let tail = &out[n / 2..];
        (tail.iter().map(|v| v * v).sum::<f32>() / tail.len() as f32).sqrt()
    };
    let whole = level(&note(1000.0));
    let first_band = kit::HEARS_KEY << 8 | 1;
    for (hz, low, high) in [(1000.0, 0.9, 1.1), (100.0, 0.0, 0.1), (9000.0, 0.0, 0.1)] {
        let note = note(hz);
        let out = keyed_hearing::<P>(&settings, [&note, &note], first_band);
        for (side, out) in out.iter().take(2).enumerate() {
            let heard = level(out) / whole;
            assert!(
                (low..=high).contains(&heard),
                "a band at 1 kHz heard alone: {heard:.2} of a note at {hz} Hz on side {side}"
            );
        }
    }
}

/// A plugin with a sidechain is worked by the part of it that it is
/// set to follow and by nothing else. A note routed to it changes
/// what comes out, a low one or a high one, whichever works this
/// effect the harder; with the edges set well away from the note it
/// changes it a hundredth as much or less; and a sidechain all in the
/// middle with the sides followed, all on the sides with the middle
/// followed, or all on one side with the other followed, is no
/// sidechain at all.
pub fn only_what_it_is_set_to_follow_works_it<P: Plugin>() {
    let Some([key, of, from, to, _]) = sidechain::<P>() else {
        return;
    };
    if P::INFO.audio_out < 2 {
        return;
    }
    let n = wide(RATE)[0].len();
    let nothing = vec![0.0f32; n];
    let kit::Kind::List(choices) = Spec::of::<P>().params[of].kind else {
        panic!("`key_of` is a list");
    };
    let part = |name: &str| {
        choices
            .iter()
            .position(|c| *c == name)
            .unwrap_or_else(|| panic!("`key_of` offers {name}")) as f64
    };
    let far = |a: &[Vec<f32>], b: &[Vec<f32>]| worst(&a[0], &b[0]).max(worst(&a[1], &b[1]));
    let middle = (of, part("Middle"));
    let unrouted = keyed::<P>(&[(key, 1.0), middle], [&nothing, &nothing]);
    // Each note, how far it moves what comes out, and the edges that
    // leave it well outside what is followed.
    let probes = [(100.0, (2000.0, 8000.0)), (5000.0, (20.0, 500.0))].map(|(hz, away)| {
        let note = bursts(RATE, n, hz);
        let open = keyed::<P>(&[(key, 1.0), middle], [&note, &note]);
        (far(&open, &unrouted), hz, away, note)
    });
    let [low, high] = probes;
    let (moved, hz, away, note) = if low.0 >= high.0 { low } else { high };
    assert!(
        moved > 1e-4,
        "a note in the sidechain changes nothing: {moved}"
    );
    let outside = keyed::<P>(
        &[(key, 1.0), middle, (from, away.0), (to, away.1)],
        [&note, &note],
    );
    let leaked = far(&outside, &unrouted);
    assert!(
        leaked < moved * 0.01,
        "following {} to {} Hz, a {hz} Hz note still moves it by {leaked}, against {moved} open",
        away.0,
        away.1
    );
    let upside: Vec<f32> = note.iter().map(|x| -x).collect();
    let sides = keyed::<P>(&[(key, 1.0), (of, part("Sides"))], [&note, &note]);
    assert!(
        far(&sides, &unrouted) < 1e-7,
        "following the sides, a sidechain all in the middle moves it by {}",
        far(&sides, &unrouted)
    );
    let apart = keyed::<P>(&[(key, 1.0), middle], [&note, &upside]);
    assert!(
        far(&apart, &unrouted) < 1e-7,
        "following the middle, a sidechain all on the sides moves it by {}",
        far(&apart, &unrouted)
    );
    let side = setting::<P>(kit::KEY_SIDE).expect("the kit's own");
    for (name, which, own, other) in [
        ("left", 1.0, [&note, &nothing], [&nothing, &note]),
        ("right", 2.0, [&nothing, &note], [&note, &nothing]),
    ] {
        let follow = |routed: [&Vec<f32>; 2]| {
            let settings = [(key, 1.0), middle, (side, which)];
            far(&keyed::<P>(&settings, [routed[0], routed[1]]), &unrouted)
        };
        let (moved, leaked) = (follow(own), follow(other));
        assert!(
            leaked < 1e-7 && moved > 1e-4,
            "following the {name}, a sidechain all on the other side moves it by {leaked}, and one all on its own by {moved}"
        );
    }
}

// An instance as a host has one, on `board`, with `settings`.
fn seated<P: Plugin>(
    board: &Arc<Board>,
    settings: &[(usize, f64)],
    block: usize,
) -> (Arc<Shared>, Runner<P>) {
    let spec = Spec::of::<P>();
    let shared = Arc::new(Shared::new(&spec));
    shared.scope().sends.open_on(board.clone());
    for &(index, plain) in settings {
        shared.set(index, spec.params[index].normalized(plain));
    }
    let mut runner = Runner::<P>::new(RATE, block);
    shared.snapshot(&mut runner.params);
    runner.settle();
    runner.watch(shared.scope());
    shared.scope().sends.tend(&shared);
    (shared, runner)
}

// One block of `input` from `start` on with the song playing there.
// The first two channels out.
fn song<P: Plugin>(
    runner: &mut Runner<P>,
    input: &[Vec<f32>],
    start: usize,
    block: usize,
    notes: &[Event],
    out: &mut [Vec<f32>; 2],
) {
    song_at(runner, input, start, start as i64, block, notes, out);
}

// The same with the song at `place`.
fn song_at<P: Plugin>(
    runner: &mut Runner<P>,
    input: &[Vec<f32>],
    start: usize,
    place: i64,
    block: usize,
    notes: &[Event],
    out: &mut [Vec<f32>; 2],
) {
    let here = start as u32..(start + block) as u32;
    for e in notes.iter().filter(|e| here.contains(&e.offset)) {
        runner.push(Event {
            offset: e.offset - start as u32,
            ..*e
        });
    }
    let playing = Transport {
        playing: true,
        sample: Some(place),
        tempo: Some(120.0),
        beats: Some(place as f64 * 2.0 / f64::from(RATE)),
        ..Transport::default()
    };
    runner.run(
        block,
        playing,
        |ch, s, into| match input.get(ch) {
            Some(from) => into.copy_from_slice(&from[start + s..start + s + into.len()]),
            None => into.fill(0.0),
        },
        |ch, s, from| {
            if let Some(out) = out.get_mut(ch) {
                out[start + s..start + s + from.len()].copy_from_slice(from);
            }
        },
        |_| {},
    );
}

/// Any plugin sends its sound to another (`kit::send`), and doing so
/// changes nothing that is heard, allocates nothing, and sends what is
/// heard: the same samples, at the same moment of the song.
pub fn what_it_sends_is_what_it_makes<P: Plugin>() {
    if P::INFO.audio_out == 0 {
        return;
    }
    const BLOCK: usize = 256;
    let send = setting::<P>(kit::send::SEND_KEY).expect("every plugin can send");
    let input: Vec<Vec<f32>> = wide(RATE).into_iter().collect();
    let n = input[0].len() / BLOCK * BLOCK;
    let notes = notes::<P>(RATE);
    let board = Arc::new(Board::own(4));
    let (_quiet, mut plain) = seated::<P>(&board, &[(send, 0.0)], BLOCK);
    let (sending, mut runner) = seated::<P>(&board, &[(send, 1.0)], BLOCK);
    let slot = board.senders().first().expect("it has room to send").slot;
    let mut heard = [vec![0.0; n], vec![0.0; n]];
    let mut out = [vec![0.0; n], vec![0.0; n]];
    let mut sent = [vec![0.0; n], vec![0.0; n]];
    let mut made = 0;
    for start in (0..n).step_by(BLOCK) {
        song(&mut plain, &input, start, BLOCK, &notes, &mut heard);
        made += allocations(|| song(&mut runner, &input, start, BLOCK, &notes, &mut out));
        let count = board.when(slot, start as i64).expect("the song is there");
        board.read(slot, count, BLOCK, |i, frame| {
            for (sent, x) in sent.iter_mut().zip(frame) {
                sent[start + i] = x;
            }
        });
        sending.scope().sends.tend(&sending);
    }
    assert_eq!(made, 0, "allocations or frees while it sends");
    // One channel out is sent as both.
    let of = |ch: usize| ch.min(P::INFO.audio_out as usize - 1);
    // Past where the send has come in.
    let from = RATE as usize / 50;
    for ch in 0..2 {
        assert_eq!(heard[of(ch)], out[of(ch)], "sending is heard");
        let off = worst(&sent[ch][from..], &out[of(ch)][from..]);
        assert!(off < 1e-6, "what is sent is {off} off what is made");
    }
}

/// A plugin with the kit's equaliser has what goes into it and what
/// comes out of it kept for the picture behind its curve, and they are
/// what they are said to be: with every band off the two are the same
/// sound, and with a bell turned up a note at its pitch comes out
/// louder than it went in by as much. A plugin that has one either
/// side of what it does and never says what goes round it
/// (`Block::around`) fails here, as its picture would be empty.
pub fn what_goes_either_side_of_an_equaliser_is_what_it_does<P: Plugin>() {
    const BLOCK: usize = 256;
    const LIFT: f64 = 9.0;
    let spec = Spec::of::<P>();
    let n = RATE as usize;
    let turn = std::f32::consts::TAU * 1000.0 / RATE;
    let note: Vec<f32> = (0..n).map(|i| (i as f32 * turn).sin() * 0.1).collect();
    let input = [note.clone(), note];
    let power = |sound: &[Vec<f32>; 2]| -> f32 { sound.iter().flatten().map(|x| x * x).sum() };
    for set in kit::EqSet::ALL {
        let row = |field: &str| {
            let key = format!("{}1_{field}", set.name());
            spec.params.iter().position(|p| p.key == key)
        };
        let (Some(on), Some(hz), Some(gain)) = (row("on"), row("hz"), row("gain")) else {
            continue;
        };
        for lift in [None, Some(LIFT)] {
            let settings = match lift {
                None => vec![],
                Some(db) => vec![(on, 1.0), (hz, 1000.0), (gain, db)],
            };
            let board = Arc::new(Board::own(1));
            let (shared, mut runner) = seated::<P>(&board, &settings, BLOCK);
            let mut out = [vec![0.0; n], vec![0.0; n]];
            for start in (0..n / BLOCK * BLOCK).step_by(BLOCK) {
                song(&mut runner, &input, start, BLOCK, &[], &mut out);
            }
            let (mut before, mut after) = Default::default();
            let scope = shared.scope();
            assert!(scope.heard_around(set, 8192, &mut before, &mut after));
            let (came, went) = (power(&before), power(&after));
            assert!(came > 1e-3, "{set:?}: nothing was said to go into it");
            let db = 10.0 * (went / came).log10();
            let want = lift.unwrap_or(0.0) as f32;
            assert!(
                (db - want).abs() < 0.1,
                "{set:?}: {db:.2} dB louder coming out, not {want}"
            );
            if lift.is_none() {
                let off = worst(&before[0], &after[0]).max(worst(&before[1], &after[1]));
                assert!(off < 1e-5, "{set:?}: {off} between them with no band on");
            }
        }
    }
}

/// Any plugin can be looked at by another (`kit::look`), and being
/// looked at changes nothing that is heard and allocates nothing. What
/// is seen is what came in, as late as the plugin is, beside what went
/// out, and its settings; and a copy of it given the same sound does
/// what it does.
pub fn looked_at_it_is_what_it_was<P: Plugin>() {
    const BLOCK: usize = 256;
    if P::INFO.audio_out == 0 {
        return;
    }
    let spec = Spec::of::<P>();
    let input: Vec<Vec<f32>> = wide(RATE).into_iter().collect();
    let n = input[0].len().min(kit::look::HELD) / BLOCK * BLOCK;
    let notes = notes::<P>(RATE);
    let board = Arc::new(Board::own(2));
    let (_quiet, mut plain) = seated::<P>(&board, &[], BLOCK);
    let (seen, mut runner) = seated::<P>(&board, &[], BLOCK);
    let keep = Arc::new(Keep::of::<P>());
    let room = Arc::new(kit::look::Room::own());
    seen.scope().looks.open(spec, &keep);
    seen.scope().looks.open_in(room.clone());
    let look = kit::look::Look::into(room);
    let tending = kit::link::tend_looks(&seen);
    let until = std::time::Instant::now() + std::time::Duration::from_secs(5);
    while !look.here() {
        assert!(std::time::Instant::now() < until, "it was never looked at");
        std::thread::sleep(std::time::Duration::from_millis(1));
    }
    let mut heard = [vec![0.0; n], vec![0.0; n]];
    let mut out = [vec![0.0; n], vec![0.0; n]];
    let mut made = 0;
    for start in (0..n).step_by(BLOCK) {
        song(&mut plain, &input, start, BLOCK, &notes, &mut heard);
        made += allocations(|| song(&mut runner, &input, start, BLOCK, &notes, &mut out));
    }
    assert_eq!(made, 0, "allocations or frees while it is looked at");
    assert_eq!(heard, out, "being looked at is heard");

    let of = |ch: usize| ch.min(P::INFO.audio_out as usize - 1);
    let late = look.late() as usize;
    let takes = P::INFO.audio_in as usize;
    let there = look.read(0, n, |i, frame| {
        for ch in 0..2 {
            assert_eq!(frame[2 + ch], out[of(ch)][i], "what went out, frame {i}");
            let came = match i.checked_sub(late) {
                Some(at) if takes > 0 => input[ch.min(takes - 1)][at],
                _ => 0.0,
            };
            assert_eq!(frame[ch], came, "what came in, frame {i}");
        }
    });
    assert!(there, "all of it is there");
    let about = look.about();
    let values = look.values();
    assert_eq!(
        about.settings(),
        spec.params.len(),
        "every setting is told of"
    );
    assert_eq!(values.len(), about.rows.len(), "and each has a value");
    for (row, (param, norm)) in about.rows.iter().zip(spec.params.iter().zip(&values)) {
        assert_eq!(row.text(*norm), param.display(*norm), "{}", param.key);
    }
    drop(tending);
    if takes == 0 {
        return;
    }
    // A copy of it, made as often as it is asked for, is a plugin like
    // any other: it makes numbers, and the same ones each time.
    let trial = kit::look::Trial {
        rate: RATE,
        block: BLOCK,
        rendering: false,
        values,
        parts: keep.parts(),
        sound: std::array::from_fn(|ch| input[ch.min(input.len() - 1)][..n / 4].to_vec()),
    };
    let go_on = std::sync::atomic::AtomicBool::new(false);
    let tried = || (spec.try_out)(&trial, &go_on).expect("nothing stopped it");
    let (one, other) = (tried(), tried());
    assert!(one.sound.iter().flatten().all(|x| x.is_finite()));
    assert_eq!(one.sound, other.sound, "two copies differ");
    assert_eq!(one.late, runner.latency());
}

/// A plugin with a sidechain is worked by one sent to it exactly as by
/// the same sound routed by the host: sample for sample.
pub fn a_sent_sidechain_works_it_as_a_routed_one<P: Plugin>() {
    const BLOCK: usize = 256;
    let spec = Spec::of::<P>();
    let Some(sent) = setting::<P>(kit::send::SENT_KEYS[0]) else {
        assert_eq!(spec.keys, 0, "a sidechain that cannot be sent to");
        return;
    };
    let on: Vec<(usize, f64)> = setting::<P>("key")
        .map(|key| (key, 1.0))
        .into_iter()
        .collect();
    let mut input: Vec<Vec<f32>> = wide(RATE).into_iter().collect();
    input.truncate(P::INFO.audio_in as usize);
    let n = input[0].len() / BLOCK * BLOCK;
    let notes = notes::<P>(RATE);
    let key = [bursts(RATE, n, 100.0), bursts(RATE, n, 3000.0)];
    let mut routed = input.clone();
    for _ in 0..spec.keys {
        for ch in 0..spec.key_in as usize {
            routed.push(match spec.key_in {
                1 => key[0]
                    .iter()
                    .zip(&key[1])
                    .map(|(l, r)| 0.5 * (l + r))
                    .collect(),
                _ => key[ch.min(1)].clone(),
            });
        }
    }
    let board = Arc::new(Board::own(4));
    let sender = board.claim(1).expect("room");
    board.answer_to(sender, 7, Some(&Named::default()), 0);
    let (_a, mut by_host) = seated::<P>(&board, &on, BLOCK);
    let sends = (0..spec.keys as usize).map(|k| (sent + k, 1.0));
    let (taker, mut by_send) = seated::<P>(&board, &[on.clone(), sends.collect()].concat(), BLOCK);
    for k in 0..spec.keys as usize {
        taker.scope().sends.choose(k, 1, &taker.scope().links);
    }
    taker.scope().sends.tend(&taker);
    let mut want = [vec![0.0; n], vec![0.0; n]];
    let mut out = [vec![0.0; n], vec![0.0; n]];
    let mut made = 0;
    for start in (0..n).step_by(BLOCK) {
        let now = key.each_ref().map(|ch| &ch[start..start + BLOCK]);
        board.send(sender, RATE, Some(start as i64), now);
        song(&mut by_host, &routed, start, BLOCK, &notes, &mut want);
        made += allocations(|| song(&mut by_send, &input, start, BLOCK, &notes, &mut out));
    }
    assert_eq!(made, 0, "allocations or frees while it takes");
    assert!(want == out, "a sent sidechain is not what a routed one is");
}

// Puts out its sidechain and nothing else.
struct Keyed;

impl Plugin for Keyed {
    const INFO: &'static Info = &Info {
        name: "Keyed",
        vendor: "kit",
        url: "",
        description: "",
        version: "0.0.0",
        clap_id: "dev.kit.keyed",
        vst3_processor: [1, 2, 3, 5],
        vst3_controller: [5, 6, 7, 9],
        role: Role::Effect,
        audio_in: 2,
        audio_out: 2,
        midi_in: false,
        midi_out: false,
        size: (400, 300),
        min_size: (200, 100),
    };
    const PARAMS: &'static [Param] = &[];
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

/// A plugin with a sidechain is worked by a pulse made for it
/// (`kit::made`) exactly as by the same sound routed by the host, and
/// Hear lets either be heard alike.
pub fn a_pulse_at_the_tempo_works_it_as_a_routed_one<P: Plugin>() {
    const BLOCK: usize = 256;
    let spec = Spec::of::<P>();
    let Some(sent) = setting::<P>(kit::send::SENT_KEYS[0]) else {
        return;
    };
    let pulse = kit::made::all().pulses[3].1[4];
    let input: Vec<Vec<f32>> = wide(RATE).into_iter().collect();
    let n = input[0].len() / BLOCK * BLOCK;
    let board = Arc::new(Board::own(4));
    let choose = |taker: &Shared, k: usize| {
        taker.scope().sends.choose(k, pulse, &taker.scope().links);
    };
    let own = setting::<Keyed>(kit::send::SENT_KEYS[0]).expect("a sidechain");
    let (shared, mut keyed) = seated::<Keyed>(&board, &[(own, 1.0)], BLOCK);
    choose(&shared, 0);
    let mut key = [vec![0.0; n], vec![0.0; n]];
    for start in (0..n).step_by(BLOCK) {
        song(&mut keyed, &input, start, BLOCK, &[], &mut key);
    }
    assert!(key[0].iter().any(|x| *x != 0.0), "no pulse in it");
    let input = &input[..P::INFO.audio_in as usize];
    let keys = (0..spec.keys * spec.key_in).map(|ch| key[ch as usize % 2].clone());
    let routed: Vec<Vec<f32>> = input.iter().cloned().chain(keys).collect();
    let hear = setting::<P>(kit::KEY_HEAR);
    for heard in [None, hear]
        .into_iter()
        .take(1 + usize::from(hear.is_some()))
    {
        let on: Vec<(usize, f64)> = setting::<P>("key")
            .into_iter()
            .chain(heard)
            .map(|index| (index, 1.0))
            .collect();
        let (_a, mut by_host) = seated::<P>(&board, &on, BLOCK);
        let sends = (0..spec.keys as usize).map(|k| (sent + k, 1.0));
        let set = [on.clone(), sends.collect()].concat();
        let (taker, mut by_pulse) = seated::<P>(&board, &set, BLOCK);
        (0..spec.keys as usize).for_each(|k| choose(&taker, k));
        let mut want = [vec![0.0; n], vec![0.0; n]];
        let mut out = [vec![0.0; n], vec![0.0; n]];
        let mut made = 0;
        for start in (0..n).step_by(BLOCK) {
            song(&mut by_host, &routed, start, BLOCK, &[], &mut want);
            made += allocations(|| song(&mut by_pulse, input, start, BLOCK, &[], &mut out));
        }
        assert_eq!(made, 0, "allocations or frees while it is made");
        let what = if heard.is_some() { "heard" } else { "followed" };
        assert!(want == out, "{what}, a pulse is not what a routed one is");
    }
}

/// A plugin with a sidechain told to wait for one that is sent
/// (`kit::send::WAIT_KEY`) says how long, and is worked by it exactly
/// as by a routed one though the host runs the sender second. One at
/// another sample rate works it too, and neither allocates.
pub fn a_sidechain_waited_for_works_it_as_a_routed_one<P: Plugin>() {
    const BLOCK: usize = 256;
    let spec = Spec::of::<P>();
    let (Some(sent), Some(wait)) = (
        setting::<P>(kit::send::SENT_KEYS[0]),
        setting::<P>(kit::send::WAIT_KEY),
    ) else {
        assert_eq!(spec.keys, 0, "a sidechain that cannot be waited for");
        return;
    };
    let on: Vec<(usize, f64)> = setting::<P>("key")
        .map(|key| (key, 1.0))
        .into_iter()
        .collect();
    let mut input: Vec<Vec<f32>> = wide(RATE).into_iter().collect();
    input.truncate(P::INFO.audio_in as usize);
    let n = input[0].len() / BLOCK * BLOCK;
    let key = [bursts(RATE, n, 100.0), bursts(RATE, n, 3000.0)];
    let mut routed = input.clone();
    for _ in 0..spec.keys {
        for ch in 0..spec.key_in as usize {
            routed.push(match spec.key_in {
                1 => key[0]
                    .iter()
                    .zip(&key[1])
                    .map(|(l, r)| 0.5 * (l + r))
                    .collect(),
                _ => key[ch.min(1)].clone(),
            });
        }
    }
    for rate in [RATE, 44_100.0] {
        let board = Arc::new(Board::own(4));
        let sender = board.claim(1).expect("room");
        board.answer_to(sender, 7, Some(&Named::default()), 0);
        board.send(sender, rate, None, [&[], &[]]);
        let (_a, mut by_host) = seated::<P>(&board, &on, BLOCK);
        let sends = (0..spec.keys as usize).map(|k| (sent + k, 1.0));
        let set = [on.clone(), sends.collect(), vec![(wait, 2.0)]].concat();
        let (taker, mut by_send) = seated::<P>(&board, &set, BLOCK);
        for k in 0..spec.keys as usize {
            taker.scope().sends.choose(k, 1, &taker.scope().links);
        }
        taker.scope().sends.tend(&taker);
        by_send.settle();
        let waits = (by_send.latency() - by_host.latency()) as usize;
        assert!(waits >= BLOCK, "it waits {waits} frames, less than a block");
        // The same by a host that brings both that much later: silence,
        // then the song from its start.
        let later: Vec<Vec<f32>> = routed
            .iter()
            .map(|ch| [&vec![0.0; waits][..], &ch[..n.saturating_sub(waits)]].concat())
            .collect();
        let mut want = [vec![0.0; n], vec![0.0; n]];
        let mut out = [vec![0.0; n], vec![0.0; n]];
        let mut made = 0;
        let mut gone = 0;
        for start in (0..n).step_by(BLOCK) {
            let place = start as i64 - waits as i64;
            song_at(&mut by_host, &later, start, place, BLOCK, &[], &mut want);
            made += allocations(|| song(&mut by_send, &input, start, BLOCK, &[], &mut out));
            let until = ((start + BLOCK) as f64 * f64::from(rate / RATE)) as usize;
            let now = key.each_ref().map(|ch| &ch[gone..until.min(n)]);
            board.send(sender, rate, Some(gone as i64), now);
            gone = until;
        }
        assert_eq!(made, 0, "allocations or frees while it waits");
        assert!(out.iter().flatten().all(|x| x.is_finite()));
        if rate == RATE {
            assert!(out == want, "waited for, it is not what a routed one is");
        }
    }
}

/// A plugin with the guard for bass on the sides (`kit::sides_from`)
/// does what it says: with the guard at 200 Hz, a low tone on the left
/// alone comes out of the sides 20 dB down or more and of the middle
/// as loud as it went in, and a high tone is left where it was. The
/// plugin's own work is taken out of it with Mix at nought.
pub fn the_guard_keeps_the_bass_in_the_middle<P: Plugin>() {
    let (Some(guard), Some(mix)) = (setting::<P>(kit::SIDES_FROM), setting::<P>("mix")) else {
        return;
    };
    if P::INFO.audio_in < 2 || P::INFO.audio_out < 2 {
        return;
    }
    let levels = ["output", "gain_in"].into_iter().filter_map(setting::<P>);
    let mut runner = Runner::<P>::new(RATE, 256);
    for (index, plain) in std::iter::once((mix, 0.0))
        .chain(levels.map(|i| (i, 0.0)))
        .chain(std::iter::once((guard, 200.0)))
    {
        runner.params[index] = Spec::of::<P>().params[index].normalized(plain);
    }
    let n = RATE as usize;
    let turn = |hz: f32, i: usize| std::f32::consts::TAU * hz * i as f32 / RATE;
    let left: Vec<f32> = (0..n)
        .map(|i| 0.4 * turn(50.0, i).sin() + 0.2 * turn(3000.0, i).sin())
        .collect();
    let input = vec![left, vec![0.0; n]];
    runner.render(&input, n, 256);
    let out = runner.render(&input, n, 256);
    // How much of a tone at `hz` is in `x`, over its second half.
    let much = |x: &dyn Fn(usize) -> f32, hz: f32| {
        let (re, im) = (n / 2..n).fold((0.0f64, 0.0f64), |(re, im), i| {
            let (sin, cos) = (turn(hz, i) as f64).sin_cos();
            (re + x(i) as f64 * sin, im + x(i) as f64 * cos)
        });
        re.hypot(im) / (n / 4) as f64
    };
    let mid = |i: usize| (out[0][i] + out[1][i]) * 0.5;
    let side = |i: usize| (out[0][i] - out[1][i]) * 0.5;
    // Each half went in at half of what was on the left.
    let (low, high) = (0.2f64, 0.1f64);
    let said = |what: &str, got: f64, want: f64| format!("{what}: {got} for {want}");
    let got = much(&side, 50.0);
    assert!(
        got < low * 0.1,
        "{}",
        said("bass left on the sides", got, 0.0)
    );
    let got = much(&mid, 50.0);
    assert!(
        (got / low - 1.0).abs() < 0.01,
        "{}",
        said("bass in the middle", got, low)
    );
    let got = much(&side, 3000.0);
    assert!(
        (got / high - 1.0).abs() < 0.02,
        "{}",
        said("the top of the sides", got, high)
    );
    let got = much(&mid, 3000.0);
    assert!(
        (got / high - 1.0).abs() < 0.01,
        "{}",
        said("the top of the middle", got, high)
    );
}

/// A plugin with that guard has all its slopes (`kit::sides_slope`)
/// and each falls as fast as it says: an octave under the corner the
/// sides are 14 dB down at the first, 24.6 at the second and 48.2 at the
/// third, the middle
/// is as loud as it went in, and the two halves are turned alike, so
/// nothing leaks from one side to the other but by level. Which slope
/// it starts at is the first: a song from before there were two sounds
/// as it did. The plugin's own work is taken out with Mix at nought; an
/// instrument, which has none, is held to having the setting.
pub fn the_guard_falls_as_fast_as_it_says<P: Plugin>() {
    let Some(guard) = setting::<P>(kit::SIDES_FROM) else {
        return;
    };
    let slope = setting::<P>(kit::SIDES_SLOPE)
        .expect("it has the guard for bass on the sides and not how fast it falls");
    let params = Spec::of::<P>().params;
    assert_eq!(params[slope].default, 0.0, "the slope starts at another");
    let Some(mix) = setting::<P>("mix") else {
        return;
    };
    if P::INFO.audio_in < 2 || P::INFO.audio_out < 2 {
        return;
    }
    let levels = ["output", "gain_in"].into_iter().filter_map(setting::<P>);
    let rest: Vec<usize> = std::iter::once(mix).chain(levels).collect();
    let n = RATE as usize;
    let turn = |i: usize| std::f64::consts::TAU * 100.0 * i as f64 / RATE as f64;
    let input = vec![
        (0..n).map(|i| 0.4 * turn(i).sin() as f32).collect(),
        vec![0.0; n],
    ];
    for (at, want) in [(0.0, -13.98), (1.0, -24.61), (2.0, -48.19)] {
        let mut runner = Runner::<P>::new(RATE, 256);
        for &index in &rest {
            runner.params[index] = params[index].normalized(0.0);
        }
        runner.params[guard] = params[guard].normalized(200.0);
        runner.params[slope] = params[slope].normalized(at);
        runner.render(&input, n, 256);
        let out = runner.render(&input, n, 256);
        // Each half as a point on a circle: how loud, and how turned.
        let point = |sign: f32| {
            let (re, im) = (n / 2..n).fold((0.0f64, 0.0f64), |(re, im), i| {
                let half = ((out[0][i] + sign * out[1][i]) * 0.5) as f64;
                let (sin, cos) = turn(i).sin_cos();
                (re + half * sin, im + half * cos)
            });
            let level = re.hypot(im) / (n / 4) as f64 / 0.2;
            (20.0 * level.log10(), im.atan2(re).to_degrees())
        };
        let (mid, mid_turn) = point(1.0);
        let (side, side_turn) = point(-1.0);
        let said = params[slope].display(params[slope].normalized(at));
        assert!(
            (side - want).abs() < 0.3,
            "at {said} an octave under the guard the sides are at {side:.1} dB, for {want}"
        );
        assert!(mid.abs() < 0.1, "at {said} the middle is at {mid:.2} dB");
        let apart = (mid_turn - side_turn + 540.0).rem_euclid(360.0) - 180.0;
        assert!(
            apart.abs() < 1.0,
            "at {said} the halves are turned {apart:.1} degrees apart"
        );
    }
}

/// A plugin with that guard puts what it takes into the middle where it
/// is asked to (`kit::sides_makeup`), and lets it be heard by itself. A
/// bass on the left alone, and one that is opposite on the two sides,
/// are at all of it as strong over both sides as they came in, with
/// next to nothing left on the sides; at none of it, where it starts,
/// the second is gone. Asked for alone, what is taken is what was on
/// the sides, and nothing of the middle. The plugin's own work is taken
/// out with Mix at nought; an instrument, which has none, is held to
/// having the setting.
pub fn the_guard_gives_back_what_it_takes<P: Plugin>() {
    let Some(guard) = setting::<P>(kit::SIDES_FROM) else {
        return;
    };
    let makeup = setting::<P>(kit::SIDES_MAKEUP)
        .expect("it has the guard for bass on the sides and no makeup for what it takes");
    let params = Spec::of::<P>().params;
    assert_eq!(params[makeup].default, 0.0, "the makeup starts at some");
    let Some(mix) = setting::<P>("mix") else {
        return;
    };
    if P::INFO.audio_in < 2 || P::INFO.audio_out < 2 {
        return;
    }
    let levels = ["output", "gain_in"].into_iter().filter_map(setting::<P>);
    let rest: Vec<usize> = std::iter::once(mix).chain(levels).collect();
    let n = RATE as usize;
    // The power of the middle and of the sides over the second half.
    let powers = |x: &[Vec<f32>]| {
        [1.0, -1.0].map(|sign| {
            let half = |i: usize| ((x[0][i] + sign * x[1][i]) * 0.5) as f64;
            (n / 2..n).map(|i| half(i).powi(2)).sum::<f64>()
        })
    };
    let run = |(left, right): (f32, f32), amount: f64, alone: bool| {
        let low = |i: usize| 0.4 * (std::f32::consts::TAU * 40.0 * i as f32 / RATE).sin();
        let input = [left, right].map(|by| (0..n).map(|i| by * low(i)).collect::<Vec<f32>>());
        let mut runner = Runner::<P>::new(RATE, 256);
        let scope = std::sync::Arc::new(kit::Scope::default());
        runner.watch(scope.clone());
        for &index in &rest {
            runner.params[index] = params[index].normalized(0.0);
        }
        runner.params[guard] = params[guard].normalized(200.0);
        runner.params[makeup] = params[makeup].normalized(amount);
        let mut once = || {
            // An editor asks again every second.
            scope.hear(if alone { kit::HEARS_GUARD << 8 | 1 } else { 0 });
            runner.render(&input, n, 256)
        };
        once();
        let ([mid_in, side_in], [mid, side]) = (powers(&input), powers(&once()));
        let db = |x: f64| 10.0 * (x / (mid_in + side_in)).max(1e-12).log10();
        [db(mid + side), db(mid), db(side)]
    };
    for (stand, named) in [((1.0, 0.0), "on the left"), ((0.7, -0.7), "opposite")] {
        let [both, _, side] = run(stand, 100.0, false);
        assert!(
            both.abs() < 0.5,
            "a bass {named} is {both:.1} dB from what it was with all of it made up"
        );
        assert!(
            side < -20.0,
            "a bass {named} is still at {side:.1} dB on the sides"
        );
    }
    let [both, ..] = run((0.7, -0.7), 0.0, false);
    assert!(
        both < -20.0,
        "with none made up what was taken is there: {both:.1} dB"
    );
    let [_, mid, side] = run((1.0, 0.0), 0.0, true);
    assert!(
        (side + 3.01).abs() < 0.5 && mid < -60.0,
        "what is taken, heard alone: the sides at {side:.1} dB and the middle at {mid:.1}"
    );
}

/// A plugin with that guard can take part of the bass and not all of it
/// (`kit::sides_taken`), and can have its corner past 300 Hz
/// (`kit::sides_higher`). Each starts where a song from before it was:
/// all of it, and nowhere higher. At half of it an octave under the
/// corner the sides are 4.4 dB down and no more; asked for 2 kHz they are
/// 14 dB down at 1 kHz; and both ways the middle is as loud as it went in
/// and the halves are turned alike. A render at its best does the higher
/// one with no turn of phase as well, and is later for it.
/// The plugin's own work is taken out with Mix at nought; one that has no
/// Mix is held to having the settings.
pub fn the_guard_takes_as_much_and_goes_as_high_as_it_is_asked_to<P: Plugin>() {
    let Some(guard) = setting::<P>(kit::SIDES_FROM) else {
        return;
    };
    let taken = setting::<P>(kit::SIDES_TAKEN)
        .expect("it has the guard for bass on the sides and not how much it takes");
    let higher = setting::<P>(kit::SIDES_HIGHER)
        .expect("it has the guard for bass on the sides and it cannot go over 300 Hz");
    let params = Spec::of::<P>().params;
    assert_eq!(params[taken].default, 100.0, "the guard starts taking less");
    assert_eq!(params[higher].default, 0.0, "the guard starts higher");
    let Some(mix) = setting::<P>("mix") else {
        return;
    };
    if P::INFO.audio_in < 2 || P::INFO.audio_out < 2 {
        return;
    }
    let levels = ["output", "gain_in"].into_iter().filter_map(setting::<P>);
    let rest: Vec<usize> = std::iter::once(mix).chain(levels).collect();
    let start = |corner: (f64, f64), share: f64, rendering: bool| {
        let mut runner = Runner::<P>::new(RATE, 256);
        runner.set_rendering(rendering);
        for &index in &rest {
            runner.params[index] = params[index].normalized(0.0);
        }
        runner.params[guard] = params[guard].normalized(corner.0);
        runner.params[higher] = params[higher].normalized(corner.1);
        runner.params[taken] = params[taken].normalized(share);
        runner.settle();
        runner
    };
    let n = RATE as usize;
    // At half the corner: where it is, how much is taken, and how far
    // down the sides are to be.
    for (corner, share, hz, want) in [
        ((200.0, 0.0), 50.0, 100.0, -4.44),
        ((0.0, 2000.0), 100.0, 1000.0, -13.98),
        ((300.0, 2000.0), 50.0, 1000.0, -4.44),
    ] {
        let turn = |i: usize| std::f64::consts::TAU * hz * i as f64 / RATE as f64;
        let input = vec![
            (0..n).map(|i| 0.4 * turn(i).sin() as f32).collect(),
            vec![0.0; n],
        ];
        let mut runner = start(corner, share, false);
        runner.render(&input, n, 256);
        let out = runner.render(&input, n, 256);
        let point = |sign: f32| {
            let (re, im) = (n / 2..n).fold((0.0f64, 0.0f64), |(re, im), i| {
                let half = ((out[0][i] + sign * out[1][i]) * 0.5) as f64;
                let (sin, cos) = turn(i).sin_cos();
                (re + half * sin, im + half * cos)
            });
            let level = re.hypot(im) / (n / 4) as f64 / 0.2;
            (20.0 * level.log10(), im.atan2(re).to_degrees())
        };
        let ((mid, mid_turn), (side, side_turn)) = (point(1.0), point(-1.0));
        let said = format!("{share}% taken under {} Hz", corner.0.max(corner.1));
        assert!(
            (side - want).abs() < 0.3,
            "{said}: an octave under it the sides are at {side:.1} dB, for {want}"
        );
        assert!(mid.abs() < 0.1, "{said}: the middle is at {mid:.2} dB");
        let apart = (mid_turn - side_turn + 540.0).rem_euclid(360.0) - 180.0;
        assert!(
            apart.abs() < 1.0,
            "{said}: the halves are turned {apart:.1} degrees apart"
        );
    }
    if setting::<P>("render").is_some() {
        let late = |hz: f64| start((0.0, hz), 100.0, true).latency();
        assert!(
            late(600.0) > late(0.0),
            "rendering at its best a guard over 300 Hz is done as it plays"
        );
    }
}

/// A plugin with that guard lets an editor see what goes into it
/// (`Block::guarded`), so that what it takes can be drawn: a bass on the
/// left alone is half on the sides there, whatever is left of it going
/// out. With the guard off, and in a render, nothing is kept.
pub fn what_the_guard_takes_can_be_seen<P: Plugin>() {
    let Some(guard) = setting::<P>(kit::SIDES_FROM) else {
        return;
    };
    if P::INFO.audio_in < 2 || P::INFO.audio_out < 2 {
        return;
    }
    let params = Spec::of::<P>().params;
    let n = RATE as usize;
    let low = |i: usize| 0.4 * (std::f32::consts::TAU * 40.0 * i as f32 / RATE).sin();
    let input = [(0..n).map(low).collect::<Vec<f32>>(), vec![0.0; n]];
    let seen = |hz: f64| {
        let mut runner = Runner::<P>::new(RATE, 256);
        let scope = std::sync::Arc::new(kit::Scope::default());
        runner.watch(scope.clone());
        for index in ["mix", "output", "gain_in"]
            .into_iter()
            .filter_map(setting::<P>)
        {
            runner.params[index] = params[index].normalized(0.0);
        }
        runner.params[guard] = params[guard].normalized(hz);
        runner.render(&input, n, 256);
        let (mut mid, mut side) = (Vec::new(), Vec::new());
        scope.guarded.read(&mut mid, &mut side);
        let power = |x: &[f32]| x.iter().map(|v| (*v as f64).powi(2)).sum::<f64>();
        (scope.guarded.written(), power(&mid), power(&side))
    };
    let (written, mid, side) = seen(200.0);
    assert!(
        written >= n as u64 / 2,
        "what goes into the guard is not seen: MidSide::watch is given nothing"
    );
    let share = side / (mid + side).max(1e-12);
    assert!(
        (share - 0.5).abs() < 0.05,
        "a bass on the left is seen going into the guard with {share:.2} of it on the sides"
    );
    assert_eq!(seen(0.0).0, 0, "something is kept with the guard off");
}

/// A plugin that bends the sound between filters (`kit::oversampling`)
/// has the soonest ones as well (`kit::filters`), off as it opens. With
/// them it tells the host it is 30 samples sooner or more, or for an
/// instrument, whose sound begins between the filters and goes through
/// half of them, 15 sooner and no more than 10 late. It asks to be
/// started again when they are chosen, and is no sooner in a render,
/// which has the time. And it is as late as it says: with nothing of it
/// in the Mix what comes out is what went in, late by that, sample for
/// sample, and as it opens it is as loud as with the others.
pub fn the_least_delay_is_told_and_the_sound_stays_in_line<P: Plugin>() {
    if setting::<P>("oversampling").is_none() {
        return;
    }
    let filters = setting::<P>(kit::FILTERS)
        .expect("it bends the sound and has no way to do it with the least delay");
    let params = Spec::of::<P>().params;
    assert_eq!(
        params[filters].default, 0.0,
        "it opens with the least delay"
    );
    let start = |soon: f64, rendering: bool| {
        let mut runner = Runner::<P>::new(RATE, 256);
        runner.set_rendering(rendering);
        runner.params[filters] = params[filters].normalized(soon);
        runner.settle();
        runner
    };
    let late = |soon: f64, rendering: bool| start(soon, rendering).latency();
    let (sooner, most) = match P::INFO.audio_in {
        0 => (15, 10),
        _ => (30, u32::MAX),
    };
    assert!(
        late(1.0, false) + sooner <= late(0.0, false) && late(1.0, false) <= most,
        "with the least delay it is {} samples late for {}",
        late(1.0, false),
        late(0.0, false)
    );
    assert_eq!(late(1.0, true), late(0.0, true), "a render is not as late");
    let mut settings: Vec<f64> = params.iter().map(|p| p.default_norm()).collect();
    let before = P::latency_key(&settings);
    settings[filters] = params[filters].normalized(1.0);
    assert_ne!(
        before,
        P::latency_key(&settings),
        "the host never hears of it"
    );

    let Some(mix) = setting::<P>("mix") else {
        return;
    };
    if P::INFO.audio_in < 2 || P::INFO.audio_out < 2 {
        return;
    }
    let input = wide(RATE);
    let n = input[0].len();
    let dry = {
        let mut runner = start(1.0, false);
        let levels = ["output", "gain_in"].into_iter().filter_map(setting::<P>);
        for index in std::iter::once(mix).chain(levels) {
            runner.params[index] = params[index].normalized(0.0);
        }
        for (index, plain) in past_the_mix::<P>() {
            runner.params[index] = params[index].normalized(plain);
        }
        runner.settle();
        let late = runner.latency() as usize;
        let out = runner.render(&input, n, 256);
        (0..2)
            .flat_map(|ch| (n / 2..n).map(move |i| (ch, i)))
            .fold(0.0f32, |off, (ch, i)| {
                off.max((out[ch][i] - input[ch][i - late]).abs())
            })
    };
    assert!(
        dry < 1e-6,
        "with no Mix it is not as late as it says: off by {dry}"
    );
    let loud = |soon: f64| {
        let mut runner = start(soon, false);
        runner.render(&input, n, 256);
        let out = runner.render(&input, n, 256);
        let power: f64 = out
            .iter()
            .take(2)
            .flatten()
            .map(|x| (*x as f64).powi(2))
            .sum();
        10.0 * power.max(1e-12).log10()
    };
    let off = loud(1.0) - loud(0.0);
    assert!(
        off.abs() < 0.2,
        "with the least delay it is {off:.2} dB louder"
    );
}

/// Loaded through each format's own front door, it describes itself as
/// its spec does and its state survives a save and a load; and what
/// comes out of each is what comes out of the plugin itself.
pub fn loads_in_every_format<P: Plugin>() {
    kit_vst3::testing::conforms::<P>();
    kit_clap::testing::conforms::<P>();

    let audio = signals::sung(RATE);
    let frames = RATE as usize / 2;
    let input = vec![audio[..frames].to_vec()];
    let want = Runner::<P>::new(RATE, 256).render(&input, frames, 256);
    let vst3 = kit_vst3::testing::Host::load::<P>(RATE, 256).render(&input, frames, 256);
    let clap = kit_clap::testing::Host::load::<P>(RATE, 256).render(&input, frames, 256);
    assert!(
        vst3 == want,
        "the VST3 sounds different from the plugin itself"
    );
    assert!(
        clap == want,
        "the CLAP sounds different from the plugin itself"
    );
}

// The library cargo built of `package` for these tests of it.
fn library_of(package: &str) -> std::path::PathBuf {
    kit::built::library(package, &kit_hold::file_of(package))
}

// A plugin run directly, by the host of tests for one format or the
// other.
pub(crate) trait Direct {
    fn latency(&self) -> u32;
    fn input(&mut self, ch: usize) -> &mut [f32];
    fn send(&mut self, midi: Event);
    fn set(&mut self, id: u32, value: f64);
    fn block(&mut self, frames: usize);
    fn output(&self, ch: usize) -> &[f32];
}

macro_rules! direct {
    ($host:ty, $send:expr) => {
        impl Direct for $host {
            fn latency(&self) -> u32 {
                <$host>::latency(self)
            }
            fn input(&mut self, ch: usize) -> &mut [f32] {
                <$host>::input(self, ch)
            }
            fn send(&mut self, midi: Event) {
                $send(self, midi);
            }
            fn set(&mut self, id: u32, value: f64) {
                <$host>::set(self, id, value);
            }
            fn block(&mut self, frames: usize) {
                <$host>::block(self, frames);
            }
            fn output(&self, ch: usize) -> &[f32] {
                <$host>::output(self, ch)
            }
        }
    };
}

direct!(
    kit_clap::testing::Host,
    |host: &mut kit_clap::testing::Host, midi| { kit_clap::testing::Host::send(host, midi) }
);
// Notes go to a VST3 one way and all else that is played another.
direct!(
    kit_vst3::testing::Host,
    |host: &mut kit_vst3::testing::Host, midi: Event| match midi.data[0] & 0xF0 {
        0x80..=0xA0 => kit_vst3::testing::Host::send(host, midi),
        _ => _ = host.play(midi),
    }
);

/// Opened from the file that ships and held by another, as Kit Chain
/// does, it plays what it plays when it is run directly, to the last
/// bit: at its defaults, with every setting of its own moved while it
/// plays, and as one that was opened with what that one saved. In
/// each format, since a chain may hold either.
pub fn held_from_its_own_file_it_is_what_it_is_run_directly<P: Plugin>(package: &str) {
    const BLOCK: usize = 256;
    held_as_it_is::<P, _>(
        package,
        kit_hold::Format::Clap,
        P::INFO.clap_id,
        kit_clap::testing::Host::load::<P>(RATE, BLOCK),
        BLOCK,
    );
    let [a, b, c, d] = P::INFO.vst3_processor;
    held_as_it_is::<P, _>(
        package,
        kit_hold::Format::Vst3,
        &format!("{a:08X}{b:08X}{c:08X}{d:08X}"),
        kit_vst3::testing::Host::load::<P>(RATE, BLOCK),
        BLOCK,
    );
}

fn held_as_it_is<P: Plugin, D: Direct>(
    package: &str,
    format: kit_hold::Format,
    id: &str,
    mut direct: D,
    block: usize,
) {
    let as_a = format.name();
    let library = kit_hold::Library::open_as(&library_of(package), format);
    let library = library.unwrap_or_else(|e| panic!("{as_a}: {e}"));
    assert!(library.alone(), "it can be told to keep to itself");
    let this = library.plugins().iter().find(|one| one.id == id);
    let this = this.expect("its library lists it");
    assert_eq!(
        [&*this.name, &*this.version],
        [P::INFO.name, P::INFO.version]
    );

    let spec = Spec::of::<P>();
    let mut held = library.make(id).unwrap_or_else(|e| panic!("{as_a}: {e}"));
    // A VST3 has its meters among its settings, and what stands in for
    // the controllers.
    let settings = held.settings();
    let own = settings.iter().filter(|one| !one.shows && !one.hidden);
    assert_eq!(own.count(), spec.params.len(), "{as_a}");
    let mut runs = held.start(RATE as f64, block).expect("it starts");
    assert_eq!(held.latency(), direct.latency(), "{as_a}");

    let sung = signals::sung(RATE);
    let sung = &sung[..block * 200];
    let notes = notes::<P>(RATE);
    let (ins, outs) = held.channels();
    let same = |runs: &mut kit_hold::Runs, direct: &mut D, when: &str| {
        for (at, sound) in sung.chunks(block).enumerate() {
            for ch in 0..ins {
                runs.input(ch).copy_from_slice(sound);
                direct.input(ch).copy_from_slice(sound);
            }
            let start = (at * block) as u32;
            for e in notes
                .iter()
                .filter(|e| e.offset / block as u32 == at as u32)
            {
                let offset = e.offset - start;
                direct.send(Event { offset, ..*e });
                runs.midi(e.data, offset);
            }
            direct.block(block);
            assert!(runs.block(block, None), "it plays");
            for ch in 0..outs {
                let pairs = runs.output(ch).iter().zip(direct.output(ch));
                let parts = pairs.clone().position(|(a, b)| a.to_bits() != b.to_bits());
                assert_eq!(parts, None, "{as_a}, {when}, block {at}, channel {ch}");
            }
        }
    };
    same(&mut runs, &mut direct, "at its defaults");

    // Its own, and not the kit's after them: those send, and what is
    // sent waits on another thread.
    let mut moved = Vec::new();
    for (k, p) in P::PARAMS.iter().enumerate() {
        let norm = 0.15 + 0.7 * (k as f64 * 0.37).fract();
        let played = held.to_play(p.id, p.plain(norm));
        // The CLAP's host turns it into the plugin's units itself.
        let told = match format {
            kit_hold::Format::Clap => norm,
            kit_hold::Format::Vst3 => played,
        };
        direct.set(p.id, told);
        runs.set(p.id, played, 0);
        moved.push((p, p.plain(norm)));
    }
    same(&mut runs, &mut direct, "with its settings moved");

    for (p, plain) in moved {
        let is = held.value(p.id).expect("it has it");
        // Through the plugin's 0 to 1 and out again, the last bit may
        // be rounded: a CLAP is held, to that bit, to what the kit's
        // own way there and back gives.
        let back = p.plain(p.normalized(plain));
        let lost = (back - plain).abs();
        assert!(
            lost <= 1e-12 * plain.abs().max(1.0),
            "{}: {lost} lost",
            p.key
        );
        let plain = match format {
            kit_hold::Format::Clap => back,
            kit_hold::Format::Vst3 => plain,
        };
        // A VST3's goes there and back as a number from 0 to 1.
        let room = match format {
            kit_hold::Format::Clap => 0.0,
            kit_hold::Format::Vst3 => 1e-6 * plain.abs().max(1.0),
        };
        let near = (is - plain).abs() <= room;
        assert!(near, "{as_a}, {}: {is} and not {plain}", p.key);
    }
    // One and then the other, as a project is closed and opened: two
    // at once would each have to go by a name of its own.
    let saved = held.save().expect("it saves");
    drop((runs, held));
    let another = library.make(id).expect("another");
    another.open(&saved).expect("it opens with what was saved");
    assert_eq!(another.save().expect("and saves it"), saved);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_tail_is_held_to_the_sound_or_the_notes_whichever_it_is_fed() {
        let said = |audio_in, midi_in| Info {
            audio_in,
            midi_in,
            ..*Keyed::INFO
        };
        // What the sound costs, what it costs idle, and the most.
        for (what, info, loud, idle, most) in [
            ("an effect", said(2, false), 0.01, 0.001, 0.03),
            (
                "an effect that takes notes",
                said(2, true),
                0.01,
                0.001,
                0.03,
            ),
            (
                "an instrument by its idling",
                said(0, true),
                0.01,
                0.001,
                0.006,
            ),
            (
                "an instrument by its notes",
                said(0, true),
                0.01,
                0.009,
                0.01,
            ),
            ("next to nothing", said(2, false), 0.0001, 0.0001, 0.002),
        ] {
            let got = most_of_a_tail(&info, loud, || idle);
            assert!((got - most).abs() < 1e-12, "{what}: {got}");
        }
    }
}
