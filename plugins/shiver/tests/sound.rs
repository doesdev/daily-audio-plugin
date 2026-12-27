//! What Shiver itself promises: written before the code that keeps
//! each promise.

use kit::{Param, Plugin, Runner};
use kit_test::signals;
use shiver::{
    KEY, MATCH, MIX, PING, PITCH, RING, SHAKE, SPREAD, SWAY, Shiver, WIRE, loop_gain, mode_hz,
    rings_for,
};

const RATE: f32 = 48_000.0;
const SECOND: usize = RATE as usize;

// A runner with each named setting at a value in its own terms.
fn with(settings: &[(usize, f64)]) -> Runner<Shiver> {
    let mut runner = Runner::<Shiver>::new(RATE, 256);
    for &(index, plain) in settings {
        let p: &Param = &Shiver::PARAMS[index];
        runner.params[index] = p.normalized(plain);
    }
    runner
}

// A hit: 20 ms of noise, the kind of sound that shakes a valve.
fn hit() -> Vec<f32> {
    signals::white(RATE, 0.02)
        .into_iter()
        .map(|s| s * 0.5)
        .collect()
}

fn silence(seconds: f32) -> Vec<f32> {
    vec![0.0; (seconds * RATE) as usize]
}

fn then(parts: &[Vec<f32>]) -> Vec<f32> {
    parts.concat()
}

// Renders a mono `input` on both sides after half a second of silence
// to settle the settings, and gives back left and right.
fn through(runner: &mut Runner<Shiver>, input: &[f32]) -> Vec<Vec<f32>> {
    let lead = vec![vec![0.0; SECOND / 2]; 2];
    runner.render(&lead, lead[0].len(), 256);
    let both = vec![input.to_vec(), input.to_vec()];
    runner.render(&both, input.len(), 256)
}

// The same with a sidechain beside it.
fn keyed(runner: &mut Runner<Shiver>, input: &[f32], key: &[f32]) -> Vec<f32> {
    let lead = vec![vec![0.0; SECOND / 2]; 4];
    runner.render(&lead, lead[0].len(), 256);
    let all = vec![input.to_vec(), input.to_vec(), key.to_vec(), key.to_vec()];
    runner.render(&all, input.len(), 256).remove(0)
}

// How strong `hz` is in `x` from `from` seconds for `long` seconds.
fn at(x: &[f32], hz: f32, from: f32, long: f32) -> f32 {
    let start = (from * RATE) as usize;
    let x = &x[start..start + (long * RATE) as usize];
    let w = std::f32::consts::TAU * hz / RATE;
    let (re, im) = x
        .iter()
        .enumerate()
        .fold((0.0f32, 0.0f32), |(re, im), (n, s)| {
            let p = w * n as f32;
            (re + s * p.cos(), im + s * p.sin())
        });
    2.0 * re.hypot(im) / x.len() as f32
}

// The strongest of a few hertz round `hz`: a ring sits a little off
// the wire's own pitch once the loop pulls on it.
fn near(x: &[f32], hz: f32, from: f32, long: f32) -> f32 {
    (-4..=4)
        .map(|k| at(x, hz + k as f32 * 2.0, from, long))
        .fold(0.0, f32::max)
}

fn rms(x: &[f32]) -> f32 {
    (x.iter().map(|s| s * s).sum::<f32>() / x.len() as f32).sqrt()
}

fn worst(a: &[f32], b: &[f32]) -> f32 {
    a.iter()
        .zip(b)
        .map(|(x, y)| (x - y).abs())
        .fold(0.0f32, f32::max)
}

#[test]
fn the_wires_pitches_and_the_loops_gain_are_what_the_page_draws() {
    // The same numbers are in ui/test.js.
    let pitches = [
        (2800.0, 0.3, 0, 0, 2800.0),
        (2800.0, 0.3, 1, 0, 2900.8),
        (1000.0, 1.0, 1, 2, 6052.48),
        (500.0, 0.0, 0, 1, 1378.0),
    ];
    for (pitch, spread, side, mode, want) in pitches {
        let got = mode_hz(pitch, spread, side, mode);
        assert!(
            (got - want).abs() < 1e-2,
            "{pitch} {spread} {side} {mode}: {got}"
        );
    }
    let gains = [
        (0.5, 0.4, 0.5),
        (1.0, 1.0, 2.5),
        (0.0, 1.0, 0.0),
        (0.8, 0.5, 1.0),
    ];
    for (shake, ping, want) in gains {
        let got = loop_gain(shake, ping);
        assert!((got - want).abs() < 1e-6, "{shake} {ping}: {got}");
    }
    assert!((rings_for(0.4, 0.5) - 0.8).abs() < 1e-6);
    assert!((rings_for(1.0, 0.0) - 1.0).abs() < 1e-6);
    assert!(rings_for(0.2, 1.0).is_infinite());
}

// A note at 300 Hz for `seconds`, held steady from its first sample.
fn note(seconds: f32) -> Vec<f32> {
    signals::sine(RATE, seconds, 300.0, 0.2)
}

// How strong the sidebands the wire puts on the 300 Hz note are, from
// `from` seconds for a tenth of a second: the wire's pitch less and
// plus the note's.
fn shimmer(x: &[f32], from: f32) -> f32 {
    near(x, 2500.0, from, 0.1).min(near(x, 3100.0, from, 0.1))
}

#[test]
fn a_hit_shakes_the_wire_and_the_note_after_it_shimmers() {
    let input = then(&[hit(), note(0.8)]);
    let rung = &through(&mut with(&[]), &input)[0];
    let still = &through(&mut with(&[(SHAKE, 0.0)]), &input)[0];
    let (early, unshaken) = (shimmer(rung, 0.05), shimmer(still, 0.05));
    assert!(early > 0.003, "{early}");
    assert!(early > unshaken * 20.0, "{early} against {unshaken}");
    // As the wire rings down, so does the shimmer.
    let later = shimmer(rung, 0.6);
    assert!(later < early * 0.3, "{later} after {early}");
    // And the meter says the wire moved.
    let mut runner = with(&[]);
    through(&mut runner, &then(&[hit(), silence(0.05)]));
    assert!(runner.meters()[WIRE] > 0.5, "{}", runner.meters()[WIRE]);
}

#[test]
fn ping_is_the_wires_own_ring_heard_after_the_hit() {
    let input = then(&[hit(), silence(0.6)]);
    let rung = &through(&mut with(&[(SHAKE, 30.0), (PING, 100.0)]), &input)[0];
    let none = &through(&mut with(&[(SHAKE, 30.0), (PING, 0.0)]), &input)[0];
    let ring = near(rung, 2800.0, 0.07, 0.2);
    assert!(ring > 1e-3, "{ring}");
    // With no Ping the valve is silent once the hit has gone: the wire
    // only moves the gain of a sound that is there.
    let quiet = near(none, 2800.0, 0.07, 0.2);
    assert!(quiet < 1e-6, "{quiet}");
    // What is left is the valve coming back to nought after the hit,
    // too slow to be heard and 90 dB down as well.
    let left = rms(&none[(0.07 * RATE) as usize..]);
    assert!(left < 3e-5, "{left}");
}

#[test]
fn the_ring_dies_as_fast_as_ring_and_the_loop_say() {
    // Shake 50% and Ping 40%: the loop gives back half, so a ring of
    // 0.3 s lasts 0.6 s: 30 dB down in 0.3 s.
    let out = &through(&mut with(&[(RING, 0.3)]), &then(&[hit(), silence(1.0)]))[0];
    let (early, late) = (near(out, 2800.0, 0.1, 0.1), near(out, 2800.0, 0.4, 0.1));
    let fell = 20.0 * (early / late).log10();
    let want = 60.0 * 0.3 / rings_for(0.3, loop_gain(0.5, 0.4));
    assert!((fell - want).abs() < 4.0, "fell {fell} dB, wanted {want}");
}

#[test]
fn a_longer_ring_rings_longer() {
    let tail = |ring: f64| {
        let out = &through(&mut with(&[(RING, ring)]), &then(&[hit(), silence(1.0)]))[0];
        near(out, 2800.0, 0.7, 0.1) / near(out, 2800.0, 0.07, 0.1)
    };
    assert!(tail(1.0) > tail(0.1) * 100.0, "{} {}", tail(1.0), tail(0.1));
}

#[test]
fn past_one_the_loop_holds_the_ring_up_at_the_wires_pitch() {
    let input = then(&[hit(), silence(2.5)]);
    // Shake and Ping full: the loop gives back two and a half times.
    let howl = &through(&mut with(&[(SHAKE, 100.0), (PING, 100.0)]), &input)[0];
    let held = near(howl, 2800.0, 2.0, 0.2);
    assert!(held > 0.01, "{held}");
    // At the wire's pitch, not elsewhere, and held in check.
    assert!(held > at(howl, 2000.0, 2.0, 0.2) * 20.0);
    // Held where the wire meets the end of its travel: under -18 dB.
    let loudest = howl[SECOND..].iter().fold(0.0f32, |m, s| m.max(s.abs()));
    assert!(loudest < 0.13, "{loudest}");
    // Under one it dies.
    let died = &through(&mut with(&[(SHAKE, 40.0), (RING, 0.2)]), &input)[0];
    let left = rms(&died[2 * SECOND..]);
    assert!(left < 1e-5, "{left}");
}

#[test]
fn sway_moves_the_valves_gain_at_the_wires_pitch() {
    // The sidechain holds the wire ringing at its pitch; the sound
    // going through grows sidebands that far either side of itself.
    let note = signals::sine(RATE, 1.0, 300.0, 0.2);
    let shaker = signals::sine(RATE, 1.0, 2800.0, 0.05);
    let sided = |sway: f64| {
        let out = keyed(
            &mut with(&[(KEY, 1.0), (PING, 0.0), (SWAY, sway)]),
            &note,
            &shaker,
        );
        near(&out, 2500.0, 0.5, 0.4).min(near(&out, 3100.0, 0.5, 0.4))
    };
    assert!(sided(100.0) > 0.02, "{}", sided(100.0));
    assert!(sided(0.0) < 1e-3, "{}", sided(0.0));
}

#[test]
fn a_sidechain_shakes_the_wire_only_when_it_is_on() {
    let held = note(1.0);
    let shaker = then(&[hit(), silence(0.98)]);
    let nothing = vec![0.0; held.len()];
    // Off: the other track is not heard at all.
    let off = keyed(&mut with(&[]), &held, &shaker);
    let plain = keyed(&mut with(&[]), &held, &nothing);
    assert!(worst(&off, &plain) < 1e-7, "{}", worst(&off, &plain));
    // On: its hit shakes this valve's wire, and this note shimmers.
    let on = keyed(&mut with(&[(KEY, 1.0)]), &held, &shaker);
    assert!(shimmer(&on, 0.05) > 0.003, "{}", shimmer(&on, 0.05));
    // On with nothing routed: this sound's own hit shakes nothing.
    let own = then(&[hit(), note(0.98)]);
    let unrouted = keyed(&mut with(&[(KEY, 1.0)]), &own, &nothing);
    let unshaken = keyed(&mut with(&[(SHAKE, 0.0)]), &own, &nothing);
    assert!(worst(&unrouted, &unshaken) < 1e-7);
}

#[test]
fn spread_tunes_the_right_wire_apart_from_the_left() {
    let input = then(&[hit(), silence(0.6)]);
    let out = through(&mut with(&[(SPREAD, 100.0)]), &input);
    let (low, high) = (2800.0, 2800.0 * 1.12);
    assert!(near(&out[0], low, 0.07, 0.2) > near(&out[0], high, 0.07, 0.2) * 3.0);
    assert!(near(&out[1], high, 0.07, 0.2) > near(&out[1], low, 0.07, 0.2) * 3.0);
    // With none, the two sides are one.
    let same = through(&mut with(&[(SPREAD, 0.0)]), &input);
    assert!(worst(&same[0], &same[1]) < 1e-7);
}

#[test]
fn unshaken_it_is_the_plain_valve() {
    let voice = signals::sung(RATE);
    let a = &through(
        &mut with(&[(SHAKE, 0.0), (SWAY, 100.0), (PING, 100.0)]),
        &voice,
    )[0];
    let b = &through(&mut with(&[(SHAKE, 0.0), (SWAY, 0.0), (PING, 0.0)]), &voice)[0];
    assert!(worst(a, b) < 1e-7, "{}", worst(a, b));
}

#[test]
fn pitch_moves_where_it_rings() {
    let input = then(&[hit(), silence(0.6)]);
    let out = &through(&mut with(&[(PITCH, 1200.0)]), &input)[0];
    assert!(near(out, 1200.0, 0.07, 0.2) > near(out, 2800.0, 0.07, 0.2) * 10.0);
}

#[test]
fn matched_it_goes_out_as_loud_as_it_came_in() {
    let loud = |x: &[f32]| signals::loudness(RATE, [x, x]);
    let voice = signals::sung(RATE);
    let mut runner = with(&[(MATCH, 1.0), (SWAY, 100.0), (SHAKE, 80.0)]);
    let out = &through(&mut runner, &voice)[0];
    let late = runner.latency() as usize;
    let (came, went) = (loud(&voice[SECOND..]), loud(&out[SECOND + late..]));
    let db = 20.0 * (went / came).log10();
    assert!(db.abs() < 1.0, "{db}");
}

#[test]
fn at_no_mix_nothing_of_the_valve_is_heard() {
    let input = then(&[hit(), silence(0.3)]);
    let mut runner = with(&[(MIX, 0.0), (SHAKE, 100.0), (PING, 100.0)]);
    let out = &through(&mut runner, &input)[0];
    let late = runner.latency() as usize;
    let off = worst(&out[late..], &input);
    assert!(off < 1e-6, "{off}");
}

#[test]
fn what_the_valve_leaves_standing_is_taken_off() {
    use kit_test::checks::the_bend_leaves_no_offset;
    // As it opens, and pushed into a valve set as lopsided as it goes.
    the_bend_leaves_no_offset::<Shiver>(&[]);
    the_bend_leaves_no_offset::<Shiver>(&[
        (shiver::GAIN_IN, 12.0),
        (shiver::TUBE_STAGE, 0.0),
        (shiver::TUBE_BIAS, 60.0),
        (shiver::TUBE_GRID, 60.0),
        (shiver::TUBE_BLOOM, 40.0),
    ]);
}
