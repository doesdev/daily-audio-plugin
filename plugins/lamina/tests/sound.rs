//! What Lamina itself promises: written before the code that keeps
//! each promise.

use kit::{Param, Plugin, Runner};
use kit_test::signals;
use lamina::{
    ALONE, DECAY, HUM, Hum, IRON_DRIVE, IRON_MATERIAL, KEY, LOOSE, Lamina, MATCH, MIX, SING, STACK,
    STRETCH, STRUCK, Voice, gap, strain,
};

const RATE: f32 = 48_000.0;
const SECOND: usize = RATE as usize;

// A runner with each named setting at a value in its own terms.
fn with(settings: &[(usize, f64)]) -> Runner<Lamina> {
    let mut runner = Runner::<Lamina>::new(RATE, 256);
    for &(index, plain) in settings {
        let p: &Param = &Lamina::PARAMS[index];
        runner.params[index] = p.normalized(plain);
    }
    runner
}

// A steady note at `level` and `hz` for `seconds`, faded in over a
// tenth of a second.
fn note(level: f32, hz: f32, seconds: f32) -> Vec<f32> {
    let n = (seconds * RATE) as usize;
    (0..n)
        .map(|i| {
            let t = i as f32 / RATE;
            level * (t / 0.1).min(1.0) * (std::f32::consts::TAU * hz * t).sin()
        })
        .collect()
}

// Renders `left` and `right` after half a second of silence to settle
// the settings, and gives back both sides.
fn pair(runner: &mut Runner<Lamina>, left: &[f32], right: &[f32]) -> Vec<Vec<f32>> {
    let lead = vec![vec![0.0; SECOND / 2]; 2];
    runner.render(&lead, lead[0].len(), 256);
    let both = vec![left.to_vec(), right.to_vec()];
    runner.render(&both, left.len(), 256)
}

fn through(runner: &mut Runner<Lamina>, input: &[f32]) -> Vec<f32> {
    pair(runner, input, input).remove(0)
}

// The same with a sidechain beside it.
fn keyed(runner: &mut Runner<Lamina>, input: &[f32], key: &[f32]) -> Vec<f32> {
    let lead = vec![vec![0.0; SECOND / 2]; 4];
    runner.render(&lead, lead[0].len(), 256);
    let all = vec![input.to_vec(), input.to_vec(), key.to_vec(), key.to_vec()];
    runner.render(&all, input.len(), 256).remove(0)
}

fn rms(x: &[f32]) -> f32 {
    (x.iter().map(|s| s * s).sum::<f32>() / x.len().max(1) as f32).sqrt()
}

// The last half of `x`, once the fade in is long past.
fn settled(x: &[f32]) -> &[f32] {
    &x[x.len() / 2..]
}

// How strong `x` is at `hz`, as the amplitude of a sine there.
fn at(x: &[f32], hz: f32) -> f32 {
    let w = std::f64::consts::TAU * hz as f64 / RATE as f64;
    let (mut re, mut im) = (0.0f64, 0.0f64);
    for (i, s) in x.iter().enumerate() {
        re += *s as f64 * (w * i as f64).cos();
        im += *s as f64 * (w * i as f64).sin();
    }
    (2.0 * (re * re + im * im).sqrt() / x.len() as f64) as f32
}

// What is left of `x` above `hz`: `x` less a smoothed copy of itself.
fn above(x: &[f32], hz: f32) -> Vec<f32> {
    let a = (-std::f32::consts::TAU * hz / RATE).exp();
    let mut low = 0.0f32;
    x.iter()
        .map(|s| {
            low = low * a + s * (1.0 - a);
            s - low
        })
        .collect()
}

// The iron's voice alone, settled, at its defaults but for `settings`.
fn voice_of(settings: &[(usize, f64)], input: &[f32]) -> Vec<f32> {
    let mut all = vec![(ALONE, 1.0), (MIX, 100.0)];
    all.extend_from_slice(settings);
    settled(&through(&mut with(&all), input)).to_vec()
}

#[test]
fn the_stretch_is_the_square_of_the_magnetisation_and_has_no_sign() {
    // The same numbers are in ui/test.js.
    let cases = [
        (0.0, 1.0, 0.0, 0.0),
        (0.5, 1.0, 1.0, 0.213_552),
        (-0.5, 1.0, 1.0, 0.213_552),
        (0.3, 1.0, 0.0, 0.089_637),
        (0.3, 2.0, 1.0, 0.288_422),
        (5.0, 4.0, 1.0, 1.0),
        (0.3, 0.0, 0.0, 0.089_637),
    ];
    for (flux, push, iron, want) in cases {
        let got = strain(flux, push, iron);
        assert!((got - want).abs() < 1e-5, "{flux} {push} {iron}: {got}");
    }
}

#[test]
fn loose_opens_a_gap_from_none_to_a_half() {
    // The same numbers are in ui/test.js.
    let cases = [
        (0.0, None),
        (-1.0, None),
        (0.5, Some(0.14)),
        (1.0, Some(0.5)),
        (2.0, Some(0.5)),
        (0.001, Some(0.02 + 0.48 * 0.001 * 0.001)),
    ];
    for (loose, want) in cases {
        let got = gap(loose);
        match (got, want) {
            (None, None) => {}
            (Some(g), Some(w)) => assert!((g - w).abs() < 1e-9, "{loose}: {g}"),
            _ => panic!("{loose}: {got:?}"),
        }
    }
}

#[test]
fn no_sing_is_the_core_alone_whatever_the_iron_is_set_to() {
    let input = signals::sung(RATE);
    let plain = through(&mut with(&[(SING, 0.0)]), &input);
    let other = through(
        &mut with(&[(SING, 0.0), (STACK, 2000.0), (LOOSE, 100.0), (DECAY, 900.0)]),
        &input,
    );
    assert_eq!(plain, other);
}

#[test]
fn a_bass_sings_and_a_treble_as_loud_does_not() {
    let bass = rms(&voice_of(&[], &note(0.5, 50.0, 1.5)));
    let treble = rms(&voice_of(&[], &note(0.5, 2000.0, 1.5)));
    assert!(bass > 0.01, "{bass}");
    // Flux is the sound added up, so the treble fills the core forty
    // times less, and the stretch goes with the square of that.
    assert!(treble < bass * 0.003, "{bass} {treble}");
}

#[test]
fn it_sings_at_twice_the_note() {
    let voice = voice_of(&[(LOOSE, 0.0)], &note(0.5, 55.0, 2.0));
    let twice = at(&voice, 110.0);
    let once = at(&voice, 55.0);
    assert!(twice > 0.01, "{twice}");
    assert!(once < twice * 0.05, "{once} {twice}");
}

#[test]
fn a_quiet_bass_sings_far_less_than_a_loud_one() {
    // The stretch goes with the square of the magnetisation, so a
    // quarter of the level makes about a sixteenth of the voice.
    let quiet = rms(&voice_of(&[(LOOSE, 0.0)], &note(0.1, 50.0, 1.5)));
    let loud = rms(&voice_of(&[(LOOSE, 0.0)], &note(0.4, 50.0, 1.5)));
    assert!(loud > quiet * 8.0, "{quiet} {loud}");
}

#[test]
fn the_stack_rings_out_the_harmonic_nearest_it() {
    // A bass driven hard: its stretch has every even harmonic, and the
    // one at the stack's pitch is louder with the stack there.
    let input = note(0.5, 50.0, 2.0);
    let set = |hz: f64| {
        [
            (LOOSE, 0.0),
            (IRON_DRIVE, 100.0),
            (STACK, hz),
            (DECAY, 400.0),
        ]
    };
    let there = at(&voice_of(&set(400.0), &input), 400.0);
    let away = at(&voice_of(&set(1600.0), &input), 400.0);
    assert!(there > away * 3.0, "{there} {away}");
}

#[test]
fn tight_plates_hum_and_loose_ones_rattle() {
    let input = note(0.5, 50.0, 1.5);
    let hard = (IRON_DRIVE, 100.0);
    let tight = voice_of(&[hard, (LOOSE, 0.0)], &input);
    let loose = voice_of(&[hard, (LOOSE, 90.0)], &input);
    // What the strikes add is far above anything the hum has.
    let buzz = |x: &[f32]| rms(&above(x, 3000.0)) / rms(x);
    assert!(
        buzz(&loose) > buzz(&tight) * 4.0,
        "{} {}",
        buzz(&tight),
        buzz(&loose)
    );
}

#[test]
fn a_gentle_swing_does_not_rattle_where_a_hard_one_does() {
    let struck = |level: f32| {
        let mut runner = with(&[(ALONE, 1.0), (LOOSE, 50.0)]);
        through(&mut runner, &note(level, 50.0, 1.0));
        runner.meters()[STRUCK]
    };
    assert_eq!(struck(0.05), 0.0);
    assert!(struck(0.8) > 0.5, "{}", struck(0.8));
}

#[test]
fn the_voice_is_added_to_the_core_and_not_in_place_of_it() {
    let input = note(0.5, 50.0, 1.5);
    let core = through(&mut with(&[(SING, 0.0)]), &input);
    let both = through(&mut with(&[]), &input);
    let voice = through(&mut with(&[(ALONE, 1.0)]), &input);
    // The core and the voice, each made alone, add to the two made
    // together, to within what the oversampler's filters leave.
    let sum: Vec<f32> = core.iter().zip(&voice).map(|(a, b)| a + b).collect();
    let diff: Vec<f32> = sum.iter().zip(&both).map(|(a, b)| a - b).collect();
    assert!(rms(&voice) > 0.01, "{}", rms(&voice));
    assert!(
        rms(&diff) < rms(&voice) * 0.05,
        "{} {}",
        rms(&diff),
        rms(&voice)
    );
}

#[test]
fn each_side_sings_from_its_own_core() {
    let bass = note(0.5, 50.0, 1.5);
    let quiet = vec![0.0; bass.len()];
    let out = pair(&mut with(&[(ALONE, 1.0)]), &bass, &quiet);
    assert!(rms(settled(&out[0])) > 0.01);
    assert!(rms(settled(&out[1])) < 1e-6, "{}", rms(settled(&out[1])));
}

#[test]
fn the_meters_read_the_voice_and_the_stretch() {
    let mut runner = with(&[]);
    through(&mut runner, &note(0.5, 50.0, 1.0));
    assert!(runner.meters()[HUM] > 0.3, "{}", runner.meters()[HUM]);
    assert!(
        runner.meters()[STRETCH] > 0.3,
        "{}",
        runner.meters()[STRETCH]
    );
    let mut quiet = with(&[]);
    through(&mut quiet, &vec![0.0; SECOND]);
    assert_eq!(quiet.meters()[HUM], 0.0);
    assert_eq!(quiet.meters()[STRETCH], 0.0);
    assert_eq!(quiet.meters()[STRUCK], 0.0);
}

#[test]
fn the_sidechain_plays_the_iron_when_on_and_is_unheard_when_off() {
    let bass = note(0.5, 50.0, 1.5);
    let hat = note(0.3, 6000.0, 1.5);
    let voice = |on: f64, key: &[f32]| {
        let mut runner = with(&[(ALONE, 1.0), (KEY, on)]);
        rms(settled(&keyed(&mut runner, &hat, key)))
    };
    assert!(voice(1.0, &bass) > 0.01, "{}", voice(1.0, &bass));
    assert!(voice(0.0, &bass) < 1e-4, "{}", voice(0.0, &bass));
    // On and routed nothing, nothing plays the iron.
    assert!(voice(1.0, &vec![0.0; bass.len()]) < 1e-6);
}

#[test]
fn steel_sings_differently_from_nickel() {
    let input = note(0.5, 50.0, 1.5);
    let nickel = voice_of(&[(IRON_DRIVE, 100.0)], &input);
    let steel = voice_of(&[(IRON_DRIVE, 100.0), (IRON_MATERIAL, 100.0)], &input);
    assert_ne!(nickel, steel);
}

#[test]
fn the_plates_stay_put_at_any_rate_however_stiff() {
    // The strike is far stiffer than the stack: the sums take as many
    // steps a sample as they need, from a low rate to a high one.
    for rate in [1000.0, 8000.0, 48_000.0, 384_000.0] {
        let mut hum = Hum::new(rate);
        hum.set(Voice {
            stack: 3000.0,
            loose: 1.0,
            sing: 1.0,
            push: 4.0,
            ..Voice::default()
        });
        let mut most = 0.0f32;
        for i in 0..(rate as usize) {
            let t = i as f32 / rate;
            let y = hum.next((std::f32::consts::TAU * 40.0 * t).sin());
            assert!(y.is_finite(), "{rate}");
            most = most.max(y.abs());
        }
        assert!(most < 2.0, "{rate}: {most}");
    }
}

#[test]
fn matched_it_goes_out_as_loud_as_it_came_in() {
    let loud = |x: &[f32]| signals::loudness(RATE, [x, x]);
    let input = note(0.5, 50.0, 2.0);
    let level_in = loud(settled(&input));
    let out = through(&mut with(&[(MATCH, 1.0), (IRON_DRIVE, 100.0)]), &input);
    let db = 20.0 * (loud(settled(&out)) / level_in).log10();
    assert!(db.abs() < 1.0, "{db} dB");
}

#[test]
fn it_renders_the_same_twice() {
    let input = note(0.5, 50.0, 1.0);
    let a = through(&mut with(&[]), &input);
    let b = through(&mut with(&[]), &input);
    assert_eq!(a, b);
}
