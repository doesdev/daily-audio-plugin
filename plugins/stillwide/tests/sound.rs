//! What Stillwide itself promises: written before the code that keeps
//! each promise.

use kit::{Param, Plugin, Runner};
use kit_test::signals;
use stillwide::{
    AS_MOVING, HEARS, HELD, KEY, LET_GO, MATCH, MIX, MOVING, OUTPUT, SETTLE, SIDES_BY,
    SIDES_FURTHER, SPREAD, STEADY, STILL, STRUCK, Smear, Stillwide, note_fraction, width_at,
};

const RATE: f32 = 48_000.0;
const SECOND: usize = RATE as usize;

// A runner with each named setting at a value in its own terms.
// Every way of making the sides: Sides by, the further one, and how far
// off the middle's level a held note's sides may be. A room is not as loud
// at every pitch, as no room is.
const WAYS: [(f64, f64, f32); 5] = [
    (0.0, 0.0, 0.5),
    (1.0, 0.0, 0.5),
    (2.0, 0.0, 0.5),
    (0.0, 1.0, 0.5),
    (0.0, 2.0, 6.0),
];

fn with(settings: &[(usize, f64)]) -> Runner<Stillwide> {
    let mut runner = Runner::<Stillwide>::new(RATE, 256);
    for &(index, plain) in settings {
        let p: &Param = &Stillwide::PARAMS[index];
        runner.params[index] = p.normalized(plain);
    }
    runner.settle();
    runner
}

// Renders a mono `input` on both sides, after half a second of
// silence to settle the settings, and gives back both sides.
fn both(runner: &mut Runner<Stillwide>, input: &[f32]) -> Vec<Vec<f32>> {
    let lead = vec![vec![0.0; SECOND / 2]; 2];
    runner.render(&lead, lead[0].len(), 256);
    runner.render(&[input.to_vec(), input.to_vec()], input.len(), 256)
}

// The same with a sidechain beside it.
fn keyed(runner: &mut Runner<Stillwide>, input: &[f32], key: &[f32]) -> Vec<Vec<f32>> {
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

// The middle and the sides of what came out, from `from` to `to`
// seconds.
fn halves(out: &[Vec<f32>], from: f32, to: f32) -> (Vec<f32>, Vec<f32>) {
    let (a, b) = ((from * RATE) as usize, (to * RATE) as usize);
    let mid = (a..b).map(|i| (out[0][i] + out[1][i]) * 0.5).collect();
    let side = (a..b).map(|i| (out[0][i] - out[1][i]) * 0.5).collect();
    (mid, side)
}

// How wide it is from `from` to `to` seconds: the sides against the
// middle, in dB.
fn width(out: &[Vec<f32>], from: f32, to: f32) -> f32 {
    let (mid, side) = halves(out, from, to);
    db(rms(&side) / rms(&mid))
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

// Three seconds of one note held.
fn held_note() -> Vec<f32> {
    tone(220.0, 0.0, 3 * SECOND)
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

#[test]
fn the_width_runs_from_moving_to_held_in_a_straight_line() {
    // The same numbers are in ui/test.js.
    let cases = [
        (0.0, 0.7, 0.0, 0.0),
        (0.0, 0.7, 1.0, 0.7),
        (0.2, 0.6, 0.5, 0.4),
        (0.8, 0.1, 1.0, 0.1),
        (0.3, 0.9, -1.0, 0.3),
        (0.3, 0.9, 2.0, 0.9),
    ];
    for (moving, held, still, want) in cases {
        let got = width_at(moving, held, still);
        assert!((got - want).abs() < 1e-6, "{moving} {held} {still}: {got}");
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
fn the_sides_are_made_with_every_pitch_at_its_own_level() {
    // An all-pass: a tone at any pitch comes out as loud as it went in.
    for hz in [80.0, 440.0, 3000.0, 12_000.0] {
        let mut smear = Smear::new(RATE);
        let out: Vec<f32> = (0..SECOND)
            .map(|i| {
                let x = (std::f32::consts::TAU * hz * i as f32 / RATE).sin() as f64;
                smear.next(x, 0.009 * RATE as f64) as f32
            })
            .collect();
        let level = db(rms(&out[SECOND / 2..]) / std::f32::consts::FRAC_1_SQRT_2);
        assert!(level.abs() < 0.1, "{hz} Hz came out {level} dB");
    }
}

#[test]
fn a_held_note_opens_out_and_a_run_stays_in_the_middle() {
    let settings = [(MOVING, 0.0), (HELD, 80.0)];
    let held = width(&both(&mut with(&settings), &held_note()), 2.0, 3.0);
    let ran = width(&both(&mut with(&settings), &run()), 2.0, 3.0);
    // Held 80%: the sides two dB under the middle.
    assert!((-4.0..0.0).contains(&held), "held: sides at {held} dB");
    assert!(ran < -20.0, "a run: sides at {ran} dB");
}

#[test]
fn a_held_note_opens_as_far_by_every_way_of_making_the_sides() {
    // Smeared it is as it always was, and that is what a song from
    // before there was a choice opens with.
    assert_eq!(Stillwide::PARAMS[SIDES_BY].default, 0.0);
    for (way, further, most) in WAYS {
        let settings = [
            (MOVING, 0.0),
            (HELD, 100.0),
            (SIDES_BY, way),
            (SIDES_FURTHER, further),
        ];
        let held = width(&both(&mut with(&settings), &held_note()), 2.0, 3.0);
        assert!(held.abs() < most, "{way} {further}: sides at {held} dB");
    }
}

#[test]
fn moving_is_the_width_while_the_pitch_moves() {
    let settings = [(MOVING, 50.0), (HELD, 50.0)];
    let ran = width(&both(&mut with(&settings), &run()), 1.0, 3.0);
    assert!((ran + 6.0).abs() < 1.5, "Moving 50%: sides at {ran} dB");
}

#[test]
fn by_a_quarter_turn_mono_is_as_loud_as_it_came_in() {
    // It is turned, so it is not the same to the sample.
    let input = signals::sung(RATE);
    let settings = [(MOVING, 100.0), (HELD, 100.0), (SIDES_FURTHER, 1.0)];
    let out = both(&mut with(&settings), &input);
    let (mid, side) = halves(&out, 0.0, input.len() as f32 / RATE);
    let off = 20.0 * (rms(&mid) / rms(&input)).log10();
    assert!(off.abs() < 0.05, "mono is {off} dB louder");
    assert!(rms(&side) > 0.9 * rms(&input), "{}", rms(&side));
}

#[test]
fn what_is_heard_in_mono_is_the_sound_as_it_came_in() {
    let input = signals::sung(RATE);
    for (way, further, _) in WAYS.into_iter().filter(|way| way.1 != 1.0) {
        let settings = [
            (MOVING, 100.0),
            (HELD, 100.0),
            (SPREAD, 30.0),
            (SIDES_BY, way),
            (SIDES_FURTHER, further),
        ];
        let out = both(&mut with(&settings), &input);
        let worst = (0..input.len())
            .map(|i| ((out[0][i] + out[1][i]) * 0.5 - input[i]).abs())
            .fold(0.0f32, f32::max);
        assert!(
            worst < 1e-5,
            "{way} {further}: mono is off by up to {worst}"
        );
        // And it did widen it, or the test would prove nothing.
        let (_, side) = halves(&out, 0.0, input.len() as f32 / RATE);
        assert!(
            rms(&side) > 0.3 * rms(&input),
            "{way} {further}: {}",
            rms(&side)
        );
    }
}

#[test]
fn the_middle_is_left_as_it_was_with_a_stereo_sound_going_in() {
    use kit_test::checks::{Half, the_half_not_bent_is_left_as_it_was};
    the_half_not_bent_is_left_as_it_was::<Stillwide>(
        &[(MOVING, 100.0), (HELD, 100.0), (OUTPUT, 0.0)],
        Half::Side,
    );
}

#[test]
fn at_no_width_it_is_the_sound_it_was_given() {
    let input = signals::sung(RATE);
    let out = both(&mut with(&[(MOVING, 0.0), (HELD, 0.0)]), &input);
    let worst = out
        .iter()
        .flat_map(|side| side.iter().zip(&input).map(|(o, i)| (o - i).abs()))
        .fold(0.0f32, f32::max);
    assert!(worst < 1e-6, "off the sound by up to {worst}");
}

#[test]
fn the_width_opens_without_a_step() {
    let settings = [(MOVING, 0.0), (HELD, 100.0), (SETTLE, 50.0)];
    let out = both(&mut with(&settings), &held_note());
    let (_, side) = halves(&out, 0.0, 3.0);
    // The sides are a tone of 0.3 at most: in a sample it moves at
    // most 0.3 times the angle a sample turns, and a step from the
    // width coming in would be more.
    let most = 0.3 * std::f32::consts::TAU * 220.0 / RATE;
    let step = side
        .windows(2)
        .map(|w| (w[1] - w[0]).abs())
        .fold(0.0f32, f32::max);
    assert!(step < most * 1.5, "a step of {step} against {most}");
}

#[test]
fn vibrato_inside_steady_still_opens_out() {
    let sung = |steady: f64| {
        let note = tone(220.0, 40.0, 3 * SECOND);
        let settings = [(MOVING, 0.0), (HELD, 80.0), (STEADY, steady)];
        width(&both(&mut with(&settings), &note), 2.0, 3.0)
    };
    let (wide, narrow) = (sung(80.0), sung(10.0));
    assert!(wide - narrow > 12.0, "Steady 80 {wide} dB, 10 {narrow} dB");
}

#[test]
fn settle_and_let_go_are_heard() {
    // Half a second into a note it is open with a short Settle and
    // not with a long one.
    let early = |settle: f64| {
        let settings = [(MOVING, 0.0), (HELD, 80.0), (SETTLE, settle)];
        width(&both(&mut with(&settings), &held_note()), 0.4, 0.6)
    };
    let (quick, slow) = (early(150.0), early(4000.0));
    assert!(quick - slow > 10.0, "Settle 150 {quick} dB, 4000 {slow} dB");
    // Just after a new note, a long Let go is still open.
    let then = [tone(220.0, 0.0, 2 * SECOND), tone(330.0, 0.0, SECOND)].concat();
    let after = |let_go: f64| {
        let settings = [
            (MOVING, 0.0),
            (HELD, 80.0),
            (LET_GO, let_go),
            (SETTLE, 4000.0),
        ];
        width(&both(&mut with(&settings), &then), 2.15, 2.25)
    };
    let (kept, gone) = (after(1000.0), after(20.0));
    assert!(kept - gone > 6.0, "Let go 1000 {kept} dB, 20 {gone} dB");
}

#[test]
fn a_rest_said_to_be_moving_closes_it() {
    let note = [held_note(), vec![0.0; SECOND / 2], held_note()].concat();
    let settings = [(MOVING, 0.0), (HELD, 80.0), (SETTLE, 2000.0)];
    let kept = width(&both(&mut with(&settings), &note), 3.5, 3.7);
    let rests = [settings.as_slice(), &[(stillwide::RESTS, AS_MOVING as f64)]].concat();
    let closed = width(&both(&mut with(&rests), &note), 3.5, 3.7);
    assert!(kept - closed > 10.0, "kept {kept} dB, closed {closed} dB");
}

#[test]
fn a_held_note_on_the_sidechain_opens_out_this_track() {
    let settings = [(MOVING, 0.0), (HELD, 80.0), (KEY, 1.0)];
    let on = width(&keyed(&mut with(&settings), &run(), &held_note()), 2.0, 3.0);
    let off = width(
        &keyed(&mut with(&settings[..2]), &run(), &held_note()),
        2.0,
        3.0,
    );
    assert!(on > -4.0, "keyed: sides at {on} dB");
    assert!(off < -20.0, "not keyed: sides at {off} dB");
    // Routed nothing, nothing is held, whatever this track plays.
    let unrouted = width(
        &keyed(&mut with(&settings), &held_note(), &vec![0.0; 3 * SECOND]),
        2.0,
        3.0,
    );
    assert!(unrouted < -20.0, "unrouted: sides at {unrouted} dB");
}

#[test]
fn dry_is_the_input_at_the_output_level() {
    let input = signals::sung(RATE);
    let out = both(&mut with(&[(MIX, 0.0), (OUTPUT, 0.0)]), &input);
    let worst = out[0]
        .iter()
        .zip(&input)
        .map(|(o, i)| (o - i).abs())
        .fold(0.0f32, f32::max);
    assert!(worst < 1e-4, "off the dry signal by up to {worst}");
}

#[test]
fn matched_it_goes_out_as_loud_as_it_came_in_whatever_the_width() {
    let note = tone(220.0, 0.0, 6 * SECOND);
    let last = |x: &[f32]| rms(&x[4 * SECOND..6 * SECOND]);
    let came = last(&note);
    for held in [0.0, 50.0, 100.0] {
        let settings = [(HELD, held), (OUTPUT, 0.0), (MATCH, 1.0)];
        let out = both(&mut with(&settings), &note);
        let went = ((last(&out[0]).powi(2) + last(&out[1]).powi(2)) / 2.0).sqrt();
        assert!((went / came - 1.0).abs() < 0.03, "Held {held}: {went}");
    }
    // Left alone, the sides it makes add to how loud it is.
    let out = both(&mut with(&[(HELD, 100.0), (OUTPUT, 0.0)]), &note);
    let went = ((last(&out[0]).powi(2) + last(&out[1]).powi(2)) / 2.0).sqrt();
    assert!(db(went / came) > 2.0, "unmatched: {} dB", db(went / came));
}

#[test]
fn at_its_widest_a_full_scale_sound_peaks_under_four_times_as_high() {
    // Why its Output stops at +12 dB (src/lib.rs): the sides it makes
    // add to the peak of a sound in the middle, by up to about three
    // and a half times on full-scale noise. Under four, +12 dB on top
    // stays under the 16 the suite allows anything.
    let noise = signals::white(RATE, 2.0);
    let came = noise.iter().fold(0.0f32, |m, s| m.max(s.abs()));
    for (spread, way) in [
        (2.0, 0.0),
        (9.0, 0.0),
        (40.0, 0.0),
        (2.0, 1.0),
        (9.0, 1.0),
        (40.0, 1.0),
        (9.0, 2.0),
    ] {
        let settings = [
            (MOVING, 100.0),
            (HELD, 100.0),
            (SPREAD, spread),
            (SIDES_BY, way),
        ];
        let out = both(&mut with(&settings), &noise);
        let went = out.iter().flatten().fold(0.0f32, |m, s| m.max(s.abs()));
        assert!(went < 4.0 * came, "Spread {spread}: {went} for {came}");
        assert!(went > 1.2 * came, "Spread {spread}: it did not widen");
    }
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
