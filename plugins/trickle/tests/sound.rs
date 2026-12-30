//! What Trickle itself promises: written before the code that keeps
//! each promise.

use kit::{Param, Plugin, Runner, Transport};
use kit_dsp::faucet::kinds;
use trickle::{
    CLOSED, EDGE, EIGHTH, FELL, KEY, LOUDER, MATCH, MIX, OPEN, OUTPUT, RATE, SIXTEENTH, SWELL,
    Trickle, WATER, WEIGHT, WILDER, height_of, hold_s,
};

const HZ: f32 = 48_000.0;
const BLOCK: usize = 256;
// Loud is over the Loud of -12 dB, quiet under the Quiet of -36.
const LOUD: f32 = 0.5;
const QUIET: f32 = 0.005;

struct Played {
    left: Vec<f32>,
    meters: Vec<f64>,
}

// Short clean openings, so that each can be told from the next.
fn set(more: &[(usize, f64)]) -> Runner<Trickle> {
    let mut runner = Runner::<Trickle>::new(HZ, BLOCK);
    let plain = [
        (RATE, EIGHTH as f64),
        (OPEN, 30.0),
        (EDGE, 1.0),
        (CLOSED, -60.0),
        (WEIGHT, 0.0),
    ];
    for &(index, value) in plain.iter().chain(more) {
        let p: &Param = &Trickle::PARAMS[index];
        runner.params[index] = p.normalized(value);
    }
    runner
}

fn at_tempo(bpm: f64) -> Transport {
    Transport {
        tempo: Some(bpm),
        ..Transport::default()
    }
}

// A steady tone of `level` on the track and `key` on the sidechain,
// for `seconds` at 120 beats a minute.
fn play(runner: &mut Runner<Trickle>, level: f32, key: f32, seconds: f32) -> Played {
    let frames = (seconds * HZ) as usize;
    let tone = |at: usize, of: f32| of * (at as f32 * std::f32::consts::TAU * 220.0 / HZ).sin();
    let mut left = Vec::with_capacity(frames);
    let mut start = 0;
    while start < frames {
        let n = (frames - start).min(BLOCK);
        let mut made = vec![0.0; n];
        runner.run(
            n,
            at_tempo(120.0),
            |ch, at, into| {
                let of = if ch < 2 { level } else { key };
                for (k, x) in into.iter_mut().enumerate() {
                    *x = tone(start + at + k, of);
                }
            },
            |ch, at, from| {
                if ch == 0 {
                    made[at..at + from.len()].copy_from_slice(from)
                }
            },
            |_| {},
        );
        left.extend_from_slice(&made);
        start += n;
    }
    Played {
        left,
        meters: runner.meters().to_vec(),
    }
}

// How open the gate is at each sample, against `level`: the highest
// over the 5 ms round it, more than a period of the tone.
fn openness(x: &[f32], level: f32) -> Vec<f64> {
    let half = (0.0025 * HZ) as usize;
    (0..x.len())
        .map(|i| {
            let (from, to) = (i.saturating_sub(half), (i + half).min(x.len()));
            x[from..to].iter().fold(0.0f32, |m, s| m.max(s.abs())) as f64 / level as f64
        })
        .collect()
}

// Each opening, from where the gate passes half open on the way up to
// where it passes it on the way down: its start in seconds, its length
// in seconds and the most it opened.
fn openings(open: &[f64]) -> Vec<(f64, f64, f64)> {
    let (mut out, mut from, mut most) = (Vec::new(), None, 0.0f64);
    for (i, &o) in open.iter().enumerate() {
        match from {
            None if o > 0.5 => (from, most) = (Some(i), o),
            Some(f) if o < 0.5 => {
                out.push((f as f64 / HZ as f64, (i - f) as f64 / HZ as f64, most));
                from = None;
            }
            Some(_) => most = most.max(o),
            None => {}
        }
    }
    out
}

fn gaps(at: &[(f64, f64, f64)]) -> Vec<f64> {
    at.windows(2).map(|w| w[1].0 - w[0].0).collect()
}

fn mean(x: &[f64]) -> f64 {
    x.iter().sum::<f64>() / x.len().max(1) as f64
}

// The openings after the first two seconds, once the water has
// settled to the level.
fn settled(p: &Played, level: f32) -> Vec<(f64, f64, f64)> {
    openings(&openness(&p.left, level))
        .into_iter()
        .filter(|o| o.0 > 2.0)
        .collect()
}

#[test]
fn played_loud_the_drops_fall_evenly_on_the_rate() {
    let p = play(&mut set(&[]), LOUD, 0.0, 8.0);
    let g = gaps(&settled(&p, LOUD));
    assert!(g.len() > 20, "{} drops", g.len());
    assert_eq!(kinds(&g), 1, "{g:?}");
    assert!((mean(&g) / 0.25 - 1.0).abs() < 0.02, "{}", mean(&g));
}

#[test]
fn played_quietly_the_drops_are_not_all_alike_and_still_keep_the_rate() {
    let p = play(&mut set(&[]), QUIET, 0.0, 14.0);
    let g = gaps(&settled(&p, QUIET));
    assert!(kinds(&g) > 2, "{g:?}");
    assert!((mean(&g) / 0.25 - 1.0).abs() < 0.1, "{}", mean(&g));
}

#[test]
fn wilder_turns_it_round() {
    let wilder = [(LOUDER, WILDER as f64)];
    let loud = play(&mut set(&wilder), LOUD, 0.0, 14.0);
    assert!(kinds(&gaps(&settled(&loud, LOUD))) > 2);
    let quiet = play(&mut set(&wilder), QUIET, 0.0, 8.0);
    assert_eq!(kinds(&gaps(&settled(&quiet, QUIET))), 1);
}

#[test]
fn a_shorter_rate_drips_as_much_more_often() {
    let eighths = settled(&play(&mut set(&[]), LOUD, 0.0, 8.0), LOUD).len() as f64;
    let at = [(RATE, SIXTEENTH as f64)];
    let sixteenths = settled(&play(&mut set(&at), LOUD, 0.0, 8.0), LOUD).len() as f64;
    assert!(
        (sixteenths / eighths - 2.0).abs() < 0.1,
        "{eighths} then {sixteenths}"
    );
}

#[test]
fn a_bigger_drop_holds_the_gate_open_longer() {
    let p = play(&mut set(&[]), QUIET, 0.0, 14.0);
    let o = settled(&p, QUIET);
    let lengths: Vec<f64> = o.iter().map(|o| o.1).collect();
    let (short, long) = lengths
        .iter()
        .fold((f64::MAX, 0.0f64), |(s, l), &x| (s.min(x), l.max(x)));
    assert!(long > short * 1.3, "{short} to {long}");
    // A drop of the usual size holds it about as long as Open.
    assert!((0.01..0.09).contains(&mean(&lengths)), "{}", mean(&lengths));
}

#[test]
fn with_no_weight_every_drop_opens_as_far_and_with_weight_a_bigger_one_further() {
    let flat = settled(&play(&mut set(&[]), QUIET, 0.0, 14.0), QUIET);
    let most = flat.iter().map(|o| o.2).fold(0.0f64, f64::max);
    let least = flat.iter().map(|o| o.2).fold(f64::MAX, f64::min);
    assert!(most / least < 1.03, "{least} to {most}");

    let weighed = settled(&play(&mut set(&[(WEIGHT, 100.0)]), QUIET, 0.0, 14.0), QUIET);
    // The longest openings are the biggest drops, and open furthest.
    let mut by_length = weighed.clone();
    by_length.sort_by(|a, b| a.1.total_cmp(&b.1));
    let (short, long) = (by_length[0], by_length[by_length.len() - 1]);
    assert!(long.2 > short.2 * 1.3, "{short:?} against {long:?}");
}

#[test]
fn closed_lets_that_much_through_between_drops() {
    let p = play(&mut set(&[(CLOSED, -20.0)]), LOUD, 0.0, 6.0);
    let open = openness(&p.left, LOUD);
    let least = open[(2.0 * HZ) as usize..]
        .iter()
        .fold(f64::MAX, |m, &o| m.min(o));
    assert!((least / 0.1 - 1.0).abs() < 0.05, "{least}");
    let shut = play(&mut set(&[]), LOUD, 0.0, 6.0);
    let least = openness(&shut.left, LOUD)[(2.0 * HZ) as usize..]
        .iter()
        .fold(f64::MAX, |m, &o| m.min(o));
    assert!(least < 1e-4, "{least}");
}

#[test]
fn dry_is_the_sound_as_it_came() {
    let p = play(&mut set(&[(MIX, 0.0), (OUTPUT, 0.0)]), LOUD, 0.0, 1.0);
    // From half a second, once the Mix has eased from where it started.
    let worst = p
        .left
        .iter()
        .enumerate()
        .skip(HZ as usize / 2)
        .map(|(i, o)| (o - LOUD * (i as f32 * std::f32::consts::TAU * 220.0 / HZ).sin()).abs())
        .fold(0.0f32, f32::max);
    assert!(worst < 1e-4, "{worst}");
}

#[test]
fn another_track_can_be_the_water() {
    // The track quiet, the sidechain loud: with the sidechain on, the
    // tap runs as if played loud.
    let p = play(&mut set(&[(KEY, 1.0)]), QUIET, LOUD, 8.0);
    assert_eq!(kinds(&gaps(&settled(&p, QUIET))), 1);
    // Off, the sidechain is not heard by the tap at all.
    let off = play(&mut set(&[]), QUIET, LOUD, 14.0);
    assert!(kinds(&gaps(&settled(&off, QUIET))) > 2);
}

#[test]
fn matched_it_goes_out_as_loud_as_it_came_in() {
    let p = play(&mut set(&[(MATCH, 1.0), (OUTPUT, 0.0)]), LOUD, 0.0, 8.0);
    let tail = &p.left[(5.0 * HZ) as usize..];
    let rms = (tail.iter().map(|s| (s * s) as f64).sum::<f64>() / tail.len() as f64).sqrt();
    let came = LOUD as f64 / 2f64.sqrt();
    assert!((rms / came - 1.0).abs() < 0.12, "{rms} for {came}");
}

#[test]
fn the_meters_say_how_much_water_runs_and_how_the_drop_hangs() {
    let loud = play(&mut set(&[]), LOUD, 0.0, 3.0);
    assert!(loud.meters[WATER] > 0.95, "{}", loud.meters[WATER]);
    let quiet = play(&mut set(&[]), QUIET, 0.0, 3.0);
    assert!(quiet.meters[WATER] < 0.05, "{}", quiet.meters[WATER]);
    for p in [&loud, &quiet] {
        assert!((0.0..=1.0).contains(&p.meters[SWELL]));
        assert!(p.meters[FELL] > 0.0 && p.meters[FELL] <= 1.0);
    }
}

#[test]
fn the_page_works_the_openings_out_to_the_same_numbers() {
    // The same numbers are in ui/test.js: change one and change the
    // other.
    let heights = [
        (0.25, 0.5, 0.5),
        (3.0, 1.0, 2.0),
        (0.1, 1.0, 0.25),
        (2.0, 0.0, 1.0),
    ];
    for (size, weight, want) in heights {
        let got = height_of(size, weight);
        assert!((got - want).abs() < 1e-6, "{size} at {weight}: {got}");
    }
    let holds = [(60.0, 0.5, 0.03), (485.0, 5.0, 1.94), (60.0, 0.1, 0.015)];
    for (open, size, want) in holds {
        let got = hold_s(open, size);
        assert!((got - want).abs() < 1e-9, "{open} ms, {size}: {got}");
    }
}

#[test]
fn nothing_opens_until_the_tap_has_heard_how_loud_it_is() {
    let p = play(&mut set(&[]), LOUD, 0.0, 0.5);
    // Openness looks 2.5 ms either side, so it is read that early.
    let first = openings(&openness(&p.left, LOUD))[0].0 + 0.0025;
    assert!((0.009..0.02).contains(&first), "{first}");
}

// `DAP_MEASURE=1 cargo test -p trickle what_it_costs -- --ignored
// --nocapture`: the share of a core it takes, at the rates and blocks
// a host may ask for, playing the quiet tone, which drips the most
// unevenly.
#[test]
#[ignore]
fn what_it_costs() {
    if std::env::var_os("DAP_MEASURE").is_none() {
        return;
    }
    for (rate, block) in [
        (48_000.0f32, 512usize),
        (48_000.0, 16),
        (96_000.0, 16),
        (192_000.0, 64),
    ] {
        let mut runner = Runner::<Trickle>::new(rate, block);
        let seconds = 10.0;
        let n = (seconds * rate) as usize;
        let input: Vec<f32> = (0..n)
            .map(|i| QUIET * (i as f32 * std::f32::consts::TAU * 220.0 / rate).sin())
            .collect();
        let started = std::time::Instant::now();
        runner.render(&[input.clone(), input], n, block);
        let took = started.elapsed().as_secs_f64();
        println!(
            "{rate} Hz, blocks of {block}: {:.2}% of a core",
            100.0 * took / seconds as f64
        );
    }
}
