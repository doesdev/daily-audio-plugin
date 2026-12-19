//! What Switchgear itself promises: written before the code that keeps
//! each promise.

use kit::{Param, Plugin, Runner};
use kit_dsp::MOST_LEAN;
use kit_test::signals;
use switchgear::{
    INRUSH, INRUSH_METER, IRON_DRIVE, KEY, MATCH, MIX, RENDER, SETTLE, Switchgear, inrush_fraction,
    relaxed,
};

const RATE: f32 = 48_000.0;
const SECOND: usize = RATE as usize;

// A runner with each named setting at a value in its own terms.
fn with(settings: &[(usize, f64)]) -> Runner<Switchgear> {
    let mut runner = Runner::<Switchgear>::new(RATE, 256);
    for &(index, plain) in settings {
        let p: &Param = &Switchgear::PARAMS[index];
        runner.params[index] = p.normalized(plain);
    }
    runner
}

// A hit: one swing of a low drum, all one way, `level` high and 6 ms
// long.
fn hit(level: f32) -> Vec<f32> {
    let n = (0.006 * RATE) as usize;
    (0..n)
        .map(|i| level * (std::f32::consts::PI * i as f32 / n as f32).sin())
        .collect()
}

// A steady low note at `level` and `hz` for `seconds`, faded in over a
// tenth of a second so that it is not itself a hit.
fn note(level: f32, hz: f32, seconds: f32) -> Vec<f32> {
    let n = (seconds * RATE) as usize;
    (0..n)
        .map(|i| {
            let t = i as f32 / RATE;
            level * (t / 0.1).min(1.0) * (std::f32::consts::TAU * hz * t).sin()
        })
        .collect()
}

fn silence(seconds: f32) -> Vec<f32> {
    vec![0.0; (seconds * RATE) as usize]
}

fn then(parts: &[Vec<f32>]) -> Vec<f32> {
    parts.concat()
}

// Renders a mono `input` on both sides after half a second of silence
// to settle the settings, and gives back the left side.
fn through(runner: &mut Runner<Switchgear>, input: &[f32]) -> Vec<f32> {
    let lead = vec![vec![0.0; SECOND / 2]; 2];
    runner.render(&lead, lead[0].len(), 256);
    let both = vec![input.to_vec(), input.to_vec()];
    runner.render(&both, input.len(), 256).remove(0)
}

// The same with a sidechain beside it.
fn keyed(runner: &mut Runner<Switchgear>, input: &[f32], key: &[f32]) -> Vec<f32> {
    let lead = vec![vec![0.0; SECOND / 2]; 4];
    runner.render(&lead, lead[0].len(), 256);
    let all = vec![input.to_vec(), input.to_vec(), key.to_vec(), key.to_vec()];
    runner.render(&all, input.len(), 256).remove(0)
}

// The part of the last quarter second of `x` at `hz`, as a phasor.
fn phasor(x: &[f32], hz: f32) -> (f32, f32) {
    let x = &x[x.len() - SECOND / 4..];
    let w = std::f32::consts::TAU * hz / RATE;
    let (re, im) = x.iter().enumerate().fold((0.0, 0.0), |(re, im), (n, s)| {
        let p = w * n as f32;
        (re + s * p.cos(), im + s * p.sin())
    });
    let scale = 2.0 / x.len() as f32;
    (re * scale, im * scale)
}

fn at(x: &[f32], hz: f32) -> f32 {
    let (re, im) = phasor(x, hz);
    re.hypot(im)
}

// How much second harmonic of an 80 Hz note at the end of `x`, against
// the note itself.
fn second(x: &[f32]) -> f32 {
    at(x, 160.0) / at(x, 80.0)
}

fn rms(x: &[f32]) -> f32 {
    (x.iter().map(|s| s * s).sum::<f32>() / x.len() as f32).sqrt()
}

// A hit and a pause, and a quiet note to hear what the lean did.
fn after(hit_level: f32, pause: f32) -> Vec<f32> {
    then(&[hit(hit_level), silence(pause), note(0.1, 80.0, 0.3)])
}

#[test]
fn the_lean_relaxes_to_a_thousandth_over_settle() {
    // What is left of a lean a sample after it: a thousandth of itself
    // over Settle, so Settle is how long the inrush is heard.
    let per = relaxed(1.0, 2.0, RATE);
    let after: f64 = (0..(2.0 * RATE as f64) as usize).fold(1.0, |acc, _| acc * per);
    assert!((after - 1e-3).abs() < 1e-9, "{after}");
    // The longer the Settle, the slower each sample takes it down.
    assert!(relaxed(1.0, 4.0, RATE) > per);
    assert!(relaxed(1.0, 0.5, RATE) < per);

    // The meter reads the lean as a share of the furthest it goes.
    for (lean, want) in [
        (0.0, 0.0),
        (MOST_LEAN, 1.0),
        (-1.0, 0.0),
        (3.0 * MOST_LEAN, 1.0),
    ] {
        assert!((inrush_fraction(lean) - want).abs() < 1e-6, "{lean}");
    }
}

#[test]
fn one_strike_peaks_the_lean_where_the_picture_is_calibrated() {
    // One standard hit, then silence, in small blocks so the meter is
    // read often and the lean's own rise after the strike is caught:
    // the inrush meter peaks here. The picture's model of the shape one
    // strike draws is calibrated to these numbers, so they are pinned;
    // if a change moves them, the picture is re-calibrated with them.
    let peak = |settings: &[(usize, f64)], level: f32| {
        let mut runner = with(settings);
        let sound = then(&[hit(level), silence(0.5)]);
        let mut most = 0.0f64;
        for chunk in sound.chunks(64) {
            let frames = vec![chunk.to_vec(), chunk.to_vec()];
            runner.render(&frames, chunk.len(), 64);
            most = most.max(runner.meters()[INRUSH_METER]);
        }
        most
    };
    // One hit at Inrush all the way: the meter peaks here...
    let full = peak(&[(INRUSH, 100.0)], 0.9);
    assert!((full - 0.261_596_650).abs() < 1e-6, "{full}");
    // ...and it is a share of the furthest the core can lean: half the
    // Inrush, half the peak; half the loudness of the hit, half the
    // peak.
    let half = peak(&[(INRUSH, 50.0)], 0.9);
    assert!((half - 0.130_798_325).abs() < 1e-6, "{half}");
    let quiet = peak(&[(INRUSH, 100.0)], 0.5);
    assert!((quiet - 0.145_331_487).abs() < 1e-6, "{quiet}");
}

#[test]
fn a_hit_leans_the_core_and_the_lean_is_heard_on_the_note_after() {
    // A steady quiet note, well after its own soft start and with no
    // hit before it: a symmetrical core makes no even harmonics of its
    // own.
    let alone = second(&through(
        &mut with(&[]),
        &then(&[silence(0.2), note(0.1, 80.0, 1.2)]),
    ));
    let marked = second(&through(
        &mut with(&[(INRUSH, 100.0), (SETTLE, 4000.0)]),
        &after(0.9, 0.2),
    ));
    // A lean does.
    assert!(alone < 0.002, "{alone}");
    assert!(marked > 0.01, "{marked}");
}

#[test]
fn a_longer_settle_is_heard_longer() {
    let short = second(&through(
        &mut with(&[(INRUSH, 100.0), (SETTLE, 50.0)]),
        &after(0.9, 0.2),
    ));
    let long = second(&through(
        &mut with(&[(INRUSH, 100.0), (SETTLE, 4000.0)]),
        &after(0.9, 0.2),
    ));
    // The same hit: a short Settle has let the lean go before the note,
    // a long one still carries it.
    assert!(long > 0.01, "{long}");
    assert!(short < 0.005, "{short}");
}

#[test]
fn a_run_of_hits_leans_the_core_further_than_one() {
    // The lean is stateful: hits that come before it has relaxed
    // overlap, so a run of them leans the core further than one. The
    // meter reads the lean itself.
    let meter = |input: &[f32]| {
        let mut runner = with(&[(SETTLE, 2000.0), (INRUSH, 100.0)]);
        through(&mut runner, input);
        runner.meters()[INRUSH_METER] as f32
    };
    let one = meter(&hit(0.9));
    let run = meter(&then(&[
        hit(0.9),
        silence(0.03),
        hit(0.9),
        silence(0.03),
        hit(0.9),
    ]));
    assert!(one > 0.1, "one hit leans nothing: {one}");
    assert!(run > one, "a run of three: {run} for one: {one}");
}

#[test]
fn a_sidechain_hit_switches_this_core_and_only_when_it_is_on() {
    let quiet = then(&[silence(0.05), note(0.1, 80.0, 0.35)]);
    let drum = then(&[hit(0.9), silence(2.0)]);
    let nothing = vec![0.0; quiet.len()];
    // On: the other track's hit leans this one's core, and the quiet
    // note hears it.
    let on = second(&keyed(
        &mut with(&[(KEY, 1.0), (INRUSH, 100.0), (SETTLE, 4000.0)]),
        &quiet,
        &drum,
    ));
    assert!(on > 0.01, "{on}");
    // Off: the other track is not heard at all.
    let off = keyed(&mut with(&[]), &quiet, &drum);
    let plain = keyed(&mut with(&[]), &quiet, &nothing);
    let worst = off
        .iter()
        .zip(&plain)
        .map(|(x, y)| (x - y).abs())
        .fold(0.0f32, f32::max);
    assert!(worst < 1e-7, "{worst}");
    // On with nothing routed: this sound's own hits lean nothing. The
    // note is long so the window sits clear of its own soft start.
    let own = then(&[hit(0.9), silence(0.2), note(0.1, 80.0, 1.2)]);
    let nothing = vec![0.0; own.len()];
    let unrouted = second(&keyed(&mut with(&[(KEY, 1.0)]), &own, &nothing));
    assert!(unrouted < 0.002, "{unrouted}");
}

#[test]
fn matched_it_goes_out_as_loud_as_it_came_in() {
    let voice = signals::sung(RATE);
    let mut runner = with(&[(MATCH, 1.0), (IRON_DRIVE, 100.0), (INRUSH, 100.0)]);
    let out = through(&mut runner, &voice);
    let late = runner.latency() as usize;
    let (came, went) = (rms(&voice[SECOND..]), rms(&out[SECOND + late..]));
    let db = 20.0 * (went / came).log10();
    assert!(db.abs() < 1.0, "{db}");
}

#[test]
fn at_no_mix_the_lean_is_not_heard() {
    // A big hit leans the core as far as it leans, and at no mix none
    // of it is heard: what was given is what comes back, as late as
    // the plugin says.
    let input = after(0.9, 0.2);
    let mut runner = with(&[(MIX, 0.0), (SETTLE, 2000.0)]);
    let out = through(&mut runner, &input);
    let late = runner.latency() as usize;
    let worst = out[late..]
        .iter()
        .zip(&input)
        .map(|(x, y)| (x - y).abs())
        .fold(0.0f32, f32::max);
    assert!(worst < 1e-6, "{worst}");
}

#[test]
fn at_no_mix_a_sound_over_full_scale_comes_back_as_it_was_given() {
    // A track inside a mix is often over full scale, and nothing here
    // is a limiter: twice full scale in is twice full scale out. And
    // the plugin is no later than its core and its bands make it.
    let input: Vec<f32> = after(0.9, 0.2).iter().map(|x| x * 2.2).collect();
    assert!(input.iter().any(|x| x.abs() > 1.9));
    let mut runner = with(&[(MIX, 0.0)]);
    let out = through(&mut runner, &input);
    let late = runner.latency() as usize;
    let worst = out[late..]
        .iter()
        .zip(&input)
        .map(|(x, y)| (x - y).abs())
        .fold(0.0f32, f32::max);
    assert!(worst < 1e-6, "{worst}");
    assert!(late < 48, "{late} samples late with nothing but the core");
}

#[test]
fn a_render_at_best_takes_the_full_path_and_as_playing_is_what_is_heard() {
    // A loud low note fills the core, so the rate and the steepness a
    // render takes are heard in it.
    let input = signals::sine(RATE, 1.0, 60.0, 0.9);
    let render = |rendering: bool, render: f64| {
        let mut runner = with(&[(RENDER, render), (IRON_DRIVE, 100.0), (INRUSH, 0.0)]);
        runner.set_rendering(rendering);
        through(&mut runner, &input)
    };
    let heard = render(false, 0.0);
    let as_playing = render(true, 1.0);
    let best = render(true, 0.0);

    assert!(
        heard == as_playing,
        "a render at As playing is not what is heard"
    );
    assert!(heard != best, "a render at Best is what is heard");
}
