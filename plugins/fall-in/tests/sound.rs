//! What Fall In itself promises: written before the code that keeps
//! each promise.

use fall_in::law::{BAR, BOWL, DRUM, WIRE, caught_at, harmonic, heard_off, ratios};
use fall_in::{BODY, DAMP, FallIn, HOLD, LOUD_AT, OFF_AT, PULL, RELEASE, SETTLE, STRAY, TOUCH};
use kit::{Event, Param, Plugin, Runner, Transport};
use std::f64::consts::TAU;

const RATE: f32 = 48_000.0;
const BLOCK: usize = 256;
const ON: u8 = 0x90;
const OFF: u8 = 0x80;
// A3, whose harmonics stand 220 Hz apart.
const KEY: u8 = 57;
const HZ: f64 = 220.0;

struct Played {
    left: Vec<f32>,
    right: Vec<f32>,
    meters: Vec<f64>,
}

fn set(more: &[(usize, f64)]) -> Runner<FallIn> {
    let mut runner = Runner::<FallIn>::new(RATE, BLOCK);
    // Nothing dies early, so that every overtone can be heard.
    for &(index, plain) in [(DAMP, 0.0)].iter().chain(more) {
        let p: &Param = &FallIn::PARAMS[index];
        runner.params[index] = p.normalized(plain);
    }
    runner
}

fn play(runner: &mut Runner<FallIn>, notes: &[(f32, [u8; 3])], seconds: f32) -> Played {
    let frames = (seconds * RATE) as usize;
    let (mut left, mut right) = (Vec::new(), Vec::new());
    let mut start = 0;
    while start < frames {
        let n = (frames - start).min(BLOCK);
        for &(at, data) in notes {
            let offset = (at * RATE) as usize;
            if (start..start + n).contains(&offset) {
                runner.push(Event {
                    offset: (offset - start) as u32,
                    data,
                });
            }
        }
        let mut made = [vec![0.0; n], vec![0.0; n]];
        runner.run(
            n,
            Transport::default(),
            |_, _, into| into.fill(0.0),
            |ch, at, from| made[ch][at..at + from.len()].copy_from_slice(from),
            |_| {},
        );
        left.extend_from_slice(&made[0]);
        right.extend_from_slice(&made[1]);
        start += n;
    }
    Played {
        left,
        right,
        meters: runner.meters().to_vec(),
    }
}

fn struck(velocity: u8) -> Vec<(f32, [u8; 3])> {
    vec![(0.0, [ON, KEY, velocity])]
}

fn mono(p: &Played) -> Vec<f64> {
    p.left
        .iter()
        .zip(&p.right)
        .map(|(l, r)| 0.5 * (*l as f64 + *r as f64))
        .collect()
}

fn sides(p: &Played) -> Vec<f64> {
    p.left
        .iter()
        .zip(&p.right)
        .map(|(l, r)| 0.5 * (*l as f64 - *r as f64))
        .collect()
}

// The sound near `hz`, turned down by it through a window of `ms` that
// starts at `at` seconds: its phase.
fn phase(x: &[f64], hz: f64, at: f64, ms: f64) -> f64 {
    let (from, n) = (
        (at * RATE as f64) as usize,
        (ms * RATE as f64 / 1000.0) as usize,
    );
    let (mut re, mut im) = (0.0, 0.0);
    for j in 0..n {
        let window = 1.0 - (TAU * j as f64 / n as f64).cos();
        let turn = TAU * hz * (from + j) as f64 / RATE as f64;
        re += x[from + j] * window * turn.cos();
        im -= x[from + j] * window * turn.sin();
    }
    let level = (re * re + im * im).sqrt() / n as f64;
    assert!(level > 1e-6, "nothing near {hz} Hz at {at} s");
    im.atan2(re)
}

// How fast the part of the sound near `hz` turns about `at`, in Hz.
fn pitch_near(x: &[f64], hz: f64, at: f64) -> f64 {
    let gap = 0.01;
    let turned = phase(x, hz, at + gap, 80.0) - phase(x, hz, at, 80.0);
    let turned = (turned + TAU / 2.0).rem_euclid(TAU) - TAU / 2.0;
    hz + turned / (TAU * gap)
}

// Where the loudest thing within half a note of `hz` is, in a window
// of 100 ms from `at`: looked for Hz by Hz, and between by a parabola.
fn peak_near(x: &[f64], hz: f64, at: f64) -> f64 {
    let (from, n) = ((at * RATE as f64) as usize, (RATE / 10.0) as usize);
    let level = |f: f64| {
        let (mut re, mut im) = (0.0, 0.0);
        for j in 0..n {
            let window = 1.0 - (TAU * j as f64 / n as f64).cos();
            let turn = TAU * f * j as f64 / RATE as f64;
            re += x[from + j] * window * turn.cos();
            im += x[from + j] * window * turn.sin();
        }
        re * re + im * im
    };
    let reach = (0.48 * HZ) as i32;
    let levels: Vec<f64> = (-reach..=reach).map(|d| level(hz + d as f64)).collect();
    let best = (1..levels.len() - 1)
        .max_by(|a, b| levels[*a].total_cmp(&levels[*b]))
        .unwrap();
    let (a, b, c) = (levels[best - 1], levels[best], levels[best + 1]);
    let between = 0.5 * (a - c) / (a - 2.0 * b + c);
    hz + (best as i32 - reach) as f64 + between
}

// The first moment, every 20 ms from the strike, that the overtone
// near `rung` stays within 1 Hz of it from then on.
fn caught_when(x: &[f64], rung: f64, until: f64) -> f64 {
    let times: Vec<f64> = (0..((until / 0.02) as usize))
        .map(|i| i as f64 * 0.02)
        .collect();
    let off: Vec<bool> = times
        .iter()
        .map(|t| (peak_near(x, rung, *t) - rung).abs() > 1.0)
        .collect();
    let last_off = off.iter().rposition(|o| *o).map_or(0, |i| i + 1);
    times.get(last_off).copied().unwrap_or(until)
}

fn power(x: &[f64]) -> f64 {
    x.iter().map(|s| s * s).sum::<f64>() / x.len().max(1) as f64
}

fn during(x: &[f64], from: f64, to: f64) -> &[f64] {
    &x[(from * RATE as f64) as usize..(to * RATE as f64) as usize]
}

#[test]
fn the_rule_and_the_bodies_are_the_pictures_numbers() {
    // The same numbers as `ui/test.js`.
    let bowl = ratios(BOWL);
    assert!((bowl[1] - 2.828_427).abs() < 1e-5, "{}", bowl[1]);
    assert!((bowl[2] - 5.423_261).abs() < 1e-5, "{}", bowl[2]);
    assert!(
        (ratios(BAR)[1] - 2.756_536).abs() < 1e-5,
        "{}",
        ratios(BAR)[1]
    );
    assert!(
        (ratios(BAR)[5] - 18.637_89).abs() < 1e-4,
        "{}",
        ratios(BAR)[5]
    );
    assert_eq!(ratios(DRUM)[3], 2.296);
    assert!(
        (ratios(WIRE)[3] - 4.550_372).abs() < 1e-5,
        "{}",
        ratios(WIRE)[3]
    );
    assert_eq!(harmonic(0.4), 1.0);
    assert_eq!(harmonic(5.42), 5.0);
    for (off, pull, heard) in [
        (0.42, 0.2, -0.369_324),
        (-0.42, 0.2, 0.369_324),
        (0.17, 0.2, 0.0),
        (0.3, 0.0, -0.3),
    ] {
        assert!((heard_off(off, pull) - heard).abs() < 1e-6, "{off} {pull}");
    }
    assert_eq!(caught_at(0.42, 0.2, 1.0), None);
    assert!((caught_at(-0.1, 0.4, 2.0).unwrap() - 0.5).abs() < 1e-12);
}

#[test]
fn with_no_pull_each_overtone_rings_where_the_body_puts_it() {
    let mut runner = set(&[(PULL, 0.0)]);
    let x = mono(&play(&mut runner, &struck(100), 1.5));
    for ratio in &ratios(BOWL)[1..4] {
        let heard = pitch_near(&x, ratio * HZ, 0.8);
        assert!((heard - ratio * HZ).abs() < 0.5, "{ratio}: {heard}");
    }
}

#[test]
fn under_the_full_pull_every_overtone_lands_on_its_harmonic() {
    for body in [BAR, BOWL, DRUM, WIRE] {
        let mut runner = set(&[(BODY, body as f64), (PULL, 100.0), (SETTLE, 10.0)]);
        let x = mono(&play(&mut runner, &struck(100), 1.5));
        // Whichever overtones land on a harmonic of their own, the
        // note there is the harmonic and not the body's own pitch.
        let rungs: Vec<f64> = ratios(body)[1..5].iter().map(|r| harmonic(*r)).collect();
        for (ratio, rung) in ratios(body)[1..5].iter().zip(&rungs) {
            if rungs.iter().filter(|r| *r == rung).count() > 1 || rung * HZ > 20_000.0 {
                continue;
            }
            let heard = pitch_near(&x, rung * HZ, 1.0);
            assert!(
                (heard - rung * HZ).abs() < 0.3,
                "body {body}, {ratio}: {heard}"
            );
        }
    }
}

#[test]
fn an_overtone_too_far_off_for_the_pull_beats_as_adlers_rule_says() {
    // Pull at 40% holds an overtone 0.2 of the note off its harmonic.
    let mut runner = set(&[(PULL, 40.0), (SETTLE, 10.0)]);
    let x = mono(&play(&mut runner, &struck(100), 1.5));
    let bowl = ratios(BOWL);
    // The second, 0.17 off, is caught.
    let heard = pitch_near(&x, 3.0 * HZ, 1.0);
    assert!((heard - 3.0 * HZ).abs() < 0.3, "{heard}");
    // The third, 0.42 off, is drawn nearer and never caught.
    let off = 5.0 - bowl[2];
    let want = (5.0 + heard_off(off, 0.2)) * HZ;
    let heard = pitch_near(&x, want, 1.0);
    assert!((heard - want).abs() < 1.0, "{heard} against {want}");
    assert!((heard - 5.0 * HZ).abs() > 60.0, "{heard}");
    assert!((heard - bowl[2] * HZ).abs() > 5.0, "{heard}");
}

#[test]
fn the_nearer_an_overtone_starts_the_sooner_it_is_caught() {
    let mut runner = set(&[(PULL, 100.0), (SETTLE, 2000.0), (HOLD, 0.0)]);
    let x = mono(&play(&mut runner, &struck(100), 3.5));
    let bowl = ratios(BOWL);
    let near = caught_when(&x, 3.0 * HZ, 3.0);
    let far = caught_when(&x, 5.0 * HZ, 3.0);
    assert!(near < far - 0.4, "near {near}, far {far}");
    // Each about when the rule says, the pull growing past it.
    for (rung, ratio, heard) in [(3.0, bowl[1], near), (5.0, bowl[2], far)] {
        let said = caught_at(rung - ratio, 0.5, 2.0).unwrap();
        assert!(
            (heard - said).abs() < 0.25,
            "{rung}: {heard} against {said}"
        );
    }
}

#[test]
fn a_harder_strike_holds_out_longer() {
    let when = |velocity: u8| {
        let mut runner = set(&[(PULL, 100.0), (SETTLE, 800.0), (HOLD, 100.0)]);
        let x = mono(&play(&mut runner, &struck(velocity), 4.0));
        caught_when(&x, 5.0 * HZ, 3.8)
    };
    let (soft, hard) = (when(30), when(127));
    assert!(hard > 2.0 * soft, "soft {soft}, hard {hard}");
}

#[test]
fn what_is_not_yet_caught_stands_to_the_sides_and_comes_to_the_middle() {
    let mut runner = set(&[(PULL, 100.0), (SETTLE, 1000.0), (STRAY, 100.0)]);
    let p = play(&mut runner, &struck(100), 3.0);
    let (m, s) = (mono(&p), sides(&p));
    let early = power(during(&s, 0.05, 0.3)) / power(during(&m, 0.05, 0.3));
    let late = power(during(&s, 2.5, 3.0)) / power(during(&m, 2.5, 3.0));
    assert!(early > 0.01, "early {early}");
    assert!(late < 1e-4, "late {late}");
}

#[test]
fn strays_never_touch_what_is_heard_in_mono() {
    let at = |stray: f64| {
        let mut runner = set(&[(PULL, 80.0), (STRAY, stray)]);
        let p = play(&mut runner, &struck(100), 1.0);
        (mono(&p), sides(&p))
    };
    let ((wide, wide_sides), (narrow, narrow_sides)) = (at(100.0), at(0.0));
    let most = wide
        .iter()
        .zip(&narrow)
        .map(|(a, b)| (a - b).abs())
        .fold(0.0, f64::max);
    assert!(most < 1e-6, "{most}");
    assert!(narrow_sides.iter().all(|s| *s == 0.0));
    assert!(power(&wide_sides) > 0.0);
}

#[test]
fn a_note_let_go_dies_over_release() {
    let mut runner = set(&[(RELEASE, 200.0)]);
    let notes = [(0.0, [ON, KEY, 100]), (0.5, [OFF, KEY, 0])];
    let x = mono(&play(&mut runner, &notes, 1.5));
    let held = power(during(&x, 0.4, 0.5));
    assert!(held > 1e-5, "{held}");
    assert!(power(during(&x, 1.0, 1.5)) < held * 1e-5);
}

#[test]
fn the_picture_is_told_where_each_overtone_is() {
    let bowl = ratios(BOWL);
    let mut runner = set(&[(PULL, 0.0)]);
    let free = play(&mut runner, &struck(100), 0.5);
    let off = free.meters[OFF_AT + 1] - 0.5;
    assert!((off - (bowl[1] - 3.0)).abs() < 1e-3, "{off}");
    assert!(free.meters[LOUD_AT + 1] > 0.0);
    assert!((free.meters[TOUCH] - 100.0 / 127.0).abs() < 1e-6);
    let mut runner = set(&[(PULL, 100.0), (SETTLE, 10.0)]);
    let pulled = play(&mut runner, &struck(100), 1.0);
    for k in 1..4 {
        let off = pulled.meters[OFF_AT + k] - 0.5;
        assert!(off.abs() < 1e-3, "{k}: {off}");
    }
}
