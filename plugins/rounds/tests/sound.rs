//! What Rounds itself promises: written before the code that keeps
//! each promise.

use kit::{Param, Plugin, Runner, Transport};
use kit_test::signals;
use rounds::{
    BELLS, BOB, EDGES, FALL, FREEZE, HELD, HUNT, LEAST_BELLS, METHOD, MIX, MOST_BELLS, OUTPUT,
    Rounds, STROKE, STROKE_MS, came_from, change, course, row, stroke_of,
};

const RATE: f32 = 48_000.0;
// A stroke of 100 ms, set by hand.
const STROKE_S: f32 = 0.1;
// One pitch for each place as played, far enough apart to tell.
const PITCHES: [f32; MOST_BELLS] = [220.0, 330.0, 495.0, 742.0, 1113.0, 1670.0, 2505.0, 3757.0];

// A runner with each named setting at a value in its own terms.
fn with(settings: &[(usize, f64)]) -> Runner<Rounds> {
    let mut runner = Runner::<Rounds>::new(RATE, 256);
    for &(index, plain) in settings {
        let p: &Param = &Rounds::PARAMS[index];
        runner.params[index] = p.normalized(plain);
    }
    runner
}

// Settings for strokes of 100 ms with edges short enough not to
// blur them, on `bells` places by `method`.
fn ringing(method: usize, bells: usize) -> Vec<(usize, f64)> {
    vec![
        (METHOD, method as f64),
        (BELLS, bells as f64),
        (STROKE, 0.0),
        (STROKE_MS, (STROKE_S * 1000.0) as f64),
        (EDGES, 2.0),
        (FALL, -1.0),
        (OUTPUT, 0.0),
    ]
}

// One row played: each place its own pitch for a stroke, then silence.
fn a_row(bells: usize, seconds: f32) -> Vec<f32> {
    let stroke = (STROKE_S * RATE) as usize;
    (0..(seconds * RATE) as usize)
        .map(|i| {
            let place = i / stroke;
            if place < bells {
                let t = i as f32 / RATE;
                0.25 * (std::f32::consts::TAU * PITCHES[place] * t).sin()
            } else {
                0.0
            }
        })
        .collect()
}

// How strong `hz` is in `x`.
fn strength(x: &[f32], hz: f32) -> f32 {
    let w = std::f32::consts::TAU * hz / RATE;
    let (mut re, mut im) = (0.0f32, 0.0f32);
    for (i, s) in x.iter().enumerate() {
        re += s * (w * i as f32).cos();
        im += s * (w * i as f32).sin();
    }
    (re * re + im * im).sqrt() / x.len() as f32
}

// Which of the places as played is sounding in place `place` of row
// `r` of what came out, away from the place's edges.
fn heard(out: &[f32], bells: usize, r: usize, place: usize) -> usize {
    let stroke = (STROKE_S * RATE) as usize;
    let start = (r * bells + place) * stroke + stroke / 5;
    let piece = &out[start..start + stroke * 3 / 5];
    (0..bells)
        .max_by(|a, b| strength(piece, PITCHES[*a]).total_cmp(&strength(piece, PITCHES[*b])))
        .unwrap()
}

fn rms(x: &[f32]) -> f32 {
    (x.iter().map(|s| s * s).sum::<f32>() / x.len() as f32).sqrt()
}

#[test]
fn every_method_comes_back_round_and_rings_no_row_twice_on_the_way() {
    for bells in LEAST_BELLS..=MOST_BELLS {
        let cases = [(HUNT, 2 * bells), (BOB, 2 * bells * (bells - 1)), (HELD, 1)];
        for (method, want) in cases {
            assert_eq!(course(method, bells), want, "{method} on {bells}");
            let rows: Vec<_> = (0..want).map(|r| row(method, bells, r)).collect();
            assert_eq!(row(method, bells, want), rows[0], "{method} on {bells}");
            for (a, one) in rows.iter().enumerate() {
                for (b, other) in rows.iter().enumerate().skip(a + 1) {
                    assert_ne!(one, other, "{method} on {bells}: rows {a} and {b}");
                }
            }
        }
    }
}

#[test]
fn rounds_is_the_order_as_played_and_the_first_changes_are_the_methods() {
    let rounds: [usize; MOST_BELLS] = std::array::from_fn(|k| k);
    assert_eq!(row(HUNT, 6, 0), rounds);
    // Plain hunt on six: cross, then the treble and the tenor lie.
    assert_eq!(row(HUNT, 6, 1)[..6], [1, 0, 3, 2, 5, 4]);
    assert_eq!(row(HUNT, 6, 2)[..6], [1, 3, 0, 5, 2, 4]);
    // Plain bob on four, at the lead end: seconds are made.
    // 1234 2143 2413 4231 4321 3412 3142 1324, then 1342.
    assert_eq!(row(BOB, 4, 7)[..4], [0, 2, 1, 3]);
    assert_eq!(row(BOB, 4, 8)[..4], [0, 2, 3, 1]);
}

#[test]
fn no_place_moves_more_than_one_step_a_change() {
    for bells in LEAST_BELLS..=MOST_BELLS {
        for method in [HUNT, BOB, HELD] {
            for j in 0..course(method, bells) {
                let from = change(method, bells, j);
                for place in 0..bells {
                    let came = came_from(from, bells, place);
                    assert!(came.abs_diff(place) <= 1, "{method} {bells} {j} {place}");
                    assert_eq!(came_from(from, bells, came), place, "a swap is a pair");
                }
            }
        }
    }
}

#[test]
fn each_time_round_the_places_are_rung_one_change_further() {
    let cases = [(HUNT, 4, 8), (BOB, 4, 10), (HUNT, 5, 6), (BOB, 6, 6)];
    for (method, bells, rows) in cases {
        let seconds = STROKE_S * (bells * (rows + 1)) as f32;
        let input = a_row(bells, seconds);
        let out = with(&ringing(method, bells))
            .render(std::slice::from_ref(&input), input.len(), 256)
            .remove(0);
        for r in 1..=rows {
            let want = row(method, bells, r);
            for (place, want) in want.iter().enumerate().take(bells) {
                let got = heard(&out, bells, r, place);
                assert_eq!(got, *want, "{method} on {bells}: row {r} place {place}");
            }
        }
    }
}

#[test]
fn held_is_a_plain_echo_a_row_late() {
    let bells = 5;
    let input = a_row(bells, STROKE_S * 15.0);
    let out = with(&ringing(HELD, bells))
        .render(std::slice::from_ref(&input), input.len(), 256)
        .remove(0);
    for r in 1..3 {
        for place in 0..bells {
            assert_eq!(heard(&out, bells, r, place), place, "row {r}");
        }
    }
}

#[test]
fn each_time_round_is_quieter_by_fall() {
    let bells = 4;
    let row_len = (STROKE_S * RATE) as usize * bells;
    let input = a_row(bells, STROKE_S * 16.0);
    let mut settings = ringing(HUNT, bells);
    settings.push((FALL, -6.0));
    let out = with(&settings)
        .render(std::slice::from_ref(&input), input.len(), 256)
        .remove(0);
    let level = |r: usize| rms(&out[r * row_len..(r + 1) * row_len]);
    for r in 1..3 {
        let fell = 20.0 * (level(r + 1) / level(r)).log10();
        assert!((fell + 6.0).abs() < 0.5, "row {r} to {}: {fell} dB", r + 1);
    }
}

#[test]
fn frozen_it_keeps_ringing_the_changes_as_loud_as_it_was() {
    let bells = 4;
    let row_len = (STROKE_S * RATE) as usize * bells;
    let mut runner = with(&ringing(HUNT, bells));
    let input = a_row(bells, STROKE_S * 8.0);
    let mut out = runner
        .render(std::slice::from_ref(&input), input.len(), 256)
        .remove(0);
    runner.params[FREEZE] = 1.0;
    // Frozen, what comes in is heard and does not go round.
    let mut noise = signals::white(RATE, STROKE_S * 20.0 * bells as f32);
    // Once Freeze has closed the way in.
    noise[..RATE as usize / 10].fill(0.0);
    let later = runner
        .render(std::slice::from_ref(&noise), noise.len(), 256)
        .remove(0);
    let rung: Vec<f32> = later.iter().zip(&noise).map(|(o, n)| o - n).collect();
    out.extend(rung);
    let level = |r: usize| rms(&out[r * row_len..(r + 1) * row_len]);
    let (early, late) = (level(3), level(20));
    let moved = 20.0 * (late / early).log10();
    assert!(
        moved.abs() < 1.0,
        "frozen, it moved {moved} dB in seventeen rows"
    );
    for r in [9, 20] {
        let want = row(HUNT, bells, r);
        for (place, want) in want.iter().enumerate().take(bells) {
            assert_eq!(heard(&out, bells, r, place), *want, "row {r}");
        }
    }
}

#[test]
fn in_time_with_the_host_a_stroke_is_a_note_of_its_tempo() {
    let cases = [
        (0, Some(120.0), None),
        (4, Some(120.0), Some(0.5)),
        (2, Some(90.0), Some(0.25)),
        (3, Some(120.0), Some(1.0 / 3.0)),
        (4, None, None),
        (4, Some(0.0), None),
        (4, Some(f64::NAN), None),
    ];
    for (note, tempo, want) in cases {
        assert_eq!(stroke_of(note, tempo), want, "{note} at {tempo:?}");
    }
    // An eighth at 120 is 250 ms, so four places come back a second
    // later, counted from the song's start.
    let mut settings = ringing(HELD, 4);
    settings.push((STROKE, 4.0));
    let mut runner = with(&settings);
    let mut out = vec![0.0f32; 72_000];
    let block = 512;
    for start in (0..out.len()).step_by(block) {
        let transport = Transport {
            playing: true,
            tempo: Some(120.0),
            beats: Some(start as f64 * 2.0 / RATE as f64),
            ..Transport::default()
        };
        runner.run(
            block.min(out.len() - start),
            transport,
            |_, at, into| {
                into.fill(0.0);
                if start + at == 0 {
                    into[0] = 0.5;
                }
            },
            |ch, at, from| {
                if ch == 0 {
                    out[start + at..start + at + from.len()].copy_from_slice(from);
                }
            },
            |_| {},
        );
    }
    let at: Vec<usize> = (1..out.len()).filter(|i| out[*i].abs() > 0.05).collect();
    assert_eq!(at, [48_000], "the echo landed at {at:?}");
}

#[test]
fn with_no_mix_it_is_the_sound_as_it_came() {
    let input = signals::sung(RATE);
    let mut settings = ringing(BOB, 6);
    settings.push((MIX, 0.0));
    let out = with(&settings)
        .render(std::slice::from_ref(&input), input.len(), 256)
        .remove(0);
    let worst = out
        .iter()
        .zip(&input)
        .map(|(o, i)| (o - i).abs())
        .fold(0.0f32, f32::max);
    assert!(worst < 1e-4, "off the dry signal by up to {worst}");
}

#[test]
fn matched_it_goes_out_as_loud_as_it_came_in() {
    // Noise, so that the rows add as powers: a steady tone's rows,
    // each from another moment of it, can as well cancel.
    let tone: Vec<f32> = signals::white(RATE, 6.0).iter().map(|s| s * 0.5).collect();
    let last = |x: &[f32]| rms(&x[x.len() - RATE as usize..]);
    let came = last(&tone);
    let mut settings = ringing(HUNT, 4);
    settings.push((FALL, -3.0));
    let loose = last(&with(&settings).render(std::slice::from_ref(&tone), tone.len(), 256)[0]);
    settings.push((rounds::MATCH, 1.0));
    let held = last(&with(&settings).render(std::slice::from_ref(&tone), tone.len(), 256)[0]);
    assert!((held / came - 1.0).abs() < 0.05, "{held} for {came}");
    assert!(loose > came * 1.2, "left alone the repeats add up: {loose}");
}

#[test]
fn a_moved_setting_does_not_click() {
    let input = signals::sine(RATE, 4.0, 220.0, 0.25);
    let mut settings = ringing(HUNT, 8);
    settings.push((FALL, -6.0));
    settings.push((EDGES, 5.0));
    let mut runner = with(&settings);
    let half = input.len() / 2;
    let mut out = runner
        .render(&[input[..half].to_vec()], half, 256)
        .remove(0);
    runner.params[BELLS] = Rounds::PARAMS[BELLS].normalized(5.0);
    runner.params[METHOD] = Rounds::PARAMS[METHOD].normalized(BOB as f64);
    runner.params[STROKE_MS] = Rounds::PARAMS[STROKE_MS].normalized(170.0);
    out.extend(
        runner
            .render(&[input[half..].to_vec()], half, 256)
            .remove(0),
    );
    let step = out
        .windows(2)
        .map(|w| (w[0] - w[1]).abs())
        .fold(0.0f32, f32::max);
    assert!(step < 0.05, "the biggest step between samples was {step}");
}

#[test]
fn what_was_played_before_a_reset_is_not_heard_after_it() {
    let mut runner = with(&ringing(HUNT, 6));
    let input = signals::white(RATE, 2.0);
    runner.render(std::slice::from_ref(&input), input.len(), 256);
    runner.reset();
    let silence = vec![0.0f32; RATE as usize * 3];
    let out = runner
        .render(std::slice::from_ref(&silence), silence.len(), 256)
        .remove(0);
    assert!(out.iter().all(|s| s.abs() < 1e-6), "the ring went on");
}
