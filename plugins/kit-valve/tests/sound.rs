//! What Kit Valve promises: that it is the kit's valve and nothing
//! else. Written before the code that keeps each promise.

use kit::{Param, Plugin, Runner};
use kit_dsp::{Tube, TubeShape};
use kit_test::signals;
use kit_valve::{
    GAIN_IN, KitValve, MATCH, MIX, OUTPUT, OVERSAMPLING, TUBE_BIAS, TUBE_BLOOM, TUBE_FEEDBACK,
    TUBE_GLOW, TUBE_GRID, TUBE_SAG, TUBE_STAGE,
};

const RATE: f32 = 48_000.0;
// Oversampling off, so the valve runs at the rate it is fed and can
// be held against the kit's own, sample for sample.
const OFF: (usize, f64) = (OVERSAMPLING, 1.0);

// A runner with each named setting at a value in its own terms.
fn with(settings: &[(usize, f64)]) -> Runner<KitValve> {
    let mut runner = Runner::<KitValve>::new(RATE, 256);
    for &(index, plain) in settings {
        let p: &Param = &KitValve::PARAMS[index];
        runner.params[index] = p.normalized(plain);
    }
    runner
}

// The left channel for `input`, once the settings have been eased to,
// with what the plugin is late by taken off the front.
fn settled(runner: &mut Runner<KitValve>, input: &[f32]) -> Vec<f32> {
    let lead = vec![vec![0.0; RATE as usize / 2]];
    runner.render(&lead, lead[0].len(), 256);
    let late = runner.latency() as usize;
    let padded: Vec<f32> = input.iter().copied().chain(vec![0.0; late]).collect();
    let out = runner
        .render(std::slice::from_ref(&padded), padded.len(), 256)
        .remove(0);
    out[late..].to_vec()
}

fn rms(x: &[f32]) -> f32 {
    (x.iter().map(|s| s * s).sum::<f32>() / x.len() as f32).sqrt()
}

// How much of `x` is at `hz`: the level of that one pitch.
fn at(x: &[f32], hz: f32) -> f32 {
    let w = std::f32::consts::TAU * hz / RATE;
    let (re, im) = x
        .iter()
        .enumerate()
        .fold((0.0f64, 0.0f64), |(re, im), (i, s)| {
            let (sin, cos) = (w * i as f32).sin_cos();
            (re + (*s * cos) as f64, im + (*s * sin) as f64)
        });
    (2.0 * (re * re + im * im).sqrt() / x.len() as f64) as f32
}

// A second of a 200 Hz tone, which fits a whole number of times.
fn tone(gain: f32) -> Vec<f32> {
    signals::sine(RATE, 1.0, 200.0, gain)
}

// Every setting of the valve at once, in the plugin's terms.
const SHAPED: [(usize, f64); 7] = [
    (TUBE_STAGE, 0.0),
    (TUBE_BIAS, 30.0),
    (TUBE_GRID, 60.0),
    (TUBE_BLOOM, 40.0),
    (TUBE_FEEDBACK, 20.0),
    (TUBE_SAG, 50.0),
    (TUBE_GLOW, 35.0),
];

#[test]
fn it_is_the_kit_s_valve_sample_for_sample() {
    // The plugin with oversampling off, its levels at nought and Mix
    // full, against `kit_dsp::Tube` fed the same sound and set the
    // same. Nothing of the plugin's own is between the two.
    let input = signals::sung(RATE);
    let settings = [
        SHAPED.as_slice(),
        &[OFF, (GAIN_IN, 0.0), (OUTPUT, 0.0), (MIX, 100.0)],
    ]
    .concat();
    let out = settled(&mut with(&settings), &input);

    let mut tube = Tube::new(RATE);
    tube.set(TubeShape {
        stage: 0,
        bias: 0.30,
        grid: 0.60,
        bloom: 0.40,
        feedback: 0.20,
        sag: 0.50,
        glow: 0.35,
    });
    tube.turns(kit_dsp::PLAYING_TURNS);
    // The plugin ran half a second of silence first, as `settled` does.
    (0..RATE as usize / 2).for_each(|_| {
        tube.next(0.0, 0.0);
    });
    let own: Vec<f32> = input.iter().map(|x| tube.next(*x, 0.0)).collect();
    let worst = out
        .iter()
        .zip(&own)
        .map(|(a, b)| (a - b).abs())
        .fold(0.0f32, f32::max);
    assert!(worst < 1e-4, "off the kit's valve by up to {worst}");
}

#[test]
fn a_quiet_sound_goes_through_as_it_came_and_a_loud_one_is_bent() {
    let harmonics = |x: &[f32]| {
        (2..=7)
            .map(|k| at(x, 200.0 * k as f32).powi(2))
            .sum::<f32>()
            .sqrt()
    };
    let quiet = settled(&mut with(&[]), &tone(0.01));
    assert!(
        (rms(&quiet) / rms(&tone(0.01)) - 1.0).abs() < 0.03,
        "a quiet tone came out at {} of itself",
        rms(&quiet) / rms(&tone(0.01))
    );
    assert!(harmonics(&quiet) < at(&quiet, 200.0) * 0.01);
    // The same tone pushed in harder and harder is bent more and more.
    let bent: Vec<f32> = [0.0, 12.0, 24.0]
        .iter()
        .map(|db| {
            let out = settled(&mut with(&[(GAIN_IN, *db)]), &tone(0.25));
            harmonics(&out) / at(&out, 200.0)
        })
        .collect();
    assert!(bent[0] < bent[1] && bent[1] < bent[2], "{bent:?}");
    assert!(
        bent[2] > 0.2,
        "pushed 24 dB in, harmonics were {} of the tone",
        bent[2]
    );
}

#[test]
fn a_triode_adds_even_harmonics_and_a_pentode_odd() {
    let second_and_third = |stage: f64| {
        let settings = [
            (TUBE_STAGE, stage),
            (TUBE_BIAS, 0.0),
            (TUBE_GRID, 0.0),
            (TUBE_BLOOM, 0.0),
            (GAIN_IN, 6.0),
        ];
        let out = settled(&mut with(&settings), &tone(0.25));
        (at(&out, 400.0), at(&out, 600.0))
    };
    // A triode's curve is lopsided, so it adds a second harmonic as
    // well as a third; a pentode's is the same both ways, and adds
    // next to none.
    let (triode_even, _) = second_and_third(0.0);
    let (even, odd) = second_and_third(2.0);
    assert!(odd > even * 10.0, "a pentode: second {even}, third {odd}");
    assert!(
        triode_even > even * 10.0 && triode_even > 0.005,
        "second harmonic: {triode_even} from a triode, {even} from a pentode"
    );
}

#[test]
fn silence_in_is_silence_out_wherever_the_valve_rests() {
    for bias in [-100.0, 0.0, 100.0] {
        let settings = [(TUBE_BIAS, bias), (TUBE_GRID, 100.0), (GAIN_IN, 24.0)];
        let out = settled(&mut with(&settings), &vec![0.0; 4800]);
        let loudest = out.iter().fold(0.0f32, |m, s| m.max(s.abs()));
        assert!(loudest < 1e-6, "bias {bias}: {loudest} out of silence");
    }
}

#[test]
fn with_no_mix_the_sound_goes_out_as_it_came_in() {
    let input = signals::sung(RATE);
    let settings = [
        SHAPED.as_slice(),
        &[(MIX, 0.0), (GAIN_IN, 18.0), (OUTPUT, 0.0)],
    ]
    .concat();
    let out = settled(&mut with(&settings), &input);
    // The input level is the push into the valve, so dry is the sound
    // as pushed: 18 dB up.
    let pushed = 10f32.powf(18.0 / 20.0);
    let worst = out
        .iter()
        .zip(&input)
        .map(|(o, i)| (o - i * pushed).abs())
        .fold(0.0f32, f32::max);
    assert!(worst < 1e-3, "off the dry signal by up to {worst}");
}

#[test]
fn matched_it_goes_out_as_loud_as_it_came_in_however_hard_it_is_pushed() {
    let input: Vec<f32> = (0..RATE as usize * 3)
        .map(|i| 0.25 * (i as f32 * 0.03).sin())
        .collect();
    let last = |x: &[f32]| rms(&x[x.len() - RATE as usize..]);
    let came = last(&input);
    for push in [0.0, 12.0, 24.0] {
        let settings = [(GAIN_IN, push), (OUTPUT, 0.0), (MATCH, 1.0)];
        let held = last(&settled(&mut with(&settings), &input));
        assert!(
            (held / came - 1.0).abs() < 0.03,
            "{push} dB in: {held} for {came}"
        );
    }
    // And the output is still the person's own on top of it.
    let settings = [(GAIN_IN, 12.0), (OUTPUT, -6.0), (MATCH, 1.0)];
    let held = last(&settled(&mut with(&settings), &input));
    assert!((held / came - 0.501).abs() < 0.02, "{held}");
}

#[test]
fn oversampled_it_adds_less_that_was_never_played() {
    // A high tone bent hard makes harmonics over half the rate, which
    // fold back as pitches that are no harmonic of anything. Run at
    // eight times the rate, far less of that comes back.
    let high = signals::sine(RATE, 1.0, 5000.0, 0.5);
    let folded = |oversampling: f64| {
        let settings = [
            (OVERSAMPLING, oversampling),
            (GAIN_IN, 24.0),
            (TUBE_GRID, 100.0),
        ];
        let out = settled(&mut with(&settings), &high);
        // 9 kHz and 14 kHz: where the ninth and seventh harmonics of
        // 5 kHz land when they fold at 24 kHz. Neither is a harmonic.
        (at(&out, 9000.0).powi(2) + at(&out, 14_000.0).powi(2)).sqrt()
    };
    let (plain, fine) = (folded(1.0), folded(4.0));
    assert!(
        fine < plain * 0.1,
        "{plain} folded back plain, {fine} at eight times"
    );
}

#[test]
fn it_is_as_late_as_the_manual_says() {
    // 39 samples while playing and 65 when rendering, at 48 kHz: what
    // the valve's oversampling needs, and what the host is told.
    let mut runner = with(&[]);
    assert_eq!(runner.latency(), 39);
    runner.set_rendering(true);
    runner.settle();
    assert_eq!(runner.latency(), 65);
}

#[test]
fn what_the_valve_leaves_standing_is_taken_off() {
    use kit_test::checks::the_bend_leaves_no_offset;
    // As it opens, and pushed into a valve set as lopsided as it goes.
    the_bend_leaves_no_offset::<KitValve>(&[]);
    the_bend_leaves_no_offset::<KitValve>(&[
        (kit_valve::GAIN_IN, 12.0),
        (kit_valve::TUBE_STAGE, 0.0),
        (kit_valve::TUBE_BIAS, 60.0),
        (kit_valve::TUBE_GRID, 60.0),
        (kit_valve::TUBE_BLOOM, 40.0),
    ]);
}

// Every setting of the valve at its most, as a track that crashed its
// host had it, and pushed as far as the input goes.
const ALL_THE_WAY: [(usize, f64); 9] = [
    (GAIN_IN, 24.0),
    (TUBE_STAGE, 1.0),
    (TUBE_BIAS, 100.0),
    (TUBE_GRID, 100.0),
    (TUBE_BLOOM, 100.0),
    (TUBE_FEEDBACK, 100.0),
    (TUBE_SAG, 100.0),
    (TUBE_GLOW, 100.0),
    (OUTPUT, -24.0),
];

#[test]
fn what_is_no_number_is_gone_as_soon_as_it_has_passed() {
    // One sample of it, as a plugin before this one might let slip:
    // what the valve remembers is made of all it has heard.
    let sound = tone(0.125);
    let last = sound.len() - 4_800;
    let clean = settled(&mut with(&ALL_THE_WAY), &sound);
    for bad in [f32::NAN, f32::INFINITY, f32::NEG_INFINITY, 1e30] {
        let mut spoiled = sound.clone();
        spoiled[1_000] = bad;
        let out = settled(&mut with(&ALL_THE_WAY), &spoiled);
        let lost = out.iter().filter(|x| !x.is_finite()).count();
        assert_eq!(lost, 0, "{bad}: {lost} of {} samples", out.len());
        let off = rms(&out[last..]) / rms(&clean[last..]);
        assert!((off - 1.0).abs() < 0.01, "{bad}: {off} times as loud after");
    }
}
