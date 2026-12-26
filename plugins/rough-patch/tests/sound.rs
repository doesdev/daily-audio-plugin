//! What Rough Patch itself promises: written before the code that
//! keeps each promise.

use kit::{Param, Plugin, Runner};
use kit_test::signals;
use rough_patch::{
    Ear, FALL, FROM, KEY, MATCH, MIX, OUTPUT, OVERSAMPLING, PICTURE_BYTES, RISE, ROUGH, RoughPatch,
    SMOOTH, TO, WORST, pair, picture_json, push_at, push_fraction, roughness, share_at,
    write_picture,
};

const RATE: f32 = 48_000.0;
const SECOND: usize = RATE as usize;
// Oversampling off, so what is measured is the valve and not the
// filters that keep it from folding.
const OFF: (usize, f64) = (OVERSAMPLING, 1.0);

// A runner with each named setting at a value in its own terms.
fn with(settings: &[(usize, f64)]) -> Runner<RoughPatch> {
    let mut runner = Runner::<RoughPatch>::new(RATE, 256);
    for &(index, plain) in settings {
        let p: &Param = &RoughPatch::PARAMS[index];
        runner.params[index] = p.normalized(plain);
    }
    runner.settle();
    runner
}

// Renders a mono `input` on both sides, after half a second of
// silence, with what the plugin is late by taken off the front, and
// gives back the left.
fn left(runner: &mut Runner<RoughPatch>, input: &[f32]) -> Vec<f32> {
    let lead = vec![vec![0.0; SECOND / 2]; 2];
    runner.render(&lead, lead[0].len(), 256);
    let late = runner.latency() as usize;
    let padded: Vec<f32> = input.iter().copied().chain(vec![0.0; late]).collect();
    let out = runner.render(&[padded.clone(), padded.clone()], padded.len(), 256);
    out[0][late..].to_vec()
}

// The same with a sidechain beside it.
fn keyed(runner: &mut Runner<RoughPatch>, input: &[f32], key: &[f32]) -> Vec<f32> {
    let lead = vec![vec![0.0; SECOND / 2]; 4];
    runner.render(&lead, lead[0].len(), 256);
    let late = runner.latency() as usize;
    let pad = |x: &[f32]| -> Vec<f32> { x.iter().copied().chain(vec![0.0; late]).collect() };
    let all = vec![pad(input), pad(input), pad(key), pad(key)];
    let out = runner.render(&all, all[0].len(), 256);
    out[0][late..].to_vec()
}

fn rms(x: &[f32]) -> f32 {
    (x.iter().map(|s| s * s).sum::<f32>() / x.len().max(1) as f32).sqrt()
}

fn seconds(x: &[f32], from: f32, to: f32) -> &[f32] {
    &x[(from * RATE) as usize..(to * RATE) as usize]
}

// Pure tones at `hz`, each `amp`, for `secs`.
fn tones(hz: &[f32], amp: f32, secs: f32) -> Vec<f32> {
    let n = (secs * RATE) as usize;
    (0..n)
        .map(|i| {
            let t = i as f32 / RATE;
            hz.iter()
                .map(|f| amp * (std::f32::consts::TAU * f * t).sin())
                .sum()
        })
        .collect()
}

// How much of `x` is not the pure tones at `hz`: the share of its
// power left once the tones, and any offset, are taken out at their
// best fit together. What the valve bent, against what it kept.
fn bent(x: &[f32], hz: &[f32]) -> f32 {
    // The parts fitted: a sine and a cosine a tone, and a constant.
    let parts = 2 * hz.len() + 1;
    let part = |p: usize, i: usize| -> f64 {
        if p == parts - 1 {
            return 1.0;
        }
        let w = std::f64::consts::TAU * hz[p / 2] as f64 / RATE as f64 * i as f64;
        if p.is_multiple_of(2) {
            w.sin()
        } else {
            w.cos()
        }
    };
    // The normal equations, solved by elimination.
    let mut m = vec![vec![0.0f64; parts + 1]; parts];
    for (i, s) in x.iter().enumerate() {
        let row: Vec<f64> = (0..parts).map(|p| part(p, i)).collect();
        for a in 0..parts {
            for b in 0..parts {
                m[a][b] += row[a] * row[b];
            }
            m[a][parts] += row[a] * *s as f64;
        }
    }
    for c in 0..parts {
        let pivot = m[c].clone();
        for (r, row) in m.iter_mut().enumerate() {
            if r != c {
                let f = row[c] / pivot[c];
                row.iter_mut()
                    .zip(&pivot)
                    .skip(c)
                    .for_each(|(x, p)| *x -= f * p);
            }
        }
    }
    let fit: Vec<f64> = (0..parts).map(|p| m[p][parts] / m[p][p]).collect();
    let (left, total) = x
        .iter()
        .enumerate()
        .fold((0.0, 0.0), |(left, total), (i, s)| {
            let model: f64 = (0..parts).map(|p| fit[p] * part(p, i)).sum();
            let s = *s as f64;
            (left + (s - model).powi(2), total + s * s)
        });
    (left / total.max(1e-30)) as f32
}

const A4: f32 = 440.0;
const B_FLAT: f32 = 466.163_76;
const E5: f32 = 659.255_1;

// What the ear reads of `input` at its end.
fn read(input: &[f32]) -> f64 {
    let mut ear = Ear::new(RATE);
    input.iter().fold(0.0, |_, x| ear.next(*x))
}

#[test]
fn two_pure_tones_rub_most_a_little_apart_and_not_at_all_together_or_far_apart() {
    let at = |hz: f64| pair(440.0, 1.0, hz, 1.0) / WORST / 2.0;
    // The worst spacing is about a quarter of the ear's band there.
    let worst = (400..=520)
        .map(|hz| (hz, at(hz as f64)))
        .fold(
            (0, 0.0),
            |best, now| if now.1 > best.1 { now } else { best },
        );
    let cases = [
        // (second tone, lowest, highest), as a share of the worst
        (440.0, 0.0, 0.001),
        (466.16, 0.9, 1.0),
        (659.26, 0.0, 0.08),
        (880.0, 0.0, 0.001),
    ];

    assert!((460..=480).contains(&worst.0), "roughest at {} Hz", worst.0);
    assert!((worst.1 - 1.0).abs() < 0.01, "the worst reads {}", worst.1);
    for (hz, low, high) in cases {
        let got = at(hz);
        assert!(got >= low && got <= high, "440 Hz with {hz} Hz: {got}");
    }
}

#[test]
fn roughness_is_the_pairs_against_the_power_and_the_same_at_any_level() {
    let some = [
        (220.0, 0.5),
        (233.08, 0.4),
        (440.0, 0.25),
        (466.16, 0.2),
        (659.26, 0.1),
    ];
    let pairs: f64 = (0..some.len())
        .flat_map(|i| (i + 1..some.len()).map(move |j| (i, j)))
        .map(|(i, j)| pair(some[i].0, some[i].1, some[j].0, some[j].1))
        .sum();
    let power: f64 = some.iter().map(|(_, a)| a * a).sum();
    let quieter: Vec<(f64, f64)> = some.iter().map(|&(f, a)| (f, a * 0.01)).collect();

    assert!((roughness(&some) - pairs / power / WORST).abs() < 1e-12);
    assert!((roughness(&quieter) - roughness(&some)).abs() < 1e-9);
    assert_eq!(roughness(&[]), 0.0);
    assert_eq!(roughness(&[(440.0, 1.0)]), 0.0);
}

#[test]
fn the_page_s_roughness_is_the_sound_s() {
    // The same partials and the same number in ui/test.js.
    let some = [
        (220.0, 0.5),
        (233.08, 0.4),
        (440.0, 0.25),
        (466.16, 0.2),
        (659.26, 0.1),
    ];

    assert!(
        (roughness(&some) - 0.885_351).abs() < 1e-5,
        "{}",
        roughness(&some)
    );
}

#[test]
fn the_ear_hears_a_semitone_as_rough_and_a_lone_note_a_fifth_or_an_octave_as_smooth() {
    let cases: [(&[f32], f64, f64); 5] = [
        (&[A4], 0.0, 0.05),
        (&[A4, 2.0 * A4], 0.0, 0.05),
        (&[A4, E5], 0.0, 0.12),
        (&[A4, B_FLAT], 0.75, 1.1),
        (&[220.0, 440.0, 466.163_76], 0.3, 1.0),
    ];

    for (hz, low, high) in cases {
        let got = read(&tones(hz, 0.2, 1.0));
        assert!(got >= low && got <= high, "{hz:?}: read {got}");
    }
}

#[test]
fn how_loud_it_is_does_not_move_the_reading() {
    let loud = read(&tones(&[A4, B_FLAT], 0.3, 1.0));
    let quiet = read(&tones(&[A4, B_FLAT], 0.003, 1.0));

    assert!(loud > 0.5, "the semitone read {loud}");
    assert!(
        (loud - quiet).abs() < 0.03 * loud,
        "{loud} loud, {quiet} quiet"
    );
}

#[test]
fn silence_reads_as_nothing_and_finds_no_partials() {
    let mut ear = Ear::new(RATE);
    let got = (0..SECOND).fold(1.0, |_, _| ear.next(0.0));

    assert_eq!(got, 0.0);
    assert!(ear.partials().is_empty());
}

#[test]
fn the_ear_finds_the_partials_where_they_are() {
    let mut ear = Ear::new(RATE);
    for x in tones(&[A4, B_FLAT], 0.2, 1.0) {
        ear.next(x);
    }
    let found = ear.partials();

    assert_eq!(found.len(), 2, "found {found:?}");
    for want in [A4 as f64, B_FLAT as f64] {
        let near = found
            .iter()
            .any(|(hz, amp)| (hz - want).abs() < 1.0 && (amp - 0.2).abs() < 0.05);
        assert!(near, "nothing near {want} Hz at 0.2 in {found:?}");
    }
}

#[test]
fn the_push_runs_from_smooth_to_rough_between_from_and_to() {
    let cases = [
        // (reading, from, to, share)
        (0.0, 10.0, 50.0, 0.0),
        (10.0, 10.0, 50.0, 0.0),
        (30.0, 10.0, 50.0, 0.5),
        (50.0, 10.0, 50.0, 1.0),
        (90.0, 10.0, 50.0, 1.0),
        (29.0, 30.0, 30.0, 0.0),
        (30.0, 30.0, 30.0, 1.0),
        (40.0, 60.0, 20.0, 0.0),
    ];

    for (rub, from, to, want) in cases {
        let got = share_at(rub, from, to);
        assert!(
            (got - want).abs() < 1e-6,
            "{rub} from {from} to {to}: {got}"
        );
    }
    assert!((push_at(0.0, 12.0, 10.0, 50.0, 30.0) - 6.0).abs() < 1e-6);
    assert!((push_at(12.0, -6.0, 10.0, 50.0, 50.0) + 6.0).abs() < 1e-6);
    assert_eq!(push_fraction(-12.0), 0.0);
    assert_eq!(push_fraction(24.0), 1.0);
    assert!((push_fraction(6.0) - 0.5).abs() < 1e-6);
}

#[test]
fn a_rough_chord_is_bent_harder_than_a_sweet_one_as_loud() {
    let bend = |hz: &[f32]| {
        let mut runner = with(&[OFF]);
        let out = left(&mut runner, &tones(hz, 0.2, 2.0));
        bent(seconds(&out, 1.0, 1.5), hz)
    };
    let (sour, sweet) = (bend(&[A4, B_FLAT]), bend(&[A4, E5]));

    assert!(
        sour > 8.0 * sweet,
        "the semitone bent {sour}, the fifth {sweet}"
    );
}

#[test]
fn turned_round_it_bends_the_sweet_chord_and_spares_the_rough_one() {
    let bend = |hz: &[f32]| {
        let mut runner = with(&[OFF, (SMOOTH, 15.0), (ROUGH, 0.0)]);
        let out = left(&mut runner, &tones(hz, 0.2, 2.0));
        bent(seconds(&out, 1.0, 1.5), hz)
    };
    let (sour, sweet) = (bend(&[A4, B_FLAT]), bend(&[A4, E5]));

    assert!(
        sweet > 8.0 * sour,
        "the fifth bent {sweet}, the semitone {sour}"
    );
}

#[test]
fn with_smooth_and_rough_alike_the_harmony_changes_nothing() {
    let bend = |hz: &[f32]| {
        let mut runner = with(&[OFF, (SMOOTH, 9.0), (ROUGH, 9.0)]);
        let out = left(&mut runner, &tones(hz, 0.2, 2.0));
        bent(seconds(&out, 1.0, 1.5), hz)
    };
    let (sour, sweet) = (bend(&[A4, B_FLAT]), bend(&[A4, E5]));

    assert!(
        sour < 2.0 * sweet && sweet < 2.0 * sour,
        "{sour} against {sweet}"
    );
}

#[test]
fn a_rough_chord_comes_out_grittier_and_not_louder() {
    let level = |rough: f64| {
        let mut runner = with(&[OFF, (ROUGH, rough)]);
        let out = left(&mut runner, &tones(&[A4, B_FLAT], 0.03, 2.0));
        rms(seconds(&out, 1.0, 1.5))
    };
    let (pushed, left_alone) = (level(15.0), level(0.0));
    let db = 20.0 * (pushed / left_alone).log10();

    assert!(db.abs() < 1.5, "pushed is {db} dB from left alone");
}

#[test]
fn the_grit_lands_on_the_chord_it_was_heard_in() {
    // A fifth for a second, then a semitone: the bend should change
    // where the sound does, not a frame later.
    let mut input = tones(&[A4, E5], 0.2, 1.0);
    input.extend(tones(&[A4, B_FLAT], 0.2, 1.0));
    let mut runner = with(&[OFF, (RISE, 5.0), (FALL, 5.0)]);
    let out = left(&mut runner, &input);
    let before = bent(seconds(&out, 0.75, 0.9), &[A4, E5]);
    let after = bent(seconds(&out, 1.1, 1.25), &[A4, B_FLAT]);

    assert!(
        after > 8.0 * before,
        "{before} before the change, {after} after"
    );
}

#[test]
fn rise_and_fall_are_how_fast_the_push_follows() {
    let mut input = tones(&[A4, E5], 0.2, 1.0);
    input.extend(tones(&[A4, B_FLAT], 0.2, 1.0));
    let soon = |rise: f64| {
        let mut runner = with(&[OFF, (RISE, rise)]);
        let out = left(&mut runner, &input);
        bent(seconds(&out, 1.1, 1.2), &[A4, B_FLAT])
    };

    assert!(
        soon(5.0) > 3.0 * soon(800.0),
        "{} against {}",
        soon(5.0),
        soon(800.0)
    );
}

#[test]
fn a_rough_sidechain_pushes_this_track_and_an_unrouted_one_does_not() {
    let lone = tones(&[A4], 0.2, 2.0);
    let sour = tones(&[A4, B_FLAT], 0.2, 2.0);
    let bend = |key_on: bool, key: &[f32]| {
        let mut runner = with(&[OFF, (KEY, key_on as u8 as f64)]);
        let out = keyed(&mut runner, &lone, key);
        bent(seconds(&out, 1.0, 1.5), &[A4])
    };
    let own = bend(false, &sour);
    let pushed = bend(true, &sour);
    let unrouted = bend(true, &vec![0.0; lone.len()]);

    assert!(pushed > 8.0 * own, "keyed {pushed}, its own {own}");
    assert!(unrouted < 2.0 * own, "unrouted {unrouted}, its own {own}");
}

#[test]
fn what_the_page_is_told_reads_back() {
    let mut bytes = [0u8; PICTURE_BYTES];
    write_picture(&mut bytes, &[(440.0, 0.5), (466.25, 0.25)]);
    let json = picture_json(&bytes).expect("a picture");

    assert_eq!(json, r#"{"partials":[[440,-6],[466.25,-12]]}"#);
    assert_eq!(picture_json(&bytes[..3]), None);
}

#[test]
fn dry_is_the_input_at_the_output_level() {
    let input = signals::sung(RATE);
    let mut runner = with(&[(MIX, 0.0), (OUTPUT, 0.0)]);
    let out = left(&mut runner, &input);
    let worst = out
        .iter()
        .zip(&input)
        .map(|(o, i)| (o - i).abs())
        .fold(0.0f32, f32::max);

    assert!(worst < 1e-4, "off the dry signal by up to {worst}");
}

#[test]
fn matched_it_goes_out_as_loud_as_it_came_in() {
    let input = tones(&[A4, B_FLAT], 0.2, 3.0);
    let mut runner = with(&[(MATCH, 1.0), (ROUGH, 24.0), (FROM, 0.0), (TO, 10.0)]);
    let out = left(&mut runner, &input);
    let db = 20.0 * (rms(seconds(&out, 2.0, 2.8)) / rms(seconds(&input, 2.0, 2.8))).log10();

    assert!(db.abs() < 0.5, "matched, it is {db} dB from what came in");
}

#[test]
fn what_the_valve_leaves_standing_is_taken_off() {
    use kit_test::checks::the_bend_leaves_no_offset;
    // As it opens, and pushed into a valve set as lopsided as it goes.
    the_bend_leaves_no_offset::<RoughPatch>(&[]);
    the_bend_leaves_no_offset::<RoughPatch>(&[
        (rough_patch::GAIN_IN, 12.0),
        (rough_patch::TUBE_STAGE, 0.0),
        (rough_patch::TUBE_BIAS, 60.0),
        (rough_patch::TUBE_GRID, 60.0),
        (rough_patch::TUBE_BLOOM, 40.0),
    ]);
}
