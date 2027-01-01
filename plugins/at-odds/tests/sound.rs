//! What At Odds itself promises: written before the code that keeps
//! each promise.

use at_odds::odds::{MOST_SHOWN, out_for, rub_of};
use at_odds::{
    APART, AtOdds, FALL, FRAME, FROM, MATCH, MIX, PARTNERS, PITCHES, PLACES, RISE, SIZES, TO,
    partner_fraction, pitch_fraction,
};
use kit::{Param, Plugin, Runner, Transport};
use kit_test::signals;

const RATE: f32 = 48_000.0;

fn with(settings: &[(usize, f64)]) -> Runner<AtOdds> {
    let mut runner = Runner::<AtOdds>::new(RATE, 256);
    for &(index, plain) in settings {
        let p: &Param = &AtOdds::PARAMS[index];
        runner.params[index] = p.normalized(plain);
    }
    runner.settle();
    runner
}

// `left` and `right` in, and both sides of what comes out, with the
// lateness taken off so that it lies over what went in.
fn through(settings: &[(usize, f64)], left: &[f32], right: &[f32]) -> Vec<Vec<f32>> {
    let mut runner = with(settings);
    let late = runner.latency() as usize;
    let pad = vec![0.0; late];
    let (left, right) = ([left, &pad].concat(), [right, &pad].concat());
    let out = runner.render(&[left.clone(), right], left.len(), 256);
    out.iter().map(|side| side[late..].to_vec()).collect()
}

fn both(settings: &[(usize, f64)], input: &[f32]) -> Vec<Vec<f32>> {
    through(settings, input, input)
}

fn add(parts: &[Vec<f32>]) -> Vec<f32> {
    (0..parts[0].len())
        .map(|i| parts.iter().map(|p| p[i]).sum())
        .collect()
}

// Pure tones at `hzs`, each at `gain`.
fn tones(hzs: &[f32], seconds: f32, gain: f32) -> Vec<f32> {
    add(&hzs
        .iter()
        .map(|hz| signals::sine(RATE, seconds, *hz, gain))
        .collect::<Vec<_>>())
}

// A note at `hz` with six overtones, each the next whole multiple and
// quieter as it goes up.
fn note(hz: f32, seconds: f32, gain: f32) -> Vec<f32> {
    add(&(1..=6)
        .map(|k| signals::sine(RATE, seconds, hz * k as f32, gain / k as f32))
        .collect::<Vec<_>>())
}

fn db(ratio: f64) -> f64 {
    20.0 * ratio.max(1e-12).log10()
}

// How loud the tone at `hz` is in `x` from `from` to `to` seconds,
// whatever else is playing.
fn level_at(x: &[f32], hz: f32, from: f32, to: f32) -> f64 {
    let (a, b) = ((from * RATE) as usize, (to * RATE) as usize);
    let (re, im) = x[a..b]
        .iter()
        .enumerate()
        .fold((0.0f64, 0.0f64), |(re, im), (i, s)| {
            let turn = std::f64::consts::TAU * hz as f64 * (a + i) as f64 / RATE as f64;
            (re + *s as f64 * turn.cos(), im + *s as f64 * turn.sin())
        });
    2.0 * (re * re + im * im).sqrt() / (b - a) as f64
}

// How much louder the tone at `hz` is on the left than on the right,
// in dB, from `from` to `to` seconds of `out`.
fn lean_between(out: &[Vec<f32>], hz: f32, from: f32, to: f32) -> f64 {
    db(level_at(&out[0], hz, from, to) / level_at(&out[1], hz, from, to))
}

// The same over the last second.
fn leans_left(out: &[Vec<f32>], hz: f32) -> f64 {
    let end = out[0].len() as f32 / RATE;
    lean_between(out, hz, end - 1.0, end)
}

fn rms(x: &[f32]) -> f64 {
    (x.iter().map(|s| (*s as f64).powi(2)).sum::<f64>() / x.len().max(1) as f64).sqrt()
}

// The middle and the sides of `out`, each from `from` seconds on.
fn halves(out: &[Vec<f32>], from: f32) -> (Vec<f32>, Vec<f32>) {
    let a = (from * RATE) as usize;
    out[0][a..]
        .iter()
        .zip(&out[1][a..])
        .map(|(l, r)| ((l + r) * 0.5, (l - r) * 0.5))
        .unzip()
}

// A semitone apart at A4: 26 Hz, about where two partials there rub
// most.
const A: f32 = 440.0;
const B_FLAT: f32 = 466.16;

#[test]
fn two_partials_that_rub_are_put_on_opposite_sides() {
    let out = both(&[], &tones(&[A, B_FLAT], 3.0, 0.2));

    let (a, b) = (leans_left(&out, A), leans_left(&out, B_FLAT));
    assert!(a.abs() > 9.0, "A leans {a} dB left");
    assert!(b.abs() > 9.0, "B flat leans {b} dB left");
    assert!(a * b < 0.0, "both lean the same way: {a} and {b} dB");
}

#[test]
fn partials_that_agree_stay_in_the_middle() {
    let cases = [
        ("a fifth", [A, 660.0]),
        ("an octave", [A, 880.0]),
        ("a tenth", [A, 1108.7]),
    ];
    for (what, hzs) in cases {
        let out = both(&[(APART, 100.0)], &tones(&hzs, 3.0, 0.2));
        for hz in hzs {
            let lean = leans_left(&out, hz);
            assert!(lean.abs() < 1.0, "in {what}, {hz} Hz leans {lean} dB left");
        }
    }
}

#[test]
fn a_note_alone_stays_in_the_middle() {
    let out = both(&[(APART, 100.0)], &note(220.0, 3.0, 0.3));
    let (mid, side) = halves(&out, 1.0);

    let apart = db(rms(&side) / rms(&mid));
    assert!(apart < -30.0, "the sides are {apart} dB against the middle");
}

#[test]
fn a_partial_that_rubs_with_nothing_stays_where_it_is_while_a_pair_parts() {
    let out = both(&[(APART, 100.0)], &tones(&[A, B_FLAT, 1500.0], 3.0, 0.15));

    let alone = leans_left(&out, 1500.0);
    assert!(alone.abs() < 1.0, "the partial alone leans {alone} dB left");
    let pair = leans_left(&out, A)
        .abs()
        .min(leans_left(&out, B_FLAT).abs());
    assert!(pair > 9.0, "the pair leans only {pair} dB");
}

#[test]
fn a_run_of_close_partials_goes_left_right_left() {
    // A cluster of four semitones: each rubs with the next.
    let hzs = [A, B_FLAT, 493.88, 523.25];
    let out = both(&[(APART, 100.0)], &tones(&hzs, 3.0, 0.12));
    let leans: Vec<f64> = hzs.iter().map(|hz| leans_left(&out, *hz)).collect();

    for pair in leans.windows(2) {
        assert!(
            pair[0] * pair[1] < 0.0,
            "neighbours lean the same way: {leans:?}"
        );
    }
    assert!(
        leans.iter().all(|l| l.abs() > 4.0),
        "some stay near the middle: {leans:?}"
    );
}

#[test]
fn in_mono_it_is_the_sound_as_it_came_in() {
    let input = add(&[
        tones(&[A, B_FLAT, 1500.0], 3.0, 0.15),
        note(196.0, 3.0, 0.2),
    ]);
    let out = both(&[(APART, 100.0), (FROM, 0.0), (TO, 10.0)], &input);

    let worst = out[0]
        .iter()
        .zip(&out[1])
        .zip(&input)
        .map(|((l, r), x)| ((l + r) * 0.5 - x).abs())
        .fold(0.0f32, f32::max);
    assert!(worst < 1e-5, "mono is {worst} off what came in");
}

#[test]
fn with_nothing_apart_it_is_the_sound_as_it_came_in() {
    let left = tones(&[A, B_FLAT], 2.0, 0.2);
    let right = tones(&[300.0, B_FLAT], 2.0, 0.2);
    let out = through(&[(APART, 0.0)], &left, &right);

    for (got, want) in out.iter().zip([&left, &right]) {
        let worst = got
            .iter()
            .zip(want.iter())
            .map(|(a, b)| (a - b).abs())
            .fold(0.0f32, f32::max);
        assert!(worst < 1e-5, "a side is {worst} off what came in");
    }
}

#[test]
fn what_was_on_the_sides_already_is_kept() {
    // A tone on the left alone, rubbing with nothing.
    let left = signals::sine(RATE, 2.0, 1000.0, 0.3);
    let right = vec![0.0; left.len()];
    let out = through(&[(APART, 100.0)], &left, &right);

    // Away from where it starts and stops, whose edges spill over
    // many pitches for a frame.
    let worst = out[1][(0.3 * RATE) as usize..(1.6 * RATE) as usize]
        .iter()
        .map(|s| s.abs())
        .fold(0.0f32, f32::max);
    assert!(
        worst < 1e-4,
        "the right, silent going in, comes out at {worst}"
    );
}

#[test]
fn further_apart_puts_the_pair_further_apart() {
    let input = tones(&[A, B_FLAT], 3.0, 0.2);
    let near = leans_left(&both(&[(APART, 30.0)], &input), A).abs();
    let far = leans_left(&both(&[(APART, 90.0)], &input), A).abs();

    assert!(near > 1.0, "at 30% the pair leans {near} dB");
    assert!(far > near + 6.0, "at 90% it leans {far} dB, at 30% {near}");
}

#[test]
fn a_rub_under_from_parts_nothing() {
    let out = both(
        &[(APART, 100.0), (FROM, 100.0), (TO, 100.0)],
        &tones(&[A, B_FLAT], 3.0, 0.2),
    );

    let lean = leans_left(&out, A);
    assert!(
        lean.abs() < 1.0,
        "with From at the top, A leans {lean} dB left"
    );
}

#[test]
fn a_partial_keeps_its_side_while_it_rubs() {
    let out = both(&[(APART, 100.0)], &tones(&[A, B_FLAT], 6.0, 0.2));
    let leans: Vec<f64> = (1..6)
        .map(|s| lean_between(&out, A, s as f32, s as f32 + 0.5))
        .collect();

    assert!(
        leans.iter().all(|l| l * leans[0] > 0.0 && l.abs() > 9.0),
        "A leans {leans:?} dB left, second by second"
    );
}

// A pair that starts to rub half way through, and how far A leans
// 0.3 s after, against where it ends.
fn after_it_starts(rise: f64) -> f64 {
    let calm = signals::sine(RATE, 4.0, A, 0.2);
    let mut late = signals::sine(RATE, 4.0, B_FLAT, 0.2);
    late[..(2.0 * RATE) as usize].fill(0.0);
    let out = both(&[(APART, 100.0), (RISE, rise)], &add(&[calm, late]));
    lean_between(&out, A, 2.2, 2.4).abs() / lean_between(&out, A, 3.5, 4.0).abs()
}

#[test]
fn a_partial_goes_out_within_rise() {
    let quick = after_it_starts(20.0);
    let slow = after_it_starts(1000.0);
    assert!(
        quick > 0.7,
        "with a quick Rise it is {quick} of the way out"
    );
    assert!(
        slow < 0.5,
        "with a slow Rise it is already {slow} of the way out"
    );
}

#[test]
fn a_partial_comes_back_within_fall_once_it_rubs_with_nothing() {
    let back = |fall: f64| {
        let calm = signals::sine(RATE, 4.0, A, 0.2);
        let mut gone = signals::sine(RATE, 4.0, B_FLAT, 0.2);
        gone[(2.0 * RATE) as usize..].fill(0.0);
        let out = both(&[(APART, 100.0), (FALL, fall)], &add(&[calm, gone]));
        lean_between(&out, A, 2.6, 3.0).abs()
    };
    let (quick, slow) = (back(50.0), back(4000.0));
    assert!(quick < 1.0, "with a quick Fall A still leans {quick} dB");
    assert!(slow > 4.0, "with a slow Fall A leans only {slow} dB");
}

#[test]
fn matched_it_goes_out_as_loud_as_it_came_in() {
    let input = tones(&[A, B_FLAT, 493.88], 3.0, 0.15);
    let out = both(&[(APART, 100.0), (MATCH, 1.0), (MIX, 100.0)], &input);
    let a = RATE as usize;

    let went = (rms(&out[0][a..]).powi(2) + rms(&out[1][a..]).powi(2)).sqrt();
    let came = rms(&input[a..]) * 2f64.sqrt();
    let off = db(went / came);
    assert!(off.abs() < 1.0, "it goes out {off} dB louder");
}

#[test]
fn with_no_mix_it_is_the_sound_as_it_came_in() {
    let input = tones(&[A, B_FLAT], 2.0, 0.2);
    let out = both(&[(APART, 100.0), (MIX, 0.0)], &input);
    let (_, side) = halves(&out, 0.5);
    assert!(
        rms(&side) < 1e-4,
        "the sides are {} with no mix",
        rms(&side)
    );
}

#[test]
fn the_rub_of_a_pair_is_one_at_its_worst_and_less_either_side() {
    // Sethares' curve, as the kit has it, at its top at A4.
    let worst = (220..320)
        .map(|d| rub_of(440.0, 1.0, 440.0 + d as f64 * 0.1, 1.0))
        .fold(0.0, f64::max);
    assert!((worst - 1.0).abs() < 0.02, "the worst pair reads {worst}");
    assert!(rub_of(440.0, 1.0, 660.0, 1.0) < 0.02, "a fifth reads rough");
    assert!(
        rub_of(440.0, 1.0, 441.0, 1.0) < 0.3,
        "a slow beat reads rough"
    );
    let soft = rub_of(440.0, 1.0, 466.0, 0.25);
    assert!(
        (soft - rub_of(440.0, 1.0, 466.0, 1.0) * 0.5).abs() < 1e-9,
        "a quieter partner"
    );
    let cases = [
        (0.1, 0.2, 0.6, 0.0),
        (0.4, 0.2, 0.6, 0.5),
        (0.9, 0.2, 0.6, 1.0),
        (0.3, 0.3, 0.3, 1.0),
    ];
    for (rub, from, to, out) in cases {
        let got = out_for(rub, from, to);
        assert!(
            (got - out).abs() < 1e-9,
            "a rub of {rub} between {from} and {to} takes it {got} out"
        );
    }
}

// What the meters tell the page of the last block of `input`.
fn told(settings: &[(usize, f64)], input: &[f32]) -> Vec<f64> {
    let mut runner = with(settings);
    for chunk in input.chunks(256) {
        runner.run(
            chunk.len(),
            Transport::default(),
            |_, s, into| into.copy_from_slice(&chunk[s..s + into.len()]),
            |_, _, _| {},
            |_| {},
        );
    }
    runner.meters().to_vec()
}

#[test]
fn the_page_is_told_of_each_pair_and_which_way_each_partial_went() {
    let meters = told(&[(APART, 100.0)], &tones(&[A, B_FLAT, 1500.0], 3.0, 0.15));
    let heard: Vec<usize> = (0..MOST_SHOWN)
        .filter(|i| meters[SIZES + i] > 0.0)
        .collect();
    assert_eq!(heard.len(), 3, "told of {} partials", heard.len());
    let near = |hz: f64| {
        heard
            .iter()
            .copied()
            .find(|i| (meters[PITCHES + i] - pitch_fraction(hz)).abs() < 0.005)
            .unwrap_or_else(|| panic!("no partial at {hz} Hz"))
    };
    let (a, b, alone) = (near(A as f64), near(B_FLAT as f64), near(1500.0));
    assert!(a < b && b < alone, "not lowest first");

    assert_eq!(meters[PARTNERS + a], partner_fraction(Some(b)));
    assert_eq!(meters[PARTNERS + b], partner_fraction(Some(a)));
    assert_eq!(meters[PARTNERS + alone], partner_fraction(None));
    let (pa, pb) = (meters[PLACES + a] - 0.5, meters[PLACES + b] - 0.5);
    assert!(
        pa * pb < 0.0 && pa.abs() > 0.3,
        "they stand at {pa} and {pb}"
    );
    assert!((meters[PLACES + alone] - 0.5).abs() < 0.02);
}

// The page reads the meters the same way (`ui/odds.js`).
#[test]
fn a_pitch_and_a_partner_are_read_on_the_page_as_they_are_sent() {
    let pitches = [
        (40.0, 0.0),
        (80.0, 1.0 / 7.0),
        (440.0, 0.494_204_5),
        (5120.0, 1.0),
        (9000.0, 1.0),
    ];
    for (hz, fraction) in pitches {
        assert!((pitch_fraction(hz) - fraction).abs() < 1e-6, "{hz} Hz");
    }
    let partners = [(None, 0.0), (Some(0), 1.0 / 12.0), (Some(11), 1.0)];
    for (partner, fraction) in partners {
        assert!(
            (partner_fraction(partner) - fraction).abs() < 1e-6,
            "{partner:?}"
        );
    }
}

#[test]
fn a_shorter_frame_is_sooner() {
    let short = with(&[(FRAME, 0.0)]).latency();
    let long = with(&[(FRAME, 1.0)]).latency();
    assert!(
        short < long,
        "85 ms is {short} samples late and 170 ms {long}"
    );
}

// How far A leans left, at `rate`, in a pair that rubs at its worst.
fn lean_at_rate(rate: f32) -> f64 {
    let mut runner = Runner::<AtOdds>::new(rate, 256);
    runner.params[APART] = AtOdds::PARAMS[APART].normalized(100.0);
    runner.settle();
    let input = add(&[
        signals::sine(rate, 3.0, A, 0.2),
        signals::sine(rate, 3.0, B_FLAT, 0.2),
    ]);
    let out = runner.render(&[input.clone(), input.clone()], input.len(), 256);
    let (a, b) = ((2.0 * rate) as usize, (3.0 * rate) as usize);
    let level = |x: &[f32]| {
        let (re, im) = x[a..b]
            .iter()
            .enumerate()
            .fold((0.0f64, 0.0f64), |(re, im), (i, s)| {
                let turn = std::f64::consts::TAU * A as f64 * (a + i) as f64 / rate as f64;
                (re + *s as f64 * turn.cos(), im + *s as f64 * turn.sin())
            });
        (re * re + im * im).sqrt()
    };
    db(level(&out[0]) / level(&out[1]))
}

// The frames are worked at 44.1 or 48 kHz whatever the host's rate
// is, so a rate twice or four times one of those parts a pair as that
// one does.
#[test]
fn at_a_high_rate_a_pair_parts_as_it_does_at_the_rate_it_is_worked_at() {
    for (high, base) in [
        (88_200.0, 44_100.0),
        (96_000.0, 48_000.0),
        (192_000.0, 48_000.0),
    ] {
        let (high_lean, base_lean) = (lean_at_rate(high), lean_at_rate(base));
        assert!(
            base_lean.abs() > 20.0,
            "at {base} Hz A leans {base_lean} dB"
        );
        assert!(
            (high_lean - base_lean).abs() < 1.5,
            "at {high} Hz A leans {high_lean} dB, at {base} Hz {base_lean}"
        );
    }
}

// The page draws each pair's cord by the same curve (`ui/odds.js`).
#[test]
fn a_pair_rubs_as_the_page_draws_it() {
    let cases = [
        (440.0, 466.16, 0.999_907),
        (440.0, 660.0, 0.007_536),
        (1000.0, 1040.0, 0.995_677),
        (200.0, 212.0, 0.874_630),
        (3000.0, 3100.0, 0.954_437),
    ];
    for (f1, f2, want) in cases {
        let got = rub_of(f1, 1.0, f2, 1.0);
        assert!((got - want).abs() < 1e-5, "{f1} and {f2} Hz rub {got}");
    }
}
