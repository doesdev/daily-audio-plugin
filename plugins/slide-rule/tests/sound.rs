//! What Slide Rule itself promises: a passive equaliser of two slides
//! run as it is wired, whose coils' cores drag and fill. Written before the
//! code that keeps each promise.

use kit::{Param, Plugin, Runner};
use kit_test::signals;
use slide_rule::values::{self, Slides};
use slide_rule::{
    CORE, FULL_FOOT, FULL_HIGH, FULL_LOW, GAIN_IN, HIGH, HIGH_AT, LOW, LOW_AT, MATCH, MIX, OUTPUT,
    SlideRule,
};

const RATE: f32 = 48_000.0;
const DUST: f64 = 0.0;
const NICKEL: f64 = 1.0;
const STEEL: f64 = 2.0;

fn with(settings: &[(usize, f64)]) -> Runner<SlideRule> {
    let mut runner = Runner::<SlideRule>::new(RATE, 256);
    for &(index, plain) in settings {
        let p: &Param = &SlideRule::PARAMS[index];
        runner.params[index] = p.normalized(plain);
    }
    runner.settle();
    runner
}

fn both(runner: &mut Runner<SlideRule>, input: &[f32]) -> Vec<f32> {
    let sides = [input.to_vec(), input.to_vec()];
    runner.render(&sides, input.len(), 256).remove(0)
}

fn db(ratio: f64) -> f64 {
    20.0 * ratio.max(1e-12).log10()
}

// Both slides and the pitch each is switched to.
fn slides(low: f64, low_at: usize, high: f64, high_at: usize) -> Vec<(usize, f64)> {
    vec![
        (LOW, low),
        (LOW_AT, low_at as f64),
        (HIGH, high),
        (HIGH_AT, high_at as f64),
    ]
}

fn and(mut all: Vec<(usize, f64)>, more: &[(usize, f64)]) -> Vec<(usize, f64)> {
    all.extend_from_slice(more);
    all
}

// How loud a tone at `hz` comes out at its pitch and at each multiple of
// it to the fifth, over how loud it went in, in dB, and how far round it
// comes back, in degrees.
fn tone(settings: &[(usize, f64)], hz: f64, level: f64) -> ([f64; 5], f64) {
    let mut runner = with(settings);
    let n = RATE as usize / 2;
    let turn = |i: f64| std::f64::consts::TAU * hz * i / RATE as f64;
    let sound: Vec<f32> = (0..3 * n)
        .map(|i| (level * turn(i as f64).sin()) as f32)
        .collect();
    let out = both(&mut runner, &sound);
    let late = runner.latency() as f64;
    let (mut sums, mut weighed) = ([[0.0f64; 2]; 5], 0.0);
    for (i, y) in out.iter().enumerate().skip(2 * n) {
        let eased = (std::f64::consts::PI * (i - 2 * n) as f64 / n as f64)
            .sin()
            .powi(6);
        weighed += eased;
        for (by, sum) in (1..).zip(sums.iter_mut()) {
            let at = turn(i as f64 - late) * by as f64;
            sum[0] += eased * *y as f64 * at.sin();
            sum[1] += eased * *y as f64 * at.cos();
        }
    }
    let round = sums[0][1].atan2(sums[0][0]).to_degrees();
    (
        sums.map(|[s, c]| db(2.0 * s.hypot(c) / weighed / level)),
        round,
    )
}

fn lift(settings: &[(usize, f64)], hz: f64) -> f64 {
    tone(settings, hz, 0.001).0[0]
}

#[test]
fn with_both_slides_in_the_middle_it_gives_back_what_it_was_given() {
    for core in [DUST, NICKEL, STEEL] {
        let flat = and(slides(0.0, 0, 0.0, 0), &[(CORE, core)]);
        for hz in [30.0, 440.0, 5000.0, 15_000.0] {
            let ([first, second, third, ..], round) = tone(&flat, hz, 0.5);
            assert!(first.abs() < 0.01, "{hz}: {first}");
            assert!(second < -100.0 && third < -100.0, "{hz}: {second}, {third}");
            assert!(round.abs() < 1.0, "{hz} is turned by {round}");
        }
    }
}

#[test]
fn it_is_the_circuit_wherever_the_slides_are() {
    for (low, low_at, high, high_at) in [
        (12.0, 0, 12.0, 0),
        (12.0, 1, -16.0, 2),
        (-16.0, 0, 8.0, 3),
        (-7.0, 1, -5.0, 1),
        (3.3, 0, 5.1, 2),
        (0.0, 0, 12.0, 3),
    ] {
        let at = Slides {
            low,
            low_at,
            high,
            high_at,
        };
        let wiring = values::wiring(&at, values::core(0).1);
        for hz in [
            30.0, 100.0, 500.0, 2000.0, 3000.0, 6000.0, 10_000.0, 15_000.0,
        ] {
            let [re, im] = wiring.at(hz);
            let want = db(re.hypot(im) / values::flat());
            let got = lift(&slides(low, low_at, high, high_at), hz);
            // Far down, what takes a standing level off takes a little of
            // the lowest notes too: a fiftieth of a decibel of what came
            // in, and more of what little is left of it.
            let within = if want < -20.0 { 0.35 } else { 0.2 };
            assert!((got - want).abs() < within, "{at:?} at {hz}: {got}, {want}");
        }
    }
}

#[test]
fn every_notch_is_two_decibels_from_the_last() {
    let mut was = lift(&slides(-16.0, 0, 0.0, 0), 100.0);
    for notch in -7..=6 {
        // The cut is marked for 100 Hz and this lift for 40.
        let hz = if notch < 0 { 100.0 } else { 40.0 };
        let now = lift(&slides(notch as f64 * 2.0, 0, 0.0, 0), hz);
        let by = now - was;
        assert!((1.5..2.6).contains(&by), "notch {notch}: {by}");
        was = now;
    }
}

#[test]
fn a_cut_does_not_hear_the_pitch_switch() {
    let one = lift(&slides(-8.0, 0, -8.0, 0), 5000.0);
    let other = lift(&slides(-8.0, 1, -8.0, 3), 5000.0);
    assert!((one - other).abs() < 1e-3, "{one} and {other}");
}

// How loud the third harmonic of a low note is under the note itself.
fn third(core: f64, level: f64) -> f64 {
    let set = and(slides(12.0, 0, 0.0, 0), &[(CORE, core), (GAIN_IN, 6.0)]);
    let ([first, _, third, ..], _) = tone(&set, 40.0, level);
    third - first
}

#[test]
fn each_core_bends_in_its_own_way() {
    // Quiet, steel drags where the others are clean; loud, nickel is
    // full where dust has hardly begun.
    let quiet = [DUST, NICKEL, STEEL].map(|core| third(core, 0.05));
    let loud = [DUST, NICKEL, STEEL].map(|core| third(core, 0.7));
    assert!(quiet[2] > quiet[0] + 12.0, "{quiet:?}");
    assert!(quiet[0] < -60.0 && quiet[1] < -70.0, "{quiet:?}");
    assert!(loud[1] > loud[0] + 12.0 && loud[1] > -32.0, "{loud:?}");
}

#[test]
fn what_it_adds_when_quiet_falls_with_the_level_and_not_its_square() {
    // A curve alone adds a third harmonic that falls 2 dB for each the
    // note does, and so soon none. One that comes of a core dragging
    // falls about 1.
    let (loud, quiet) = (third(STEEL, 0.05), third(STEEL, 0.005));
    let by = loud - quiet;
    assert!(by > 15.0 && by < 27.0, "{loud} and {quiet}");
}

#[test]
fn full_a_high_lift_gives_way_and_a_low_one_does_not() {
    // The high one rings, and a coil that fills no longer rings with its
    // capacitor. The low one only stands out of the way, and can lift no
    // further than what the circuit had taken off.
    let lost = |set: Vec<(usize, f64)>, hz: f64| {
        let at = |level: f64| {
            let set = and(set.clone(), &[(CORE, NICKEL), (GAIN_IN, 18.0)]);
            tone(&set, hz, level).0[0]
        };
        at(0.001) - at(0.9)
    };
    let high = lost(slides(0.0, 0, 12.0, 0), 3000.0);
    let low = lost(slides(12.0, 0, 0.0, 0), 40.0);
    assert!(high > 1.5 && low.abs() < 0.3, "{high} and {low}");
}

#[test]
fn the_meters_say_which_coil_is_working() {
    let full = |set: Vec<(usize, f64)>, hz: f32| {
        let mut runner = with(&set);
        both(&mut runner, &signals::sine(RATE, 0.5, hz, 0.7));
        let meters = runner.meters();
        [FULL_LOW, FULL_HIGH, FULL_FOOT].map(|n| meters[n])
    };
    let low = full(slides(12.0, 0, 0.0, 0), 40.0);
    assert!(low[0] > 0.2 && low[1] == 0.0 && low[2] == 0.0, "{low:?}");
    let high = full(slides(0.0, 0, 12.0, 0), 3000.0);
    assert!(high[0] == 0.0 && high[1] > 0.0 && high[2] > 0.0, "{high:?}");
    let cut = full(slides(-16.0, 0, -16.0, 0), 200.0);
    assert!(cut[0] > 0.0 && cut[1] > 0.0 && cut[2] == 0.0, "{cut:?}");
}

#[test]
fn changing_a_coil_or_its_core_does_not_click() {
    // Over a steady low note, with the slide up: another pitch, and
    // then another core. No step in the sound is far past the note's.
    let mut runner = with(&slides(12.0, 0, 8.0, 0));
    let sound = signals::sine(RATE, 2.0, 40.0, 0.1);
    let mut out = Vec::new();
    for (n, part) in sound.chunks(24_000).enumerate() {
        if n == 1 {
            for (at, plain) in [(LOW_AT, 1.0), (HIGH_AT, 3.0)] {
                runner.params[at] = SlideRule::PARAMS[at].normalized(plain);
            }
        }
        if n == 2 {
            runner.params[CORE] = SlideRule::PARAMS[CORE].normalized(NICKEL);
        }
        if n == 3 {
            for at in [LOW, HIGH] {
                runner.params[at] = SlideRule::PARAMS[at].normalized(-16.0);
            }
        }
        out.extend(both(&mut runner, part));
    }
    let bend = |from: usize, to: usize| {
        out[from..to]
            .windows(3)
            .map(|w| (w[0] - 2.0 * w[1] + w[2]).abs())
            .fold(0.0f32, f32::max)
    };
    let still = bend(20_000, 23_900);
    for from in [23_900, 47_900, 71_900] {
        let moving = bend(from, from + 8000);
        assert!(moving < 40.0 * still && moving < 0.002, "{from}: {moving}");
    }
}

#[test]
fn matched_what_goes_out_is_as_loud_as_what_came_in() {
    let set = and(slides(8.0, 1, 8.0, 1), &[(GAIN_IN, 6.0), (MATCH, 1.0)]);
    let sound = signals::made_mix(RATE, 6.0);
    let out = both(&mut with(&set), &sound);
    let tail = RATE as usize * 3;
    let loud = |x: &[f32]| signals::loudness(RATE, [&x[tail..], &x[tail..]]) as f64;
    let (came, went) = (loud(&sound), loud(&out));
    assert!((came - went).abs() < 1.0, "{came} in, {went} out");
}

#[test]
fn with_none_of_it_in_the_mix_the_sound_comes_back_as_it_went_in() {
    let set = and(slides(12.0, 1, -9.0, 1), &[(MIX, 0.0)]);
    let mut runner = with(&set);
    let sound = signals::sung(RATE);
    let out = both(&mut runner, &sound);
    let late = runner.latency() as usize;
    for i in 24_000..sound.len() - late {
        assert!((out[i + late] - sound[i]).abs() < 1e-5, "sample {i}");
    }
}

#[test]
fn a_lopsided_sound_driven_hard_leaves_nothing_standing() {
    use kit_test::checks::the_bend_leaves_no_offset;
    the_bend_leaves_no_offset::<SlideRule>(&[]);
    for core in [NICKEL, STEEL] {
        the_bend_leaves_no_offset::<SlideRule>(&[
            (GAIN_IN, 18.0),
            (LOW, 12.0),
            (HIGH, 12.0),
            (CORE, core),
        ]);
    }
}

#[test]
fn turning_the_input_up_and_the_output_down_as_far_never_swells() {
    // From the first sample a song plays, and when a preset does it
    // half way through: what is given to one is always taken by the
    // other. With the slides in the middle that is all there is.
    let note = signals::sine(RATE, 1.0, 1000.0, 0.1);
    let far = [(GAIN_IN, 21.0), (OUTPUT, -21.0)];
    let opened = both(&mut with(&far), &note);
    let mut runner = with(&[]);
    let mut turned = both(&mut runner, &note);
    for (at, plain) in far {
        runner.params[at] = SlideRule::PARAMS[at].normalized(plain);
    }
    turned.extend(both(&mut runner, &note));
    for (sound, how) in [(opened, "opened"), (turned, "turned")] {
        let most = sound.iter().fold(0.0f32, |most, x| most.max(x.abs()));
        assert!(most < 0.102, "{how}: {most}");
    }
}

#[test]
fn full_cores_add_harmonics_and_no_hiss() {
    // The high pair on nickel, driven far past where it gives way, on a
    // sound with no hiss in it: whatever stands between the harmonics
    // was made here. What hiss is heard at these settings was in the
    // sound that came, and is lifted with everything else up there.
    let settings = and(
        slides(0.0, 0, 12.0, 0),
        &[(CORE, NICKEL), (GAIN_IN, 21.0), (OUTPUT, -21.0)],
    );
    let note: Vec<f32> = signals::sine(RATE, 2.0, 220.0, 0.2)
        .iter()
        .zip(signals::sine(RATE, 2.0, 660.0, 0.05))
        .map(|(a, b)| a + b)
        .collect();
    let out = &both(&mut with(&settings), &note)[48_000..];
    let level = |hz: f64| {
        let n = out.len() as f64;
        let (mut re, mut im) = (0.0, 0.0);
        for (i, x) in out.iter().enumerate() {
            let turn = std::f64::consts::TAU * i as f64 / n;
            // Blackman's, so that a harmonic is not heard beside itself.
            let window = 0.42 - 0.5 * turn.cos() + 0.08 * (2.0 * turn).cos();
            let (sin, cos) = (turn * hz).sin_cos();
            re += *x as f64 * window * cos;
            im += *x as f64 * window * sin;
        }
        db(re.hypot(im) * 2.0 / (0.42 * n))
    };
    assert!(level(1100.0) > -90.0, "the cores bend: {}", level(1100.0));
    let between = (4..80)
        .map(|k| level(220.0 * k as f64 + 110.0))
        .fold(f64::MIN, f64::max);
    assert!(between < -120.0, "{between}");
}
