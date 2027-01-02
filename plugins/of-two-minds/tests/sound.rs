//! What Of Two Minds promises: written before the code that keeps each
//! promise. The crowds are held to it by their rule a beat at a time,
//! and the sound by clicks, one a beat, and where they come back.

use kit::{Param, Plugin, Runner};
use kit_test::signals;
use of_two_minds::{
    ACROSS, AGREED, BEAT, FALL, FIRST, LAG, LEFT, MATCH, MIX, MOST_A_SIDE, Minds, OUTPUT,
    OfTwoMinds, PLACES, PULL, REPEATS, RIGHT, Rule, SPREAD, SYNC, TONE, VOICES, WIDTH, beat_ms,
};

const RATE: f32 = 48_000.0;
// The beat these tests clap to, in samples: 400 ms.
const BEAT_AT: usize = 19_200;

const AT_DEFAULTS: Rule = Rule {
    voices: 6,
    pull: 1.0,
    across: 0.6,
    lag_deg: 88.0,
};

fn with(settings: &[(usize, f64)]) -> Runner<OfTwoMinds> {
    let mut runner = Runner::<OfTwoMinds>::new(RATE, 256);
    // Plain for a test: one round, as loud and as bright as the sound.
    let plain = [
        (FIRST, 0.0),
        (FALL, 0.0),
        (TONE, 20_000.0),
        (REPEATS, 1.0),
        (BEAT, 400.0),
    ];
    for &(index, value) in plain.iter().chain(settings) {
        let p: &Param = &OfTwoMinds::PARAMS[index];
        runner.params[index] = p.normalized(value);
    }
    runner
}

// What was added to `input`, on both sides. Nothing in it is late.
fn added(runner: &mut Runner<OfTwoMinds>, input: &[f32]) -> [Vec<f32>; 2] {
    let out = runner.render(&[input.to_vec(), input.to_vec()], input.len(), 256);
    std::array::from_fn(|ch| out[ch].iter().zip(input).map(|(o, i)| o - i).collect())
}

// How agreed each crowd is at every beat from the start, for `beats`.
fn agreeing(rule: &Rule, beats: usize) -> Vec<[f64; 2]> {
    let mut minds = Minds::new(rule.voices);
    (0..beats)
        .map(|_| {
            minds.step(rule);
            minds.agreed()
        })
        .collect()
}

fn least(all: &[[f64; 2]], side: usize) -> f64 {
    all.iter().map(|a| a[side]).fold(f64::MAX, f64::min)
}

fn most(all: &[[f64; 2]], side: usize) -> f64 {
    all.iter().map(|a| a[side]).fold(f64::MIN, f64::max)
}

fn rms(x: &[f32]) -> f32 {
    (x.iter().map(|s| s * s).sum::<f32>() / x.len().max(1) as f32).sqrt()
}

#[test]
fn from_one_start_one_side_comes_into_step_and_the_other_never_does() {
    let late = &agreeing(&AT_DEFAULTS, 300)[100..];
    let (held, loose) = match least(late, RIGHT) > least(late, LEFT) {
        true => (RIGHT, LEFT),
        false => (LEFT, RIGHT),
    };
    assert!(least(late, held) > 0.99, "{}", least(late, held));
    assert!(most(late, loose) < 0.9, "{}", most(late, loose));
    let mean = late.iter().map(|a| a[loose]).sum::<f64>() / late.len() as f64;
    assert!(mean < 0.6, "the loose side agrees {mean} on average");
}

#[test]
fn the_side_that_is_out_of_step_swells_towards_agreeing_and_falls_apart() {
    let late = &agreeing(&AT_DEFAULTS, 300)[100..];
    let loose = if least(late, LEFT) < least(late, RIGHT) {
        LEFT
    } else {
        RIGHT
    };
    // It breathes: far apart and nearly together, over and over.
    let swells = late
        .windows(2)
        .filter(|w| w[0][loose] < 0.3 && w[1][loose] >= 0.3)
        .count();
    assert!(most(late, loose) > 0.45 && least(late, loose) < 0.2);
    assert!(swells >= 5, "it swelled {swells} times in 200 beats");
}

#[test]
fn heard_as_hard_as_their_own_the_two_are_one_crowd_in_step() {
    let late = &agreeing(
        &Rule {
            across: 1.0,
            ..AT_DEFAULTS
        },
        300,
    )[200..];
    assert!(least(late, LEFT) > 0.99 && least(late, RIGHT) > 0.99);
}

#[test]
fn hearing_only_their_own_each_crowd_comes_into_step_by_itself() {
    let late = &agreeing(
        &Rule {
            across: 0.0,
            ..AT_DEFAULTS
        },
        300,
    )[200..];
    assert!(least(late, LEFT) > 0.99 && least(late, RIGHT) > 0.99);
}

#[test]
fn hearing_each_other_on_time_neither_is_left_out_of_step() {
    let late = &agreeing(
        &Rule {
            lag_deg: 0.0,
            ..AT_DEFAULTS
        },
        200,
    )[100..];
    assert!(least(late, LEFT) > 0.99 && least(late, RIGHT) > 0.99);
}

#[test]
fn with_no_pull_nobody_moves() {
    let rule = Rule {
        pull: 0.0,
        ..AT_DEFAULTS
    };
    let mut minds = Minds::new(6);
    let was = minds;
    for _ in 0..50 {
        minds.step(&rule);
    }
    for side in [LEFT, RIGHT] {
        for v in 0..6 {
            assert_eq!(minds.placed(side, v), was.placed(side, v));
        }
    }
}

#[test]
fn the_two_crowds_begin_alike_in_number_and_apart_in_place() {
    let minds = Minds::new(6);
    let [left, right] = minds.agreed();
    assert!(left > right + 0.3, "{left} and {right}");
    assert!(right < 0.2, "{right}");
}

#[test]
fn the_crowds_as_a_whole_stay_on_the_beat() {
    // A crowd in step would drift round the beat as it is pulled late;
    // the two are held so that where they agree is on it.
    let mut minds = Minds::new(6);
    for _ in 0..300 {
        minds.step(&AT_DEFAULTS);
    }
    let held = if minds.agreed()[RIGHT] > minds.agreed()[LEFT] {
        RIGHT
    } else {
        LEFT
    };
    for v in 0..6 {
        assert!(
            minds.placed(held, v).abs() < 0.05,
            "{}",
            minds.placed(held, v)
        );
    }
}

// A click a beat, played for `beats`, and where what comes back of
// each beat's click lands on each side: how far apart, in ms, the
// first and last sample over a tenth of the loudest are.
fn clatter(settings: &[(usize, f64)], beats: usize) -> Vec<[f64; 2]> {
    let mut x = vec![0.0f32; beats * BEAT_AT];
    for b in 0..beats {
        x[b * BEAT_AT] = 0.5;
    }
    let mut runner = with(settings);
    let out = added(&mut runner, &x);
    (1..beats)
        .map(|b| {
            std::array::from_fn(|ch| {
                let from = b * BEAT_AT - BEAT_AT / 2;
                let got = &out[ch][from..from + BEAT_AT];
                let top = got.iter().fold(0.0f32, |m, s| s.abs().max(m));
                let over: Vec<usize> = (0..got.len())
                    .filter(|&i| got[i].abs() > 0.1 * top)
                    .collect();
                match over.as_slice() {
                    [] => 0.0,
                    [first, .., last] => (last - first) as f64 / RATE as f64 * 1000.0,
                    [_] => 0.0,
                }
            })
        })
        .collect()
}

#[test]
fn one_side_claps_back_as_one_and_the_other_as_a_clatter() {
    let beats = clatter(&[], 160);
    let late = &beats[120..];
    let widest = |ch: usize| late.iter().map(|b| b[ch]).fold(0.0, f64::max);
    let (tight, loose) = match widest(0) < widest(1) {
        true => (0, 1),
        false => (1, 0),
    };
    assert!(
        widest(tight) < 2.0,
        "the side in step spreads {} ms",
        widest(tight)
    );
    assert!(
        widest(loose) > 40.0,
        "the side out of step spreads {} ms",
        widest(loose)
    );
}

#[test]
fn a_clap_is_the_sound_itself_as_far_back_as_its_voice_is() {
    // With no pull the crowds stay as they began, so each clap is where
    // the rule says it starts, on its side alone.
    let x = signals::white(RATE, 2.0);
    let mut runner = with(&[(PULL, 0.0), (WIDTH, 100.0), (SPREAD, 50.0)]);
    let [left, right] = added(&mut runner, &x);
    let minds = Minds::new(6);
    for (ch, got) in [(LEFT, &left), (RIGHT, &right)] {
        let off: Vec<f64> = (0..6).map(|v| 0.5 * minds.placed(ch, v)).collect();
        let share = kit_dsp::tap_share(&off, 400.0);
        for i in (BEAT_AT * 2..x.len()).step_by(997) {
            let want: f64 = off
                .iter()
                .map(|o| {
                    let back = ((1.0 + o) * 0.4 * RATE as f64).round() as usize;
                    x[i - back] as f64 * share * std::f64::consts::SQRT_2
                })
                .sum();
            assert!(
                (got[i] as f64 - want).abs() < 1e-5,
                "{ch} at {i}: {} {want}",
                got[i]
            );
        }
    }
}

#[test]
fn with_no_width_both_crowds_are_heard_alike_on_both_sides() {
    let x = signals::white(RATE, 3.0);
    let [left, right] = added(&mut with(&[(WIDTH, 0.0)]), &x);
    assert!(left.iter().zip(&right).all(|(l, r)| (l - r).abs() < 1e-6));
    assert!(rms(&left) > 0.1);
}

#[test]
fn the_crowds_take_a_step_a_beat_of_the_hosts_tempo() {
    assert_eq!(beat_ms(4, 400.0, Some(120.0)), 500.0);
    assert_eq!(beat_ms(0, 400.0, Some(120.0)), 400.0);
    assert_eq!(beat_ms(2, 400.0, None), 400.0);
    // Stepped by the plugin, the crowds are where the rule has them
    // after as many beats as have gone by.
    let mut runner = with(&[(SYNC, 0.0), (BEAT, 250.0)]);
    let quiet = vec![0.0f32; RATE as usize * 10];
    runner.render(&[quiet.clone(), quiet], RATE as usize * 10, 256);
    // A step each time a whole beat has gone by, the first a beat in:
    // 39 in ten seconds.
    let mut minds = Minds::new(6);
    for _ in 0..39 {
        minds.step(&AT_DEFAULTS);
    }
    let meters = runner.meters();
    for side in [LEFT, RIGHT] {
        assert!((meters[AGREED[side]] - minds.agreed()[side]).abs() < 1e-6);
        for v in 0..6 {
            let at = meters[PLACES + side * MOST_A_SIDE + v];
            assert!(
                (at - (minds.placed(side, v) + 0.5)).abs() < 1e-6,
                "{side} {v}"
            );
        }
    }
}

#[test]
fn a_reset_begins_the_crowds_again() {
    let x = signals::white(RATE, 6.0);
    let mut runner = with(&[]);
    let first = runner.render(&[x.clone(), x.clone()], x.len(), 256);
    runner.reset();
    let again = runner.render(&[x.clone(), x.clone()], x.len(), 256);
    assert_eq!(first, again);
}

#[test]
fn fewer_voices_are_crowds_of_their_own_that_still_part() {
    let late = &agreeing(
        &Rule {
            voices: 4,
            ..AT_DEFAULTS
        },
        300,
    )[100..];
    let gap = (least(late, LEFT) - least(late, RIGHT)).abs();
    assert!(gap > 0.5, "four a side part by {gap}");
    let minds = Minds::new(4);
    assert_eq!(minds.voices(), 4);
    let _ = VOICES;
}

#[test]
fn across_and_lag_say_how_hard_and_how_late_the_others_are_heard() {
    // Across and Lag are settings the plugin reads as the rule does.
    let mut runner = with(&[(ACROSS, 100.0), (LAG, 0.0), (BEAT, 100.0)]);
    let quiet = vec![0.0f32; RATE as usize * 20];
    runner.render(&[quiet.clone(), quiet], RATE as usize * 20, 256);
    let meters = runner.meters();
    assert!(meters[AGREED[LEFT]] > 0.99 && meters[AGREED[RIGHT]] > 0.99);
}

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
        let settings = [(MATCH, matched), (OUTPUT, output), (REPEATS, 4.0)];
        let out = with(&settings).render(&[hiss.clone(), hiss.clone()], hiss.len(), 256);
        last(&out[0]) / last(&hiss)
    };
    assert!(level(0.0, 0.0) > 1.5, "four rounds over it are louder");
    assert!((level(1.0, 0.0) - 1.0).abs() < 0.05, "{}", level(1.0, 0.0));
    assert!(
        (level(1.0, -6.0) - 0.501).abs() < 0.03,
        "Output is after it"
    );
}

// The page works the crowds on from where the plugin says they are:
// ui/test.js has the same numbers.
#[test]
fn the_crowds_go_where_the_page_draws_them_going() {
    let rule = Rule {
        voices: 5,
        pull: 0.8,
        across: 0.5,
        lag_deg: 87.0,
    };
    let mut minds = Minds::new(5);
    for _ in 0..37 {
        minds.step(&rule);
    }
    let [left, right] = minds.agreed();
    assert!((left - PAGE_AGREED[0]).abs() < 1e-9, "{left}");
    assert!((right - PAGE_AGREED[1]).abs() < 1e-9, "{right}");
    assert!((minds.placed(LEFT, 0) - PAGE_LEFT_FIRST).abs() < 1e-9);
    assert!((minds.placed(RIGHT, 2) - PAGE_RIGHT_THIRD).abs() < 1e-9);
}

const PAGE_AGREED: [f64; 2] = [0.592_335_600_131_625_2, 0.908_544_972_066_517_7];
const PAGE_LEFT_FIRST: f64 = 0.047_155_551_771_281_17;
const PAGE_RIGHT_THIRD: f64 = 0.030_988_657_275_282_44;
