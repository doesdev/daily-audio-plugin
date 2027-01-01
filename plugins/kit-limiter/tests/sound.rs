//! What Kit Limiter promises: that it is the kit's three ridden bands
//! into the kit's ceiling and nothing else. Written before the code
//! that keeps each promise.

use kit::level::{db_to_gain, fraction_to_db, lean_told};
use kit::{Param, Plugin, Runner};
use kit_dsp::{BandRide, Ceiling, Loudness, Release, RideShape};
use kit_limiter::{
    AHEAD_MS, AUTO, BAND_LEVELS, CATCH, CATCH_OFF, CATCH_TRUE_PEAK, FALL, GAIN_IN, GAINS, HEAR,
    HEAR_LOW, HOLD, KitLimiter, LEAN, LOW_TO, MATCH, MIDDLE_TO, MIX, OUTPUT, OVER, OVER_DB, PACE,
    PLAYED, PUSH, RENDER, RIDE, RISE, ROUND, SIDES, STRIKES, TAKEN, TOGETHER,
};
use kit_test::signals;

const RATE: f32 = 48_000.0;
const BLOCK: usize = 256;
// A loud mix's pushes, and the ceiling a decibel down.
const LOUD: [(usize, f64); 4] = [
    (PUSH, 4.1),
    (PUSH + 1, -0.5),
    (PUSH + 2, 2.2),
    (OUTPUT, -1.0),
];

fn started(rate: f32, rendering: bool, settings: &[(usize, f64)]) -> Runner<KitLimiter> {
    let mut runner = Runner::<KitLimiter>::new(rate, BLOCK);
    for &(index, plain) in LOUD.iter().chain(settings) {
        let p: &Param = &KitLimiter::PARAMS[index];
        runner.params[index] = p.normalized(plain);
    }
    runner.set_rendering(rendering);
    runner.settle();
    runner
}

fn with(settings: &[(usize, f64)]) -> Runner<KitLimiter> {
    started(RATE, false, settings)
}

fn mix(rate: f32, seconds: f32, over: f32) -> Vec<f32> {
    let gain = db_to_gain(over);
    signals::made_mix(rate, seconds)
        .into_iter()
        .map(|v| v * gain)
        .collect()
}

fn render(runner: &mut Runner<KitLimiter>, x: &[f32]) -> Vec<Vec<f32>> {
    let other: Vec<f32> = x.iter().map(|v| v * 0.8).collect();
    runner.render(&[x.to_vec(), other], x.len(), BLOCK)
}

fn true_peak(rate: f32, out: &[Vec<f32>]) -> f32 {
    let mut meter = Loudness::new(rate);
    out[0]
        .iter()
        .zip(&out[1])
        .for_each(|(l, r)| meter.next(*l, *r));
    meter.true_peak()
}

fn level_of(x: &[f32], hz: f64) -> f64 {
    let n = ((x.len() as f64 * hz / RATE as f64).floor() * RATE as f64 / hz) as usize;
    let (s, c) = x[..n]
        .iter()
        .enumerate()
        .fold((0.0, 0.0), |(s, c), (i, v)| {
            let a = std::f64::consts::TAU * hz * i as f64 / RATE as f64;
            (s + *v as f64 * a.sin(), c + *v as f64 * a.cos())
        });
    2.0 * (s * s + c * c).sqrt() / n as f64
}

fn tones(n: usize, parts: &[(f64, f64)]) -> Vec<f32> {
    (0..n)
        .map(|i| {
            parts
                .iter()
                .map(|(hz, level)| {
                    level * (std::f64::consts::TAU * hz * i as f64 / RATE as f64).sin()
                })
                .sum::<f64>() as f32
        })
        .collect()
}

#[test]
fn it_is_the_kits_bands_and_the_kits_ceiling_in_a_row_to_the_last_bit() {
    let x = mix(RATE, 1.0, 6.0);
    for (catch, auto, sides, gains, strikes) in [
        (0, false, 100.0, 1, 50.0),
        (1, false, 100.0, 0, 50.0),
        (2, false, 100.0, 1, 50.0),
        (2, true, 100.0, 0, 0.0),
        (2, true, 100.0, 1, 0.0),
        (1, true, 30.0, 1, 100.0),
    ] {
        let out = render(
            &mut with(&[
                (CATCH, catch as f64),
                (AUTO, auto as u8 as f64),
                (SIDES, sides),
                (GAINS, gains as f64),
                (STRIKES, strikes),
                (RIDE, 80.0),
                (ROUND, 20.0),
                (RISE, 1.0),
                (FALL, 200.0),
                (HOLD, 50.0),
                (PACE, 300.0),
                (PACE + 2, 50.0),
                (TOGETHER, 40.0),
                (LOW_TO, 300.0),
                (MIDDLE_TO, 4000.0),
            ]),
            &x,
        );
        // The plugin starts the bands at rest and sets them at the
        // first block, and at each block tends them.
        let mut bands = BandRide::new(RATE, &RideShape::default());
        // A setting as the plugin reads it, back from the host's.
        let read = |i: usize, plain: f64| {
            let p = &KitLimiter::PARAMS[i];
            p.plain(p.normalized(plain)) as f32
        };
        let top = db_to_gain(-1.0);
        let shape = RideShape {
            borders: [read(LOW_TO, 300.0), read(MIDDLE_TO, 4000.0)],
            marks: std::array::from_fn(|band| {
                let (index, push) = LOUD[band];
                top * db_to_gain(-read(index, push))
            }),
            attack_ms: read(RISE, 1.0),
            release_ms: read(FALL, 200.0),
            how_far: read(RIDE, 80.0) / 100.0,
            dry: read(ROUND, 20.0) / 100.0,
            hold: read(HOLD, 50.0) / 100.0,
            paces: [(0, 300.0), (1, 100.0), (2, 50.0)]
                .map(|(b, pace)| read(PACE + b, pace) / 100.0),
            together: read(TOGETHER, 40.0) / 100.0,
        };
        let mut ceiling =
            (catch != CATCH_OFF).then(|| Ceiling::new(RATE, AHEAD_MS, catch == CATCH_TRUE_PEAK));
        if let Some(ceiling) = ceiling.as_mut() {
            ceiling.set_ceiling(top);
            ceiling.set_release(auto.then_some(Release::FOLLOWS));
            ceiling.set_link(sides as f32 / 100.0);
            ceiling.set_two(gains == 1);
            ceiling.set_strikes(strikes as f32 / 100.0);
        }
        for (i, v) in x.iter().enumerate() {
            if i % BLOCK == 0 {
                bands.set(&shape);
                bands.tend();
            }
            let (l, r) = bands.next(*v, v * 0.8);
            let want = ceiling.as_mut().map_or((l, r), |c| c.next(l, r));
            assert_eq!((out[0][i], out[1][i]), want, "catch {catch}, at {i}");
        }
    }
}

#[test]
fn caught_nothing_passes_the_ceiling_and_with_catch_off_it_says_how_far_it_goes_over() {
    let x = mix(RATE, 3.0, 0.0);
    for (drive, top) in [(6.0, -1.0), (18.0, -6.0)] {
        let settings = |catch: usize| [(CATCH, catch as f64), (GAIN_IN, drive), (OUTPUT, top)];
        for (auto, sides) in [(0.0, 100.0), (1.0, 100.0), (1.0, 0.0)] {
            let ways = [
                &settings(CATCH_TRUE_PEAK)[..],
                &[(AUTO, auto), (SIDES, sides)],
            ];
            let caught = render(&mut with(&ways.concat()), &x);
            assert!(
                true_peak(RATE, &caught) <= top as f32,
                "auto {auto}, {sides}%"
            );
        }
        let samples = render(&mut with(&settings(1)), &x);
        let highest = |out: &[Vec<f32>]| {
            20.0 * out
                .iter()
                .flatten()
                .fold(0.0f32, |m, v| m.max(v.abs()))
                .log10()
        };
        assert!(highest(&samples) <= top as f32);

        let mut loose = with(&settings(CATCH_OFF));
        let mut told = 0.0f64;
        let mut out = vec![Vec::new(); 2];
        for chunk in x.chunks(BLOCK) {
            let part = loose.render(&[chunk.to_vec(), chunk.to_vec()], chunk.len(), BLOCK);
            told = told.max(loose.meters()[OVER]);
            out.iter_mut().zip(part).for_each(|(o, p)| o.extend(p));
        }
        let over = highest(&out) - top as f32;
        assert!(over > 0.5, "nothing went over: {over:.2} dB");
        assert!((told as f32 * OVER_DB - over).abs() < 0.02);
        // Nothing is caught, so nothing is said to be.
        assert_eq!(loose.meters()[TAKEN], 1.0);
    }
}

#[test]
fn as_it_opens_a_sound_under_full_scale_goes_through_as_it_came() {
    // By the sample: by true peak the catch first takes off the very
    // top of the band.
    let x = mix(RATE, 1.0, -0.1);
    let mut runner = Runner::<KitLimiter>::new(RATE, BLOCK);
    runner.params[CATCH] = KitLimiter::PARAMS[CATCH].normalized(1.0);
    runner.settle();
    let late = runner.latency() as usize;
    let padded: Vec<f32> = x.iter().copied().chain(vec![0.0; late]).collect();
    let out = runner.render(&[padded.clone(), padded], x.len() + late, BLOCK);
    assert_eq!(&out[0][late..], &x[..]);
}

#[test]
fn the_latency_it_tells_is_the_latency_it_has_and_with_catch_off_it_is_the_bands_own() {
    let bands = BandRide::new(RATE, &RideShape::default()).delay();
    for catch in 0..3 {
        let mut runner = with(&[(CATCH, catch as f64)]);
        let late = runner.latency() as usize;
        assert_eq!(late == bands, catch == CATCH_OFF, "{late}");
        let mut x = vec![0.0f32; late + 4096];
        x[100] = 0.25;
        let out = render(&mut runner, &x);
        let at = (0..x.len())
            .max_by(|&a, &b| out[0][a].abs().total_cmp(&out[0][b].abs()))
            .unwrap();
        assert_eq!(at, 100 + late, "catch {catch}");
    }
}

#[test]
fn a_low_note_over_its_mark_is_ridden_down_and_hold_gives_it_its_place_back() {
    let n = 14 * RATE as usize;
    let x = tones(n, &[(60.0, 0.9), (1000.0, 0.05)]);
    let beside = |x: &[f32]| {
        let tail = &x[n - RATE as usize..];
        20.0 * (level_of(tail, 60.0) / level_of(tail, 1000.0)).log10()
    };
    for (hold, moved) in [(0.0, true), (100.0, false)] {
        let mut runner = with(&[
            (PUSH, 9.0),
            (OUTPUT, 0.0),
            (HOLD, hold),
            (ROUND, 0.0),
            (CATCH, 0.0),
        ]);
        let by = beside(&render(&mut runner, &x)[0]) - beside(&x);
        // Told against the whole, nearly all of which is the low note:
        // it is the middle that is told as standing higher.
        let middle = runner.meters()[LEAN + 1];
        match moved {
            true => assert!(by < -3.0 && middle > lean_told(3.0), "{by:.2}, {middle:.3}"),
            false => assert!(
                by.abs() < 1.0 && middle < lean_told(1.0),
                "{by:.2}, {middle:.3}"
            ),
        }
    }
}

#[test]
fn a_band_pushed_harder_is_ridden_harder() {
    let x = tones(2 * RATE as usize, &[(60.0, 0.5), (1000.0, 0.5)]);
    let taken = |push: f64| {
        let mut runner = with(&[(PUSH, push), (OUTPUT, 0.0), (GAIN_IN, 3.0)]);
        render(&mut runner, &x);
        let m = runner.meters();
        fraction_to_db(m[BAND_LEVELS]) - fraction_to_db(m[BAND_LEVELS + 1])
    };
    assert!(taken(9.0) > taken(0.0) + 3.0);
}

#[test]
fn each_band_can_be_heard_alone() {
    let all = [60.0, 1000.0, 9000.0];
    let x = tones(RATE as usize, &all.map(|hz| (hz, 0.3)));
    for (band, own) in all.into_iter().enumerate() {
        let out = render(&mut with(&[(HEAR, (HEAR_LOW + band) as f64)]), &x);
        for hz in all {
            let db = 20.0 * (level_of(&out[0][x.len() / 2..], hz) / 0.3).log10();
            assert_eq!(db > -1.0, hz == own, "band {band}, {hz} Hz: {db:.1} dB");
            assert!(hz == own || db < -30.0, "band {band}, {hz} Hz: {db:.1} dB");
        }
    }
}

#[test]
fn what_was_taken_and_what_went_out_add_up_to_what_went_in() {
    let x = mix(RATE, 1.0, 6.0);
    let mut runner = with(&[]);
    let late = runner.latency() as usize;
    let out = render(&mut runner, &x);
    let taken = render(&mut with(&[(HEAR, 1.0)]), &x);
    for i in late..x.len() {
        assert!((out[0][i] + taken[0][i] - x[i - late]).abs() < 1e-5);
    }
}

#[test]
fn matched_it_goes_out_no_louder_than_it_came_in() {
    let x = mix(RATE, 6.0, -12.0);
    let loud = |x: &[f32]| {
        let tail = &x[x.len() - 2 * RATE as usize..];
        (tail.iter().map(|v| v * v).sum::<f32>() / tail.len() as f32).sqrt()
    };
    let left = render(&mut with(&[(GAIN_IN, 12.0)]), &x);
    let matched = render(&mut with(&[(GAIN_IN, 12.0), (MATCH, 1.0)]), &x);
    assert!(loud(&left[0]) > 1.5 * loud(&x));
    assert!((loud(&matched[0]) / loud(&x) - 1.0).abs() < 0.05);
}

#[test]
fn at_no_mix_what_is_heard_is_the_sound_as_driven_and_the_ceiling_still_holds() {
    let x = mix(RATE, 1.0, 6.0);
    for by_hand in [0.0, 50.0] {
        let out = render(&mut with(&[(MIX, by_hand)]), &x);
        assert!(true_peak(RATE, &out) <= -1.0, "mix {by_hand}");
    }
    let mut loose = with(&[(MIX, 0.0), (CATCH, 0.0)]);
    let late = loose.latency() as usize;
    let out = render(&mut loose, &x);
    let worst = out[0][late..]
        .iter()
        .zip(&x)
        .map(|(a, b)| (a - b).abs())
        .fold(0.0, f32::max);
    assert!(worst < 1e-5, "{worst}");
}

// At 96 kHz the catch played is made cheaper than the one a render at
// Best gets, which can also be heard before it is made.
#[test]
fn a_render_at_best_takes_the_finest_catch_and_can_be_heard_first() {
    let rate = 96_000.0;
    let x = mix(rate, 0.5, 6.0);
    let run = |rendering: bool, render_at: f64, played: f64| {
        let mut runner = started(rate, rendering, &[(RENDER, render_at), (PLAYED, played)]);
        let out = render(&mut runner, &x);
        (runner.latency(), out)
    };
    let (played, best) = (run(false, 0.0, 0.0), run(true, 0.0, 0.0));
    assert!(played != best);
    assert_eq!(run(true, 1.0, 0.0), played);
    assert_eq!(run(false, 0.0, 1.0), best);
    assert!(true_peak(rate, &best.1) <= -1.0);
}

// Not a check: what it costs to play, printed, on a sound over its
// marks and the ceiling all the time.
// `cargo test --release -p kit-limiter what_each_catch_costs_to_play -- --ignored --nocapture`
#[test]
#[ignore]
fn what_each_catch_costs_to_play() {
    for rate in [48_000.0f32, 96_000.0] {
        let hot = mix(rate, 2.0, 9.0);
        for (catch, name) in kit_limiter::CATCHES.iter().enumerate() {
            let cost = kit_test::budget::cost(
                rate,
                BLOCK,
                &hot,
                || started(rate, false, &[(CATCH, catch as f64)]),
                |runner, chunk| {
                    runner.run(
                        chunk.len(),
                        kit::Transport::default(),
                        |_, s, into| into.copy_from_slice(&chunk[s..s + into.len()]),
                        |_, _, _| {},
                        |_| {},
                    );
                },
            );
            println!(
                "{rate} Hz, {name}: {:.2}% of a core, worst block {:.0}%",
                cost.mean * 100.0,
                cost.worst * 100.0
            );
        }
    }
}

// An editor looks a few times for every ten blocks or so. What it is
// shown is the most that was taken since, not the least.
#[test]
fn what_the_catch_took_between_two_looks_is_not_lost_to_the_blocks_it_took_nothing_in() {
    let mut runner = with(&[(RIDE, 0.0), (OUTPUT, -6.0)]);
    let row = &KitLimiter::METERS[TAKEN];
    let hum = |i: usize| (i as f32 * 0.03).sin();
    // Loud for a moment, then well under the ceiling for longer than
    // the gain takes to come back.
    let x: Vec<f32> = (0..BLOCK * 600)
        .map(|i| hum(i) * if i < BLOCK * 20 { 1.0 } else { 0.1 })
        .collect();
    let mut told = Vec::new();
    for piece in x.as_chunks::<BLOCK>().0 {
        runner.render(&[piece.to_vec(), piece.to_vec()], BLOCK, BLOCK);
        told.push(runner.meters()[TAKEN]);
    }
    let least = told.iter().skip(1).copied().fold(1.0, f64::min);
    assert!(least < 0.95, "it took {least} of a meter");
    assert!(*told.last().expect("some") > 0.999, "and then nothing");
    let kept = told.iter().skip(1).map(|&t| row.kept(t)).max();
    let shown = row.from_kept(kept.expect("some")).expect("told");
    assert!((shown - least).abs() < 1e-9, "{shown} for {least}");
}
