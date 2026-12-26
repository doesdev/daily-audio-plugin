//! What Ballast itself promises: bands on a core that a key fills,
//! and the key never heard.

use ballast::{
    BAND, BY_KEY, Ballast, CORE, DRIVE, GAIN, GAIN_IN, HZ, IRON, KEY, KEY_FROM, KEY_LEVEL, KEY_TO,
    KEYED, MATCH, MIX, ON, OUTPUT, OVERSAMPLING, Q, SHAPE, SIZE,
};
use kit::{Param, Plugin, Runner};
use kit_dsp::{CoilBand, CoilKind, CoilShape, Coils, Winding};
use kit_test::signals;

const RATE: f32 = 48_000.0;
// Oversampling off: the bands at the host's own rate.
const OFF: f64 = 1.0;

fn with(settings: &[(usize, f64)]) -> Runner<Ballast> {
    let mut runner = Runner::<Ballast>::new(RATE, 256);
    for &(index, plain) in settings {
        let p: &Param = &Ballast::PARAMS[index];
        runner.params[index] = p.normalized(plain);
    }
    runner.settle();
    runner
}

// The sound on both sides with `key` routed to the sidechain.
fn keyed(runner: &mut Runner<Ballast>, input: &[f32], key: &[f32]) -> Vec<f32> {
    let all = vec![input.to_vec(), input.to_vec(), key.to_vec(), key.to_vec()];
    runner.render(&all, input.len(), 256).remove(0)
}

fn db(ratio: f64) -> f64 {
    20.0 * ratio.max(1e-12).log10()
}

fn rms(x: &[f32]) -> f32 {
    (x.iter().map(|s| s * s).sum::<f32>() / x.len() as f32).sqrt()
}

fn tone(hz: f64, level: f64, n: usize) -> Vec<f32> {
    (0..n)
        .map(|i| (level * (2.0 * std::f64::consts::PI * hz * i as f64 / RATE as f64).sin()) as f32)
        .collect()
}

// One band, the middle one, lifting 6 dB at 2.5 kHz, with no drive
// of its own: only the key can move it. The sidechain is on.
fn one() -> Vec<(usize, f64)> {
    vec![
        (BAND + 4 + SHAPE, 0.0),
        (BAND + 4 + HZ, 2500.0),
        (BAND + 4 + GAIN, 6.0),
        (BAND + 4 + Q, 1.5),
        (ON, 0.0),
        (ON + 1, 1.0),
        (ON + 2, 0.0),
        (KEYED, 70.0),
        (DRIVE, 0.0),
        (SIZE, 120.0),
        (IRON, 30.0),
        (KEY, 1.0),
        (OVERSAMPLING, OFF),
    ]
}

fn and(mut settings: Vec<(usize, f64)>, more: &[(usize, f64)]) -> Vec<(usize, f64)> {
    settings.extend_from_slice(more);
    settings
}

// How far a quiet tone at 2.5 kHz is lifted, in dB, with `key`
// routed to the sidechain and `under` added to the sound itself.
fn lifted(settings: &[(usize, f64)], key: &[f32], under: &[f32]) -> f64 {
    let mut runner = with(settings);
    let n = RATE as usize;
    let quiet = 0.001;
    let sound: Vec<f32> = tone(2500.0, quiet, 2 * n)
        .iter()
        .zip(under)
        .map(|(a, b)| a + b)
        .collect();
    let out = keyed(&mut runner, &sound, key);
    let late = runner.latency() as usize;
    let turn = |i: usize| 2.0 * std::f64::consts::PI * 2500.0 * i as f64 / RATE as f64;
    let (mut s, mut c) = (0.0f64, 0.0f64);
    for (i, y) in out.iter().enumerate().take(2 * n).skip(n) {
        s += *y as f64 * turn(i - late).sin();
        c += *y as f64 * turn(i - late).cos();
    }
    db(2.0 * s.hypot(c) / n as f64 / quiet)
}

fn silence() -> Vec<f32> {
    vec![0.0; 2 * RATE as usize]
}

#[test]
fn it_is_the_kits_coils_with_the_key_through_the_kits_winding_sample_for_sample() {
    let settings = and(one(), &[(ON, 1.0), (ON + 2, 1.0), (DRIVE, 60.0)]);
    let mut runner = with(&settings);
    let sound: Vec<f32> = signals::sung(RATE).iter().map(|x| x * 0.8).collect();
    let key = tone(70.0, 0.6, sound.len());
    let ours = keyed(&mut runner, &sound, &key);
    let late = runner.latency() as usize;

    let mut coils = Coils::<3>::new(RATE);
    let coil = CoilShape {
        drive: 0.6,
        size: 120.0,
        iron: 0.3,
    };
    let bands = [
        (CoilKind::LowShelf, 120.0, 5.0, 0.8),
        (CoilKind::Bell, 2500.0, 6.0, 1.5),
        (CoilKind::HighShelf, 8000.0, 5.0, 0.8),
    ];
    for (n, (kind, hz, gain_db, q)) in bands.into_iter().enumerate() {
        let band = CoilBand {
            kind,
            hz,
            gain_db,
            q,
        };
        coils.set(n, &band, &coil);
    }
    coils.share(1.0);
    let mut winding = Winding::new(RATE);
    winding.set(120.0, 0.7);
    for (i, x) in sound.iter().enumerate().take(sound.len() - late) {
        let want = coils.next_beside(*x, winding.next(key[i]));
        let got = ours[i + late];
        assert!(
            (want - got).abs() < 1e-4,
            "sample {i}: {got}, the kit's {want}"
        );
    }
}

#[test]
fn a_key_takes_lift_off_the_band_for_as_long_as_it_sounds() {
    let n = 2 * RATE as usize;
    let alone = lifted(&one(), &silence(), &silence());
    assert!((alone - 6.0).abs() < 0.4, "with the key silent: {alone}");
    let quiet_key = lifted(&one(), &tone(70.0, 0.1, n), &silence());
    let loud_key = lifted(&one(), &tone(70.0, 0.7, n), &silence());
    assert!(alone - loud_key > 1.5, "alone {alone}, keyed {loud_key}");
    assert!(quiet_key > loud_key, "{quiet_key} then {loud_key}");
}

#[test]
fn the_key_is_never_heard() {
    // Silence in is silence out, whatever the key is doing.
    let mut runner = with(&and(one(), &[(KEYED, 100.0), (ON, 1.0), (ON + 2, 1.0)]));
    let n = RATE as usize;
    let out = keyed(&mut runner, &vec![0.0; n], &tone(70.0, 0.9, n));
    assert!(out.iter().all(|y| *y == 0.0));
}

#[test]
fn with_the_sidechain_on_and_nothing_routed_nothing_pushes() {
    let sound: Vec<f32> = signals::sung(RATE);
    let quiet = vec![0.0; sound.len()];
    let pushed = keyed(&mut with(&one()), &sound, &quiet);
    let unpushed = keyed(&mut with(&and(one(), &[(KEYED, 0.0)])), &sound, &quiet);
    assert_eq!(pushed, unpushed);
}

#[test]
fn with_no_sidechain_the_key_is_the_sound_itself_between_the_pitches_set() {
    let n = 2 * RATE as usize;
    let low = tone(70.0, 0.7, n);
    let own = and(one(), &[(KEY, 0.0)]);
    let alone = lifted(&own, &silence(), &silence());
    // A loud low note in the sound itself fills the core as a key
    // would, though the bands have no drive of their own.
    let followed = lifted(&own, &silence(), &low);
    assert!(alone - followed > 1.5, "alone {alone}, with it {followed}");
    // Followed only from 2 kHz up, the low note is not the key.
    let high_only = and(own.clone(), &[(KEY_FROM, 2000.0), (KEY_TO, 8000.0)]);
    let unfollowed = lifted(&high_only, &silence(), &low);
    assert!((alone - unfollowed).abs() < 0.2, "{alone}, {unfollowed}");
    // And what is routed to the sidechain is nothing to it then.
    let routed = lifted(&own, &low, &silence());
    assert!((alone - routed).abs() < 1e-6, "{alone}, {routed}");
}

#[test]
fn a_band_that_is_off_has_no_effect_whatever_it_is_set_to() {
    let run = |gain: f64, hz: f64| {
        let settings = and(
            one(),
            &[(DRIVE, 70.0), (BAND + GAIN, gain), (BAND + HZ, hz)],
        );
        let sound: Vec<f32> = signals::sung(RATE).iter().map(|x| x * 0.8).collect();
        let key = tone(70.0, 0.5, sound.len());
        keyed(&mut with(&settings), &sound, &key)
    };
    assert_eq!(run(5.0, 120.0), run(18.0, 400.0));
}

#[test]
fn with_every_band_off_the_sound_comes_back_as_it_went_in() {
    let mut runner = with(&and(one(), &[(ON + 1, 0.0)]));
    let sound = signals::sung(RATE);
    let out = keyed(&mut runner, &sound, &tone(70.0, 0.7, sound.len()));
    let late = runner.latency() as usize;
    for (i, x) in sound
        .iter()
        .enumerate()
        .take(sound.len() - late)
        .skip(24_000)
    {
        assert!((out[i + late] - x).abs() < 1e-6, "sample {i}");
    }
}

#[test]
fn with_none_of_it_in_the_mix_the_sound_comes_back_as_it_went_in() {
    let mut runner = with(&and(one(), &[(MIX, 0.0)]));
    let sound = signals::sung(RATE);
    let out = keyed(&mut runner, &sound, &tone(70.0, 0.7, sound.len()));
    let late = runner.latency() as usize;
    for (i, x) in sound
        .iter()
        .enumerate()
        .take(sound.len() - late)
        .skip(24_000)
    {
        assert!((out[i + late] - x).abs() < 1e-5, "sample {i}");
    }
}

#[test]
fn its_meters_say_how_loud_the_key_is_and_how_much_of_the_core_is_its_doing() {
    let mut runner = with(&one());
    let n = RATE as usize / 2;
    keyed(&mut runner, &tone(2500.0, 0.05, n), &tone(70.0, 0.7, n));
    let meters = runner.meters().to_vec();
    assert!(
        meters[KEY_LEVEL] > 0.8,
        "the key reads {}",
        meters[KEY_LEVEL]
    );
    assert!(meters[CORE] > 0.15, "the core reads {}", meters[CORE]);
    // The bands have no drive of their own: all of it is the key's.
    assert!(
        (meters[CORE] - meters[BY_KEY]).abs() < 0.05,
        "{} of {}",
        meters[BY_KEY],
        meters[CORE]
    );
    // With the key gone, both empty.
    keyed(&mut runner, &vec![0.0; 4 * n], &vec![0.0; 4 * n]);
    assert!(runner.meters()[CORE] < 0.02);
    assert!(runner.meters()[BY_KEY] < 0.02);
}

#[test]
fn matched_it_goes_out_as_loud_as_it_came_in() {
    let sound = tone(2500.0, 0.25, 3 * RATE as usize);
    let quiet = vec![0.0; sound.len()];
    let last = |x: &[f32]| rms(&x[x.len() - RATE as usize..]);
    let came = last(&sound);
    let loose = last(&keyed(&mut with(&one()), &sound, &quiet));
    let held = last(&keyed(
        &mut with(&and(one(), &[(MATCH, 1.0)])),
        &sound,
        &quiet,
    ));
    assert!((held / came - 1.0).abs() < 0.03, "{held} for {came}");
    assert!(loose > came * 1.5, "{loose} for {came}");
    // The trim is still the person's own on top.
    let trimmed = and(one(), &[(MATCH, 1.0), (OUTPUT, -6.0)]);
    let low = last(&keyed(&mut with(&trimmed), &sound, &quiet));
    assert!((low / came - 0.501).abs() < 0.02, "{low} for {came}");
}

#[test]
fn lifts_stacked_and_pushed_past_all_sense_stop_at_a_ceiling() {
    let mut settings = vec![(GAIN_IN, 24.0), (DRIVE, 0.0)];
    for n in 0..3 {
        settings.extend([
            (BAND + n * 4 + SHAPE, 0.0),
            (BAND + n * 4 + HZ, 1000.0),
            (BAND + n * 4 + GAIN, 18.0),
            (ON + n, 1.0),
        ]);
    }
    let sound = tone(1000.0, 0.5, RATE as usize / 5);
    let out = keyed(&mut with(&settings), &sound, &vec![0.0; sound.len()]);
    let peak = out.iter().fold(0.0f32, |m, s| m.max(s.abs()));
    assert!(peak <= 8.0, "it peaks at {peak}");
}

#[test]
fn what_a_steel_shelf_leaves_standing_is_taken_off() {
    use kit_test::checks::the_bend_leaves_no_offset;
    // As it opens, and with a low shelf on steel pushed as far as it
    // goes, with nothing else filling the core.
    the_bend_leaves_no_offset::<Ballast>(&[]);
    the_bend_leaves_no_offset::<Ballast>(&[
        (ballast::ON, 1.0),
        (ballast::BAND + ballast::SHAPE, 1.0),
        (ballast::BAND + ballast::HZ, 100.0),
        (ballast::BAND + ballast::GAIN, 12.0),
        (ballast::DRIVE, 100.0),
        (ballast::SIZE, 500.0),
        (ballast::IRON, 100.0),
        (ballast::KEYED, 0.0),
    ]);
}
