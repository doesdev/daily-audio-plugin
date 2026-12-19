//! What Slow Clap promises: written before the code that keeps each
//! promise. Most of these clap once, a single sample, and look at
//! when and how loud it comes back.

use kit::{Param, Plugin, Runner, Transport};
use kit_test::signals;
use slow_clap::{
    BEAT, CAMPS, FALL, FIRST, GATHER, LEAD, LONGEST_S, MATCH, MIX, MOST_ROUNDS, OUTPUT, PACE, PULL,
    REPEATS, Rule, SCATTER, SYNC, SlowClap, TONE, VOICES, WIDTH, beat_ms, crowd, places, share,
};

const RATE: f32 = 48_000.0;
// The beat these tests clap to, in samples.
const BEAT_AT: usize = 19_200;

fn with(settings: &[(usize, f64)]) -> Runner<SlowClap> {
    let mut runner = Runner::<SlowClap>::new(RATE, 256);
    // Plain for a test: every round as loud, as bright and as wide.
    let plain = [
        (FIRST, 0.0),
        (FALL, 0.0),
        (TONE, 20_000.0),
        (WIDTH, 0.0),
        (BEAT, 400.0),
    ];
    for &(index, value) in plain.iter().chain(settings) {
        let p: &Param = &SlowClap::PARAMS[index];
        runner.params[index] = p.normalized(value);
    }
    runner
}

// What was added to `input`, on both sides. Nothing in it is late.
fn added(runner: &mut Runner<SlowClap>, input: &[f32]) -> [Vec<f32>; 2] {
    let out = runner.render(&[input.to_vec(), input.to_vec()], input.len(), 256);
    std::array::from_fn(|ch| out[ch].iter().zip(input).map(|(o, i)| o - i).collect())
}

// One clap at the very start, and `beats` beats of quiet after it.
fn clap(beats: usize) -> Vec<f32> {
    let mut x = vec![0.0; beats * BEAT_AT];
    x[0] = 0.5;
    x
}

// When each clap comes back, in beats, and how loud it is.
fn claps(x: &[f32]) -> Vec<(f64, f32)> {
    x.iter()
        .enumerate()
        .filter(|(_, s)| s.abs() > 1e-4)
        .map(|(i, s)| (i as f64 / BEAT_AT as f64, *s / 0.5))
        .collect()
}

// How late each clap of round `round` (from 1) is, in beats.
fn round(all: &[(f64, f32)], round: usize) -> Vec<f64> {
    all.iter()
        .map(|(at, _)| at - round as f64)
        .filter(|off| off.abs() < 0.5)
        .collect()
}

fn wide(off: &[f64]) -> f64 {
    let top = off.iter().copied().fold(f64::MIN, f64::max);
    top - off.iter().copied().fold(f64::MAX, f64::min)
}

fn rms(x: &[f32]) -> f32 {
    (x.iter().map(|s| s * s).sum::<f32>() / x.len().max(1) as f32).sqrt()
}

#[test]
fn a_clatter_falls_into_step_on_the_beat() {
    let [left, right] = added(&mut with(&[(PACE, 0.0), (REPEATS, 12.0)]), &clap(14));
    let all = claps(&left);
    let spreads: Vec<f64> = (1..=12).map(|k| wide(&round(&all, k))).collect();
    assert_eq!(round(&all, 1).len(), 8, "a clap a voice: {all:?}");
    assert!(spreads[0] > 0.5, "they start apart: {spreads:?}");
    // Under 12 ms by the last round at its defaults, and 2 by the
    // last there can be.
    assert!(spreads[7] < 0.03, "a flam: {spreads:?}");
    assert!(spreads[11] < 0.005, "then one: {spreads:?}");
    assert!(
        spreads.windows(2).all(|w| w[1] < w[0]),
        "closer each round: {spreads:?}"
    );
    assert!(round(&all, 12).iter().all(|off| off.abs() < 0.005));
    assert!(all.iter().all(|(at, _)| *at < 12.5), "a thirteenth round");
    assert_eq!(left, right, "with no width the two sides are the same");
}

#[test]
fn with_no_pull_they_stay_as_far_out_of_step_as_they_began() {
    let [left, _] = added(&mut with(&[(PULL, 0.0), (PACE, 0.0)]), &clap(10));
    let all = claps(&left);
    let first = round(&all, 1);
    assert_eq!(first.len(), 8, "a clap a voice");
    for k in 2..=8 {
        let now = round(&all, k);
        assert_eq!(now.len(), first.len(), "round {k}");
        for (a, b) in now.iter().zip(&first) {
            assert!((a - b).abs() < 1e-3, "round {k}: {now:?} for {first:?}");
        }
    }
}

#[test]
fn pulled_the_other_way_a_crowd_in_step_falls_out_of_it() {
    let settings = [
        (SCATTER, 8.0),
        (PULL, -80.0),
        (LEAD, 0.0),
        (PACE, 0.0),
        (REPEATS, 10.0),
    ];
    let [left, _] = added(&mut with(&settings), &clap(12));
    let all = claps(&left);
    let (first, last) = (wide(&round(&all, 1)), wide(&round(&all, 9)));
    assert!(first < 0.09, "{first}");
    assert!(last > 0.4, "{first} then {last}");
}

#[test]
fn whether_they_agree_is_pull_against_how_unlike_their_paces_are() {
    let end = |pull: f64, pace: f64| {
        let rule = Rule {
            voices: 8,
            rounds: 12,
            scatter: 0.7,
            pull,
            pace,
            lead: 0.2,
            camps: 1,
        };
        crowd(&rule).step[MOST_ROUNDS - 1]
    };
    assert!(end(0.5, 0.02) > 0.97, "{}", end(0.5, 0.02));
    assert!(end(0.1, 0.08) < 0.6, "{}", end(0.1, 0.08));
    assert!(end(1.0, 0.08) > 0.9, "{}", end(1.0, 0.08));
}

#[test]
fn camps_stand_evenly_round_the_beat_with_one_of_them_on_it() {
    for camps in 1..=4usize {
        let settings = [
            (CAMPS, (camps - 1) as f64),
            (VOICES, 12.0),
            (SCATTER, 100.0),
            (PULL, 100.0),
            (PACE, 0.0),
            (LEAD, 30.0),
            (REPEATS, 12.0),
        ];
        let [left, _] = added(&mut with(&settings), &clap(14));
        let last: Vec<f64> = claps(&left)
            .iter()
            .map(|(at, _)| at - 11.0)
            .filter(|off| (-0.02..0.98).contains(off))
            .collect();
        let mut filled = vec![0; camps];
        for off in &last {
            let place = off * camps as f64;
            assert!(
                (place - place.round()).abs() < 0.1,
                "{camps} camps: {last:?}"
            );
            filled[place.round() as usize % camps] += 1;
        }
        assert!(filled.iter().all(|n| *n > 0), "{camps} camps: {filled:?}");
    }
}

#[test]
fn lead_brings_them_to_the_beat_and_without_it_they_find_their_own() {
    let of = |lead: f64, camps: usize| {
        let rule = Rule {
            voices: 8,
            rounds: 12,
            scatter: 1.0,
            pull: 1.0,
            pace: 0.0,
            lead,
            camps,
        };
        crowd(&rule).off[MOST_ROUNDS - 1]
    };
    // How far the nearest of any camp's places is from the beat's.
    let out = |off: &[f64]| {
        off[..8]
            .iter()
            .map(|x| (x * 4.0 - (x * 4.0).round()).abs())
            .fold(0.0f64, f64::max)
    };
    assert!(out(&of(1.0, 4)) < 0.01, "led: {:?}", of(1.0, 4));
    assert!(out(&of(0.0, 4)) > 0.05, "on their own: {:?}", of(0.0, 4));
}

#[test]
fn a_clap_is_the_sound_itself() {
    // Nothing apart and nothing unlike: every voice on the beat.
    let mut runner = with(&[(SCATTER, 0.0), (PACE, 0.0), (REPEATS, 1.0)]);
    let mut input = signals::sung(RATE);
    input.truncate(BEAT_AT);
    input.resize(BEAT_AT * 2, 0.0);
    let [left, _] = added(&mut runner, &input);
    let worst = left[BEAT_AT..]
        .iter()
        .zip(&input)
        .map(|(a, b)| (a - b).abs())
        .fold(0.0f32, f32::max);
    assert!(worst < 1e-4, "off by up to {worst}");
    assert!(rms(&left[..BEAT_AT]) < 1e-6, "it answered early");
}

#[test]
fn a_round_is_about_as_loud_scattered_as_in_step() {
    // The two ends of it: a hiss, whose claps never quite add up as
    // one, and a low note, whose claps do from some way apart.
    let hiss = signals::white(RATE, 0.02);
    let low: Vec<f32> = signals::sine(RATE, 0.1, 110.0, 0.3)
        .iter()
        .enumerate()
        .map(|(i, s)| s * (std::f32::consts::PI * i as f32 / 4800.0).sin())
        .collect();
    for (name, mut input) in [("hiss", hiss), ("low", low)] {
        let power: f32 = input.iter().map(|s| s * s).sum();
        input.resize(BEAT_AT * 10, 0.0);
        let [left, _] = added(&mut with(&[(PACE, 0.0), (SCATTER, 60.0)]), &input);
        let each: Vec<f32> = (1..=8)
            .map(|k| {
                let span = &left[k * BEAT_AT - BEAT_AT / 2..k * BEAT_AT + BEAT_AT / 2];
                10.0 * (span.iter().map(|s| s * s).sum::<f32>() / power).log10()
            })
            .collect();
        // On the way a low note's claps also cancel, as any two copies
        // of one pitch do, so only how loud it may get is held for it.
        assert!(each.iter().all(|db| *db < 5.0), "{name}: {each:?}");
        assert!(
            name == "low" || each.iter().all(|db| *db > -5.0),
            "{each:?}"
        );
    }
    // And exactly so at either end.
    assert!((share(&[0.0; 8], 400.0) - 1.0 / 8.0).abs() < 1e-9);
    let apart: Vec<f64> = (0..8).map(|v| v as f64 * 0.1).collect();
    assert!((share(&apart, 1000.0) - 1.0 / 8f64.sqrt()).abs() < 1e-6);
}

#[test]
fn first_and_fall_say_how_loud_each_round_is() {
    let settings = [(SCATTER, 0.0), (PACE, 0.0), (FIRST, -6.0), (FALL, -3.0)];
    let [left, _] = added(&mut with(&settings), &clap(10));
    let all = claps(&left);
    assert_eq!(all.len(), 8, "{all:?}");
    for (k, (at, loud)) in all.iter().enumerate() {
        let want = -6.0 - 3.0 * k as f32;
        let db = 20.0 * loud.log10();
        assert!((at - (k + 1) as f64).abs() < 1e-6, "{all:?}");
        assert!((db - want).abs() < 0.1, "round {k}: {db} for {want}");
    }
}

#[test]
fn each_round_is_duller_than_the_last() {
    let mut input = signals::white(RATE, 0.1);
    input.resize(BEAT_AT * 6, 0.0);
    let settings = [(SCATTER, 0.0), (PACE, 0.0), (TONE, 4000.0), (REPEATS, 4.0)];
    let [left, _] = added(&mut with(&settings), &input);
    // How much of it is in the steps from sample to sample: its top.
    let top = |x: &[f32]| {
        let steps: Vec<f32> = x.windows(2).map(|w| w[1] - w[0]).collect();
        rms(&steps) / rms(x)
    };
    let tops: Vec<f32> = (1..=4)
        .map(|k| top(&left[k * BEAT_AT..k * BEAT_AT + 4800]))
        .collect();
    assert!(tops.windows(2).all(|w| w[1] < w[0] * 0.9), "{tops:?}");
}

#[test]
fn the_voices_come_in_to_the_middle_as_they_fall_into_step() {
    let sides = |gather: f64| -> Vec<f64> {
        let settings = [(WIDTH, 100.0), (GATHER, gather), (PACE, 0.0)];
        let [left, right] = added(&mut with(&settings), &clap(10));
        (1..=8)
            .map(|k| {
                let at = k * BEAT_AT - BEAT_AT / 2..k * BEAT_AT + BEAT_AT / 2;
                let (mut apart, mut whole) = (0.0f64, 0.0f64);
                for (l, r) in left[at.clone()].iter().zip(&right[at]) {
                    apart += (l - r).abs() as f64;
                    whole += (l + r).abs() as f64;
                }
                apart / whole
            })
            .collect()
    };
    let (come, stay) = (sides(100.0), sides(0.0));
    assert!(come[0] > 0.2 && come[7] < 0.01, "{come:?}");
    assert!((stay[0] - stay[6]).abs() < 0.05, "{stay:?}");
    // The crowd as a whole leans neither way.
    for voices in 2..=12 {
        let lean: f64 = places(voices).iter().sum();
        assert!(lean.abs() < 0.3, "{voices} voices lean {lean}");
    }
}

#[test]
fn a_moved_setting_is_crossed_to_with_no_click_and_no_bend() {
    let hz = 220.0;
    let input = signals::sine(RATE, 6.0, hz, 0.2);
    let step = |x: &[f32]| {
        x.windows(2)
            .map(|w| (w[1] - w[0]).abs())
            .fold(0.0f32, f32::max)
    };
    let mut runner = with(&[]);
    let first = runner.render(&[input.clone(), input.clone()], input.len(), 256);
    let still = step(&first[0][BEAT_AT * 9..]);
    for (index, value) in [(BEAT, 251.0), (SCATTER, 20.0), (VOICES, 5.0), (CAMPS, 2.0)] {
        runner.params[index] = SlowClap::PARAMS[index].normalized(value);
        let out = runner.render(&[input.clone(), input.clone()], input.len() / 8, 256);
        // A tone stays that tone: no step steeper than claps of it
        // all landing together could make.
        let most = 0.2 * std::f32::consts::TAU * hz / RATE * (1.0 + 8.0 * 3.5);
        assert!(step(&out[0]) < most.max(still * 2.0), "{}", step(&out[0]));
    }
}

#[test]
fn the_beat_can_be_a_note_of_the_hosts_tempo() {
    let cases = [
        (0, Some(120.0), 400.0),
        (1, Some(120.0), 125.0),
        (2, Some(120.0), 250.0),
        (3, Some(120.0), 375.0),
        (4, Some(120.0), 500.0),
        (5, Some(120.0), 750.0),
        (6, Some(120.0), 1000.0),
        (6, Some(20.0), 2000.0),
        (4, None, 400.0),
        (4, Some(0.0), 400.0),
        (4, Some(f64::NAN), 400.0),
    ];
    for (sync, tempo, want) in cases {
        let got = beat_ms(sync, 400.0, tempo);
        assert!((got - want).abs() < 1e-9, "{sync} at {tempo:?}: {got}");
    }
    // And the sound lands there.
    let mut runner = with(&[(SYNC, 2.0), (SCATTER, 0.0), (PACE, 0.0), (REPEATS, 1.0)]);
    let transport = Transport {
        tempo: Some(120.0),
        ..Transport::default()
    };
    let mut out = vec![0.0f32; 24_000];
    runner.run(
        24_000,
        transport,
        |_, start, into| {
            into.fill(0.0);
            if start == 0 {
                into[0] = 0.5;
            }
        },
        |ch, start, from| {
            if ch == 0 {
                out[start..start + from.len()].copy_from_slice(from);
            }
        },
        |_| {},
    );
    let at: Vec<usize> = (1..out.len()).filter(|i| out[*i].abs() > 1e-4).collect();
    assert_eq!(at, [12_000]);
}

#[test]
fn what_was_played_before_a_reset_is_not_heard_after_it() {
    let mut runner = with(&[]);
    let input = signals::white(RATE, 2.0);
    added(&mut runner, &input);
    runner.reset();
    let [left, right] = added(&mut runner, &vec![0.0; BEAT_AT * 10]);
    assert!(left.iter().chain(&right).all(|s| *s == 0.0));
}

#[test]
fn no_clap_is_ever_further_back_than_is_kept() {
    let mut furthest = 0.0f64;
    for voices in [2, 5, 12] {
        for pull in [-1.0, 0.0, 1.0] {
            for lead in [0.0, 1.0] {
                for camps in 1..=4 {
                    let made = crowd(&Rule {
                        voices,
                        rounds: 12,
                        scatter: 1.0,
                        pull,
                        pace: 0.08,
                        lead,
                        camps,
                    });
                    let mut last = [0.0f64; 12];
                    for (k, off) in made.off.iter().enumerate() {
                        for (v, off) in off[..voices].iter().enumerate() {
                            let at = (k + 1) as f64 + off;
                            assert!(at > last[v] + 0.3, "round {k} comes too soon");
                            last[v] = at;
                            furthest = furthest.max(at);
                        }
                    }
                }
            }
        }
    }
    assert!(furthest * 2.0 < LONGEST_S, "{furthest} beats");
}

// The page works the crowd out too: ui/test.js has the same numbers.
#[test]
fn the_crowd_is_where_the_page_draws_it() {
    let made = crowd(&Rule {
        voices: 5,
        rounds: 12,
        scatter: 0.7,
        pull: 0.5,
        pace: 0.02,
        lead: 0.2,
        camps: 2,
    });
    for v in 0..5 {
        assert!(
            (made.off[0][v] - PAGE_FIRST[v]).abs() < 1e-6,
            "{:?}",
            made.off[0]
        );
        assert!(
            (made.off[7][v] - PAGE_LAST[v]).abs() < 1e-6,
            "{:?}",
            made.off[7]
        );
    }
    assert!((made.step[7] - PAGE_STEP).abs() < 1e-6, "{}", made.step[7]);
    assert!((places(5)[0] - PAGE_PLACE).abs() < 1e-6, "{}", places(5)[0]);
}

const PAGE_FIRST: [f64; 5] = [0.114_752_4, -0.152_623_8, 0.28, 0.012_623_8, -0.254_752_4];
const PAGE_LAST: [f64; 5] = [
    0.245_045_4,
    -0.146_5,
    0.277_161_2,
    -0.155_414_3,
    -0.146_402_7,
];
const PAGE_STEP: f64 = 0.845_805_9;
const PAGE_PLACE: f64 = 0.120_638_8;

#[test]
fn dry_is_the_sound_itself() {
    let input = signals::sung(RATE);
    let mut runner = with(&[(MIX, 0.0)]);
    let lead = vec![vec![0.0; RATE as usize / 2]];
    runner.render(&lead, lead[0].len(), 256);
    let [left, _] = added(&mut runner, &input);
    assert!(left.iter().all(|s| s.abs() < 1e-4));
}

#[test]
fn matched_it_goes_out_as_loud_as_it_came_in() {
    let hiss = signals::white(RATE, 10.0);
    let last = |x: &[f32]| rms(&x[x.len() - RATE as usize * 2..]);
    let level = |matched: f64, output: f64| {
        let settings = [(MATCH, matched), (OUTPUT, output)];
        let out = with(&settings).render(&[hiss.clone(), hiss.clone()], hiss.len(), 256);
        last(&out[0]) / last(&hiss)
    };
    assert!(level(0.0, 0.0) > 2.0, "eight rounds over it are louder");
    assert!((level(1.0, 0.0) - 1.0).abs() < 0.05, "{}", level(1.0, 0.0));
    assert!(
        (level(1.0, -6.0) - 0.501).abs() < 0.03,
        "Output is after it"
    );
}
