//! What Roundabout itself promises: written before the code that keeps
//! each promise.

use kit::{Param, Plugin, Runner};
use kit_test::checks::{Half, nothing_is_put_on_a_half_that_was_silent};
use kit_test::{checks, signals};
use roundabout::ring::{carried, centre_of, place};
use roundabout::{
    FASTEST, FROM, HOLD, KEY, LOUDEST, MATCH, MIX, OUTPUT, PARTS, REACH, Roundabout, SLOWEST,
    SWELL, SWING, TO, WAY,
};

const RATE: f32 = 48_000.0;
// A level is read over this many samples: shorter than any beat here
// and longer than a turn of the lowest note.
const LOOK: usize = 1200;

fn with(settings: &[(usize, f64)]) -> Runner<Roundabout> {
    let mut runner = Runner::<Roundabout>::new(RATE, 256);
    for &(index, plain) in settings {
        let p: &Param = &Roundabout::PARAMS[index];
        runner.params[index] = p.normalized(plain);
    }
    runner.settle();
    runner
}

// `input` on both sides, and both sides of what comes out, with the
// lateness taken off so that it lies over what went in.
fn both(settings: &[(usize, f64)], input: &[f32]) -> Vec<Vec<f32>> {
    keyed(settings, input, &vec![0.0; input.len()])
}

fn keyed(settings: &[(usize, f64)], input: &[f32], key: &[f32]) -> Vec<Vec<f32>> {
    let mut runner = with(settings);
    let late = runner.latency() as usize;
    let longer = |x: &[f32]| [x, &vec![0.0; late]].concat();
    let (input, key) = (longer(input), longer(key));
    let all = [input.clone(), input.clone(), key.clone(), key];
    let out = runner.render(&all, input.len(), 256);
    out.iter().map(|side| side[late..].to_vec()).collect()
}

fn rms(x: &[f32]) -> f32 {
    (x.iter().map(|s| s * s).sum::<f32>() / x.len().max(1) as f32).sqrt()
}

fn db(ratio: f32) -> f32 {
    20.0 * ratio.max(1e-9).log10()
}

fn add(parts: &[Vec<f32>]) -> Vec<f32> {
    (0..parts[0].len())
        .map(|i| parts.iter().map(|p| p[i]).sum())
        .collect()
}

// Two notes `beat` Hz apart round `hz`, as loud as each other or one
// `under` dB under the other: they swell and fade `beat` times a
// second.
fn pair(hz: f32, beat: f32, under: f32, seconds: f32) -> Vec<f32> {
    let second = 0.2 * 10f32.powf(-under / 20.0);
    add(&[
        signals::sine(RATE, seconds, hz, 0.2),
        signals::sine(RATE, seconds, hz + beat, second),
    ])
}

// How loud the tone at `hz` is round each look at `x`, whatever else
// is playing: what is left of it turned down to nought hertz.
fn heard_at(x: &[f32], hz: f32) -> Vec<f32> {
    x.as_chunks::<LOOK>()
        .0
        .iter()
        .enumerate()
        .map(|(n, chunk)| {
            let (re, im) = chunk
                .iter()
                .enumerate()
                .fold((0.0, 0.0), |(re, im), (i, x)| {
                    let turn =
                        std::f64::consts::TAU * hz as f64 * (n * LOOK + i) as f64 / RATE as f64;
                    // A window, so that a tone an octave away is not in it.
                    let w = (std::f64::consts::PI * i as f64 / LOOK as f64)
                        .sin()
                        .powi(2);
                    let x = *x as f64 * w;
                    (re + x * turn.cos(), im + x * turn.sin())
                });
            (re.hypot(im) * 4.0 / LOOK as f64) as f32
        })
        .collect()
}

// Where the sound round `hz` stands at each look, -1 (left) to 1.
fn places(out: &[Vec<f32>], hz: f32) -> Vec<f32> {
    heard_at(&out[0], hz)
        .iter()
        .zip(heard_at(&out[1], hz))
        .map(|(l, r)| (r - l) / (l + r).max(1e-6))
        .collect()
}

// How strongly `x`, a reading a look, goes up and down `hz` times a
// second, from the third second on.
fn swings(x: &[f32], hz: f32) -> f32 {
    let a_second = RATE / LOOK as f32;
    let from = (3.0 * a_second) as usize;
    let x = &x[from..];
    let mean = x.iter().sum::<f32>() / x.len() as f32;
    let (re, im) = x
        .iter()
        .enumerate()
        .fold((0.0f32, 0.0f32), |(re, im), (i, v)| {
            let turn = std::f32::consts::TAU * hz * i as f32 / a_second;
            (re + (v - mean) * turn.cos(), im + (v - mean) * turn.sin())
        });
    re.hypot(im) * 2.0 / x.len() as f32
}

// How far the sides are under the middle, in dB, between two times.
fn width(out: &[Vec<f32>], from: f32, to: f32) -> f32 {
    let span = (from * RATE) as usize..(to * RATE) as usize;
    let half = |sign: f32| -> Vec<f32> {
        span.clone()
            .map(|i| (out[0][i] + sign * out[1][i]) * 0.5)
            .collect()
    };
    db(rms(&half(-1.0)) / rms(&half(1.0)))
}

#[test]
fn two_notes_a_little_apart_cross_from_side_to_side_once_a_beat() {
    for beat in [0.6, 1.0, 2.0, 4.0] {
        let out = both(&[], &pair(440.0, beat, 3.0, 13.0));
        let places = places(&out, 440.0);
        let once = swings(&places, beat);
        assert!(once > 0.25, "{beat} Hz: swings {once}");
        for other in [beat * 0.5, beat * 1.5] {
            let off = swings(&places, other);
            assert!(off < once * 0.35, "{beat} Hz: {off} at {other} Hz");
        }
        let (most, least) = places[120..]
            .iter()
            .fold((-1.0f32, 1.0f32), |(a, b), p| (a.max(*p), b.min(*p)));
        assert!(most > 0.35 && least < -0.35, "{beat} Hz: {least} to {most}");
    }
}

#[test]
fn it_is_loudest_as_it_crosses_the_middle() {
    let input = pair(440.0, 1.0, 3.0, 12.0);
    let loud = heard_at(&input, 440.0);
    let places = places(&both(&[], &input), 440.0);
    let peaks: Vec<f32> = (120..loud.len() - 1)
        .filter(|&i| loud[i] > loud[i - 1] && loud[i] >= loud[i + 1])
        .map(|i| places[i])
        .collect();
    assert!(peaks.len() >= 7, "{}", peaks.len());
    let furthest = places[120..].iter().fold(0.0f32, |m, p| m.max(p.abs()));
    assert!(furthest > 0.5, "it goes {furthest} of the way to a side");
    let off = peaks.iter().map(|p| p.abs()).sum::<f32>() / peaks.len() as f32;
    assert!(off < 0.35, "{off} from the middle at its loudest");
}

#[test]
fn a_lone_note_stays_in_the_middle_held_or_dying_away() {
    let held = signals::sine(RATE, 8.0, 330.0, 0.3);
    let dying: Vec<f32> = held
        .iter()
        .enumerate()
        .map(|(i, x)| x * (-(i as f32) / RATE / 1.2).exp())
        .collect();
    for (name, input) in [("held", held), ("dying", dying)] {
        let wide = width(&both(&[], &input), 1.0, 6.0);
        assert!(wide < -40.0, "{name}: the sides are {wide} dB");
    }
}

// A note on the border of two parts that go round against each other
// is not sent both ways and left where it is.
#[test]
fn a_beating_note_goes_round_wherever_it_lies() {
    for step in 0..18 {
        let hz = 100.0 * 2f32.powf(step as f32 / 18.0 * 4.0);
        let moved = swings(&places(&both(&[], &pair(hz, 1.0, 3.0, 9.0)), hz), 1.0);
        assert!(moved > 0.25, "{hz} Hz: {moved}");
    }
}

// The bass goes round slowly and the top quickly, at the same time.
#[test]
fn each_part_goes_round_at_its_own_beat_and_not_anothers() {
    let input = add(&[pair(150.0, 0.7, 3.0, 14.0), pair(2400.0, 3.1, 3.0, 14.0)]);
    let out = both(&[], &input);
    for (hz, own, other) in [(150.0, 0.7, 3.1), (2400.0, 3.1, 0.7)] {
        let places = places(&out, hz);
        let (own, other) = (swings(&places, own), swings(&places, other));
        assert!(own > 0.25, "{hz} Hz: {own}");
        assert!(other < own * 0.25, "{hz} Hz: {other} of the other's beat");
    }
}

#[test]
fn in_mono_it_is_the_sound_as_it_came_in() {
    for extra in [(SWING, 100.0), (LOUDEST, 70.0), (WAY, 1.0), (HOLD, 0.0)] {
        let settings = [(SWING, 100.0), (SWELL, 0.0), (OUTPUT, 0.0), extra];
        checks::the_half_not_bent_is_left_as_it_was::<Roundabout>(&settings, Half::Side);
    }
}

#[test]
fn with_nothing_in_the_middle_nothing_is_put_on_the_sides() {
    // The sides come from the middle: a sound on the sides alone
    // keeps them, and one with no middle and no sides is silence.
    let input = [vec![0.0f32; 48_000], vec![0.0; 48_000]];
    let out = with(&[(SWING, 100.0)]).render(&input, 48_000, 256);
    assert!(out.iter().flatten().all(|x| *x == 0.0));
    nothing_is_put_on_a_half_that_was_silent::<Roundabout>(
        &[(SWING, 0.0), (SWELL, 100.0), (OUTPUT, 0.0)],
        Half::Side,
    );
}

#[test]
fn swell_evens_the_beats_out_or_deepens_them() {
    let input = pair(440.0, 1.0, 9.0, 12.0);
    let depth = |swell: f64| {
        let out = both(&[(SWELL, swell), (SWING, 0.0)], &input);
        let level: Vec<f32> = heard_at(&out[0], 440.0).iter().map(|l| db(*l)).collect();
        swings(&level, 1.0)
    };
    let (evened, left, deepened) = (depth(-100.0), depth(0.0), depth(100.0));
    assert!(left > 2.5, "as it came it swells {left} dB");
    assert!(evened < left * 0.5, "{evened} dB evened, {left} left alone");
    assert!(deepened > left * 1.5, "{deepened} dB deepened, {left}");
}

#[test]
fn loudest_at_says_which_side_it_swells_on() {
    let input = pair(440.0, 1.0, 3.0, 12.0);
    let loud = heard_at(&input, 440.0);
    let at_its_loudest = |loudest: f64| {
        let places = places(&both(&[(LOUDEST, loudest)], &input), 440.0);
        let most = loud.iter().fold(0.0f32, |m, l| m.max(*l));
        let picked: Vec<f32> = (120..loud.len())
            .filter(|&i| loud[i] > most * 0.95)
            .map(|i| places[i])
            .collect();
        picked.iter().sum::<f32>() / picked.len() as f32
    };
    let (left, right) = (at_its_loudest(-100.0), at_its_loudest(100.0));
    assert!(left < -0.2, "{left}");
    assert!(right > 0.2, "{right}");
}

// The two ways round, seen on two parts side by side that beat alike:
// against each other they are never on the same side for long.
#[test]
fn neighbours_go_round_against_each_other_or_the_same_way() {
    let (low, high) = (centre_of(8, 24) as f32, centre_of(9, 24) as f32);
    let input = add(&[pair(low, 1.0, 3.0, 12.0), pair(high, 1.0, 3.0, 12.0)]);
    let alike = |way: f64| {
        let out = both(&[(WAY, way)], &input);
        let (a, b) = (places(&out, low), places(&out, high));
        a[120..]
            .iter()
            .zip(&b[120..])
            .map(|(a, b)| a * b)
            .sum::<f32>()
            / (a.len() - 120) as f32
    };
    let (against, together) = (alike(0.0), alike(1.0));
    assert!(against < -0.03, "{against}");
    assert!(together > 0.03, "{together}");
}

#[test]
fn only_beats_between_slowest_and_fastest_move_it() {
    // A beat four times too slow or too fast, and one between.
    let moved = |beat: f32, slowest: f64, fastest: f64| {
        let input = pair(600.0, beat, 6.0, 14.0);
        let out = both(&[(SLOWEST, slowest), (FASTEST, fastest)], &input);
        width(&out, 4.0, 13.0)
    };
    let within = moved(2.0, 0.5, 8.0);
    let (slow, fast) = (moved(0.25, 2.0, 15.0), moved(14.0, 0.5, 2.0));
    assert!(within > -12.0, "{within}");
    assert!(slow < within - 8.0, "{slow} too slow, {within} between");
    assert!(fast < within - 8.0, "{fast} too fast, {within} between");
}

#[test]
fn a_faint_beat_moves_it_less_and_reach_says_how_faint() {
    let wide = |under: f32, reach: f64| {
        width(
            &both(&[(REACH, reach)], &pair(440.0, 1.5, under, 9.0)),
            3.0,
            8.0,
        )
    };
    // 26 dB under is a beat under a dB deep.
    assert!(wide(26.0, 5.0) < wide(3.0, 5.0) - 20.0);
    assert!(wide(18.0, 1.0) > wide(18.0, 12.0) + 12.0);
}

// A plain line of struck notes has no beat in it. What it has is hits,
// which would be thrown to the side were they counted.
#[test]
fn struck_notes_are_not_thrown_aside_unless_asked() {
    let line: Vec<f32> = [220.0, 330.0, 277.0, 440.0, 247.0, 370.0, 294.0, 415.0]
        .iter()
        .cycle()
        .take(16)
        .flat_map(|hz| {
            let note = signals::sine(RATE, 0.4, *hz, 0.4);
            note.into_iter().enumerate().map(|(i, x)| {
                let t = i as f32 / RATE;
                x * (t / 0.002).min(1.0) * (-t / 0.25).exp() * ((0.4 - t) / 0.01).min(1.0)
            })
        })
        .collect();
    let wide = |hold: f64| width(&both(&[(HOLD, hold)], &line), 1.0, 6.0);
    let (held, thrown) = (wide(200.0), wide(0.0));
    assert!(held < -25.0, "{held}");
    assert!(thrown > held + 10.0, "{thrown} with hits counted, {held}");
}

#[test]
fn outside_moves_from_and_to_nothing_moves() {
    let input = add(&[pair(120.0, 1.0, 3.0, 9.0), pair(5000.0, 1.0, 3.0, 9.0)]);
    let out = both(&[(FROM, 800.0)], &input);
    let (low, high) = (
        swings(&places(&out, 120.0), 1.0),
        swings(&places(&out, 5000.0), 1.0),
    );
    assert!(low < 0.02 && high > 0.25, "{low} under it, {high} over");
    let out = both(&[(TO, 800.0)], &input);
    let (low, high) = (
        swings(&places(&out, 120.0), 1.0),
        swings(&places(&out, 5000.0), 1.0),
    );
    assert!(low > 0.25 && high < 0.02, "{low} under it, {high} over");
}

#[test]
fn another_tracks_beat_can_move_a_note_with_none_of_its_own() {
    let still = signals::sine(RATE, 10.0, 440.0, 0.3);
    let beating = pair(440.0, 1.3, 3.0, 10.0);
    let moved = |on: f64, key: &[f32]| {
        let out = keyed(&[(KEY, on)], &still, key);
        swings(&places(&out, 440.0), 1.3)
    };
    let silent = vec![0.0; still.len()];
    assert!(moved(1.0, &beating) > 0.25);
    assert!(moved(0.0, &beating) < 0.01, "off, it is unheard");
    assert!(moved(1.0, &silent) < 0.01, "unrouted, nothing moves");
    // And with it on, the sound's own beats move nothing.
    let out = keyed(&[(KEY, 1.0)], &beating, &silent);
    assert!(swings(&places(&out, 440.0), 1.3) < 0.01);
}

#[test]
fn fewer_parts_take_neighbours_round_together() {
    // A beating pair and a steady note a fifth over it: in one part
    // of six the note goes along, in twenty-four it stays.
    let input = add(&[
        pair(1000.0, 1.0, 1.0, 10.0),
        signals::sine(RATE, 10.0, 1500.0, 0.02),
    ]);
    let moved = |parts: f64| {
        let out = both(&[(PARTS, parts)], &input);
        swings(&places(&out, 1500.0), 1.0)
    };
    let (six, all) = (moved(0.0), moved(2.0));
    assert!(six > 0.2, "{six}");
    assert!(all < 0.05, "{all}");
}

#[test]
fn matched_it_goes_out_as_loud_as_it_came_in() {
    let input = pair(440.0, 2.0, 1.0, 12.0);
    let last = |x: &[f32]| rms(&x[x.len() - 4 * RATE as usize..]);
    let level = |matched: f64| {
        let out = both(&[(SWING, 100.0), (SWELL, 60.0), (MATCH, matched)], &input);
        ((last(&out[0]).powi(2) + last(&out[1]).powi(2)) / 2.0).sqrt()
    };
    let (loose, held) = (db(level(0.0) / last(&input)), db(level(1.0) / last(&input)));
    assert!(held.abs() < 0.5, "{held} dB matched");
    assert!(loose.abs() > 1.0, "{loose} dB left alone");
}

#[test]
fn a_moved_setting_is_faded_to_and_not_jumped() {
    let input = pair(440.0, 1.0, 3.0, 5.0);
    let mut runner = with(&[(MIX, 100.0)]);
    let all = [input.clone(), input.clone()];
    runner.render(&all, input.len(), 64);
    let steepest = |x: &[f32]| {
        x.windows(3)
            .map(|w| (w[0] - 2.0 * w[1] + w[2]).abs())
            .fold(0.0f32, f32::max)
    };
    let plain = steepest(&input);
    for (index, plain_value) in [
        (SWING, 0.0),
        (LOUDEST, 100.0),
        (SWELL, -100.0),
        (PARTS, 0.0),
    ] {
        runner.params[index] = Roundabout::PARAMS[index].normalized(plain_value);
        let out = runner.render(&all, RATE as usize, 64);
        // Both sides at once is twice the sound at most.
        let worst = steepest(&out[0][64..]).max(steepest(&out[1][64..]));
        assert!(worst < plain * 2.6, "{index}: {worst} against {plain}");
    }
}

// The page draws from the same sums: ui/test.js holds it to these.
#[test]
fn the_pages_sums_are_these() {
    let close = |a: f64, b: f64| assert!((a - b).abs() < 5e-4, "{a} for {b}");
    for (climbing, standing, loudest, turn, want) in [
        (1.0, 0.0, 0.0, 1.0, -1.0),
        (1.0, 0.0, 0.0, -1.0, 1.0),
        (0.5, 1.0, 1.0, 1.0, 1.0),
        (0.5, 1.0, -1.0, -1.0, -1.0),
        (-0.6, 0.8, 0.5, 1.0, 0.98995),
        (0.6, 0.8, 0.5, 1.0, 0.141_42),
    ] {
        close(place(climbing, standing, loudest, turn), want);
    }
    for (deep, reach, want) in [(5.0, 5.0, 0.5), (10.0, 5.0, 0.941_18), (1.0, 5.0, 0.0016)] {
        close(carried(deep, reach), want);
    }
    for (index, parts, want) in [(0, 24, 63.0), (12, 24, 2046.0), (23, 24, 14_692.0)] {
        let got = centre_of(index, parts);
        assert!((got / want - 1.0).abs() < 0.02, "{index} of {parts}: {got}");
    }
}
