//! What Bifilar itself promises: a band on the middle and a band on
//! the sides, on one core, each moved by the other half.

use bifilar::{
    BAND, Bifilar, CORE, DRIVE, FULL, GAIN, GAIN_IN, HZ, IRON, MATCH, MIX, ON, OUTPUT,
    OVERSAMPLING, Q, SHAPE, SHARE, SIZE,
};
use kit::{Param, Plugin, Runner};
use kit_dsp::{CoilBand, CoilKind, CoilShape, Inductor, decode, encode};
use kit_test::signals;

const RATE: f32 = 48_000.0;
// Oversampling off: the coils at the host's own rate.
const OFF: f64 = 1.0;
const MID: usize = 0;
const SIDE: usize = 1;

fn with(settings: &[(usize, f64)]) -> Runner<Bifilar> {
    let mut runner = Runner::<Bifilar>::new(RATE, 256);
    for &(index, plain) in settings {
        let p: &Param = &Bifilar::PARAMS[index];
        runner.params[index] = p.normalized(plain);
    }
    runner.settle();
    runner
}

// A middle and sides in, the middle and sides that come out.
fn halves(runner: &mut Runner<Bifilar>, mid: &[f32], side: &[f32]) -> (Vec<f32>, Vec<f32>) {
    let (left, right): (Vec<f32>, Vec<f32>) =
        mid.iter().zip(side).map(|(m, s)| decode(*m, *s)).unzip();
    let out = runner.render(&[left, right], mid.len(), 256);
    out[0]
        .iter()
        .zip(&out[1])
        .map(|(l, r)| encode(*l, *r))
        .unzip()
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

// A bell of 6 dB at 3 kHz on each half, on the whole of one core.
fn pair() -> Vec<(usize, f64)> {
    let mut settings = vec![
        (DRIVE, 70.0),
        (SHARE, 100.0),
        (SIZE, 120.0),
        (IRON, 30.0),
        (OVERSAMPLING, OFF),
    ];
    for half in [MID, SIDE] {
        settings.extend([
            (BAND + half * 4 + SHAPE, 0.0),
            (BAND + half * 4 + HZ, 3000.0),
            (BAND + half * 4 + GAIN, 6.0),
            (BAND + half * 4 + Q, 2.0),
            (ON + half, 1.0),
        ]);
    }
    settings
}

fn and(mut settings: Vec<(usize, f64)>, more: &[(usize, f64)]) -> Vec<(usize, f64)> {
    settings.extend_from_slice(more);
    settings
}

// How far a quiet tone at 3 kHz on one half is lifted, in dB, with a
// note at 200 Hz as loud as `under` on the other half, whose band is
// moved down to 200 Hz to be filled by it: a coil is filled by the
// sound its band is on, and a low band far sooner than a high one.
fn lifted(settings: &[(usize, f64)], probed: usize, under: f64) -> f64 {
    let low = and(settings.to_vec(), &[(BAND + (1 - probed) * 4 + HZ, 200.0)]);
    let mut runner = with(&low);
    let n = RATE as usize;
    let quiet = 0.001;
    let (probe, other) = (tone(3000.0, quiet, 2 * n), tone(200.0, under, 2 * n));
    let (mid, side) = match probed {
        MID => (probe, other),
        _ => (other, probe),
    };
    let (mid_out, side_out) = halves(&mut runner, &mid, &side);
    let out = if probed == MID { mid_out } else { side_out };
    let late = runner.latency() as usize;
    let turn = |i: usize| 2.0 * std::f64::consts::PI * 3000.0 * i as f64 / RATE as f64;
    let (mut s, mut c) = (0.0f64, 0.0f64);
    for (i, y) in out.iter().enumerate().take(2 * n).skip(n) {
        s += *y as f64 * turn(i - late).sin();
        c += *y as f64 * turn(i - late).cos();
    }
    db(2.0 * s.hypot(c) / n as f64 / quiet)
}

#[test]
fn it_is_two_of_the_kits_coils_each_told_the_others_flux_sample_for_sample() {
    let mut runner = with(&pair());
    let mid: Vec<f32> = signals::sung(RATE).iter().map(|x| x * 0.8).collect();
    let side = tone(170.0, 0.4, mid.len());
    let (mid_out, side_out) = halves(&mut runner, &mid, &side);
    let late = runner.latency() as usize;

    let coil = CoilShape {
        drive: 0.7,
        size: 120.0,
        iron: 0.3,
    };
    let band = CoilBand {
        kind: CoilKind::Bell,
        hz: 3000.0,
        gain_db: 6.0,
        q: 2.0,
    };
    let mut coils = [Inductor::new(RATE), Inductor::new(RATE)];
    coils.iter_mut().for_each(|c| c.set(&band, &coil));
    for i in 0..mid.len() - late {
        // Through the left and right and back, as the plugin has it.
        let (l, r) = decode(mid[i], side[i]);
        let (m, s) = encode(l, r);
        let felt = [coils[0].felt(), coils[1].felt()];
        let want = [
            coils[0].next_beside(m, felt[1]),
            coils[1].next_beside(s, felt[0]),
        ];
        assert!(
            (want[0] - mid_out[i + late]).abs() < 1e-4,
            "the middle at {i}"
        );
        assert!(
            (want[1] - side_out[i + late]).abs() < 1e-4,
            "the sides at {i}"
        );
    }
}

#[test]
fn a_loud_middle_moves_the_band_on_the_sides_and_loud_sides_the_middles() {
    for probed in [SIDE, MID] {
        let alone = lifted(&pair(), probed, 0.0);
        let beside = lifted(&pair(), probed, 0.7);
        assert!((alone - 6.0).abs() < 0.4, "half {probed} alone: {alone}");
        assert!(
            alone - beside > 1.5,
            "half {probed}: alone {alone}, beside a loud other {beside}"
        );
    }
}

#[test]
fn with_no_core_shared_each_half_is_left_to_itself() {
    let apart = and(pair(), &[(SHARE, 0.0)]);
    for probed in [SIDE, MID] {
        let (alone, beside) = (lifted(&apart, probed, 0.0), lifted(&apart, probed, 0.7));
        assert!((alone - beside).abs() < 0.05, "{alone} and {beside}");
    }
}

#[test]
fn a_band_that_is_off_leaves_its_half_as_it_came_and_puts_nothing_in_the_core() {
    // The sides' band off: the sides come back as they went in, and
    // the middle is what it would be on a core of its own.
    let off = and(pair(), &[(ON + SIDE, 0.0)]);
    let mid: Vec<f32> = signals::sung(RATE).iter().map(|x| x * 0.8).collect();
    let side = tone(170.0, 0.6, mid.len());
    let mut runner = with(&off);
    let (mid_off, side_off) = halves(&mut runner, &mid, &side);
    let late = runner.latency() as usize;
    for (i, s) in side.iter().enumerate().take(side.len() - late).skip(100) {
        assert!((side_off[i + late] - s).abs() < 1e-5, "the sides at {i}");
    }
    let (mid_apart, _) = halves(&mut with(&and(pair(), &[(SHARE, 0.0)])), &mid, &side);
    for i in 0..mid.len() {
        assert!(
            (mid_off[i] - mid_apart[i]).abs() < 1e-5,
            "the middle at {i}"
        );
    }
    // And whatever the band that is off is set to makes no odds.
    let reset = and(
        off,
        &[(BAND + SIDE * 4 + GAIN, 18.0), (BAND + SIDE * 4 + HZ, 90.0)],
    );
    let (mid_reset, side_reset) = halves(&mut with(&reset), &mid, &side);
    assert_eq!(mid_off, mid_reset);
    assert_eq!(side_off, side_reset);
}

#[test]
fn a_sound_with_no_sides_gets_none() {
    use kit_test::checks::{Half, nothing_is_put_on_a_half_that_was_silent};
    nothing_is_put_on_a_half_that_was_silent::<Bifilar>(&pair(), Half::Side);
}

#[test]
fn the_halves_are_as_late_and_as_loud_as_each_other() {
    // The same band on both, each on a core of its own: the same
    // sound on the middle and on the sides comes out the same.
    let apart = and(pair(), &[(SHARE, 0.0)]);
    let sound: Vec<f32> = signals::sung(RATE).iter().map(|x| x * 0.5).collect();
    let (mid, side) = halves(&mut with(&apart), &sound, &sound);
    for i in 0..sound.len() {
        assert!((mid[i] - side[i]).abs() < 1e-5, "sample {i}");
    }
}

#[test]
fn with_none_of_it_in_the_mix_the_sound_comes_back_as_it_went_in() {
    let mut runner = with(&and(pair(), &[(MIX, 0.0)]));
    let mid = signals::sung(RATE);
    let side = tone(500.0, 0.3, mid.len());
    let (mid_out, side_out) = halves(&mut runner, &mid, &side);
    let late = runner.latency() as usize;
    for i in 24_000..mid.len() - late {
        assert!(
            (mid_out[i + late] - mid[i]).abs() < 1e-5,
            "the middle at {i}"
        );
        assert!(
            (side_out[i + late] - side[i]).abs() < 1e-5,
            "the sides at {i}"
        );
    }
}

#[test]
fn its_meters_say_which_half_has_filled_the_core() {
    let mut runner = with(&and(pair(), &[(BAND + MID * 4 + HZ, 200.0)]));
    let n = RATE as usize / 2;
    halves(&mut runner, &tone(200.0, 0.7, n), &tone(3000.0, 0.001, n));
    let meters = runner.meters().to_vec();
    assert!(
        meters[FULL + MID] > 0.15,
        "the middle: {}",
        meters[FULL + MID]
    );
    assert!(meters[FULL + MID] > 4.0 * meters[FULL + SIDE]);
    // The core is at least as full as either half alone has it.
    assert!(meters[CORE] >= meters[FULL + MID] - 0.05);
    // Silence empties both.
    halves(&mut runner, &vec![0.0; 4 * n], &vec![0.0; 4 * n]);
    assert!(runner.meters()[FULL + MID] < 0.02);
    assert!(runner.meters()[FULL + SIDE] < 0.02);
}

#[test]
fn matched_it_goes_out_as_loud_as_it_came_in() {
    let mid = tone(3000.0, 0.25, 3 * RATE as usize);
    let side = vec![0.0; mid.len()];
    let last = |x: &[f32]| rms(&x[x.len() - RATE as usize..]);
    let came = last(&mid);
    let loose = last(&halves(&mut with(&pair()), &mid, &side).0);
    let held = last(&halves(&mut with(&and(pair(), &[(MATCH, 1.0)])), &mid, &side).0);
    assert!((held / came - 1.0).abs() < 0.03, "{held} for {came}");
    assert!(loose > came * 1.5, "{loose} for {came}");
    // The trim is still the person's own on top.
    let trimmed = and(pair(), &[(MATCH, 1.0), (OUTPUT, -6.0)]);
    let low = last(&halves(&mut with(&trimmed), &mid, &side).0);
    assert!((low / came - 0.501).abs() < 0.02, "{low} for {came}");
}

#[test]
fn lifts_pushed_past_all_sense_stop_at_a_ceiling() {
    let mut settings = vec![(GAIN_IN, 24.0), (DRIVE, 0.0)];
    for half in [MID, SIDE] {
        settings.extend([
            (BAND + half * 4 + SHAPE, 0.0),
            (BAND + half * 4 + HZ, 1000.0),
            (BAND + half * 4 + GAIN, 18.0),
        ]);
    }
    let sound = tone(1000.0, 0.9, RATE as usize / 5);
    let out = with(&settings).render(&[sound.clone(), sound.clone()], sound.len(), 256);
    let peak = out[0].iter().fold(0.0f32, |m, s| m.max(s.abs()));
    assert!(peak <= 8.0, "it peaks at {peak}");
}

#[test]
fn a_coil_is_filled_by_sound_in_its_band_and_hardly_by_sound_far_under_it() {
    // A loud low note on the middle, far under the middle's band at
    // 3 kHz, leaves the sides' band where it was.
    let mut runner = with(&pair());
    let n = RATE as usize;
    let quiet = 0.001;
    let (mid, side) = (tone(80.0, 0.7, 2 * n), tone(3000.0, quiet, 2 * n));
    let (_, out) = halves(&mut runner, &mid, &side);
    let late = runner.latency() as usize;
    let turn = |i: usize| 2.0 * std::f64::consts::PI * 3000.0 * i as f64 / RATE as f64;
    let (mut s, mut c) = (0.0f64, 0.0f64);
    for (i, y) in out.iter().enumerate().take(2 * n).skip(n) {
        s += *y as f64 * turn(i - late).sin();
        c += *y as f64 * turn(i - late).cos();
    }
    let lift = db(2.0 * s.hypot(c) / n as f64 / quiet);
    assert!((lift - 6.0).abs() < 0.1, "it lifts {lift}");
}

#[test]
fn what_a_steel_shelf_leaves_standing_is_taken_off() {
    use kit_test::checks::the_bend_leaves_no_offset;
    // As it opens, and with a low shelf on steel pushed as far as it goes.
    the_bend_leaves_no_offset::<Bifilar>(&[]);
    the_bend_leaves_no_offset::<Bifilar>(&[
        (bifilar::BAND + bifilar::SHAPE, 1.0),
        (bifilar::BAND + bifilar::HZ, 100.0),
        (bifilar::BAND + bifilar::GAIN, 12.0),
        (bifilar::DRIVE, 100.0),
        (bifilar::SIZE, 500.0),
        (bifilar::IRON, 100.0),
    ]);
}
