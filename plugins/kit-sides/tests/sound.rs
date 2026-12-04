//! What Kit Sides promises: that it is the kit's middle and sides and
//! nothing else. Written before the code that keeps each promise.

use kit::{Param, Plugin, Runner};
use kit_sides::{BALANCE, GUARD, KitSides, LISTEN, OUTPUT};
use kit_test::signals;

const RATE: f32 = 48_000.0;

fn with(settings: &[(usize, f64)]) -> Runner<KitSides> {
    let mut runner = Runner::<KitSides>::new(RATE, 256);
    for &(index, plain) in settings {
        let p: &Param = &KitSides::PARAMS[index];
        runner.params[index] = p.normalized(plain);
    }
    runner
}

// Both channels out for a left and a right in, once settled.
fn settled(runner: &mut Runner<KitSides>, left: &[f32], right: &[f32]) -> (Vec<f32>, Vec<f32>) {
    let lead = vec![vec![0.0; RATE as usize / 2]; 2];
    runner.render(&lead, lead[0].len(), 256);
    let mut out = runner.render(&[left.to_vec(), right.to_vec()], left.len(), 256);
    let right = out.remove(1);
    (out.remove(0), right)
}

fn rms(x: &[f32]) -> f32 {
    (x.iter().map(|s| s * s).sum::<f32>() / x.len() as f32).sqrt()
}

fn worst(a: &[f32], b: impl Iterator<Item = f32>) -> f32 {
    a.iter()
        .zip(b)
        .map(|(a, b)| (a - b).abs())
        .fold(0.0, f32::max)
}

// A voice on the left and a tone on the right: nothing alike.
fn two() -> (Vec<f32>, Vec<f32>) {
    let left = signals::sung(RATE);
    let right = signals::sine(RATE, left.len() as f32 / RATE, 330.0, 0.3);
    let n = left.len().min(right.len());
    (left[..n].to_vec(), right[..n].to_vec())
}

#[test]
fn at_rest_what_goes_in_comes_out() {
    let (left, right) = two();
    let (l, r) = settled(&mut with(&[]), &left, &right);
    assert!(worst(&l, left.iter().copied()) < 1e-6);
    assert!(worst(&r, right.iter().copied()) < 1e-6);
}

#[test]
fn listening_to_one_half_plays_that_half_alone() {
    let (left, right) = two();
    // The middle is what the two sides share: it comes out of both.
    let (l, r) = settled(&mut with(&[(LISTEN, 1.0)]), &left, &right);
    let mid = || left.iter().zip(&right).map(|(l, r)| (l + r) * 0.5);
    assert!(worst(&l, mid()) < 1e-5 && worst(&r, mid()) < 1e-5);
    // The sides are what differs: the same out of each, turned over.
    let (l, r) = settled(&mut with(&[(LISTEN, 2.0)]), &left, &right);
    let side = || left.iter().zip(&right).map(|(l, r)| (l - r) * 0.5);
    assert!(worst(&l, side()) < 1e-5);
    assert!(worst(&r, side().map(|s| -s)) < 1e-5);
}

#[test]
fn balance_turns_one_half_down_and_never_the_other_up() {
    let (left, right) = two();
    let halves = |l: &[f32], r: &[f32]| {
        let mid: Vec<f32> = l.iter().zip(r).map(|(l, r)| (l + r) * 0.5).collect();
        let side: Vec<f32> = l.iter().zip(r).map(|(l, r)| (l - r) * 0.5).collect();
        (rms(&mid), rms(&side))
    };
    let (mid_in, side_in) = halves(&left, &right);
    for (balance, want_mid, want_side) in [
        (-100.0, 1.0, 0.0),
        (-50.0, 1.0, 0.25),
        (0.0, 1.0, 1.0),
        (50.0, 0.25, 1.0),
        (100.0, 0.0, 1.0),
    ] {
        let (l, r) = settled(&mut with(&[(BALANCE, balance)]), &left, &right);
        let (mid, side) = halves(&l, &r);
        assert!(
            (mid / mid_in - want_mid).abs() < 0.01 && (side / side_in - want_side).abs() < 0.01,
            "balance {balance}: middle {} and sides {} of what came in",
            mid / mid_in,
            side / side_in
        );
    }
}

#[test]
fn sides_from_keeps_the_bass_in_the_middle_and_leaves_the_rest() {
    // A tone on the left alone is half middle and half sides.
    let level = |hz: f32, from: f64| {
        let left = signals::sine(RATE, 1.0, hz, 0.5);
        let silent = vec![0.0; left.len()];
        let (l, r) = settled(&mut with(&[(GUARD, from)]), &left, &silent);
        let side: Vec<f32> = l.iter().zip(&r).map(|(l, r)| (l - r) * 0.5).collect();
        let mid: Vec<f32> = l.iter().zip(&r).map(|(l, r)| (l + r) * 0.5).collect();
        (rms(&mid[4800..]), rms(&side[4800..]))
    };
    let (mid, side) = level(40.0, 0.0);
    assert!(
        (side / mid - 1.0).abs() < 0.01,
        "with no guard: {mid} and {side}"
    );
    // With the sides starting at 120 Hz, a 40 Hz tone has lost nine
    // tenths of its sides and none of its middle.
    let (guarded_mid, guarded_side) = level(40.0, 120.0);
    assert!(
        guarded_side < side * 0.11,
        "40 Hz: sides {guarded_side} of {side}"
    );
    assert!(
        (guarded_mid / mid - 1.0).abs() < 0.01,
        "40 Hz: middle {guarded_mid} of {mid}"
    );
    // And a 2 kHz tone has lost nothing of either.
    let (high_mid, high_side) = level(2000.0, 120.0);
    assert!(
        (high_side / high_mid - 1.0).abs() < 0.01,
        "2 kHz: {high_mid} and {high_side}"
    );
}

#[test]
fn a_sound_in_the_middle_has_nothing_on_the_sides_whatever_is_set() {
    let voice = signals::sung(RATE);
    let (l, r) = settled(&mut with(&[(LISTEN, 2.0), (GUARD, 200.0)]), &voice, &voice);
    assert!(rms(&l) < 1e-6 && rms(&r) < 1e-6);
    let (l, r) = settled(
        &mut with(&[(BALANCE, -100.0), (GUARD, 200.0)]),
        &voice,
        &voice,
    );
    assert!((rms(&l) / rms(&voice) - 1.0).abs() < 0.01);
    assert!(worst(&l, r.iter().copied()) < 1e-6);
}

#[test]
fn the_output_is_the_level_after_everything() {
    let (left, right) = two();
    let (l, _) = settled(&mut with(&[(OUTPUT, -6.0)]), &left, &right);
    assert!((rms(&l) / rms(&left) - 0.501).abs() < 0.01);
}

#[test]
fn it_adds_no_latency() {
    assert_eq!(with(&[(GUARD, 300.0)]).latency(), 0);
}
