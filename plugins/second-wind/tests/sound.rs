//! What Second Wind promises: written before the code that keeps each
//! promise. The sound in most of these is a pluck: a click, and under
//! it a note that dies away at a set number of decibels a second.

use kit::{Param, Plugin, Runner};
use second_wind::{
    DEPTH, FALL, FIRST, LENGTH, MATCH, MIX, OUTPUT, REPEATS, SPREAD, SecondWind, TONE,
};

const RATE: f32 = 48_000.0;
const SR: usize = RATE as usize;

fn with(settings: &[(usize, f64)]) -> Runner<SecondWind> {
    let mut runner = Runner::<SecondWind>::new(RATE, 256);
    for &(index, plain) in settings {
        let p: &Param = &SecondWind::PARAMS[index];
        runner.params[index] = p.normalized(plain);
    }
    runner
}

// Both sides, once the settings have been eased to.
fn settled(runner: &mut Runner<SecondWind>, input: &[f32]) -> Vec<Vec<f32>> {
    let lead = vec![vec![0.0; SR / 2]];
    runner.render(&lead, lead[0].len(), 256);
    runner.render(&[input.to_vec()], input.len(), 256)
}

// Plain settings for a test: no lean, nothing cut, nothing matched.
fn plain(extra: &[(usize, f64)]) -> Vec<(usize, f64)> {
    let mut all = vec![
        (MIX, 100.0),
        (OUTPUT, 0.0),
        (SPREAD, 0.0),
        (TONE, 20_000.0),
        (FIRST, 0.0),
        (FALL, 0.0),
    ];
    all.extend_from_slice(extra);
    all
}

// A seeded noise, so every run is the same.
fn noise(seed: u32) -> impl FnMut() -> f32 {
    let mut state = seed;
    move || {
        state = state.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        (state >> 8) as f32 / (1u32 << 23) as f32 - 1.0
    }
}

// A click at `at` seconds, a few milliseconds of noise.
fn click(out: &mut [f32], at: f32, seed: u32) {
    let mut n = noise(seed);
    let start = (at * RATE) as usize;
    for i in 0..(0.01 * RATE) as usize {
        if let Some(x) = out.get_mut(start + i) {
            *x += 0.8 * n() * (-(i as f32) / (0.002 * RATE)).exp();
        }
    }
}

// A note at `at` seconds that falls `db_a_second` from where it starts.
fn note(out: &mut [f32], at: f32, db_a_second: f32, level: f32) {
    let start = (at * RATE) as usize;
    for (i, x) in out.iter_mut().enumerate().skip(start) {
        let t = (i - start) as f32 / RATE;
        let fade = 10f32.powf(-db_a_second * t / 20.0);
        *x += level * fade * (2.0 * std::f32::consts::PI * 220.0 * t).sin();
    }
}

// A click and a note that dies at `db_a_second`, a quarter second in.
fn pluck(db_a_second: f32, seconds: f32) -> Vec<f32> {
    let mut out = vec![0.0; (seconds * RATE) as usize];
    note(&mut out, 0.25, db_a_second, 0.3);
    click(&mut out, 0.25, 7);
    out
}

// What was added to the sound: what came out less what went in, as
// late as the plugin says it is.
fn added(runner: &Runner<SecondWind>, input: &[f32], out: &[f32]) -> Vec<f32> {
    let late = runner.latency() as usize;
    out.iter()
        .enumerate()
        .map(|(i, o)| o - if i >= late { input[i - late] } else { 0.0 })
        .collect()
}

// Where each hit played again starts, in seconds, and how high it
// reaches over the next 10 ms.
fn comebacks(added: &[f32]) -> Vec<(f32, f32)> {
    let step = 48;
    let power = |w: usize| {
        added[w * step..(w + 1) * step]
            .iter()
            .map(|x| x * x)
            .sum::<f32>()
            / step as f32
    };
    let windows = added.len() / step;
    let loudest = (0..windows).map(power).fold(0.0f32, f32::max);
    let (on, off) = (loudest * 0.01, loudest * 0.0001);
    let (mut found, mut quiet_for, mut busy) = (Vec::new(), 0, false);
    for w in 0..windows {
        let p = power(w);
        if !busy && p > on {
            let from = w * step;
            let to = (from + SR / 100).min(added.len());
            let top = added[from..to].iter().fold(0.0f32, |m, x| m.max(x.abs()));
            found.push((from as f32 / RATE, top));
            busy = true;
            quiet_for = 0;
        } else if busy {
            quiet_for = if p < off { quiet_for + 1 } else { 0 };
            busy = quiet_for < 10;
        }
    }
    found
}

fn gaps(found: &[(f32, f32)]) -> Vec<f32> {
    found.windows(2).map(|w| w[1].0 - w[0].0).collect()
}

fn rms(x: &[f32]) -> f32 {
    (x.iter().map(|s| s * s).sum::<f32>() / x.len().max(1) as f32).sqrt()
}

#[test]
fn the_hit_comes_again_each_time_the_ring_has_fallen_as_far_as_depth() {
    // A note falling 20 dB a second falls 6 dB in 0.3 s and 12 in 0.6.
    let input = pluck(20.0, 3.0);
    for (depth, want) in [(6.0, 0.3), (12.0, 0.6)] {
        let mut runner = with(&plain(&[(DEPTH, depth), (REPEATS, 3.0)]));
        let out = settled(&mut runner, &input).remove(0);
        let found = comebacks(&added(&runner, &input, &out));

        assert_eq!(found.len(), 3, "{depth} dB: {found:?}");
        for gap in gaps(&found) {
            assert!((gap / want - 1.0).abs() < 0.1, "{depth} dB: {found:?}");
        }
        // And the first comes once the ring has fallen from where it
        // stood highest, which for a note the split is still learning
        // is up to a tenth of a second after the strike.
        let first = found[0].0 - 0.25;
        assert!(first > want && first < want + 0.12, "{depth} dB: {found:?}");
    }
}

#[test]
fn a_ring_that_dies_faster_brings_its_hit_back_sooner() {
    let pace = |db_a_second: f32| {
        let input = pluck(db_a_second, 4.0);
        let mut runner = with(&plain(&[(DEPTH, 9.0), (REPEATS, 3.0)]));
        let out = settled(&mut runner, &input).remove(0);
        let found = comebacks(&added(&runner, &input, &out));
        assert!(found.len() >= 2, "{db_a_second} dB/s: {found:?}");
        gaps(&found)[0]
    };
    let (slow, fast) = (pace(10.0), pace(40.0));

    assert!((slow / fast - 4.0).abs() < 0.6, "{slow} s then {fast} s");
}

#[test]
fn a_ring_that_does_not_fall_never_brings_its_hit_back() {
    let input = pluck(0.0, 3.0);
    let mut runner = with(&plain(&[(DEPTH, 3.0)]));
    let out = settled(&mut runner, &input).remove(0);
    let extra = added(&runner, &input, &out);

    assert!(rms(&extra) < 1e-4, "{} added", rms(&extra));
}

#[test]
fn a_sound_with_no_strike_brings_nothing_back() {
    // A note that swells in over half a second and then dies.
    let mut input = vec![0.0; 3 * SR];
    note(&mut input, 0.25, 15.0, 0.3);
    for (i, x) in input.iter_mut().enumerate() {
        *x *= ((i as f32 / RATE - 0.25) / 0.5).clamp(0.0, 1.0);
    }
    let mut runner = with(&plain(&[(DEPTH, 3.0)]));
    let out = settled(&mut runner, &input).remove(0);
    let extra = added(&runner, &input, &out);

    assert!(rms(&extra) < 1e-4, "{} added", rms(&extra));
}

#[test]
fn it_comes_again_as_many_times_as_repeats_says_and_no_more() {
    let input = pluck(20.0, 4.0);
    for repeats in [1.0, 2.0, 5.0] {
        let mut runner = with(&plain(&[(DEPTH, 6.0), (REPEATS, repeats)]));
        let out = settled(&mut runner, &input).remove(0);
        let found = comebacks(&added(&runner, &input, &out));

        assert_eq!(found.len(), repeats as usize, "{found:?}");
    }
}

#[test]
fn what_comes_again_is_the_hit_itself() {
    let input = pluck(20.0, 2.0);
    let mut runner = with(&plain(&[(DEPTH, 6.0), (REPEATS, 1.0), (LENGTH, 60.0)]));
    let out = settled(&mut runner, &input).remove(0);
    let extra = added(&runner, &input, &out);
    let found = comebacks(&extra);
    assert_eq!(found.len(), 1, "{found:?}");

    // The best match of the click within a few milliseconds of where
    // the hit was found again.
    let hit_at = SR / 4;
    let hit = &input[hit_at..hit_at + SR / 100];
    let near = (found[0].0 * RATE) as usize;
    let best = (near.saturating_sub(SR / 200)..near + SR / 200)
        .map(|at| {
            let got = &extra[at..at + hit.len()];
            let dot: f32 = got.iter().zip(hit).map(|(a, b)| a * b).sum();
            dot / (rms(got) * rms(hit) * hit.len() as f32 + 1e-12)
        })
        .fold(0.0f32, f32::max);

    assert!(best > 0.9, "alike by {best}");
}

#[test]
fn level_and_fall_set_how_loud_each_comes_back() {
    let input = pluck(20.0, 3.0);
    let hit_top = |runner: &mut Runner<SecondWind>| {
        let out = settled(runner, &input).remove(0);
        comebacks(&added(runner, &input, &out))
    };
    let even = hit_top(&mut with(&plain(&[(DEPTH, 6.0), (REPEATS, 3.0)])));
    let shaped = hit_top(&mut with(&plain(&[
        (DEPTH, 6.0),
        (REPEATS, 3.0),
        (FIRST, -6.0),
        (FALL, -6.0),
    ])));
    assert_eq!(even.len(), 3, "{even:?}");
    assert_eq!(shaped.len(), 3, "{shaped:?}");

    for (n, want) in [-6.0f32, -12.0, -18.0].iter().enumerate() {
        let db = 20.0 * (shaped[n].1 / even[n].1).log10();
        assert!((db - want).abs() < 0.5, "hit {n}: {db} dB for {want}");
    }
}

#[test]
fn spread_leans_each_hit_again_the_other_way_from_the_last() {
    let input = pluck(20.0, 3.0);
    let mut runner = with(&plain(&[(DEPTH, 6.0), (REPEATS, 2.0), (SPREAD, 100.0)]));
    let out = settled(&mut runner, &input);
    let left = comebacks(&added(&runner, &input, &out[0]));
    let right = comebacks(&added(&runner, &input, &out[1]));

    // All the way over, the first is on the left alone and the second
    // on the right alone.
    assert_eq!(left.len(), 1, "{left:?}");
    assert_eq!(right.len(), 1, "{right:?}");
    assert!(left[0].0 < right[0].0, "{left:?} then {right:?}");
}

#[test]
fn tone_takes_the_top_off_the_hits_played_again() {
    let input = pluck(20.0, 2.0);
    let top = |tone: f64| {
        let mut runner = with(&plain(&[(DEPTH, 6.0), (REPEATS, 1.0), (TONE, tone)]));
        let out = settled(&mut runner, &input).remove(0);
        let extra = added(&runner, &input, &out);
        // The difference of each sample from the last: the top end.
        let edge: Vec<f32> = extra.windows(2).map(|w| w[1] - w[0]).collect();
        rms(&edge)
    };
    let (open, closed) = (top(20_000.0), top(500.0));

    assert!(closed < open * 0.25, "{open} open, {closed} closed");
}

#[test]
fn dry_is_the_input_as_late_as_it_says() {
    let input = pluck(20.0, 2.0);
    let mut runner = with(&plain(&[(MIX, 0.0)]));
    let out = settled(&mut runner, &input).remove(0);
    let extra = added(&runner, &input, &out);
    let worst = extra.iter().fold(0.0f32, |m, x| m.max(x.abs()));

    assert!(runner.latency() > 0, "the split takes a little time");
    assert!(worst < 1e-4, "off the dry signal by up to {worst}");
}

#[test]
fn matched_it_goes_out_as_loud_as_it_came_in() {
    // A pluck every half second for five seconds.
    let mut input = vec![0.0; 5 * SR];
    for k in 0..10 {
        let at = 0.05 + k as f32 * 0.5;
        let mut one = vec![0.0; 5 * SR];
        note(&mut one, at, 30.0, 0.3);
        for (i, x) in one.iter().enumerate() {
            if i < ((at + 0.5) * RATE) as usize {
                input[i] += x;
            }
        }
        click(&mut input, at, k);
    }
    let last = |x: &[f32]| rms(&x[x.len() - 2 * SR..]);
    let settings = plain(&[(DEPTH, 3.0), (REPEATS, 8.0), (FIRST, 6.0)]);
    let loose = last(&settled(&mut with(&settings), &input)[0]);
    let matched = [settings.as_slice(), &[(MATCH, 1.0)]].concat();
    let held = last(&settled(&mut with(&matched), &input)[0]);
    let came = last(&input);

    assert!(loose > came * 1.2, "the hits again add {loose} to {came}");
    assert!((held / came - 1.0).abs() < 0.08, "{held} for {came}");
}
