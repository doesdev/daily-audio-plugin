//! What Second Wind promises: written before the code that keeps each
//! promise. The sound in most of these is a pluck: a click, and under
//! it a note that dies away at a set number of decibels a second.

use kit::{Param, Plugin, Runner};
use second_wind::{
    DEPTH, FALL, FIRST, LENGTH, MATCH, MIX, OUTPUT, REPEATS, SPREAD, SecondWind, TONE,
};
use second_wind::{PLAYED, RENDER};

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
    let last = |x: &[f32]| kit_test::signals::loudness(RATE, [&x[x.len() - 2 * SR..]; 2]);
    let settings = plain(&[(DEPTH, 3.0), (REPEATS, 8.0), (FIRST, 6.0)]);
    let loose = last(&settled(&mut with(&settings), &input)[0]);
    let matched = [settings.as_slice(), &[(MATCH, 1.0)]].concat();
    let held = last(&settled(&mut with(&matched), &input)[0]);
    let came = last(&input);

    assert!(loose > came * 1.2, "the hits again add {loose} to {came}");
    assert!((held / came - 1.0).abs() < 0.08, "{held} for {came}");
}

// The same pluck at any rate: a note falling 20 dB a second, and on
// it a short ring at 3 kHz, which has the same sound at every rate.
fn pluck_at(rate: f32, seconds: f32, bright: bool) -> Vec<f32> {
    let mut out = vec![0.0; (seconds * rate) as usize];
    let start = (0.25 * rate) as usize;
    let mut n = noise(7);
    for (i, x) in out.iter_mut().enumerate().skip(start) {
        let t = (i - start) as f32 / rate;
        let fade = 10f32.powf(-20.0 * t / 20.0);
        *x += 0.3 * fade * (2.0 * std::f32::consts::PI * 220.0 * t).sin();
        if t < 0.01 {
            // Bright, it is noise as wide as the rate allows.
            let strike = if bright {
                n()
            } else {
                (2.0 * std::f32::consts::PI * 3000.0 * t).sin()
            };
            *x += 0.8 * strike * (-t / 0.002).exp();
        }
    }
    out
}

// What was played again, at `rate`, and where each starts and how
// strong its first 10 ms are, as an RMS.
fn played_again_at(rate: f32, input: &[f32], settings: &[(usize, f64)]) -> Vec<f32> {
    played_again_as(rate, input, settings, false)
}

fn played_again_as(
    rate: f32,
    input: &[f32],
    settings: &[(usize, f64)],
    rendering: bool,
) -> Vec<f32> {
    let mut runner = Runner::<SecondWind>::new(rate, 256);
    for &(index, plain) in settings {
        runner.params[index] = SecondWind::PARAMS[index].normalized(plain);
    }
    runner.set_rendering(rendering);
    runner.settle();
    let lead = vec![vec![0.0; rate as usize / 2]];
    runner.render(&lead, lead[0].len(), 256);
    let out = runner.render(&[input.to_vec()], input.len(), 256).remove(0);
    let late = runner.latency() as usize;
    out.iter()
        .enumerate()
        .map(|(i, o)| o - if i >= late { input[i - late] } else { 0.0 })
        .collect()
}

fn comebacks_at(added: &[f32], rate: f32) -> Vec<(f32, f32)> {
    let step = (rate / 1000.0) as usize;
    let power = |w: usize| rms(&added[w * step..(w + 1) * step]).powi(2);
    let windows = added.len() / step;
    let loudest = (0..windows).map(power).fold(0.0f32, f32::max);
    let (on, off) = (loudest * 0.01, loudest * 0.0001);
    let (mut found, mut quiet_for, mut busy) = (Vec::new(), 0, false);
    for w in 0..windows {
        let p = power(w);
        if !busy && p > on {
            let from = w * step;
            let to = (from + step * 10).min(added.len());
            found.push((from as f32 / rate, rms(&added[from..to])));
            busy = true;
            quiet_for = 0;
        } else if busy {
            quiet_for = if p < off { quiet_for + 1 } else { 0 };
            busy = quiet_for < 10;
        }
    }
    found
}

// The share of a stretch's power over `hz`, in dB, by its spectrum.
fn over_db(x: &[f32], rate: f32, hz: f32) -> f32 {
    let n = x.len();
    let (mut over, mut all) = (0.0f64, 0.0f64);
    for k in 1..n / 2 {
        let (mut re, mut im) = (0.0f64, 0.0f64);
        for (i, s) in x.iter().enumerate() {
            let w = 0.5 - 0.5 * (2.0 * std::f64::consts::PI * i as f64 / n as f64).cos();
            let turn = 2.0 * std::f64::consts::PI * (k * i % n) as f64 / n as f64;
            re += w * *s as f64 * turn.cos();
            im -= w * *s as f64 * turn.sin();
        }
        let p = re * re + im * im;
        all += p;
        if k as f32 * rate / n as f32 > hz {
            over += p;
        }
    }
    (10.0 * (over / all.max(1e-30)).log10()) as f32
}

// At 96 kHz the hits come back when they do at 48, as loud, and as
// much themselves: what is worked out at half the rate over 88.2 kHz
// is the same to 20 kHz.
#[test]
fn at_96_khz_the_hits_come_back_when_and_as_loud_as_they_do_at_48() {
    let settings = plain(&[(DEPTH, 6.0), (REPEATS, 3.0)]);
    let at = |rate: f32| {
        let input = pluck_at(rate, 2.5, false);
        comebacks_at(&played_again_at(rate, &input, &settings), rate)
    };
    let (low, high) = (at(48_000.0), at(96_000.0));
    assert_eq!(low.len(), 3, "{low:?}");
    assert_eq!(high.len(), 3, "{high:?}");
    for (a, b) in low.iter().zip(&high) {
        assert!((a.0 - b.0).abs() < 0.004, "{low:?} at 48, {high:?} at 96");
        let db = 20.0 * (b.1 / a.1).log10();
        assert!(
            db.abs() < 0.5,
            "{db} dB apart: {low:?} at 48, {high:?} at 96"
        );
    }
}

// Over 88.2 kHz what is played again is made at half the rate, where
// it costs what it does at 48 kHz and holds nothing over 24 kHz, which
// no one hears. At 88.2 kHz itself it is made whole: halving the rate
// there would take 0.7 dB off what is played again at 20 kHz.
#[test]
fn over_88_khz_what_comes_again_is_made_at_half_the_rate_and_at_88_whole() {
    let settings = plain(&[(DEPTH, 6.0), (REPEATS, 1.0)]);
    let over = |rate: f32| {
        let input = pluck_at(rate, 2.0, true);
        let added = played_again_at(rate, &input, &settings);
        let found = comebacks_at(&added, rate);
        assert_eq!(found.len(), 1, "{rate} Hz: {found:?}");
        let from = (found[0].0 * rate) as usize;
        over_db(&added[from..from + 2048], rate, 26_000.0)
    };
    let (whole, halved) = (over(88_200.0), over(96_000.0));
    assert!(whole > -50.0, "at 88.2 kHz {whole} dB of it is over 26 kHz");
    assert!(halved < -65.0, "at 96 kHz {halved} dB of it is over 26 kHz");
}

#[test]
fn at_96_khz_dry_is_the_input_as_late_as_it_says() {
    let input = pluck_at(96_000.0, 1.5, true);
    let added = played_again_at(96_000.0, &input, &plain(&[(MIX, 0.0)]));
    let worst = added.iter().fold(0.0f32, |m, x| m.max(x.abs()));
    assert!(worst < 1e-4, "off the dry signal by up to {worst}");
}

// A render has no hurry: at 96 kHz what comes again is made at the
// full rate and keeps the hit's top, the dry sound is the input as
// late as it says, and the hits come back when they do playing. Played
// As rendered it is the same.
#[test]
fn at_96_khz_the_hits_are_made_whole_in_a_render_and_when_asked_to_playing() {
    let rate = 96_000.0;
    let input = pluck_at(rate, 2.0, true);
    let hits = [(DEPTH, 6.0), (REPEATS, 1.0)];
    let light = comebacks_at(&played_again_at(rate, &input, &plain(&hits)), rate);
    for (name, rendering, played) in [("rendering", true, 0.0), ("played as rendered", false, 1.0)]
    {
        let set = |more: &[(usize, f64)]| plain(&[more, &[(PLAYED, played)]].concat());
        let added = played_again_as(rate, &input, &set(&hits), rendering);
        let found = comebacks_at(&added, rate);
        assert_eq!(found.len(), 1, "{name}, {found:?}");
        let from = (found[0].0 * rate) as usize;
        let top = over_db(&added[from..from + 2048], rate, 26_000.0);
        assert!(top > -50.0, "{name}, {top} dB of it is over 26 kHz");
        assert!(
            (light[0].0 - found[0].0).abs() < 0.004,
            "{light:?} playing, {found:?} {name}"
        );
        let dry = played_again_as(rate, &input, &set(&[(MIX, 0.0)]), rendering);
        let worst = dry.iter().fold(0.0f32, |m, x| m.max(x.abs()));
        assert!(worst < 1e-4, "{name}, off the dry signal by up to {worst}");
    }
}

// A render at As playing is what is heard, to the bit, at 96 kHz,
// where playing makes things cheaper and a render at Best does not.
#[test]
fn rendering_as_playing_is_what_is_heard_to_the_bit() {
    let rate = 96_000.0f32;
    let n = rate as usize;
    let mut seed = 0x2545_F491u32;
    let busy: Vec<f32> = (0..n)
        .map(|i| {
            seed ^= seed << 13;
            seed ^= seed >> 17;
            seed ^= seed << 5;
            let t = i as f32 / rate;
            let beat = (t * 4.0).fract() / 4.0;
            let hit = (-beat * 60.0).exp() * (seed as f32 / u32::MAX as f32 - 0.5);
            let note = 0.2 * (std::f32::consts::TAU * 220.0 * t).sin();
            let top = 0.02 * (std::f32::consts::TAU * 30_000.0 * t).sin();
            hit + note + top
        })
        .collect();
    let out = |rendering: bool| {
        let mut runner = Runner::<SecondWind>::new(rate, 256);
        runner.params[RENDER] = SecondWind::PARAMS[RENDER].normalized(1.0);
        runner.set_rendering(rendering);
        runner.render(&[busy.clone(), busy.clone()], n, 256)
    };
    assert!(
        out(false) == out(true),
        "a render at As playing is not what is heard"
    );
}
