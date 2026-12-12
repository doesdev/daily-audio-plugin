//! What Kindling itself promises: written before the code that keeps
//! each promise.

use kindling::{
    COOL, DARK, EDGE, HEATER, HEATS_AT, KEYS_AT, Kindling, PLATE, REGEN, RENDER, SHOWN_HEAT,
    SUPPLY, TOUCH, WARM, drive, edge_heat, emission, heated_to,
};
use kit::{Event, Param, Plugin, Runner};

const RATE: f32 = 48_000.0;
const BLOCK: usize = 256;
// A3, 220 Hz, and a chord about it.
const A3: u8 = 57;
const CHORD: [u8; 4] = [57, 61, 64, 69];
const ON: u8 = 0x90;
const OFF: u8 = 0x80;

fn hz_of(key: u8) -> f32 {
    440.0 * 2f32.powf((key as f32 - 69.0) / 12.0)
}

fn with(settings: &[(usize, f64)]) -> Runner<Kindling> {
    let mut runner = Runner::<Kindling>::new(RATE, BLOCK);
    for &(index, plain) in settings {
        let p: &Param = &Kindling::PARAMS[index];
        runner.params[index] = p.normalized(plain);
    }
    runner
}

// Plays `notes` (seconds, MIDI message) for `seconds`: both sides, and
// the meters after each block.
fn play_on(
    runner: &mut Runner<Kindling>,
    notes: &[(f32, [u8; 3])],
    seconds: f32,
) -> (Vec<f32>, Vec<f32>, Vec<Vec<f64>>) {
    let frames = (seconds * RATE) as usize;
    let (mut left, mut right, mut meters) = (Vec::new(), Vec::new(), Vec::new());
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
        right.extend_from_slice(&out[1]);
        meters.push(runner.meters().to_vec());
        start += n;
    }
    (left, right, meters)
}

fn play(settings: &[(usize, f64)], notes: &[(f32, [u8; 3])], seconds: f32) -> Vec<f32> {
    play_on(&mut with(settings), notes, seconds).0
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

// How much of a note on `key` lies in its third and fifth harmonics
// against its first, between two times: how flat its tops are.
fn third(x: &[f32], key: u8, from: f32, to: f32) -> f32 {
    let x = during(x, from, to);
    let hz = hz_of(key);
    (at_hz(x, 3.0 * hz) + at_hz(x, 5.0 * hz)) / at_hz(x, hz).max(1e-12)
}

// The first time, in seconds, a 20 ms stretch of `x` from `after` on
// reaches `part` of how loud it is over its last half second.
fn reaches(x: &[f32], after: f32, part: f32) -> f32 {
    let end = x.len() as f32 / RATE;
    let last = rms(during(x, end - 0.5, end));
    let step = 0.005;
    let mut t = after;
    while t + 0.02 < end {
        if rms(during(x, t, t + 0.02)) >= part * last {
            return t;
        }
        t += step;
    }
    end
}

#[test]
fn a_cathode_emits_nothing_cold_and_one_at_its_heat() {
    let cases = [
        (0.0, 0.0),
        (DARK, 0.0),
        (1.0, 1.0),
        (0.65, 0.5f64.powf(1.5)),
    ];
    for (heat, want) in cases {
        let got = emission(heat);
        assert!((got - want).abs() < 1e-9, "at {heat}: {got}");
    }
    assert!(emission(1.2) > 1.0, "hotter than its heat it emits more");
}

#[test]
fn at_the_edge_heat_the_drive_is_one() {
    for gain in [1.2, 1.7, 2.5, 3.0] {
        let heat = edge_heat(gain);
        assert!((drive(gain, heat) - 1.0).abs() < 1e-9, "{gain}: {heat}");
        assert!(heat > DARK && heat < 1.0, "{gain}: {heat}");
    }
    assert!(
        edge_heat(1.0).is_infinite(),
        "a loop at the edge never holds"
    );
}

#[test]
fn a_softer_key_and_more_keys_held_heat_less() {
    assert_eq!(heated_to(1.0, 0.5, 1.0, 0, 0.5), 1.0);
    assert!(heated_to(1.0, 1.0, 0.2, 0, 0.0) < heated_to(1.0, 1.0, 1.0, 0, 0.0));
    assert_eq!(
        heated_to(1.0, 0.0, 0.2, 0, 0.0),
        1.0,
        "no touch, no difference"
    );
    assert!(heated_to(1.0, 0.5, 1.0, 3, 1.0) < 0.7 + 1e-9);
    assert_eq!(heated_to(1.0, 0.5, 1.0, 3, 0.0), 1.0, "no sag on no supply");
}

#[test]
fn a_cold_key_answers_with_a_ping_and_then_waits_for_its_heat() {
    let out = play(&[], &[(0.0, [ON, A3, 110])], 3.0);
    let ping = rms(during(&out, 0.0, 0.03));
    let waiting = rms(during(&out, 0.2, 0.3));
    let warm = rms(during(&out, 2.5, 3.0));

    assert!(ping > 3.0 * waiting, "ping {ping}, then {waiting}");
    assert!(warm > 10.0 * waiting, "warm {warm}, waiting {waiting}");
}

#[test]
fn a_longer_warm_brings_the_note_up_later() {
    let quick = reaches(
        &play(&[(WARM, 0.3)], &[(0.0, [ON, A3, 110])], 4.0),
        0.1,
        0.5,
    );
    let slow = reaches(
        &play(&[(WARM, 1.2)], &[(0.0, [ON, A3, 110])], 6.0),
        0.1,
        0.5,
    );

    assert!(slow > 2.5 * quick, "slow {slow} s, quick {quick} s");
}

#[test]
fn a_key_played_again_soon_speaks_at_once() {
    let notes = [
        (0.0, [ON, A3, 110]),
        (2.0, [OFF, A3, 0]),
        (2.3, [ON, A3, 110]),
    ];
    let out = play(&[], &notes, 3.0);
    let cold = rms(during(&out, 0.15, 0.25));
    let again = rms(during(&out, 2.45, 2.55));

    assert!(again > 10.0 * cold, "again {again}, cold {cold}");
}

#[test]
fn a_key_left_long_enough_is_cold_again() {
    let notes = [
        (0.0, [ON, A3, 110]),
        (2.0, [OFF, A3, 0]),
        (7.0, [ON, A3, 110]),
        (9.0, [OFF, A3, 0]),
    ];
    let out = play(&[(COOL, 0.3)], &notes, 9.0);
    let first = reaches(&out[..(2.0 * RATE) as usize], 0.1, 0.5);
    let second = reaches(&out[(7.0 * RATE) as usize..], 0.1, 0.5);

    assert!(
        (second - first).abs() < 0.05,
        "first up in {first} s, again in {second} s"
    );
}

#[test]
fn a_note_lingers_while_its_cathode_cools() {
    let lingering = |cool: f64| {
        let notes = [(0.0, [ON, A3, 110]), (2.0, [OFF, A3, 0])];
        let out = play(&[(COOL, cool)], &notes, 3.0);
        rms(during(&out, 2.5, 2.6))
    };
    let (long, short) = (lingering(8.0), lingering(0.2));

    assert!(long > 10.0 * short, "long {long}, short {short}");
}

#[test]
fn a_note_comes_up_starved_and_opens_out_round() {
    let out = play(&[(WARM, 1.5)], &[(0.0, [ON, A3, 127])], 8.0);
    // Where it is first a third as loud as it will be, and at its heat.
    let first = reaches(&out, 0.1, 0.3);
    let starved = third(&out, A3, first, first + 0.1);
    let round = third(&out, A3, 7.0, 7.5);

    assert!(starved > 1.5 * round, "coming up {starved}, warm {round}");
}

#[test]
fn a_chord_on_a_sagging_supply_warms_slower() {
    let chord = |supply: f64| {
        let notes: Vec<(f32, [u8; 3])> = CHORD.iter().map(|&k| (0.0, [ON, k, 110])).collect();
        reaches(&play(&[(SUPPLY, supply)], &notes, 5.0), 0.1, 0.5)
    };
    let alone = reaches(
        &play(&[(SUPPLY, 100.0)], &[(0.0, [ON, A3, 110])], 5.0),
        0.1,
        0.5,
    );
    let (sagging, steady) = (chord(100.0), chord(0.0));

    assert!(
        sagging > 1.3 * steady,
        "sagging {sagging} s, steady {steady} s"
    );
    assert!(
        (steady - alone).abs() < 0.3 * alone,
        "on a stiff supply a chord comes up as one key does: {steady} against {alone}"
    );
}

#[test]
fn a_softer_key_held_stays_thinner() {
    let held = |velocity: u8| {
        let out = play(&[(TOUCH, 100.0)], &[(0.0, [ON, A3, velocity])], 4.0);
        third(&out, A3, 3.0, 3.5)
    };
    let (soft, hard) = (held(45), held(127));

    assert!(soft > 1.3 * hard, "soft {soft}, hard {hard}");
}

#[test]
fn a_heater_run_low_keeps_the_note_starved() {
    let held = |heater: f64| {
        let out = play(&[(HEATER, heater)], &[(0.0, [ON, A3, 110])], 4.0);
        (third(&out, A3, 3.0, 3.5), rms(during(&out, 3.0, 3.5)))
    };
    let (low, low_level) = held(70.0);
    let (full, full_level) = held(100.0);

    assert!(low > 1.3 * full, "at 70% {low}, at 100% {full}");
    assert!(
        low_level > 0.0 && low_level < full_level,
        "{low_level} {full_level}"
    );
}

#[test]
fn the_plate_is_where_the_starving_is_heard() {
    let held = |plate: f64| {
        let out = play(
            &[(PLATE, plate), (HEATER, 75.0)],
            &[(0.0, [ON, A3, 110])],
            4.0,
        );
        third(&out, A3, 3.0, 3.5)
    };

    assert!(
        held(100.0) > 2.0 * held(0.0),
        "{} {}",
        held(100.0),
        held(0.0)
    );
}

#[test]
fn more_regeneration_holds_a_note_up_at_a_cooler_heat() {
    let at = |regen: f64| {
        let notes = [(0.0, [ON, A3, 110]), (2.0, [OFF, A3, 0])];
        let out = play(&[(REGEN, regen), (COOL, 2.0)], &notes, 4.5);
        rms(during(&out, 3.8, 3.9))
    };

    assert!(at(280.0) > 10.0 * at(130.0), "{} {}", at(280.0), at(130.0));
}

#[test]
fn both_sides_are_the_one_valve() {
    let (left, right, _) = play_on(&mut with(&[]), &[(0.0, [ON, A3, 110])], 1.0);
    assert!(left == right);
}

#[test]
fn eight_hard_notes_held_hot_stay_under_full_scale() {
    let settings = [(HEATER, 130.0), (REGEN, 300.0), (WARM, 0.05), (SUPPLY, 0.0)];
    let notes: Vec<(f32, [u8; 3])> = [33u8, 40, 45, 52, 57, 64, 69, 76]
        .iter()
        .map(|&key| (0.0, [ON, key, 127]))
        .collect();
    let out = play(&settings, &notes, 2.0);
    let peak = out.iter().fold(0.0f32, |m, s| m.max(s.abs()));

    assert!(peak < 1.0, "peak {peak}");
    assert!(peak > 0.1, "and it sounds: {peak}");
}

#[test]
fn the_meters_show_each_key_its_heat_and_the_edge() {
    let (_, _, meters) = play_on(&mut with(&[]), &[(0.0, [ON, A3, 127])], 3.0);
    let first = meters
        .iter()
        .position(|m| m[KEYS_AT] > 0.0)
        .expect("a key shown");
    let last = &meters[meters.len() - 1];

    assert!((meters[first][KEYS_AT] - A3 as f64 / 128.0).abs() < 1e-9);
    assert!(meters[first][HEATS_AT] < 0.05, "it starts cold");
    let heat = last[HEATS_AT] * SHOWN_HEAT;
    assert!((heat - 1.0).abs() < 0.02, "and comes to its heat: {heat}");
    let edge = last[EDGE] * SHOWN_HEAT;
    assert!(edge > DARK && edge < 1.0, "the edge {edge}");
}

#[test]
fn a_render_at_best_takes_the_full_path_and_as_playing_is_what_is_heard() {
    let render = |rendering: bool, render: f64| {
        let mut runner = with(&[(RENDER, render), (HEATER, 120.0), (REGEN, 280.0)]);
        runner.set_rendering(rendering);
        play_on(&mut runner, &[(0.0, [ON, A3, 127])], 1.0).0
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
