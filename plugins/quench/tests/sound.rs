//! What Quench itself promises: written before the code that keeps
//! each promise.

use kit::{Event, Param, Plugin, Runner};
use quench::{
    CHARGE, LEAK, LISTEN, OUTPUT, OVERSAMPLING, Quench, REFERENCE_HZ, REGEN, RELEASE, RING, SPREAD,
    Shape, TIE, TOUCH, TUBE_STAGE, foreseen, settles,
};

const RATE: f32 = 48_000.0;
const BLOCK: usize = 256;
// The key `REFERENCE_HZ` is: A3.
const A3: u8 = 57;

// A runner with each named setting at a value in its own terms.
fn with(settings: &[(usize, f64)]) -> Runner<Quench> {
    let mut runner = Runner::<Quench>::new(RATE, BLOCK);
    for &(index, plain) in settings {
        let p: &Param = &Quench::PARAMS[index];
        runner.params[index] = p.normalized(plain);
    }
    runner
}

// Plays `notes` (seconds, MIDI message) for `seconds`; left and right.
fn play(settings: &[(usize, f64)], notes: &[(f32, [u8; 3])], seconds: f32) -> (Vec<f32>, Vec<f32>) {
    let mut runner = with(settings);
    let frames = (seconds * RATE) as usize;
    let (mut left, mut right) = (Vec::new(), Vec::new());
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
        start += n;
    }
    (left, right)
}

// One note held for the whole of `seconds`, at `velocity`.
fn note(settings: &[(usize, f64)], key: u8, velocity: u8, seconds: f32) -> (Vec<f32>, Vec<f32>) {
    play(settings, &[(0.0, [0x90, key, velocity])], seconds)
}

fn mid_side(left: &[f32], right: &[f32]) -> (Vec<f32>, Vec<f32>) {
    left.iter()
        .zip(right)
        .map(|(l, r)| (0.5 * (l + r), 0.5 * (l - r)))
        .unzip()
}

fn rms(x: &[f32]) -> f32 {
    (x.iter().map(|s| s * s).sum::<f32>() / x.len().max(1) as f32).sqrt()
}

// The level of `x` between two times, in seconds.
fn during(x: &[f32], from: f32, to: f32) -> f32 {
    rms(&x[(from * RATE) as usize..(to * RATE) as usize])
}

// The level of `x` every 5 ms between two times: its envelope.
fn envelope(x: &[f32], from: f32, to: f32) -> Vec<f32> {
    x[(from * RATE) as usize..(to * RATE) as usize]
        .chunks((RATE * 0.005) as usize)
        .map(|c| c.iter().fold(0.0f32, |m, s| m.max(s.abs())))
        .collect()
}

// How many times a second the envelope between two times builds up
// past half its most after falling under it, and how far it falls,
// as the least over the most: a steady note builds none and falls
// hardly at all.
fn quenching(x: &[f32], from: f32, to: f32) -> (f32, f32) {
    let env = envelope(x, from, to);
    let most = env.iter().copied().fold(0.0, f32::max);
    let least = env.iter().copied().fold(f32::INFINITY, f32::min);
    let builds = env
        .windows(2)
        .filter(|w| w[0] <= 0.5 * most && w[1] > 0.5 * most)
        .count();
    (builds as f32 / (to - from), least / most.max(1e-12))
}

// The pitch of `x` between two times, from the rising crossings of
// zero, each placed between its two samples.
fn pitch(x: &[f32], from: f32, to: f32) -> f32 {
    let piece = &x[(from * RATE) as usize..(to * RATE) as usize];
    let crossings: Vec<f32> = piece
        .windows(2)
        .enumerate()
        .filter(|(_, w)| w[0] <= 0.0 && w[1] > 0.0)
        .map(|(i, w)| i as f32 + w[0] / (w[0] - w[1]))
        .collect();
    let (first, last) = (crossings[0], crossings[crossings.len() - 1]);
    RATE * (crossings.len() - 1) as f32 / (last - first)
}

fn cents(hz: f32, want: f32) -> f32 {
    1200.0 * (hz / want).log2()
}

// Steady: past the edge, and a leak too short to quench.
const STEADY: &[(usize, f64)] = &[(REGEN, 180.0), (LEAK, 4.0), (CHARGE, 2.0), (RING, 40.0)];

#[test]
fn under_the_edge_a_note_is_struck_and_dies_away() {
    let (left, _) = note(&[(REGEN, 70.0), (RING, 40.0)], A3, 100, 1.0);
    let (early, late) = (during(&left, 0.0, 0.05), during(&left, 0.5, 1.0));

    assert!(early > 1e-3, "struck, it sounds: {early}");
    assert!(late < early * 1e-3, "and dies away: {early} then {late}");
}

#[test]
fn past_the_edge_with_a_short_leak_a_note_holds_itself_up() {
    let (left, _) = note(STEADY, A3, 100, 3.0);
    let (builds, falls) = quenching(&left, 1.0, 3.0);

    assert!(during(&left, 2.0, 3.0) > 0.05, "it still sounds");
    assert_eq!(builds, 0.0, "it never quenches");
    assert!(falls > 0.8, "and it holds its level: {falls}");
}

#[test]
fn with_a_long_leak_a_note_quenches_and_builds_again() {
    let (left, _) = note(&[], A3, 100, 3.0);
    let (builds, falls) = quenching(&left, 1.0, 3.0);

    assert!(builds >= 3.0, "it builds again {builds} times a second");
    assert!(falls < 0.05, "falling nearly silent between: {falls}");
}

#[test]
fn the_longer_the_leak_the_slower_it_quenches() {
    let rate = |leak: f64| quenching(&note(&[(LEAK, leak)], A3, 100, 4.0).0, 1.0, 4.0).0;
    let (short, long) = (rate(90.0), rate(300.0));

    assert!(long > 0.0, "quenching at both");
    assert!(
        short > long * 2.0,
        "{short} a second at 90 ms, {long} at 300"
    );
}

#[test]
fn it_plays_in_tune_up_and_down_the_keys() {
    for key in [33u8, 45, 57, 69, 81, 93] {
        let want = 440.0 * 2f32.powf((key as f32 - 69.0) / 12.0);
        let (left, _) = note(STEADY, key, 100, 1.5);
        let off = cents(pitch(&left, 1.0, 1.5), want);

        assert!(off.abs() < 5.0, "key {key}: {off:.1} cents off");
    }
}

#[test]
fn played_harder_with_touch_it_quenches_sooner() {
    let settings = [(TOUCH, 100.0), (REGEN, 200.0)];
    let rate = |velocity: u8| quenching(&note(&settings, A3, velocity, 4.0).0, 1.0, 4.0).0;
    let (soft, hard) = (rate(30), rate(127));

    assert!(hard > soft * 1.2, "{soft} a second soft, {hard} hard");
}

#[test]
fn without_touch_velocity_only_sets_the_level() {
    let settings = [(TOUCH, 0.0)];
    let rate = |velocity: u8| quenching(&note(&settings, A3, velocity, 4.0).0, 1.0, 4.0).0;
    let (soft, hard) = (rate(30), rate(127));

    assert!(
        (hard - soft).abs() <= 0.5,
        "{soft} a second soft, {hard} hard"
    );
}

#[test]
fn the_sound_quenches_as_often_as_the_picture_says() {
    for (leak, regen) in [
        (90.0, 340.0),
        (150.0, 340.0),
        (300.0, 260.0),
        (800.0, 340.0),
    ] {
        let shape = Shape {
            regen: regen / 100.0,
            leak_ms: leak,
            charge_ms: 2.0,
            ring_ms: 15.0,
            bias: 0.0,
            grid: 0.0,
            stage: 2,
        };
        let (foreseen_rate, _) = settles(&foreseen(&shape, 0.05));
        // Untied and unspread, each side is the note alone.
        let settings = [(LEAK, leak), (REGEN, regen), (TOUCH, 0.0), (SPREAD, 0.0)];
        let (heard, _) = quenching(&note(&settings, A3, 100, 5.0).0, 1.0, 5.0);
        let off = heard / foreseen_rate as f32;

        assert!(
            (0.75..1.33).contains(&off),
            "leak {leak}: {heard} a second heard, {foreseen_rate} foreseen"
        );
    }
}

#[test]
fn foreseen_steadies_where_the_leak_is_short_and_quenches_where_it_is_long() {
    let shape = |leak_ms: f64| Shape {
        regen: 3.4,
        leak_ms,
        charge_ms: 2.0,
        ring_ms: 15.0,
        bias: 0.0,
        grid: 0.0,
        stage: 2,
    };
    let (steady, steady_falls) = settles(&foreseen(&shape(4.0), 0.05));
    let (quenching, quench_falls) = settles(&foreseen(&shape(150.0), 0.05));

    assert_eq!(steady, 0.0);
    assert!(steady_falls > 0.9, "{steady_falls}");
    assert!(quenching > 2.0, "{quenching}");
    assert!(quench_falls < 0.01, "{quench_falls}");
}

#[test]
fn foreseen_gives_the_numbers_the_page_is_held_to() {
    // The same numbers are in ui/test.js, against ui/foreseen.js.
    let shape = Shape {
        regen: 3.4,
        leak_ms: 150.0,
        charge_ms: 2.0,
        ring_ms: 15.0,
        bias: 0.0,
        grid: 0.0,
        stage: 2,
    };
    let points = foreseen(&shape, 0.05);
    let at = |ms: f64| points[(ms / quench::FORESEEN_EVERY_MS) as usize];
    let want = [
        (10.0, 1.082052, 1.445700),
        (100.0, 0.000200, 1.269331),
        (500.0, 0.218663, 1.986254),
    ];
    for (ms, swing, charge) in want {
        let (a, b) = at(ms);
        assert!((a - swing).abs() < 1e-4, "{ms} ms: swing {a}, want {swing}");
        assert!(
            (b - charge).abs() < 1e-4,
            "{ms} ms: charge {b}, want {charge}"
        );
    }
    let (rate, falls) = settles(&points);
    assert_eq!(rate, 6.5);
    assert!(falls < 1e-3, "{falls}");
}

#[test]
fn tied_the_two_sides_quench_as_one() {
    let settings = [(TIE, 100.0), (SPREAD, 100.0), (TOUCH, 0.0)];
    let (left, right) = note(&settings, A3, 100, 3.0);
    let (mid, side) = mid_side(&left, &right);

    assert!(
        during(&side, 1.0, 3.0) < during(&mid, 1.0, 3.0) * 0.05,
        "one capacitor: the pulse stays in the middle"
    );
}

#[test]
fn untied_and_spread_the_pulses_walk_between_the_sides() {
    let settings = [(TIE, 0.0), (SPREAD, 100.0), (TOUCH, 0.0)];
    let (left, right) = note(&settings, A3, 100, 4.0);
    let (mid, side) = mid_side(&left, &right);
    let (l_rate, _) = quenching(&left, 1.0, 4.0);
    let (r_rate, _) = quenching(&right, 1.0, 4.0);

    assert!(
        l_rate > r_rate * 1.15,
        "left {l_rate}, right {r_rate} a second"
    );
    assert!(
        during(&side, 1.0, 4.0) > during(&mid, 1.0, 4.0) * 0.3,
        "two clocks: the sides carry the difference"
    );
}

#[test]
fn unspread_and_untied_the_two_sides_are_the_same_note() {
    let settings = [(TIE, 0.0), (SPREAD, 0.0)];
    let (left, right) = note(&settings, A3, 100, 1.0);
    let (mid, side) = mid_side(&left, &right);

    // Only the two sides' hiss differs.
    assert!(during(&side, 0.0, 1.0) < during(&mid, 0.0, 1.0) * 0.05);
}

#[test]
fn letting_go_the_note_rings_out_and_ends() {
    let notes = [(0.0, [0x90, A3, 100]), (1.0, [0x80, A3, 0])];
    let (left, _) = play(&[(RELEASE, 0.1)], &notes, 2.0);

    assert!(during(&left, 0.5, 1.0) > 0.01, "sounding while held");
    assert!(during(&left, 1.6, 2.0) < 1e-5, "and gone soon after");
}

#[test]
fn it_quenches_alike_at_every_rate() {
    let rate = |oversampling: f64| {
        let settings = [(OVERSAMPLING, oversampling)];
        quenching(&note(&settings, A3, 100, 4.0).0, 1.0, 4.0).0
    };
    // Off, then four times.
    let (plain, four) = (rate(1.0), rate(3.0));

    assert!(plain > 0.0);
    assert!(
        (four / plain - 1.0).abs() < 0.2,
        "{plain} plain, {four} at 4x"
    );
}

#[test]
fn every_stage_can_quench() {
    for stage in [0.0, 1.0, 2.0] {
        let (left, _) = note(&[(TUBE_STAGE, stage)], A3, 100, 3.0);
        let (builds, falls) = quenching(&left, 1.0, 3.0);

        assert!(
            builds >= 2.0 && falls < 0.1,
            "stage {stage}: {builds}, {falls}"
        );
    }
}

#[test]
fn each_half_can_be_heard_alone() {
    let settings = [(TIE, 0.0), (SPREAD, 100.0)];
    let (left, right) = note(
        &[settings.as_slice(), &[(LISTEN, 2.0)]].concat(),
        A3,
        100,
        2.0,
    );
    let (mid, side) = mid_side(&left, &right);

    assert!(during(&mid, 0.5, 2.0) < 1e-6, "the sides alone: no middle");
    assert!(during(&side, 0.5, 2.0) > 1e-3, "and the sides are there");
}

#[test]
fn the_output_trim_sets_the_level() {
    let (loud, _) = note(&[(OUTPUT, 0.0)], A3, 100, 1.0);
    let (quiet, _) = note(&[(OUTPUT, -12.0)], A3, 100, 1.0);
    // After the trim has eased to where it was set.
    let ratio = during(&quiet, 0.2, 1.0) / during(&loud, 0.2, 1.0);

    assert!((ratio - 0.251).abs() < 0.01, "{ratio}");
}

#[test]
fn a_note_is_never_louder_than_full_scale() {
    for regen in [100.0, 260.0, 400.0] {
        let settings = [(REGEN, regen), (TOUCH, 100.0)];
        let (left, right) = note(&settings, 33, 127, 2.0);
        let peak = left
            .iter()
            .chain(&right)
            .fold(0.0f32, |m, s| m.max(s.abs()));

        assert!(peak < 1.0, "regeneration {regen}: peak {peak}");
    }
}

#[test]
fn the_reference_note_is_a3() {
    assert!((440.0 * 2f32.powf((A3 as f32 - 69.0) / 12.0) - REFERENCE_HZ).abs() < 0.01);
}

#[test]
fn a_four_note_chord_held_steady_stays_under_full_scale() {
    let chord: Vec<(f32, [u8; 3])> = [45u8, 52, 57, 64]
        .iter()
        .map(|&key| (0.0, [0x90, key, 127]))
        .collect();
    for regen in [180.0, 340.0, 400.0] {
        let settings = [(REGEN, regen), (LEAK, 5.0), (TOUCH, 100.0)];
        let (left, right) = play(&settings, &chord, 2.0);
        let peak = left
            .iter()
            .chain(&right)
            .fold(0.0f32, |m, s| m.max(s.abs()));

        assert!(peak < 1.0, "regeneration {regen}: peak {peak}");
    }
}
