//! What Elbow Room itself promises: written before the code that
//! keeps each promise.

use elbow_room::{
    ElbowRoom, FALL, KEY, MATCH, PICTURE_BYTES, ROUGH, RUB, SMOOTH, WIDTH, picture_json, share_at,
    width_at, write_picture,
};
use kit::{Param, Plugin, Runner};

const RATE: f32 = 48_000.0;
const SECOND: usize = RATE as usize;

// A runner with each named setting at a value in its own terms.
fn with(settings: &[(usize, f64)]) -> Runner<ElbowRoom> {
    let mut runner = Runner::<ElbowRoom>::new(RATE, 256);
    for &(index, plain) in settings {
        let p: &Param = &ElbowRoom::PARAMS[index];
        runner.params[index] = p.normalized(plain);
    }
    runner.settle();
    runner
}

// Renders a mono `input` on both sides, and `key` on the sidechain if
// there is one, after half a second of silence, with what the plugin
// is late by taken off the front, and gives back both sides.
fn render(runner: &mut Runner<ElbowRoom>, input: &[f32], key: Option<&[f32]>) -> [Vec<f32>; 2] {
    let lanes = if key.is_some() { 4 } else { 2 };
    let lead = vec![vec![0.0; SECOND / 2]; lanes];
    runner.render(&lead, lead[0].len(), 256);
    let late = runner.latency() as usize;
    let pad = |x: &[f32]| -> Vec<f32> { x.iter().copied().chain(vec![0.0; late]).collect() };
    let mut all = vec![pad(input), pad(input)];
    if let Some(key) = key {
        all.push(pad(key));
        all.push(pad(key));
    }
    let out = runner.render(&all, all[0].len(), 256);
    [out[0][late..].to_vec(), out[1][late..].to_vec()]
}

fn rms(x: &[f32]) -> f32 {
    (x.iter().map(|s| s * s).sum::<f32>() / x.len().max(1) as f32).sqrt()
}

fn seconds(x: &[f32], from: f32, to: f32) -> &[f32] {
    &x[(from * RATE) as usize..(to * RATE) as usize]
}

// How wide the two sides are between two times: the side's level
// against the middle's.
fn wide(out: &[Vec<f32>; 2], from: f32, to: f32) -> f32 {
    let (l, r) = (seconds(&out[0], from, to), seconds(&out[1], from, to));
    let mid: Vec<f32> = l.iter().zip(r).map(|(a, b)| (a + b) / 2.0).collect();
    let side: Vec<f32> = l.iter().zip(r).map(|(a, b)| (a - b) / 2.0).collect();
    rms(&side) / rms(&mid).max(1e-12)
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

const A4: f32 = 440.0;
const B_FLAT: f32 = 466.163_76;
const E5: f32 = 659.255_1;
const A5: f32 = 880.0;

#[test]
fn a_lone_note_a_fifth_and_an_octave_stay_in_the_middle() {
    for chord in [&[A4][..], &[A4, E5], &[A4, A5]] {
        let out = render(&mut with(&[]), &tones(chord, 0.2, 3.0), None);
        let got = wide(&out, 1.0, 3.0);
        assert!(got < 0.05, "{chord:?} is {got} wide");
    }
}

#[test]
fn a_semitone_opens_out_across_the_speakers() {
    let out = render(&mut with(&[]), &tones(&[A4, B_FLAT], 0.2, 3.0), None);
    let got = wide(&out, 1.0, 3.0);

    assert!(got > 0.35, "a semitone is {got} wide");
}

#[test]
fn how_loud_the_notes_are_plays_no_part() {
    let at = |amp: f32| {
        let out = render(&mut with(&[]), &tones(&[A4, B_FLAT], amp, 3.0), None);
        wide(&out, 1.0, 3.0)
    };
    let (loud, quiet) = (at(0.3), at(0.003));

    assert!(loud > 0.35, "loud, {loud} wide");
    assert!((loud - quiet).abs() < 0.05 * loud, "{loud} against {quiet}");
}

#[test]
fn turned_round_the_sweet_chords_open_and_the_sour_ones_close_in() {
    let turned = [(SMOOTH, 80.0), (ROUGH, 0.0)];
    let fifth = render(&mut with(&turned), &tones(&[A4, E5], 0.2, 3.0), None);
    let second = render(&mut with(&turned), &tones(&[A4, B_FLAT], 0.2, 3.0), None);
    let (fifth, second) = (wide(&fifth, 1.0, 3.0), wide(&second, 1.0, 3.0));

    assert!(fifth > 0.5, "the fifth is {fifth} wide");
    assert!(second < 0.8 * fifth - 0.2, "the semitone is {second} wide");
}

#[test]
fn in_mono_it_is_the_sound_as_it_came_in() {
    // A semitone that opens, then a fifth it closes on, so the width
    // moves the whole time.
    let mut input = tones(&[A4, B_FLAT], 0.2, 2.0);
    input.extend(tones(&[A4, E5], 0.2, 2.0));
    let out = render(&mut with(&[(SMOOTH, 30.0)]), &input, None);
    let worst = (0..input.len())
        .map(|i| ((out[0][i] + out[1][i]) / 2.0 - input[i]).abs())
        .fold(0.0f32, f32::max);

    assert!(wide(&out, 1.0, 2.0) > 0.35, "it opened");
    assert!(worst < 1e-4, "mono is off by {worst}");
}

#[test]
fn as_the_notes_resolve_it_comes_back_over_fall() {
    let mut input = tones(&[A4, B_FLAT], 0.2, 2.0);
    input.extend(tones(&[A4, E5], 0.2, 3.0));
    let out = render(&mut with(&[(FALL, 400.0)]), &input, None);
    let (open, closed) = (wide(&out, 1.0, 2.0), wide(&out, 4.0, 5.0));

    assert!(open > 0.35, "open at {open}");
    assert!(closed < 0.05, "still {closed} wide a few Falls later");
}

#[test]
fn the_width_meter_says_how_wide_and_the_rough_meter_how_rough() {
    let mut runner = with(&[]);
    render(&mut runner, &tones(&[A4, B_FLAT], 0.2, 2.0), None);
    let (width, rub) = (runner.meters()[WIDTH], runner.meters()[RUB]);

    assert!(
        width > 0.35 && width <= 0.8,
        "the width meter reads {width}"
    );
    assert!(rub > 0.1, "the rough meter reads {rub}");
}

#[test]
fn with_the_sidechain_another_track_s_harmony_sets_the_width() {
    let note = tones(&[A4], 0.2, 3.0);
    let rough = tones(&[A4 / 2.0, B_FLAT / 2.0], 0.2, 3.0);
    let keyed = render(&mut with(&[(KEY, 1.0)]), &note, Some(&rough));
    let unkeyed = render(&mut with(&[]), &note, Some(&rough));
    let unrouted = render(
        &mut with(&[(KEY, 1.0)]),
        &tones(&[A4, B_FLAT], 0.2, 3.0),
        None,
    );

    assert!(
        wide(&keyed, 1.0, 3.0) > 0.35,
        "the sidechain did not open it"
    );
    assert!(
        wide(&unkeyed, 1.0, 3.0) < 0.05,
        "off, the sidechain opened it"
    );
    assert!(
        wide(&unrouted, 1.0, 3.0) < 0.05,
        "with nothing routed, its own harmony opened it"
    );
}

#[test]
fn matched_it_goes_out_as_loud_as_it_came_in() {
    let input = tones(&[A4, B_FLAT], 0.2, 4.0);
    let out = render(&mut with(&[(MATCH, 1.0)]), &input, None);
    let unmatched = render(&mut with(&[]), &input, None);
    let level = |out: &[Vec<f32>; 2]| {
        let both: Vec<f32> = out[0][2 * SECOND..]
            .iter()
            .chain(&out[1][2 * SECOND..])
            .copied()
            .collect();
        20.0 * (rms(&both) / rms(&input[2 * SECOND..])).log10()
    };

    assert!(
        level(&unmatched) > 0.5,
        "unmatched it is {} dB",
        level(&unmatched)
    );
    assert!(level(&out).abs() < 0.5, "matched it is {} dB", level(&out));
}

#[test]
fn the_page_s_width_is_the_sound_s() {
    // The same cases and numbers in ui/test.js.
    let cases = [
        (0.0, 10.0, 50.0, 0.0),
        (30.0, 10.0, 50.0, 0.5),
        (90.0, 10.0, 50.0, 1.0),
        (29.0, 30.0, 30.0, 0.0),
        (30.0, 30.0, 30.0, 1.0),
    ];
    for (rub, from, to, want) in cases {
        assert!((share_at(rub, from, to) - want).abs() < 1e-6, "{rub}");
    }
    assert!((width_at(0.0, 80.0, 10.0, 50.0, 30.0) - 0.4).abs() < 1e-6);
    assert!((width_at(80.0, 20.0, 10.0, 50.0, 50.0) - 0.2).abs() < 1e-6);
    assert!((width_at(0.0, 100.0, 0.0, 100.0, 300.0) - 1.0).abs() < 1e-6);
}

#[test]
fn the_picture_carries_the_partials_to_the_page() {
    let mut bytes = [0u8; PICTURE_BYTES];
    write_picture(&mut bytes, &[(440.0, 0.5), (466.25, 0.1)]);
    let json = picture_json(&bytes).expect("a picture");

    assert!(json.starts_with(r#"{"partials":[[440,"#), "{json}");
    assert!(json.contains("[466.25,"), "{json}");
    assert_eq!(picture_json(&bytes[..4]), None);
}
