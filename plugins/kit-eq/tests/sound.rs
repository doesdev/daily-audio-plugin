//! What Kit EQ promises: that it is the kit's equaliser and nothing
//! else. Written before the code that keeps each promise.

use kit::{
    EQ_BAND_SETTINGS, EQ_BYPASS, EQ_FOLLOWS, EQ_GAIN, EQ_HZ, EQ_KEYED, EQ_ON, EQ_Q, EQ_RANGE,
    EQ_SHAPE, EQ_THRESHOLD, Param, Plugin, Runner, Scope,
};
use kit_dsp::{Eq, EqBand, EqDynamic, EqShape, Twice};
use kit_eq::{
    BALANCE, BANDS, KitEq, LENGTH, LINEAR, LISTEN, MATCH, MID, MID_IN, MOVED, PHASE, PLAYED,
    RENDER, SIDE, SIDE_IN,
};
use kit_test::signals;
use std::sync::Arc;

const RATE: f32 = 48_000.0;

// A runner with each named setting at a value in its own terms, and
// started with them as a host starts a plugin with a project's.
fn with(settings: &[(usize, f64)]) -> Runner<KitEq> {
    let mut runner = Runner::<KitEq>::new(RATE, 256);
    for &(index, plain) in settings {
        let p: &Param = &KitEq::PARAMS[index];
        runner.params[index] = p.normalized(plain);
    }
    runner.settle();
    runner
}

// The settings of band `n` (from 0): on, and whatever `more` says.
fn band(n: usize, more: &[(usize, f64)]) -> Vec<(usize, f64)> {
    let at = BANDS + n * EQ_BAND_SETTINGS;
    std::iter::once((at + EQ_ON, 1.0))
        .chain(more.iter().map(|&(field, plain)| (at + field, plain)))
        .collect()
}

fn both(runner: &mut Runner<KitEq>, input: &[f32]) -> Vec<f32> {
    let sides = [input.to_vec(), input.to_vec()];
    runner.render(&sides, input.len(), 256).remove(0)
}

fn rms(x: &[f32]) -> f32 {
    (x.iter().map(|s| s * s).sum::<f32>() / x.len().max(1) as f32).sqrt()
}

fn db(ratio: f32) -> f32 {
    20.0 * ratio.max(1e-12).log10()
}

#[test]
fn it_is_the_kits_equaliser_sample_for_sample() {
    let mut settings = band(0, &[(EQ_SHAPE, 3.0), (EQ_HZ, 80.0)]);
    settings.extend(band(1, &[(EQ_HZ, 2400.0), (EQ_GAIN, 6.0), (EQ_Q, 1.2)]));
    settings.extend(band(
        2,
        &[(EQ_SHAPE, 2.0), (EQ_HZ, 9000.0), (EQ_GAIN, -4.0)],
    ));
    let sound = signals::white(RATE, 0.25);
    let ours = both(&mut with(&settings), &sound);

    let mut eq = Eq::new(RATE);
    let shapes = [
        (EqShape::LowCut, 80.0, 0.0, 0.71),
        (EqShape::Bell, 2400.0, 6.0, 1.2),
        (EqShape::HighShelf, 9000.0, -4.0, 0.71),
    ];
    for (n, (shape, hz, gain_db, q)) in shapes.into_iter().enumerate() {
        let band = EqBand {
            on: true,
            shape,
            hz,
            gain_db,
            q,
            ..EqBand::default()
        };
        eq.set(n, &band);
    }
    eq.settle();
    for (i, (x, y)) in sound.iter().zip(&ours).enumerate() {
        let (want, _) = eq.next(*x, *x);
        assert!((want - y).abs() < 1e-6, "sample {i}: {y}, the kit's {want}");
    }
}

#[test]
fn a_band_bypassed_is_the_sound_without_it() {
    let lift = [(EQ_HZ, 2400.0), (EQ_GAIN, 9.0)];
    let cut = band(1, &[(EQ_SHAPE, 3.0), (EQ_HZ, 200.0)]);
    let sound = signals::white(RATE, 0.25);

    let mut bypassed = band(0, &[lift[0], lift[1], (EQ_BYPASS, 1.0)]);
    bypassed.extend(cut.clone());
    // Taken away altogether, with the other band where it was.
    let mut gone = vec![(BANDS + EQ_HZ, 2400.0), (BANDS + EQ_GAIN, 9.0)];
    gone.extend(cut.clone());
    assert_eq!(
        both(&mut with(&bypassed), &sound),
        both(&mut with(&gone), &sound)
    );
    // And it is not the sound with it.
    let mut there = band(0, &lift);
    there.extend(cut);
    assert!(rms(&both(&mut with(&there), &sound)) > 1.2 * rms(&both(&mut with(&gone), &sound)));
}

#[test]
fn the_editor_can_ask_to_hear_one_band_alone_and_match_stands_aside() {
    let mut settings = band(0, &[(EQ_HZ, 1000.0), (EQ_GAIN, 6.0), (EQ_Q, 2.0)]);
    settings.push((MATCH, 1.0));
    let mut runner = with(&settings);
    let scope = Arc::new(Scope::default());
    runner.watch(scope.clone());
    let tone = |hz: f32| -> Vec<f32> {
        (0..48_000)
            .map(|i| 0.25 * (std::f32::consts::TAU * hz * i as f32 / RATE).sin())
            .collect()
    };
    let level = |runner: &mut Runner<KitEq>, hz: f32| {
        // Said again as an editor says it, once a second.
        scope.hear(1 << 8 | 1);
        db(rms(&both(runner, &tone(hz))[24_000..]) / rms(&tone(hz)))
    };
    // At its pitch the band is heard as lifted as it is: matching
    // would otherwise turn a narrow window up to the whole sound's
    // level.
    let (at, far) = (level(&mut runner, 1000.0), level(&mut runner, 100.0));
    assert!((at - 6.0).abs() < 0.3, "{at} dB at its pitch");
    assert!(far < -24.0, "{far} dB a decade under");
    // Told to stop, the whole sound is back, matched.
    scope.hear(0);
    // Match takes a few seconds to find the level again.
    let _ = (0..4).map(|_| both(&mut runner, &tone(100.0))).count();
    let whole = db(rms(&both(&mut runner, &tone(100.0))[24_000..]) / rms(&tone(100.0)));
    assert!(whole.abs() < 0.3, "{whole} dB once it stops");
}

// Both sides of what comes out for a left and a right going in.
fn sides(runner: &mut Runner<KitEq>, left: &[f32], right: &[f32]) -> (Vec<f32>, Vec<f32>) {
    let mut out = runner.render(&[left.to_vec(), right.to_vec()], left.len(), 256);
    let right = out.remove(1);
    (out.remove(0), right)
}

#[test]
fn listening_to_a_half_plays_that_half_after_the_bands() {
    let sound = signals::white(RATE, 0.25);
    let other: Vec<f32> = sound.iter().rev().copied().collect();
    let lift = band(0, &[(EQ_HZ, 1000.0), (EQ_GAIN, 6.0)]);
    let (l, r) = sides(&mut with(&lift), &sound, &other);

    let mut mid = lift.clone();
    mid.push((LISTEN, 1.0));
    let (ml, mr) = sides(&mut with(&mid), &sound, &other);
    let mut side = lift.clone();
    side.push((LISTEN, 2.0));
    let (sl, sr) = sides(&mut with(&side), &sound, &other);
    // The halves are eased to over a few tens of milliseconds.
    for i in 24_000..sound.len() {
        // The middle is the same on both sides; the sides are one
        // the other way up; and the two together are the sound.
        assert!((ml[i] - mr[i]).abs() < 1e-5 && (sl[i] + sr[i]).abs() < 1e-5);
        assert!((ml[i] + sl[i] - l[i]).abs() < 1e-5, "sample {i}");
        assert!((mr[i] + sr[i] - r[i]).abs() < 1e-5, "sample {i}");
    }
}

#[test]
fn balance_turns_one_half_down_and_leaves_the_other() {
    let sound = signals::white(RATE, 0.25);
    let other: Vec<f32> = sound.iter().rev().copied().collect();
    let half = |x: &(Vec<f32>, Vec<f32>), sign: f32| -> f32 {
        // Once the halves have been eased to.
        let halved = x.0.iter().zip(&x.1).skip(9600);
        rms(&halved
            .map(|(l, r)| 0.5 * (l + sign * r))
            .collect::<Vec<_>>())
    };
    let plain = sides(&mut with(&[]), &sound, &other);
    // All the way to the middle, there are no sides left.
    let narrow = sides(&mut with(&[(BALANCE, -100.0)]), &sound, &other);
    assert!(db(half(&narrow, -1.0) / half(&plain, -1.0)) < -80.0);
    assert!(db(half(&narrow, 1.0) / half(&plain, 1.0)).abs() < 0.01);
    let wide = sides(&mut with(&[(BALANCE, 100.0)]), &sound, &other);
    assert!(db(half(&wide, 1.0) / half(&plain, 1.0)) < -80.0);
    assert!(db(half(&wide, -1.0) / half(&plain, -1.0)).abs() < 0.01);
}

#[test]
fn its_meters_say_how_loud_each_half_came_in_and_goes_out() {
    // A sound in the middle alone, with the middle cut 12 dB.
    let sound = signals::white(RATE, 0.25);
    let mut settings = band(0, &[(EQ_SHAPE, 7.0), (EQ_HZ, 1000.0), (EQ_GAIN, 0.0)]);
    settings.push((kit_eq::OUTPUT, -12.0));
    let mut runner = with(&settings);
    both(&mut runner, &sound);
    let m = runner.meters();
    assert!(
        m[MID_IN] > 0.5 && m[SIDE_IN] < 0.01,
        "{} {}",
        m[MID_IN],
        m[SIDE_IN]
    );
    assert!(m[SIDE] < 0.01);
    // Twelve dB of the sixty a meter shows.
    assert!(
        (m[MID_IN] - m[MID] - 0.2).abs() < 0.02,
        "{} {}",
        m[MID_IN],
        m[MID]
    );
}

// The kit's equaliser in linear phase, 85 ms, with a bell that stays
// and a bell that follows the level: with a long filter for that
// one (`slots` of 1) or with it left to run as a filter after.
fn linear_with_a_following_band(slots: usize, sound: &[f32]) -> Vec<f32> {
    let mut eq = match slots {
        0 => Eq::linear(RATE, 85),
        _ => Eq::linear_dynamic(RATE, 85, slots),
    };
    let stays = EqBand {
        on: true,
        hz: 400.0,
        gain_db: 4.0,
        q: 0.71,
        ..EqBand::default()
    };
    let follows = EqBand {
        on: true,
        hz: 3000.0,
        q: 2.0,
        dynamic: Some(EqDynamic {
            threshold_db: -50.0,
            range_db: -9.0,
            // As a band of the plugin starts.
            release_ms: 150.0,
            ..EqDynamic::default()
        }),
        ..EqBand::default()
    };
    eq.set(0, &stays);
    eq.set(1, &follows);
    eq.settle();
    sound.iter().map(|x| eq.next(*x, *x).0).collect()
}

fn a_following_band(linear: bool, render: f64) -> Vec<(usize, f64)> {
    let mut settings = band(0, &[(EQ_HZ, 400.0), (EQ_GAIN, 4.0)]);
    settings.extend(band(
        1,
        &[
            (EQ_HZ, 3000.0),
            (EQ_Q, 2.0),
            (EQ_FOLLOWS, 1.0),
            (EQ_THRESHOLD, -50.0),
            (EQ_RANGE, -9.0),
        ],
    ));
    settings.extend([(PHASE, 1.0), (LENGTH, 1.0), (RENDER, render)]);
    settings.push((LINEAR + 1, if linear { 1.0 } else { 0.0 }));
    settings
}

// The furthest two sounds are apart at any sample.
fn apart(a: &[f32], b: &[f32]) -> f32 {
    assert_eq!(a.len(), b.len());
    a.iter()
        .zip(b)
        .map(|(x, y)| (x - y).abs())
        .fold(0.0, f32::max)
}

#[test]
fn a_band_that_follows_the_level_is_linear_when_it_is_set_to_be() {
    let sound = signals::white(RATE, 0.25);
    let (filtered, linear) = (
        linear_with_a_following_band(0, &sound),
        linear_with_a_following_band(1, &sound),
    );
    assert!(apart(&filtered, &linear) > 1e-3, "the two ways differ");
    // Set linear, it has a long filter of its own.
    let set = both(&mut with(&a_following_band(true, 0.0)), &sound);
    assert_eq!(apart(&set, &linear), 0.0);
    // Not set, it runs as a filter after the rest.
    let unset = both(&mut with(&a_following_band(false, 0.0)), &sound);
    assert_eq!(apart(&unset, &filtered), 0.0);
}

#[test]
fn a_render_at_best_makes_every_following_band_linear_and_is_no_later() {
    let sound = signals::white(RATE, 0.25);
    let rendered = |render: f64| {
        let mut runner = with(&a_following_band(false, render));
        let late = runner.latency();
        runner.set_rendering(true);
        assert_eq!(runner.latency(), late, "a render is no later");
        both(&mut runner, &sound)
    };
    // Best: linear, though the band is not set to be.
    let best = rendered(0.0);
    assert_eq!(apart(&best, &linear_with_a_following_band(1, &sound)), 0.0);
    // As playing: as it was heard.
    let same = rendered(1.0);
    assert_eq!(apart(&same, &linear_with_a_following_band(0, &sound)), 0.0);
}

#[test]
fn played_as_rendered_every_following_band_is_linear_and_is_no_later() {
    let sound = signals::white(RATE, 0.25);
    let settings = a_following_band(false, 0.0);
    let late = with(&settings).latency();
    let played = [settings, vec![(PLAYED, 1.0)]].concat();
    let mut runner = with(&played);
    assert_eq!(runner.latency(), late, "it is no later");
    let heard = both(&mut runner, &sound);
    assert_eq!(apart(&heard, &linear_with_a_following_band(1, &sound)), 0.0);
}

// One more band set to follow the level needs one more long filter when
// that is what is played, and the host is asked to start it again.
#[test]
fn played_as_rendered_another_following_band_asks_for_another_start() {
    let settings = [a_following_band(false, 0.0), vec![(PLAYED, 1.0)]].concat();
    let mut runner = with(&settings);
    assert!(!runner.unsettled());
    for (index, plain) in band(2, &[(EQ_FOLLOWS, 1.0)]) {
        runner.params[index] = KitEq::PARAMS[index].normalized(plain);
    }
    assert!(runner.unsettled());
}

// A narrow cut near the top, where a band strays most from its curve.
fn near_the_top() -> (Vec<(usize, f64)>, EqBand) {
    let settings = band(0, &[(EQ_HZ, 18_000.0), (EQ_GAIN, -9.0), (EQ_Q, 4.0)]);
    let it = EqBand {
        on: true,
        hz: 18_000.0,
        gain_db: -9.0,
        q: 4.0,
        ..EqBand::default()
    };
    (settings, it)
}

#[test]
fn a_render_at_best_runs_the_bands_at_twice_the_rate_and_says_how_late() {
    let sound = signals::white(RATE, 0.25);
    let (mut settings, it) = near_the_top();
    let mut runner = with(&settings);
    assert_eq!(runner.latency(), 0);
    runner.set_rendering(true);
    // The kit's pair at twice the rate, with a render's filter.
    let (mut eq, mut twice) = (Eq::new(2.0 * RATE), Twice::new(true));
    eq.set(0, &it);
    eq.settle();
    assert_eq!(runner.latency() as usize, twice.delay());
    let want: Vec<f32> = sound
        .iter()
        .map(|x| twice.next((*x, *x), |l, r| eq.next(l, r)).0)
        .collect();
    assert_eq!(apart(&both(&mut runner, &sound), &want), 0.0);

    // As rendered, it is what is played.
    let mut played = with(&[settings.clone(), vec![(PLAYED, 1.0)]].concat());
    assert_eq!(played.latency() as usize, twice.delay());
    assert_eq!(apart(&both(&mut played, &sound), &want), 0.0);

    // As playing, a render is what was heard, and no later.
    settings.push((RENDER, 1.0));
    let mut same = with(&settings);
    let heard = both(&mut with(&settings), &sound);
    same.set_rendering(true);
    assert_eq!(same.latency(), 0);
    assert_eq!(apart(&both(&mut same, &sound), &heard), 0.0);
}

#[test]
fn twice_the_rate_is_for_a_render_as_filters_at_the_two_low_rates_only() {
    let (settings, _) = near_the_top();
    let late = |rate: f32, more: &[(usize, f64)]| {
        let mut runner = Runner::<KitEq>::new(rate, 256);
        for &(index, plain) in settings.iter().chain(more) {
            runner.params[index] = KitEq::PARAMS[index].normalized(plain);
        }
        runner.settle();
        let playing = runner.latency();
        runner.set_rendering(true);
        (playing, runner.latency())
    };
    let twice = Twice::new(true).delay() as u32;
    assert_eq!(late(44_100.0, &[]), (0, twice));
    assert_eq!(late(48_000.0, &[]), (0, twice));
    // Higher, the curve is near enough as it is.
    assert_eq!(late(88_200.0, &[]), (0, 0));
    assert_eq!(late(96_000.0, &[]), (0, 0));
    // In linear phase the curve is as drawn already: a render is as
    // late as playing was.
    let linear = late(48_000.0, &[(PHASE, 1.0)]);
    assert!(linear.0 > 0 && linear.0 == linear.1);
}

#[test]
fn with_no_band_on_it_gives_back_what_it_was_given() {
    let sound = signals::sung(RATE);
    let out = both(&mut with(&[]), &sound);
    assert_eq!(out, sound);
}

#[test]
fn in_linear_phase_it_is_late_by_its_length_and_says_so() {
    // Linear, at the shortest length: 40 ms.
    let mut settings = band(0, &[(EQ_HZ, 1000.0), (EQ_GAIN, 6.0)]);
    settings.extend([(PHASE, 1.0), (LENGTH, 0.0)]);
    let mut runner = with(&settings);
    let late = runner.latency() as usize;
    assert_eq!(late, Eq::linear(RATE, 40).latency());
    assert!(late > 0);

    let mut click = vec![0.0f32; late * 3];
    click[100] = 0.5;
    let out = both(&mut runner, &click);
    let peak = (0..out.len())
        .max_by(|&a, &b| out[a].abs().total_cmp(&out[b].abs()))
        .unwrap_or(0);
    assert_eq!(
        peak,
        100 + late,
        "a click comes out as late as the host is told"
    );

    // As filters there is no latency at all.
    assert_eq!(with(&band(0, &[(EQ_GAIN, 6.0)])).latency(), 0);
}

#[test]
fn match_holds_the_level_however_much_a_band_lifts() {
    let mut settings = band(0, &[(EQ_SHAPE, 2.0), (EQ_HZ, 1000.0), (EQ_GAIN, 12.0)]);
    // Two seconds of quiet noise, judged over the second one.
    let sound: Vec<f32> = signals::white(RATE, 2.0).iter().map(|x| x * 0.1).collect();
    const FROM: usize = RATE as usize;
    let lifted = db(rms(&both(&mut with(&settings), &sound)[FROM..]) / rms(&sound[FROM..]));
    settings.push((MATCH, 1.0));
    let held = db(rms(&both(&mut with(&settings), &sound)[FROM..]) / rms(&sound[FROM..]));
    assert!(lifted > 6.0, "unmatched it is {lifted} dB louder");
    assert!(held.abs() < 1.0, "matched it is {held} dB off");
}

#[test]
fn a_keyed_band_moves_for_the_sidechain_and_says_how_far() {
    let settings = band(
        0,
        &[
            (EQ_HZ, 1000.0),
            (EQ_FOLLOWS, 1.0),
            (EQ_THRESHOLD, -60.0),
            (EQ_RANGE, -12.0),
            (EQ_KEYED, 1.0),
        ],
    );
    let quiet = vec![0.0f32; RATE as usize / 2];
    let loud = signals::sine(RATE, 0.5, 1000.0, 0.5);

    // The sound itself loud and nothing on the sidechain: it stays.
    let mut runner = with(&settings);
    runner.render(&[loud.clone(), loud.clone()], loud.len(), 256);
    assert!((runner.meters()[MOVED] - 0.5).abs() < 0.01);

    // The sidechain loud: it moves, though the sound is silent.
    let mut runner = with(&settings);
    let sides = [quiet.clone(), quiet.clone(), loud.clone(), loud.clone()];
    runner.render(&sides, quiet.len(), 256);
    assert!(runner.meters()[MOVED] < 0.45, "{}", runner.meters()[MOVED]);
}

#[test]
fn the_editor_is_shown_the_sidechain_and_not_the_sound() {
    let n = RATE as usize / 2;
    let key = signals::sine(RATE, 0.5, 300.0, 0.25);
    let own = signals::sine(RATE, 0.5, 5000.0, 0.5);
    // In phase on both sides, and on the left alone at half the level.
    for (right, by) in [(key.clone(), 1.0), (vec![0.0; n], 0.5)] {
        let mut runner = with(&[]);
        let scope = Arc::new(Scope::default());
        runner.watch(scope.clone());
        runner.render(&[own.clone(), own.clone(), key.clone(), right], n, 256);
        let mut seen = Vec::new();
        assert!(scope.followed(4096, &mut seen));
        let want: Vec<f32> = key[n - 4096..].iter().map(|x| x * by).collect();
        let off = apart(&seen, &want);
        assert!(off < 1e-6, "{off} from what was routed there");
    }
}

#[test]
fn lifts_stacked_past_all_sense_stop_at_a_ceiling() {
    // Six bells of 30 dB on one pitch would be 180 dB.
    let settings: Vec<(usize, f64)> = (0..6)
        .flat_map(|n| band(n, &[(EQ_HZ, 1000.0), (EQ_GAIN, 30.0)]))
        .collect();
    let out = both(&mut with(&settings), &signals::sine(RATE, 0.2, 1000.0, 0.5));
    let peak = out.iter().fold(0.0f32, |m, s| m.max(s.abs()));
    assert!(peak <= 8.0, "it peaks at {peak}");
    // And a sound inside it is not touched: one bell of 12 dB.
    let one = band(0, &[(EQ_HZ, 1000.0), (EQ_GAIN, 12.0)]);
    let out = both(&mut with(&one), &signals::sine(RATE, 0.2, 1000.0, 0.5));
    let peak = out[4800..].iter().fold(0.0f32, |m, s| m.max(s.abs()));
    assert!((db(peak / 0.5) - 12.0).abs() < 0.1, "{peak}");
}

// Not a check: prints what When playing costs with eight bands at work,
// as filters and in linear phase with four of them following the level.
// `DAP_MEASURE=1 cargo test --release -p kit-eq what_eight -- --ignored --nocapture`
#[test]
#[ignore]
fn what_eight_bands_cost_played_as_rendered() {
    if std::env::var_os("DAP_MEASURE").is_none() {
        return;
    }
    let bands = |following: usize| -> Vec<(usize, f64)> {
        (0..8)
            .flat_map(|n| {
                let hz = 60.0 * 2.0f64.powi(n as i32);
                let follows = if n < following { 1.0 } else { 0.0 };
                band(
                    n,
                    &[
                        (EQ_HZ, hz),
                        (EQ_GAIN, 3.0),
                        (EQ_FOLLOWS, follows),
                        (EQ_THRESHOLD, -50.0),
                        (EQ_RANGE, -6.0),
                    ],
                )
            })
            .collect()
    };
    let linear = [bands(4), vec![(PHASE, 1.0), (LENGTH, 1.0)]].concat();
    for (name, settings) in [("as filters", bands(0)), ("linear phase", linear)] {
        println!("{name}");
        for line in kit_test::checks::cost_of_playing_as_rendered::<KitEq>(&settings) {
            println!("  {line}");
        }
    }
}
