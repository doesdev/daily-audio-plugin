//! What Wound Bells itself promises: written before the code that
//! keeps each promise.

use kit::{Event, Keep, Param, Plugin, Runner, Transport};
use kit_dsp::Mode;
use kit_sound::{STARTERS, Sound};
use std::f64::consts::TAU;
use std::sync::Arc;
use wound_bells::{
    BAR, BELL, BEND_SPAN, BENDS, BODY, COILS, DRIVE, IRON, KEYS, KEYS_AT, MALLET, OVERSAMPLING,
    OWN, Own, PLAIN, PLAYED, RELEASE, RENDER, RING, RINGS, Rider, SHARE, SIZE, WoundBells,
};

#[global_allocator]
static COUNTING: kit_test::Counting = kit_test::Counting;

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
    play_on(&mut with(settings), notes, seconds)
}

fn play_on(
    runner: &mut Runner<WoundBells>,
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
fn folds(settings: &[(usize, f64)], sound: Option<&Sound>, key: u8) -> f32 {
    let at = |rate: f64| {
        let set = [settings, &[(RING, 10.0), (OVERSAMPLING, rate)]].concat();
        let mut runner = match sound {
            Some(sound) => holding(&set, sound),
            None => with(&set),
        };
        pitches(&play_on(&mut runner, &[(0.0, [ON, key, 127])], 0.03).0)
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
        let left = folds(&set, None, key);
        assert!(left < -101.0, "iron {iron}, key {key}: {left:.0} dB");
    }
}

// ---- a sound brought in

fn holding(settings: &[(usize, f64)], sound: &Sound) -> Runner<WoundBells> {
    let mut runner = with(settings);
    let keep = Arc::new(Keep::of::<WoundBells>());
    keep.load(sound.parts());
    runner.keep(keep);
    runner
}

fn strike(settings: &[(usize, f64)], sound: &Sound, velocity: u8, seconds: f32) -> Vec<f32> {
    let own = [settings, &[(OWN, 1.0)]].concat();
    let notes = [(0.0, [ON, A3, velocity])];
    play_on(&mut holding(&own, sound), &notes, seconds).0
}

// A second of tones that fall: each its pitch, how loud and the time
// it takes to fall 60 dB.
fn falling(tones: &[(f64, f64, f64)]) -> Sound {
    let made: Vec<f64> = (0..48_000)
        .map(|i| {
            let t = i as f64 / 48_000.0;
            let one = |&(hz, gain, ring): &(f64, f64, f64)| {
                gain * (-6.907_755 * t / ring).exp() * (TAU * hz * t).sin()
            };
            tones.iter().map(one).sum()
        })
        .collect();
    Sound::new("Made", &made).expect("a sound")
}

// On no harmonic of the first: 2.3 and 3.6 of it, the first of those
// gone in half the time.
fn odd() -> Sound {
    falling(&[(500.0, 1.0, 1.0), (1150.0, 0.5, 0.5), (1800.0, 0.25, 1.0)])
}

// How tall `x` stands at `hz`, over a tenth of a second.
fn height(x: &[f32], hz: f64, at: f32) -> f64 {
    let run = during(x, at, at + 0.1);
    let (re, im) = run.iter().enumerate().fold((0.0, 0.0), |(re, im), (j, x)| {
        let window = 1.0 - (TAU * j as f64 / run.len() as f64).cos();
        let (s, c) = (TAU * hz * j as f64 / RATE as f64).sin_cos();
        (re + *x as f64 * window * c, im + *x as f64 * window * s)
    });
    f64::hypot(re, im) / run.len() as f64
}

const KEY: f64 = 220.0;
// Where nothing bends a sound. Mallet stands where it opens, which is
// where it leaves a sound's balance alone.
const STILL: [(usize, f64); 1] = [(DRIVE, 0.0)];

#[test]
fn own_strikes_the_body_while_there_is_no_sound() {
    let of = |own: f64| struck(&[(OWN, own)], A3, 100, 0.5);

    assert!(rms(&of(0.0)) > 1e-3);
    assert!(of(1.0) == of(0.0));
}

#[test]
fn a_sound_changes_nothing_until_it_is_struck() {
    let notes = [(0.0, [ON, A3, 100])];
    let held = play_on(&mut holding(&[], &odd()), &notes, 0.5).0;

    assert!(held == struck(&[], A3, 100, 0.5));
}

#[test]
fn a_sound_struck_has_its_own_pitches_and_levels_on_the_key() {
    let x = strike(&STILL, &odd(), 100, 0.4);
    let key = height(&x, KEY, 0.02);

    assert!(key > 1e-3, "it sounds");
    for (ratio, gain) in [(2.3, 0.5), (3.6, 0.25)] {
        let there = height(&x, ratio * KEY, 0.02);
        let beside = height(&x, ratio * 1.12 * KEY, 0.02);
        let off = 20.0 * (there / key / gain).log10();

        assert!(there > 10.0 * beside, "{ratio}: {there}, beside {beside}");
        assert!(off.abs() < 1.5, "{ratio}: {off} dB from its own");
    }
}

#[test]
fn an_overtone_that_rang_half_as_long_does_when_it_is_struck() {
    let x = strike(&[&STILL[..], &[(RING, 2.0)]].concat(), &odd(), 100, 1.0);

    // Half a second of a Ring of two is 15 dB of the 60.
    for (ratio, want) in [(1.0, 15.0), (2.3, 30.0), (3.6, 15.0)] {
        let at = |t: f32| height(&x, ratio * KEY, t);
        let fell = 20.0 * (at(0.1) / at(0.6)).log10();
        assert!((fell - want).abs() < 1.5, "{ratio}: {fell} dB");
    }
}

#[test]
fn a_softer_mallet_darkens_a_sound_and_a_harder_one_brightens_it() {
    let top = |mallet: f64| {
        let x = strike(&[(DRIVE, 0.0), (MALLET, mallet)], &odd(), 100, 0.3);
        height(&x, 3.6 * KEY, 0.02) / height(&x, KEY, 0.02)
    };
    let (hard, its_own, soft) = (top(0.2), top(1.2), top(6.0));

    assert!(hard > 1.5 * its_own, "hard {hard}, its own {its_own}");
    assert!(soft < 0.6 * its_own, "soft {soft}, its own {its_own}");
}

#[test]
fn every_sound_struck_hard_starts_sharp_and_settles_onto_its_key() {
    for one in &STARTERS {
        let mut runner = holding(&[(OWN, 1.0)], &one.sound());
        let (_, meters) = play_on(&mut runner, &[(0.0, [ON, A3, 127])], 3.0);
        let cents = |m: &Vec<f64>| (m[BENDS] - 0.5) * 2.0 * BEND_SPAN as f64;
        let (early, late) = (cents(&meters[3]), cents(&meters[meters.len() - 1]));
        println!("{}: {early:.0} cents, then {late:.1}", one.name);

        assert!(early > 30.0, "{} starts {early} cents over", one.name);
        assert!(late.abs() < 6.0, "{} settles {late} cents off", one.name);
    }
}

#[test]
fn a_loud_low_note_of_a_sound_pulls_a_ringing_high_one_up() {
    let moved = |share: f64| {
        let set = [(OWN, 1.0), (SHARE, share), (RING, 6.0)];
        let notes = [(0.0, [ON, A5, 30]), (0.5, [ON, A1, 127])];
        let (_, meters) = play_on(&mut holding(&set, &odd()), &notes, 0.7);
        let at = |t: f32| meters[(t * RATE) as usize / BLOCK][BENDS];
        (at(0.56) - at(0.45)) * 2.0 * BEND_SPAN as f64
    };
    let (one_core, each_its_own) = (moved(100.0), moved(0.0));

    assert!(one_core > 15.0, "on one core it moved {one_core} cents");
    assert!(each_its_own.abs() < 1.0, "on its own, {each_its_own}");
}

#[test]
fn every_sound_struck_is_about_as_loud_as_a_bar() {
    let bar = rms(&struck(&[], A3, 100, 0.3));
    for one in &STARTERS {
        let loud = rms(&strike(&[], &one.sound(), 100, 0.3));
        let by = 20.0 * (loud / bar).log10();
        println!("{}: {by:.1} dB", one.name);

        assert!(by.abs() < 6.0, "{}: {by} dB", one.name);
    }
}

#[test]
fn eight_hard_notes_of_any_sound_are_no_taller_than_a_bells() {
    let keys = [36u8, 43, 48, 52, 55, 60, 64, 67];
    let notes = keys.map(|k| (0.0, [ON, k, 127]));
    let tall = |mut runner: Runner<WoundBells>| {
        let (out, _) = play_on(&mut runner, &notes, 1.0);
        out.iter().fold(0.0f32, |m, s| m.max(s.abs()))
    };
    let bell = tall(with(&[(BODY, BELL as f64)]));
    for one in &STARTERS {
        let peak = tall(holding(&[(OWN, 1.0)], &one.sound()));
        println!("{}: {peak}, a bell {bell}", one.name);

        assert!(peak > 0.1 && peak < 1.05 * bell, "{}: {peak}", one.name);
    }
}

#[test]
fn a_sound_taken_out_as_it_rings_leaves_no_burst() {
    let keep = Arc::new(Keep::of::<WoundBells>());
    keep.load(odd().parts());
    let mut runner = with(&[(OWN, 1.0)]);
    runner.keep(keep.clone());
    let peak = |x: &[f32]| x.iter().fold(0.0f32, |m, s| m.max(s.abs()));
    let before = play_on(&mut runner, &[(0.0, [ON, A3, 110])], 0.3).0;
    keep.remove(kit_sound::PART);
    let after = play_on(&mut runner, &[], 0.5).0;

    assert!(rms(&after) > 1e-4, "it rings on");
    assert!(peak(&after) < 1.1 * peak(&before[before.len() / 2..]));
}

#[test]
fn a_note_rings_on_as_struck_when_its_sound_is_taken_out() {
    let of = |taken: bool| {
        let keep = Arc::new(Keep::of::<WoundBells>());
        keep.load(odd().parts());
        // Beside a body that wants no other rate than a sound does: it
        // would be moved to that, as a ringing note is by Body.
        let mut runner = with(&[(OWN, 1.0), PLAINLY]);
        runner.keep(keep.clone());
        let first = play_on(&mut runner, &[(0.0, [ON, A3, 100])], 0.3).0;
        if taken {
            keep.remove(kit_sound::PART);
        }
        let on = play_on(&mut runner, &[], 0.3).0;
        (
            first,
            on,
            play_on(&mut runner, &[(0.0, [ON, A3, 100])], 0.3).0,
        )
    };
    let (kept, taken) = (of(false), of(true));

    assert!(rms(&kept.1) > 1e-3);
    assert!(kept.1 == taken.1, "it rings on");
    assert!(kept.2 != taken.2, "the next key strikes the body");
}

#[test]
fn the_overtones_of_a_sound_bend_as_far_as_its_note_does() {
    // A quiet high note, bent for a while by a loud low one.
    let set = [(OWN, 1.0), (RING, 8.0), (MALLET, 0.2)];
    let notes = [(0.0, [ON, A5, 40]), (0.4, [ON, A1, 127])];
    let (x, meters) = play_on(&mut holding(&set, &odd()), &notes, 0.8);
    let note = (meters[(0.7 * RATE) as usize / BLOCK][BENDS] - 0.5) * 2.0 * BEND_SPAN as f64;
    let top = high_passed(&x, 3000.0);
    let from = pitch(during(&high_passed(&top, 3000.0), 0.3, 0.39));
    let to = pitch(during(&high_passed(&top, 3000.0), 0.69, 0.71));
    let over = cents(to, from) as f64;

    assert!(note > 100.0, "the note is bent {note} cents");
    assert!(
        (over / note - 1.0).abs() < 0.2,
        "the note {note}, its overtone {over}"
    );
}

#[test]
fn the_note_is_the_first_on_the_key_and_every_other_overtone_rides() {
    let own = |ratios: &[f64]| {
        let mode = |&ratio: &f64| Mode {
            ratio,
            gain: 0.5,
            ring: 1.0,
        };
        Own::of(&ratios.iter().map(mode).collect::<Vec<_>>())
    };
    let cases: [(&str, &[f64], f32, &[f32]); 4] = [
        ("as they come", &[1.0, 2.5, 3.5], 0.5, &[2.5, 3.5]),
        ("the note is faint", &[5.0, 3.0, 1.0], 0.5, &[5.0, 3.0]),
        (
            "a twin beats",
            &[1.0, 1.0078125, 2.5],
            0.5,
            &[1.0078125, 2.5],
        ),
        ("no note of its own", &[2.0, 3.0], 0.0, &[2.0, 3.0]),
    ];
    for (what, ratios, note, riders) in cases {
        let own = own(ratios);
        let rides: Vec<f32> = (own.riders.iter())
            .filter(|r| r.gain > 0.0)
            .map(|r: &Rider| r.ratio)
            .collect();
        assert_eq!(own.note.gain, note, "{what}");
        assert_eq!(rides, riders, "{what}");
    }
}

// Three decibels easier than on a body. What is left at 98 down, on the
// gong, is at the same pitches at every rate and only smaller, so it is
// no fold: it is the skirt of an overtone gliding, at a rate and at
// sixteen times it.
#[test]
fn a_hard_note_of_a_sound_folds_nothing_heard_at_the_rate_auto_picks() {
    for one in &STARTERS {
        for (iron, drive, size, key) in [
            (0.0, 25.0, 1000.0, A3),
            (0.0, 60.0, 1000.0, 84),
            (5.0, 60.0, 100.0, 105),
            (100.0, 100.0, 1000.0, 96),
        ] {
            let set = [
                (OWN, 1.0),
                (IRON, iron),
                (DRIVE, drive),
                (SIZE, size),
                (MALLET, 0.2),
            ];
            let left = folds(&set, Some(&one.sound()), key);
            assert!(
                left < -98.0,
                "{}, iron {iron}, key {key}: {left:.0} dB",
                one.name
            );
        }
    }
}

#[test]
fn a_sound_struck_allocates_nothing() {
    let mut runner = holding(&[(OWN, 1.0)], &STARTERS[1].sound());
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
