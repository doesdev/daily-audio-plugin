//! What Kit Sides promises: that it is the kit's middle and sides and
//! nothing else. Written before the code that keeps each promise.

use kit::level::{db_to_gain, peak, to_fraction};
use kit::{Param, Plugin, Runner};
use kit_sides::{
    BALANCE, BYPASS, GUARD, KitSides, LISTEN, MID, MID_OUT, OUTPUT, SIDE, SIDE_OUT, SLOPE,
};
use kit_test::signals;

const RATE: f32 = 48_000.0;

fn with(settings: &[(usize, f64)]) -> Runner<KitSides> {
    let mut runner = Runner::<KitSides>::new(RATE, 1200);
    for &(index, plain) in settings {
        let p: &Param = &KitSides::PARAMS[index];
        runner.params[index] = p.normalized(plain);
    }
    runner
}

// Both channels out for a left and a right in, once settled.
fn settled(runner: &mut Runner<KitSides>, left: &[f32], right: &[f32]) -> (Vec<f32>, Vec<f32>) {
    settled_by(runner, left, right, 256)
}

// The same, in blocks of `block`.
fn settled_by(
    runner: &mut Runner<KitSides>,
    left: &[f32],
    right: &[f32],
    block: usize,
) -> (Vec<f32>, Vec<f32>) {
    let lead = vec![vec![0.0; RATE as usize / 2]; 2];
    runner.render(&lead, lead[0].len(), block);
    let mut out = runner.render(&[left.to_vec(), right.to_vec()], left.len(), block);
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
fn the_steeper_slope_takes_more_of_the_bass_and_less_of_what_is_over_it() {
    // A tone on the left alone, an octave under Sides from, two under
    // it and an octave over: how far down the sides are, in dB, at 12
    // and at 24 dB an octave. The middle is whole at either.
    let cases = [
        (60.0, -13.98, -24.61),
        (30.0, -24.61, -48.23),
        (240.0, -1.94, -0.53),
    ];
    for (hz, gentle, steep) in cases {
        let left = signals::sine(RATE, 2.0, hz, 0.5);
        let silent = vec![0.0; left.len()];
        for (slope, want) in [(0.0, gentle), (1.0, steep)] {
            let set = [(GUARD, 120.0), (SLOPE, slope)];
            let (l, r) = settled(&mut with(&set), &left, &silent);
            let pairs = || l[48_000..].iter().zip(&r[48_000..]);
            let mid = rms(&pairs().map(|(l, r)| (l + r) * 0.5).collect::<Vec<_>>());
            let side = rms(&pairs().map(|(l, r)| (l - r) * 0.5).collect::<Vec<_>>());
            let whole = rms(&left[48_000..]) * 0.5;
            let db = |level: f32| 20.0 * (level / whole).log10();
            assert!(
                (db(side) - want).abs() < 0.1,
                "{hz} Hz, {slope}: {}",
                db(side)
            );
            assert!(db(mid).abs() < 0.05, "{hz} Hz, {slope}: {}", db(mid));
        }
    }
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

// The picture's solid bars are read off the sound that left, whatever
// was set: each is the peak of its half over the last block.
#[test]
fn what_is_shown_going_out_is_what_goes_out() {
    let (left, right) = two();
    let cases: [&[(usize, f64)]; 8] = [
        &[],
        &[(BALANCE, -50.0)],
        &[(BALANCE, 50.0)],
        &[(LISTEN, 1.0)],
        &[(LISTEN, 2.0)],
        &[(GUARD, 300.0)],
        &[(OUTPUT, 6.0)],
        &[(OUTPUT, -12.0), (GUARD, 200.0), (BALANCE, -30.0)],
    ];
    // Whole blocks, so the last one is as long as was read.
    let n = left.len() / 256 * 256;
    for settings in cases {
        let mut runner = with(settings);
        let (l, r) = settled(&mut runner, &left[..n], &right[..n]);
        let last = n - 256..n;
        let half = |sign: f32| {
            let of: Vec<f32> = last.clone().map(|i| (l[i] + sign * r[i]) * 0.5).collect();
            to_fraction(peak(&of))
        };
        for (name, meter, want) in [
            ("middle", MID_OUT, half(1.0)),
            ("sides", SIDE_OUT, half(-1.0)),
        ] {
            let got = runner.meters()[meter];
            assert!(
                (got - want).abs() < 1e-3,
                "{settings:?}: the {name} went out at {want} and were shown at {got}"
            );
        }
    }
}

#[test]
fn a_bass_on_the_sides_is_shown_as_it_came_in_and_as_gone() {
    // 40 Hz, opposite on the two sides: all of it is on the sides.
    let left = signals::sine(RATE, 1.0, 40.0, 0.5);
    let right: Vec<f32> = left.iter().map(|v| -v).collect();
    // A block a whole turn long holds the tone's own peak.
    let read = |from: f64, output: f64| {
        let mut runner = with(&[(GUARD, from), (OUTPUT, output)]);
        settled_by(&mut runner, &left, &right, 1200);
        let meters = runner.meters();
        assert!(meters[MID] == 0.0 && meters[MID_OUT] == 0.0);
        (meters[SIDE], meters[SIDE_OUT])
    };
    let came_in = to_fraction(0.5);
    let near = |a: f64, b: f64| (a - b).abs() < 2e-3;
    let (side, out) = read(0.0, 0.0);
    assert!(near(side, came_in) && near(out, came_in), "{side} {out}");
    // Sides from at 300 Hz takes 35 dB off it, and what came in is
    // still said.
    let (side, out) = read(300.0, 0.0);
    assert!(near(side, came_in), "it came in at {side}");
    let want = to_fraction(0.5 * 1600.0 / 91_600.0);
    assert!((out - want).abs() < 0.01, "shown going out at {out}");
    // And Output moves it.
    let (side, out) = read(0.0, 6.0);
    assert!(near(side, came_in), "it came in at {side}");
    assert!(near(out, to_fraction(0.5 * db_to_gain(6.0))), "{out}");
}

#[test]
fn bypassed_each_half_is_shown_going_out_as_it_came_in() {
    let (left, right) = two();
    let mut runner = with(&[(BALANCE, -100.0), (OUTPUT, -12.0), (BYPASS, 1.0)]);
    settled(&mut runner, &left, &right);
    let meters = runner.meters();
    assert!(meters[SIDE] > 0.0);
    assert_eq!(meters[MID_OUT], meters[MID]);
    assert_eq!(meters[SIDE_OUT], meters[SIDE]);
}
