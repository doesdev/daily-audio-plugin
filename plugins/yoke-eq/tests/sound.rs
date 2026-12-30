//! What Yoke itself promises: three bands of coils wound on one
//! core. Written before the code that keeps each promise.

use kit::{Param, Plugin, Runner};
use kit_dsp::{CoilBand, CoilKind, CoilShape, Coils};
use kit_test::signals;
use yoke_eq::{
    BAND, CORE, DRIVE, FULL, GAIN, GAIN_IN, HZ, IRON, MIX, ON, OVERSAMPLING, Q, SHAPE, SHARE, SIZE,
    YokeEq,
};

const RATE: f32 = 48_000.0;
// Oversampling off: the bands at the host's own rate.
const OFF: f64 = 1.0;

fn with(settings: &[(usize, f64)]) -> Runner<YokeEq> {
    let mut runner = Runner::<YokeEq>::new(RATE, 256);
    for &(index, plain) in settings {
        let p: &Param = &YokeEq::PARAMS[index];
        runner.params[index] = p.normalized(plain);
    }
    runner.settle();
    runner
}

fn both(runner: &mut Runner<YokeEq>, input: &[f32]) -> Vec<f32> {
    let sides = [input.to_vec(), input.to_vec()];
    runner.render(&sides, input.len(), 256).remove(0)
}

fn db(ratio: f64) -> f64 {
    20.0 * ratio.max(1e-12).log10()
}

// The settings of band `n` (0 low, 1 middle, 2 top).
fn band(n: usize, kind: f64, hz: f64, gain: f64, q: f64) -> Vec<(usize, f64)> {
    let at = BAND + n * 4;
    vec![
        (at + SHAPE, kind),
        (at + HZ, hz),
        (at + GAIN, gain),
        (at + Q, q),
    ]
}

// A low shelf lifting, a middle bell cutting and a top bell lifting.
fn stack() -> Vec<(usize, f64)> {
    let mut all = band(0, 1.0, 120.0, 9.0, 1.0);
    all.extend(band(1, 0.0, 900.0, -3.0, 1.2));
    all.extend(band(2, 0.0, 3000.0, 9.0, 3.0));
    all.extend([(OVERSAMPLING, OFF), (SIZE, 120.0), (IRON, 30.0)]);
    all
}

// How loud a quiet tone at `hz` comes out against how loud it went
// in, in dB, with a low note at `under` sounding beneath it.
fn riding(settings: &[(usize, f64)], hz: f64, under: f64) -> f64 {
    let mut runner = with(settings);
    let n = RATE as usize;
    let turn = |f: f64, i: usize| 2.0 * std::f64::consts::PI * f * i as f64 / RATE as f64;
    let quiet = 0.001;
    let sound: Vec<f32> = (0..2 * n)
        .map(|i| (quiet * turn(hz, i).sin() + under * turn(70.0, i).sin()) as f32)
        .collect();
    let out = both(&mut runner, &sound);
    let late = runner.latency() as usize;
    let (mut s, mut c) = (0.0f64, 0.0f64);
    for (i, y) in out.iter().enumerate().take(2 * n).skip(n) {
        s += *y as f64 * turn(hz, i - late).sin();
        c += *y as f64 * turn(hz, i - late).cos();
    }
    db(2.0 * s.hypot(c) / n as f64 / quiet)
}

#[test]
fn it_is_the_kits_coils_sample_for_sample() {
    let mut settings = stack();
    settings.extend([(DRIVE, 60.0), (SHARE, 100.0)]);
    let mut runner = with(&settings);
    let sound: Vec<f32> = signals::sung(RATE).iter().map(|x| x * 0.8).collect();
    let ours = both(&mut runner, &sound);
    let late = runner.latency() as usize;

    let mut coils = Coils::<3>::new(RATE);
    let coil = CoilShape {
        drive: 0.6,
        size: 120.0,
        iron: 0.3,
    };
    let bands = [
        (CoilKind::LowShelf, 120.0, 9.0, 1.0),
        (CoilKind::Bell, 900.0, -3.0, 1.2),
        (CoilKind::Bell, 3000.0, 9.0, 3.0),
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
    for (i, x) in sound.iter().enumerate().take(sound.len() - late) {
        let want = coils.next(*x);
        let got = ours[i + late];
        assert!(
            (want - got).abs() < 1e-4,
            "sample {i}: {got}, the kit's {want}"
        );
    }
}

#[test]
fn with_no_drive_it_is_three_plain_bands_at_any_level() {
    let mut settings = stack();
    settings.push((DRIVE, 0.0));
    for level in [0.0, 0.5] {
        let top = riding(&settings, 3000.0, level);
        assert!(
            (top - 9.0).abs() < 0.4,
            "the top lifts {top} with {level} under it"
        );
    }
}

#[test]
fn on_one_core_a_loud_low_note_takes_lift_off_the_top_band() {
    let mut apart = stack();
    apart.extend([(DRIVE, 80.0), (SHARE, 0.0)]);
    let mut together = stack();
    together.extend([(DRIVE, 80.0), (SHARE, 100.0)]);
    let (a, t) = (riding(&apart, 3000.0, 0.7), riding(&together, 3000.0, 0.7));
    assert!(a - t > 1.5, "apart the top lifts {a}, on one core {t}");
    // Played quietly, sharing changes nothing.
    let (a, t) = (riding(&apart, 3000.0, 0.0), riding(&together, 3000.0, 0.0));
    assert!((a - t).abs() < 0.05, "quietly: {a} and {t}");
}

#[test]
fn with_none_of_it_in_the_mix_the_sound_comes_back_as_it_went_in() {
    let mut settings = stack();
    settings.extend([(DRIVE, 80.0), (SHARE, 100.0), (MIX, 0.0)]);
    let mut runner = with(&settings);
    let sound = signals::sung(RATE);
    let out = both(&mut runner, &sound);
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
fn its_meters_say_how_full_the_core_is_and_which_band_filled_it() {
    let mut settings = stack();
    settings.extend([(DRIVE, 80.0), (SHARE, 100.0)]);
    let mut runner = with(&settings);
    let low = signals::sine(RATE, 0.5, 70.0, 0.7);
    both(&mut runner, &low);
    let meters = runner.meters().to_vec();
    assert!(meters[CORE] > 0.15, "the core reads {}", meters[CORE]);
    assert!(
        meters[FULL] > meters[FULL + 2],
        "a low note is the low band's doing: {} and {}",
        meters[FULL],
        meters[FULL + 2]
    );
    // Silence empties it.
    both(&mut runner, &vec![0.0; RATE as usize]);
    assert!(runner.meters()[CORE] < 0.02);
}

#[test]
fn lifts_stacked_and_pushed_past_all_sense_stop_at_a_ceiling() {
    let mut settings = band(0, 0.0, 1000.0, 18.0, 1.0);
    settings.extend(band(1, 0.0, 1000.0, 18.0, 1.0));
    settings.extend(band(2, 0.0, 1000.0, 18.0, 1.0));
    settings.extend([(GAIN_IN, 24.0), (DRIVE, 0.0)]);
    let out = both(&mut with(&settings), &signals::sine(RATE, 0.2, 1000.0, 0.5));
    let peak = out.iter().fold(0.0f32, |m, s| m.max(s.abs()));
    assert!(peak <= 8.0, "it peaks at {peak}");
}

#[test]
fn a_band_that_is_off_has_no_effect_whatever_it_is_set_to() {
    // The middle band off and set two ways: nothing of it is heard,
    // and the other two are the kit's pair, sample for sample.
    let run = |gain: f64, hz: f64| {
        let mut settings = stack();
        settings.extend([(DRIVE, 80.0), (SHARE, 100.0), (ON + 1, 0.0)]);
        settings.extend([(BAND + 4 + GAIN, gain), (BAND + 4 + HZ, hz)]);
        let mut runner = with(&settings);
        let sound: Vec<f32> = signals::sung(RATE).iter().map(|x| x * 0.8).collect();
        let late = runner.latency() as usize;
        (both(&mut runner, &sound), sound, late)
    };
    let (cut, sound, late) = run(-3.0, 900.0);
    let (lifted, _, _) = run(18.0, 200.0);
    assert_eq!(cut, lifted);

    let mut pair = Coils::<2>::new(RATE);
    let coil = CoilShape {
        drive: 0.8,
        size: 120.0,
        iron: 0.3,
    };
    let bands = [
        (CoilKind::LowShelf, 120.0, 9.0, 1.0),
        (CoilKind::Bell, 3000.0, 9.0, 3.0),
    ];
    for (n, (kind, hz, gain_db, q)) in bands.into_iter().enumerate() {
        let band = CoilBand {
            kind,
            hz,
            gain_db,
            q,
        };
        pair.set(n, &band, &coil);
    }
    pair.share(1.0);
    for (i, x) in sound.iter().enumerate().take(sound.len() - late) {
        let want = pair.next(*x);
        assert!((want - cut[i + late]).abs() < 1e-4, "sample {i}");
    }
}

#[test]
fn what_a_steel_shelf_leaves_standing_is_taken_off() {
    use kit_test::checks::the_bend_leaves_no_offset;
    // As it opens, and with a low shelf on steel pushed as far as it goes.
    the_bend_leaves_no_offset::<YokeEq>(&[]);
    the_bend_leaves_no_offset::<YokeEq>(&[
        (yoke_eq::BAND + yoke_eq::SHAPE, 1.0),
        (yoke_eq::BAND + yoke_eq::HZ, 100.0),
        (yoke_eq::BAND + yoke_eq::GAIN, 12.0),
        (yoke_eq::DRIVE, 100.0),
        (yoke_eq::SIZE, 500.0),
        (yoke_eq::IRON, 100.0),
    ]);
}

// How far a note is lifted, four turns of it at a time, as its level
// goes from 40 dB down to 1 and back over six seconds: its level and
// the lift, on the way up and on the way back.
fn swelled(settings: &[(usize, f64)], note: f64) -> [Vec<(f64, f64)>; 2] {
    let rate = RATE as f64;
    let n = 6 * RATE as usize;
    let level = |i: usize| -1.0 - 13.0 * (i as f64 / rate - 3.0).abs();
    let input: Vec<f32> = (0..n)
        .map(|i| {
            let turn = 2.0 * std::f64::consts::PI * note * i as f64 / rate;
            (10f64.powf(level(i) / 20.0) * turn.sin()) as f32
        })
        .collect();
    let mut runner = with(settings);
    let late = runner.latency() as usize;
    let out = both(&mut runner, &input);
    let step = (rate / note * 4.0) as usize;
    let loud = |sound: &[f32]| sound.iter().map(|x| (x * x) as f64).sum::<f64>();
    let all: Vec<(f64, f64)> = (0..(n - late) / step)
        .map(|w| {
            let from = w * step;
            let came = loud(&input[from..from + step]);
            let made = loud(&out[from + late..from + late + step]);
            (level(from + step / 2), db((made / came).sqrt()))
        })
        .collect();
    let half = all.len() / 2;
    [
        all[..half].to_vec(),
        all[half..].iter().rev().copied().collect(),
    ]
}

// What the lift is at a level.
fn at(way: &[(f64, f64)], level: f64) -> f64 {
    way.iter()
        .min_by(|a, b| (a.0 - level).abs().total_cmp(&(b.0 - level).abs()))
        .unwrap()
        .1
}

// The picture says a G2 is caught at 21.4 dB down by a band as this
// one is, and let go at 24.7, by itself; a band before it in the row
// brings both down by what it lifts the note, and sharing the core
// moves them by a dB or so.
#[test]
fn a_narrow_band_keeps_hold_of_a_note_as_it_dies_shared_core_or_not() {
    for (share, low, before) in [(0.0, 0.0, 0.0), (100.0, 0.0, 0.0), (100.0, 4.0, 3.2)] {
        let mut settings = band(0, 1.0, 120.0, low, 1.0);
        settings.extend(band(1, 0.0, 73.4, 12.0, 4.0));
        settings.extend(band(2, 0.0, 3200.0, 0.0, 1.0));
        settings.extend([(DRIVE, 70.0), (SHARE, share), (SIZE, 100.0), (IRON, 0.0)]);
        let [up, down] = swelled(&settings, 98.0);
        let between = -23.0 - before;
        let (rising, dying) = (at(&up, between), at(&down, between));
        assert!(
            dying - rising > 6.0,
            "share {share}, low {low}: {rising} dB rising, {dying} dying"
        );
        for clear in [-15.0 - before, -29.0 - before] {
            let apart = (at(&up, clear) - at(&down, clear)).abs();
            assert!(
                apart < 2.0,
                "share {share}, low {low}: {apart} dB at {clear}"
            );
        }
    }
}
