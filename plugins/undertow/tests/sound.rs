//! What Undertow itself promises: written before the code that keeps
//! each promise.

use kit::{Param, Plugin, Runner};
use kit_test::signals;
use undertow::{DRIVE, FOLLOW, LEAN, MIX, OUTPUT, PUSH, SIDE_ON_MID, STEER, Undertow, leaned};

const RATE: f32 = 48_000.0;
const SECOND: usize = RATE as usize;

// A runner with each named setting at a value in its own terms.
fn with(settings: &[(usize, f64)]) -> Runner<Undertow> {
    let mut runner = Runner::<Undertow>::new(RATE, 256);
    for &(index, plain) in settings {
        let p: &Param = &Undertow::PARAMS[index];
        runner.params[index] = p.normalized(plain);
    }
    runner
}

// Left and right made from a middle and a side.
fn stereo(mid: &[f32], side: &[f32]) -> Vec<Vec<f32>> {
    let left = mid.iter().zip(side).map(|(m, s)| m + s).collect();
    let right = mid.iter().zip(side).map(|(m, s)| m - s).collect();
    vec![left, right]
}

// The middle and the side of what came out, once the settings have
// been eased to and the filters have settled, lined up with what
// went in.
fn settled(runner: &mut Runner<Undertow>, input: &[Vec<f32>]) -> (Vec<f32>, Vec<f32>) {
    let lead: Vec<Vec<f32>> = input
        .iter()
        .map(|ch| (0..SECOND / 2).map(|i| ch[i % ch.len()]).collect())
        .collect();
    runner.render(&lead, lead[0].len(), 256);
    // What comes out is late by what the plugin says, so it is run
    // that much longer and lined up with what went in.
    let late = runner.latency() as usize;
    let longer: Vec<Vec<f32>> = input
        .iter()
        .map(|ch| {
            ch.iter()
                .chain(ch.iter().cycle().take(late))
                .copied()
                .collect()
        })
        .collect();
    let out = runner.render(&longer, longer[0].len(), 256);
    let (left, right) = (&out[0][late..], &out[1][late..]);
    let mid = left.iter().zip(right).map(|(l, r)| (l + r) / 2.0);
    let side = left.iter().zip(right).map(|(l, r)| (l - r) / 2.0);
    (mid.collect(), side.collect())
}

fn worst(a: &[f32], b: &[f32]) -> f32 {
    a.iter()
        .zip(b)
        .map(|(x, y)| (x - y).abs())
        .fold(0.0, f32::max)
}

// The part of `out` that is not a scaled copy of `input`: what the
// curve added or took away beyond a change of level.
fn residual(out: &[f32], input: &[f32]) -> f32 {
    let dot: f32 = out.iter().zip(input).map(|(o, i)| o * i).sum();
    let own: f32 = input.iter().map(|i| i * i).sum();
    let scale = dot / own;
    let left: f32 = out
        .iter()
        .zip(input)
        .map(|(o, i)| (o - i * scale).powi(2))
        .sum();
    (left / out.len() as f32).sqrt()
}

// The component of `x` at `hz`, as a complex number.
fn at(x: &[f32], hz: f32) -> (f32, f32) {
    let w = std::f32::consts::TAU * hz / RATE;
    let (re, im) = x.iter().enumerate().fold((0.0, 0.0), |(re, im), (n, s)| {
        let p = w * n as f32;
        (re + s * p.cos(), im - s * p.sin())
    });
    (re / x.len() as f32, im / x.len() as f32)
}

// How much of `x` lies within 100 Hz of `hz`, in 10 Hz steps.
fn near(x: &[f32], hz: f32) -> f32 {
    (-10..=10)
        .map(|k| {
            let (re, im) = at(x, hz + k as f32 * 10.0);
            re * re + im * im
        })
        .sum::<f32>()
        .sqrt()
}

#[test]
fn the_curve_at_rest_keeps_a_small_sound_and_silence_stays_silent() {
    let cases = [
        // (sample, drive, bias, want, within)
        (0.01, 1.0, 0.0, 0.01, 1e-5),
        (0.01, 4.0, 0.0, 0.01, 1e-4),
        (-0.01, 4.0, 0.0, -0.01, 1e-4),
        (0.0, 4.0, 1.5, 0.0, 0.0),
        (0.0, 1.0, -2.0, 0.0, 0.0),
        // Off centre the curve is flatter, so the same sound is smaller.
        (0.01, 1.0, 1.0, 0.0042, 1e-3),
        (0.01, 1.0, -1.0, 0.0042, 1e-3),
    ];

    for (x, drive, bias, want, within) in cases {
        let got = leaned(x, drive, bias);
        assert!(
            (got - want).abs() <= within,
            "{x} at drive {drive}, bias {bias}: {got}"
        );
    }
}

#[test]
fn a_mono_sound_comes_out_exactly_as_it_went_in() {
    let voice = signals::sung(RATE);
    let mut runner = with(&[(PUSH, 100.0), (DRIVE, 24.0)]);
    let input = vec![voice.clone(), voice.clone()];
    let (mid, side) = settled(&mut runner, &input);

    // Alike on both sides, it is all middle and no side.
    assert!(
        worst(&mid, &voice) < 1e-6,
        "the middle off by {}",
        worst(&mid, &voice)
    );
    assert!(
        worst(&side, &vec![0.0; side.len()]) < 1e-6,
        "a side appeared: {}",
        worst(&side, &vec![0.0; side.len()])
    );
}

#[test]
fn it_says_how_late_it_is_and_is_later_when_rendering() {
    // At no mix what comes out is what went in, as late as it says:
    // `settled` lines the two up by that and nothing else.
    let voice = signals::sung(RATE);
    let side: Vec<f32> = (0..voice.len())
        .map(|i| 0.2 * (i as f32 * 0.11).sin())
        .collect();
    let input = stereo(&voice, &side);
    let mut lates = Vec::new();
    for rendering in [false, true] {
        let mut runner = with(&[(MIX, 0.0), (DRIVE, 24.0)]);
        runner.set_rendering(rendering);
        let late = runner.latency();
        let (mid, _) = settled(&mut runner, &input);
        assert!(late > 0, "rendering {rendering}");
        assert!(
            worst(&mid, &voice) < 1e-5,
            "rendering {rendering}: off by {}",
            worst(&mid, &voice)
        );
        lates.push(late);
    }
    assert!(lates[1] > lates[0], "{lates:?}");
}

#[test]
fn rendering_at_best_leaves_less_folded_than_the_plain_rate() {
    use undertow::{OVERSAMPLING, RENDER};
    // A side of 9025 Hz driven hard: its harmonics fold at the plain
    // rate to tones that are none of its own. The middle is silent,
    // so nothing leans and the valve alone is heard.
    let side: Vec<f32> = (0..SECOND)
        .map(|i| (std::f64::consts::TAU * 9025.0 * i as f64 / RATE as f64).sin() as f32 * 0.5)
        .collect();
    let input = stereo(&vec![0.0; SECOND], &side);
    let strays = |rendering: bool, playing: f64, render: f64| {
        let mut runner = with(&[
            (STEER, 0.0),
            (DRIVE, 24.0),
            (MIX, 100.0),
            (OVERSAMPLING, playing),
            (RENDER, render),
        ]);
        runner.set_rendering(rendering);
        let (_, out) = settled(&mut runner, &input);
        // The fifth harmonic, at 45125 Hz, lands on 2875 Hz.
        let (re, im) = at(&out[SECOND / 2..], 48_000.0 - 9025.0 * 5.0);
        re.hypot(im)
    };
    let (off, auto, best) = (
        strays(false, 1.0, 0.0),
        strays(false, 0.0, 0.0),
        strays(true, 1.0, 0.0),
    );
    assert!(off > 1e-4, "nothing folded with oversampling off: {off}");
    assert!(auto < off / 100.0, "auto left {auto} of {off}");
    assert!(best < off / 100.0, "best left {best} of {off}");
}

#[test]
fn the_middle_passes_untouched_and_the_sides_are_changed() {
    let bass = signals::sine(RATE, 1.5, 55.0, 0.5);
    let voice = signals::sung(RATE);
    let mid: Vec<f32> = bass.iter().zip(&voice).map(|(b, v)| b + v * 0.3).collect();
    let side = signals::sine(RATE, 1.5, 1000.0, 0.2);
    let input = stereo(&mid, &side);
    let mut runner = with(&[(PUSH, 100.0), (DRIVE, 12.0)]);
    let (out_mid, out_side) = settled(&mut runner, &input);

    assert!(
        worst(&out_mid, &mid) < 1e-5,
        "mid off by {}",
        worst(&out_mid, &mid)
    );
    let changed = residual(&out_side, &side);
    assert!(changed > 0.01, "the side was barely changed: {changed}");
}

#[test]
fn the_bass_brings_even_harmonics_the_curve_at_rest_does_not_make() {
    let mid = signals::sine(RATE, 1.5, 40.0, 0.6);
    let side = signals::sine(RATE, 1.5, 1000.0, 0.2);
    let input = stereo(&mid, &side);
    let second = |push: f64| {
        let mut runner = with(&[(PUSH, push), (DRIVE, 6.0), (FOLLOW, 160.0)]);
        let (_, out_side) = settled(&mut runner, &input);
        near(&out_side[..SECOND], 2000.0)
    };
    let (rest, pushed) = (second(0.0), second(100.0));

    assert!(rest < 1e-4, "at rest there is a second harmonic: {rest}");
    // Spread into sidebands round 2 kHz by the bass, so each is small.
    assert!(
        pushed > 0.002,
        "pushed, the second harmonic is only {pushed}"
    );
}

#[test]
fn the_two_halves_of_the_bass_push_the_sides_opposite_ways() {
    // A middle held above and then below the centre: an envelope of
    // it would be the same both times, the wave is not.
    let side = signals::sine(RATE, 1.5, 1000.0, 0.2);
    let second = |level: f32| {
        let mid = vec![level; side.len()];
        let mut runner = with(&[(PUSH, 60.0), (DRIVE, 6.0)]);
        let (_, out_side) = settled(&mut runner, &stereo(&mid, &side));
        at(&out_side[..SECOND], 2000.0)
    };
    let (up, down) = (second(0.4), second(-0.4));
    let dot = up.0 * down.0 + up.1 * down.1;
    let (a, b) = (up.0.hypot(up.1), down.0.hypot(down.1));

    assert!(a > 0.002 && b > 0.002, "second harmonics {a} and {b}");
    assert!(dot < -0.9 * a * b, "not opposite: {up:?} against {down:?}");
}

#[test]
fn only_the_low_end_below_follow_does_the_pushing() {
    let mid = signals::sine(RATE, 1.5, 700.0, 0.5);
    let side = signals::sine(RATE, 1.5, 3100.0, 0.1);
    let input = stereo(&mid, &side);
    let change = |follow: f64| {
        let mut runner = with(&[(PUSH, 100.0), (FOLLOW, follow), (DRIVE, 0.0)]);
        let (_, out_side) = settled(&mut runner, &input);
        residual(&out_side, &side)
    };
    let (low, high) = (change(30.0), change(1000.0));

    assert!(
        high > low * 10.0,
        "follow 30 Hz: {low}, follow 1000 Hz: {high}"
    );
}

#[test]
fn steered_the_other_way_the_sides_pass_and_the_middle_leans() {
    let mid = signals::sine(RATE, 1.5, 1000.0, 0.2);
    let side = signals::sine(RATE, 1.5, 45.0, 0.5);
    let input = stereo(&mid, &side);
    let mut runner = with(&[(STEER, SIDE_ON_MID as f64), (PUSH, 100.0), (DRIVE, 6.0)]);
    let (out_mid, out_side) = settled(&mut runner, &input);

    assert!(
        worst(&out_side, &side) < 1e-5,
        "side off by {}",
        worst(&out_side, &side)
    );
    let changed = residual(&out_mid, &mid);
    assert!(changed > 0.01, "the middle was barely changed: {changed}");
}

#[test]
fn with_no_mix_the_sound_is_the_input() {
    let mid = signals::sine(RATE, 1.0, 60.0, 0.5);
    let side = signals::white(RATE, 1.0)
        .iter()
        .map(|s| s * 0.2)
        .collect::<Vec<_>>();
    let input = stereo(&mid, &side);
    let mut runner = with(&[(MIX, 0.0), (PUSH, 100.0), (DRIVE, 24.0)]);
    let (out_mid, out_side) = settled(&mut runner, &input);

    assert!(worst(&out_mid, &mid) < 1e-5);
    assert!(
        worst(&out_side, &side) < 1e-5,
        "side off by {}",
        worst(&out_side, &side)
    );
}

#[test]
fn the_lean_meter_shows_how_far_the_bass_has_pushed() {
    let mid = signals::sine(RATE, 1.0, 50.0, 0.5);
    let side = signals::sine(RATE, 1.0, 1000.0, 0.1);
    let lean = |push: f64| {
        let mut runner = with(&[(PUSH, push)]);
        settled(&mut runner, &stereo(&mid, &side));
        runner.meters()[LEAN]
    };

    assert!(lean(0.0) < 0.01, "at no push the meter reads {}", lean(0.0));
    assert!(
        lean(100.0) > 0.3,
        "at full push the meter reads {}",
        lean(100.0)
    );
}

#[test]
fn a_moved_setting_is_eased_not_jumped() {
    let mid = vec![0.3; 4800];
    let side = signals::sine(RATE, 0.1, 500.0, 0.2);
    let input = stereo(&mid, &side);
    let mut runner = with(&[(PUSH, 0.0), (OUTPUT, 0.0)]);
    settled(&mut runner, &input);
    runner.params[PUSH] = Undertow::PARAMS[PUSH].normalized(100.0);
    runner.params[OUTPUT] = Undertow::PARAMS[OUTPUT].normalized(-24.0);
    // Carried on from where `settled` stopped, so the only thing that
    // moves is the settings.
    let late = runner.latency() as usize;
    let onward: Vec<Vec<f32>> = input
        .iter()
        .map(|ch| ch.iter().cycle().skip(late).take(4800).copied().collect())
        .collect();
    let out = runner.render(&onward, 4800, 64).remove(0);
    let step = out
        .windows(2)
        .map(|w| (w[0] - w[1]).abs())
        .fold(0.0f32, f32::max);

    // A 500 Hz sine of 0.5 at most moves about 0.033 a sample.
    assert!(step < 0.05, "the biggest step between samples was {step}");
}

#[test]
fn matched_it_goes_out_as_loud_as_it_came_in_however_hard_it_leans() {
    let n = SECOND * 3;
    let bass: Vec<f32> = (0..n).map(|i| 0.3 * (i as f32 * 0.008).sin()).collect();
    let air: Vec<f32> = (0..n).map(|i| 0.15 * (i as f32 * 0.21).sin()).collect();
    let input = stereo(&bass, &air);
    // How loud the last second is, squared, of the left and the right.
    let power = |(mid, side): &(Vec<f32>, Vec<f32>)| {
        let of = |sign: f32| -> Vec<f32> {
            let both = mid.iter().zip(side).skip(mid.len() - SECOND);
            both.map(|(m, s)| m + sign * s).collect()
        };
        signals::loudness(RATE, [&of(1.0), &of(-1.0)]).powi(2)
    };
    let came = power(&(bass.clone(), air.clone()));

    let settings = [(PUSH, 100.0), (DRIVE, 24.0), (OUTPUT, 0.0)];
    let loose = power(&settled(&mut with(&settings), &input));
    let matched = [settings.as_slice(), &[(undertow::MATCH, 1.0)]].concat();
    let held = power(&settled(&mut with(&matched), &input));

    assert!((held / came - 1.0).abs() < 0.05, "{held} for {came}");
    // Left alone the level moves, which is what matching is for.
    assert!((loose / came - 1.0).abs() > 0.05, "{loose} for {came}");
}

#[test]
fn soloed_only_that_half_is_heard_and_the_balance_turns_the_other_down() {
    let n = SECOND;
    let bass: Vec<f32> = (0..n).map(|i| 0.3 * (i as f32 * 0.008).sin()).collect();
    let air: Vec<f32> = (0..n).map(|i| 0.15 * (i as f32 * 0.21).sin()).collect();
    let input = stereo(&bass, &air);
    let power = |x: &[f32]| x.iter().map(|s| s * s).sum::<f32>();
    let heard = |settings: &[(usize, f64)]| {
        let (mid, side) = settled(&mut with(settings), &input);
        (power(&mid), power(&side))
    };
    let (mid, side) = heard(&[]);

    let (m, s) = heard(&[(undertow::LISTEN, 1.0)]);
    assert!(
        s < side * 1e-6 && (m / mid - 1.0).abs() < 1e-3,
        "mid alone: {m} {s}"
    );
    let (m, s) = heard(&[(undertow::LISTEN, 2.0)]);
    assert!(
        m < mid * 1e-6 && (s / side - 1.0).abs() < 1e-3,
        "side alone: {m} {s}"
    );

    // Half way to the sides: the middle is down to a quarter (a
    // sixteenth in power), and the sides are as they were.
    let (m, s) = heard(&[(undertow::BALANCE, 50.0)]);
    assert!((m / mid - 1.0 / 16.0).abs() < 0.005, "{}", m / mid);
    assert!((s / side - 1.0).abs() < 1e-3);
}

#[test]
fn the_tube_window_changes_the_valve_and_at_rest_changes_nothing() {
    let n = SECOND;
    let quiet = vec![0.0f32; n];
    let tone: Vec<f32> = (0..n)
        .map(|i| 0.4 * (std::f32::consts::TAU * 200.0 * i as f32 / RATE).sin())
        .collect();
    // A tone on the sides only, driven, with nothing in the middle to
    // lean: what the valve itself does to it.
    let input = stereo(&quiet, &tone);
    let second = |settings: &[(usize, f64)]| {
        let base = [(PUSH, 0.0), (DRIVE, 18.0)];
        let (_, side) = settled(&mut with(&[&base[..], settings].concat()), &input);
        near(&side, 400.0)
    };

    // Centred and at rest, a valve makes no even harmonics.
    assert!(second(&[]) < 1e-4, "{}", second(&[]));
    assert!(second(&[(undertow::TUBE_BIAS, 40.0)]) > 0.005);
    assert!(second(&[(undertow::TUBE_GRID, 100.0)]) > 0.001);
}

// A quiet 1 kHz on the sides, and a 60 Hz bass for whatever is to do
// the pushing. A bass that moves the sides' resting point shows up
// beside the tone: 60 Hz either way of it where the valve rests off
// its centre, 120 Hz where it rests on it.
// How much of `x` is at exactly `hz`, and nothing either side of it.
fn only(x: &[f32], hz: f32) -> f32 {
    let (re, im) = at(x, hz);
    (re * re + im * im).sqrt()
}

fn tone_and_bass() -> (Vec<f32>, Vec<f32>, Vec<f32>) {
    let wave = |hz: f32, gain: f32| -> Vec<f32> {
        (0..SECOND)
            .map(|i| gain * (std::f32::consts::TAU * hz * i as f32 / RATE).sin())
            .collect()
    };
    (vec![0.0; SECOND], wave(1000.0, 0.2), wave(60.0, 0.8))
}

#[test]
fn the_tube_windows_bias_moves_the_rest_and_the_bass_still_rides_on_it() {
    let (_, tone, bass) = tone_and_bass();
    let input = stereo(&bass, &tone);
    let beside = |settings: &[(usize, f64)]| {
        let base = [(FOLLOW, 200.0), (DRIVE, 12.0)];
        let (_, side) = settled(&mut with(&[&base[..], settings].concat()), &input);
        only(&side, 1060.0)
    };

    // Bias in the window is where the valve rests; Push is still how
    // far the bass moves it from there, as much as it ever was.
    let ridden = beside(&[(PUSH, 80.0), (undertow::TUBE_BIAS, 40.0)]);
    let still = beside(&[(PUSH, 0.0), (undertow::TUBE_BIAS, 40.0)]);
    let centred = beside(&[(PUSH, 80.0)]);
    assert!(still < 1e-5, "nothing rides with no push: {still}");
    assert!(ridden > 0.002, "the bass rides on the bias: {ridden}");
    assert!(ridden > centred * 0.3, "{ridden} against {centred}");
}

#[test]
fn a_sidechain_does_the_pushing_when_asked_and_only_then() {
    let (quiet, tone, bass) = tone_and_bass();
    let own = stereo(&quiet, &tone);
    let keyed = [own.clone(), vec![bass.clone(), bass.clone()]].concat();
    let beside = |input: &[Vec<f32>], settings: &[(usize, f64)]| {
        let base = [(PUSH, 80.0), (FOLLOW, 200.0), (DRIVE, 12.0)];
        let (_, side) = settled(&mut with(&[&base[..], settings].concat()), input);
        // Round its centre the curve flattens alike either way, so
        // the tone is squeezed twice in each wave of the bass.
        only(&side, 1120.0)
    };
    let on = [(undertow::KEY, 1.0)];

    // Another track's bass pushes this one's sides.
    let pushed = beside(&keyed, &on);
    assert!(pushed > 0.002, "{pushed}");
    // Switched off, what is on the sidechain is not heard at all.
    assert!(beside(&keyed, &[]) < 1e-5);
    // Switched on with nothing routed, nothing pushes: its own bass
    // no longer does.
    let bassy = stereo(&bass, &tone);
    assert!(beside(&bassy, &on) < 1e-5);
    assert!(beside(&bassy, &[]) > 0.002);
}

#[test]
fn input_is_the_level_going_in_and_output_the_level_coming_out() {
    use undertow::GAIN_IN;
    // At no mix nothing is bent, so the two levels are all there is.
    let voice = signals::sung(RATE);
    let side: Vec<f32> = (0..voice.len())
        .map(|i| 0.2 * (i as f32 * 0.11).sin())
        .collect();
    let input = stereo(&voice, &side);
    let cases = [
        // input dB, output dB, what comes out against what went in
        (6.0, 0.0, 1.9953),
        (0.0, -6.0, 0.5012),
        // Linked in the editor they go opposite ways: no louder.
        (6.0, -6.0, 1.0),
        (-12.0, 12.0, 1.0),
    ];
    for (gain_in, gain_out, times) in cases {
        let mut runner = with(&[(MIX, 0.0), (GAIN_IN, gain_in), (OUTPUT, gain_out)]);
        let (mid, _) = settled(&mut runner, &input);
        let wanted: Vec<f32> = voice.iter().map(|v| v * times).collect();
        assert!(
            worst(&mid, &wanted) < 2e-4,
            "{gain_in} in, {gain_out} out: off by {}",
            worst(&mid, &wanted)
        );
    }
}

#[test]
fn more_input_drives_the_valve_harder() {
    use undertow::GAIN_IN;
    // A side alone, bent: with input up and output down by the same
    // it is no louder going in to the comparison, and more bent.
    let side: Vec<f32> = (0..SECOND)
        .map(|i| (std::f64::consts::TAU * 1000.0 * i as f64 / RATE as f64).sin() as f32 * 0.2)
        .collect();
    let input = stereo(&vec![0.0; SECOND], &side);
    let third = |gain_in: f64| {
        let mut runner = with(&[
            (STEER, 0.0),
            (DRIVE, 6.0),
            (MIX, 100.0),
            (GAIN_IN, gain_in),
            (OUTPUT, -gain_in),
        ]);
        let (_, out) = settled(&mut runner, &input);
        let (re, im) = at(&out[SECOND / 2..], 3000.0);
        re.hypot(im)
    };
    let (plain, pushed) = (third(0.0), third(12.0));
    assert!(pushed > plain * 2.0, "{plain} then {pushed}");
}

// Driven hard and all wet, with its own levels at nought: the two
// ways it can lean, and the half each bends.
fn leaning(steer: f64) -> Vec<(usize, f64)> {
    vec![(STEER, steer), (DRIVE, 18.0), (MIX, 100.0), (OUTPUT, 0.0)]
}

#[test]
fn the_half_it_does_not_bend_is_left_as_it_was() {
    use kit_test::checks::{Half, the_half_not_bent_is_left_as_it_was};
    // The middle leaning on the sides is never heard in mono.
    the_half_not_bent_is_left_as_it_was::<Undertow>(&leaning(0.0), Half::Side);
    the_half_not_bent_is_left_as_it_was::<Undertow>(&leaning(1.0), Half::Mid);
}

#[test]
fn it_puts_nothing_on_a_half_that_was_silent() {
    use kit_test::checks::{Half, nothing_is_put_on_a_half_that_was_silent};
    nothing_is_put_on_a_half_that_was_silent::<Undertow>(&leaning(0.0), Half::Side);
    nothing_is_put_on_a_half_that_was_silent::<Undertow>(&leaning(1.0), Half::Mid);
}

#[test]
fn of_its_own_sound_the_half_that_pushes_is_steers_whatever_a_sidechain_would_follow() {
    // Bass in the middle pushing the sides: asked to follow the sides
    // of a sidechain, with the sidechain off, it is still the middle
    // that pushes. The half is the effect, and Steer names it.
    let (_, tone, bass) = tone_and_bass();
    let input = stereo(&bass, &tone);
    let lean = [(PUSH, 100.0), (MIX, 100.0)];
    let plain = settled(&mut with(&lean), &input);
    let sides = [lean.as_slice(), &[(undertow::KEY_OF, 1.0)]].concat();
    let asked = settled(&mut with(&sides), &input);
    assert_eq!(worst(&plain.1, &asked.1), 0.0);
}

#[test]
fn only_the_bass_between_the_edges_pushes_and_the_sound_is_not_filtered() {
    // The same, following from 1 kHz up: the bass no longer pushes,
    // so the sides come out as they do with no bass at all, and the
    // bass itself is still in the middle, as loud as it went in.
    let (nothing, tone, bass) = tone_and_bass();
    let lean = [(PUSH, 100.0), (MIX, 100.0)];
    let above = [lean.as_slice(), &[(undertow::KEY_FROM, 1000.0)]].concat();
    let cut = settled(&mut with(&above), &stereo(&bass, &tone));
    let pushed = settled(&mut with(&lean), &stereo(&bass, &tone));
    let alone = settled(&mut with(&lean), &stereo(&nothing, &tone));
    assert!(worst(&pushed.1, &alone.1) > 1e-3, "the bass pushes at rest");
    assert!(
        worst(&cut.1, &alone.1) < worst(&pushed.1, &alone.1) * 0.01,
        "cut off from the bass the sides still lean: {}",
        worst(&cut.1, &alone.1)
    );
    assert!(worst(&cut.0, &bass) < 1e-4, "the middle is not filtered");
}

#[test]
fn what_the_valve_leaves_standing_is_taken_off() {
    use kit_test::checks::the_bend_leaves_no_offset;
    // As it opens, and pushed into a valve set as lopsided as it goes.
    the_bend_leaves_no_offset::<Undertow>(&[]);
    the_bend_leaves_no_offset::<Undertow>(&[
        (undertow::GAIN_IN, 12.0),
        (undertow::TUBE_STAGE, 0.0),
        (undertow::TUBE_BIAS, 60.0),
        (undertow::TUBE_GRID, 60.0),
        (undertow::TUBE_BLOOM, 40.0),
    ]);
}
