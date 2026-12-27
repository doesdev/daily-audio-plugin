//! What Off Script promises: written before the code that keeps each
//! promise. Most of these play a bar of hits over and over, with one
//! moment in one bar that is not as it usually is, and look at what
//! comes out beside the sound itself: only that moment should come
//! back, a note later.

use kit::{Desk, Keep, Plugin, Runner, Shared, Spec, Transport};
use kit_test::signals;
use off_script::{
    COLUMNS, FEEDBACK, FILLS, KEY, MARGIN, MATCH, MIX, NOTES, OUTPUT, OffScript, TIME, TONE,
    echo_samples, picture_json, repeat_db, sent_share,
};
use std::f32::consts::TAU;
use std::sync::Arc;

const RATE: f32 = 48_000.0;
// At 120 beats a minute: a beat and a bar of four.
const BEAT: usize = 24_000;
const BAR: usize = BEAT * 4;
const BLOCK: usize = 256;
// Time at a quarter note, so an echo lands a beat on.
const QUARTER: f64 = 4.0;

fn with(settings: &[(usize, f64)]) -> Runner<OffScript> {
    let mut runner = Runner::<OffScript>::new(RATE, BLOCK);
    let plain = [(TIME, QUARTER), (TONE, 20_000.0)];
    for &(index, value) in plain.iter().chain(settings) {
        runner.params[index] = OffScript::PARAMS[index].normalized(value);
    }
    runner
}

// The host's song at `beats`, playing, in bars of four.
fn song(beats: f64) -> Transport {
    Transport {
        playing: true,
        tempo: Some(120.0),
        beats: Some(beats),
        signature: Some((4, 4)),
        bar: Some((beats / 4.0).floor() * 4.0),
        ..Transport::default()
    }
}

// Plays `input` (and `key`, to the sidechain) with the transport `at`
// gives for a beat.
fn play_at(
    runner: &mut Runner<OffScript>,
    input: [&[f32]; 2],
    key: &[f32],
    at: impl Fn(f64) -> Transport,
) -> [Vec<f32>; 2] {
    let n = input[0].len();
    let mut out = [vec![0.0f32; n], vec![0.0f32; n]];
    let mut start = 0;
    while start < n {
        let frames = BLOCK.min(n - start);
        runner.run(
            frames,
            at(start as f64 / BEAT as f64),
            |ch, s, into| {
                let from = if ch < 2 { input[ch] } else { key };
                for (i, x) in into.iter_mut().enumerate() {
                    *x = from.get(start + s + i).copied().unwrap_or(0.0);
                }
            },
            |ch, s, from| out[ch][start + s..start + s + from.len()].copy_from_slice(from),
            |_| {},
        );
        start += frames;
    }
    out
}

// The same for one sound on both sides: what came back beside it.
fn added(runner: &mut Runner<OffScript>, input: &[f32]) -> Vec<f32> {
    let [left, right] = play_at(runner, [input, input], &[], song);
    assert_eq!(left, right, "both sides are echoed alike");
    left.iter().zip(input).map(|(o, i)| o - i).collect()
}

fn gain(db: f32) -> f32 {
    10f32.powf(db / 20.0)
}

// Adds a hit to `out`: a kilohertz, up at once and gone in a tenth of
// a second.
fn hit(out: &mut [f32], at: usize, db: f32) {
    for (i, x) in out.iter_mut().skip(at).take(9_600).enumerate() {
        let t = i as f32 / RATE;
        *x += gain(db) * (TAU * 1_000.0 * t).cos() * (-t / 0.03).exp();
    }
}

// A bar of four: an accent, a soft one, a middling one, a soft one.
const GROOVE: [f32; 4] = [-6.0, -18.0, -12.0, -18.0];

// `bars` of GROOVE, each hit `change(bar, beat)` dB louder.
fn groove(bars: usize, change: impl Fn(usize, usize) -> f32) -> Vec<f32> {
    let mut out = vec![0.0; bars * BAR];
    for bar in 0..bars {
        for (beat, db) in GROOVE.iter().enumerate() {
            hit(
                &mut out,
                bar * BAR + beat * BEAT + BEAT / 2,
                db + change(bar, beat),
            );
        }
    }
    out
}

// How loud what is at `at` is, in dB: its first 40 ms.
fn level_at(x: &[f32], at: usize) -> f32 {
    peak(&x[at - 480..at + 1_920])
}

fn peak(x: &[f32]) -> f32 {
    20.0 * x.iter().fold(1e-9f32, |m, s| m.max(s.abs())).log10()
}

fn rms(x: &[f32]) -> f32 {
    (x.iter().map(|s| s * s).sum::<f32>() / x.len().max(1) as f32).sqrt()
}

fn near(got: f32, want: f32, within: f32, what: &str) {
    assert!((got - want).abs() < within, "{what}: {got} for {want}");
}

// Eight bars of the groove with a hit in the sixth where there is
// none, between the third and fourth beats, and where it is.
fn with_a_fill(db: f32) -> (Vec<f32>, usize) {
    let mut input = groove(8, |_, _| 0.0);
    let at = 5 * BAR + 3 * BEAT;
    hit(&mut input, at, db);
    (input, at)
}

// The same with the sixth bar's second beat `off` dB louder.
fn with_an_accent(off: f32) -> (Vec<f32>, usize) {
    let input = groove(8, |bar, beat| if (bar, beat) == (5, 1) { off } else { 0.0 });
    (input, 5 * BAR + BEAT + BEAT / 2)
}

// What came back anywhere but the windows `but` begins, in dB.
fn elsewhere(x: &[f32], but: &[usize]) -> f32 {
    let quiet: Vec<f32> = x
        .iter()
        .enumerate()
        .filter(|(i, _)| !but.iter().any(|at| *i + 480 >= *at && *i < at + 9_600))
        .map(|(_, s)| *s)
        .collect();
    peak(&quiet)
}

// ---- What it answers

#[test]
fn a_groove_played_as_it_always_is_is_never_echoed() {
    let out = added(&mut with(&[]), &groove(8, |_, _| 0.0));
    assert!(peak(&out) < -80.0, "something came back: {} dB", peak(&out));
}

#[test]
fn a_fill_where_there_is_usually_none_comes_back_a_note_later() {
    let (input, at) = with_a_fill(-12.0);
    let out = added(&mut with(&[(FEEDBACK, 0.0)]), &input);
    near(
        level_at(&out, at + BEAT),
        -12.0,
        0.5,
        "the echo of the fill",
    );
    assert!(
        level_at(&out, at) < -60.0,
        "not at once: {}",
        level_at(&out, at)
    );
    let rest = elsewhere(&out, &[at + BEAT]);
    assert!(rest < -60.0, "and nothing else came back: {rest} dB");
}

#[test]
fn the_first_time_round_nothing_is_echoed_since_nothing_is_usual_yet() {
    // A fill in the very first bar has no habit to stray from.
    let mut input = groove(3, |_, _| 0.0);
    hit(&mut input, 3 * BEAT, -12.0);
    let out = added(&mut with(&[]), &input);
    assert!(peak(&out) < -80.0, "something came back: {} dB", peak(&out));
}

#[test]
fn an_accent_past_its_margin_is_echoed_and_one_within_it_is_not() {
    let (input, at) = with_an_accent(10.0);
    let out = added(&mut with(&[(MARGIN, 2.0), (FEEDBACK, 0.0)]), &input);
    near(level_at(&out, at + BEAT), -8.0, 1.0, "past it");
    let rest = elsewhere(&out, &[at + BEAT]);
    assert!(rest < -60.0, "and nothing else: {rest} dB");
    let out = added(&mut with(&[(MARGIN, 14.0), (FEEDBACK, 0.0)]), &input);
    assert!(peak(&out) < -60.0, "within it: {} dB", peak(&out));
}

#[test]
fn margin_lets_through_more_of_what_goes_further_past_it() {
    // Only a share of a moment just past Margin is sent.
    let (input, at) = with_an_accent(6.0);
    let of = |margin: f64| {
        let out = added(&mut with(&[(MARGIN, margin), (FEEDBACK, 0.0)]), &input);
        level_at(&out, at + BEAT)
    };
    let (whole, part) = (of(0.0), of(3.0));
    near(whole, -12.0, 1.0, "with no margin");
    assert!(part < whole - 3.0 && part > -60.0, "{part} beside {whole}");
}

#[test]
fn with_fills_at_nought_only_accents_are_echoed() {
    let (fill, _) = with_a_fill(-12.0);
    let out = added(&mut with(&[(FILLS, 0.0), (FEEDBACK, 0.0)]), &fill);
    assert!(peak(&out) < -60.0, "the fill came back: {} dB", peak(&out));
    let (accent, at_accent) = with_an_accent(6.0);
    let settings = [(FILLS, 0.0), (MARGIN, 0.0), (FEEDBACK, 0.0)];
    let out = added(&mut with(&settings), &accent);
    near(level_at(&out, at_accent + BEAT), -12.0, 1.0, "the accent");
}

#[test]
fn each_repeat_comes_back_quieter_by_repeats() {
    let (input, at) = with_a_fill(-12.0);
    let out = added(&mut with(&[(FEEDBACK, 60.0)]), &input);
    for n in 1..=3 {
        let want = -12.0 + repeat_db(60.0, n);
        near(
            level_at(&out, at + n * BEAT),
            want,
            0.7,
            &format!("echo {n}"),
        );
    }
}

#[test]
fn tone_takes_more_of_the_top_off_each_time_round() {
    // A hit of 8 kHz in place of 1 kHz loses more than one of 1 kHz.
    let mut input = groove(8, |_, _| 0.0);
    let at = 5 * BAR + 3 * BEAT;
    for (i, x) in input.iter_mut().skip(at).take(9_600).enumerate() {
        let t = i as f32 / RATE;
        *x += gain(-12.0) * (TAU * 8_000.0 * t).cos() * (-t / 0.03).exp();
    }
    let out = added(&mut with(&[(FEEDBACK, 80.0), (TONE, 2_000.0)]), &input);
    let (first, second) = (level_at(&out, at + BEAT), level_at(&out, at + 2 * BEAT));
    assert!(first < -20.0, "the first has lost its top: {first}");
    assert!(
        second < first + repeat_db(80.0, 2) - 6.0,
        "{second} after {first}"
    );
}

#[test]
fn time_is_a_note_of_the_songs_tempo() {
    let (input, at) = with_a_fill(-12.0);
    for (choice, note) in NOTES.iter().enumerate() {
        let out = added(&mut with(&[(TIME, choice as f64), (FEEDBACK, 0.0)]), &input);
        let late = (note * BEAT as f64).round() as usize;
        near(
            level_at(&out, at + late),
            -12.0,
            0.7,
            &format!("{note} of a beat"),
        );
        let first = out.iter().position(|s| s.abs() > 0.01).unwrap();
        assert!(first.abs_diff(at + late) < 48, "{note}: at {first}");
    }
}

#[test]
fn while_the_song_is_stopped_nothing_is_echoed() {
    let (input, _) = with_a_fill(-12.0);
    let [out, _] = play_at(&mut with(&[]), [&input, &input], &[], |b| Transport {
        playing: false,
        ..song(b)
    });
    let added: Vec<f32> = out.iter().zip(&input).map(|(o, i)| o - i).collect();
    assert!(peak(&added) < -80.0, "{}", peak(&added));
}

#[test]
fn with_no_place_from_the_host_it_keeps_a_beat_of_its_own() {
    // Its own beat is 100 a minute; a bar of it played over and over
    // with a fill in the sixth is echoed all the same.
    let bar = (4.0 * 60.0 / 100.0 * RATE as f64) as usize;
    let mut input = vec![0.0; bar * 8];
    for k in 0..8 {
        for (beat, db) in GROOVE.iter().enumerate() {
            hit(&mut input, k * bar + beat * bar / 4 + 1_000, *db);
        }
    }
    let at = 5 * bar + bar * 3 / 4 - 3_000;
    hit(&mut input, at, -12.0);
    let [out, _] = play_at(&mut with(&[(FEEDBACK, 0.0)]), [&input, &input], &[], |_| {
        Transport::default()
    });
    let added: Vec<f32> = out.iter().zip(&input).map(|(o, i)| o - i).collect();
    let late = (60.0 / 100.0 * RATE as f64) as usize;
    near(
        level_at(&added, at + late),
        -12.0,
        0.7,
        "a quarter of its own",
    );
}

// ---- What it listens to

#[test]
fn another_tracks_habit_can_say_what_strays() {
    // The track is a steady tone; the sidechain's sixth bar has a fill.
    let tone: Vec<f32> = (0..BAR * 8)
        .map(|i| 0.1 * (TAU * 220.0 * i as f32 / RATE).sin())
        .collect();
    let (key, at) = with_a_fill(-12.0);
    let of = |keyed: f64, key: &[f32]| {
        let [out, _] = play_at(
            &mut with(&[(KEY, keyed), (FEEDBACK, 0.0)]),
            [&tone, &tone],
            key,
            song,
        );
        let added: Vec<f32> = out.iter().zip(&tone).map(|(o, i)| o - i).collect();
        (level_at(&added, at + BEAT), peak(&added))
    };
    let (echoed, _) = of(1.0, &key);
    assert!(echoed > -30.0, "the tone where the fill was: {echoed}");
    let (_, unheard) = of(0.0, &key);
    assert!(unheard < -80.0, "with the switch off: {unheard}");
    let (_, unrouted) = of(1.0, &[]);
    assert!(unrouted < -80.0, "with nothing routed: {unrouted}");
}

// ---- The kit's own

#[test]
fn dry_is_the_sound_itself() {
    let (input, _) = with_a_fill(-12.0);
    let out = added(&mut with(&[(MIX, 0.0)]), &input);
    assert!(peak(&out) < -120.0, "{}", peak(&out));
}

// Noise at `bed` with a burst in a new place every bar, each echoed:
// how loud the last two bars go out, against how they came in.
fn echoed_over(bed: f32, matched: f64, output: f64) -> f32 {
    let mut noise = signals::noise(5);
    let mut input: Vec<f32> = (0..BAR * 8).map(|_| noise() * bed).collect();
    for bar in 2..8 {
        hit(&mut input, bar * BAR + bar * BEAT / 3, -6.0);
    }
    let last = |x: &[f32]| rms(&x[BAR * 6..BAR * 8]);
    let settings = [(MATCH, matched), (OUTPUT, output), (FEEDBACK, 80.0)];
    let [out, _] = play_at(&mut with(&settings), [&input, &input], &[], song);
    last(&out) / last(&input)
}

#[test]
fn matched_it_goes_out_as_loud_as_it_came_in() {
    // The bed goes on under the echoes, so there is something to match.
    let of = |matched, output| echoed_over(0.1, matched, output);
    assert!(of(0.0, 0.0) > 1.2, "echoed, it is louder: {}", of(0.0, 0.0));
    assert!((of(1.0, 0.0) - 1.0).abs() < 0.1, "{}", of(1.0, 0.0));
    assert!((of(1.0, -6.0) - 0.501).abs() < 0.05, "Output is after it");
}

#[test]
fn matched_an_echo_in_a_gap_is_not_turned_down() {
    // Forty decibels under the bursts the bed is a gap, and what fills
    // it is the effect.
    let of = |matched| echoed_over(0.01, matched, 0.0);
    let moved = 20.0 * (of(1.0) / of(0.0)).log10();
    assert!(moved.abs() < 1.0, "matching moved it by {moved:.2} dB");
}

// The page works these out too: ui/test.js has the same numbers.
#[test]
fn the_echoes_are_where_the_page_draws_them() {
    let samples = [
        6_000.0, 8_000.0, 12_000.0, 18_000.0, 24_000.0, 36_000.0, 48_000.0,
    ];
    for (choice, want) in samples.iter().enumerate() {
        near(
            echo_samples(choice, 120.0, RATE) as f32,
            *want,
            0.01,
            "Time",
        );
    }
    near(
        echo_samples(6, 20.0, RATE) as f32,
        144_000.0,
        0.01,
        "held to three seconds",
    );
    near(repeat_db(45.0, 1), 0.0, 1e-4, "the first echo");
    near(repeat_db(45.0, 3), -13.8708, 1e-3, "the third");
    for (stray, margin, want) in [
        (3.0, 4.0, 0.0),
        (7.0, 4.0, 0.5),
        (10.0, 4.0, 1.0),
        (5.0, 4.0, 0.0740741),
    ] {
        near(sent_share(stray, margin), want, 1e-4, "the share sent");
    }
}

// An instance as a host has one, with its side.
fn whole() -> (Arc<Shared>, Desk, Runner<OffScript>) {
    let shared = Arc::new(Shared::new(&Spec::of::<OffScript>()));
    let keep = Arc::new(Keep::of::<OffScript>());
    let desk = Desk::of::<OffScript>(&shared, &keep).expect("it has a side");
    let mut runner = with(&[]);
    runner.keep(keep);
    runner.send_back_to(desk.back().expect("and a ring"));
    (shared, desk, runner)
}

#[test]
fn the_page_is_told_the_round_when_it_asks() {
    let (shared, desk, mut runner) = whole();
    let page = shared.scope().side().expect("the editor's way in");
    let (input, at) = with_a_fill(-12.0);
    added(&mut runner, &input[..at + 12_000]);
    let until = std::time::Instant::now() + std::time::Duration::from_secs(5);
    let said = loop {
        page.hear("{}");
        if let Some(said) = page.said() {
            break said;
        }
        assert!(std::time::Instant::now() < until, "no picture");
        std::thread::sleep(std::time::Duration::from_millis(2));
    };
    assert!(said.contains("\"beats\":4"), "{said}");
    assert!(said.contains("\"stopped\":false"), "{said}");
    assert_eq!(said.matches('[').count(), COLUMNS + 1, "{said}");
    drop(desk);
}

#[test]
fn a_message_that_is_no_picture_is_no_picture() {
    assert_eq!(picture_json(&[]), None);
    assert_eq!(picture_json(&[1; 10]), None);
}
