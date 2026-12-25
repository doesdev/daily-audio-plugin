//! What Small Hours itself promises: a lift of the bass and of the
//! top that is all there played quietly and steps back as the sound
//! gets louder.

use kit::{Param, Plugin, Runner};
use kit_dsp::{CoilBand, CoilKind, CoilShape, Coils};
use kit_test::signals;
use small_hours::{
    BASS, CORE, DRIVE, GAIN_IN, IRON, MATCH, MIX, OUTPUT, OVER, OVERSAMPLING, RING, SIZE,
    SmallHours, TOP, UNDER,
};

const RATE: f32 = 48_000.0;
// Oversampling off: the coils at the host's own rate.
const OFF: f64 = 1.0;

fn with(settings: &[(usize, f64)]) -> Runner<SmallHours> {
    let mut runner = Runner::<SmallHours>::new(RATE, 256);
    for &(index, plain) in settings {
        let p: &Param = &SmallHours::PARAMS[index];
        runner.params[index] = p.normalized(plain);
    }
    runner.settle();
    runner
}

fn both(runner: &mut Runner<SmallHours>, input: &[f32]) -> Vec<f32> {
    let sides = [input.to_vec(), input.to_vec()];
    runner.render(&sides, input.len(), 256).remove(0)
}

fn db(ratio: f64) -> f64 {
    20.0 * ratio.max(1e-12).log10()
}

fn rms(x: &[f32]) -> f32 {
    (x.iter().map(|s| s * s).sum::<f32>() / x.len() as f32).sqrt()
}

// The contour as its boards have it.
fn contour() -> Vec<(usize, f64)> {
    vec![
        (BASS, 8.0),
        (UNDER, 100.0),
        (TOP, 5.0),
        (OVER, 8000.0),
        (DRIVE, 70.0),
        (SIZE, 500.0),
        (IRON, 30.0),
        (OVERSAMPLING, OFF),
    ]
}

fn and(mut settings: Vec<(usize, f64)>, more: &[(usize, f64)]) -> Vec<(usize, f64)> {
    settings.extend_from_slice(more);
    settings
}

// How far a quiet tone at `hz` is lifted, in dB, with a note at
// 230 Hz as loud as `under` sounding with it.
fn lifted(settings: &[(usize, f64)], hz: f64, under: f64) -> f64 {
    let mut runner = with(settings);
    let n = RATE as usize;
    let turn = |f: f64, i: usize| 2.0 * std::f64::consts::PI * f * i as f64 / RATE as f64;
    let quiet = 0.001;
    let sound: Vec<f32> = (0..2 * n)
        .map(|i| (quiet * turn(hz, i).sin() + under * turn(230.0, i).sin()) as f32)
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
fn it_is_the_kits_two_tapped_shelves_on_one_core_sample_for_sample() {
    let mut runner = with(&contour());
    let sound: Vec<f32> = signals::sung(RATE).iter().map(|x| x * 0.8).collect();
    let ours = both(&mut runner, &sound);
    let late = runner.latency() as usize;

    let mut coils = Coils::<2>::new(RATE);
    let coil = CoilShape {
        drive: 0.7,
        size: 500.0,
        iron: 0.3,
    };
    let shelves = [
        (CoilKind::LowShelf, 100.0, 8.0),
        (CoilKind::HighShelf, 8000.0, 5.0),
    ];
    for (n, (kind, hz, gain_db)) in shelves.into_iter().enumerate() {
        let band = CoilBand {
            kind,
            hz,
            gain_db,
            q: RING,
        };
        coils.set(n, &band, &coil);
        coils.tapped(n, true);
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
fn played_quietly_the_contour_is_all_there() {
    let settings = contour();
    let (bass, top) = (
        lifted(&settings, 40.0, 0.0),
        lifted(&settings, 16_000.0, 0.0),
    );
    assert!((bass - 8.0).abs() < 0.6, "the bass is lifted {bass}");
    assert!((top - 5.0).abs() < 0.8, "the top is lifted {top}");
    // And the middle is left alone.
    let middle = lifted(&settings, 1000.0, 0.0);
    assert!(middle.abs() < 0.3, "the middle moves {middle}");
}

#[test]
fn the_louder_it_is_played_the_less_of_both_lifts_there_is() {
    let settings = contour();
    let bass = [0.0, 0.3, 0.7].map(|level| lifted(&settings, 40.0, level));
    let top = [0.0, 0.3, 0.7].map(|level| lifted(&settings, 16_000.0, level));
    assert!(bass[0] - bass[1] > 1.0, "the bass: {bass:?}");
    assert!(bass[1] - bass[2] > 0.5, "the bass: {bass:?}");
    assert!(bass[0] - bass[2] > 2.5, "the bass: {bass:?}");
    // The bass fills the core, and the top's lift goes with its own.
    assert!(top[0] - top[2] > 1.5, "the top: {top:?}");
    assert!(top[1] > top[2], "the top: {top:?}");
}

#[test]
fn with_no_drive_it_is_two_plain_shelves_at_any_level() {
    let settings = and(contour(), &[(DRIVE, 0.0)]);
    let quiet = lifted(&settings, 40.0, 0.0);
    for level in [0.3, 0.7] {
        let loud = lifted(&settings, 40.0, level);
        assert!((quiet - loud).abs() < 0.05, "{quiet} and {loud}");
    }
}

#[test]
fn however_loud_a_lift_never_falls_under_what_a_full_core_passes() {
    // 8 dB is 1.51 added, and 0.15 of that is 1.8 dB.
    let least = lifted(&and(contour(), &[(DRIVE, 100.0)]), 40.0, 0.95);
    assert!(least > 1.5, "the bass is lifted {least}");
}

#[test]
fn with_both_lifts_at_nothing_the_sound_comes_back_as_it_went_in() {
    let mut runner = with(&and(contour(), &[(BASS, 0.0), (TOP, 0.0)]));
    let sound = signals::sung(RATE);
    let out = both(&mut runner, &sound);
    let late = runner.latency() as usize;
    for (i, x) in sound.iter().enumerate().take(sound.len() - late).skip(100) {
        assert!((out[i + late] - x).abs() < 1e-5, "sample {i}");
    }
}

#[test]
fn with_none_of_it_in_the_mix_the_sound_comes_back_as_it_went_in() {
    let mut runner = with(&and(contour(), &[(MIX, 0.0)]));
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
fn its_meter_says_how_full_the_core_is_and_silence_empties_it() {
    let mut runner = with(&contour());
    both(&mut runner, &signals::sine(RATE, 0.5, 110.0, 0.7));
    let full = runner.meters()[CORE];
    assert!(full > 0.15, "the core reads {full}");
    both(&mut runner, &vec![0.0; 2 * RATE as usize]);
    assert!(runner.meters()[CORE] < 0.02);
}

#[test]
fn matched_it_goes_out_as_loud_as_it_came_in() {
    let tone = signals::sine(RATE, 3.0, 50.0, 0.05);
    let last = |x: &[f32]| rms(&x[x.len() - RATE as usize..]);
    let came = last(&tone);
    let loose = last(&both(&mut with(&contour()), &tone));
    let held = last(&both(&mut with(&and(contour(), &[(MATCH, 1.0)])), &tone));
    assert!((held / came - 1.0).abs() < 0.03, "{held} for {came}");
    // Left alone, a quiet low note is simply louder.
    assert!(loose > came * 1.5, "{loose} for {came}");
    // The trim is still the person's own on top.
    let trimmed = and(contour(), &[(MATCH, 1.0), (OUTPUT, -6.0)]);
    let low = last(&both(&mut with(&trimmed), &tone));
    assert!((low / came - 0.501).abs() < 0.02, "{low} for {came}");
}

#[test]
fn lifts_pushed_past_all_sense_stop_at_a_ceiling() {
    let settings = [(BASS, 12.0), (TOP, 12.0), (GAIN_IN, 24.0), (DRIVE, 0.0)];
    let out = both(&mut with(&settings), &signals::sine(RATE, 0.2, 50.0, 0.9));
    let peak = out.iter().fold(0.0f32, |m, s| m.max(s.abs()));
    assert!(peak <= 8.0, "it peaks at {peak}");
}

#[test]
fn what_the_second_winding_leaves_standing_is_taken_off() {
    use kit_test::checks::the_bend_leaves_no_offset;
    // As it opens, and with both lifts and the core as far as they go.
    the_bend_leaves_no_offset::<SmallHours>(&[]);
    the_bend_leaves_no_offset::<SmallHours>(&[
        (GAIN_IN, 12.0),
        (BASS, 12.0),
        (TOP, 12.0),
        (DRIVE, 100.0),
        (SIZE, 1000.0),
        (IRON, 100.0),
    ]);
}
