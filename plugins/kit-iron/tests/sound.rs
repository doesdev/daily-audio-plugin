//! What Kit Iron promises: that it is the kit's transformer and nothing
//! else. Written before the code that keeps each promise.

use kit::{Param, Plugin, Runner};
use kit_dsp::{IronShape, Transformer};
use kit_iron::{
    GAIN_IN, IRON_DRIVE, IRON_GRIP, IRON_MATERIAL, IRON_RING, IRON_SIZE, IRON_SOURCE, IRON_TOP,
    KitIron, MATCH, MIX, OUTPUT, OVERSAMPLING,
};
use kit_test::signals;

const RATE: f32 = 48_000.0;
// Oversampling off, so the core runs at the rate it is fed and can
// be held against the kit's own, sample for sample.
const OFF: (usize, f64) = (OVERSAMPLING, 1.0);

// A runner with each named setting at a value in its own terms.
fn with(settings: &[(usize, f64)]) -> Runner<KitIron> {
    let mut runner = Runner::<KitIron>::new(RATE, 256);
    for &(index, plain) in settings {
        let p: &Param = &KitIron::PARAMS[index];
        runner.params[index] = p.normalized(plain);
    }
    runner
}

// The left channel for `input`, once the settings have been eased to,
// with what the plugin is late by taken off the front.
fn settled(runner: &mut Runner<KitIron>, input: &[f32]) -> Vec<f32> {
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

// Every setting of the transformer at once, in the plugin's terms.
const SHAPED: [(usize, f64); 7] = [
    (IRON_DRIVE, 60.0),
    (IRON_SIZE, 90.0),
    (IRON_MATERIAL, 70.0),
    (IRON_SOURCE, 30.0),
    (IRON_GRIP, 40.0),
    (IRON_TOP, 20.0),
    (IRON_RING, 50.0),
];

#[test]
fn it_is_the_kit_s_transformer_sample_for_sample() {
    // The plugin with oversampling off, its levels at nought and Mix
    // full, against `kit_dsp::Transformer` fed the same sound and set
    // the same. Nothing of the plugin's own is between the two.
    let input = signals::sung(RATE);
    let settings = [
        SHAPED.as_slice(),
        &[OFF, (GAIN_IN, 0.0), (OUTPUT, 0.0), (MIX, 100.0)],
    ]
    .concat();
    let out = settled(&mut with(&settings), &input);

    let mut core = Transformer::new(RATE);
    core.set(IronShape {
        drive: 0.60,
        size: 90.0,
        iron: 0.70,
        source: 0.30,
        grip: 0.40,
        top: 0.20,
        ring: 0.50,
    });
    // The plugin ran half a second of silence first, as `settled` does.
    (0..RATE as usize / 2).for_each(|_| {
        core.next(0.0);
    });
    let own: Vec<f32> = input.iter().map(|x| core.next(*x)).collect();
    let worst = out
        .iter()
        .zip(&own)
        .map(|(a, b)| (a - b).abs())
        .fold(0.0f32, f32::max);
    assert!(worst < 1e-4, "off the kit's transformer by up to {worst}");
}

// How much of a tone at `hz` comes out as its harmonics, as a share
// of the tone, with these settings.
fn bent(settings: &[(usize, f64)], hz: f32, gain: f32) -> f32 {
    let out = settled(&mut with(settings), &signals::sine(RATE, 1.0, hz, gain));
    let harmonics = (2..=7)
        .map(|k| at(&out, hz * k as f32).powi(2))
        .sum::<f32>()
        .sqrt();
    harmonics / at(&out, hz)
}

#[test]
fn a_low_note_fills_the_core_sooner_than_a_high_one() {
    // What a transformer is known by: at the same level the bass is
    // bent and the treble is not.
    let settings = [(IRON_DRIVE, 60.0), (IRON_SIZE, 100.0)];
    let (low, high) = (bent(&settings, 50.0, 0.5), bent(&settings, 2000.0, 0.5));
    assert!(low > 0.03, "a 50 Hz tone came out with {low} of harmonics");
    assert!(low > high * 10.0, "{low} at 50 Hz, {high} at 2 kHz");
}

#[test]
fn more_drive_and_less_iron_both_bend_a_low_note_more() {
    let by_drive: Vec<f32> = [10.0, 40.0, 90.0]
        .iter()
        .map(|drive| bent(&[(IRON_DRIVE, *drive)], 60.0, 0.5))
        .collect();
    assert!(
        by_drive[0] < by_drive[1] && by_drive[1] < by_drive[2],
        "{by_drive:?}"
    );
    // Size is the note at which a full level fills the core: a higher
    // one is a smaller core, which a 60 Hz tone fills sooner.
    let by_size: Vec<f32> = [30.0, 120.0, 400.0]
        .iter()
        .map(|size| bent(&[(IRON_DRIVE, 50.0), (IRON_SIZE, *size)], 60.0, 0.5))
        .collect();
    assert!(
        by_size[0] < by_size[1] && by_size[1] < by_size[2],
        "{by_size:?}"
    );
}

#[test]
fn with_no_drive_it_is_a_plain_wire() {
    let input = signals::sung(RATE);
    let settings = [
        (IRON_DRIVE, 0.0),
        (IRON_MATERIAL, 0.0),
        OFF,
        (GAIN_IN, 0.0),
        (OUTPUT, 0.0),
    ];
    let out = settled(&mut with(&settings), &input);
    assert!(
        (rms(&out) / rms(&input) - 1.0).abs() < 0.02,
        "came out at {} of itself",
        rms(&out) / rms(&input)
    );
}

#[test]
fn silence_in_is_silence_out_whatever_the_core() {
    for grip in [0.0, 100.0] {
        let settings = [
            (IRON_GRIP, grip),
            (IRON_DRIVE, 100.0),
            (IRON_MATERIAL, 100.0),
            (GAIN_IN, 24.0),
        ];
        let out = settled(&mut with(&settings), &vec![0.0; 4800]);
        let loudest = out.iter().fold(0.0f32, |m, s| m.max(s.abs()));
        assert!(loudest < 1e-6, "grip {grip}: {loudest} out of silence");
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
    // The input level is the push into the core, so dry is the sound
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
    let last = |x: &[f32]| {
        let x = &x[x.len() - RATE as usize..];
        signals::loudness(RATE, [x, x])
    };
    let came = last(&input);
    for push in [0.0, 12.0, 24.0] {
        let settings = [
            (GAIN_IN, push),
            (IRON_DRIVE, 80.0),
            (OUTPUT, 0.0),
            (MATCH, 1.0),
        ];
        let held = last(&settled(&mut with(&settings), &input));
        assert!(
            (held / came - 1.0).abs() < 0.03,
            "{push} dB in: {held} for {came}"
        );
    }
}

#[test]
fn it_is_as_late_as_the_manual_says() {
    let mut runner = with(&[]);
    let playing = runner.latency();
    runner.set_rendering(true);
    runner.settle();
    assert_eq!((playing, runner.latency()), (39, 65));
}
