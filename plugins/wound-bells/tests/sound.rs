//! What Wound Bells itself promises: written before the code that
//! keeps each promise.

use kit::{Event, Param, Plugin, Runner};
use wound_bells::{
    BAR, BELL, BEND_SPAN, BENDS, BODY, COILS, DRIVE, IRON, KEYS, KEYS_AT, MALLET, OVERSAMPLING,
    PLAIN, PLAYED, RELEASE, RENDER, RING, RINGS, SHARE, SIZE, WoundBells,
};

const RATE: f32 = 48_000.0;
const BLOCK: usize = 256;
// A3, 220 Hz; A5, 880 Hz; A1, 55 Hz.
const A3: u8 = 57;
const A5: u8 = 81;
const A1: u8 = 33;
const ON: u8 = 0x90;
const OFF: u8 = 0x80;

fn hz_of(key: u8) -> f32 {
    440.0 * 2f32.powf((key as f32 - 69.0) / 12.0)
}

fn with(settings: &[(usize, f64)]) -> Runner<WoundBells> {
    let mut runner = Runner::<WoundBells>::new(RATE, BLOCK);
    for &(index, plain) in settings {
        let p: &Param = &WoundBells::PARAMS[index];
        runner.params[index] = p.normalized(plain);
    }
    runner
}

// Plays `notes` (seconds, MIDI message) for `seconds`: the left side,
// and the meters after each block.
fn play(
    settings: &[(usize, f64)],
    notes: &[(f32, [u8; 3])],
    seconds: f32,
) -> (Vec<f32>, Vec<Vec<f64>>) {
    let mut runner = with(settings);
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

fn struck(settings: &[(usize, f64)], key: u8, velocity: u8, seconds: f32) -> Vec<f32> {
    play(settings, &[(0.0, [ON, key, velocity])], seconds).0
}

fn rms(x: &[f32]) -> f32 {
    (x.iter().map(|s| s * s).sum::<f32>() / x.len().max(1) as f32).sqrt()
}

fn during(x: &[f32], from: f32, to: f32) -> &[f32] {
    &x[(from * RATE) as usize..(to * RATE) as usize]
}

// The pitch of `x` from its rising crossings of zero, each placed
// between its two samples.
fn pitch(x: &[f32]) -> f32 {
    let crossings: Vec<f32> = x
        .windows(2)
        .enumerate()
        .filter(|(_, w)| w[0] <= 0.0 && w[1] > 0.0)
        .map(|(i, w)| i as f32 + w[0] / (w[0] - w[1]))
        .collect();
    assert!(crossings.len() > 2, "too few crossings to read a pitch");
    let (first, last) = (crossings[0], crossings[crossings.len() - 1]);
    RATE * (crossings.len() - 1) as f32 / (last - first)
}

fn cents(hz: f32, want: f32) -> f32 {
    1200.0 * (hz / want).log2()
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

// One coil a key, so a pitch read by its crossings is the key's.
const PLAINLY: (usize, f64) = (BODY, PLAIN as f64);

#[test]
fn a_soft_note_rings_true_at_its_key() {
    let out = struck(&[PLAINLY], A3, 20, 1.0);
    let off = cents(pitch(during(&out, 0.2, 0.6)), hz_of(A3));

    assert!(rms(during(&out, 0.0, 0.1)) > 1e-3, "it sounds");
    assert!(off.abs() < 3.0, "{off} cents off A3");
}

#[test]
fn a_hard_note_starts_sharp_and_settles_onto_its_key() {
    let out = struck(&[PLAINLY], A3, 127, 2.0);
    let early = cents(pitch(during(&out, 0.005, 0.03)), hz_of(A3));
    let late = cents(pitch(during(&out, 1.2, 1.8)), hz_of(A3));

    assert!(early > 60.0, "starts {early} cents over A3");
    assert!(late.abs() < 3.0, "settles {late} cents off it");
}

#[test]
fn the_harder_the_strike_the_sharper_it_starts() {
    let early = |velocity| {
        let out = struck(&[PLAINLY], A3, velocity, 0.1);
        cents(pitch(during(&out, 0.005, 0.03)), hz_of(A3))
    };
    let (soft, middling, hard) = (early(40), early(80), early(127));

    assert!(
        soft < middling && middling < hard,
        "{soft} {middling} {hard}"
    );
}

#[test]
fn with_no_drive_every_strike_rings_at_its_key() {
    let out = struck(&[PLAINLY, (DRIVE, 0.0)], A3, 127, 0.1);
    let early = cents(pitch(during(&out, 0.005, 0.03)), hz_of(A3));

    assert!(early.abs() < 3.0, "{early} cents off with no drive");
}

// A soft A5 rings; half a second on a hard A1 is struck. The A5 is
// read through a high-pass that leaves nothing of the A1.
fn high_note_moved_by_a_low_one(share: f64) -> f32 {
    let notes = [(0.0, [ON, A5, 30]), (0.5, [ON, A1, 127])];
    let (out, _) = play(&[PLAINLY, (SHARE, share), (RING, 6.0)], &notes, 0.7);
    let high = high_passed(&out, 500.0);
    let before = pitch(during(&high, 0.3, 0.49));
    let after = pitch(during(&high, 0.51, 0.56));
    cents(after, before)
}

#[test]
fn on_one_core_a_loud_low_note_pulls_a_ringing_high_one_up() {
    let moved = high_note_moved_by_a_low_one(100.0);

    assert!(moved > 15.0, "the A5 moved {moved} cents");
}

#[test]
fn on_cores_of_their_own_the_notes_leave_each_other_alone() {
    let moved = high_note_moved_by_a_low_one(0.0);

    // A few cents is the bent A1's own odd harmonics reaching the
    // A5 through the filter, not the A5 moving.
    assert!(moved.abs() < 4.0, "the A5 moved {moved} cents");
}

#[test]
fn on_a_core_of_its_own_a_hard_note_still_bends_itself() {
    let out = struck(&[PLAINLY, (SHARE, 0.0)], A3, 127, 0.1);
    let early = cents(pitch(during(&out, 0.005, 0.03)), hz_of(A3));

    assert!(early > 60.0, "starts {early} cents over A3");
}

#[test]
fn a_released_key_dies_far_sooner_than_a_held_one() {
    let settings = [(RING, 4.0), (RELEASE, 0.1)];
    let held = struck(&settings, A3, 80, 0.8);
    let notes = [(0.0, [ON, A3, 80]), (0.2, [OFF, A3, 0])];
    let (let_go, _) = play(&settings, &notes, 0.8);
    let (held, let_go) = (rms(during(&held, 0.5, 0.8)), rms(during(&let_go, 0.5, 0.8)));

    assert!(let_go < held * 0.05, "held {held}, let go {let_go}");
}

#[test]
fn a_longer_ring_rings_on_longer() {
    let late = |ring| {
        let out = struck(&[PLAINLY, (RING, ring)], A3, 60, 2.0);
        rms(during(&out, 1.5, 2.0)) / rms(during(&out, 0.0, 0.2))
    };
    let (short, long) = (late(0.5), late(5.0));

    assert!(long > short * 10.0, "short {short}, long {long}");
}

#[test]
fn a_ring_falls_sixty_decibels_in_the_time_it_is_set_to() {
    // Soft, so the core barely fills and the ring is the coil's own.
    let out = struck(&[PLAINLY, (RING, 1.0), (DRIVE, 0.0)], A3, 60, 1.6);
    let fall = 20.0 * (rms(during(&out, 1.1, 1.2)) / rms(during(&out, 0.1, 0.2))).log10();

    assert!((fall + 60.0).abs() < 3.0, "fell {fall} dB in a second");
}

#[test]
fn a_softer_mallet_is_darker() {
    let bright = |mallet| {
        let out = struck(&[(BODY, BAR as f64), (MALLET, mallet)], A3, 60, 0.3);
        let all = rms(&out);
        rms(&high_passed(&out, 1000.0)) / all
    };
    let (hard, soft) = (bright(0.3), bright(8.0));

    assert!(soft < hard * 0.3, "hard {hard}, soft {soft}");
}

#[test]
fn a_bar_has_partials_over_its_key_and_plain_has_none() {
    // With no drive, so what is over the key is the body's and not
    // the bend's.
    let over = |body: usize| {
        let settings = [(BODY, body as f64), (MALLET, 0.3), (DRIVE, 0.0)];
        let out = struck(&settings, A3, 60, 0.3);
        // Over 1 kHz: a bar's third partial, 5.4 times the key, and
        // nothing of a key at 220 Hz.
        rms(&high_passed(&out, 1000.0)) / rms(&out)
    };
    let (bar, plain) = (over(BAR), over(PLAIN));

    assert!(bar > 0.05, "a bar has {bar} over its key");
    // What a plain key has there is the strike's own click.
    assert!(plain < 0.02, "plain has {plain}");
}

#[test]
fn steel_dips_a_soft_strike_flat_where_nickel_leaves_it_true() {
    let early = |iron| {
        let out = struck(&[PLAINLY, (IRON, iron)], A3, 40, 0.1);
        cents(pitch(during(&out, 0.005, 0.03)), hz_of(A3))
    };
    let (nickel, steel) = (early(0.0), early(50.0));

    assert!(nickel.abs() < 5.0, "nickel {nickel}");
    assert!(steel < -10.0, "steel {steel}");
}

#[test]
fn eight_hard_notes_at_once_stay_under_full_scale() {
    let keys = [36u8, 43, 48, 52, 55, 60, 64, 67];
    let notes: Vec<(f32, [u8; 3])> = keys.iter().map(|&k| (0.0, [ON, k, 127])).collect();
    let (out, _) = play(&[], &notes, 1.0);
    let peak = out.iter().fold(0.0f32, |m, s| m.max(s.abs()));

    assert!(peak > 0.1 && peak < 1.0, "peak {peak}");
}

#[test]
fn the_meters_show_each_note_its_key_bent_and_settling() {
    let (_, meters) = play(&[PLAINLY], &[(0.0, [ON, A3, 127])], 1.5);
    let on_key = 0.5;
    let cents = |m: f64| (m - on_key) * 2.0 * BEND_SPAN as f64;
    let (early, late) = (meters[2][BENDS], meters[meters.len() - 1][BENDS]);

    assert!(cents(early) > 50.0, "early it reads {} cents", cents(early));
    assert!(
        cents(late).abs() < 5.0,
        "late it reads {} cents",
        cents(late)
    );
    assert_eq!(meters[2][KEYS_AT], A3 as f64 / KEYS as f64, "and its key");
    assert!(meters[2][RINGS] > 0.1, "it shows ringing");
    assert!(meters[2][BENDS + 1] == 0.0, "a silent voice reads nothing");
}

// A bar struck and left to ring, long enough for its upper partials
// to fall under hearing and not its key's own: what it gave, and how
// many coils were ringing at the end.
fn rung_down(rendering: bool, render: f64) -> (Vec<f32>, f64) {
    rung_down_as(rendering, &[(RENDER, render)])
}

fn rung_down_as(rendering: bool, more: &[(usize, f64)]) -> (Vec<f32>, f64) {
    let mut runner = with(&[&[(BODY, BAR as f64), (RING, 2.0)], more].concat());
    runner.set_rendering(rendering);
    runner.settle();
    runner.push(Event {
        offset: 0,
        data: [ON, A3, 100],
    });
    let n = (2.5 * RATE) as usize;
    let out = runner.render(&[], n, BLOCK).remove(0);
    (out, runner.meters()[COILS])
}

#[test]
fn playing_lets_go_of_a_partial_rung_down_and_a_render_at_best_never_does() {
    let one = 1.0 / (wound_bells::VOICES * wound_bells::PARTIALS) as f64;
    let (_, playing) = rung_down(false, 0.0);
    let (_, best) = rung_down(true, 0.0);

    assert!(
        (playing - one).abs() < 1e-9,
        "playing keeps the key's own: {playing}"
    );
    assert!(
        (best - 3.0 * one).abs() < 1e-9,
        "a render at Best keeps all three: {best}"
    );
}

// However the rate and the render are set: As rendered is a render at
// Best, heard, and as late as one.
#[test]
fn played_as_rendered_it_is_a_render_at_best_to_the_bit() {
    let (best, all) = rung_down(true, 0.0);
    for (rendering, rate, render) in [(false, 0.0, 0.0), (false, 2.0, 1.0), (true, 2.0, 1.0)] {
        let set = [(PLAYED, 1.0), (OVERSAMPLING, rate), (RENDER, render)];
        let (heard, ringing) = rung_down_as(rendering, &set);
        assert!(heard == best, "rendering {rendering}, rate {rate}");
        assert_eq!(ringing, all, "every partial is still worked out");
    }
    let late = |played: f64, rendering: bool| {
        let mut runner = with(&[(PLAYED, played)]);
        runner.set_rendering(rendering);
        runner.settle();
        runner.latency()
    };
    assert_eq!(late(1.0, false), late(0.0, true));
    assert!(late(1.0, false) > late(0.0, false));
}

#[test]
fn a_render_at_as_playing_is_what_is_heard() {
    let (heard, _) = rung_down(false, 1.0);
    let (rendered, _) = rung_down(true, 1.0);

    assert!(
        heard == rendered,
        "a render at As playing is not what is heard"
    );
}

// How loud each pitch up to 20 kHz is in the first 20 ms of a note,
// through a window with skirts 140 dB down.
fn pitches(x: &[f32]) -> Vec<f32> {
    const N: usize = 1024;
    let bessel = |x: f64| {
        let part = |term: &mut f64, k: i32| {
            *term *= (x / 2.0 / k as f64).powi(2);
            Some(*term)
        };
        1.0 + (1..60).scan(1.0, part).sum::<f64>()
    };
    let window: Vec<f64> = (0..N)
        .map(|i| {
            let u = 2.0 * i as f64 / (N - 1) as f64 - 1.0;
            bessel(14.0 * (1.0 - u * u).max(0.0).sqrt())
        })
        .collect();
    let whole: f64 = window.iter().sum();
    let part: Vec<f64> = (x[100..100 + N].iter().zip(&window))
        .map(|(v, w)| *v as f64 * w)
        .collect();
    (10..N * 20 / 48)
        .map(|b| {
            let turn = std::f64::consts::TAU * b as f64 / N as f64;
            let (re, im) = part
                .iter()
                .enumerate()
                .fold((0.0, 0.0), |(re, im), (i, v)| {
                    let at = turn * i as f64;
                    (re + v * at.cos(), im + v * at.sin())
                });
            (2.0 * f64::hypot(re, im) / whole).max(1e-12) as f32
        })
        .collect()
}

// What folds in a hard note at the rate Auto picks, in dB: the loudest
// there is at a pitch where, at sixteen times the rate, there is next to
// nothing.
fn folds(settings: &[(usize, f64)], key: u8) -> f32 {
    let at = |rate: f64| {
        let set = [settings, &[(RING, 10.0), (OVERSAMPLING, rate)]].concat();
        pitches(&struck(&set, key, 127, 0.03))
    };
    let (auto, most) = (at(0.0), at(5.0));
    let loudest = (auto.iter().zip(&most))
        .filter(|(_, most)| **most < 2e-6)
        .fold(0.0f32, |m, (auto, _)| m.max(*auto));
    20.0 * loudest.log10()
}

// Auto picks its rate from the settings, and takes a coil for a smooth
// curve, which steel is not. The notes here are the ones that folded
// most of two thousand made at random, when steel's lag was worked at
// the samples: 93 to 99 dB down, over the kit's floor of 100.
#[test]
fn a_hard_note_on_steel_folds_nothing_heard_at_the_rate_auto_picks() {
    let (bell, plain) = (BELL as f64, PLAIN as f64);
    for (body, iron, drive, size, mallet, key) in [
        (plain, 11.7, 64.0, 89.0, 0.3, 105),
        (plain, 3.3, 66.0, 104.0, 0.3, 107),
        (bell, 5.4, 38.0, 95.0, 0.2, 105),
        (plain, 2.0, 73.0, 239.0, 0.2, 107),
        (plain, 100.0, 100.0, 1000.0, 0.2, 108),
    ] {
        let set = [
            (BODY, body),
            (IRON, iron),
            (DRIVE, drive),
            (SIZE, size),
            (MALLET, mallet),
        ];
        let left = folds(&set, key);
        assert!(left < -101.0, "iron {iron}, key {key}: {left:.0} dB");
    }
}
