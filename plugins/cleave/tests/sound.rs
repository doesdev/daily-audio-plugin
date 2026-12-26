//! What Cleave itself promises: written before the code that keeps
//! each promise.

use cleave::{
    Cleave, EVENS, GLIDE, IRON_DRIVE, IRON_GRIP, KEY, MATCH, MIX, OUTPUT, RIGHT, SPLIT, VALVE,
    note_fraction, sides_at,
};
use kit::{Param, Plugin, Runner};
use kit_test::signals;

const RATE: f32 = 48_000.0;
const SECOND: usize = RATE as usize;
// A note whose period is a whole number of samples, so a window of
// whole periods reads each harmonic alone.
const NOTE: f32 = 200.0;
const PERIOD: usize = 240;

// A runner with each named setting at a value in its own terms.
fn with(settings: &[(usize, f64)]) -> Runner<Cleave> {
    let mut runner = Runner::<Cleave>::new(RATE, 256);
    for &(index, plain) in settings {
        let p: &Param = &Cleave::PARAMS[index];
        runner.params[index] = p.normalized(plain);
    }
    runner.settle();
    runner
}

// Renders a mono `input` on both sides, after half a second of
// silence to settle the settings, and gives back both sides.
fn both(runner: &mut Runner<Cleave>, input: &[f32]) -> Vec<Vec<f32>> {
    let lead = vec![vec![0.0; SECOND / 2]; 2];
    runner.render(&lead, lead[0].len(), 256);
    runner.render(&[input.to_vec(), input.to_vec()], input.len(), 256)
}

// The same with a sidechain beside it.
fn keyed(runner: &mut Runner<Cleave>, input: &[f32], key: &[f32]) -> Vec<Vec<f32>> {
    let lead = vec![vec![0.0; SECOND / 2]; 4];
    runner.render(&lead, lead[0].len(), 256);
    let all = vec![input.to_vec(), input.to_vec(), key.to_vec(), key.to_vec()];
    runner.render(&all, input.len(), 256)
}

fn rms(x: &[f32]) -> f32 {
    (x.iter().map(|s| s * s).sum::<f32>() / x.len().max(1) as f32).sqrt()
}

fn db(ratio: f32) -> f32 {
    20.0 * ratio.max(1e-12).log10()
}

// A note at `hz` with its first eight harmonics, each as loud as one
// over its number, for `n` samples, with soft edges.
fn note(hz: f32, n: usize) -> Vec<f32> {
    (0..n)
        .map(|i| {
            let t = i as f32 / RATE;
            let edge = (t / 0.02).min((n - i) as f32 / RATE / 0.02).min(1.0);
            let wave: f32 = (1..=8)
                .map(|k| (std::f32::consts::TAU * hz * k as f32 * t).sin() / k as f32)
                .sum();
            0.25 * edge * wave
        })
        .collect()
}

// How loud harmonic `k` of `NOTE` is in `x` from `from` seconds, over
// fifty whole periods, as an amplitude.
fn harmonic(x: &[f32], k: usize, from: f32) -> f32 {
    let a = (from * RATE) as usize;
    let n = PERIOD * 50;
    let (re, im) = (0..n).fold((0.0f64, 0.0f64), |(re, im), i| {
        let w = std::f64::consts::TAU * (k * i) as f64 / PERIOD as f64;
        let s = x[a + i] as f64;
        (re + s * w.cos(), im + s * w.sin())
    });
    (2.0 * (re * re + im * im).sqrt() / n as f64) as f32
}

// For each harmonic one to eight, how far under it stands on the side
// it should not be on than on the side it should, in dB: evens on
// `evens`, odds on the other.
fn parted_by(out: &[Vec<f32>], evens: usize, from: f32) -> Vec<f32> {
    (1..=8)
        .map(|k| {
            let own = if k % 2 == 0 { evens } else { 1 - evens };
            db(harmonic(&out[1 - own], k, from) / harmonic(&out[own], k, from))
        })
        .collect()
}

#[test]
fn a_harmonic_is_all_on_its_own_side_and_between_them_the_sides_are_combs() {
    let cases = [
        // ratio, split, parted, evens left, left, right
        (2.0, 1.0, 1.0, true, 2.0, 0.0),
        (4.0, 1.0, 1.0, true, 2.0, 0.0),
        (1.0, 1.0, 1.0, true, 0.0, 2.0),
        (3.0, 1.0, 1.0, false, 2.0, 0.0),
        (2.0, 1.0, 1.0, false, 0.0, 2.0),
        (2.0, 0.0, 1.0, true, 1.0, 1.0),
        (3.0, 1.0, 0.0, true, 1.0, 1.0),
        (2.0, 0.5, 1.0, true, 1.5, 0.5),
        // Half way between, a quarter turn: both sides alike.
        (1.5, 1.0, 1.0, true, 2f32.sqrt(), 2f32.sqrt()),
    ];
    for (ratio, split, parted, left, l, r) in cases {
        let (a, b) = sides_at(ratio, split, parted, left);
        assert!(
            (a - l).abs() < 1e-5 && (b - r).abs() < 1e-5,
            "at {ratio}: ({a}, {b}), not ({l}, {r})"
        );
    }
}

#[test]
fn the_note_meter_is_evenly_in_octaves() {
    assert_eq!(note_fraction(82.4), 0.0);
    assert_eq!(note_fraction(1200.0), 1.0);
    let octave = note_fraction(164.8) - note_fraction(82.4);
    assert!((note_fraction(440.0) - note_fraction(220.0) - octave).abs() < 1e-5);
}

#[test]
fn a_held_note_has_its_even_harmonics_on_one_side_and_its_odd_on_the_other() {
    let mut runner = with(&[]);
    let out = both(&mut runner, &note(NOTE, SECOND * 2));
    let parted = parted_by(&out, 0, 1.0);
    assert!(
        parted.iter().all(|&d| d < -25.0),
        "each harmonic against itself on the wrong side: {parted:?} dB"
    );
}

#[test]
fn evens_to_right_turns_it_round() {
    let mut runner = with(&[(EVENS, RIGHT as f64)]);
    let out = both(&mut runner, &note(NOTE, SECOND * 2));
    let parted = parted_by(&out, 1, 1.0);
    assert!(parted.iter().all(|&d| d < -25.0), "{parted:?} dB");
}

#[test]
fn pushed_hard_each_side_keeps_its_own_harmonics() {
    // The valve's curve and the core's both bend a great deal here,
    // and every harmonic they make lands on the side it belongs to.
    let mut runner = with(&[(VALVE, 18.0), (IRON_DRIVE, 100.0)]);
    let out = both(&mut runner, &note(NOTE, SECOND * 2));
    let parted = parted_by(&out, 0, 1.0);
    assert!(parted.iter().all(|&d| d < -25.0), "{parted:?} dB");
    // And they did bend: the odd side has a ninth harmonic the note
    // never had, and none of the tenth.
    let ninth = harmonic(&out[1], 9, 1.0);
    let tenth = harmonic(&out[1], 10, 1.0);
    assert!(
        db(ninth / harmonic(&out[1], 1, 1.0)) > -60.0,
        "no ninth made"
    );
    assert!(db(tenth / ninth) < -25.0, "the iron made even harmonics");
}

#[test]
fn a_core_gripped_off_centre_gives_the_odd_side_even_harmonics() {
    // Grip is how a person lets a little of the other side's kind in.
    let second = |grip: f64| {
        let mut runner = with(&[(IRON_DRIVE, 100.0), (IRON_GRIP, grip)]);
        let out = both(&mut runner, &note(NOTE, SECOND * 2));
        db(harmonic(&out[1], 2, 1.0) / harmonic(&out[1], 1, 1.0))
    };
    let (loose, gripped) = (second(0.0), second(100.0));
    assert!(
        loose < -40.0,
        "ungripped, the odd side's second is {loose} dB"
    );
    assert!(
        gripped > -40.0,
        "gripped, the odd side's second is {gripped} dB"
    );
}

#[test]
fn at_no_split_the_two_sides_are_the_same() {
    let mut runner = with(&[(SPLIT, 0.0)]);
    let out = both(&mut runner, &note(NOTE, SECOND * 2));
    let side: Vec<f32> = out[0].iter().zip(&out[1]).map(|(l, r)| l - r).collect();
    assert!(rms(&side) < 1e-6, "the sides differ by {}", rms(&side));
}

#[test]
fn what_is_heard_in_mono_is_the_note_as_it_came_in_with_the_colours_at_rest() {
    let mut runner = with(&[(VALVE, -12.0), (IRON_DRIVE, 0.0)]);
    let late = runner.latency() as usize;
    let input = note(NOTE, SECOND * 2);
    let out = both(&mut runner, &input);
    let (a, b) = (SECOND, SECOND * 3 / 2);
    let mono: Vec<f32> = (a..b).map(|i| (out[0][i] + out[1][i]) * 0.5).collect();
    let error: Vec<f32> = (a..b)
        .map(|i| (out[0][i] + out[1][i]) * 0.5 - input[i - late])
        .collect();
    assert!(
        db(rms(&error) / rms(&mono)) < -40.0,
        "mono is {} dB off the note",
        db(rms(&error) / rms(&mono))
    );
}

#[test]
fn a_sound_with_no_note_is_left_in_the_middle() {
    let mut runner = with(&[]);
    let noise: Vec<f32> = signals::white(RATE, 2.0).iter().map(|x| x * 0.3).collect();
    let out = both(&mut runner, &noise);
    let side: Vec<f32> = out[0]
        .iter()
        .zip(&out[1])
        .map(|(l, r)| (l - r) * 0.5)
        .collect();
    let mid: Vec<f32> = out[0]
        .iter()
        .zip(&out[1])
        .map(|(l, r)| (l + r) * 0.5)
        .collect();
    let width = db(rms(&side) / rms(&mid));
    assert!(width < -30.0, "noise was spread {width} dB wide");
}

#[test]
fn a_new_note_is_followed_within_its_glide() {
    let mut runner = with(&[(GLIDE, 15.0)]);
    let mut input = note(NOTE * 1.5, SECOND);
    input.extend(note(NOTE, SECOND * 2));
    let out = both(&mut runner, &input);
    // Half a second into the second note, which began a second in.
    let parted = parted_by(&out, 0, 1.5);
    assert!(parted.iter().all(|&d| d < -25.0), "{parted:?} dB");
}

#[test]
fn a_note_on_the_sidechain_cuts_this_track() {
    // A note with no pitch of its own, noise, is cut by the key's.
    let noise: Vec<f32> = signals::white(RATE, 2.0).iter().map(|x| x * 0.3).collect();
    let key = note(NOTE, SECOND * 2);
    let mut on = with(&[(KEY, 1.0)]);
    let out = keyed(&mut on, &noise, &key);
    let (a, b) = (SECOND, SECOND * 2 - 1000);
    let side: Vec<f32> = (a..b).map(|i| (out[0][i] - out[1][i]) * 0.5).collect();
    let mid: Vec<f32> = (a..b).map(|i| (out[0][i] + out[1][i]) * 0.5).collect();
    let width = db(rms(&side) / rms(&mid));
    // Noise cut by a note's combs is spread as wide as it is high.
    assert!(width > -6.0, "keyed, the noise is only {width} dB wide");
    // And the key itself is never heard.
    let mut silent = with(&[(KEY, 1.0)]);
    let quiet = keyed(&mut silent, &vec![0.0; SECOND * 2], &key);
    assert!(rms(&quiet[0]) < 1e-6 && rms(&quiet[1]) < 1e-6);
}

#[test]
fn with_the_sidechain_on_and_nothing_on_it_nothing_is_cut() {
    let mut runner = with(&[(KEY, 1.0)]);
    let out = keyed(&mut runner, &note(NOTE, SECOND * 2), &vec![0.0; SECOND * 2]);
    let side: Vec<f32> = out[0].iter().zip(&out[1]).map(|(l, r)| l - r).collect();
    assert!(rms(&side) < 1e-6, "the sides differ by {}", rms(&side));
}

#[test]
fn dry_is_the_input_at_the_output_level() {
    let mut runner = with(&[(MIX, 0.0), (OUTPUT, -6.0)]);
    let late = runner.latency() as usize;
    let input = note(NOTE, SECOND);
    let out = both(&mut runner, &input);
    let gain = 10f32.powf(-6.0 / 20.0);
    let worst = (late..input.len())
        .map(|i| (out[0][i] - input[i - late] * gain).abs())
        .fold(0.0f32, f32::max);
    assert!(worst < 1e-4, "dry is off by {worst}");
}

#[test]
fn matched_it_goes_out_as_loud_as_it_came_in() {
    let mut runner = with(&[(MATCH, 1.0), (VALVE, 18.0), (IRON_DRIVE, 100.0)]);
    let input = note(NOTE, SECOND * 3);
    let out = both(&mut runner, &input);
    let (a, b) = (SECOND * 2, SECOND * 3 - 2000);
    let came = (rms(&input[a..b]) * rms(&input[a..b]) * 2.0).sqrt();
    let went = (rms(&out[0][a..b]).powi(2) + rms(&out[1][a..b]).powi(2)).sqrt();
    let off = db(went / came);
    assert!(off.abs() < 1.0, "matched, it is {off} dB off");
}

#[test]
fn what_the_valve_leaves_standing_is_taken_off() {
    use kit_test::checks::the_bend_leaves_no_offset;
    // As it opens, and pushed into a valve set as lopsided as it goes.
    the_bend_leaves_no_offset::<Cleave>(&[]);
    the_bend_leaves_no_offset::<Cleave>(&[
        (cleave::GAIN_IN, 12.0),
        (cleave::TUBE_STAGE, 0.0),
        (cleave::TUBE_BIAS, 60.0),
        (cleave::TUBE_GRID, 60.0),
        (cleave::TUBE_BLOOM, 40.0),
    ]);
}
