//! What Force of Habit promises: written before the code that keeps
//! each promise. Most of these play a bar of hits over and over, with
//! one hit in one bar that is not as it usually is, and look at how
//! loud each comes out.

use force_of_habit::{
    AHEAD, Asked, CELLS, COLUMNS, Clock, EASE, ForceOfHabit, KEEP, KEY, KEY_TO, LIFT, MATCH,
    MEMORY, MIX, NEW_HITS, OUTPUT, OWN_TEMPO, PART, RANGE, ROUND, SLACK, TAME, gain_db,
    picture_json,
};
use kit::{Desk, Keep, Plugin, Runner, Shared, Spec, Transport, state};
use kit_test::signals;
use std::f32::consts::TAU;
use std::sync::Arc;

const RATE: f32 = 48_000.0;
// At 120 beats a minute: a beat, a bar of four and how late it is.
const BEAT: usize = 24_000;
const BAR: usize = BEAT * 4;
const LATE: usize = AHEAD * 48;
const BLOCK: usize = 256;

fn with(settings: &[(usize, f64)]) -> Runner<ForceOfHabit> {
    let mut runner = Runner::<ForceOfHabit>::new(RATE, BLOCK);
    let plain = [(TAME, 100.0), (LIFT, 100.0)];
    for &(index, value) in plain.iter().chain(settings) {
        runner.params[index] = ForceOfHabit::PARAMS[index].normalized(value);
    }
    runner
}

// The host's song at `beats`, playing, in bars of `signature`.
fn song(beats: f64, signature: (u16, u16)) -> Transport {
    let bar = signature.0 as f64 * 4.0 / signature.1 as f64;
    Transport {
        playing: true,
        tempo: Some(120.0),
        beats: Some(beats),
        signature: Some(signature),
        bar: Some((beats / bar).floor() * bar),
        ..Transport::default()
    }
}

// Plays `input` (and `key`, to the sidechain) from `from` quarter
// notes into the song, or with the transport `at` gives for a beat.
fn play_at(
    runner: &mut Runner<ForceOfHabit>,
    input: [&[f32]; 2],
    key: &[f32],
    at: impl Fn(f64) -> Transport,
) -> [Vec<f32>; 2] {
    let n = input[0].len();
    let mut out = [vec![0.0f32; n], vec![0.0f32; n]];
    let mut start = 0;
    while start < n {
        let frames = BLOCK.min(n - start);
        runner.run(
            frames,
            at(start as f64 / BEAT as f64),
            |ch, s, into| {
                let from = if ch < 2 { input[ch] } else { key };
                for (i, x) in into.iter_mut().enumerate() {
                    *x = from.get(start + s + i).copied().unwrap_or(0.0);
                }
            },
            |ch, s, from| out[ch][start + s..start + s + from.len()].copy_from_slice(from),
            |_| {},
        );
        start += frames;
    }
    out
}

// The same for one sound on both sides, with the lateness taken off
// what comes out.
fn play(runner: &mut Runner<ForceOfHabit>, input: &[f32]) -> Vec<f32> {
    let late = [input, &vec![0.0; LATE]].concat();
    let [left, right] = play_at(runner, [&late, &late], &[], |b| song(b, (4, 4)));
    assert_eq!(left, right, "both sides are moved alike");
    left[LATE..].to_vec()
}

fn gain(db: f32) -> f32 {
    10f32.powf(db / 20.0)
}

// Adds a hit to `out`: a kilohertz, up at once and gone in a tenth of
// a second.
fn hit(out: &mut [f32], at: usize, db: f32) {
    for (i, x) in out.iter_mut().skip(at).take(9_600).enumerate() {
        let t = i as f32 / RATE;
        *x += gain(db) * (TAU * 1_000.0 * t).cos() * (-t / 0.03).exp();
    }
}

// A bar of four: an accent, a soft one, a middling one, a soft one.
const GROOVE: [f32; 4] = [-6.0, -18.0, -12.0, -18.0];

// `bars` of GROOVE, each hit's level and place changed by `change`:
// given the bar and the beat, how many dB and how many samples.
fn groove(bars: usize, change: impl Fn(usize, usize) -> (f32, i32)) -> Vec<f32> {
    // A little way in, so that nothing is before the first sample.
    let mut out = vec![0.0; bars * BAR];
    for bar in 0..bars {
        for (beat, db) in GROOVE.iter().enumerate() {
            let (more, later) = change(bar, beat);
            let at = (bar * BAR + beat * BEAT + BEAT / 2) as i32 + later;
            hit(&mut out, at as usize, db + more);
        }
    }
    out
}

// How loud the hit on `beat` of `bar` is, in dB: its first 40 ms.
fn level(x: &[f32], bar: usize, beat: usize) -> f32 {
    let at = bar * BAR + beat * BEAT + BEAT / 2;
    peak(&x[at - 480..at + 1_920])
}

fn peak(x: &[f32]) -> f32 {
    20.0 * x.iter().fold(1e-9f32, |m, s| m.max(s.abs())).log10()
}

fn rms(x: &[f32]) -> f32 {
    (x.iter().map(|s| s * s).sum::<f32>() / x.len().max(1) as f32).sqrt()
}

fn near(got: f32, want: f32, within: f32, what: &str) {
    assert!((got - want).abs() < within, "{what}: {got} for {want}");
}

// The sixth bar's second beat is `off` dB from what it always is.
fn stray(off: f32) -> Vec<f32> {
    groove(7, |bar, beat| {
        (if (bar, beat) == (5, 1) { off } else { 0.0 }, 0)
    })
}

#[test]
fn a_hit_louder_than_its_beat_usually_is_comes_back_and_no_other_is_touched() {
    let input = stray(6.0);
    let out = play(&mut with(&[]), &input);
    near(level(&out, 5, 1), -18.0, 0.7, "the stray");
    for bar in 0..7 {
        for (beat, db) in GROOVE.iter().enumerate() {
            if (bar, beat) != (5, 1) {
                // The accent is twelve dB over the soft ones, and
                // stays so.
                near(level(&out, bar, beat), *db, 0.1, "the rest");
            }
        }
    }
    let loose = play(&mut with(&[(TAME, 0.0)]), &input);
    near(level(&loose, 5, 1), -12.0, 0.1, "with no Tame");
}

#[test]
fn it_is_held_from_its_very_first_millisecond() {
    let out = play(&mut with(&[]), &stray(6.0));
    let at = 5 * BAR + BEAT + BEAT / 2;
    let usual = 3 * BAR + BEAT + BEAT / 2;
    near(
        peak(&out[at..at + 48]),
        peak(&out[usual..usual + 48]),
        1.0,
        "the first millisecond",
    );
}

#[test]
fn a_part_that_goes_as_it_always_does_is_not_touched_at_all() {
    let input = groove(6, |_, _| (0.0, 0));
    let out = play(&mut with(&[]), &input);
    let off = input
        .iter()
        .zip(&out)
        .fold(0.0f32, |m, (a, b)| m.max((a - b).abs()));
    assert!(off < 1e-3, "off by {off}");
}

#[test]
fn a_hit_softer_than_usual_is_lifted_to_it() {
    let out = play(&mut with(&[]), &stray(-6.0));
    near(level(&out, 5, 1), -18.0, 0.7, "the stray");
    near(level(&out, 5, 0), -6.0, 0.1, "the accent before it");
    near(level(&out, 5, 2), -12.0, 0.1, "the beat after it");
    let half = play(&mut with(&[(LIFT, 50.0)]), &stray(-6.0));
    near(level(&half, 5, 1), -21.0, 0.7, "half of Lift");
}

#[test]
fn turned_the_other_way_what_is_out_of_the_ordinary_is_pushed_further_out() {
    let out = play(&mut with(&[(TAME, -100.0)]), &stray(4.0));
    near(level(&out, 5, 1), -10.0, 0.7, "louder still");
    let out = play(&mut with(&[(LIFT, -100.0)]), &stray(-4.0));
    near(level(&out, 5, 1), -26.0, 0.7, "softer still");
}

#[test]
fn range_is_the_most_it_moves() {
    let out = play(&mut with(&[(RANGE, 3.0)]), &stray(8.0));
    near(level(&out, 5, 1), -13.0, 0.3, "three of eight dB");
    let out = play(&mut with(&[(RANGE, 0.0)]), &stray(8.0));
    near(level(&out, 5, 1), -10.0, 0.1, "none");
}

// Bars of the groove with a hit in the sixth where there is none.
fn with_a_fill() -> (Vec<f32>, usize) {
    let mut input = groove(7, |_, _| (0.0, 0));
    let at = 5 * BAR + 2 * BEAT;
    hit(&mut input, at, -9.0);
    (input, at)
}

#[test]
fn a_hit_where_there_usually_is_none_is_left_alone_unless_asked_for() {
    let (input, at) = with_a_fill();
    let of = |new: f64| {
        let out = play(&mut with(&[(NEW_HITS, new)]), &input);
        let tail = peak(&out[at + 4_000..at + 6_000]) - peak(&input[at + 4_000..at + 6_000]);
        (peak(&out[at - 480..at + 1_920]), tail, out)
    };
    let (loud, tail, out) = of(0.0);
    near(loud, -9.0, 0.1, "the fill");
    near(
        tail,
        0.0,
        0.3,
        "its tail, which falls through the usual level",
    );
    // Nor is it learned from: the next bar is as it always was.
    near(level(&out, 6, 2), -12.0, 0.1, "the bar after");
    near(of(100.0).0, -21.0, 0.7, "asked for, down by the Range");
}

#[test]
fn a_new_hit_over_the_tail_of_a_usual_one_is_still_a_new_hit() {
    // 60 ms after the accent, when it has fallen by 17 dB: only 7 dB
    // over what is usual there, where the accent itself 7 dB up would
    // be brought back.
    let mut input = groove(7, |_, _| (0.0, 0));
    let at = 5 * BAR + BEAT / 2 + 2_880;
    hit(&mut input, at, -16.0);
    let out = play(&mut with(&[]), &input);
    near(
        peak(&out[at..at + 960]),
        peak(&input[at..at + 960]),
        0.3,
        "the new one",
    );
    // And one far louder than the soft hit it lands on is not that
    // hit played too loud.
    let out = play(&mut with(&[]), &stray(13.5));
    near(level(&out, 5, 1), -4.5, 0.3, "over a soft one");
}

#[test]
fn a_rest_where_there_usually_is_a_hit_is_not_filled_with_noise() {
    let mut input = groove(7, |bar, beat| {
        (if (bar, beat) == (5, 2) { -100.0 } else { 0.0 }, 0)
    });
    let mut noise = signals::noise(3);
    input.iter_mut().for_each(|x| *x += 0.002 * noise());
    let out = play(&mut with(&[(RANGE, 24.0)]), &input);
    let rest = 5 * BAR + 2 * BEAT + BEAT / 2;
    let raised = 20.0
        * (rms(&out[rest - 2_000..rest + 8_000]) / rms(&input[rest - 2_000..rest + 8_000])).log10();
    near(raised, 0.0, 0.5, "the noise in the rest");
    // While a hit that is only soft is lifted in the same noise.
    let mut soft = stray(-6.0);
    soft.iter_mut().for_each(|x| *x += 0.002 * noise());
    let out = play(&mut with(&[(RANGE, 24.0)]), &soft);
    near(level(&out, 5, 1), -18.0, 0.8, "a soft one");
}

#[test]
fn a_hit_a_little_early_or_late_is_still_the_usual_hit() {
    for ms in [-7, 7] {
        let late = |bar: usize, beat: usize| ((bar, beat) == (5, 1)) as i32 * ms * 48;
        let same = groove(7, |bar, beat| (0.0, late(bar, beat)));
        let out = play(&mut with(&[]), &same);
        near(level(&out, 5, 1), -18.0, 0.3, "as loud as usual");
        // And one that is out in both is still brought back.
        let louder = groove(7, |bar, beat| {
            let off = if (bar, beat) == (5, 1) { 6.0 } else { 0.0 };
            (off, late(bar, beat))
        });
        let out = play(&mut with(&[]), &louder);
        near(level(&out, 5, 1), -18.0, 1.0, "louder and out of place");
        let softer = groove(7, |bar, beat| {
            let off = if (bar, beat) == (5, 1) { -6.0 } else { 0.0 };
            (off, late(bar, beat))
        });
        let out = play(&mut with(&[]), &softer);
        near(level(&out, 5, 1), -18.0, 1.0, "softer and out of place");
    }
}

#[test]
fn played_by_hand_it_evens_the_bars_out_and_keeps_the_groove() {
    // Every hit up to 4 dB and 5 ms off, at random but the same each
    // time.
    let mut random = signals::noise(11);
    let offs: Vec<(f32, i32)> = (0..64)
        .map(|_| (random() * 4.0, (random() * 240.0) as i32))
        .collect();
    let input = groove(16, |bar, beat| offs[bar * 4 + beat]);
    let out = play(&mut with(&[]), &input);
    let spread = |x: &[f32], beat: usize| {
        let all: Vec<f32> = (5..16).map(|bar| level(x, bar, beat)).collect();
        let mean = all.iter().sum::<f32>() / all.len() as f32;
        let wide = all.iter().map(|l| (l - mean).powi(2)).sum::<f32>() / all.len() as f32;
        (mean, wide.sqrt())
    };
    for (beat, db) in GROOVE.iter().enumerate() {
        let (_, came) = spread(&input, beat);
        let (mean, went) = spread(&out, beat);
        assert!(
            went < came * 0.6,
            "beat {beat}: {went} dB apart from {came}"
        );
        near(mean, *db, 1.5, "the groove");
    }
}

#[test]
fn a_round_is_as_long_as_it_is_set() {
    // The second beat is 8 dB louder in every other bar.
    let input = groove(12, |bar, beat| {
        (if beat == 1 && bar % 2 == 1 { 8.0 } else { 0.0 }, 0)
    });
    let out = play(&mut with(&[(ROUND, 3.0)]), &input);
    near(level(&out, 8, 1), -18.0, 0.1, "two bars: the soft one");
    near(level(&out, 9, 1), -10.0, 0.1, "two bars: the loud one");
    let out = play(&mut with(&[(ROUND, 2.0)]), &input);
    let apart = level(&out, 9, 1) - level(&out, 8, 1);
    assert!(apart < 3.0, "one bar draws them together: {apart}");
}

#[test]
fn a_change_that_lasts_is_learned_the_sooner_the_shorter_the_memory() {
    let input = groove(14, |bar, _| (if bar >= 6 { 5.0 } else { 0.0 }, 0));
    let of = |memory: f64| play(&mut with(&[(MEMORY, memory)]), &input);
    let (short, long) = (of(1.0), of(8.0));
    near(level(&short, 6, 1), -18.0, 0.7, "held the first time");
    near(level(&short, 7, 1), -18.0, 0.7, "and the second");
    near(level(&short, 8, 1), -13.0, 0.3, "and then it is usual");
    let after = level(&long, 9, 1);
    assert!(after < -15.0, "still being drawn back: {after}");
    // Half of it is left after some five rounds of eight.
    let end = level(&long, 13, 1);
    assert!(end > after + 1.0, "and let go by and by: {after} to {end}");
}

#[test]
fn a_new_pattern_is_taken_up_once_it_has_come_twice() {
    // From the sixth bar there is one hit more, and it stays.
    let mut input = groove(10, |_, _| (0.0, 0));
    let at = |bar: usize| bar * BAR + 2 * BEAT;
    for bar in 5..10 {
        // The eighth is played louder than the rest of them.
        hit(&mut input, at(bar), if bar == 8 { -6.0 } else { -12.0 });
    }
    let out = play(&mut with(&[]), &input);
    let heard = |bar: usize| peak(&out[at(bar) - 480..at(bar) + 1_920]);
    near(heard(5), -12.0, 0.1, "new, and left alone");
    near(heard(8), -12.0, 0.7, "usual by now, and held");
}

#[test]
fn while_the_song_is_stopped_nothing_moves_and_nothing_is_learned() {
    let mut runner = with(&[]);
    let input = groove(6, |_, _| (0.0, 0));
    play(&mut runner, &input);
    let louder: Vec<f32> = groove(2, |_, _| (6.0, 0));
    let [left, _] = play_at(&mut runner, [&louder, &louder], &[], |b| Transport {
        playing: false,
        ..song(b, (4, 4))
    });
    near(
        peak(&left[BAR..]),
        peak(&louder[BAR - LATE..2 * BAR - LATE]),
        0.01,
        "stopped",
    );
    let out = play(&mut runner, &louder);
    near(
        level(&out, 0, 1),
        -18.0,
        0.7,
        "and the groove is still known",
    );
}

#[test]
fn a_bar_is_the_songs_own_and_a_loop_is_the_same_bar() {
    // Three four, with the second beat always loud, played from the
    // middle of a song and round a loop of two bars.
    let loud = |at: f64| {
        if at.rem_euclid(3.0) < 1.5 {
            -6.0
        } else {
            -18.0
        }
    };
    let beats = 30;
    let mut input = vec![0.0; beats * BEAT + LATE];
    for k in 0..beats {
        hit(&mut input, k * BEAT + BEAT / 2, loud(k as f64));
    }
    // The last bar but one's middle beat is 6 dB up.
    hit(&mut input, 25 * BEAT + BEAT / 2, -18.0);
    let mut runner = with(&[]);
    let [out, _] = play_at(&mut runner, [&input, &input], &[], |b| {
        song(21.0 + b.rem_euclid(6.0), (3, 4))
    });
    let heard = |k: usize| {
        let at = k * BEAT + BEAT / 2 + LATE;
        peak(&out[at - 480..at + 1_920])
    };
    near(heard(24), -6.0, 0.1, "the accent");
    near(heard(25), peak_of_two(), 0.7, "as it usually is");
    near(heard(26), -18.0, 0.1, "the soft one");
}

// What the middle beat of three usually is above: the accent's level,
// since the first beat and a half of the bar are loud.
fn peak_of_two() -> f32 {
    -6.0
}

#[test]
fn with_no_place_in_a_song_to_follow_it_keeps_one_of_its_own() {
    let input = [stray(6.0), vec![0.0; LATE]].concat();
    let mut runner = with(&[]);
    let [left, _] = play_at(&mut runner, [&input, &input], &[], |_| Transport {
        tempo: Some(120.0),
        ..Transport::default()
    });
    near(
        level(&left[LATE..], 5, 1),
        -18.0,
        0.7,
        "at the host's tempo",
    );
    // And with no tempo either, at one of its own.
    let place = Clock::default()
        .place(&Transport::default(), 2, BLOCK, RATE)
        .expect("a place");
    assert_eq!((place.from, place.round, place.beat), (0.0, 4.0, 1.0));
    assert!((place.step * RATE as f64 * 60.0 - OWN_TEMPO).abs() < 1e-9);
}

#[test]
fn ease_is_how_gently_it_moves() {
    let of = |ms: f64| level(&play(&mut with(&[(EASE, ms)]), &stray(8.0)), 5, 1);
    let (short, long) = (of(2.0), of(200.0));
    near(short, -18.0, 0.5, "held at once");
    assert!(long > -13.0, "hardly moved by the time it is over: {long}");
}

#[test]
fn slack_is_how_far_out_of_place_a_hit_may_be() {
    // A soft hit 10 ms late: lifted from its first moment with slack
    // for it, and only once the usual place is past without.
    let late = groove(7, |bar, beat| match (bar, beat) {
        (5, 1) => (-6.0, 480),
        _ => (0.0, 0),
    });
    let of = |ms: f64| {
        let at = 5 * BAR + BEAT + BEAT / 2 + 480;
        let out = play(&mut with(&[(SLACK, ms)]), &late);
        peak(&out[at..at + 240]) - peak(&late[at..at + 240])
    };
    let (none, enough) = (of(0.0), of(12.0));
    near(enough, 6.0, 0.5, "with slack for it");
    assert!(none < enough - 0.5, "without: {none}");
}

// ---- Keep, and the project

#[test]
fn kept_it_learns_no_more_and_a_reset_forgets_only_the_sound() {
    let keep = |runner: &mut Runner<ForceOfHabit>, on: f64| {
        runner.params[KEEP] = ForceOfHabit::PARAMS[KEEP].normalized(on);
    };
    let louder = groove(8, |_, _| (5.0, 0));
    let mut runner = with(&[]);
    play(&mut runner, &groove(6, |_, _| (0.0, 0)));
    keep(&mut runner, 1.0);
    let out = play(&mut runner, &louder);
    near(level(&out, 7, 1), -18.0, 0.7, "eight bars on");
    runner.reset();
    let out = play(&mut runner, &louder);
    near(level(&out, 0, 1), -18.0, 0.7, "and after a reset");
    // Let go, the same reset starts it afresh.
    keep(&mut runner, 0.0);
    play(&mut runner, &louder[..BAR]);
    runner.reset();
    let out = play(&mut runner, &louder);
    near(level(&out, 0, 1), -13.0, 0.1, "nothing known");
}

#[test]
fn what_is_kept_waits_while_the_round_is_another_length() {
    let mut runner = with(&[]);
    let set = |runner: &mut Runner<ForceOfHabit>, index: usize, plain: f64| {
        runner.params[index] = ForceOfHabit::PARAMS[index].normalized(plain);
    };
    play(&mut runner, &groove(6, |_, _| (0.0, 0)));
    set(&mut runner, KEEP, 1.0);
    let louder = groove(4, |_, _| (5.0, 0));
    set(&mut runner, ROUND, 3.0);
    let out = play(&mut runner, &louder);
    near(level(&out, 3, 1), -13.0, 0.1, "of no use to two bars");
    set(&mut runner, ROUND, 2.0);
    let out = play(&mut runner, &louder);
    near(level(&out, 3, 1), -18.0, 0.7, "and still there for one");
}

// An instance as a host has one, with its side and its project.
struct Whole {
    shared: Arc<Shared>,
    keep: Arc<Keep>,
    desk: Desk,
    runner: Runner<ForceOfHabit>,
}

fn whole(kept: f64) -> Whole {
    let shared = Arc::new(Shared::new(&Spec::of::<ForceOfHabit>()));
    let keep = Arc::new(Keep::of::<ForceOfHabit>());
    let desk = Desk::of::<ForceOfHabit>(&shared, &keep).expect("it has a side");
    let mut runner = with(&[(KEEP, kept)]);
    runner.keep(keep.clone());
    runner.send_back_to(desk.back().expect("and a ring"));
    Whole {
        shared,
        keep,
        desk,
        runner,
    }
}

fn within(what: &str, mut done: impl FnMut() -> bool) {
    let until = std::time::Instant::now() + std::time::Duration::from_secs(5);
    while !done() {
        assert!(std::time::Instant::now() < until, "{what}");
        std::thread::sleep(std::time::Duration::from_millis(2));
    }
}

#[test]
fn what_it_has_learned_is_saved_with_the_project_while_it_is_kept() {
    let spec = Spec::of::<ForceOfHabit>();
    let bars = groove(6, |_, _| (0.0, 0));
    let mut first = whole(0.0);
    play(&mut first.runner, &bars);
    assert!(first.keep.get(PART).is_none(), "not asked to be kept");
    first.runner.params[KEEP] = 1.0;
    play(&mut first.runner, &bars);
    within("the side to keep it", || {
        first.keep.get(PART).is_some_and(|b| b.len() == 4 + CELLS)
    });
    let saved = state::save(&spec, &first.shared, &first.keep);

    // Opened again, the first bar is held to what was known.
    let mut second = whole(1.0);
    let loaded = state::load(&spec, ForceOfHabit::adopt, &saved).expect("the kit's own");
    state::take(&second.shared, &second.keep, loaded);
    let out = play(&mut second.runner, &groove(2, |_, _| (5.0, 0)));
    near(level(&out, 0, 1), -18.0, 0.7, "the very first bar");
    drop(second.desk);
}

#[test]
fn the_page_is_told_the_round_when_it_asks_and_not_before() {
    let mut one = whole(0.0);
    let page = one.shared.scope().side().expect("the editor's way in");
    play(&mut one.runner, &stray(6.0)[..5 * BAR + 2 * BEAT + 12_000]);
    let mut said = None;
    within("a picture", || {
        page.hear("{}");
        said = page.said();
        said.is_some()
    });
    let said = said.unwrap();
    assert!(said.contains("\"beats\":4"), "{said}");
    assert!(said.contains("\"stopped\":false"), "{said}");
    let columns = said.split("\"hits\"").next().expect("the columns");
    assert_eq!(columns.matches('[').count(), COLUMNS + 1, "{said}");
    drop(one.desk);
}

#[test]
fn the_page_is_told_which_hit_was_early_or_late_and_by_how_much() {
    // The last bar's third hit is 8 ms late and its second 6 early.
    let input = groove(6, |bar, beat| match (bar, beat) {
        (5, 1) => (0.0, -6 * 48),
        (5, 2) => (4.0, 8 * 48),
        _ => (0.0, 0),
    });
    let mut one = whole(0.0);
    let page = one.shared.scope().side().expect("the editor's way in");
    play(&mut one.runner, &input);
    let mut late: Vec<f32> = vec![];
    // Played this fast, the ring is full before the side has looked and
    // the last pictures are lost. With the song stopped, what was read
    // of the last bar stands, and is sent again.
    let stopped = |_| Transport {
        playing: false,
        ..song(24.0, (4, 4))
    };
    let still = vec![0.0; 9_600];
    within("a picture of the last bar", || {
        play_at(&mut one.runner, [&still, &still], &[], stopped);
        page.hear("{}");
        if let Some(said) = page.said() {
            let hits = said.split_once(r#""hits":["#).expect("the hits").1;
            late = hits
                .trim_end_matches(['}', ']'])
                .split("],[")
                .filter_map(|hit| hit.split_once(',')?.1.parse().ok())
                .collect();
        }
        late.get(2).is_some_and(|late| late.abs() > 1.0)
    });
    assert_eq!(late.len(), 4, "{late:?}");
    for (got, want) in late.iter().zip([0.0, -6.0, 8.0, 0.0]) {
        near(*got, want, 1.1, "how late");
    }
}

#[test]
fn listening_through_a_filter_a_hit_is_read_with_nothing_over_it() {
    // The part at a kilohertz, with a loud hat an octave of eight up
    // that comes and goes with no habit at all.
    let hats = |x: &mut [f32]| {
        for (k, at) in (0..x.len()).step_by(4_300).enumerate() {
            let db = [-3.0, -20.0, -7.0, -30.0, -1.0][k % 5];
            for (i, x) in x.iter_mut().skip(at).take(4_000).enumerate() {
                let t = i as f32 / RATE;
                *x += gain(db) * (TAU * 9_000.0 * t).sin() * (-t / 0.02).exp();
            }
        }
    };
    let mut with_hats = stray(6.0);
    hats(&mut with_hats);
    let moved = |settings: &[(usize, f64)]| {
        // The key is what is followed; what goes through is the part
        // alone, so its gain can be read.
        let part = stray(0.0);
        let late = [&part[..], &vec![0.0; LATE]].concat();
        let [out, _] = play_at(
            &mut with(&[settings, &[(KEY, 1.0)]].concat()),
            [&late, &late],
            &with_hats,
            |b| song(b, (4, 4)),
        );
        level(&out[LATE..], 5, 1) - level(&part, 5, 1)
    };
    near(
        moved(&[(KEY_TO, 2_500.0)]),
        -6.0,
        1.0,
        "with the hats left out",
    );
    assert!(
        (moved(&[]) + 6.0).abs() > 1.5,
        "with them in: {}",
        moved(&[])
    );
}

#[test]
fn a_message_that_is_no_picture_is_no_picture() {
    assert_eq!(picture_json(&[]), None);
    assert_eq!(picture_json(&[1; 10]), None);
}

// ---- What it listens to

#[test]
fn another_tracks_habit_can_be_what_it_is_held_to() {
    // The track is steady; the sidechain's sixth bar strays.
    let input = groove(7, |_, _| (0.0, 0));
    let [out, _] = play_at(
        &mut with(&[(KEY, 1.0)]),
        [&input, &input],
        &stray(6.0),
        |b| song(b, (4, 4)),
    );
    let out = &out[LATE..];
    near(
        level(out, 5, 1),
        -24.0,
        0.7,
        "down by as much as it is over",
    );
    near(level(out, 5, 2), -12.0, 0.1, "and no other");
}

#[test]
fn both_sides_move_by_one_gain() {
    let left = stray(6.0);
    let right: Vec<f32> = left.iter().map(|x| x * -0.25).collect();
    let [l, r] = play_at(&mut with(&[]), [&left, &right], &[], |b| song(b, (4, 4)));
    let off = l
        .iter()
        .zip(&r)
        .fold(0.0f32, |m, (a, b)| m.max((a * -0.25 - b).abs()));
    assert!(off < 1e-6, "{off}");
    near(level(&l[LATE..], 5, 1), -18.0, 0.7, "and it did move");
}

// ---- The kit's own

// The page works the gain out too: ui/test.js has the same numbers.
#[test]
fn the_gain_is_what_the_page_draws() {
    let asked = Asked {
        tame: 0.8,
        lift: 0.5,
        range: 12.0,
        new_hits: 0.25,
        memory: 4,
        slack: 8,
        kept: false,
    };
    let cases = [
        (6.0, 6.0, -4.8),
        (-6.0, -6.0, 3.0),
        (6.0, 10.5, -3.0),
        (10.5, 10.5, -5.25),
        (30.0, 30.0, -6.0),
        (-30.0, -30.0, 0.0),
        (-8.0, -8.0, 4.0),
        (0.0, 0.0, 0.0),
    ];
    for (off, furthest, want) in cases {
        let got = gain_db(off, furthest, &asked);
        assert!((got - want).abs() < 1e-4, "{off} of {furthest}: {got}");
    }
}

#[test]
fn dry_is_the_sound_itself() {
    let input = stray(6.0);
    let out = play(&mut with(&[(MIX, 0.0)]), &input);
    let off = input
        .iter()
        .zip(&out)
        .fold(0.0f32, |m, (a, b)| m.max((a - b).abs()));
    assert!(off < 1e-6, "{off}");
}

#[test]
fn matched_it_goes_out_as_loud_as_it_came_in() {
    // Hiss that is 8 dB louder from the fifth bar on, held back to
    // what it was for a good while.
    let mut noise = signals::noise(5);
    let hiss: Vec<f32> = (0..BAR * 7)
        .map(|i| noise() * 0.05 * if i >= BAR * 5 { gain(8.0) } else { 1.0 })
        .collect();
    let last = |x: &[f32]| rms(&x[BAR * 5 + BEAT * 2..BAR * 6]);
    let of = |matched: f64, output: f64| {
        let settings = [
            (MATCH, matched),
            (OUTPUT, output),
            (MEMORY, 16.0),
            (NEW_HITS, 100.0),
        ];
        last(&play(&mut with(&settings), &hiss)) / last(&hiss)
    };
    assert!(of(0.0, 0.0) < 0.5, "held back: {}", of(0.0, 0.0));
    assert!((of(1.0, 0.0) - 1.0).abs() < 0.05, "{}", of(1.0, 0.0));
    assert!((of(1.0, -6.0) - 0.501).abs() < 0.03, "Output is after it");
}
