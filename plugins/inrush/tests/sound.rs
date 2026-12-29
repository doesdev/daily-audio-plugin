//! What Inrush itself promises: written before the code that keeps
//! each promise.

use inrush::{
    FILL, INRUSH, Inrush, KEYS, KEYS_AT, LOOSE, MEMORY, OFFSETS, OWN, RELEASE, RENDER, RING,
    SETTLE, SPAN, SWINGS, TOUCH, drawn, magnetised, offset_at_switch, stretch, swing_of,
};
use kit::{Event, Keep, Param, Plugin, Runner, Transport};
use kit_sound::{STARTERS, Sound};
use std::f64::consts::TAU;
use std::sync::Arc;

#[global_allocator]
static COUNTING: kit_test::Counting = kit_test::Counting;

const RATE: f32 = 48_000.0;
const BLOCK: usize = 256;
// A2, 110 Hz; A3, 220 Hz.
const A2: u8 = 45;
const A3: u8 = 57;
const ON: u8 = 0x90;
const OFF: u8 = 0x80;

fn hz_of(key: u8) -> f32 {
    440.0 * 2f32.powf((key as f32 - 69.0) / 12.0)
}

fn with(settings: &[(usize, f64)]) -> Runner<Inrush> {
    let mut runner = Runner::<Inrush>::new(RATE, BLOCK);
    for &(index, plain) in settings {
        let p: &Param = &Inrush::PARAMS[index];
        runner.params[index] = p.normalized(plain);
    }
    runner
}

// Plays `notes` (seconds, MIDI message) for `seconds` on `runner`: the
// left side, and the meters after each block.
fn play_on(
    runner: &mut Runner<Inrush>,
    notes: &[(f32, [u8; 3])],
    seconds: f32,
) -> (Vec<f32>, Vec<Vec<f64>>) {
    let frames = (seconds * RATE) as usize;
    let (mut left, mut meters) = (Vec::new(), Vec::new());
    let mut start = 0;
    while start < frames {
        let n = (frames - start).min(BLOCK);
        for &(at, data) in notes {
            let offset = (at * RATE) as usize;
            if (start..start + n).contains(&offset) {
                runner.push(Event {
                    offset: (offset - start) as u32,
                    data,
                });
            }
        }
        let out = runner.render(&[], n, n);
        left.extend_from_slice(&out[0]);
        meters.push(runner.meters().to_vec());
        start += n;
    }
    (left, meters)
}

fn play(
    settings: &[(usize, f64)],
    notes: &[(f32, [u8; 3])],
    seconds: f32,
) -> (Vec<f32>, Vec<Vec<f64>>) {
    play_on(&mut with(settings), notes, seconds)
}

fn held(settings: &[(usize, f64)], key: u8, velocity: u8, seconds: f32) -> Vec<f32> {
    play(settings, &[(0.0, [ON, key, velocity])], seconds).0
}

fn rms(x: &[f32]) -> f32 {
    (x.iter().map(|s| s * s).sum::<f32>() / x.len().max(1) as f32).sqrt()
}

fn during(x: &[f32], from: f32, to: f32) -> &[f32] {
    &x[(from * RATE) as usize..(to * RATE) as usize]
}

// How loud `x` is at `hz`: the amplitude of that one sine in it.
fn at_hz(x: &[f32], hz: f32) -> f32 {
    let w = 2.0 * std::f64::consts::PI * hz as f64 / RATE as f64;
    let (mut re, mut im) = (0.0f64, 0.0f64);
    for (i, &s) in x.iter().enumerate() {
        let t = w * i as f64;
        re += s as f64 * t.cos();
        im += s as f64 * t.sin();
    }
    (2.0 * (re * re + im * im).sqrt() / x.len() as f64) as f32
}

// How much of a note held at `key` is an octave under it, against how
// much is at its key, between `from` and `to` seconds.
fn growl(x: &[f32], key: u8, from: f32, to: f32) -> f32 {
    let part = during(x, from, to);
    at_hz(part, hz_of(key) * 0.5) / at_hz(part, hz_of(key)).max(1e-9)
}

// What a note held long has settled to, as a share of each harmonic
// of its key against the key itself.
fn harmonics(x: &[f32], key: u8, from: f32, to: f32) -> Vec<f32> {
    let part = during(x, from, to);
    let first = at_hz(part, hz_of(key));
    (2..=6)
        .map(|k| at_hz(part, hz_of(key) * k as f32) / first)
        .collect()
}

#[test]
fn the_core_stretches_by_the_square_of_how_magnetised_it_is() {
    let cases = [(0.0, 0.0), (0.3, 0.09), (-0.3, 0.09), (0.5, 0.25)];
    for (flux, want) in cases {
        let got = stretch(flux);
        assert!((got - want).abs() < 0.01, "at {flux}: {got}");
    }
    // Past full it stretches hardly further.
    assert!(stretch(3.0) < 1.0 && stretch(3.0) > 0.95);
    assert!(magnetised(-3.0) > -1.0 && magnetised(-3.0) < -0.95);
}

#[test]
fn a_full_core_draws_far_more_current_than_an_empty_one() {
    assert!((drawn(0.2) - 0.2).abs() < 0.01, "{}", drawn(0.2));
    assert!(drawn(2.0) > 10.0 * 2.0, "{}", drawn(2.0));
    assert!(drawn(-2.0) < -20.0);
}

#[test]
fn switched_on_at_the_worst_moment_the_flux_starts_a_whole_swing_off_centre() {
    let cases = [
        (0.6, 1.0, 0.0, 0.6),
        (0.6, 0.0, 0.0, 0.0),
        (0.6, 0.5, 0.0, 0.3),
        (0.6, 1.0, 0.4, 1.0),
        (0.6, 1.0, -0.4, 0.2),
    ];
    for (swing, inrush, kept, want) in cases {
        let got = offset_at_switch(swing, inrush, kept);
        assert!((got - want).abs() < 1e-9, "{swing} {inrush} {kept}: {got}");
    }
}

#[test]
fn touch_sets_how_far_velocity_moves_the_swing() {
    let cases = [
        (0.6, 0.0, 0.1, 0.6),
        (0.6, 0.0, 1.0, 0.6),
        (0.6, 1.0, 1.0, 0.6),
        (0.6, 1.0, 0.0, 0.06),
        (1.0, 0.5, 0.0, 0.55),
    ];
    for (fill, touch, velocity, want) in cases {
        let got = swing_of(fill, touch, velocity);
        assert!(
            (got - want).abs() < 1e-9,
            "{fill} {touch} {velocity}: {got}"
        );
    }
}

#[test]
fn a_held_note_settles_onto_its_key() {
    let out = held(&[], A3, 100, 2.5);
    let part = during(&out, 1.5, 2.5);
    let on_key = at_hz(part, hz_of(A3));
    let under = at_hz(part, hz_of(A3) * 0.5);

    assert!(on_key > 0.01, "the note is too quiet: {on_key}");
    assert!(under < on_key * 0.05, "{under} under against {on_key}");
}

#[test]
fn switched_on_at_the_worst_moment_it_starts_with_a_growl_an_octave_under() {
    let settings = [(INRUSH, 100.0), (MEMORY, 0.0), (SETTLE, 400.0)];
    let out = held(&settings, A2, 110, 2.5);
    let start = growl(&out, A2, 0.0, 0.15);
    let end = growl(&out, A2, 1.5, 2.5);

    assert!(start > 1.0, "the growl at the start is only {start}");
    assert!(end < 0.05, "and it is still there at the end: {end}");
}

#[test]
fn switched_on_at_the_peak_it_starts_with_no_growl() {
    let settings = [(INRUSH, 0.0), (MEMORY, 0.0)];
    let out = held(&settings, A2, 110, 0.5);
    let start = growl(&out, A2, 0.0, 0.15);

    assert!(start < 0.1, "a growl of {start} with no inrush");
}

#[test]
fn the_growl_lasts_as_long_as_settle() {
    let growl_after = |settle: f64| {
        let settings = [(INRUSH, 100.0), (MEMORY, 0.0), (SETTLE, settle)];
        growl(&held(&settings, A2, 110, 1.0), A2, 0.5, 0.8)
    };
    let (short, long) = (growl_after(60.0), growl_after(3000.0));

    assert!(
        long > 0.5,
        "a long Settle has let go by half a second: {long}"
    );
    assert!(short < long * 0.1, "{short} short against {long} long");
}

#[test]
fn played_harder_a_note_is_louder_and_buzzier() {
    let settings = [(FILL, 100.0), (TOUCH, 100.0), (LOOSE, 0.0)];
    let soft = held(&settings, A2, 30, 2.0);
    let hard = held(&settings, A2, 127, 2.0);
    let (quiet, loud) = (rms(during(&soft, 1.0, 2.0)), rms(during(&hard, 1.0, 2.0)));
    let buzz = |x: &[f32]| harmonics(x, A2, 1.0, 2.0)[1..].iter().sum::<f32>();

    assert!(loud > quiet * 4.0, "{quiet} soft, {loud} hard");
    assert!(
        buzz(&hard) > buzz(&soft) * 3.0,
        "the upper harmonics: {} soft, {} hard",
        buzz(&soft),
        buzz(&hard)
    );
}

#[test]
fn with_no_touch_every_note_runs_at_fill() {
    let settings = [(TOUCH, 0.0)];
    let soft = rms(during(&held(&settings, A3, 20, 1.5), 1.0, 1.5));
    let hard = rms(during(&held(&settings, A3, 127, 1.5), 1.0, 1.5));

    assert!((soft / hard - 1.0).abs() < 0.01, "{soft} soft, {hard} hard");
}

// The growl of the second of two notes on one key, the first let go
// after `first_ms`.
fn second_growl(memory: f64, first_ms: f32) -> f32 {
    let settings = [
        (INRUSH, 50.0),
        (MEMORY, memory),
        (SETTLE, 200.0),
        (RELEASE, 20.0),
    ];
    let first = first_ms / 1000.0;
    let notes = [
        (0.0, [ON, A2, 110]),
        (first, [OFF, A2, 0]),
        (first + 0.3, [ON, A2, 110]),
    ];
    let (out, _) = play(&settings, &notes, first + 0.45);
    growl(&out, A2, first + 0.3, first + 0.45)
}

#[test]
fn with_no_memory_a_key_starts_the_same_however_it_was_left() {
    let growls: Vec<f32> = [700.0, 704.5, 709.0]
        .map(|ms| second_growl(0.0, ms))
        .to_vec();
    let (least, most) = (
        growls.iter().cloned().fold(f32::MAX, f32::min),
        growls.iter().cloned().fold(0.0f32, f32::max),
    );

    assert!(most - least < most * 0.02, "{growls:?}");
}

#[test]
fn with_memory_a_key_starts_by_how_its_last_note_was_cut_off() {
    // Cut off at the top of a swing of A2's drive and half a swing
    // later, at its foot: the core left one way and then the other.
    let swing = 1000.0 / (hz_of(A2) * 0.5);
    let top = swing * 38.25;
    let one = second_growl(100.0, top);
    let other = second_growl(100.0, top + swing * 0.5);
    let (less, more) = (one.min(other), one.max(other));

    assert!(more > less * 1.5, "{one} one way, {other} the other");
}

#[test]
fn loose_plates_rattle_above_the_hum() {
    let top = |loose: f64| {
        let settings = [(LOOSE, loose), (FILL, 100.0)];
        let out = held(&settings, A2, 127, 1.0);
        let high = high_passed(during(&out, 0.0, 1.0), 6000.0);
        rms(&high)
    };
    let (tight, rattling) = (top(0.0), top(100.0));

    assert!(rattling > tight * 2.0, "{tight} tight, {rattling} loose");
}

#[test]
fn a_released_key_falls_silent() {
    let settings = [(RELEASE, 100.0)];
    let notes = [(0.0, [ON, A3, 100]), (0.5, [OFF, A3, 0])];
    let (out, _) = play(&settings, &notes, 1.5);
    let sounding = rms(during(&out, 0.3, 0.5));
    let after = rms(during(&out, 1.0, 1.5));

    assert!(after < sounding * 1e-3, "{sounding} held, {after} after");
}

#[test]
fn eight_hard_notes_at_once_stay_under_full_scale() {
    // The core as full as it runs, the rest where it starts.
    let settings = [(FILL, 100.0)];
    let notes: Vec<(f32, [u8; 3])> = [33u8, 40, 45, 52, 57, 64, 69, 76]
        .iter()
        .map(|&key| (0.0, [ON, key, 127]))
        .collect();
    let (out, _) = play(&settings, &notes, 1.0);
    let peak = out.iter().fold(0.0f32, |m, s| m.max(s.abs()));

    assert!(peak < 1.0, "peak {peak}");
    assert!(peak > 0.1, "and it sounds: {peak}");
}

#[test]
fn the_meters_show_each_note_off_centre_and_drifting_back() {
    let settings = [
        (INRUSH, 100.0),
        (MEMORY, 0.0),
        (SETTLE, 300.0),
        (FILL, 60.0),
    ];
    let (_, meters) = play(&settings, &[(0.0, [ON, A2, 127])], 2.0);
    let first = meters
        .iter()
        .position(|m| m[KEYS_AT] > 0.0)
        .expect("a key shown");
    let offset = |m: &Vec<f64>| (m[OFFSETS] - 0.5) * 2.0 * SPAN;
    let early = offset(&meters[first]);
    let late = offset(&meters[meters.len() - 1]);

    assert!(
        (meters[first][KEYS_AT] - A2 as f64 / KEYS).abs() < 1e-9,
        "the key: {}",
        meters[first][KEYS_AT]
    );
    assert!(early > 0.3, "it starts off centre: {early}");
    assert!(late.abs() < 0.05, "and drifts back: {late}");
    let swing = meters[meters.len() - 1][SWINGS] * SPAN;
    assert!((swing - 0.6).abs() < 0.01, "it swings Fill: {swing}");
}

#[test]
fn a_render_at_best_takes_the_full_path_and_as_playing_is_what_is_heard() {
    let render = |rendering: bool, render: f64| {
        let mut runner = with(&[(RENDER, render), (FILL, 100.0)]);
        runner.set_rendering(rendering);
        play_on(&mut runner, &[(0.0, [ON, A2, 127])], 0.5).0
    };
    let heard = render(false, 0.0);
    let as_playing = render(true, 1.0);
    let best = render(true, 0.0);

    assert!(
        heard == as_playing,
        "a render at As playing is not what is heard"
    );
    assert!(heard != best, "a render at Best is what is heard");
}

// A plain high-pass of two poles, twice: what is under `hz` is gone.
fn high_passed(x: &[f32], hz: f32) -> Vec<f32> {
    let w = 2.0 * std::f32::consts::PI * hz / RATE;
    let (c, s) = (w.cos(), w.sin());
    let alpha = s / (2.0 * std::f32::consts::FRAC_1_SQRT_2);
    let a0 = 1.0 + alpha;
    let b = [(1.0 + c) / 2.0 / a0, -(1.0 + c) / a0, (1.0 + c) / 2.0 / a0];
    let a = [-2.0 * c / a0, (1.0 - alpha) / a0];
    let once = |x: &[f32]| {
        let (mut x1, mut x2, mut y1, mut y2) = (0.0f32, 0.0, 0.0, 0.0);
        x.iter()
            .map(|&x0| {
                let y0 = b[0] * x0 + b[1] * x1 + b[2] * x2 - a[0] * y1 - a[1] * y2;
                (x2, x1, y2, y1) = (x1, x0, y1, y0);
                y0
            })
            .collect::<Vec<f32>>()
    };
    once(&once(x))
}

// Inrush holding `sound`, struck in place of nothing: Own is on unless
// `settings` say otherwise.
fn holding(settings: &[(usize, f64)], sound: &Sound) -> Runner<Inrush> {
    let mut runner = with(&[&[(OWN, 1.0)], settings].concat());
    let keep = Arc::new(Keep::of::<Inrush>());
    keep.load(sound.parts());
    runner.keep(keep);
    runner
}

fn strike(settings: &[(usize, f64)], sound: &Sound, key: u8, seconds: f32) -> Vec<f32> {
    let notes = [(0.0, [ON, key, 127])];
    play_on(&mut holding(settings, sound), &notes, seconds).0
}

// Overtones that no hum has: on the note, and at 2.7 and 5.3 times it.
fn odd() -> Sound {
    let tones = [(220.0, 0.5, 1.2), (594.0, 0.4, 1.2), (1166.0, 0.3, 0.6)];
    let made: Vec<f64> = (0..72_000)
        .map(|i| i as f64 / kit_sound::RATE)
        .map(|t| {
            let one = |&(hz, tall, rings): &(f64, f64, f64)| {
                tall * (TAU * hz * t).sin() * (-6.9078 * t / rings).exp()
            };
            tones.iter().map(one).sum()
        })
        .collect();
    Sound::new("odd", &made).expect("a sound")
}

const FAR: f32 = 594.0 / 220.0;

#[test]
fn a_sound_changes_nothing_until_own_is_on_and_own_nothing_without_one() {
    let as_it_was = held(&[], A2, 110, 0.6);
    let notes = [(0.0, [ON, A2, 110])];
    let off = play_on(&mut holding(&[(OWN, 0.0)], &odd()), &notes, 0.6).0;
    let none = held(&[(OWN, 1.0)], A2, 110, 0.6);

    assert!(off == as_it_was, "a sound that is not on is heard");
    assert!(none == as_it_was, "Own with no sound is heard");
}

#[test]
fn switched_on_a_key_rings_the_sound_at_its_own_pitch() {
    for key in [A2, A3, 69] {
        let far = hz_of(key) * FAR;
        let with_none = at_hz(during(&held(&[], key, 127, 0.4), 0.05, 0.35), far);
        let rung = at_hz(during(&strike(&[], &odd(), key, 0.4), 0.05, 0.35), far);

        assert!(rung > 0.01, "key {key}: {rung}");
        assert!(rung > 10.0 * with_none, "key {key}: {rung}, {with_none}");
    }
}

#[test]
fn the_further_off_centre_a_key_is_switched_on_the_harder_it_strikes() {
    let rung = |inrush: f64| {
        let set = [(INRUSH, inrush), (MEMORY, 0.0)];
        at_hz(
            during(&strike(&set, &odd(), A3, 0.4), 0.05, 0.35),
            hz_of(A3) * FAR,
        )
    };
    let (none, half, whole) = (rung(0.0), rung(50.0), rung(100.0));

    assert!(none < 0.02 * whole, "at the peak it is not struck: {none}");
    assert!(half > 0.3 * whole && half < 0.7 * whole, "{half}, {whole}");
}

#[test]
fn with_memory_a_key_strikes_by_how_its_last_note_was_cut_off() {
    // Cut off at the top of a swing, and half a swing on from there.
    let second = |first_ms: f32| {
        let set = [
            (MEMORY, 100.0),
            (INRUSH, 40.0),
            (RELEASE, 5.0),
            (TOUCH, 0.0),
        ];
        let off = first_ms / 1000.0;
        let notes = [
            (0.0, [ON, A3, 100]),
            (off, [OFF, A3, 0]),
            (off + 0.3, [ON, A3, 100]),
        ];
        let x = play_on(&mut holding(&set, &odd()), &notes, off + 0.7).0;
        at_hz(during(&x, off + 0.35, off + 0.65), hz_of(A3) * FAR)
    };
    let swing = 1000.0 / 110.0;
    let (one, other) = (second(swing * 38.25), second(swing * 38.75));
    let (less, more) = (one.min(other), one.max(other));

    assert!(more > 1.5 * less, "{one} one way, {other} the other");
}

#[test]
fn a_struck_key_settles_onto_its_hum() {
    let x = strike(&[(SETTLE, 200.0)], &odd(), A3, 4.0);
    let late = during(&x, 3.5, 4.0);
    let (hum, far) = (at_hz(late, hz_of(A3)), at_hz(late, hz_of(A3) * FAR));

    assert!(hum > 3e-3, "the hum goes on: {hum}");
    assert!(far < 0.01 * hum, "and the sound is gone: {far}");
}

// How loud `x` is at `hz`, faded in and out so that what is beside it
// is not read as it.
fn faded(x: &[f32], hz: f32) -> f32 {
    let turn = std::f32::consts::TAU / x.len() as f32;
    let fade = |(i, s): (usize, &f32)| s * (1.0 - (turn * i as f32).cos());
    at_hz(&x.iter().enumerate().map(fade).collect::<Vec<_>>(), hz)
}

#[test]
fn ring_is_how_long_a_sound_rings_against_how_long_it_did() {
    // How far the far overtone falls in half a second. It rang 1.2 s.
    let fell = |ring: f64| {
        // With the hum taken out, which is louder than what is left.
        let x = high_passed(&strike(&[(RING, ring)], &odd(), A3, 1.0), 450.0);
        let at = |from| faded(during(&x, from, from + 0.1), hz_of(A3) * FAR);
        20.0 * (at(0.1) / at(0.6)).log10()
    };
    for (ring, want) in [(100.0, 25.0), (50.0, 50.0), (400.0, 6.25)] {
        let got = fell(ring);
        assert!((got / want - 1.0).abs() < 0.02, "at {ring}%: {got} dB");
    }
}

#[test]
fn let_go_a_sound_dies_within_release() {
    let set = [(RELEASE, 100.0), (RING, 400.0)];
    let notes = [(0.0, [ON, A3, 100]), (0.5, [OFF, A3, 0])];
    let x = play_on(&mut holding(&set, &odd()), &notes, 1.5).0;
    let (sounding, after) = (rms(during(&x, 0.3, 0.5)), rms(during(&x, 0.9, 1.5)));

    assert!(after < 1e-3 * sounding, "{sounding} held, {after} after");
}

#[test]
fn loose_plates_rattle_on_a_sound_as_on_a_hum() {
    let top = |loose: f64| {
        let x = strike(&[(LOOSE, loose), (FILL, 100.0)], &odd(), A2, 1.0);
        rms(&high_passed(&x, 6000.0))
    };
    let (tight, rattling) = (top(0.0), top(100.0));

    assert!(rattling > 2.0 * tight, "{tight} tight, {rattling} loose");
}

#[test]
fn eight_hard_notes_of_any_sound_are_no_taller_than_the_iron_alone() {
    let keys = [33u8, 40, 45, 52, 57, 64, 69, 76];
    let notes = keys.map(|key| (0.0, [ON, key, 127]));
    let tall = |mut runner: Runner<Inrush>| {
        let x = play_on(&mut runner, &notes, 1.0).0;
        x.iter().fold(0.0f32, |m, s| m.max(s.abs()))
    };
    // Plates as loose as they go throw themselves about: the same eight
    // keys struck half a millisecond apart in 32 ways came out anywhere
    // over 1.4 dB with none, and over 2 dB with a sound, whose tallest is
    // within 0.2 dB of the iron's. So one strike is given 1 dB there.
    for (loose, room) in [(0.0, 1.0), (20.0, 1.0), (100.0, 1.122)] {
        let set = [(FILL, 100.0), (INRUSH, 100.0), (LOOSE, loose)];
        let none = tall(with(&set));
        for one in &STARTERS {
            let peak = tall(holding(&set, &one.sound()));
            println!("{}, loose {loose}: {peak}, with none {none}", one.name);

            assert!(
                peak > 0.1 && peak <= room * none,
                "{}, {loose}: {peak}",
                one.name
            );
        }
    }
}

#[test]
fn every_sound_is_about_as_loud_as_a_key_with_none() {
    // As it is struck: wood is gone in a tenth of a second.
    let none = rms(&held(&[], A3, 100, 0.05));
    for one in &STARTERS {
        let notes = [(0.0, [ON, A3, 100])];
        let x = play_on(&mut holding(&[], &one.sound()), &notes, 0.05).0;
        let by = 20.0 * (rms(&x) / none).log10();
        println!("{}: {by:.1} dB", one.name);

        assert!(by.abs() < 7.0, "{}: {by} dB", one.name);
    }
}

#[test]
fn a_note_rings_on_as_struck_when_its_sound_is_taken_out() {
    let of = |taken: bool| {
        let keep = Arc::new(Keep::of::<Inrush>());
        keep.load(odd().parts());
        let mut runner = with(&[(OWN, 1.0)]);
        runner.keep(keep.clone());
        let again = [(0.0, [ON, A3, 100])];
        play_on(&mut runner, &again, 0.3);
        if taken {
            keep.remove(kit_sound::PART);
        }
        let on = play_on(&mut runner, &[], 0.3).0;
        (on, play_on(&mut runner, &again, 0.3).0)
    };
    let (kept, taken) = (of(false), of(true));

    assert!(rms(&kept.0) > 1e-3);
    assert!(kept.0 == taken.0, "it rings on");
    assert!(kept.1 != taken.1, "the next key has no sound");
}

#[test]
fn a_sound_struck_allocates_nothing() {
    let mut runner = holding(&[], &STARTERS[1].sound());
    let mut left = 0;
    let made = kit_test::allocations(|| {
        for block in 0..200u32 {
            if block % 20 == 0 {
                let data = [ON, 40 + block as u8 / 4, 100];
                runner.push(Event { offset: 3, data });
            }
            runner.run(
                BLOCK,
                Transport::default(),
                |_, _, into| into.fill(0.0),
                |_, _, from| left += from.len(),
                |_| {},
            );
        }
    });

    assert!(left > 0);
    assert_eq!(made, 0, "allocations or frees");
}
