//! What Lodestone itself promises: written before the code that keeps
//! each promise.

use kit::{Param, Plugin, Runner};
use kit_test::signals;
use lodestone::{
    HOLD, IRON_DRIVE, KEY, Lodestone, MATCH, MEMORY, MIX, SCAR, WIPE, lean_of, left_by,
    scar_fraction, wiped_after, written,
};

const RATE: f32 = 48_000.0;
const SECOND: usize = RATE as usize;

// A runner with each named setting at a value in its own terms.
fn with(settings: &[(usize, f64)]) -> Runner<Lodestone> {
    let mut runner = Runner::<Lodestone>::new(RATE, 256);
    for &(index, plain) in settings {
        let p: &Param = &Lodestone::PARAMS[index];
        runner.params[index] = p.normalized(plain);
    }
    runner
}

// A hit: one swing of a low drum, all one way, `level` high and 6 ms
// long. Negative `level` swings the other way.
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
fn through(runner: &mut Runner<Lodestone>, input: &[f32]) -> Vec<f32> {
    let lead = vec![vec![0.0; SECOND / 2]; 2];
    runner.render(&lead, lead[0].len(), 256);
    let both = vec![input.to_vec(), input.to_vec()];
    runner.render(&both, input.len(), 256).remove(0)
}

// The same with a sidechain beside it.
fn keyed(runner: &mut Runner<Lodestone>, input: &[f32], key: &[f32]) -> Vec<f32> {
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

// A hit, a pause, and a quiet note to hear what it left.
fn after(hit_level: f32, pause: f32) -> Vec<f32> {
    then(&[hit(hit_level), silence(pause), note(0.1, 80.0, 1.0)])
}

#[test]
fn a_harder_hit_writes_over_and_a_softer_one_only_takes_away() {
    // The same numbers are in ui/test.js.
    let cases = [
        (0.0, 0.5, 0.5),
        (0.5, 0.8, 0.8),
        (0.5, -0.8, -0.8),
        // Softer, the same way: kept as it was.
        (0.8, 0.3, 0.8),
        (-0.8, -0.3, -0.8),
        // Softer, the other way: pulled back by as much as it is softer.
        (0.8, -0.4, 0.2),
        (-0.6, 0.3, -0.15),
        (0.4, 0.0, 0.4),
    ];
    for (was, hit, want) in cases {
        let got = written(was, hit);
        assert!((got - want).abs() < 1e-6, "{was} {hit}: {got}");
    }
}

#[test]
fn what_a_hit_leaves_and_how_the_meter_reads_it() {
    // The same numbers are in ui/test.js.
    let left = [
        (0.0, 1.0, 0.0),
        (1.0, 1.0, 0.761_594),
        (-1.0, 1.0, -0.761_594),
        (3.0, 0.5, 0.497_527),
        (0.2, 0.7, 0.138_158),
    ];
    for (reach, memory, want) in left {
        let got = left_by(reach, memory);
        assert!((got - want).abs() < 1e-5, "{reach} {memory}: {got}");
    }
    for (lean, fraction) in [(0.0, 0.5), (1.0, 1.0), (-1.0, 0.0), (0.4, 0.7), (-2.0, 0.0)] {
        assert!((scar_fraction(lean) - fraction).abs() < 1e-6, "{lean}");
    }
    for fraction in [0.0, 0.25, 0.5, 0.9, 1.0] {
        let back = scar_fraction(lean_of(fraction));
        assert!((back - fraction).abs() < 1e-6, "{fraction}");
    }
}

#[test]
fn a_hit_leaves_even_harmonics_on_the_quiet_note_after_it() {
    let quiet = note(0.1, 80.0, 1.2);
    let alone = second(&through(&mut with(&[]), &then(&[silence(0.2), quiet])));
    let marked = second(&through(&mut with(&[]), &after(0.9, 0.2)));
    // A symmetrical core makes no even harmonics of its own.
    assert!(alone < 0.002, "{alone}");
    assert!(marked > 0.02, "{marked}");
}

#[test]
fn the_way_the_hit_swung_is_the_way_the_core_leans() {
    let up = phasor(&through(&mut with(&[]), &after(0.9, 0.2)), 160.0);
    let down = phasor(&through(&mut with(&[]), &after(-0.9, 0.2)), 160.0);
    let alike = (up.0 * down.0 + up.1 * down.1) / (up.0.hypot(up.1) * down.0.hypot(down.1));
    assert!(alike < -0.95, "{alike}");

    // And the meter says which way.
    for (level, up) in [(0.9, true), (-0.9, false)] {
        let mut runner = with(&[]);
        through(&mut runner, &then(&[hit(level), silence(0.3)]));
        let read = runner.meters()[SCAR] as f32;
        assert_eq!(read > 0.6, up, "{level}: {read}");
        assert_eq!(read < 0.4, !up, "{level}: {read}");
    }
}

#[test]
fn silence_keeps_the_memory_for_as_long_as_hold_says() {
    let kept = |hold: f64| {
        second(&through(
            &mut with(&[(HOLD, hold), (WIPE, 0.0)]),
            &after(0.9, 2.0),
        ))
    };
    // Two seconds of silence: a long hold keeps nearly all of it, a
    // short one has let it go.
    assert!(kept(60.0) > 0.02, "{}", kept(60.0));
    assert!(kept(0.1) < 0.002, "{}", kept(0.1));
}

#[test]
fn the_sound_that_follows_wipes_the_memory_the_louder_the_faster() {
    // A hit, a second of loud note, then the quiet note.
    let wiped = |wipe: f64, body: f32| {
        let input = then(&[hit(0.9), note(body, 80.0, 1.0), note(0.1, 80.0, 1.0)]);
        second(&through(&mut with(&[(WIPE, wipe), (HOLD, 60.0)]), &input))
    };
    assert!(wiped(0.0, 0.5) > 0.02, "{}", wiped(0.0, 0.5));
    assert!(wiped(100.0, 0.5) < 0.004, "{}", wiped(100.0, 0.5));
    // A quieter sound wipes more slowly.
    assert!(wiped(40.0, 0.05) > wiped(40.0, 0.5) * 2.0);
}

#[test]
fn with_no_memory_it_is_a_plain_transformer() {
    let a = through(&mut with(&[(MEMORY, 0.0)]), &after(0.9, 0.2));
    let b = through(
        &mut with(&[(MEMORY, 0.0)]),
        &then(&[
            vec![0.0; hit(0.9).len()],
            silence(0.2),
            note(0.1, 80.0, 1.0),
        ]),
    );
    let tail = |x: &[f32]| x[x.len() - SECOND / 2..].to_vec();
    let worst = tail(&a)
        .iter()
        .zip(tail(&b))
        .map(|(x, y)| (x - y).abs())
        .fold(0.0f32, f32::max);
    // The hit's own flux is still leaking out of the core, far under
    // anything heard: -80 dB.
    assert!(worst < 1e-4, "{worst}");
}

#[test]
fn a_sidechain_hit_marks_this_sound_and_only_when_it_is_on() {
    let quiet = then(&[silence(0.206), note(0.1, 80.0, 1.0)]);
    let drum = then(&[hit(0.9), silence(1.2)]);
    let nothing = vec![0.0; quiet.len()];
    // On: the other track's hit leaves its mark on this one.
    let on = second(&keyed(&mut with(&[(KEY, 1.0)]), &quiet, &drum));
    assert!(on > 0.02, "{on}");
    // Off: the other track is not heard at all.
    let off = keyed(&mut with(&[]), &quiet, &drum);
    let plain = keyed(&mut with(&[]), &quiet, &nothing);
    let worst = off
        .iter()
        .zip(&plain)
        .map(|(x, y)| (x - y).abs())
        .fold(0.0f32, f32::max);
    assert!(worst < 1e-7, "{worst}");
    // On with nothing routed: this sound's own hits mark nothing.
    let own = then(&[hit(0.9), silence(0.2), note(0.1, 80.0, 1.0)]);
    let unrouted = second(&keyed(&mut with(&[(KEY, 1.0)]), &own, &nothing));
    assert!(unrouted < 0.002, "{unrouted}");
}

#[test]
fn matched_it_goes_out_as_loud_as_it_came_in() {
    let voice = signals::sung(RATE);
    let mut runner = with(&[(MATCH, 1.0), (IRON_DRIVE, 100.0), (MEMORY, 100.0)]);
    let out = through(&mut runner, &voice);
    let late = runner.latency() as usize;
    let (came, went) = (rms(&voice[SECOND..]), rms(&out[SECOND + late..]));
    let db = 20.0 * (went / came).log10();
    assert!(db.abs() < 1.0, "{db}");
}

#[test]
fn at_no_mix_nothing_of_the_memory_is_heard() {
    let input = after(0.9, 0.2);
    let mut runner = with(&[(MIX, 0.0)]);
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
fn the_memory_fades_as_the_page_works_it_out() {
    // The same numbers are in ui/test.js.
    let cases = [
        (0.8, 1.0, 0.0, 0.0, 60.0, 0.786_778),
        (0.8, 1.0, 0.0, 0.0, 1.0, 0.294_304),
        (0.5, 0.5, 1.0, 0.1, 60.0, 0.067_106),
        (-0.6, 0.25, 0.5, 0.3, 8.0, -0.274_700),
        (0.9, 2.0, 0.25, 0.0, 8.0, 0.700_920),
    ];
    for (kept, seconds, wipe, body, hold, want) in cases {
        let got = wiped_after(kept, seconds, wipe, body, hold);
        assert!((got - want).abs() < 1e-5, "{kept} {seconds}: {got}");
    }
}

#[test]
fn in_silence_the_meter_lets_go_as_hold_says() {
    // A hit, then a second of silence at Hold 2 s: the meter should
    // read what the page works out, near enough.
    let mut runner = with(&[(HOLD, 2.0), (MEMORY, 100.0)]);
    through(&mut runner, &then(&[hit(0.9), silence(0.05)]));
    let first = lean_of(runner.meters()[SCAR] as f32);
    through(&mut runner, &silence(1.0));
    // `through` leads with half a second of silence as well.
    let then_ = lean_of(runner.meters()[SCAR] as f32);
    let want = wiped_after(first, 1.5, 0.25, 0.0, 2.0);
    // The hit's own dying tail wipes a little before the silence is
    // silent, which the page leaves out: a few hundredths at most.
    assert!(first > 0.5, "{first}");
    assert!(then_ <= want && then_ > want - 0.03, "{then_} {want}");
}
