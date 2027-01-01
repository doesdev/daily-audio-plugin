//! What Kit EQ promises: that it is the kit's equaliser and nothing
//! else. Written before the code that keeps each promise.

use kit::{
    EQ_ATTACK, EQ_BAND_SETTINGS, EQ_BELOW, EQ_BYPASS, EQ_FOLLOWS, EQ_GAIN, EQ_HZ, EQ_KEYED,
    EQ_MORE, EQ_ON, EQ_PLACE, EQ_Q, EQ_RANGE, EQ_REACH, EQ_RELATIVE, EQ_RELEASE, EQ_SHAPE,
    EQ_SLOPE, EQ_THRESHOLD, Param, Plugin, Runner, Scope,
};
use kit_dsp::{EQ_ANALOG_WAIT, Eq, EqBand, EqDynamic, EqShape, Twice};
use kit_eq::{
    AHEAD, AUTO_GAIN, BALANCE, BANDS, CURVE, EAR, FINDS, FLAT, FURTHER, GENTLE, HEARD, INVERT,
    KitEq, LEAN, LENGTH, LINEAR, LINEAR_FROM, LISTEN, LONGEST, MATCH, MID, MID_IN, MIXED_LENGTH,
    MORE, MOVED, NARROWS, OUTPUT, PAN, PHASE, PLAYED, RENDER, RENDER_LENGTH, RESOLUTION, SCALE,
    SIDE, SIDE_IN, SPREAD, STANDS, STANDS_KEY, STEEP, SUDDEN, UNIT,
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
fn a_band_is_heard_as_it_came_in_when_the_editor_asks_whatever_is_done_to_it() {
    let tone = signals::sine(RATE, 2.0, 1000.0, 0.1);
    let level = |out: &[f32]| rms(&out[48_000..]);
    let bell = band(0, &[(EQ_HZ, 1000.0), (EQ_GAIN, -18.0), (EQ_Q, 2.0)]);
    for (name, n, settings) in [("a bell", 1, bell), ("what stands out", 2, stood())] {
        let mut runner = with(&settings);
        let scope = Arc::new(Scope::default());
        runner.watch(scope.clone());
        scope.hear(1 << 8 | n);
        let after = db(level(&both(&mut runner, &tone)) / rms(&tone));
        scope.hear(kit::HEARS_IN | 1 << 8 | n);
        let before = db(level(&both(&mut runner, &tone)) / rms(&tone));
        println!("Kit EQ, {name}: {before:.2} dB as it came, {after:.2} after");
        assert!(before.abs() < 0.2, "{name}: {before}");
        assert!(after < -6.0, "{name}: {after}");
        // And as loud as is asked.
        scope.hear(kit::hears_db(12.0) | kit::HEARS_IN | 1 << 8 | n);
        let louder = db(level(&both(&mut runner, &tone)) / rms(&tone));
        assert!((louder - before - 12.0).abs() < 0.1, "{name}: {louder}");
    }
}

#[test]
fn what_a_band_takes_from_what_stands_out_is_heard_alone_in_any_phase() {
    // `stood` takes from a note at 1 kHz, and made narrow from no other. What
    // it takes is that note, and nothing of one far from it.
    let tones = [1000.0, 150.0].map(|hz| signals::sine(RATE, 2.0, hz, 0.1));
    for (phase, name) in [(0.0, "as filters"), (2.0, "in linear phase")] {
        let narrow = vec![(BANDS + EQ_BAND_SETTINGS + EQ_Q, 6.0), (PHASE, phase)];
        let settings = [stood(), narrow].concat();
        let level = |tone: &[f32], asks: u32| {
            let mut runner = with(&settings);
            let scope = Arc::new(Scope::default());
            runner.watch(scope.clone());
            scope.hear(asks);
            db(rms(&both(&mut runner, tone)[48_000..]) / rms(tone))
        };
        let [note, other] = tones
            .each_ref()
            .map(|tone| level(tone, kit::HEARS_CHANGE | 1 << 8 | 2));
        let left = level(&tones[0], 0);
        // What is left and what is taken are the whole of it.
        let whole = db(10f32.powf(note / 20.0) + 10f32.powf(left / 20.0));
        println!(
            "Kit EQ, {name}: {note:.2} dB of the note taken, {left:.2} left, {other:.1} of another"
        );
        assert!(note > -6.0 && whole.abs() < 0.5, "{name}: {note} {left}");
        assert!(other < -50.0, "{name}: {other}");
    }
}

#[test]
fn it_says_how_loud_it_came_in_and_goes_out_for_output_to_be_set_by() {
    let mut settings = band(0, &[(EQ_HZ, 1000.0), (EQ_GAIN, 6.0), (EQ_Q, 1.0)]);
    // On top of the bands, so it is no part of what they did.
    settings.push((OUTPUT, 3.0));
    let mut runner = with(&settings);
    let scope = Arc::new(Scope::default());
    runner.watch(scope.clone());
    assert_eq!(scope.matches(), None);
    let tone = signals::sine(RATE, 2.0, 1000.0, 0.1);
    both(&mut runner, &tone);
    let [came, goes] = scope.matches().expect("both are heard");
    assert!((goes - came - 6.0).abs() < 0.1, "{came} {goes}");
    // One band alone says nothing of the whole, nor does silence.
    scope.hear(1 << 8 | 1);
    both(&mut runner, &tone);
    assert_eq!(scope.matches(), None);
    scope.hear(0);
    both(&mut runner, &tone);
    assert!(scope.matches().is_some());
    both(&mut runner, &vec![0.0; 48_000]);
    assert_eq!(scope.matches(), None);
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
fn listening_to_the_left_or_the_right_plays_that_side_alone_after_the_bands() {
    let sound = signals::white(RATE, 0.25);
    let other: Vec<f32> = sound.iter().rev().copied().collect();
    let lift = band(0, &[(EQ_HZ, 1000.0), (EQ_GAIN, 6.0)]);
    let (l, r) = sides(&mut with(&lift), &sound, &other);
    for listen in [3.0, 4.0] {
        let alone = [&lift[..], &[(LISTEN, listen)]].concat();
        let (al, ar) = sides(&mut with(&alone), &sound, &other);
        let (whole, played, silent) = match listen == 3.0 {
            true => (&l, al, ar),
            false => (&r, ar, al),
        };
        for i in 24_000..sound.len() {
            assert!((played[i] - whole[i]).abs() < 1e-6, "sample {i}");
            assert!(silent[i].abs() < 1e-6, "sample {i}");
        }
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
// and a bell that follows the level: linear too, or left to run as a
// filter after.
fn linear_with_a_following_band(linear: bool, sound: &[f32]) -> Vec<f32> {
    let mut eq = match linear {
        true => Eq::linear_dynamic(RATE, 85, 1),
        false => Eq::linear(RATE, 85),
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
    settings.extend([(PHASE, 2.0), (LENGTH, 1.0), (RENDER, render)]);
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
        linear_with_a_following_band(false, &sound),
        linear_with_a_following_band(true, &sound),
    );
    assert!(apart(&filtered, &linear) > 1e-3, "the two ways differ");
    // Set linear, it has long filters of its own.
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
    assert_eq!(
        apart(&best, &linear_with_a_following_band(true, &sound)),
        0.0
    );
    // As playing: as it was heard.
    let same = rendered(1.0);
    assert_eq!(
        apart(&same, &linear_with_a_following_band(false, &sound)),
        0.0
    );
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
    assert_eq!(
        apart(&heard, &linear_with_a_following_band(true, &sound)),
        0.0
    );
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
    let linear = late(48_000.0, &[(PHASE, 2.0)]);
    assert!(linear.0 > 0 && linear.0 == linear.1);
}

#[test]
fn with_no_band_on_it_gives_back_what_it_was_given() {
    let sound = signals::sung(RATE);
    let out = both(&mut with(&[]), &sound);
    assert_eq!(out, sound);
}

#[test]
fn with_an_analog_phase_it_is_64_samples_late_and_a_render_is_what_was_heard() {
    // A steep cut near the top, which as filters turns what it lets by
    // furthest from how an analog one does.
    let mut settings = band(0, &[(EQ_SHAPE, 4.0), (EQ_HZ, 14_000.0), (EQ_SLOPE, 42.0)]);
    settings.extend(band(1, &[(EQ_HZ, 9000.0), (EQ_GAIN, 6.0)]));
    let sound = signals::sung(RATE);
    let filters = both(&mut with(&settings), &sound);
    settings.push((PHASE, 1.0));
    let mut runner = with(&settings);
    assert_eq!(runner.latency() as usize, EQ_ANALOG_WAIT);
    let heard = both(&mut runner, &sound);
    // It is the kit's, with nothing of its own.
    let mut eq = Eq::analog(RATE);
    let shape = |shape, hz, gain_db, slope| EqBand {
        on: true,
        shape,
        hz,
        gain_db,
        slope,
        q: 0.71,
        ..EqBand::default()
    };
    eq.set(0, &shape(EqShape::HighCut, 14_000.0, 0.0, 48));
    eq.set(1, &shape(EqShape::Bell, 9000.0, 6.0, 12));
    eq.settle();
    let want: Vec<f32> = sound.iter().map(|x| eq.next(*x, *x).0).collect();
    assert!(apart(&heard, &want) < 1e-6);
    // And not the filters later.
    let later = [vec![0.0; EQ_ANALOG_WAIT], filters].concat();
    assert!(apart(&heard, &later[..heard.len()]) > 1e-3);

    let mut render = with(&settings);
    render.set_rendering(true);
    assert_eq!(render.latency() as usize, EQ_ANALOG_WAIT);
    assert_eq!(apart(&both(&mut render, &sound), &heard), 0.0);
}

#[test]
fn linear_phase_can_be_for_the_bands_from_a_pitch_up_and_is_no_later() {
    let low = [(EQ_SHAPE, 3.0), (EQ_HZ, 60.0), (EQ_SLOPE, 42.0)];
    // How loud what comes before a click is, in dB, and how late it is.
    let early = |from: f64| {
        let mut settings = band(0, &low);
        settings.extend([(PHASE, 2.0), (LENGTH, 1.0), (LINEAR_FROM, from)]);
        let mut runner = with(&settings);
        let late = runner.latency() as usize;
        let mut click = vec![0.0f32; late * 3];
        click[0] = 1.0;
        let out = both(&mut runner, &click);
        let most = out[..late - 24].iter().fold(0.0f32, |m, y| m.max(y.abs()));
        (20.0 * most.max(1e-9).log10(), late)
    };
    let (every, late) = early(0.0);
    assert!(every > -60.0, "{every}");
    // From 500 Hz up: nothing of a cut at 60 is heard before its sound.
    let (from_500, as_late) = early(2.0);
    assert!(from_500 < -90.0, "{from_500}");
    assert_eq!(as_late, late);
    // Another pitch is moved to as it plays, and is what it is made as.
    let mut settings = band(0, &[(EQ_HZ, 400.0), (EQ_GAIN, 9.0)]);
    settings.extend([(PHASE, 2.0), (LENGTH, 1.0), (LINEAR_FROM, 4.0)]);
    let sound = signals::white(RATE, 2.5);
    let mut moved = with(&settings);
    both(&mut moved, &sound);
    moved.params[LINEAR_FROM] = KitEq::PARAMS[LINEAR_FROM].normalized(1.0);
    both(&mut moved, &sound);
    let is = both(&mut moved, &sound);
    settings.pop();
    settings.push((LINEAR_FROM, 1.0));
    let mut made = with(&settings);
    both(&mut made, &sound);
    let was = both(&mut made, &sound);
    assert!(apart(&is, &was) < 1e-4, "{}", apart(&is, &was));
}

#[test]
fn a_mixed_phase_is_as_short_as_it_is_set_and_right_and_linear_phase_is_not_touched() {
    // A bell at 4 kHz with only the bands from 2 kHz up linear, 5 ms late,
    // and a cut at 60 under it.
    let mut settings = band(0, &[(EQ_HZ, 4000.0), (EQ_GAIN, 9.0), (EQ_Q, 1.0)]);
    settings.extend(band(1, &[(EQ_SHAPE, 3.0), (EQ_HZ, 60.0), (EQ_SLOPE, 18.0)]));
    settings.extend([(PHASE, 2.0), (LENGTH, 3.0), (MIXED_LENGTH, 3.0)]);
    let all = with(&settings);
    assert_eq!(all.latency() as usize, Eq::linear(RATE, 340).latency());
    settings.push((LINEAR_FROM, 4.0));
    let mut runner = with(&settings);
    let late = runner.latency() as usize;
    assert_eq!(late, (RATE * 0.005).round() as usize);
    let mut click = vec![0.0f32; RATE as usize];
    click[0] = 1.0;
    let out = both(&mut runner, &click);
    let peak = (0..out.len())
        .max_by(|&a, &b| out[a].abs().total_cmp(&out[b].abs()))
        .unwrap_or(0);
    assert_eq!(peak, late);
    // The bell is up by its gain and nothing under it is.
    for (hz, want) in [
        (4000.0f64, 9.0f64),
        (400.0, 0.1),
        (60.0, -3.0),
        (30.0, -24.1),
    ] {
        let (mut c, mut s) = (0.0f64, 0.0f64);
        for (i, x) in out.iter().enumerate() {
            let turn = std::f64::consts::TAU * hz * i as f64 / RATE as f64;
            (c, s) = (c + *x as f64 * turn.cos(), s + *x as f64 * turn.sin());
        }
        let db = 10.0 * (c * c + s * s).log10();
        assert!((db - want).abs() < 0.15, "{hz} Hz: {db} for {want}");
    }
    // A longer render is still longer.
    settings.push((RENDER_LENGTH, 4.0));
    let mut render = with(&settings);
    assert_eq!(render.latency() as usize, late);
    render.set_rendering(true);
    assert_eq!(render.latency() as usize, (RATE * 1.5) as usize);
}

#[test]
fn in_linear_phase_it_is_late_by_its_length_and_says_so() {
    // Linear, at the shortest length: 40 ms.
    let mut settings = band(0, &[(EQ_HZ, 1000.0), (EQ_GAIN, 6.0)]);
    settings.extend([(PHASE, 2.0), (LENGTH, 0.0)]);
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

    // The longest there is has a switch of its own, which goes before it.
    settings.push((LONGEST, 1.0));
    let longest = with(&settings).latency() as usize;
    assert_eq!(longest, Eq::linear(RATE, 1500).latency());
    assert_eq!(longest, 72_000);
    let filters = [band(0, &[(EQ_GAIN, 6.0)]), vec![(LONGEST, 1.0)]].concat();
    assert_eq!(with(&filters).latency(), 0);

    // As filters there is no latency at all.
    assert_eq!(with(&band(0, &[(EQ_GAIN, 6.0)])).latency(), 0);
}

#[test]
fn a_render_can_be_longer_than_what_is_played_and_is_as_late_as_it_says() {
    // A steep cut at 46 Hz with a ring, which a short filter cannot make.
    let cut = [
        (EQ_SHAPE, 3.0),
        (EQ_HZ, 46.0),
        (EQ_SLOPE, 42.0),
        (EQ_Q, 2.0),
    ];
    let settings = |more: &[(usize, f64)]| {
        let mut settings = band(0, &cut);
        settings.extend([(PHASE, 2.0), (LENGTH, 2.0)]);
        settings.extend(more);
        settings
    };
    let late = |runner: &Runner<KitEq>| runner.latency() as usize;
    let (short, long) = (8_160, 72_000);
    let playing = with(&settings(&[(RENDER_LENGTH, 4.0)]));
    assert_eq!(late(&playing), short, "what is played is as it is set");

    let at_40 = |out: &[f32]| {
        let (mut re, mut im) = (0.0f64, 0.0f64);
        for (n, y) in out.iter().enumerate() {
            let turn = std::f64::consts::TAU * 40.0 * n as f64 / RATE as f64;
            re += *y as f64 * turn.cos();
            im += *y as f64 * turn.sin();
        }
        10.0 * (re * re + im * im).log10()
    };
    // A click comes out as late as it says, and how loud 40 Hz is in it.
    let heard = |mut runner: Runner<KitEq>| {
        let late = late(&runner);
        let mut click = vec![0.0f32; late * 2 + 200];
        click[100] = 1.0;
        let out = both(&mut runner, &click);
        let peak = (0..out.len())
            .max_by(|&a, &b| out[a].abs().total_cmp(&out[b].abs()))
            .unwrap_or(0);
        assert_eq!(peak, 100 + late);
        at_40(&out)
    };
    let render = |more: &[(usize, f64)]| {
        let mut runner = with(&settings(more));
        runner.set_rendering(true);
        runner
    };
    let mut click = vec![0.0f32; RATE as usize * 2];
    click[100] = 1.0;
    let truth = at_40(&both(&mut with(&band(0, &cut)), &click));

    let asked = render(&[(RENDER_LENGTH, 4.0)]);
    assert_eq!(late(&asked), long);
    let (played, asked) = (heard(playing), heard(asked));
    assert!((asked - truth).abs() < 0.05, "{asked} for {truth}");
    assert!((played - truth).abs() > 1.0, "{played} for {truth}");

    // Nothing asked for, As playing, a shorter one or as filters: as it was.
    for more in [
        vec![],
        vec![(RENDER_LENGTH, 4.0), (RENDER, 1.0)],
        vec![(RENDER_LENGTH, 1.0)],
    ] {
        assert_eq!(late(&render(&more)), short, "{more:?}");
    }
    let as_filters = |more: &[(usize, f64)]| {
        let mut runner = with(&[band(0, &cut), more.to_vec()].concat());
        runner.set_rendering(true);
        late(&runner)
    };
    assert_eq!(as_filters(&[(RENDER_LENGTH, 4.0)]), as_filters(&[]));

    // Played as rendered it is the render, and a host is told of another.
    let played = |length: f64| with(&settings(&[(PLAYED, 1.0), (RENDER_LENGTH, length)]));
    assert_eq!(late(&played(4.0)), long);
    let key = |runner: Runner<KitEq>| KitEq::latency_key(&runner.params);
    assert_ne!(key(played(4.0)), key(played(0.0)));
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
fn a_band_can_go_by_another_pitch_and_part_than_its_own() {
    // A bell at 5 kHz on the middle that goes by 100 Hz on the sides.
    let mut settings = band(
        0,
        &[
            (EQ_HZ, 5000.0),
            (EQ_PLACE, 3.0),
            (EQ_FOLLOWS, 1.0),
            (EQ_THRESHOLD, -60.0),
            (EQ_RANGE, -12.0),
        ],
    );
    let ears = [(EAR, 1.0), (EAR + 1, 100.0), (EAR + 2, 1.0), (EAR + 3, 5.0)];
    let moved = |settings: &[(usize, f64)], hz: f32, right: f32| {
        let left = signals::sine(RATE, 0.5, hz, 0.5);
        let other = left.iter().map(|x| right * x).collect();
        let mut runner = with(settings);
        runner.render(&[left.clone(), other], left.len(), 256);
        (runner.meters()[MOVED] - 0.5).abs() > 0.05
    };
    assert!(!moved(&settings, 100.0, -1.0) && moved(&settings, 5000.0, 1.0));
    settings.extend(ears);
    assert!(moved(&settings, 100.0, -1.0));
    assert!(!moved(&settings, 100.0, 1.0), "the middle is not the sides");
    assert!(!moved(&settings, 5000.0, 1.0), "nor its own pitch");
}

#[test]
fn a_band_can_go_by_hits_and_not_by_what_goes_on() {
    // A held note well over the threshold: by how loud it is the band is as
    // far down as it goes, and by hits it is where it is set.
    let at = |hits: f64| {
        let mut settings = band(
            0,
            &[
                (EQ_HZ, 1000.0),
                (EQ_FOLLOWS, 1.0),
                (EQ_THRESHOLD, -40.0),
                (EQ_RANGE, -12.0),
            ],
        );
        settings.push((SUDDEN, hits));
        note_db(&settings, 1000.0)
    };
    assert!((at(0.0) + 12.0).abs() < 0.1, "{}", at(0.0));
    assert!(at(100.0).abs() < 0.1, "{}", at(100.0));
}

#[test]
fn a_band_against_the_whole_sound_can_go_by_a_part_of_it() {
    // As loud as everything there is, it is at nought against all of that,
    // and at half its own level against half.
    let at = |share: f64| {
        let mut settings = band(
            0,
            &[
                (EQ_HZ, 1000.0),
                (EQ_FOLLOWS, 1.0),
                (EQ_RELATIVE, 1.0),
                (EQ_THRESHOLD, -20.0),
                (EQ_RANGE, -12.0),
                (EQ_REACH, 40.0),
            ],
        );
        settings.push((EAR + 4, share));
        let sound = signals::sine(RATE, 1.0, 1000.0, 0.01);
        let mut runner = with(&settings);
        runner.render(&[sound.clone(), sound.clone()], sound.len(), 256);
        0.5 - runner.meters()[MOVED]
    };
    let (all, half, none) = (at(100.0), at(50.0), at(0.0));
    assert!((all - 0.1).abs() < 0.01, "half of 12 dB: {all}");
    assert!(half < 0.01 && none < 0.01, "{half} {none}");
}

#[test]
fn the_editor_can_ask_to_hear_what_a_band_goes_by() {
    let mut settings = band(0, &[(EQ_HZ, 5000.0), (EQ_FOLLOWS, 1.0), (EQ_KEYED, 1.0)]);
    settings.extend([(EAR, 1.0), (EAR + 1, 200.0), (EAR + 2, 1.0)]);
    let mut runner = with(&settings);
    let scope = Arc::new(Scope::default());
    runner.watch(scope.clone());
    scope.hear(kit::HEARS_EAR | 1 << 8 | 1);
    let sound = signals::sine(RATE, 1.0, 5000.0, 0.5);
    let key = signals::sine(RATE, 1.0, 200.0, 0.25);
    let sides = [sound.clone(), sound.clone(), key.clone(), key.clone()];
    let out = runner.render(&sides, sound.len(), 256).remove(0);
    let level = db(rms(&out[24_000..]) / rms(&key[24_000..]));
    assert!(level.abs() < 0.1, "the key at 200 Hz: {level} dB");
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

// How loud a steady note comes out of these settings, in dB against how
// loud it went in, once it has settled.
fn note_db(settings: &[(usize, f64)], hz: f32) -> f32 {
    // Counted finely: a note whose place is rounded has a hiss of its own,
    // and what a wall leaves is quieter than that.
    let turn = std::f64::consts::TAU * f64::from(hz) / f64::from(RATE);
    let note: Vec<f32> = (0..RATE as usize)
        .map(|i| ((i as f64 * turn).sin() * 0.25) as f32)
        .collect();
    let out = both(&mut with(settings), &note);
    let last = RATE as usize / 2;
    db(rms(&out[last..]) / rms(&note[last..]))
}

#[test]
fn a_cut_can_be_a_wall_as_filters_and_in_linear_phase() {
    let mut settings = band(0, &[(EQ_SHAPE, 3.0), (EQ_HZ, 400.0)]);
    // Off to begin with, it is the 12 dB an octave cut it always was.
    let before = note_db(&settings, 300.0);
    assert!((-8.0..-5.0).contains(&before), "{before} dB");
    settings.push((MORE, 1.0));
    let walled = note_db(&settings, 300.0);
    assert!(walled < -90.0, "{walled} dB");
    assert!(note_db(&settings, 440.0).abs() < 0.1);
    // 340 ms is long enough for one at 400 Hz.
    settings.extend([(PHASE, 2.0), (LENGTH, 3.0)]);
    let linear = note_db(&settings, 300.0);
    assert!(linear < -80.0, "{linear} dB");
    assert!(note_db(&settings, 440.0).abs() < 0.1);
}

#[test]
fn a_tilt_can_be_a_straight_line_and_has_long_filters_to_follow_by() {
    let mut settings = band(
        0,
        &[
            (EQ_SHAPE, 7.0),
            (EQ_HZ, 1000.0),
            (EQ_GAIN, 5.0),
            (EQ_FOLLOWS, 1.0),
            (EQ_THRESHOLD, 0.0),
        ],
    );
    settings.push((MORE + 1, 1.0));
    for (hz, want) in [(62.5, -4.0), (250.0, -2.0), (4000.0, 2.0), (16_000.0, 4.0)] {
        let got = note_db(&settings, hz);
        assert!((got - want).abs() < 0.1, "{got} dB at {hz}");
    }
    // In linear phase it asks for the long filters one that follows needs,
    // as any tilt does.
    settings.extend([(PHASE, 2.0), (LINEAR, 1.0)]);
    let normal = |settings: &[(usize, f64)]| {
        let mut all: Vec<f64> = KitEq::PARAMS.iter().map(|p| p.default).collect();
        for &(i, plain) in settings {
            all[i] = KitEq::PARAMS[i].normalized(plain);
        }
        KitEq::latency_key(&all)
    };
    let straight = normal(&settings);
    settings.push((LINEAR, 0.0));
    assert_ne!(normal(&settings), straight);
    settings.extend([(LINEAR, 1.0), (MORE + 1, 0.0)]);
    assert_eq!(normal(&settings), straight);
}

#[test]
fn a_bell_can_be_flat_on_top_and_has_long_filters_to_follow_by() {
    let mut settings = band(
        0,
        &[
            (EQ_HZ, 1000.0),
            (EQ_GAIN, 6.0),
            (EQ_Q, 0.7),
            (EQ_SLOPE, 18.0),
            (EQ_FOLLOWS, 1.0),
            (EQ_THRESHOLD, 0.0),
        ],
    );
    settings.push((FLAT, 1.0));
    // An octave across it is level, where it is half way it is as a bell,
    // and two octaves off there is nothing left of it.
    let linear = [(PHASE, 2.0), (LINEAR, 1.0)];
    for more in [&[][..], &linear] {
        let settings = [&settings[..], more].concat();
        for (hz, want) in [
            (1000.0, 6.0),
            (730.0, 6.0),
            (1370.0, 6.0),
            (1943.0, 3.0),
            (4000.0, 0.0),
            (250.0, 0.0),
        ] {
            let got = note_db(&settings, hz);
            assert!((got - want).abs() < 0.2, "{got} dB at {hz}");
        }
    }
    settings.extend(linear);
    let normal = |settings: &[(usize, f64)]| {
        let mut all: Vec<f64> = KitEq::PARAMS.iter().map(|p| p.default).collect();
        for &(i, plain) in settings {
            all[i] = KitEq::PARAMS[i].normalized(plain);
        }
        KitEq::latency_key(&all)
    };
    let flat = normal(&settings);
    settings.push((LINEAR, 0.0));
    assert_ne!(normal(&settings), flat);
    settings.extend([(LINEAR, 1.0), (FLAT, 0.0)]);
    assert_eq!(normal(&settings), flat);
}

#[test]
fn a_shelf_can_be_steep_and_one_saved_steeper_than_it_was_is_as_it_was() {
    let shelf = |slope: f64| {
        band(
            0,
            &[
                (EQ_SHAPE, 2.0),
                (EQ_HZ, 1000.0),
                (EQ_GAIN, 6.0),
                (EQ_SLOPE, slope),
                (EQ_FOLLOWS, 1.0),
                (EQ_THRESHOLD, 0.0),
            ],
        )
    };
    let steep = |slope: f64| [shelf(slope), vec![(STEEP, 1.0)]].concat();
    // Without the switch 24 dB an octave is the 12 it always was, and with
    // it 12 is too.
    for hz in [700.0, 1400.0] {
        let was = note_db(&shelf(6.0), hz);
        assert_eq!(note_db(&shelf(18.0), hz), was);
        assert_eq!(note_db(&steep(6.0), hz), was);
    }
    // At 48, all of its gain two thirds of an octave over, none as far under.
    let linear = [(PHASE, 2.0), (LINEAR, 1.0)];
    for more in [&[][..], &linear] {
        let settings = [&steep(42.0)[..], more].concat();
        for (hz, want) in [(1000.0, 3.0), (1600.0, 6.0), (625.0, 0.0), (8000.0, 6.0)] {
            let got = note_db(&settings, hz);
            assert!((got - want).abs() < 0.1, "{got} dB at {hz}");
        }
    }
    // It can follow the level, for which it asks for its long filters.
    let key = |settings: &[(usize, f64)]| {
        let mut all: Vec<f64> = KitEq::PARAMS.iter().map(|p| p.default).collect();
        for &(i, plain) in settings.iter().chain(&linear) {
            all[i] = KitEq::PARAMS[i].normalized(plain);
        }
        KitEq::latency_key(&all)
    };
    let off = [steep(18.0), vec![(BANDS + EQ_FOLLOWS, 0.0)]].concat();
    assert_ne!(key(&steep(18.0)), key(&off));
    assert_eq!(key(&steep(18.0)), key(&steep(6.0)));
}

#[test]
fn a_band_of_any_slope_can_follow_the_level() {
    // A shelf of 48 dB an octave, a flat bell and a straight tilt, each turned
    // down 12 dB by a tone that is well over its threshold: what comes out is
    // as far down as the band set there has it.
    let shapes = [
        (2.0, 500.0, 1500.0, (STEEP, 1.0)),
        (0.0, 1000.0, 1000.0, (FLAT, 1.0)),
        (7.0, 1000.0, 4000.0, (MORE + 1, 1.0)),
    ];
    for (shape, hz, at, how) in shapes {
        for phase in [0.0, 2.0] {
            let set = |gain: f64, follows: f64| {
                let mut all = band(
                    0,
                    &[
                        (EQ_SHAPE, shape),
                        (EQ_HZ, hz),
                        (EQ_GAIN, gain),
                        (EQ_SLOPE, 42.0),
                        (EQ_FOLLOWS, follows),
                        (EQ_THRESHOLD, -60.0),
                        (EQ_RANGE, -12.0),
                    ],
                );
                all.extend([how, (PHASE, phase), (LINEAR, 1.0)]);
                all
            };
            let (moved, there) = (note_db(&set(0.0, 1.0), at), note_db(&set(-12.0, 0.0), at));
            assert!(there < -3.0, "{shape}: {there} dB");
            assert!(
                (moved - there).abs() < 0.2,
                "{shape} {phase}: {moved}, {there}"
            );
        }
    }
}

#[test]
fn a_slope_can_be_any_whole_number_of_db_an_octave() {
    // Two octaves under a low cut, where it is twice its slope down.
    let cut = |slope: f64| {
        band(
            0,
            &[(EQ_SHAPE, 3.0), (EQ_HZ, 2000.0), (EQ_SLOPE, slope - 6.0)],
        )
    };
    for slope in [6.0, 7.0, 9.0, 12.0, 15.0, 20.0, 27.0] {
        let got = note_db(&cut(slope), 500.0);
        assert!(
            (got + 2.0 * slope as f32).abs() < 0.7,
            "{slope} dB an octave: {got} dB"
        );
    }
    // A shelf between 6 and 12 needs no switch, and is between the two.
    let shelf = |slope: f64| {
        let mut all = band(0, &[(EQ_SHAPE, 2.0), (EQ_HZ, 1000.0), (EQ_GAIN, 12.0)]);
        all.push((BANDS + EQ_SLOPE, slope - 6.0));
        note_db(&all, 500.0)
    };
    let [six, nine, twelve] = [6.0, 9.0, 12.0].map(shelf);
    assert!(
        six > nine + 0.3 && nine > twelve + 0.3,
        "{six} {nine} {twelve}"
    );
}

#[test]
fn a_shelf_can_be_one_of_an_old_circuits() {
    // The slope says 24, and shelves are to be as steep as they say: a
    // circuit has its own.
    let shelf = |shape: f64, gain: f64, curve: f64, width: f64| {
        let mut all = band(
            0,
            &[
                (EQ_SHAPE, shape),
                (EQ_HZ, 60.0),
                (EQ_GAIN, gain),
                (EQ_SLOPE, 18.0),
            ],
        );
        all.extend([(CURVE, curve), (STEEP, 1.0), (MORE + 2, width)]);
        all
    };
    let near = |settings: &[(usize, f64)], hz: f32, want: f32| {
        let got = note_db(settings, hz);
        assert!((got - want).abs() < 0.15, "{got} dB at {hz}, not {want}");
    };
    // A passive one all the way up, as near as reads off what a unit was
    // measured to do.
    let lift = shelf(1.0, 16.3, 1.0, 0.71);
    for (hz, want) in [(50.0, 14.1), (200.0, 6.2), (500.0, 1.8)] {
        near(&lift, hz, want);
    }
    // With its cut turned up as well, a dip past it.
    let both = shelf(1.0, 12.0, 1.0, 2.0);
    assert!(note_db(&both, 30.0) > 10.0);
    assert!((-6.3..-5.7).contains(&note_db(&both, 600.0)));
    // A tone control's has the same turn however far it goes, on its own
    // side: a little gain is as far on its way an octave up as a lot.
    let share =
        |curve: f64, gain: f64| note_db(&shelf(1.0, gain, curve, 0.71), 240.0) / gain as f32;
    assert!((share(2.0, 3.0) - share(2.0, 12.0)).abs() < 0.06);
    // And it can follow the level, as one of 24 can.
    let key = |curve: f64| {
        let mut all: Vec<f64> = KitEq::PARAMS.iter().map(|p| p.default).collect();
        let more = [(BANDS + EQ_FOLLOWS, 1.0), (PHASE, 2.0), (LINEAR, 1.0)];
        for (i, plain) in shelf(1.0, 6.0, curve, 0.71).into_iter().chain(more) {
            all[i] = KitEq::PARAMS[i].normalized(plain);
        }
        KitEq::latency_key(&all)
    };
    assert_eq!(key(0.0), key(1.0));
    assert_eq!(key(1.0), key(2.0));
}

#[test]
fn a_band_can_be_one_of_a_consoles() {
    // A bell set to a Q of 9, which the console's has no say in it: as wide
    // as its coil and its gain make it. All as the circuit solved whole says.
    let one = |shape: f64, hz: f64, gain: f64| {
        let mut all = band(
            0,
            &[
                (EQ_SHAPE, shape),
                (EQ_HZ, hz),
                (EQ_GAIN, gain),
                (EQ_Q, 9.0),
                (EQ_SLOPE, 18.0),
            ],
        );
        all.extend([(CURVE, 3.0), (STEEP, 1.0)]);
        all
    };
    let near = |settings: &[(usize, f64)], hz: f32, want: f32| {
        let got = note_db(settings, hz);
        assert!((got - want).abs() < 0.15, "{got} dB at {hz}, not {want}");
    };
    near(&one(0.0, 4800.0, 9.0), 4800.0, 9.0);
    near(&one(0.0, 4800.0, 9.0), 3000.0, 7.23);
    near(&one(0.0, 1000.0, -16.0), 1500.0, -13.24);
    // Its low shelf swells over its gain and dips past it, and its high one
    // dips before it rises.
    near(&one(1.0, 60.0, 10.0), 40.0, 10.88);
    near(&one(1.0, 60.0, 10.0), 640.0, -1.30);
    near(&one(2.0, 12_000.0, 15.0), 600.0, -1.49);
    near(&one(2.0, 12_000.0, 15.0), 8000.0, 12.82);
    // Its low cut has the slope and the small rise its coil gives it, and
    // nothing of the gain, the Q or the slope the band is set to.
    near(&one(3.0, 80.0, 9.0), 60.0, -4.48);
    near(&one(3.0, 300.0, 9.0), 400.0, 0.26);
    near(&one(3.0, 300.0, 9.0), 4000.0, 0.0);
    // The feedback one has no bell: it is as it was set.
    let mut bell = one(0.0, 1000.0, 6.0);
    let last = bell.iter().position(|(at, _)| *at == CURVE).unwrap();
    bell[last].1 = 0.0;
    let clean = note_db(&bell, 1200.0);
    bell[last].1 = 2.0;
    assert!((note_db(&bell, 1200.0) - clean).abs() < 0.001);
}

#[test]
fn a_bell_can_be_one_of_an_old_passive_equalisers() {
    // As the circuit worked out apart from the kit says: a lift broader than
    // its Width asks, and a dip broader still.
    for (hz, gain, q, at, want) in [
        (5000.0, 6.0, 1.0, 8000.0, 3.738),
        (500.0, 3.0, 1.2, 700.0, 1.251),
        (700.0, -4.0, 0.9, 1000.0, -3.387),
    ] {
        let mut all = band(0, &[(EQ_HZ, hz), (EQ_GAIN, gain), (EQ_Q, q)]);
        all.push((CURVE, 1.0));
        let got = note_db(&all, at);
        assert!((got - want).abs() < 0.1, "{got} dB at {at}, not {want}");
    }
}

#[test]
fn a_band_can_be_one_of_a_later_consoles_or_the_first_tone_controls() {
    // Set to narrow with its gain and to the first console's, neither of
    // which it goes by: it says for itself how wide it is.
    let one = |shape: f64, hz: f64, gain: f64, unit: f64| {
        let mut all = band(
            0,
            &[
                (EQ_SHAPE, shape),
                (EQ_HZ, hz),
                (EQ_GAIN, gain),
                (EQ_Q, 2.5),
                (EQ_SLOPE, 18.0),
            ],
        );
        all.extend([(CURVE, 3.0), (UNIT, unit), (NARROWS, 1.0), (STEEP, 1.0)]);
        all
    };
    let near = |settings: &[(usize, f64)], hz: f32, want: f32| {
        let got = note_db(settings, hz);
        assert!((got - want).abs() < 0.15, "{got} dB at {hz}, not {want}");
    };
    for (gain, steady, broad) in [(13.9, 9.95, 11.72), (-15.6, -11.24, -12.76)] {
        near(&one(0.0, 640.0, gain, 1.0), 640.0, gain as f32);
        near(&one(0.0, 640.0, gain, 1.0), 450.0, steady);
        near(&one(0.0, 640.0, gain, 2.0), 450.0, broad);
    }
    // Its shelves only turn, or dip before they rise.
    near(&one(2.0, 1235.0, 20.1, 1.0), 200.0, 5.55);
    near(&one(2.0, 1235.0, 20.1, 2.0), 200.0, -0.91);
    // The first tone control's lifts by its gain at its pitch, and twice as
    // much and more past it.
    near(&one(2.0, 8000.0, -3.0, 3.0), 8000.0, -3.0);
    near(&one(2.0, 8000.0, -3.0, 3.0), 15_000.0, -6.0);
    // It has no low cut: that is as it was set, and not the first one's.
    let clean = |unit| {
        let mut all = one(3.0, 300.0, 0.0, unit);
        let at = all.iter().position(|(at, _)| *at == CURVE).unwrap();
        all[at].1 = 0.0;
        note_db(&all, 200.0)
    };
    for unit in [1.0, 2.0] {
        assert_eq!(note_db(&one(3.0, 300.0, 0.0, unit), 200.0), clean(0.0));
    }
}

#[test]
fn a_band_can_be_one_that_only_lifts_or_one_of_the_first_parametrics() {
    // Behind a curve and another unit, and it goes before both.
    let one = |shape: f64, hz: f64, gain: f64, further: f64| {
        let set = [
            (EQ_SHAPE, shape),
            (EQ_HZ, hz),
            (EQ_GAIN, gain),
            (EQ_Q, 2.5),
            (EQ_SLOPE, 18.0),
        ];
        let mut all = band(0, &set);
        all.extend([(CURVE, 1.0), (UNIT, 2.0), (NARROWS, 1.0), (STEEP, 1.0)]);
        all.push((FURTHER, further));
        all
    };
    for (settings, hz, want) in [
        // The first as it was measured at its fourth place, all it has.
        (one(2.0, 15_000.0, 12.807, 1.0), 3978.0, 8.58 - 3.765),
        (one(2.0, 15_000.0, 12.807, 1.0), 7966.0, 12.21 - 3.765),
        (one(0.0, 154.0, 8.68, 1.0), 500.0, 8.4 - 3.63),
        // The other's low shelf off its maker's chart, which is 0.9 up where
        // it is flat.
        (one(1.0, 917.0, 12.0, 2.0), 1815.0, 7.4 - 0.9),
        (one(1.0, 917.0, 12.0, 2.0), 2766.0, 5.2 - 0.9),
        (one(0.0, 1000.0, 9.0, 2.0), 1500.0, 3.62),
    ] {
        let got = note_db(&settings, hz);
        // The kit holds each law to its chart, by up to 0.2, and the filter
        // to its law: here it is both at once.
        assert!((got - want).abs() < 0.25, "{got} dB at {hz}, not {want}");
    }
    // A place kept for a later unit is as if it said nothing.
    let same = |further| note_db(&one(2.0, 3000.0, 9.0, further), 2000.0);
    assert_eq!(same(4.0), same(0.0));
    assert_eq!(same(7.0), same(0.0));
    assert!((same(1.0) - same(0.0)).abs() > 1.0);
}

#[test]
fn a_band_can_be_one_of_a_whole_console_channels() {
    let one = |shape: f64, hz: f64, gain: f64, q: f64, width: f64| {
        let set = [
            (EQ_SHAPE, shape),
            (EQ_HZ, hz),
            (EQ_GAIN, gain),
            (EQ_Q, q),
            (EQ_SLOPE, 18.0),
        ];
        let mut all = band(0, &set);
        all.extend([(CURVE, 1.0), (UNIT, 2.0), (NARROWS, 1.0), (STEEP, 1.0)]);
        all.extend([(FURTHER, 3.0), (MORE + 2, width)]);
        all
    };
    // The figures are the kit's, of the drawings solved, and the page's.
    for (settings, hz, want) in [
        (one(1.0, 100.0, 12.0, 1.0, 0.71), 60.0, 11.1201),
        (one(1.0, 56.0, 6.0, 1.0, 2.0), 40.0, 5.2545),
        (one(2.0, 10_000.0, 12.0, 1.0, 0.71), 6000.0, 10.5298),
        (one(2.0, 3300.0, 6.0, 1.0, 2.0), 20_000.0, 2.9),
        (one(0.0, 1000.0, 9.0, 0.8, 0.71), 1500.0, 7.3723),
        (one(3.0, 47.0, 0.0, 1.0, 0.71), 40.0, -5.3369),
        (one(4.0, 3900.0, 0.0, 1.0, 0.71), 5000.0, -6.4802),
    ] {
        let got = note_db(&settings, hz);
        assert!((got - want).abs() < 0.25, "{got} dB at {hz}, not {want}");
    }
}

#[test]
fn a_bell_narrows_where_its_unit_has_no_bell() {
    // The first tone control's: its bell is a clean one, with all that has.
    let at = |unit: f64, narrows: f64| {
        let mut all = band(0, &[(EQ_HZ, 1000.0), (EQ_GAIN, 3.0), (EQ_Q, 2.0)]);
        all.extend([(UNIT, unit), (NARROWS, narrows)]);
        note_db(&all, 1300.0)
    };
    assert_eq!(at(3.0, 1.0), at(0.0, 1.0));
    assert!((at(0.0, 1.0) - at(0.0, 0.0)).abs() > 0.2);
}

#[test]
fn a_slope_can_be_gentler_than_six() {
    // Each says 24 and is let be as steep as it says: the gentler one is
    // the one it has.
    let one = |shape: f64, gain: f64, gentle: f64| {
        let set = [
            (EQ_SHAPE, shape),
            (EQ_HZ, 1000.0),
            (EQ_GAIN, gain),
            (EQ_Q, 6.0),
            (EQ_SLOPE, 18.0),
        ];
        let mut all = band(0, &set);
        all.extend([(GENTLE, gentle), (STEEP, 1.0)]);
        all
    };
    let near = |settings: &[(usize, f64)], hz: f32, want: f32| {
        let got = note_db(settings, hz);
        assert!((got - want).abs() < 0.15, "{got} dB at {hz}, not {want}");
    };
    // 3 dB an octave: one over one and the pitches past, as a power.
    for (hz, want) in [(1000.0, -3.01), (500.0, -4.77), (125.0, -9.53)] {
        near(&one(3.0, 0.0, 3.0), hz, want);
        near(&one(4.0, 0.0, 3.0), 1e6 / hz, want);
    }
    // A shelf is half way at its pitch and still on its way far from it.
    near(&one(1.0, 12.0, 5.0), 1000.0, 6.0);
    let far = note_db(&one(1.0, 12.0, 5.0), 60.0);
    assert!((7.0..10.0).contains(&far), "{far}");
    // None of it is anything to a bell.
    let bell = |gentle| note_db(&one(0.0, 6.0, gentle), 1100.0);
    assert_eq!(bell(0.0), bell(4.0));
}

#[test]
fn a_consoles_two_shelves_lean_on_each_other() {
    // As the two on one amplifier come to, solved whole.
    let shelf = |n: usize, shape: f64, hz: f64, gain: f64, place: f64| {
        let set = [
            (EQ_SHAPE, shape),
            (EQ_HZ, hz),
            (EQ_GAIN, gain),
            (EQ_PLACE, place),
        ];
        let mut all = band(n, &set);
        all.push((CURVE + n, 3.0));
        all
    };
    let high = shelf(1, 2.0, 12_000.0, 15.0, 0.0);
    let with = |low: Vec<(usize, f64)>| [low, high.clone()].concat();
    let alone = note_db(&high, 1000.0);
    // Switched in and not turned, the low one lifts the high one's foot.
    let lifted = note_db(&with(shelf(0, 1.0, 60.0, 0.0, 0.0)), 1000.0) - alone;
    assert!((1.2..2.2).contains(&lifted), "by {lifted} dB");
    // Bypassed, or on the sides alone, it does not.
    let mut off = shelf(0, 1.0, 60.0, 0.0, 0.0);
    off.push((BANDS + EQ_BYPASS, 1.0));
    for low in [off, shelf(0, 1.0, 60.0, 0.0, 4.0)] {
        assert!((note_db(&with(low), 1000.0) - alone).abs() < 0.02);
    }
}

#[test]
fn a_notch_and_a_band_pass_can_have_steep_sides() {
    // Whose sides are 6 dB an octave until they are asked to be steep,
    // whatever their slope is set to.
    let at = |shape: f64, steep: f64, hz: f32| {
        let mut settings = band(
            0,
            &[
                (EQ_SHAPE, shape),
                (EQ_HZ, 1000.0),
                (EQ_Q, 1.0),
                (EQ_SLOPE, 18.0),
            ],
        );
        settings.push((FLAT, steep));
        note_db(&settings, hz)
    };
    for (shape, steep, hz, want) in [
        (5.0, 0.0, 1500.0, -3.88),
        (5.0, 1.0, 1500.0, -7.24),
        (6.0, 0.0, 1500.0, -2.29),
        (6.0, 1.0, 1500.0, -0.91),
        // Two octaves over: 24 dB an octave, and what it was.
        (6.0, 0.0, 4000.0, -11.77),
        (6.0, 1.0, 4000.0, -45.92),
    ] {
        let is = at(shape, steep, hz);
        assert!((is - want).abs() < 0.1, "{shape} {steep} at {hz}: {is}");
    }
}

#[test]
fn what_goes_out_can_be_upside_down_and_lean_to_a_side() {
    let sound = signals::white(RATE, 0.25);
    let quiet: Vec<f32> = sound.iter().map(|x| 0.5 * x).collect();
    let made = |more: &[(usize, f64)]| {
        let mut settings = band(0, &[(EQ_HZ, 300.0), (EQ_GAIN, 8.0)]);
        settings.extend(more);
        sides(&mut with(&settings), &sound, &quiet)
    };
    let (left, right) = made(&[]);
    let times = |x: &[f32], by: f32| x.iter().map(|x| by * x).collect::<Vec<_>>();
    // Upside down from the first sample, and nothing else changed.
    assert_eq!(
        made(&[(INVERT, 1.0)]),
        (times(&left, -1.0), times(&right, -1.0))
    );
    assert_eq!(made(&[(PAN, 50.0)]), (times(&left, 0.5), right.clone()));
    assert_eq!(made(&[(PAN, -100.0)]), (left, times(&right, 0.0)));
}

#[test]
fn every_bands_gain_can_be_turned_down_or_over_at_once() {
    let set = |scale: f64, by: f64| {
        let mut settings = band(0, &[(EQ_HZ, 300.0), (EQ_GAIN, 8.0 * by)]);
        settings.extend(band(
            1,
            &[(EQ_SHAPE, 2.0), (EQ_HZ, 5000.0), (EQ_GAIN, -6.0 * by)],
        ));
        // One that follows the level goes half as far too, and a cut has no
        // gain to turn.
        settings.extend(band(
            2,
            &[
                (EQ_HZ, 1500.0),
                (EQ_FOLLOWS, 1.0),
                (EQ_THRESHOLD, -50.0),
                (EQ_RANGE, -12.0 * by),
            ],
        ));
        settings.extend(band(3, &[(EQ_SHAPE, 3.0), (EQ_HZ, 60.0)]));
        settings.push((SCALE, scale));
        settings
    };
    let sound = signals::white(RATE, 0.5);
    for (scale, by) in [(50.0, 0.5), (-100.0, -1.0), (150.0, 1.5), (0.0, 0.0)] {
        assert_eq!(
            both(&mut with(&set(scale, 1.0)), &sound),
            both(&mut with(&set(100.0, by)), &sound),
            "{scale}"
        );
    }
    // And one after another set the other way over gives the sound back.
    let still = |scale: f64| {
        let mut settings = band(0, &[(EQ_HZ, 300.0), (EQ_GAIN, 8.0)]);
        settings.push((SCALE, scale));
        settings
    };
    let there = both(&mut with(&still(100.0)), &sound);
    let back = both(&mut with(&still(-100.0)), &there);
    assert!(apart(&back, &sound) < 1e-6, "{}", apart(&back, &sound));
}

#[test]
fn a_bell_can_narrow_with_its_gain() {
    // Half an octave off, a share of what it does at its middle.
    let share = |gain: f64, narrows: f64| {
        let mut settings = band(0, &[(EQ_HZ, 1000.0), (EQ_GAIN, gain), (EQ_Q, 1.0)]);
        settings.push((NARROWS, narrows));
        let middle = note_db(&settings, 1000.0);
        assert!(
            (middle - gain as f32).abs() < 0.05,
            "{middle} dB for {gain}"
        );
        note_db(&settings, 1414.0) / gain as f32
    };
    // At 6 dB it is the bell it was, at less it is wider, at more narrower.
    assert!((share(6.0, 1.0) - share(6.0, 0.0)).abs() < 0.001);
    let (little, much) = (share(2.0, 1.0), share(-15.0, 1.0));
    assert!(little > share(2.0, 0.0) + 0.1, "{little}");
    assert!(much < share(-15.0, 0.0) - 0.1, "{much}");
}

#[test]
fn a_shelf_has_a_width_of_its_own() {
    let mut settings = band(2, &[(EQ_SHAPE, 2.0), (EQ_HZ, 1000.0), (EQ_GAIN, 9.0)]);
    // What a shelf's own Q says has never been anything to it.
    let plain = note_db(&settings, 700.0);
    settings.push((BANDS + 2 * EQ_BAND_SETTINGS + EQ_Q, 6.0));
    assert_eq!(note_db(&settings, 700.0), plain);
    settings.push((MORE + 2 * EQ_MORE + 2, 1.6));
    let narrow = note_db(&settings, 700.0);
    assert!((narrow + 2.42).abs() < 0.05, "{narrow} dB, was {plain}");
}

// White noise down 3 dB an octave, near enough, by three filters in a row
// of a pole and a zero each, spread over the range.
fn pink(seconds: f32) -> Vec<f32> {
    let mut held = [0.0f32; 3];
    signals::white(RATE, seconds)
        .iter()
        .map(|x| {
            let steps = [
                (0.995_727_5, 0.98443604),
                (0.947_906_5, 0.83392334),
                (0.535_675_05, 0.07568359),
            ];
            0.3 * steps
                .iter()
                .zip(&mut held)
                .fold(*x, |x, ((pole, zero), held)| {
                    let was = *held;
                    *held = x + pole * was;
                    *held - zero * was
                })
        })
        .collect()
}

// What the gain is worked out for: as much in each third of an octave to
// 100 Hz and 1.5 dB an octave less from there, near enough, by a straight
// tilt with what it adds at the bottom taken off again.
fn like_music(seconds: f32) -> Vec<f32> {
    let mut eq = kit_dsp::Eq::new(RATE);
    let (tilt, bottom) = (kit_dsp::EqShape::Tilt, kit_dsp::EqShape::LowShelf);
    for (n, shape, hz, gain_db, slope) in [
        (0, tilt, 100.0, -7.5, kit_dsp::EQ_STRAIGHT),
        (1, bottom, 45.0, -3.0, 6),
    ] {
        let band = kit_dsp::EqBand {
            on: true,
            shape,
            hz,
            gain_db,
            slope,
            ..Default::default()
        };
        eq.set(n, &band);
    }
    eq.settle();
    pink(seconds).iter().map(|x| eq.next(*x, *x).0).collect()
}

#[test]
fn auto_gain_takes_back_at_once_what_the_bands_add() {
    // The sound it is worked out for, through each and through none, and
    // pink noise, which has less at the bottom and more at the top.
    let sounds = [like_music(6.0), pink(6.0)];
    let loud = |settings: &[(usize, f64)], sound: &[f32]| {
        let mut meter = kit_dsp::Loudness::new(RATE);
        let out = both(&mut with(settings), sound);
        out.iter().for_each(|x| meter.next(*x, *x));
        meter.integrated()
    };
    let none = [0, 1].map(|k| loud(&[], &sounds[k]));
    let on = |settings: &[(usize, f64)]| [settings, &[(AUTO_GAIN, 1.0)]].concat();
    for (what, shape, hz, gain, q) in [
        ("a wide lift", 0.0, 1000.0, 9.0, 0.3),
        ("a narrow lift", 0.0, 3000.0, 12.0, 4.0),
        ("a wide cut", 0.0, 500.0, -9.0, 0.4),
        ("a low shelf up", 1.0, 150.0, 9.0, 0.71),
        ("a high shelf up", 2.0, 3000.0, 9.0, 0.71),
        ("a high shelf down", 2.0, 3000.0, -9.0, 0.71),
        ("a low cut", 3.0, 200.0, 0.0, 0.71),
        ("a tilt", 7.0, 1000.0, 6.0, 0.71),
    ] {
        let settings = band(
            0,
            &[(EQ_SHAPE, shape), (EQ_HZ, hz), (EQ_GAIN, gain), (EQ_Q, q)],
        );
        let [music, pink] = [0, 1].map(|k| {
            let by = |settings: &[(usize, f64)]| loud(settings, &sounds[k]) - none[k];
            (by(&settings), by(&on(&settings)))
        });
        println!("Kit EQ auto gain, {what}: {music:+.2?} LU, pink {pink:+.2?}");
        assert!(music.1.abs() < 0.3, "{what}: {} LU", music.1);
        assert!(pink.1.abs() < 3.0, "{what} on pink noise: {} LU", pink.1);
    }
    let without = band(0, &[(EQ_HZ, 1000.0), (EQ_GAIN, 9.0), (EQ_Q, 0.3)]);
    let settings = on(&without);
    // It is no measure of the sound: the same gain from the first sample,
    // and on silence, and to a note where the band does nothing.
    let quiet = note_db(&settings, 20.0) - note_db(&without, 20.0);
    let high = note_db(&settings, 15_000.0) - note_db(&without, 15_000.0);
    assert!((quiet - high).abs() < 0.01 && high < -3.0, "{quiet} {high}");
}

#[test]
fn told_the_sound_it_is_on_auto_gain_is_right_for_that_one() {
    // Pink noise is what the average is furthest out on (the test before):
    // it has less in the bass than music and more at the top, and no more in
    // the middle than its two sides being alike puts there, which is all.
    let sound = pink(6.0);
    let loud = |settings: &[(usize, f64)]| {
        let mut meter = kit_dsp::Loudness::new(RATE);
        let out = both(&mut with(settings), &sound);
        out.iter().for_each(|x| meter.next(*x, *x));
        meter.integrated()
    };
    // A dB and a half more an octave from 100 Hz up, and all of it middle.
    let told: Vec<(usize, f64)> = (0..kit::HEARD_OCTAVES)
        .flat_map(|k| {
            let over = (k as f64 - (100.0f64 / 31.25).log2()).max(0.0);
            let middle = HEARD + kit::HEARD_OCTAVES + k;
            [(HEARD + k, 1.5 * over - 5.0), (middle, 100.0)]
        })
        .collect();
    let none = loud(&[]);
    for (what, shape, hz, gain, place) in [
        ("a low shelf up", 1.0, 150.0, 9.0, 0.0),
        ("a high shelf up", 2.0, 3000.0, 9.0, 0.0),
        ("a wide lift in the middle", 0.0, 1000.0, 9.0, 3.0),
        ("a wide lift on the sides", 0.0, 1000.0, 9.0, 4.0),
    ] {
        let bands = band(
            0,
            &[
                (EQ_SHAPE, shape),
                (EQ_HZ, hz),
                (EQ_GAIN, gain),
                (EQ_Q, 0.71),
                (EQ_PLACE, place),
            ],
        );
        let on = [&bands[..], &[(AUTO_GAIN, 1.0)]].concat();
        let average = loud(&on) - none;
        let by = loud(&[&on[..], &told].concat()) - none;
        println!("Kit EQ auto gain, {what}: {average:+.2} LU, told the sound {by:+.2}");
        assert!(by.abs() < 0.25, "{what}: {by} LU");
        assert!(average.abs() > 2.0 * by.abs(), "{what}: {average} LU");
    }
}

#[test]
fn two_bands_on_one_pitch_hold_what_is_loud_and_lift_what_is_quiet() {
    // What a second band the other way makes of one: over -30 it takes
    // 6 dB, under it adds 4, and at it neither has begun. As filters, and
    // with both in linear phase.
    let follows = |n: usize, below: f64, range: f64| {
        band(
            n,
            &[
                (EQ_HZ, 1000.0),
                (EQ_FOLLOWS, 1.0),
                (EQ_THRESHOLD, -30.0),
                (EQ_BELOW, below),
                (EQ_RANGE, range),
            ],
        )
    };
    let pair = [follows(0, 0.0, -6.0), follows(1, 1.0, 4.0)].concat();
    let linear = vec![
        (PHASE, 2.0),
        (LENGTH, 1.0),
        (LINEAR, 1.0),
        (LINEAR + 1, 1.0),
    ];
    for more in [vec![], linear] {
        let settings = [pair.clone(), more].concat();
        for (level, want) in [(-6.0f32, -6.0f32), (-30.0, 0.0), (-54.0, 4.0)] {
            let sound = signals::sine(RATE, 2.0, 1000.0, 10f32.powf(level / 20.0));
            let out = both(&mut with(&settings), &sound);
            let from = RATE as usize;
            let by = db(rms(&out[from..]) / rms(&sound[from..]));
            assert!((by - want).abs() < 0.15, "{level} dB: {by}, not {want}");
        }
    }
}

// A band over the middle that takes 12 dB from what stands out in it.
fn stood() -> Vec<(usize, f64)> {
    let mut settings = band(
        1,
        &[
            (EQ_HZ, 1000.0),
            (EQ_Q, 0.5),
            (EQ_FOLLOWS, 1.0),
            (EQ_THRESHOLD, -50.0),
            (EQ_RANGE, -12.0),
        ],
    );
    settings.push((STANDS + 1, 1.0));
    settings
}

// How loud `x` is at `hz`, beside itself at another time.
fn loud_at(x: &[f32], hz: f64) -> f32 {
    let turn = std::f64::consts::TAU * hz / f64::from(RATE);
    let (re, im) = x.iter().enumerate().fold((0.0, 0.0), |(re, im), (i, x)| {
        let (sin, cos) = (i as f64 * turn).sin_cos();
        (re + f64::from(*x) * cos, im + f64::from(*x) * sin)
    });
    re.hypot(im) as f32
}

#[test]
fn what_is_round_what_stands_out_can_go_down_with_it() {
    // A loud note, and one an octave over it too quiet to go down by
    // itself: with a spread of an octave it goes half as far.
    let loud = signals::sine(RATE, 3.0, 1000.0, 0.5);
    let quiet = signals::sine(RATE, 3.0, 2000.0, 0.001);
    let sound: Vec<f32> = loud.iter().zip(&quiet).map(|(a, b)| a + b).collect();
    let by = |spread: f64| {
        let settings = [stood(), vec![(SPREAD + 1, spread)]].concat();
        let out = both(&mut with(&settings), &sound);
        let at = |x: &[f32]| loud_at(&x[RATE as usize..], 2000.0);
        db(at(&out) / at(&sound))
    };
    assert!(by(0.0).abs() < 0.3, "{}", by(0.0));
    assert!((-6.0..-3.0).contains(&by(1.0)), "{}", by(1.0));
}

#[test]
fn a_band_can_turn_the_sound_down_where_the_sidechain_stands_out() {
    // Noise, and a note on the sidechain for half a second in the middle.
    // The noise goes down round that note, only while it sounds, and at
    // the same moment as filters and in linear phase.
    let n = 3 * RATE as usize;
    let noise: Vec<f32> = signals::white(RATE, 3.0).iter().map(|x| x * 0.1).collect();
    let (from, to) = (RATE as usize, 3 * RATE as usize / 2);
    let note: Vec<f32> = signals::sine(RATE, 3.0, 1000.0, 0.5)
        .into_iter()
        .enumerate()
        .map(|(i, x)| if (from..to).contains(&i) { x } else { 0.0 })
        .collect();
    let linear = vec![(PHASE, 2.0), (LENGTH, 1.0)];
    let quick = band(1, &[(EQ_RELEASE, 20.0)]);
    let run = |more: &[(usize, f64)]| {
        let settings = [stood(), quick.clone(), more.to_vec()].concat();
        let mut runner = with(&settings);
        let late = runner.latency() as usize;
        let pad = |x: &[f32]| [x, &vec![0.0; late][..]].concat();
        let sides = [pad(&noise), pad(&noise), pad(&note), pad(&note)];
        runner.render(&sides, n + late, 256).remove(0)[late..].to_vec()
    };
    // How much of what is near the note is gone, over a tenth of a second.
    let taken = |out: &[f32], at: usize| {
        let near = |x: &[f32]| {
            (0..20)
                .map(|k| loud_at(&x[at..at + 4_800], 981.0 + 2.0 * f64::from(k)).powi(2))
                .sum::<f32>()
                .sqrt()
        };
        db(near(out) / near(&noise))
    };
    let keyed = vec![(STANDS_KEY + 1, 1.0)];
    let (filters, straight) = (run(&keyed), run(&[linear, keyed.clone()].concat()));
    for at in [RATE as usize / 2, 5 * RATE as usize / 4, 2 * RATE as usize] {
        let (a, b) = (taken(&filters, at), taken(&straight, at));
        println!("Kit EQ stands out by the key at {at}: {a:.2} dB, linear {b:.2}");
        assert!(
            (a - b).abs() < 0.3,
            "{at}: {a} as filters, {b} in linear phase"
        );
        match (from..to).contains(&at) {
            true => assert!(a < -6.0, "{at}: {a}"),
            false => assert!(a.abs() < 0.3, "{at}: {a}"),
        }
    }
    // The edges too: the two are never a frame apart.
    let off = (0..20)
        .map(|k| RATE as usize * 9 / 10 + k * 1_600)
        .map(|at| (taken(&filters, at) - taken(&straight, at)).abs())
        .fold(0.0, f32::max);
    assert!(off < 1.0, "{off} dB apart as it comes and goes");
    // One saved with Key on before there was this goes by itself as it did.
    assert_eq!(run(&band(1, &[(EQ_KEYED, 1.0)])), run(&[]));
}

#[test]
fn a_band_goes_on_finding_its_threshold_however_loud_the_take_is() {
    // A note that is loud a tenth of the time. Set by hand, a threshold
    // that suits the loud take does nothing to the same take 30 dB down.
    let take = |by: f32| -> Vec<f32> {
        signals::sine(RATE, 20.0, 1000.0, 0.5 * by)
            .iter()
            .enumerate()
            .map(|(i, x)| {
                let beat = (i as f32 / RATE).fract();
                if beat < 0.1 { *x } else { *x * 0.06 }
            })
            .collect()
    };
    let turned = |sound: &[f32], finds: f64| {
        let follows = [
            (EQ_HZ, 1000.0),
            (EQ_Q, 1.0),
            (EQ_FOLLOWS, 1.0),
            (EQ_THRESHOLD, -20.0),
            (EQ_RANGE, -12.0),
            (EQ_RELEASE, 40.0),
        ];
        let settings = [band(1, &follows), vec![(FINDS + 1, finds)]].concat();
        let out = both(&mut with(&settings), sound);
        // The last of its loud parts, once it has come down.
        let at = 19 * RATE as usize + RATE as usize / 20;
        let loud = at..at + RATE as usize / 25;
        db(rms(&out[loud.clone()]) / rms(&sound[loud]))
    };
    let (loud, quiet) = (take(1.0), take(0.0316));
    assert!(turned(&loud, 0.0) < -5.0, "{}", turned(&loud, 0.0));
    assert!(turned(&quiet, 0.0).abs() < 0.1, "{}", turned(&quiet, 0.0));
    let (was, now) = (turned(&loud, 1.0), turned(&quiet, 1.0));
    assert!(was < -8.0, "{was}");
    assert!((now - was).abs() < 0.5, "{was} loud, {now} quiet");
}

#[test]
fn what_is_higher_can_be_reached_sooner_than_what_is_lower() {
    // Two notes as loud as each other, two octaves either side of the
    // band's pitch and just under its threshold: neither is turned, until
    // it leans by 6 dB for each.
    let two = |low: f64| {
        let note = signals::sine(RATE, 3.0, low as f32, 0.1);
        let other = signals::sine(RATE, 3.0, low as f32 * 16.0, 0.1);
        note.iter()
            .zip(&other)
            .map(|(a, b)| a + b)
            .collect::<Vec<f32>>()
    };
    let sound = two(250.0);
    let by = |lean: f64, hz: f64| {
        let settings = [
            stood(),
            band(1, &[(EQ_Q, 0.1), (EQ_THRESHOLD, -19.0)]),
            vec![(LEAN + 1, lean)],
        ]
        .concat();
        let out = both(&mut with(&settings), &sound);
        let at = |x: &[f32]| loud_at(&x[RATE as usize..], hz);
        db(at(&out) / at(&sound))
    };
    assert!(by(0.0, 250.0).abs() < 0.2, "{}", by(0.0, 250.0));
    assert!(by(0.0, 4000.0).abs() < 0.2, "{}", by(0.0, 4000.0));
    assert!(by(1.0, 250.0).abs() < 0.2, "{}", by(1.0, 250.0));
    assert!(by(1.0, 4000.0) < -2.0, "{}", by(1.0, 4000.0));
}

#[test]
fn a_band_can_turn_down_only_what_stands_out_in_it() {
    // A note in noise. Going by its level as a whole the band takes the
    // noise with it; going by what stands out it takes the note alone.
    let noise: Vec<f32> = signals::white(RATE, 3.0).iter().map(|x| x * 0.3).collect();
    let note = signals::sine(RATE, 3.0, 1000.0, 0.5);
    let sound: Vec<f32> = note.iter().zip(&noise).map(|(a, b)| a + b).collect();
    let mut whole = stood();
    whole.retain(|(index, _)| *index != STANDS + 1);
    let from = RATE as usize;
    // How loud the note is in it, once it has settled.
    let at = |x: &[f32]| loud_at(&x[from..], 1000.0);
    let by = |settings: &[(usize, f64)]| {
        let (sound_out, noise_out) = (
            both(&mut with(settings), &sound),
            both(&mut with(settings), &noise),
        );
        (
            db(at(&sound_out) / at(&sound)),
            db(rms(&noise_out[from..]) / rms(&noise[from..])),
        )
    };
    let (only, all) = (by(&stood()), by(&whole));
    println!("Kit EQ stands out: the note and the noise by {only:.2?} dB, as a whole {all:.2?}");
    assert!(
        (only.0 + 12.0).abs() < 0.5 && only.1.abs() < 0.3,
        "{only:?}"
    );
    assert!(all.0 < -6.0 && all.1 < -0.5, "{all:?}");
}

#[test]
fn only_a_band_that_goes_by_what_stands_out_makes_it_late() {
    let late = |settings: &[(usize, f64)]| with(settings).latency();
    assert_eq!(late(&stood()[..stood().len() - 1]), 0);
    let stands = late(&stood());
    assert!((4000..5000).contains(&stands), "{stands} samples");
    // Set so and not following the level, it is a band like any other.
    let set = [stood(), vec![(BANDS + EQ_BAND_SETTINGS + EQ_FOLLOWS, 0.0)]].concat();
    assert_eq!(late(&set), 0);
    // In linear phase it is late by both, and asks for no long filter.
    let linear = [
        stood(),
        vec![(PHASE, 2.0), (LENGTH, 1.0), (LINEAR + 1, 1.0)],
    ]
    .concat();
    assert_eq!(late(&linear), stands + 4080);
    // And how late goes with how finely it is found, which is nothing to
    // a plugin with no such band.
    let at = |which: f64| late(&[stood(), vec![(RESOLUTION, which)]].concat());
    let (quick, fine) = (at(0.0), at(2.0));
    assert_eq!(at(1.0), stands);
    assert!((2000..2700).contains(&quick), "{quick} samples");
    assert!((8500..9300).contains(&fine), "{fine} samples");
    assert_eq!(late(&[(RESOLUTION, 2.0)]), late(&[]));
}

// One band that follows the level and turns hits at 1 kHz down.
fn turns_hits_down() -> Vec<(usize, f64)> {
    let mut settings = band(
        0,
        &[
            (EQ_HZ, 1000.0),
            (EQ_FOLLOWS, 1.0),
            (EQ_THRESHOLD, -36.0),
            (EQ_RANGE, -12.0),
            (EQ_ATTACK, 2.0),
        ],
    );
    settings.extend(band(1, &[(EQ_HZ, 5000.0), (EQ_GAIN, 3.0)]));
    settings
}

#[test]
fn as_filters_it_is_late_by_how_far_ahead_a_band_hears_and_only_then() {
    let late = |more: &[(usize, f64)]| {
        let all = [turns_hits_down(), more.to_vec()].concat();
        let mut runner = with(&all);
        let playing = runner.latency();
        runner.set_rendering(true);
        (playing, runner.latency())
    };
    let twice = Twice::new(true).delay() as u32;
    assert_eq!(late(&[]), (0, twice));
    for (which, samples) in [(1.0, 240), (2.0, 480), (3.0, 960)] {
        let ahead = (AHEAD, which);
        assert_eq!(late(&[ahead]), (samples, samples + twice));
        // With an analog phase it is that and no more.
        assert_eq!(late(&[ahead, (PHASE, 1.0)]), (samples, samples));
        // In linear phase it was late already.
        let linear = [(PHASE, 2.0), (LINEAR, 1.0)];
        assert_eq!(late(&[&linear[..], &[ahead]].concat()), late(&linear));
        // With no band that follows the level there is nothing to hear for.
        assert_eq!(late(&[ahead, (BANDS + EQ_FOLLOWS, 0.0)]), (0, twice));
        assert_eq!(late(&[ahead, (BANDS + EQ_ON, 0.0)]), (0, twice));
    }
    // And a host is told as it changes.
    let key = |which: f64| {
        let all = with(&[turns_hits_down(), vec![(AHEAD, which)]].concat());
        KitEq::latency_key(&all.params)
    };
    let keys = [0.0, 1.0, 2.0, 3.0].map(key);
    (1..4).for_each(|n| assert!(!keys[..n].contains(&keys[n]), "{keys:?}"));
}

#[test]
fn hearing_ahead_as_filters_a_hit_is_turned_down_from_its_start() {
    // A hit of 1 kHz every half second.
    let hits: Vec<f32> = (0..2 * RATE as usize)
        .map(|i| {
            let since = (i % (RATE as usize / 2)) as f32 / RATE;
            0.5 * (-since / 0.05).exp() * (since * 1000.0 * std::f32::consts::TAU).sin()
        })
        .collect();
    // The level of the third hit's first two waves, as what comes out is
    // late by.
    let first = |more: &[(usize, f64)], rendering: bool| {
        let mut runner = with(&[turns_hits_down(), more.to_vec()].concat());
        runner.set_rendering(rendering);
        let late = runner.latency() as usize;
        let out = both(&mut runner, &hits);
        db(rms(&out[RATE as usize + late..][..96]) / rms(&hits[RATE as usize..][..96]))
    };
    // In linear phase too, for a band that is a filter after it (a render at
    // Best has it linear) and for one that is not.
    for (rendering, phase) in [false, true]
        .into_iter()
        .flat_map(|rendering| [0.0, 1.0, 2.0].map(|phase| (rendering, phase)))
    {
        let at = |ahead: f64| first(&[(PHASE, phase), (AHEAD, ahead)], rendering);
        let (level, ahead) = (at(0.0), at(2.0));
        assert!(
            ahead < level - 3.0,
            "render {rendering}, phase {phase}: {level} dB, ahead {ahead}"
        );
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
    let linear = [bands(4), vec![(PHASE, 2.0), (LENGTH, 1.0)]].concat();
    for (name, settings) in [("as filters", bands(0)), ("linear phase", linear)] {
        println!("{name}");
        for line in kit_test::checks::cost_of_playing_as_rendered::<KitEq>(&settings) {
            println!("  {line}");
        }
    }
}
