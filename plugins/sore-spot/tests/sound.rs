//! What Sore Spot itself promises: written before the code that keeps
//! each promise.

use kit::{Param, Plugin, Runner};
use sore_spot::{
    FROM, GAIN_IN, HIGH_SPLIT, KEY, LOW_SPLIT, MATCH, MIX, OVERSAMPLING, PICTURE_BYTES, PUSH_LOW,
    RISE, ROUGH, RUB_BANDS, RUB_LOW, SMOOTH, SoreSpot, TO, picture_json, push_at, push_fraction,
    share_at, write_picture,
};

const RATE: f32 = 48_000.0;
const SECOND: usize = RATE as usize;
// Oversampling off, so what is measured is the valve and not the
// filters that keep it from folding.
const OFF: (usize, f64) = (OVERSAMPLING, 1.0);

fn with(settings: &[(usize, f64)]) -> Runner<SoreSpot> {
    let mut runner = Runner::<SoreSpot>::new(RATE, 256);
    for &(index, plain) in settings {
        let p: &Param = &SoreSpot::PARAMS[index];
        runner.params[index] = p.normalized(plain);
    }
    runner.settle();
    runner
}

// Renders a mono `input` on both sides, after half a second of
// silence, with what the plugin is late by taken off the front, and
// gives back the left.
fn left(runner: &mut Runner<SoreSpot>, input: &[f32]) -> Vec<f32> {
    let lead = vec![vec![0.0; SECOND / 2]; 2];
    runner.render(&lead, lead[0].len(), 256);
    let late = runner.latency() as usize;
    let padded: Vec<f32> = input.iter().copied().chain(vec![0.0; late]).collect();
    let out = runner.render(&[padded.clone(), padded.clone()], padded.len(), 256);
    out[0][late..].to_vec()
}

// Plays `input` with `key` beside it as the sidechain, and stops while
// both still sound.
fn keyed(runner: &mut Runner<SoreSpot>, input: &[f32], key: &[f32]) {
    let lead = vec![vec![0.0; SECOND / 2]; 4];
    runner.render(&lead, lead[0].len(), 256);
    let all = vec![input.to_vec(), input.to_vec(), key.to_vec(), key.to_vec()];
    runner.render(&all, all[0].len(), 256);
}

fn rms(x: &[f32]) -> f32 {
    (x.iter().map(|s| s * s).sum::<f32>() / x.len().max(1) as f32).sqrt()
}

fn seconds(x: &[f32], from: f32, to: f32) -> &[f32] {
    &x[(from * RATE) as usize..(to * RATE) as usize]
}

// Pure tones at `hz`, each `amp`, for `secs`.
fn tones(hz: &[f32], amp: f32, secs: f32) -> Vec<f32> {
    let n = (secs * RATE) as usize;
    (0..n)
        .map(|i| {
            let t = i as f64 / RATE as f64;
            hz.iter()
                .map(|f| amp as f64 * (std::f64::consts::TAU * *f as f64 * t).sin())
                .sum::<f64>() as f32
        })
        .collect()
}

fn add(a: &[f32], b: &[f32]) -> Vec<f32> {
    a.iter().zip(b).map(|(x, y)| x + y).collect()
}

// How strong `x` is at `hz`, as an amplitude, over the whole of it,
// windowed so a strong tone near by does not leak in.
fn at(x: &[f32], hz: f32) -> f64 {
    let n = x.len() as f64;
    let w = std::f64::consts::TAU * hz as f64 / RATE as f64;
    let (re, im) = x.iter().enumerate().fold((0.0, 0.0), |(re, im), (i, s)| {
        let hann = 0.5 - 0.5 * (std::f64::consts::TAU * i as f64 / n).cos();
        let v = *s as f64 * hann;
        (re + v * (w * i as f64).cos(), im + v * (w * i as f64).sin())
    });
    2.0 * (re * re + im * im).sqrt() / (n / 2.0)
}

// What the valves added at the harmonics of a lone tone, as a power.
fn added_over(x: &[f32], hz: f32) -> f64 {
    [2.0, 3.0].iter().map(|k| at(x, hz * k).powi(2)).sum()
}

fn db(ratio: f64) -> f64 {
    10.0 * ratio.max(1e-30).log10()
}

// Plays `input` and stops while it still sounds, so the meters are of
// the sound and not of how it was cut off.
fn hear(runner: &mut Runner<SoreSpot>, input: &[f32]) {
    let lead = vec![vec![0.0; SECOND / 2]; 2];
    runner.render(&lead, lead[0].len(), 256);
    runner.render(&[input.to_vec(), input.to_vec()], input.len(), 256);
}

// The meters after a render, as (rough, push) a band.
fn meters(runner: &Runner<SoreSpot>) -> [(f64, f64); RUB_BANDS] {
    let m = runner.meters();
    std::array::from_fn(|b| (m[RUB_LOW + b], m[PUSH_LOW + b]))
}

// Everything Smooth: nothing is pushed for a rub anywhere.
const UNPUSHED: [(usize, f64); 2] = [(SMOOTH, 0.0), (ROUGH, 0.0)];

const LOW_RUB: [f32; 2] = [110.0, 123.5];
// Each pair near where it rubs most at its pitch.
const HIGH_RUB: [f32; 2] = [2000.0, 2060.0];

#[test]
fn a_rub_low_down_drives_the_low_band_and_leaves_a_lone_tone_up_high_as_it_was() {
    let sound = add(&tones(&LOW_RUB, 0.25, 2.0), &tones(&[2000.0], 0.25, 2.0));
    let pushed = left(&mut with(&[OFF]), &sound);
    let unpushed = left(&mut with(&[OFF, UNPUSHED[0], UNPUSHED[1]]), &sound);
    let (p, u) = (seconds(&pushed, 1.0, 2.0), seconds(&unpushed, 1.0, 2.0));

    let low = db(added_over(p, 110.0) / added_over(u, 110.0));
    let high = db(added_over(p, 2000.0) / added_over(u, 2000.0));
    assert!(low > 10.0, "the low band is pushed: {low:.1} dB more bent");
    assert!(
        high.abs() < 1.0,
        "the lone high tone is as it was: {high:.1} dB"
    );
}

#[test]
fn a_rub_up_high_drives_the_top_and_leaves_a_lone_bass_as_it_was() {
    let sound = add(&tones(&[110.0], 0.25, 2.0), &tones(&HIGH_RUB, 0.25, 2.0));
    let pushed = left(&mut with(&[OFF, (HIGH_SPLIT, 1500.0)]), &sound);
    let unpushed = left(
        &mut with(&[OFF, (HIGH_SPLIT, 1500.0), UNPUSHED[0], UNPUSHED[1]]),
        &sound,
    );
    let (p, u) = (seconds(&pushed, 1.0, 2.0), seconds(&unpushed, 1.0, 2.0));

    let low = db(added_over(p, 110.0) / added_over(u, 110.0));
    let high = db(added_over(p, 2000.0) / added_over(u, 2000.0));
    assert!(high > 6.0, "the top is pushed: {high:.1} dB more bent");
    assert!(low.abs() < 1.0, "the lone bass is as it was: {low:.1} dB");
}

#[test]
fn each_band_reads_and_pushes_only_for_a_rub_inside_it() {
    let cases: [(&[f32], usize); 3] = [(&LOW_RUB, 0), (&[440.0, 466.2], 1), (&HIGH_RUB, 2)];
    for (rub, band) in cases {
        let mut runner = with(&[OFF, (HIGH_SPLIT, 1500.0)]);
        hear(&mut runner, &tones(rub, 0.3, 1.5));
        let read = meters(&runner);
        for (b, (rough, push)) in read.iter().enumerate() {
            match b == band {
                true => {
                    assert!(*rough > 0.15, "band {b} reads its rub: {rough}");
                    assert!(
                        *push > push_fraction(10.0) as f64,
                        "band {b} pushes: {push}"
                    );
                }
                false => {
                    assert!(*rough < 0.02, "band {b} reads {rough} for a rub in {band}");
                    assert!(
                        (*push - push_fraction(0.0) as f64).abs() < 0.01,
                        "band {b} rests at Smooth: {push}"
                    );
                }
            }
        }
    }
}

#[test]
fn a_quiet_rub_under_a_loud_clean_bass_is_pushed_as_the_same_rub_alone() {
    // Read whole, this rub is a thousandth of the sound's power and
    // would read as smooth.
    let rub = tones(&[1000.0, 1036.0], 0.01, 1.5);
    let mut under = with(&[OFF]);
    hear(&mut under, &add(&tones(&[80.0], 0.5, 1.5), &rub));
    let mut alone = with(&[OFF]);
    hear(&mut alone, &rub);
    let ([low, middle, _], [_, by_itself, _]) = (meters(&under), meters(&alone));
    assert!(
        by_itself.1 > push_fraction(10.0) as f64,
        "alone it is pushed: {by_itself:?}"
    );
    assert!(
        (middle.0 - by_itself.0).abs() < 0.01,
        "{middle:?} against {by_itself:?}"
    );
    assert!(
        (middle.1 - by_itself.1).abs() < 0.01,
        "{middle:?} against {by_itself:?}"
    );
    assert!(low.0 < 0.02, "the bass reads smooth: {}", low.0);
}

#[test]
fn how_loud_a_band_is_plays_no_part_in_its_push() {
    let read = |amp: f32| {
        let mut runner = with(&[OFF]);
        hear(&mut runner, &tones(&[440.0, 470.0], amp, 1.5));
        meters(&runner)[1]
    };
    let (loud, quiet) = (read(0.4), read(0.004));
    assert!((loud.0 - quiet.0).abs() < 0.01, "{loud:?} and {quiet:?}");
    assert!((loud.1 - quiet.1).abs() < 0.01, "{loud:?} and {quiet:?}");
}

#[test]
fn a_moved_split_moves_where_a_rub_is_read() {
    let read = |low_split: f64| {
        let mut runner = with(&[OFF, (LOW_SPLIT, low_split)]);
        hear(&mut runner, &tones(&[440.0, 470.0], 0.3, 1.5));
        meters(&runner).map(|(rough, _)| rough)
    };
    let (at_250, at_600) = (read(250.0), read(600.0));
    assert!(at_250[1] > 0.15 && at_250[0] < 0.02, "{at_250:?}");
    assert!(at_600[0] > 0.15 && at_600[1] < 0.02, "{at_600:?}");
}

#[test]
fn with_mix_at_nought_it_is_the_sound_late_to_the_sample() {
    let sound = add(&tones(&LOW_RUB, 0.3, 1.0), &tones(&HIGH_RUB, 0.2, 1.0));
    let out = left(&mut with(&[OFF, (MIX, 0.0), (MATCH, 0.0)]), &sound);
    let worst = sound
        .iter()
        .zip(&out)
        .map(|(a, b)| (a - b).abs())
        .fold(0.0f32, f32::max);
    assert!(worst < 1e-5, "it differs by {worst}");
}

#[test]
fn the_three_bands_with_nothing_pushed_sum_to_what_one_valve_would_make_of_each() {
    // The valves at rest are near clean at this level: what comes out
    // is the sound, not a band lost or doubled at a border.
    let sound = tones(&[200.0, 250.0, 1000.0, 3500.0, 5000.0], 0.02, 1.0);
    let out = left(&mut with(&[OFF, (MATCH, 0.0)]), &sound);
    let (a, b) = (seconds(&sound, 0.3, 1.0), seconds(&out, 0.3, 1.0));
    for hz in [200.0, 250.0, 1000.0, 3500.0, 5000.0] {
        let lost = 20.0 * (at(b, hz) / at(a, hz)).log10();
        assert!(lost.abs() < 0.5, "{hz} Hz is {lost:.2} dB out");
    }
}

#[test]
fn matched_it_goes_out_as_loud_as_it_came_in() {
    let sound = add(
        &tones(&LOW_RUB, 0.2, 3.0),
        &tones(&[440.0, 466.2], 0.2, 3.0),
    );
    let out = left(&mut with(&[OFF, (MATCH, 1.0), (ROUGH, 24.0)]), &sound);
    let ratio = 20.0 * (rms(seconds(&out, 2.0, 3.0)) / rms(seconds(&sound, 2.0, 3.0))).log10();
    assert!(ratio.abs() < 1.0, "it is {ratio:.2} dB out");
}

#[test]
fn a_rough_push_is_given_back_in_level_after_its_valve() {
    // Not matched: a quiet rub pushed 15 dB comes out about as loud as
    // it went in, grittier and not louder.
    let sound = tones(&[440.0, 466.2], 0.02, 2.0);
    let out = left(&mut with(&[OFF, (MATCH, 0.0)]), &sound);
    let ratio = 20.0 * (rms(seconds(&out, 1.0, 2.0)) / rms(seconds(&sound, 1.0, 2.0))).log10();
    assert!(ratio.abs() < 2.0, "it is {ratio:.2} dB out");
}

#[test]
fn the_reading_lies_over_the_moment_it_pushes() {
    // A lone tone, then a second a semitone off from one second on: the
    // sound before the rub came in is not pushed for it.
    let first = tones(&[440.0], 0.25, 2.0);
    let second: Vec<f32> = tones(&[466.2], 0.25, 2.0)
        .iter()
        .enumerate()
        .map(|(i, x)| if i < SECOND { 0.0 } else { *x })
        .collect();
    let sound = add(&first, &second);
    let pushed = left(&mut with(&[OFF, (RISE, 5.0)]), &sound);
    let unpushed = left(&mut with(&[OFF, UNPUSHED[0], UNPUSHED[1]]), &sound);
    let before = db(added_over(seconds(&pushed, 0.4, 0.95), 440.0)
        / added_over(seconds(&unpushed, 0.4, 0.95), 440.0));
    assert!(
        before.abs() < 1.0,
        "before the rub it is {before:.1} dB more bent"
    );
}

#[test]
fn another_tracks_rub_pushes_this_one_with_the_sidechain_on() {
    let clean = tones(&[440.0], 0.25, 1.5);
    let rub = tones(&[440.0, 466.2], 0.25, 1.5);
    let mut on = with(&[OFF, (KEY, 1.0)]);
    keyed(&mut on, &clean, &rub);
    assert!(
        meters(&on)[1].1 > push_fraction(10.0) as f64,
        "{:?}",
        meters(&on)
    );
    let mut off = with(&[OFF]);
    keyed(&mut off, &clean, &rub);
    assert!(
        meters(&off)[1].0 < 0.02,
        "its own sound is clean: {:?}",
        meters(&off)
    );
}

#[test]
fn the_push_follows_from_and_to_in_a_straight_line() {
    let cases = [
        (0.0, 25.0, 125.0, 0.0),
        (25.0, 25.0, 125.0, 0.0),
        (75.0, 25.0, 125.0, 0.5),
        (125.0, 25.0, 125.0, 1.0),
        (300.0, 25.0, 125.0, 1.0),
        (50.0, 50.0, 50.0, 1.0),
        (49.0, 50.0, 10.0, 0.0),
    ];
    for (rub, from, to, share) in cases {
        assert_eq!(
            share_at(rub, from, to),
            share,
            "{rub} between {from} and {to}"
        );
    }
    assert_eq!(push_at(0.0, 15.0, 25.0, 125.0, 75.0), 7.5);
    assert_eq!(push_fraction(-12.0), 0.0);
    assert_eq!(push_fraction(24.0), 1.0);
}

#[test]
fn the_input_level_pushes_every_band_alike() {
    // Input is the push into all three valves; with a rub low down the
    // top's lone tone is bent more for it, as much as with no rub.
    let sound = add(&tones(&LOW_RUB, 0.25, 2.0), &tones(&[2000.0], 0.25, 2.0));
    let hot = left(&mut with(&[OFF, (GAIN_IN, 12.0), (MATCH, 0.0)]), &sound);
    let cool = left(&mut with(&[OFF, (MATCH, 0.0)]), &sound);
    let more =
        db(added_over(seconds(&hot, 1.0, 2.0), 2000.0)
            / added_over(seconds(&cool, 1.0, 2.0), 2000.0));
    assert!(more > 6.0, "the top is bent {more:.1} dB more");
}

#[test]
fn a_picture_carries_the_partials_found_to_the_page() {
    let mut bytes = [0u8; PICTURE_BYTES];
    write_picture(&mut bytes, &[(440.0, 0.5), (466.25, 0.25)]);
    let json = picture_json(&bytes).unwrap();
    assert_eq!(json, r#"{"partials":[[440,-6],[466.25,-12]]}"#);
    assert!(picture_json(&bytes[..3]).is_none());
    let _ = (FROM, TO);
}

#[test]
fn the_reading_by_band_is_the_one_the_page_draws() {
    // ui/test.js holds the page to the same numbers.
    let some = [
        (110.0, 0.5),
        (123.5, 0.4),
        (440.0, 0.25),
        (466.16, 0.2),
        (4000.0, 0.1),
        (4130.0, 0.1),
    ];
    let read = sore_spot::roughness_by_band(&some, [250.0, 3500.0]);
    for (got, want) in read.iter().zip([0.919_333_7, 0.975_519_5, 0.942_654_8]) {
        assert!((got - want).abs() < 1e-6, "{read:?}");
    }
}
