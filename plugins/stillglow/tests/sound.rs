//! What Stillglow itself promises: written before the code that keeps
//! each promise.

use kit::{Param, Plugin, Runner};
use kit_dsp::{Tube, TubeShape};
use kit_test::signals;
use stillglow::{
    AS_MOVING, GAIN_IN, HEARS, HELD, KEY, LEAN, LET_GO, MATCH, MIX, MOVING, OUTPUT, OVERSAMPLING,
    RESTS, SETTLE, STEADY, STILL, STRUCK, Stillglow, TUBE_BIAS, TUBE_STAGE, ladder, lean_at,
    made_up, note_fraction, push_at, slope_at,
};

const RATE: f32 = 48_000.0;
const SECOND: usize = RATE as usize;
// Oversampling off, so the valve runs at the rate it is fed and can
// be held against the kit's own, sample for sample.
const OFF: (usize, f64) = (OVERSAMPLING, 1.0);
// Nothing of Stillglow's own: no push either way, and no lean.
const FLAT: [(usize, f64); 3] = [(MOVING, 0.0), (HELD, 0.0), (LEAN, 0.0)];

// A runner with each named setting at a value in its own terms.
fn with(settings: &[(usize, f64)]) -> Runner<Stillglow> {
    let mut runner = Runner::<Stillglow>::new(RATE, 256);
    for &(index, plain) in settings {
        let p: &Param = &Stillglow::PARAMS[index];
        runner.params[index] = p.normalized(plain);
    }
    runner.settle();
    runner
}

// Renders a mono `input` on both sides, after half a second of
// silence to settle the settings, with what the plugin is late by
// taken off the front, and gives back the left.
fn left(runner: &mut Runner<Stillglow>, input: &[f32]) -> Vec<f32> {
    let lead = vec![vec![0.0; SECOND / 2]; 2];
    runner.render(&lead, lead[0].len(), 256);
    let late = runner.latency() as usize;
    let padded: Vec<f32> = input.iter().copied().chain(vec![0.0; late]).collect();
    let out = runner.render(&[padded.clone(), padded.clone()], padded.len(), 256);
    out[0][late..].to_vec()
}

// The same with a sidechain beside it.
fn keyed(runner: &mut Runner<Stillglow>, input: &[f32], key: &[f32]) -> Vec<f32> {
    let lead = vec![vec![0.0; SECOND / 2]; 4];
    runner.render(&lead, lead[0].len(), 256);
    let late = runner.latency() as usize;
    let pad = |x: &[f32]| -> Vec<f32> { x.iter().copied().chain(vec![0.0; late]).collect() };
    let all = vec![pad(input), pad(input), pad(key), pad(key)];
    let out = runner.render(&all, all[0].len(), 256);
    out[0][late..].to_vec()
}

fn rms(x: &[f32]) -> f32 {
    (x.iter().map(|s| s * s).sum::<f32>() / x.len().max(1) as f32).sqrt()
}

fn db(ratio: f32) -> f32 {
    20.0 * ratio.max(1e-12).log10()
}

fn seconds(x: &[f32], from: f32, to: f32) -> &[f32] {
    &x[(from * RATE) as usize..(to * RATE) as usize]
}

// How much of `x` is at `hz`: the level of that one pitch.
fn at(x: &[f32], hz: f32) -> f32 {
    let w = std::f64::consts::TAU * hz as f64 / RATE as f64;
    let (re, im) = x
        .iter()
        .enumerate()
        .fold((0.0f64, 0.0f64), |(re, im), (i, s)| {
            let (sin, cos) = (w * i as f64).sin_cos();
            (re + *s as f64 * cos, im + *s as f64 * sin)
        });
    (2.0 * (re * re + im * im).sqrt() / x.len() as f64) as f32
}

// The even harmonics of a note at `hz` against its odd ones, the
// second to the seventh, in dB.
fn even_over_odd(x: &[f32], hz: f32) -> f32 {
    let sum = |ks: &[usize]| {
        ks.iter()
            .map(|k| at(x, hz * *k as f32).powi(2))
            .sum::<f32>()
            .sqrt()
    };
    db(sum(&[2, 4, 6]) / sum(&[3, 5, 7]))
}

// A tone at `hz`, its pitch swung by `swing` cents at 5.5 Hz, for
// `n` samples, with soft edges.
fn tone(hz: f32, swing: f32, n: usize) -> Vec<f32> {
    let mut phase = 0.0f32;
    (0..n)
        .map(|i| {
            let t = i as f32 / RATE;
            let edge = (t / 0.02).min((n - i) as f32 / RATE / 0.02).min(1.0);
            let bend = 2f32.powf(swing / 1200.0 * (std::f32::consts::TAU * 5.5 * t).sin());
            phase = (phase + hz * bend / RATE).fract();
            0.3 * edge * (std::f32::consts::TAU * phase).sin()
        })
        .collect()
}

// Three seconds of one note held: 200 Hz, which fits a whole number
// of times into any whole second.
fn held_note() -> Vec<f32> {
    tone(200.0, 0.0, 3 * SECOND)
}

// Three seconds of a run up and down a scale, a note every 120 ms,
// as loud as the held note.
fn run() -> Vec<f32> {
    let scale = [220.0, 247.0, 277.0, 294.0, 330.0, 370.0, 415.0, 440.0];
    let step = (0.12 * RATE) as usize;
    (0..3 * SECOND / step)
        .flat_map(|k| {
            let up = k % 14;
            let at = if up < 8 { up } else { 14 - up };
            tone(scale[at], 0.0, step)
        })
        .collect()
}

// How far apart two renders are, from `from` to `to` seconds, against
// how loud the first is, in dB.
fn apart(a: &[f32], b: &[f32], from: f32, to: f32) -> f32 {
    let (a, b) = (seconds(a, from, to), seconds(b, from, to));
    let off: Vec<f32> = a.iter().zip(b).map(|(x, y)| x - y).collect();
    db(rms(&off) / rms(a))
}

#[test]
fn the_push_and_the_lean_run_from_moving_to_held_in_a_straight_line() {
    // The same numbers are in ui/test.js.
    let pushes = [
        (0.0, 12.0, 0.0, 0.0),
        (0.0, 12.0, 1.0, 12.0),
        (-6.0, 18.0, 0.25, 0.0),
        (6.0, -6.0, 0.5, 0.0),
        (0.0, 12.0, -1.0, 0.0),
        (0.0, 12.0, 2.0, 12.0),
    ];
    for (moving, held, still, want) in pushes {
        let got = push_at(moving, held, still);
        assert!((got - want).abs() < 1e-5, "{moving} {held} {still}: {got}");
    }
    let leans = [
        (50.0, 0.0, 0.0),
        (50.0, 1.0, 0.5),
        (-100.0, 0.5, -0.5),
        (100.0, 3.0, 1.0),
    ];
    for (lean, still, want) in leans {
        let got = lean_at(lean, still);
        assert!((got - want).abs() < 1e-5, "{lean} {still}: {got}");
    }
}

#[test]
fn the_note_meter_is_evenly_in_octaves() {
    // The same numbers are in ui/test.js.
    let notes = [(100.0, 0.0), (1200.0, 1.0), (346.41, 0.5), (30.0, 0.0)];
    for (hz, want) in notes {
        let got = note_fraction(hz);
        assert!((got - want).abs() < 1e-3, "{hz} Hz: {got}");
    }
}

#[test]
fn a_quiet_sound_is_made_up_to_what_the_valve_alone_gives_it() {
    // A pentode resting in the middle rises at one; leaning it off
    // the middle flattens it, and the push is all Stillglow's own.
    assert!((slope_at(0.0, 0.0, 2) - 1.0).abs() < 1e-3);
    assert!(slope_at(0.5, 0.0, 2) < 0.85);
    // Pushed 12 dB and not leant: four times.
    assert!((made_up(12.0, 0.0, 0.0, 0.0, 2) - db_gain(12.0)).abs() < 1e-3);
    // Leant: what the lean takes off is made up as well.
    let leant = made_up(0.0, 0.2, 0.5, 0.0, 2);
    let want = slope_at(0.7, 0.0, 2) / slope_at(0.2, 0.0, 2);
    assert!((leant - want).abs() < 1e-4, "{leant} against {want}");
}

fn db_gain(db: f32) -> f32 {
    10f32.powf(db / 20.0)
}

#[test]
fn the_picture_s_harmonics_turn_from_odd_to_even_as_it_leans() {
    // The same numbers are in ui/test.js.
    let straight = ladder(0.25, 12.0, 0.0, 0.0, 0.0, 2);
    let leant = ladder(0.25, 12.0, 0.0, 0.5, 0.0, 2);
    // A pentode in the middle of its curve gives no even harmonics.
    for k in [0, 2, 4, 6] {
        assert!(straight[k] < -100.0, "rung {} at {}", k + 2, straight[k]);
    }
    // The third is there, and leaning brings the second over it.
    assert!(straight[1] > -30.0, "third at {}", straight[1]);
    assert!(
        leant[0] > leant[1],
        "second {} third {}",
        leant[0],
        leant[1]
    );
    assert!(leant[0] > -25.0, "second at {}", leant[0]);
    // Two cases worked through, the second to the fifth: the same
    // numbers are in ui/test.js.
    let cases = [
        (
            (0.25, 12.0, 0.0, 0.5, 0.0, 2),
            [-15.507, -28.817, -34.831, -79.681],
        ),
        (
            (0.25, 6.0, 0.2, 0.3, 0.4, 0),
            [-18.950, -37.726, -47.752, -85.474],
        ),
    ];
    for ((level, push, bias, swing, grid, stage), want) in cases {
        let got = ladder(level, push, bias, swing, grid, stage);
        for k in 0..4 {
            assert!(
                (got[k] - want[k]).abs() < 0.05,
                "rung {}: {}",
                k + 2,
                got[k]
            );
        }
    }
    // Quiet and not pushed, little of either.
    let quiet = ladder(0.01, 0.0, 0.0, 0.0, 0.0, 2);
    assert!(quiet.iter().all(|r| *r < -60.0), "{quiet:?}");
}

#[test]
fn with_nothing_of_its_own_it_is_the_kit_s_valve() {
    // No push and no lean: oversampling off, levels at nought and Mix
    // full, against `kit_dsp::Tube` fed the same sound and set the
    // same.
    let input = signals::sung(RATE);
    let settings = [
        FLAT.as_slice(),
        &[OFF, (GAIN_IN, 6.0), (OUTPUT, 0.0), (MIX, 100.0)],
        &[(TUBE_STAGE, 0.0), (TUBE_BIAS, 20.0)],
    ]
    .concat();
    let out = left(&mut with(&settings), &input);
    let mut tube = Tube::new(RATE);
    tube.set(TubeShape {
        stage: 0,
        bias: 0.2,
        ..TubeShape::default()
    });
    tube.turns(kit_dsp::PLAYING_TURNS);
    (0..SECOND / 2).for_each(|_| {
        tube.next(0.0, 0.0);
    });
    let push = db_gain(6.0);
    let own: Vec<f32> = input.iter().map(|x| tube.next(x * push, 0.0)).collect();
    let worst = out
        .iter()
        .zip(&own)
        .map(|(a, b)| (a - b).abs())
        .fold(0.0f32, f32::max);
    assert!(worst < 1e-4, "off the kit's valve by up to {worst}");
}

#[test]
fn a_held_note_turns_to_even_harmonics_and_a_run_is_left_as_it_was() {
    let held = left(&mut with(&[]), &held_note());
    let plain = left(&mut with(&FLAT), &held_note());
    let (glowed, straight) = (
        even_over_odd(seconds(&held, 2.0, 3.0), 200.0),
        even_over_odd(seconds(&plain, 2.0, 3.0), 200.0),
    );
    // Held, the even harmonics are over the odd; run straight, the
    // odd are far over the even, and the turn is a large one.
    assert!(glowed > 0.0, "held: even {glowed} dB over odd");
    assert!(straight < -15.0, "flat: even {straight} dB over odd");
    assert!(glowed - straight > 20.0, "{glowed} against {straight}");
    // And the held note is changed far more than a run is.
    let ran = left(&mut with(&[]), &run());
    let ran_plain = left(&mut with(&FLAT), &run());
    let (on_held, on_run) = (
        apart(&plain, &held, 2.0, 3.0),
        apart(&ran_plain, &ran, 1.0, 3.0),
    );
    // It was -9.6 while the valve left an offset on the held note, and
    // that was counted: without it the same note had changed by -13.8.
    assert!(on_held > -15.0, "the held note changed by {on_held} dB");
    assert!(
        on_held - on_run > 12.0,
        "held {on_held} dB, run {on_run} dB"
    );
}

#[test]
fn a_held_note_grows_richer_not_louder() {
    let held = left(&mut with(&[]), &held_note());
    let plain = left(&mut with(&FLAT), &held_note());
    let (glowed, straight) = (
        at(seconds(&held, 2.0, 3.0), 200.0),
        at(seconds(&plain, 2.0, 3.0), 200.0),
    );
    let gained = db(glowed / straight);
    assert!((-4.0..0.5).contains(&gained), "the note moved {gained} dB");
}

#[test]
fn moving_is_the_push_while_the_pitch_moves() {
    // A run at Moving 18 dB is bent hard, as a run at Moving 0 is not.
    let hard = left(&mut with(&[(MOVING, 18.0), (LEAN, 0.0)]), &run());
    let soft = left(&mut with(&[(MOVING, 0.0), (LEAN, 0.0)]), &run());
    let gap = apart(&soft, &hard, 1.0, 3.0);
    assert!(gap > -12.0, "Moving 18 against 0: {gap} dB apart");
}

#[test]
fn vibrato_inside_steady_still_glows() {
    let sung = |steady: f64| {
        let note = tone(200.0, 40.0, 3 * SECOND);
        let out = left(&mut with(&[(STEADY, steady)]), &note);
        let plain = left(
            &mut with(&[FLAT.as_slice(), &[(STEADY, steady)]].concat()),
            &note,
        );
        apart(&plain, &out, 2.0, 3.0)
    };
    let (wide, narrow) = (sung(80.0), sung(10.0));
    assert!(wide - narrow > 10.0, "Steady 80 {wide} dB, 10 {narrow} dB");
}

#[test]
fn settle_and_let_go_are_heard() {
    let changed = |settings: &[(usize, f64)], note: &[f32], from: f32, to: f32| {
        let out = left(&mut with(settings), note);
        let plain = left(&mut with(&[settings, FLAT.as_slice()].concat()), note);
        apart(&plain, &out, from, to)
    };
    // Half a second in, a short Settle has glowed and a long one not.
    let quick = changed(&[(SETTLE, 150.0)], &held_note(), 0.4, 0.6);
    let slow = changed(&[(SETTLE, 4000.0)], &held_note(), 0.4, 0.6);
    assert!(quick - slow > 10.0, "Settle 150 {quick} dB, 4000 {slow} dB");
    // Just after a new note, a long Let go is still glowing.
    let then = [tone(200.0, 0.0, 2 * SECOND), tone(300.0, 0.0, SECOND)].concat();
    let kept = changed(&[(LET_GO, 1000.0), (SETTLE, 4000.0)], &then, 2.15, 2.25);
    let gone = changed(&[(LET_GO, 10.0), (SETTLE, 4000.0)], &then, 2.15, 2.25);
    assert!(kept - gone > 6.0, "Let go 1000 {kept} dB, 10 {gone} dB");
}

#[test]
fn a_rest_said_to_be_moving_takes_the_glow_back() {
    let note = [held_note(), vec![0.0; SECOND / 2], held_note()].concat();
    let settled_glow = |settings: &[(usize, f64)]| {
        let out = left(&mut with(settings), &note);
        let plain = left(&mut with(&[settings, FLAT.as_slice()].concat()), &note);
        apart(&plain, &out, 3.5, 3.7)
    };
    let kept = settled_glow(&[(SETTLE, 2000.0)]);
    let back = settled_glow(&[(SETTLE, 2000.0), (RESTS, AS_MOVING as f64)]);
    assert!(kept - back > 10.0, "kept {kept} dB, taken back {back} dB");
}

#[test]
fn a_held_note_on_the_sidechain_makes_this_track_glow() {
    let glow = |settings: &[(usize, f64)], key: &[f32]| {
        let out = keyed(&mut with(settings), &run(), key);
        let plain = keyed(
            &mut with(&[settings, FLAT.as_slice()].concat()),
            &run(),
            key,
        );
        apart(&plain, &out, 2.0, 3.0)
    };
    let on = glow(&[(KEY, 1.0)], &held_note());
    let off = glow(&[], &held_note());
    assert!(on - off > 12.0, "keyed {on} dB, not keyed {off} dB");
    // Routed nothing, nothing is held, whatever this track plays.
    let unrouted = {
        let out = keyed(
            &mut with(&[(KEY, 1.0)]),
            &held_note(),
            &vec![0.0; 3 * SECOND],
        );
        let plain = keyed(
            &mut with(&[(KEY, 1.0), (MOVING, 0.0), (HELD, 0.0), (LEAN, 0.0)]),
            &held_note(),
            &vec![0.0; 3 * SECOND],
        );
        apart(&plain, &out, 2.0, 3.0)
    };
    assert!(unrouted < -60.0, "unrouted: {unrouted} dB");
}

#[test]
fn dry_is_the_input_at_the_output_level() {
    let input = signals::sung(RATE);
    let out = left(&mut with(&[(MIX, 0.0), (OUTPUT, 0.0)]), &input);
    let worst = out
        .iter()
        .zip(&input)
        .map(|(o, i)| (o - i).abs())
        .fold(0.0f32, f32::max);
    assert!(worst < 1e-4, "off the dry signal by up to {worst}");
}

#[test]
fn matched_it_goes_out_as_loud_as_it_came_in() {
    let note = tone(200.0, 0.0, 6 * SECOND);
    let last = |x: &[f32]| rms(&x[4 * SECOND..6 * SECOND]);
    let came = last(&note);
    for (held, gain_in) in [(0.0, 0.0), (12.0, 0.0), (24.0, 12.0)] {
        let settings = [
            (HELD, held),
            (GAIN_IN, gain_in),
            (OUTPUT, 0.0),
            (MATCH, 1.0),
        ];
        let went = last(&left(&mut with(&settings), &note));
        assert!((went / came - 1.0).abs() < 0.03, "Held {held}: {went}");
    }
}

#[test]
fn what_the_valve_leaves_standing_is_taken_off() {
    use kit_test::checks::the_bend_leaves_no_offset;
    // As it opens, and pushed into a valve set as lopsided as it goes.
    the_bend_leaves_no_offset::<Stillglow>(&[]);
    the_bend_leaves_no_offset::<Stillglow>(&[
        (stillglow::GAIN_IN, 12.0),
        (stillglow::TUBE_STAGE, 0.0),
        (stillglow::TUBE_BIAS, 60.0),
        (stillglow::TUBE_GRID, 60.0),
        (stillglow::TUBE_BLOOM, 40.0),
    ]);
}

// Notes that ring together and die away as strings do.
fn strings(hz: &[f32], n: usize) -> Vec<f32> {
    let wave = |hz: f32, t: f32| {
        (1..4)
            .map(|k| (std::f32::consts::TAU * hz * k as f32 * t).sin() / k as f32)
            .sum()
    };
    (0..n)
        .map(|i| {
            let t = i as f32 / RATE;
            let all: f32 = hz.iter().map(|&hz| -> f32 { wave(hz, t) }).sum();
            0.12 * all * (t / 0.003).min(1.0) * 0.5f32.powf(t / 0.7)
        })
        .collect()
}

#[test]
fn a_note_struck_again_and_a_chord_are_told_as_asked() {
    let string = strings(&[220.0], SECOND);
    let chord = strings(&[196.0, 246.9, 293.7], SECOND);
    let other = strings(&[174.6, 220.0, 261.6], SECOND);
    // How still it is a tenth of a second into the second of two sounds,
    // and at the end of it.
    let still = |settings: &[(usize, f64)], second: &[f32]| {
        let first = if second == string { &string } else { &chord };
        let all = [settings, &[(SETTLE, 500.0), (LET_GO, 60.0)]].concat();
        let mut runner = with(&all);
        let mut after = |part: &[f32]| {
            runner.render(&[part.to_vec(), part.to_vec()], part.len(), 256);
            runner.meters()[STILL]
        };
        after(first);
        (after(&second[..SECOND / 8]), after(&second[SECOND / 8..]))
    };
    assert!(still(&[], &string).0 > 0.99, "as it comes, it holds on");
    let struck = still(&[(STRUCK, 2.0)], &string);
    assert!(
        struck.0 < 0.5 && struck.1 > 0.99,
        "struck again: {struck:?}"
    );
    let chords = [(HEARS, 1.0)];
    let moved = still(&chords, &other);
    assert!(moved.0 < 0.5 && moved.1 > 0.99, "another chord: {moved:?}");
}
