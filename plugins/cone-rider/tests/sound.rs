//! What Cone Rider itself promises: written before the code that keeps
//! each promise.

use cone_rider::{
    BALANCE, BOTH, Cone, ConeRider, GAIN_IN, KEY, LISTEN, MATCH, MIX, OUTPUT, OVERSAMPLING, PUSH,
    REACH, RENDER, RIDES, Rider, SIDES, THROW, TRAVEL, cents_at, hermite, q_of, reach_at, ring_of,
    wanted,
};
use kit::{Param, Plugin, Runner};
use kit_dsp::Oversampled;
use kit_test::signals;
use std::f32::consts::PI;

const RATE: f32 = 48_000.0;

// A runner with each named setting at a value in its own terms.
fn with(settings: &[(usize, f64)]) -> Runner<ConeRider> {
    let mut runner = Runner::<ConeRider>::new(RATE, 256);
    for &(index, plain) in settings {
        let p: &Param = &ConeRider::PARAMS[index];
        runner.params[index] = p.normalized(plain);
    }
    runner
}

fn sine(hz: f32, gain: f32, seconds: f32) -> Vec<f32> {
    signals::sine(RATE, seconds, hz, gain)
}

fn add(a: &[f32], b: &[f32]) -> Vec<f32> {
    a.iter().zip(b).map(|(x, y)| x + y).collect()
}

fn sub(a: &[f32], b: &[f32]) -> Vec<f32> {
    a.iter().zip(b).map(|(x, y)| x - y).collect()
}

// Left and right from a middle and a side.
fn stereo(mid: &[f32], side: &[f32]) -> Vec<Vec<f32>> {
    vec![add(mid, side), sub(mid, side)]
}

fn render(runner: &mut Runner<ConeRider>, input: &[Vec<f32>]) -> Vec<Vec<f32>> {
    runner.render(input, input[0].len(), 256)
}

// The side of what came out.
fn side_of(out: &[Vec<f32>]) -> Vec<f32> {
    sub(&out[0], &out[1]).iter().map(|s| s * 0.5).collect()
}

// How strong `hz` is in the last second of `x`, through a Hann window.
fn level_at(x: &[f32], hz: f32) -> f32 {
    let n = RATE as usize;
    let tail = &x[x.len() - n..];
    let (mut re, mut im) = (0.0f64, 0.0f64);
    for (i, s) in tail.iter().enumerate() {
        let w = 0.5 - 0.5 * (2.0 * PI * i as f32 / n as f32).cos();
        let a = 2.0 * std::f64::consts::PI * hz as f64 * i as f64 / RATE as f64;
        re += (s * w) as f64 * a.cos();
        im -= (s * w) as f64 * a.sin();
    }
    ((re * re + im * im).sqrt() / n as f64 * 4.0) as f32
}

// The first sideband against the carrier: how far the pitch is bent.
fn bent(x: &[f32], carrier: f32, by: f32) -> f32 {
    (level_at(x, carrier + by) + level_at(x, carrier - by)) / 2.0 / level_at(x, carrier)
}

fn rms(x: &[f32]) -> f32 {
    (x.iter().map(|s| s * s).sum::<f32>() / x.len() as f32).sqrt()
}

// The worst difference between `out` and `input` held back `late`,
// once the settings have eased from their defaults (half a
// second in).
fn off_by(out: &[f32], input: &[f32], late: usize) -> f32 {
    let settled = RATE as usize / 2;
    out.iter()
        .skip(late + settled)
        .zip(&input[settled..])
        .map(|(o, i)| (o - i).abs())
        .fold(0.0f32, f32::max)
}

// A bass in the middle and a high tone in the sides.
fn bass_and_sides(bass: f32, bass_gain: f32) -> Vec<Vec<f32>> {
    stereo(&sine(bass, bass_gain, 1.5), &sine(3000.0, 0.1, 1.5))
}

#[test]
fn the_sides_bend_in_pitch_with_the_bass() {
    let input = bass_and_sides(50.0, 0.5);
    let ridden = side_of(&render(&mut with(&[(THROW, 2.0)]), &input));
    let still = side_of(&render(&mut with(&[(THROW, 0.0)]), &input));

    let (moved, rested) = (bent(&ridden, 3000.0, 50.0), bent(&still, 3000.0, 50.0));
    assert!(moved > 0.15, "the sidebands at 2 cm: {moved}");
    assert!(rested < 1e-3, "and with no throw: {rested}");
}

#[test]
fn more_throw_bends_further() {
    let input = bass_and_sides(50.0, 0.25);
    let at = |throw: f64| {
        let out = side_of(&render(&mut with(&[(THROW, throw)]), &input));
        bent(&out, 3000.0, 50.0)
    };
    let (one, two) = (at(0.5), at(1.0));

    // A small bend's first sideband grows with the throw, in step.
    assert!((two / one - 2.0).abs() < 0.2, "{one} then {two}");
}

#[test]
fn mono_comes_out_as_it_went_in_only_late() {
    let tone = add(
        &sine(50.0, 0.5, 1.0),
        &signals::white(RATE, 1.0)[..RATE as usize],
    );
    let input = vec![tone.clone(), tone.clone()];
    let mut runner = with(&[(THROW, 16.0), (PUSH, 24.0)]);
    let out = render(&mut runner, &input);
    let late = runner.latency() as usize;

    assert!(late > 0, "it is late, and says so");
    for (ch, out) in out.iter().enumerate() {
        let worst = off_by(out, &tone, late);
        assert!(worst < 1e-5, "channel {ch} is off by {worst}");
    }
}

#[test]
fn a_still_cone_is_only_a_delay() {
    let input = stereo(
        &signals::sung(RATE),
        &signals::white(RATE, 2.5)[..signals::sung(RATE).len()],
    );
    let input: Vec<Vec<f32>> = input
        .iter()
        .map(|ch| ch.iter().map(|s| s * 0.3).collect())
        .collect();
    let mut runner = with(&[(THROW, 0.0), (OVERSAMPLING, 1.0)]);
    let out = render(&mut runner, &input);
    let late = runner.latency() as usize;

    for ch in 0..2 {
        let worst = off_by(&out[ch], &input[ch], late);
        assert!(worst < 1e-5, "channel {ch} is off by {worst}");
    }
}

#[test]
fn every_rate_is_as_late_as_the_host_is_told() {
    let mut left = vec![0.0f32; 4800];
    left[100] = 1.0;
    let input = vec![left, vec![0.0; 4800]];
    // Auto, Off, 2x and 16x, playing; and Best, rendering.
    let cases = [
        (0.0, false),
        (1.0, false),
        (2.0, false),
        (5.0, false),
        (0.0, true),
    ];

    for (rate, rendering) in cases {
        let mut runner = with(&[(THROW, 0.0), (OVERSAMPLING, rate), (RENDER, 0.0)]);
        runner.set_rendering(rendering);
        let out = render(&mut runner, &input);
        let late = runner.latency() as usize;
        let loudest = (0..out[0].len())
            .max_by(|&a, &b| out[0][a].abs().total_cmp(&out[0][b].abs()))
            .unwrap_or(0);
        let crossed = out[1].iter().fold(0.0f32, |m, s| m.max(s.abs()));

        assert_eq!(
            loudest,
            100 + late,
            "oversampling {rate}, rendering {rendering}"
        );
        // The middle and the sides arrive together, or the right
        // would hear half the impulse.
        assert!(
            crossed < 0.02,
            "oversampling {rate}: {crossed} on the right"
        );
    }
}

#[test]
fn a_low_note_moves_the_cone_further_than_a_high_one() {
    let at = |bass: f32| {
        let out = side_of(&render(
            &mut with(&[(THROW, 2.0)]),
            &bass_and_sides(bass, 0.2),
        ));
        bent(&out, 3000.0, bass)
    };
    let (low, high) = (at(40.0), at(640.0));

    // Four octaves over its resonance a mass on a spring moves about
    // 48 dB less.
    assert!(low > high * 20.0, "{low} at 40 Hz, {high} at 640 Hz");
}

#[test]
fn the_cone_stops_at_the_end_of_its_travel() {
    let input = bass_and_sides(50.0, 0.5);
    let at = |push: f64| {
        let out = side_of(&render(&mut with(&[(THROW, 1.0), (PUSH, push)]), &input));
        bent(&out, 3000.0, 50.0)
    };
    let (hard, harder) = (at(12.0), at(24.0));

    // Four times the push, and the cone goes little further: it is
    // already near the end of its travel.
    assert!(harder < hard * 1.3, "{hard} then {harder}");
}

#[test]
fn the_cone_moves_as_far_as_it_is_pushed_and_no_further() {
    let mut cone = Cone::new(RATE);
    cone.set(80.0, q_of(0.6));
    // A steady push, long enough for the cone to settle there.
    let settle = |cone: &mut Cone, x: f32, push: f32| {
        (0..RATE as usize)
            .map(|_| cone.next(x, push))
            .last()
            .unwrap_or(0.0)
    };
    let cases = [
        (0.1, 1.0, 0.1f32.tanh()),
        (0.5, 1.0, 0.5f32.tanh()),
        (1.0, 100.0, 1.0),
    ];

    for (x, push, want) in cases {
        cone.reset();
        let got = settle(&mut cone, x, push);
        assert!((got - want).abs() < 1e-3, "{x} pushed by {push}: {got}");
    }
}

#[test]
fn damping_sets_how_much_the_cone_rings() {
    let cases = [
        (0.0, 5.0),
        (0.5, 0.5 * 10f32.sqrt()),
        (0.6, 0.5 * 10f32.powf(0.4)),
        (1.0, 0.5),
    ];

    for (damping, want) in cases {
        let got = q_of(damping);
        assert!((got - want).abs() < 1e-4, "{damping}: {got}");
    }
}

#[test]
fn riding_both_bends_the_middle_too() {
    let tone = add(&sine(50.0, 0.5, 1.5), &sine(3000.0, 0.1, 1.5));
    let input = vec![tone.clone(), tone];
    let at = |rides: usize| {
        let out = render(&mut with(&[(THROW, 2.0), (RIDES, rides as f64)]), &input);
        bent(&out[0], 3000.0, 50.0)
    };
    let (sides, both) = (at(SIDES), at(BOTH));

    assert!(sides < 1e-3, "the sides alone leave mono be: {sides}");
    assert!(both > 0.15, "and both bend it: {both}");
}

#[test]
fn the_sidechain_moves_the_cone_in_place_of_the_middle() {
    let n = 1.5;
    let bass = sine(50.0, 0.5, n);
    let silent = vec![0.0; bass.len()];
    let high = sine(3000.0, 0.1, n);
    let keyed = |own: &[f32], key: &[f32], on: bool| {
        let mut input = stereo(own, &high);
        input.extend([key.to_vec(), key.to_vec()]);
        let mut runner = with(&[(THROW, 2.0), (KEY, if on { 1.0 } else { 0.0 })]);
        bent(&side_of(&render(&mut runner, &input)), 3000.0, 50.0)
    };

    let pushed = keyed(&silent, &bass, true);
    assert!(pushed > 0.15, "the other track's bass moves it: {pushed}");
    let own = keyed(&bass, &silent, true);
    assert!(own < 1e-3, "and its own does not: {own}");
    let unheard = keyed(&silent, &bass, false);
    assert!(
        unheard < 1e-3,
        "off, the other track is not heard: {unheard}"
    );
    let unrouted = keyed(&silent, &silent, true);
    assert!(
        unrouted < 1e-3,
        "on with nothing routed, nothing moves: {unrouted}"
    );
}

#[test]
fn at_no_mix_it_is_the_sound_that_came_in_only_late() {
    let input = bass_and_sides(50.0, 0.5);
    let mut runner = with(&[(THROW, 16.0), (RIDES, BOTH as f64), (MIX, 0.0)]);
    let out = render(&mut runner, &input);
    let late = runner.latency() as usize;

    for ch in 0..2 {
        let worst = off_by(&out[ch], &input[ch], late);
        assert!(worst < 1e-5, "channel {ch} is off by {worst}");
    }
}

#[test]
fn matched_it_goes_out_as_loud_as_it_came_in() {
    let input = bass_and_sides(50.0, 0.3);
    let last = |x: &[f32]| rms(&x[x.len() - RATE as usize..]);
    let came = last(&input[0]);

    for gain in [0.0, 12.0] {
        let settings = [(THROW, 8.0), (GAIN_IN, gain), (MATCH, 1.0)];
        let out = render(&mut with(&settings), &input);
        let held = last(&out[0]);
        assert!(
            (held / came - 1.0).abs() < 0.03,
            "{gain} dB in: {held} for {came}"
        );
    }
    // The output trim is still the person's own, on top.
    let trimmed = render(
        &mut with(&[(THROW, 8.0), (MATCH, 1.0), (OUTPUT, -6.0)]),
        &input,
    );
    assert!((last(&trimmed[0]) / came - 0.501).abs() < 0.02);
}

#[test]
fn listening_to_the_sides_leaves_only_the_sides() {
    let input = bass_and_sides(50.0, 0.5);
    let out = render(&mut with(&[(LISTEN, 2.0), (BALANCE, 0.0)]), &input);
    let mid: Vec<f32> = add(&out[0], &out[1]);

    assert!(rms(&mid[mid.len() / 2..]) < 1e-4, "{}", rms(&mid));
}

#[test]
fn the_meters_say_where_the_cone_is_and_how_far_it_has_been() {
    let input = bass_and_sides(50.0, 0.5);
    let mut runner = with(&[(THROW, 2.0), (PUSH, 12.0)]);
    render(&mut runner, &input);
    let (travel, reach) = (runner.meters()[TRAVEL], runner.meters()[REACH]);

    assert!((0.0..=1.0).contains(&travel), "{travel}");
    assert!(
        reach > 0.8 && reach <= 1.0,
        "pushed hard it nears its end: {reach}"
    );
    let mut still = with(&[(THROW, 2.0)]);
    render(
        &mut still,
        &stereo(&vec![0.0; 9600], &sine(3000.0, 0.1, 0.2)),
    );
    assert!(still.meters()[REACH] < 1e-3);
    assert!(
        (still.meters()[TRAVEL] - 0.5).abs() < 1e-3,
        "at rest, in the middle"
    );
}

#[test]
fn the_curve_between_samples_passes_through_them() {
    let cases = [
        ([0.0, 1.0, 2.0, 3.0], 0.0, 1.0),
        ([0.0, 1.0, 2.0, 3.0], 0.5, 1.5),
        ([0.0, 1.0, 2.0, 3.0], 1.0, 2.0),
        ([1.0, 1.0, 1.0, 1.0], 0.3, 1.0),
        ([0.0, 1.0, 0.0, -1.0], 0.5, 0.625),
    ];

    for (y, t, want) in cases {
        let got = hermite(y[0], y[1], y[2], y[3], t);
        assert!((got - want).abs() < 1e-5, "{y:?} at {t}: {got}");
    }
}

#[test]
fn auto_spends_nothing_on_a_still_cone_and_more_the_faster_it_bends() {
    let cases = [(0.0, 0), (1e-6, 0), (0.002, 1), (0.02, 2), (0.2, 3)];

    for (speed, want) in cases {
        assert_eq!(wanted(speed), want, "{speed}");
    }
}

#[test]
fn the_page_works_out_the_cone_as_the_sound_does() {
    // A bass of 0.5 at 50 Hz pushing a cone at 80 Hz with Damping 60%
    // and Push 0 dB: where it is at these samples. ui/test.js has the
    // same numbers.
    let mut cone = Cone::new(RATE);
    cone.set(80.0, q_of(0.6));
    let bass = sine(50.0, 0.5, 0.1);
    let at: Vec<f32> = bass.iter().map(|&x| cone.next(x, 1.0)).collect();
    let cases = [
        (10, 0.000_059),
        (100, 0.045_602),
        (480, 0.395_349),
        (960, -0.388_273),
    ];

    for (i, want) in cases {
        assert!((at[i] - want).abs() < 1e-5, "sample {i}: {}", at[i]);
    }
}

#[test]
fn each_note_moves_the_cone_as_far_as_the_page_draws() {
    let q = q_of(0.6);
    let cases = [
        (30.0, 0.3, 1.0),
        (80.0, 0.3, 1.0),
        (300.0, 0.3, 1.0),
        (50.0, 0.5, 4.0),
    ];

    for (hz, size, push) in cases {
        let mut cone = Cone::new(RATE);
        cone.set(80.0, q);
        let bass = sine(hz, size, 1.0);
        let at: Vec<f32> = bass.iter().map(|&x| cone.next(x, push)).collect();
        let got = at[at.len() / 2..]
            .iter()
            .fold(0.0f32, |m, s| m.max(s.abs()));
        let want = reach_at(hz, size, 80.0, q, push);
        assert!(
            (got / want - 1.0).abs() < 0.03,
            "{hz} Hz: {got}, drawn {want}"
        );
    }
}

#[test]
fn the_bend_the_page_names_is_the_bend_that_is_heard() {
    // A 50 Hz bass moving the cone all its 16 cm bends the sides by
    // over two semitones either way at its fastest; ui/test.js has
    // the same numbers.
    let cases = [
        (50.0, 16.0, 1.0, 236.8),
        (50.0, 2.0, 0.5, 15.8),
        (100.0, 2.0, 1.0, 62.3),
    ];

    for (hz, throw, reach, want) in cases {
        let got = cents_at(hz, throw, reach);
        assert!((got - want).abs() < 0.5, "{hz} Hz, {throw} cm: {got}");
    }
    // And heard: the side's frequency at the cone's fastest moves as
    // far as that, measured by where its rising crossings fall. A
    // quiet bass, so the suspension leaves the cone's swing a sine.
    let input = stereo(&sine(50.0, 0.1, 1.5), &sine(2000.0, 0.1, 1.5));
    let out = side_of(&render(
        &mut with(&[(THROW, 16.0), (OVERSAMPLING, 4.0)]),
        &input,
    ));
    let tail = &out[out.len() - RATE as usize..];
    let crossings: Vec<f32> = tail
        .windows(2)
        .enumerate()
        .filter(|(_, w)| w[0] < 0.0 && w[1] >= 0.0)
        .map(|(i, w)| i as f32 + w[0] / (w[0] - w[1]))
        .collect();
    let highest = crossings
        .windows(2)
        .map(|w| RATE / (w[1] - w[0]))
        .fold(0.0f32, f32::max);
    let heard = 1200.0 * (highest / 2000.0).log2();
    let drawn = cents_at(50.0, 16.0, reach_at(50.0, 0.1, 80.0, q_of(0.6), 1.0));

    assert!(
        (heard - drawn).abs() < 3.0,
        "heard {heard} cents, drawn {drawn}"
    );
}

#[test]
fn what_is_copied_about_is_small() {
    // The oversampler keeps two of what it bends and builds a new one
    // on the audio thread when its rate changes, and a host's audio
    // thread may have little stack: the moving delay lives on the
    // heap. Kept in the rider, 32 KB a ring, it overflowed the stack
    // of clap-validator's audio thread on Windows.
    let rider = std::mem::size_of::<Rider>();
    let plugin = std::mem::size_of::<ConeRider>();

    assert!(rider <= 64, "a rider is {rider} bytes");
    assert!(plugin <= 64 * 1024, "the plugin is {plugin} bytes");
}

// The cone thrown as far as it goes and pushed, riding the sides, all
// wet, with its own levels at nought.
fn thrown() -> Vec<(usize, f64)> {
    vec![
        (THROW, 8.0),
        (PUSH, 12.0),
        (RIDES, SIDES as f64),
        (MIX, 100.0),
        (OUTPUT, 0.0),
    ]
}

#[test]
fn nothing_it_does_to_the_sides_is_heard_in_mono() {
    use kit_test::checks::{Half, the_half_not_bent_is_left_as_it_was};
    the_half_not_bent_is_left_as_it_was::<ConeRider>(&thrown(), Half::Side);
}

#[test]
fn it_puts_nothing_on_sides_that_were_silent() {
    use kit_test::checks::{Half, nothing_is_put_on_a_half_that_was_silent};
    nothing_is_put_on_a_half_that_was_silent::<ConeRider>(&thrown(), Half::Side);
}

// The delay a rider reads is kept outside it, so the one that takes
// over at a new rate starts with an empty ring, or one with an older
// sound in it. It is not heard until the ring holds as far back as it
// reads, which at a high rate is longer than the filters take.
#[test]
fn a_change_of_rate_lets_no_older_sound_through_at_any_rate_a_host_may_ask_for() {
    for rate in [48_000.0f32, 96_000.0, 192_000.0] {
        let n = (rate * 0.2) as usize;
        let sound: Vec<f32> = (0..n)
            .map(|i| 0.5 * (std::f32::consts::TAU * 440.0 * i as f32 / rate).sin())
            .collect();
        let run = |rates: [usize; 4]| -> Vec<f32> {
            let mut over = Oversampled::new(rate, false, Rider::new(rate));
            let mut rings = vec![0.0; 2 * ring_of(rate)];
            let each = sound.iter().enumerate().map(|(i, x)| {
                over.next(*x, 0.0, rates[4 * i / n], |rider, x, ahead| {
                    rider.next(&mut rings, x, ahead)
                })
            });
            each.collect()
        };
        let (held, changed) = (run([0; 4]), run([0, 1, 0, 2]));
        let off = held
            .iter()
            .zip(&changed)
            .map(|(a, b)| (a - b).abs())
            .fold(0.0, f32::max);
        assert!(off < 1e-3, "at {rate} Hz it is off by {off}");
    }
}
