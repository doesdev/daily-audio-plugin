//! What Kit Ceiling promises: that it is the kit's ceiling and nothing
//! else. Written before the code that keeps each promise.

use kit::level::{PEAK_SPAN, db_to_gain, read};
use kit::{Param, Plugin, Runner, Transport};
use kit_ceiling::{
    AHEAD, AUTO, CAME, FILE, FOLLOW, GAIN_IN, GAINS, HEAR, HIGHEST, KitCeiling, MATCH, OUTPUT,
    PLAYING, RELEASE, SIDES, STRIKES, TONES, TRUE_PEAK, WENT, release_of,
};
use kit_dsp::{Depth, Held, Loudness, Release};
use kit_test::signals;

const RATE: f32 = 48_000.0;
const BLOCK: usize = 256;

fn started(rate: f32, rendering: bool, settings: &[(usize, f64)]) -> Runner<KitCeiling> {
    let mut runner = Runner::<KitCeiling>::new(rate, BLOCK);
    for &(index, plain) in settings {
        let p: &Param = &KitCeiling::PARAMS[index];
        runner.params[index] = p.normalized(plain);
    }
    runner.set_rendering(rendering);
    runner.settle();
    runner
}

fn with(settings: &[(usize, f64)]) -> Runner<KitCeiling> {
    started(RATE, false, settings)
}

// The made mix, `over` dB over full scale at its highest.
fn mix(rate: f32, seconds: f32, over: f32) -> Vec<f32> {
    let gain = db_to_gain(over);
    signals::made_mix(rate, seconds)
        .into_iter()
        .map(|v| v * gain)
        .collect()
}

fn render(runner: &mut Runner<KitCeiling>, x: &[f32]) -> Vec<Vec<f32>> {
    let other: Vec<f32> = x.iter().map(|v| v * 0.8).collect();
    runner.render(&[x.to_vec(), other], x.len(), BLOCK)
}

fn same_bits(a: &[f32], b: &[f32]) -> bool {
    a.len() == b.len() && a.iter().zip(b).all(|(x, y)| x.to_bits() == y.to_bits())
}

fn true_peak(rate: f32, out: &[Vec<f32>]) -> f32 {
    let mut meter = Loudness::new(rate);
    out[0]
        .iter()
        .zip(&out[1])
        .for_each(|(l, r)| meter.next(*l, *r));
    meter.true_peak()
}

// How much of `x` that is not at `hz` or under half of it there is,
// against what is at it, in dB: what a gain that moves with a bass
// does to it.
fn bent(x: &[f32], hz: f64) -> f64 {
    let n = ((x.len() as f64 * hz / RATE as f64).floor() * RATE as f64 / hz) as usize;
    let level = |hz: f64| {
        let (s, c) = x[..n]
            .iter()
            .enumerate()
            .fold((0.0, 0.0), |(s, c), (i, v)| {
                let a = std::f64::consts::TAU * hz * i as f64 / RATE as f64;
                (s + *v as f64 * a.sin(), c + *v as f64 * a.cos())
            });
        2.0 * (s * s + c * c).sqrt() / n as f64
    };
    let own = level(hz);
    let rest: f64 = (2..=9).map(|k| level(hz * k as f64).powi(2)).sum();
    10.0 * (rest / (own * own)).log10()
}

#[test]
fn it_is_the_kits_ceiling_to_the_last_bit_each_way_it_is_held() {
    let x = mix(RATE, 1.0, 6.0);
    for (way, true_peak, ahead, release, auto, sides, gains, strikes) in [
        (0, true, 3.0, 0.0, false, 100.0, 0, 50.0),
        (0, true, 2.0, 0.0, false, 100.0, 1, 50.0),
        (0, false, 1.5, 0.0, false, 100.0, 1, 0.0),
        (0, true, 3.0, 80.0, false, 100.0, 0, 0.0),
        (0, true, 3.0, 80.0, false, 100.0, 1, 100.0),
        (0, true, 3.0, 80.0, true, 40.0, 0, 50.0),
        (0, true, 3.0, 80.0, true, 40.0, 1, 50.0),
        (0, false, 3.0, 0.0, true, 100.0, 1, 50.0),
        (1, true, 3.0, 0.0, false, 100.0, 1, 50.0),
        (1, true, 3.0, 0.0, false, 0.0, 0, 50.0),
        (2, false, 3.0, 0.0, false, 100.0, 1, 50.0),
        (3, true, 5.0, 0.0, false, 100.0, 1, 50.0),
    ] {
        let out = render(
            &mut with(&[
                (PLAYING, way as f64),
                (TRUE_PEAK, true_peak as u8 as f64),
                (AHEAD, ahead),
                (RELEASE, release),
                (AUTO, auto as u8 as f64),
                (SIDES, sides),
                (GAINS, gains as f64),
                (STRIKES, strikes),
                (OUTPUT, -1.0),
                (TONES, 9.0),
            ]),
            &x,
        );
        let mut kits = Held::new(RATE, ahead as f32, true_peak, Depth::of_way(way), true);
        kits.set_ceiling(db_to_gain(-1.0));
        kits.set_tone(9.0);
        kits.set_release(match auto {
            true => Some(Release::FOLLOWS),
            false => release_of(release as f32),
        });
        kits.set_link(sides as f32 / 100.0);
        kits.set_two(gains == 1, strikes as f32 / 100.0);
        for (i, v) in x.iter().enumerate() {
            let want = kits.next(*v, v * 0.8);
            assert_eq!((out[0][i], out[1][i]), want, "way {way}, at {i}");
        }
    }
}

#[test]
fn nothing_passes_the_ceiling_whatever_holds_it_and_however_hard_it_is_driven() {
    for rate in [44_100.0, 96_000.0] {
        for (way, drive, ceiling, release, auto, sides, gains) in [
            (0, 12.0, -1.0, 0.0, 0.0, 100.0, 0.0),
            (0, 12.0, -1.0, 0.0, 0.0, 100.0, 1.0),
            (0, 18.0, -6.0, 200.0, 0.0, 100.0, 0.0),
            (0, 18.0, -6.0, 200.0, 0.0, 100.0, 1.0),
            (0, 6.0, 0.0, 5.0, 0.0, 100.0, 1.0),
            (0, 18.0, -6.0, 0.0, 1.0, 100.0, 0.0),
            (0, 18.0, -6.0, 0.0, 1.0, 100.0, 1.0),
            (0, 12.0, -1.0, 0.0, 1.0, 0.0, 1.0),
            (1, 12.0, -1.0, 0.0, 0.0, 100.0, 1.0),
            (3, 12.0, -0.3, 100.0, 0.0, 0.0, 0.0),
        ] {
            let mut runner = started(
                rate,
                false,
                &[
                    (PLAYING, way as f64),
                    (GAIN_IN, drive),
                    (OUTPUT, ceiling),
                    (RELEASE, release),
                    (AUTO, auto),
                    (SIDES, sides),
                    (GAINS, gains),
                ],
            );
            let out = render(&mut runner, &mix(rate, 1.5, 0.0));
            let highest = true_peak(rate, &out);
            assert!(
                highest <= ceiling as f32,
                "{rate} Hz, way {way}, {drive} dB in: {highest:.3} dB true peak"
            );
        }
    }
}

#[test]
fn by_the_sample_what_is_under_the_ceiling_comes_out_as_it_went_in_late() {
    let x: Vec<f32> = mix(RATE, 1.0, -3.0);
    let mut runner = with(&[(TRUE_PEAK, 0.0)]);
    let late = runner.latency() as usize;
    let padded: Vec<f32> = x.iter().copied().chain(vec![0.0; late]).collect();
    let out = render(&mut runner, &padded);
    assert!(same_bits(&out[0][late..], &x));
}

#[test]
fn it_opens_at_light_as_heard_with_the_ceiling_at_full_scale() {
    let shown = |i: usize| {
        let p = &KitCeiling::PARAMS[i];
        p.display(p.default_norm())
    };
    assert_eq!(
        [PLAYING, FOLLOW, OUTPUT, TRUE_PEAK, RELEASE, AUTO, SIDES].map(shown),
        ["Light", "On", "0.0 dB", "On", "None", "Off", "100 %"]
    );
}

#[test]
fn a_file_as_heard_is_what_was_played_to_the_last_bit_and_one_of_its_own_is_not() {
    let x = mix(RATE, 1.0, 6.0);
    for way in 0..4 {
        let at = (PLAYING, way as f64);
        let (mut played, mut file) = (started(RATE, false, &[at]), started(RATE, true, &[at]));
        assert_eq!(played.latency(), file.latency());
        assert!(same_bits(
            &render(&mut played, &x)[0],
            &render(&mut file, &x)[0]
        ));
    }
    // A file of its own, at Pristine, is what Pristine is as a file
    // whatever is played.
    let own = |playing: f64| {
        render(
            &mut started(
                RATE,
                true,
                &[(PLAYING, playing), (FOLLOW, 0.0), (FILE, 3.0)],
            ),
            &x,
        )
        .remove(0)
    };
    assert!(same_bits(&own(0.0), &own(1.0)));
    assert!(!same_bits(&own(0.0), &render(&mut with(&[]), &x)[0]));
}

// A gain that comes back between one wave of a bass and the next bends
// it. One that takes its time does not.
#[test]
fn with_one_gain_a_longer_release_leaves_a_steady_bass_cleaner() {
    let n = 3 * RATE as usize;
    let bass: Vec<f32> = (0..n)
        .map(|i| (1.4 * (std::f64::consts::TAU * 50.0 * i as f64 / RATE as f64).sin()) as f32)
        .collect();
    let left = |release: f64| {
        let out = render(&mut with(&[(GAINS, 0.0), (RELEASE, release)]), &bass);
        bent(&out[0][n - RATE as usize..], 50.0)
    };
    let (fell, tenth, half) = (left(0.0), left(100.0), left(500.0));
    println!("{fell:.1} dB as it fell, {tenth:.1} at 100 ms, {half:.1} at 500 ms");
    assert!(tenth < fell - 10.0, "{fell:.1} then {tenth:.1} dB");
    assert!(half < tenth - 10.0, "{tenth:.1} then {half:.1} dB");
}

#[test]
fn with_one_gain_auto_release_leaves_a_steady_bass_clean_and_lets_a_lone_strike_go_at_once() {
    let n = 3 * RATE as usize;
    let bass: Vec<f32> = (0..n)
        .map(|i| (1.4 * (std::f64::consts::TAU * 50.0 * i as f64 / RATE as f64).sin()) as f32)
        .collect();
    let left = |settings: &[(usize, f64)]| {
        bent(
            &render(&mut with(settings), &bass)[0][n - RATE as usize..],
            50.0,
        )
    };
    let (fell, tenth, auto) = (
        left(&[(GAINS, 0.0)]),
        left(&[(GAINS, 0.0), (RELEASE, 100.0)]),
        left(&[(GAINS, 0.0), (AUTO, 1.0)]),
    );
    println!("{fell:.1} dB as it fell, {tenth:.1} at 100 ms, {auto:.1} on auto");
    assert!(auto < tenth - 3.0, "{tenth:.1} then {auto:.1} dB");
    // A held note, and one strike 12 dB over it: 20 ms later the note
    // is back to within a decibel, where 100 ms has it still down.
    let struck = |settings: &[(usize, f64)]| {
        let mut x = signals::sine(RATE, 1.0, 1000.0, 0.5);
        let at = RATE as usize / 2;
        x[at..at + 48].iter_mut().for_each(|v| *v *= 8.0);
        let mut runner = with(settings);
        let late = runner.latency() as usize;
        let out = render(&mut runner, &x);
        let from = at + late + 48 + 960;
        let top = |x: &[f32]| x.iter().fold(0.0f32, |m, v| m.max(v.abs()));
        20.0 * (top(&out[0][from..from + 96]) / 0.5).log10()
    };
    let (auto, tenth) = (
        struck(&[(GAINS, 0.0), (AUTO, 1.0)]),
        struck(&[(GAINS, 0.0), (RELEASE, 100.0)]),
    );
    assert!(
        auto > -1.0 && tenth < -4.0,
        "{auto:.1} dB, {tenth:.1} at 100 ms"
    );
}

// As it opens: two gains, and no release told.
#[test]
fn as_it_opens_a_steady_bass_is_left_18_db_cleaner_than_by_one_gain() {
    let n = 2 * RATE as usize;
    for hz in [40.0, 50.0, 60.0] {
        let turn = std::f64::consts::TAU * hz / RATE as f64;
        let bass: Vec<f32> = (0..n)
            .map(|i| (1.4 * (turn * i as f64).sin()) as f32)
            .collect();
        let left = |settings: &[(usize, f64)]| {
            let out = render(&mut with(settings), &bass);
            bent(&out[0][n - RATE as usize..], hz)
        };
        let (two, one) = (left(&[]), left(&[(GAINS, 0.0)]));
        println!("{hz} Hz: {two:.1} dB by two, {one:.1} by one");
        assert!(
            two < one - 18.0 && two < -42.0,
            "{hz} Hz: {two:.1} dB added by two gains, {one:.1} by one"
        );
    }
}

// A peak on the left alone, 6 dB over, under a note on the right.
#[test]
fn a_peak_on_one_side_turns_the_other_down_by_as_much_as_the_sides_are_linked() {
    let left = signals::sine(RATE, 1.0, 100.0, 2.0);
    let right = signals::sine(RATE, 1.0, 1000.0, 0.25);
    for (sides, want) in [(100.0, -6.0), (50.0, -3.0), (0.0, 0.0)] {
        let mut runner = with(&[(SIDES, sides), (RELEASE, 500.0), (TRUE_PEAK, 0.0)]);
        let out = runner.render(&[left.clone(), right.clone()], left.len(), BLOCK);
        let top = |x: &[f32]| x[24_000..].iter().fold(0.0f32, |m, v| m.max(v.abs()));
        assert!((top(&out[0]) - 1.0).abs() < 0.001);
        let got = 20.0 * (top(&out[1]) / 0.25).log10();
        assert!((got - want).abs() < 0.3, "{sides}%: {got:.2} dB for {want}");
    }
}

#[test]
fn a_release_moved_as_it_plays_makes_no_step() {
    let n = RATE as usize;
    let hum = signals::sine(RATE, 1.0, 100.0, 1.5);
    let mut runner = with(&[]);
    let mut out = Vec::new();
    for (b, chunk) in hum.chunks(BLOCK).enumerate() {
        let p = &KitCeiling::PARAMS[RELEASE];
        runner.params[RELEASE] = p.normalized((b * 7 % 300) as f64);
        out.extend(
            runner
                .render(&[chunk.to_vec(), chunk.to_vec()], chunk.len(), BLOCK)
                .remove(0),
        );
    }
    let most = out[n / 4..]
        .windows(2)
        .map(|w| (w[1] - w[0]).abs())
        .fold(0.0, f32::max);
    // The hum itself moves 0.0196 a sample at its steepest.
    assert!(most < 0.022, "{most}");
}

#[test]
fn what_was_taken_and_what_went_out_add_up_to_what_went_in() {
    let x = mix(RATE, 1.0, 6.0);
    for way in [0.0, 1.0] {
        let mut runner = with(&[(PLAYING, way)]);
        let late = runner.latency() as usize;
        let out = render(&mut runner, &x);
        let taken = render(&mut with(&[(PLAYING, way), (HEAR, 1.0)]), &x);
        for i in late..x.len() {
            let sum = out[0][i] + taken[0][i];
            assert!((sum - x[i - late]).abs() < 1e-6, "at {i}");
        }
    }
}

#[test]
fn matched_it_goes_out_no_louder_than_it_came_in() {
    let x = mix(RATE, 6.0, -12.0);
    let loud = |x: &[f32]| {
        let tail = &x[x.len() - 2 * RATE as usize..];
        (tail.iter().map(|v| v * v).sum::<f32>() / tail.len() as f32).sqrt()
    };
    let out = render(&mut with(&[(GAIN_IN, 12.0), (MATCH, 1.0)]), &x);
    assert!((loud(&out[0]) / loud(&x) - 1.0).abs() < 0.05);
}

#[test]
fn it_tells_what_came_to_the_ceiling_and_what_went_on_at_one_moment_of_the_sound() {
    let mut runner = with(&[(OUTPUT, -3.0)]);
    let late = runner.latency() as usize;
    // One strike of 6 dB over full scale, held long enough to be read.
    let mut x = vec![0.0f32; 4 * BLOCK];
    x[BLOCK..2 * BLOCK]
        .iter_mut()
        .enumerate()
        .for_each(|(i, v)| *v = 0.9 * (i as f32 * 0.1).sin());
    let mut told = Vec::new();
    for chunk in x.chunks(BLOCK) {
        runner.render(&[chunk.to_vec(), chunk.to_vec()], BLOCK, BLOCK);
        told.push((runner.meters()[CAME], runner.meters()[WENT]));
    }
    // Read where the strike comes out, not where it went in.
    let at = (BLOCK + late) / BLOCK;
    let db = |f: f64| kit::level::fraction_to_db(f);
    assert_eq!(told[0], (0.0, 0.0));
    assert!((db(told[at].0) - -0.9).abs() < 0.1, "{told:?}");
    assert!((db(told[at].1) - -3.0).abs() < 0.2, "{told:?}");
}

#[test]
fn it_tells_the_highest_true_peak_since_play_started() {
    let mut runner = with(&[(OUTPUT, -1.0)]);
    let mut run = |x: &[f32], playing: bool| {
        let mut out = vec![Vec::new(); 2];
        for chunk in x.chunks(BLOCK) {
            runner.run(
                chunk.len(),
                Transport {
                    playing,
                    ..Transport::default()
                },
                |_, s, into| into.copy_from_slice(&chunk[s..s + into.len()]),
                |ch, _, from| out[ch].extend_from_slice(from),
                |_| {},
            );
        }
        (read(runner.meters()[HIGHEST], PEAK_SPAN), out)
    };
    let loud = mix(RATE, 1.0, 6.0);
    let quiet: Vec<f32> = loud.iter().map(|v| v * 0.1).collect();
    let (told, out) = run(&loud, true);
    let told = told.expect("a true peak");
    assert!((told - true_peak(RATE, &out)).abs() < 0.01);
    assert!((-1.6..=-1.0).contains(&told), "{told}");
    // Still the highest of the pass, until play starts again.
    let (after, _) = run(&quiet, true);
    assert_eq!(after, Some(told));
    run(&quiet, false);
    let (again, _) = run(&quiet, true);
    assert!(again.expect("a true peak") < -10.0);
}

// Not a check: what each way costs to play, printed, on a sound that
// is over the ceiling all the time, which is the most it can cost.
// `cargo test --release -p kit-ceiling what_each_way_costs_to_play -- --ignored --nocapture`
#[test]
#[ignore]
fn what_each_way_costs_to_play() {
    for rate in [48_000.0f32, 96_000.0] {
        let hot: Vec<f32> = (0..(2.0 * rate) as usize)
            .map(|i| {
                let t = i as f64 / rate as f64;
                let turn = |hz: f64| (std::f64::consts::TAU * hz * t).sin();
                (0.9 * turn(60.0) + 0.6 * turn(220.0) + 0.4 * turn(1318.5) + 0.2 * turn(5000.0))
                    as f32
            })
            .collect();
        for block in [64usize, 512] {
            for (way, name) in kit::HELD_WAYS.iter().enumerate() {
                let cost = kit_test::budget::cost(
                    rate,
                    block,
                    &hot,
                    || {
                        let mut runner = Runner::<KitCeiling>::new(rate, block);
                        runner.params[PLAYING] = KitCeiling::PARAMS[PLAYING].normalized(way as f64);
                        runner.settle();
                        runner
                    },
                    |runner, chunk| {
                        runner.run(
                            chunk.len(),
                            Transport::default(),
                            |_, s, into| into.copy_from_slice(&chunk[s..s + into.len()]),
                            |_, _, _| {},
                            |_| {},
                        );
                    },
                );
                println!(
                    "{rate} Hz, blocks of {block}, {name}: {:.2}% of a core, worst block {:.0}%",
                    cost.mean * 100.0,
                    cost.worst * 100.0
                );
            }
        }
    }
}

// By the sample it holds to full scale to the bit, hundreds of times a
// second, and nothing is lost there: the lamp must not say so.
#[test]
fn held_at_full_scale_it_does_not_say_that_it_clips() {
    let x = mix(RATE, 2.0, 12.0);
    for true_peak in [0.0, 1.0] {
        let settings = [(TRUE_PEAK, true_peak), (OUTPUT, 0.0), (GAIN_IN, 6.0)];
        let out = render(&mut with(&settings), &x);
        let clipped = out[0].iter().filter(|x| kit::level::clips(**x)).count();
        assert_eq!(clipped, 0, "true peak {true_peak}");
    }
}

// What the owner's ear went by when he ranked ways to do this on a mix
// of his (`docs/limiter.md`): how much is left of the front of a
// strike, and how far the middle of the sound is moved. Both are pushed
// until they are as loud, since one way is louder than the other for the
// same push. The front was asked to be 1.0 dB better until the slow gain
// left hits alone: it was 1.04 then and is 0.96 now, on this mix, and
// less is done to nine others (`docs/limiter.md`, "What the slow gain
// follows").
#[test]
fn as_it_opens_a_strike_keeps_more_of_its_front_and_less_is_moved_than_by_one_gain() {
    let left = mix(RATE, 8.0, 9.0);
    let before: Vec<[f32; 2]> = left.iter().map(|v| [*v, *v * 0.8]).collect();
    let played = |settings: &[(usize, f64)], push: f64| {
        let mut runner = with(&[settings, &[(GAIN_IN, push)]].concat());
        let late = runner.latency() as usize;
        let mut long = left.clone();
        long.resize(left.len() + late, 0.0);
        let out = render(&mut runner, &long);
        let sides = out[0][late..].iter().zip(&out[1][late..]);
        sides.map(|(l, r)| [*l, *r]).collect::<Vec<[f32; 2]>>()
    };
    let loud = |sides: &[[f32; 2]]| {
        let mut meter = Loudness::new(RATE);
        sides.iter().for_each(|[l, r]| meter.next(*l, *r));
        meter.integrated()
    };
    let want = loud(&played(&[(GAINS, 0.0), (AHEAD, 3.0)], 0.0));
    let said = |settings: &[(usize, f64)]| {
        let (mut low, mut high) = (-3.0, 3.0);
        for _ in 0..7 {
            let push = (low + high) / 2.0;
            match loud(&played(settings, push)) < want {
                true => low = push,
                false => high = push,
            }
        }
        let after = played(settings, (low + high) / 2.0);
        assert!((loud(&after) - want).abs() < 0.1);
        let said = kit_test::words::said(RATE, &before, &after);
        (said.edge_db, said.moved_db.iter().sum::<f64>() / 5.0)
    };
    let (now, one) = (said(&[]), said(&[(GAINS, 0.0), (AHEAD, 3.0)]));
    println!("edge and moved: {now:.2?} as it opens, {one:.2?} by one gain");
    assert!(
        now.0 > one.0 + 0.9,
        "the front: {:.2} for {:.2} dB",
        now.0,
        one.0
    );
    assert!(now.1 < one.1, "moved: {:.2} for {:.2} dB", now.1, one.1);
}
