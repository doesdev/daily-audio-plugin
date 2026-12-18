//! What Pecking Order promises: written before the code that keeps
//! each promise. The sound in most of these is a line of plucks, each
//! a tone with a few harmonics that starts at once and dies away.

use kit::{Param, Plugin, Runner};
use pecking_order::{
    BRIGHTNESS, DIRECTION, DOWN, EVEN, FALL, FAN, FIRST, KEEP, KEY, LENGTH, LOUDNESS, MATCH, MIX,
    MOST_NOTES, NOTES, ORDER, OWN, PHRASES, PITCH, PeckingOrder, REPEATS, RHYTHM, TURN, UP, WAIT,
    lined_up, middle_hz, slots,
};
use std::f32::consts::TAU;

const RATE: f32 = 48_000.0;

fn with(settings: &[(usize, f64)]) -> Runner<PeckingOrder> {
    let mut runner = Runner::<PeckingOrder>::new(RATE, 256);
    // Plain for a test: as loud as it was played, nothing spread.
    let plain = [(FIRST, 0.0), (FALL, 0.0), (FAN, 0.0)];
    for &(index, value) in plain.iter().chain(settings) {
        let p: &Param = &PeckingOrder::PARAMS[index];
        runner.params[index] = p.normalized(value);
    }
    runner
}

// A note: when it starts, its pitch, how loud, how bright (what each
// harmonic is of the one before) and how long it lasts, in seconds.
#[derive(Clone, Copy)]
struct Pluck {
    at: f32,
    hz: f32,
    loud: f32,
    bright: f32,
    long: f32,
}

const PLUCK: Pluck = Pluck {
    at: 0.0,
    hz: 220.0,
    loud: 0.4,
    bright: 0.4,
    long: 0.15,
};

fn line(seconds: f32, notes: &[Pluck]) -> Vec<f32> {
    let mut out = vec![0.0; (seconds * RATE) as usize];
    for n in notes {
        let start = (n.at * RATE) as usize;
        let count = (n.long * RATE) as usize;
        for i in 0..count {
            let t = i as f32 / RATE;
            let up = (t / 0.002).min(1.0);
            let down = ((n.long - t) / 0.01).min(1.0);
            let tone: f32 = (1..=6)
                .map(|k| n.bright.powi(k - 1) * (TAU * n.hz * k as f32 * t).sin())
                .sum();
            if let Some(x) = out.get_mut(start + i) {
                *x += n.loud * up * down * (-2.0 * t).exp() * tone;
            }
        }
    }
    out
}

// Notes at these pitches, `every` seconds apart from a quarter in.
fn at_pitches(hz: &[f32], every: f32) -> Vec<Pluck> {
    hz.iter()
        .enumerate()
        .map(|(k, &hz)| Pluck {
            at: 0.25 + k as f32 * every,
            hz,
            ..PLUCK
        })
        .collect()
}

// What was added to the sound, on both sides. Nothing in it is late.
fn added(runner: &mut Runner<PeckingOrder>, input: &[f32]) -> [Vec<f32>; 2] {
    let out = runner.render(&[input.to_vec(), input.to_vec()], input.len(), 256);
    std::array::from_fn(|ch| out[ch].iter().zip(input).map(|(o, i)| o - i).collect())
}

fn rms(x: &[f32]) -> f32 {
    (x.iter().map(|s| s * s).sum::<f32>() / x.len().max(1) as f32).sqrt()
}

fn span(x: &[f32], from: f32, to: f32) -> &[f32] {
    let at = |s: f32| ((s * RATE) as usize).min(x.len());
    &x[at(from)..at(to)]
}

// How much of a tone at `hz` is in `x`.
fn tone(x: &[f32], hz: f32) -> f32 {
    let (re, im) = x
        .iter()
        .enumerate()
        .fold((0.0f64, 0.0f64), |(re, im), (i, s)| {
            let turn = (TAU * hz / RATE) as f64 * i as f64;
            (re + *s as f64 * turn.cos(), im + *s as f64 * turn.sin())
        });
    (re.hypot(im) * 2.0 / x.len() as f64) as f32
}

// Which of `choices` is loudest in `x`.
fn which(x: &[f32], choices: &[f32]) -> f32 {
    choices
        .iter()
        .copied()
        .max_by(|a, b| tone(x, *a).total_cmp(&tone(x, *b)))
        .unwrap()
}

// When sound starts after a silence of 10 ms or more, in seconds.
fn starts(x: &[f32]) -> Vec<f32> {
    let step = (0.001 * RATE) as usize;
    let loud: Vec<bool> = x.chunks(step).map(|c| rms(c) > 0.01).collect();
    (0..loud.len())
        .filter(|&w| loud[w] && (1..=10).all(|b| w < b || !loud[w - b]))
        .map(|w| w as f32 * 0.001)
        .collect()
}

fn near(a: f32, b: f32, by: f32) -> bool {
    (a - b).abs() <= by
}

#[test]
fn the_last_notes_come_back_lowest_to_highest_in_the_rhythm_they_had() {
    let hz = [330.0, 220.0, 440.0, 277.0];
    let at = [0.25, 0.45, 0.85, 1.05];
    let mut notes: Vec<Pluck> = hz
        .iter()
        .zip(at)
        .map(|(&hz, at)| Pluck { at, hz, ..PLUCK })
        .collect();
    // The fifth note is what says the four are over, and starts the
    // answer.
    notes.push(Pluck {
        at: 1.45,
        hz: 600.0,
        ..PLUCK
    });
    let input = line(2.6, &notes);
    let [left, right] = added(&mut with(&[(NOTES, 4.0)]), &input);

    assert!(rms(span(&left, 0.0, 1.44)) < 1e-6, "it answered early");
    let found = starts(&left);
    let want = [1.45, 1.65, 2.05, 2.25];
    assert_eq!(found.len(), 4, "{found:?}");
    for (k, (got, want)) in found.iter().zip(want).enumerate() {
        // All on the phrase's own beats, the first up to 10 ms after
        // the note that set it off, which it cannot know of sooner.
        let late = if k == 0 { 0.010 } else { 0.006 };
        assert!(*got >= want - 0.006 && *got <= want + late, "{found:?}");
    }
    for (at, want) in want.iter().zip([220.0, 277.0, 330.0, 440.0]) {
        let heard = which(span(&left, at + 0.02, at + 0.12), &hz);
        assert_eq!(heard, want, "at {at}");
    }
    assert_eq!(left, right, "with no fan the two sides are the same");
}

#[test]
fn a_note_comes_back_as_it_was_played() {
    let notes = at_pitches(&[330.0, 220.0, 440.0], 0.3);
    let input = line(1.8, &notes);
    let [left, _] = added(&mut with(&[(NOTES, 2.0)]), &input);
    // The lower of the first two, the second played, comes first.
    let from = (0.55 * RATE) as usize;
    let n = (0.14 * RATE) as usize;
    let was = &input[from..from + n];
    let off = (0..(0.02 * RATE) as usize)
        .map(|lag| {
            let at = (0.85 * RATE) as usize + lag;
            let diff: Vec<f32> = was
                .iter()
                .zip(&left[at..at + n])
                .map(|(a, b)| a - b)
                .collect();
            rms(&diff) / rms(was)
        })
        .fold(f32::MAX, f32::min);
    assert!(off < 1e-3, "off by {off} of it");
}

#[test]
fn it_can_run_down_and_turn_each_time_round() {
    let hz = [330.0, 220.0, 440.0];
    let up = [220.0, 330.0, 440.0];
    let down = [440.0, 330.0, 220.0];
    for (direction, want) in [(UP, [up, up]), (DOWN, [down, down]), (TURN, [up, down])] {
        let input = line(3.2, &at_pitches(&[330.0, 220.0, 440.0, 600.0], 0.25));
        let mut runner = with(&[
            (NOTES, 3.0),
            (DIRECTION, direction as f64),
            (REPEATS, 2.0),
            // Long enough that the last note is not answered here.
            (WAIT, 4000.0),
        ]);
        let [left, _] = added(&mut runner, &input);
        for (k, want) in want.iter().flatten().enumerate() {
            let at = 1.0 + k as f32 * 0.25;
            let heard = which(span(&left, at + 0.02, at + 0.12), &hz);
            assert_eq!(heard, *want, "direction {direction}, place {k}");
        }
        assert!(rms(span(&left, 2.55, 3.2)) < 1e-6, "it went on after two");
    }
}

#[test]
fn it_can_line_them_up_by_how_bright_how_loud_or_how_long() {
    // Each note is told by its pitch, and no order here is by pitch.
    let base = at_pitches(&[330.0, 220.0, 440.0, 600.0], 0.4);
    let made = |set: fn(&mut Pluck, usize)| {
        let mut notes = base.clone();
        notes.iter_mut().enumerate().for_each(|(k, n)| set(n, k));
        notes
    };
    let cases = [
        (
            BRIGHTNESS,
            made(|n, k| n.bright = [0.7, 0.75, 0.05, 0.4][k]),
            [440.0, 220.0, 330.0],
        ),
        (
            LOUDNESS,
            made(|n, k| n.loud = [0.5, 0.2, 0.1, 0.4][k]),
            [440.0, 220.0, 330.0],
        ),
        (
            LENGTH,
            made(|n, k| n.long = [0.1, 0.3, 0.2, 0.1][k]),
            [330.0, 440.0, 220.0],
        ),
    ];
    for (order, notes, want) in cases {
        let input = line(2.9, &notes);
        let mut runner = with(&[(NOTES, 3.0), (ORDER, order as f64)]);
        let [left, _] = added(&mut runner, &input);
        for (k, want) in want.iter().enumerate() {
            let at = 1.45 + k as f32 * 0.4;
            let heard = which(span(&left, at + 0.01, at + 0.09), &[330.0, 220.0, 440.0]);
            assert_eq!(heard, *want, "order {order}, place {k}");
        }
    }
}

#[test]
fn drums_with_no_pitch_line_up_from_the_deep_to_the_sharp() {
    let mut seed = 5u32;
    let mut noise = move || {
        seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        (seed >> 8) as f32 / (1u32 << 23) as f32 - 1.0
    };
    let mut input = vec![0.0f32; (2.4 * RATE) as usize];
    let mut last = 0.0;
    for i in 0..(0.12 * RATE) as usize {
        let t = i as f32 / RATE;
        let n = noise();
        let high = n - last;
        last = n;
        let mut put = |at: f32, x: f32| input[(at * RATE) as usize + i] += x;
        put(0.2, 0.2 * high * (-t / 0.02).exp());
        put(0.5, 0.6 * (TAU * 50.0 * t).sin() * (-t / 0.05).exp());
        let body = (TAU * 190.0 * t).sin();
        put(0.8, (0.5 * body + 0.15 * n) * (-t / 0.04).exp());
        put(1.1, 0.6 * (TAU * 50.0 * t).sin() * (-t / 0.05).exp());
    }
    let [left, _] = added(&mut with(&[(NOTES, 3.0), (ORDER, PITCH as f64)]), &input);
    let middles: Vec<f64> = [1.1, 1.4, 1.7]
        .iter()
        .map(|at| {
            let x = span(&left, *at, at + 0.1);
            let power = x.iter().map(|s| (*s as f64).powi(2)).sum();
            let change = x.windows(2).map(|w| ((w[1] - w[0]) as f64).powi(2)).sum();
            middle_hz(power, change, RATE)
        })
        .collect();
    assert!(
        middles[0] < 100.0 && middles[1] > middles[0] * 3.0 && middles[2] > middles[1] * 2.0,
        "kick, snare, hat: {middles:?}"
    );
}

#[test]
fn with_no_new_note_for_as_long_as_wait_it_answers_with_what_there_is() {
    let notes = at_pitches(&[440.0, 220.0], 0.3);
    let input = line(2.4, &notes);
    for wait in [500.0, 900.0] {
        let mut runner = with(&[(NOTES, 4.0), (WAIT, wait)]);
        let [left, _] = added(&mut runner, &input);
        let found = starts(&left);
        let want = 0.55 + wait as f32 / 1000.0;
        assert_eq!(found.len(), 2, "{found:?}");
        assert!(near(found[0], want, 0.012), "{wait}: {found:?}");
        assert!(near(found[1] - found[0], 0.3, 0.006), "{wait}: {found:?}");
        let hz = [440.0, 220.0];
        assert_eq!(which(span(&left, want + 0.02, want + 0.1), &hz), 220.0);
    }
}

#[test]
fn each_answer_is_quieter_by_fall_and_there_are_as_many_as_repeats() {
    let input = line(4.2, &at_pitches(&[330.0, 220.0, 600.0], 0.3));
    let mut runner = with(&[
        (NOTES, 2.0),
        (REPEATS, 4.0),
        (FIRST, -6.0),
        (FALL, -6.0),
        (WAIT, 4000.0),
    ]);
    let [left, _] = added(&mut runner, &input);
    // The lower note as played, from 0.55, and in each answer.
    let was = rms(span(&input, 0.56, 0.66));
    for round in 0..4 {
        let at = 0.86 + round as f32 * 0.6;
        let db = 20.0 * (rms(span(&left, at, at + 0.1)) / was).log10();
        let want = -6.0 * (round + 1) as f32;
        assert!(near(db, want, 0.5), "answer {round}: {db} dB for {want}");
    }
    assert!(rms(span(&left, 3.3, 4.2)) < 1e-6, "a fifth answer");
}

#[test]
fn the_answer_can_fall_evenly_or_on_each_notes_own_length() {
    let mut notes = at_pitches(&[330.0, 220.0, 440.0, 600.0], 0.2);
    let at = [0.25, 0.45, 1.05, 1.15];
    let long = [0.15, 0.4, 0.09, 0.1];
    for (k, n) in notes.iter_mut().enumerate() {
        (n.at, n.long) = (at[k], long[k]);
    }
    let input = line(2.6, &notes);
    // Nine tenths of a second between three.
    let even = [0.0, 0.3, 0.6];
    // The lowest first, 0.4 s of it, then 0.15, then 0.09.
    let own = [0.0, 0.4, 0.55];
    for (rhythm, want) in [(EVEN, even), (OWN, own)] {
        let mut runner = with(&[
            (NOTES, 3.0),
            (RHYTHM, rhythm as f64),
            (KEEP, 80.0),
            (WAIT, 4000.0),
        ]);
        let [left, _] = added(&mut runner, &input);
        let found = starts(&left);
        assert_eq!(found.len(), 3, "rhythm {rhythm}: {found:?}");
        for (got, want) in found.iter().zip(want) {
            assert!(near(got - 1.15, want, 0.02), "rhythm {rhythm}: {found:?}");
        }
    }
}

#[test]
fn keep_cuts_each_note_short_of_its_place_with_no_click() {
    let mut notes = at_pitches(&[330.0, 220.0, 600.0], 0.4);
    notes.iter_mut().for_each(|n| n.long = 0.39);
    let input = line(2.2, &notes);
    let [left, _] = added(&mut with(&[(NOTES, 2.0), (KEEP, 25.0)]), &input);
    // A quarter of 0.4 s is 0.1.
    assert!(rms(span(&left, 1.08, 1.13)) > 0.05);
    assert!(rms(span(&left, 1.17, 1.44)) < 1e-6);
    // Nothing in it steps further than the sound itself does.
    let step = |x: &[f32]| {
        x.windows(2)
            .map(|w| (w[1] - w[0]).abs())
            .fold(0.0f32, f32::max)
    };
    assert!(step(&left) <= step(&input) * 1.05, "{}", step(&left));
}

#[test]
fn fan_stands_the_line_across_the_field_from_left_to_right() {
    let input = line(2.2, &at_pitches(&[330.0, 220.0, 440.0, 600.0], 0.3));
    for (fan, sign) in [(100.0, 1.0f32), (-100.0, -1.0)] {
        let [left, right] = added(&mut with(&[(NOTES, 3.0), (FAN, fan)]), &input);
        let lean = |at: f32| {
            let (l, r) = (
                rms(span(&left, at + 0.02, at + 0.12)),
                rms(span(&right, at + 0.02, at + 0.12)),
            );
            sign * (r - l) / (r + l)
        };
        let (first, middle, last) = (lean(1.15), lean(1.45), lean(1.75));
        assert!(first < -0.99, "{fan}: the lowest leans {first}");
        assert!(middle.abs() < 0.01, "{fan}: the middle leans {middle}");
        assert!(last > 0.99, "{fan}: the highest leans {last}");
    }
}

#[test]
fn a_slide_to_another_pitch_is_a_new_note_though_nothing_strikes() {
    // One breath, three notes, no gap between them: no hit to hear.
    let hz = [330.0f32, 220.0, 294.0];
    let mut phase = 0.0f32;
    let input: Vec<f32> = (0..(2.6 * RATE) as usize)
        .map(|i| {
            let t = i as f32 / RATE - 0.2;
            if !(0.0..1.2).contains(&t) {
                return 0.0;
            }
            let k = (t / 0.4) as usize;
            // A vibrato of a fifth of a semitone, which is no new note.
            let bend = 2f32.powf(0.2 * (TAU * 5.0 * t).sin() / 12.0);
            phase = (phase + hz[k.min(2)] * bend / RATE).fract();
            let edge = (t / 0.03).min((1.2 - t) / 0.03).min(1.0);
            0.3 * edge * ((TAU * phase).sin() + 0.3 * (2.0 * TAU * phase).sin())
        })
        .collect();
    let mut runner = with(&[(NOTES, 8.0), (WAIT, 600.0)]);
    let [left, _] = added(&mut runner, &input);
    let from = starts(&left)[0];
    assert!(near(from, 1.6, 0.06), "answered at {from}");
    for (at, want) in [(0.05, 220.0), (0.5, 294.0), (0.9, 330.0)] {
        let heard = which(span(&left, from + at, from + at + 0.15), &hz);
        assert_eq!(heard, want, "{at} into the answer");
    }
}

#[test]
fn a_note_ringing_on_under_the_next_is_not_cut_again_as_it_stops() {
    // 262 Hz rings on under 392, the two together repeating 131 times
    // a second, and stops while 392 goes on.
    let mut notes = at_pitches(&[262.0, 392.0, 600.0, 700.0], 0.4);
    (notes[0].long, notes[1].long) = (0.6, 0.39);
    let input = line(2.4, &notes);
    let [left, _] = added(&mut with(&[(NOTES, 3.0), (WAIT, 4000.0)]), &input);
    let found = starts(&left);
    assert!(near(found[0], 1.45, 0.012), "answered at {found:?}");
    // And the second is lined up by its own pitch, over the first.
    let hz = [262.0, 392.0, 600.0];
    assert_eq!(which(span(&left, 1.47, 1.6), &hz), 262.0);
    assert_eq!(which(span(&left, 1.96, 2.2), &hz[1..]), 392.0);
}

#[test]
fn a_sound_that_only_opens_up_has_no_new_notes_in_it() {
    // A chord of saws whose filter opens and closes.
    let hz = [110.0f32, 164.8, 220.0];
    let mut low = [0.0f32; 2];
    let input: Vec<f32> = (0..(4.0 * RATE) as usize)
        .map(|i| {
            let t = i as f32 / RATE;
            let saws: f32 = hz.iter().map(|hz| 2.0 * (hz * t).fract() - 1.0).sum();
            let open = 0.5 - 0.5 * (TAU * t / 1.9).cos();
            let cut = 1.0 - (-TAU * 200.0 * 2f32.powf(4.5 * open) / RATE).exp();
            low[0] += (saws - low[0]) * cut;
            low[1] += (low[0] - low[1]) * cut;
            0.1 * low[1]
        })
        .collect();
    let mut runner = with(&[(NOTES, 2.0), (WAIT, 4000.0)]);
    let [left, _] = added(&mut runner, &input);
    assert!(rms(span(&left, 0.0, 3.9)) < 1e-6, "{:?}", starts(&left));
}

#[test]
fn a_sidechains_hits_cut_the_notes_and_only_when_it_is_on_and_routed() {
    // A slow rise in pitch with no note in it, and a click track.
    let n = (2.6 * RATE) as usize;
    let mut phase = 0.0f32;
    let pad: Vec<f32> = (0..n)
        .map(|i| {
            let t = i as f32 / RATE;
            // Falling from 600 Hz by an octave a second.
            phase = (phase + 600.0 * 2f32.powf(-t) / RATE).fract();
            0.3 * (t / 0.2).min(1.0) * (TAU * phase).sin()
        })
        .collect();
    let mut clicks = vec![0.0f32; n];
    for k in 0..4 {
        let start = ((0.5 + 0.25 * k as f32) * RATE) as usize;
        for i in 0..480 {
            let t = i as f32 / RATE;
            clicks[start + i] = 0.7 * (TAU * 1500.0 * t).sin() * (-t / 0.002).exp();
        }
    }
    let silent = vec![0.0f32; n];
    let play = |on: f64, key: &Vec<f32>| {
        let mut runner = with(&[(NOTES, 3.0), (KEY, on), (WAIT, 4000.0)]);
        let input = [pad.clone(), pad.clone(), key.clone(), key.clone()];
        runner.render(&input, n, 256).remove(0)
    };
    let cut: Vec<f32> = play(1.0, &clicks)
        .iter()
        .zip(&pad)
        .map(|(o, i)| o - i)
        .collect();
    // Three pieces of a falling sound come back lowest first, so each
    // is higher than the last where the sound itself falls.
    assert!(rms(span(&cut, 0.0, 1.24)) < 1e-6, "it answered early");
    let pitch = |at: f32| {
        let x = span(&cut, at + 0.02, at + 0.2);
        x.windows(2).filter(|w| w[0] < 0.0 && w[1] >= 0.0).count() as f32 / 0.18
    };
    let heard = [pitch(1.25), pitch(1.5), pitch(1.75)];
    assert!(
        heard[0] > 150.0 && heard[1] > heard[0] * 1.1 && heard[2] > heard[1] * 1.1,
        "{heard:?}"
    );
    assert_eq!(play(1.0, &silent), pad, "on and not routed");
    assert_eq!(play(0.0, &clicks), play(0.0, &silent), "off");
}

#[test]
fn a_new_phrase_is_gathered_while_the_last_is_answered() {
    let hz = [330.0, 220.0, 440.0, 262.0, 523.0, 196.0];
    let mut all = hz.to_vec();
    all.push(700.0);
    let input = line(3.0, &at_pitches(&all, 0.25));
    let [left, _] = added(&mut with(&[(NOTES, 3.0), (WAIT, 4000.0)]), &input);
    for (k, want) in [220.0, 330.0, 440.0, 196.0, 262.0, 523.0]
        .iter()
        .enumerate()
    {
        let at = 1.0 + k as f32 * 0.25;
        assert_eq!(which(span(&left, at + 0.02, at + 0.12), &hz), *want, "{k}");
    }
}

#[test]
fn the_longest_phrase_is_still_whole_in_its_fourth_answer() {
    let hz: Vec<f32> = (0..9).map(|k| 660.0 - 50.0 * k as f32).collect();
    let input = line(40.5, &at_pitches(&hz, 0.97));
    let mut runner = with(&[(NOTES, 8.0), (REPEATS, 4.0), (WAIT, 4000.0)]);
    let [left, _] = added(&mut runner, &input);
    // Played from the top down, so the last answer's last note is the
    // first that was played.
    let at = 0.25 + 0.97 * (8.0 * 5.0 - 1.0);
    let last = span(&left, at + 0.02, at + 0.12);
    assert!(rms(last) > 0.05, "it was gone");
    assert_eq!(which(last, &hz), 660.0);
}

#[test]
fn matched_it_goes_out_as_loud_as_it_came_in() {
    let hz: Vec<f32> = (0..40)
        .map(|k| 220.0 + 37.0 * (k * 7 % 11) as f32)
        .collect();
    let input = line(8.0, &at_pitches(&hz, 0.2));
    let loud = |matched: f64| {
        let mut runner = with(&[(FIRST, 6.0), (REPEATS, 3.0), (MATCH, matched)]);
        let out = runner.render(&[input.clone(), input.clone()], input.len(), 256);
        20.0 * (rms(span(&out[0], 4.0, 8.0)) / rms(span(&input, 4.0, 8.0))).log10()
    };
    assert!(loud(0.0) > 4.0, "unmatched: {}", loud(0.0));
    assert!(loud(1.0).abs() < 1.0, "matched: {}", loud(1.0));
}

#[test]
fn with_the_mix_at_nothing_no_answer_is_heard() {
    let input = line(2.2, &at_pitches(&[330.0, 220.0, 440.0], 0.3));
    let [left, _] = added(&mut with(&[(NOTES, 2.0), (MIX, 0.0)]), &input);
    assert!(rms(&left) < 1e-6);
}

// The sums the page draws by, with the same numbers as ui/test.js.

#[test]
fn the_line_is_by_height_and_ties_stay_as_played() {
    let cases: [(&[f64], bool, &[usize]); 4] = [
        (&[0.5, 0.2, 0.9, 0.4], false, &[1, 3, 0, 2]),
        (&[0.5, 0.2, 0.9, 0.4], true, &[2, 0, 3, 1]),
        (&[0.3, 0.3, 0.1], false, &[2, 0, 1]),
        (&[0.3, 0.3, 0.1], true, &[0, 1, 2]),
    ];
    for (heights, down, want) in cases {
        assert_eq!(&lined_up(heights, down)[..heights.len()], want);
    }
}

#[test]
fn the_places_last_as_the_rhythm_says() {
    let (gaps, longs) = ([0.2, 0.5, 0.3], [0.1, 0.4, 0.3]);
    let up = lined_up(&[0.5, 0.2, 0.9], false);
    for (rhythm, want) in [
        (PHRASES, [0.2, 0.5, 0.3]),
        (EVEN, [1.0 / 3.0; 3]),
        (OWN, [0.4, 0.1, 0.3]),
    ] {
        let got = slots(rhythm, &gaps, &longs, &up);
        for (a, b) in got.iter().zip(want) {
            assert!((a - b).abs() < 1e-9, "rhythm {rhythm}: {got:?}");
        }
        assert_eq!(got[3..], [0.0; MOST_NOTES - 3]);
    }
}
