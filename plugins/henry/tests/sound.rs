//! What Henry itself promises: two peaks an octave apart on one core,
//! which nothing moves but the note, and which only go up.

use henry::{
    CORE, DRIVE, GAIN_IN, Henry, IRON, MATCH, MIX, OUTPUT, OVERSAMPLING, PEAK, Q, REST, SIZE, UPPER,
};
use kit::{Param, Plugin, Runner};
use kit_dsp::{CoilBand, CoilKind, CoilShape, Coils};
use kit_test::signals;

const RATE: f32 = 48_000.0;
// Oversampling off: the peaks at the host's own rate.
const OFF: f64 = 1.0;

fn with(settings: &[(usize, f64)]) -> Runner<Henry> {
    let mut runner = Runner::<Henry>::new(RATE, 256);
    for &(index, plain) in settings {
        let p: &Param = &Henry::PARAMS[index];
        runner.params[index] = p.normalized(plain);
    }
    runner.settle();
    runner
}

fn both(runner: &mut Runner<Henry>, input: &[f32]) -> Vec<f32> {
    let sides = [input.to_vec(), input.to_vec()];
    runner.render(&sides, input.len(), 256).remove(0)
}

fn db(ratio: f64) -> f64 {
    20.0 * ratio.max(1e-12).log10()
}

fn rms(x: &[f32]) -> f32 {
    (x.iter().map(|s| s * s).sum::<f32>() / x.len() as f32).sqrt()
}

// The plugin as its boards have it: resting at 450 Hz, 14 dB and
// 8 dB tall, on a coil that a played note fills.
fn wah() -> Vec<(usize, f64)> {
    vec![
        (REST, 450.0),
        (PEAK, 14.0),
        (UPPER, 8.0),
        (Q, 5.0),
        (DRIVE, 70.0),
        (SIZE, 1000.0),
        (IRON, 0.0),
        (OVERSAMPLING, OFF),
    ]
}

fn and(mut settings: Vec<(usize, f64)>, more: &[(usize, f64)]) -> Vec<(usize, f64)> {
    settings.extend_from_slice(more);
    settings
}

// How far a quiet tone at `hz` is lifted, in dB, with a note at
// 110 Hz as loud as `under` sounding beneath it.
fn lifted(settings: &[(usize, f64)], hz: f64, under: f64) -> f64 {
    let mut runner = with(settings);
    let n = RATE as usize;
    let turn = |f: f64, i: usize| 2.0 * std::f64::consts::PI * f * i as f64 / RATE as f64;
    let quiet = 0.001;
    let sound: Vec<f32> = (0..2 * n)
        .map(|i| (quiet * turn(hz, i).sin() + under * turn(110.0, i).sin()) as f32)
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
fn it_is_the_kits_two_coils_on_one_core_sample_for_sample() {
    let mut runner = with(&wah());
    let sound: Vec<f32> = signals::sung(RATE).iter().map(|x| x * 0.8).collect();
    let ours = both(&mut runner, &sound);
    let late = runner.latency() as usize;

    let mut coils = Coils::<2>::new(RATE);
    let coil = CoilShape {
        drive: 0.7,
        size: 1000.0,
        iron: 0.0,
    };
    for (n, (hz, gain_db)) in [(450.0, 14.0), (900.0, 8.0)].into_iter().enumerate() {
        let band = CoilBand {
            kind: CoilKind::Bell,
            hz,
            gain_db,
            q: 5.0,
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
fn played_quietly_the_peaks_are_where_they_rest_an_octave_apart() {
    let settings = wah();
    let (lower, upper) = (lifted(&settings, 450.0, 0.0), lifted(&settings, 900.0, 0.0));
    assert!((13.0..15.5).contains(&lower), "the lower lifts {lower}");
    assert!((7.0..9.5).contains(&upper), "the upper lifts {upper}");
    // Between them and over them there is little.
    let between = lifted(&settings, 640.0, 0.0);
    assert!(between < 4.0, "between them it lifts {between}");
}

#[test]
fn a_loud_note_moves_both_peaks_up_and_a_louder_one_further() {
    let settings = wah();
    // Where the lower peak rested there is less, and over it more.
    let rest = [0.0, 0.5, 1.0].map(|level| lifted(&settings, 450.0, level));
    let over = [0.0, 0.5, 1.0].map(|level| lifted(&settings, 600.0, level));
    assert!(rest[0] - rest[1] > 6.0, "at rest: {rest:?}");
    assert!(rest[1] > rest[2], "at rest: {rest:?}");
    assert!(over[1] - over[0] > 3.0, "over it: {over:?}");
    assert!(over[2] > over[1], "over it: {over:?}");
    // The upper peak has left where it rested too.
    let (was, is) = (lifted(&settings, 900.0, 0.0), lifted(&settings, 900.0, 0.5));
    assert!(was - is > 2.0, "the upper: {was} then {is}");
}

#[test]
fn nothing_moves_it_but_the_note_so_with_no_drive_it_stays_at_any_level() {
    let settings = and(wah(), &[(DRIVE, 0.0)]);
    for level in [0.0, 0.5, 1.0] {
        let lower = lifted(&settings, 450.0, level);
        assert!(
            (lower - 14.2).abs() < 0.5,
            "it lifts {lower} with {level} under it"
        );
    }
}

#[test]
fn it_only_goes_up_as_a_coil_on_nickel_does() {
    // Under where it rests there is never more than there was.
    let settings = wah();
    let quiet = lifted(&settings, 300.0, 0.0);
    for level in [0.1, 0.25, 0.5, 1.0] {
        let under = lifted(&settings, 300.0, level);
        assert!(under < quiet + 0.5, "{level}: {under} for {quiet}");
    }
}

#[test]
fn with_upper_at_nothing_there_is_one_peak() {
    let settings = and(wah(), &[(UPPER, 0.0)]);
    let (lower, upper) = (lifted(&settings, 450.0, 0.0), lifted(&settings, 900.0, 0.0));
    assert!((13.0..15.0).contains(&lower), "the lower lifts {lower}");
    assert!(upper < 1.0, "an octave over it lifts {upper}");
}

#[test]
fn with_none_of_it_in_the_mix_the_sound_comes_back_as_it_went_in() {
    let mut runner = with(&and(wah(), &[(MIX, 0.0)]));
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
    let mut runner = with(&wah());
    both(&mut runner, &signals::sine(RATE, 0.5, 220.0, 0.7));
    let full = runner.meters()[CORE];
    assert!(full > 0.15, "the core reads {full}");
    both(&mut runner, &vec![0.0; 2 * RATE as usize]);
    assert!(runner.meters()[CORE] < 0.02);
}

#[test]
fn matched_it_goes_out_as_loud_as_it_came_in() {
    let tone = signals::sine(RATE, 3.0, 450.0, 0.25);
    let last = |x: &[f32]| rms(&x[x.len() - RATE as usize..]);
    let came = last(&tone);
    let loose = last(&both(&mut with(&wah()), &tone));
    let held = last(&both(&mut with(&and(wah(), &[(MATCH, 1.0)])), &tone));
    assert!((held / came - 1.0).abs() < 0.03, "{held} for {came}");
    // Left alone, a note on the peak is simply louder.
    assert!(loose > came * 1.5, "{loose} for {came}");
    // The trim is still the person's own on top.
    let trimmed = and(wah(), &[(MATCH, 1.0), (OUTPUT, -6.0)]);
    let low = last(&both(&mut with(&trimmed), &tone));
    assert!((low / came - 0.501).abs() < 0.02, "{low} for {came}");
}

#[test]
fn tall_peaks_pushed_past_all_sense_stop_at_a_ceiling() {
    let settings = [(PEAK, 18.0), (UPPER, 18.0), (GAIN_IN, 24.0), (DRIVE, 0.0)];
    let out = both(&mut with(&settings), &signals::sine(RATE, 0.2, 450.0, 0.9));
    let peak = out.iter().fold(0.0f32, |m, s| m.max(s.abs()));
    assert!(peak <= 8.0, "it peaks at {peak}");
}

#[test]
fn with_upper_at_nothing_it_is_one_coil_sample_for_sample() {
    let mut runner = with(&and(wah(), &[(UPPER, 0.0)]));
    let sound: Vec<f32> = signals::sung(RATE).iter().map(|x| x * 0.8).collect();
    let ours = both(&mut runner, &sound);
    let late = runner.latency() as usize;

    let mut one = Coils::<1>::new(RATE);
    let coil = CoilShape {
        drive: 0.7,
        size: 1000.0,
        iron: 0.0,
    };
    let band = CoilBand {
        kind: CoilKind::Bell,
        hz: 450.0,
        gain_db: 14.0,
        q: 5.0,
    };
    one.set(0, &band, &coil);
    for (i, x) in sound.iter().enumerate().take(sound.len() - late) {
        let want = one.next(*x);
        assert!((want - ours[i + late]).abs() < 1e-4, "sample {i}");
    }
}
