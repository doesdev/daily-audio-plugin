//! What Understudy promises: written before the code that keeps each
//! promise. Most of these play a bar of hits over and over, with a hit
//! left out of one bar, and look at what comes out beside the sound
//! itself: only the hit left out should come back, where it would have
//! been, as it was played there the time before.

use kit::{Desk, Keep, Plugin, Runner, Shared, Spec, Transport};
use kit_test::signals;
use std::f32::consts::TAU;
use std::sync::Arc;
use understudy::{
    COLUMNS, KEY, LEARN, MATCH, MISSING, MIX, OUTPUT, SLACK, STAND_IN, Understudy, picture_json,
    stand_share,
};

const RATE: f32 = 48_000.0;
// At 120 beats a minute: a beat and a bar of four.
const BEAT: usize = 24_000;
const BAR: usize = BEAT * 4;
const BLOCK: usize = 256;
const HELD: f64 = 1.0;

fn with(settings: &[(usize, f64)]) -> Runner<Understudy> {
    let mut runner = Runner::<Understudy>::new(RATE, BLOCK);
    for &(index, value) in settings {
        runner.params[index] = Understudy::PARAMS[index].normalized(value);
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
// gives for a beat, and gives back what came out lined up with what
// went in, by the lateness the plugin reports.
fn play_at(
    runner: &mut Runner<Understudy>,
    input: [&[f32]; 2],
    key: &[f32],
    at: impl Fn(f64) -> Transport,
) -> [Vec<f32>; 2] {
    let n = input[0].len();
    let late = runner.latency() as usize;
    let mut out = [vec![0.0f32; n + late], vec![0.0f32; n + late]];
    let mut start = 0;
    while start < n + late {
        let frames = BLOCK.min(n + late - start);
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
    out.map(|ch| ch[late..].to_vec())
}

// The same for one sound on both sides: what came out beside it.
fn added(runner: &mut Runner<Understudy>, input: &[f32]) -> Vec<f32> {
    let [left, right] = play_at(runner, [input, input], &[], song);
    assert_eq!(left, right, "both sides are stood in for alike");
    left.iter().zip(input).map(|(o, i)| o - i).collect()
}

fn gain(db: f32) -> f32 {
    10f32.powf(db / 20.0)
}

// Adds a hit to `out`: `hz`, up at once and gone in a tenth of a
// second.
fn tone_hit(out: &mut [f32], at: usize, db: f32, hz: f32) {
    for (i, x) in out.iter_mut().skip(at).take(9_600).enumerate() {
        let t = i as f32 / RATE;
        *x += gain(db) * (TAU * hz * t).cos() * (-t / 0.03).exp();
    }
}

// The same, gone in a fiftieth of a second: a hat's.
fn short_hit(out: &mut [f32], at: usize, db: f32, hz: f32) {
    for (i, x) in out.iter_mut().skip(at).take(2_400).enumerate() {
        let t = i as f32 / RATE;
        *x += gain(db) * (TAU * hz * t).cos() * (-t / 0.004).exp();
    }
}

fn hit(out: &mut [f32], at: usize, db: f32) {
    tone_hit(out, at, db, 1_000.0);
}

// A bar of four: an accent, a soft one, a middling one, a soft one.
const GROOVE: [f32; 4] = [-6.0, -18.0, -12.0, -18.0];

// Where a beat's hit lands.
fn beat_at(bar: usize, beat: usize) -> usize {
    bar * BAR + beat * BEAT + BEAT / 2
}

// `bars` of GROOVE, each hit `change(bar, beat)` dB louder, and left
// out where that is nothing.
fn groove(bars: usize, change: impl Fn(usize, usize) -> Option<f32>) -> Vec<f32> {
    let mut out = vec![0.0; bars * BAR];
    for bar in 0..bars {
        for (beat, db) in GROOVE.iter().enumerate() {
            if let Some(more) = change(bar, beat) {
                hit(&mut out, beat_at(bar, beat), db + more);
            }
        }
    }
    out
}

fn as_ever(_: usize, _: usize) -> Option<f32> {
    Some(0.0)
}

// Eight bars with the second beat of the bars in `bars` left out.
fn left_out(bars: &[usize]) -> Vec<f32> {
    groove(8, |bar, beat| match beat == 1 && bars.contains(&bar) {
        true => None,
        false => Some(0.0),
    })
}

// How loud what is at `at` is, in dB: its first 40 ms.
fn level_at(x: &[f32], at: usize) -> f32 {
    peak(&x[at - 480..at + 1_920])
}

fn peak(x: &[f32]) -> f32 {
    20.0 * x.iter().fold(1e-9f32, |m, s| m.max(s.abs())).log10()
}

fn near(got: f32, want: f32, within: f32, what: &str) {
    assert!((got - want).abs() < within, "{what}: {got} for {want}");
}

// What came out anywhere but the hits that begin at `but`, in dB.
fn elsewhere(x: &[f32], but: &[usize]) -> f32 {
    let quiet: Vec<f32> = x
        .iter()
        .enumerate()
        .filter(|(i, _)| !but.iter().any(|at| *i + 960 >= *at && *i < at + 9_600))
        .map(|(_, s)| *s)
        .collect();
    peak(&quiet)
}

// ---- What it stands in for

#[test]
fn a_groove_played_as_it_always_is_passes_as_it_was() {
    let out = added(&mut with(&[]), &groove(8, as_ever));
    assert!(peak(&out) < -80.0, "something was added: {} dB", peak(&out));
}

#[test]
fn a_hit_left_out_is_played_in_its_place_as_it_was_the_time_before() {
    let input = left_out(&[5]);
    let at = beat_at(5, 1);
    let out = added(&mut with(&[]), &input);
    // What was added is the hit the fifth bar had there, to the sample,
    // for as long as the hit is over the habit's floor (-60 dB, which
    // it reaches 145 ms in): under that the habit hears nothing, and
    // the stand-in goes.
    let was = &input[beat_at(4, 1) - 480..beat_at(4, 1) + 6_900];
    let worst = out[at - 480..at + 6_900]
        .iter()
        .zip(was)
        .fold(0.0f32, |m, (o, w)| m.max((o - w).abs()));
    assert!(worst < 1e-4, "the stand-in is {worst} off the hit before");
    near(level_at(&out, at), -18.0, 0.5, "as loud as it was");
    let rest = elsewhere(&out, &[at]);
    assert!(rest < -80.0, "and nothing else was added: {rest} dB");
}

#[test]
fn the_first_time_round_nothing_is_stood_in_for_since_nothing_is_usual_yet() {
    let out = added(&mut with(&[]), &left_out(&[0]));
    assert!(peak(&out) < -80.0, "something was added: {} dB", peak(&out));
}

#[test]
fn a_hit_played_a_little_softer_is_not_missing() {
    let input = groove(8, |bar, beat| {
        Some(if (bar, beat) == (5, 1) { -6.0 } else { 0.0 })
    });
    let out = added(&mut with(&[]), &input);
    assert!(peak(&out) < -80.0, "something was added: {} dB", peak(&out));
}

#[test]
fn missing_says_how_far_under_its_place_a_hit_must_fall() {
    // Played 30 dB under, it is missing at 12 and not at 36.
    let input = groove(8, |bar, beat| {
        Some(if (bar, beat) == (5, 1) { -30.0 } else { 0.0 })
    });
    let at = beat_at(5, 1);
    let out = added(&mut with(&[(MISSING, 12.0)]), &input);
    near(level_at(&out, at), -18.0, 0.5, "at 12 dB");
    let out = added(&mut with(&[(MISSING, 36.0)]), &input);
    assert!(peak(&out) < -80.0, "at 36 dB: {} dB", peak(&out));
}

#[test]
fn a_hit_left_out_under_a_short_one_still_played_is_not_stood_in_for_down_its_tail() {
    // A short hit, 6 dB under the one left out, is still played with
    // it: not far enough under where the hit begins, and only down its
    // tail, once the short one has gone, is the moment far under.
    let mut input = left_out(&[5]);
    for bar in 0..8 {
        short_hit(&mut input, beat_at(bar, 1), -24.0, 3_000.0);
    }
    let out = added(&mut with(&[]), &input);
    assert!(peak(&out) < -80.0, "stood in for: {} dB", peak(&out));
}

#[test]
fn a_hit_left_out_under_a_softer_one_still_played_is_stood_in_for_where_it_begins() {
    let mut input = left_out(&[5]);
    for bar in 0..8 {
        short_hit(&mut input, beat_at(bar, 1), -36.0, 3_000.0);
    }
    let at = beat_at(5, 1);
    let out = added(&mut with(&[]), &input);
    let begun = peak(&out[at..at + 240]);
    near(begun, -18.0, 0.5, "in its first 5 ms, the hit as it was");
}

#[test]
fn a_hit_late_within_slack_is_the_usual_hit_and_not_missing() {
    let mut input = left_out(&[5]);
    hit(&mut input, beat_at(5, 1) + 288, -18.0);
    let out = added(&mut with(&[(SLACK, 8.0)]), &input);
    assert!(peak(&out) < -80.0, "6 ms late: {} dB", peak(&out));
}

#[test]
fn stand_in_says_how_loud_it_plays() {
    let out = added(&mut with(&[(STAND_IN, -6.0)]), &left_out(&[5]));
    near(level_at(&out, beat_at(5, 1)), -24.0, 0.5, "6 dB down");
}

#[test]
fn learning_a_hit_left_out_twice_is_stood_in_for_twice_and_then_let_go() {
    let out = added(&mut with(&[]), &left_out(&[3, 4, 5, 6]));
    for bar in [3, 4] {
        let level = level_at(&out, beat_at(bar, 1));
        near(level, -18.0, 0.5, &format!("bar {bar}"));
    }
    for bar in [5, 6] {
        let level = level_at(&out, beat_at(bar, 1));
        assert!(level < -80.0, "bar {bar} was stood in for: {level} dB");
    }
}

#[test]
fn held_a_hit_left_out_is_stood_in_for_every_time() {
    let out = added(&mut with(&[(LEARN, HELD)]), &left_out(&[3, 4, 5, 6]));
    for bar in 3..=6 {
        let level = level_at(&out, beat_at(bar, 1));
        near(level, -18.0, 0.5, &format!("bar {bar}"));
    }
}

#[test]
fn held_a_part_that_stops_is_played_on_from_what_was_kept() {
    // Four bars and then nothing: the four after are the part as kept.
    let input = groove(8, |bar, _| (bar < 4).then_some(0.0));
    let out = added(&mut with(&[(LEARN, HELD)]), &input);
    for (beat, db) in GROOVE.iter().enumerate() {
        near(
            level_at(&out, beat_at(6, beat)),
            *db,
            0.5,
            &format!("beat {beat}"),
        );
    }
}

#[test]
fn while_the_song_is_stopped_nothing_is_stood_in_for() {
    let input = left_out(&[5]);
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
    // with a hit left out of the sixth is stood in for all the same.
    let bar = (4.0 * 60.0 / 100.0 * RATE as f64) as usize;
    let mut input = vec![0.0; bar * 8];
    for k in 0..8 {
        for (beat, db) in GROOVE.iter().enumerate() {
            if (k, beat) != (5, 2) {
                hit(&mut input, k * bar + beat * bar / 4 + 1_000, *db);
            }
        }
    }
    let at = 5 * bar + 2 * bar / 4 + 1_000;
    let [out, _] = play_at(&mut with(&[]), [&input, &input], &[], |_| {
        Transport::default()
    });
    let added: Vec<f32> = out.iter().zip(&input).map(|(o, i)| o - i).collect();
    near(
        level_at(&added, at),
        -12.0,
        0.7,
        "the third beat of its own",
    );
}

// ---- What it listens to

#[test]
fn another_tracks_hit_left_out_brings_this_tracks_own_take() {
    // The sidechain leaves a hit out. The track has its own hits, a
    // fifth higher, where the sidechain's are, and plays that one 8 dB
    // softer: not missing by its own habit, but by the sidechain's.
    let soft = |bar, beat| if (bar, beat) == (5, 1) { -28.0 } else { -20.0 };
    let mut track = vec![0.0f32; BAR * 8];
    for bar in 0..8 {
        for beat in 0..4 {
            tone_hit(&mut track, beat_at(bar, beat), soft(bar, beat), 1_500.0);
        }
    }
    let key = left_out(&[5]);
    let at = beat_at(5, 1);
    let of = |keyed: f64, key: &[f32]| {
        let [out, _] = play_at(&mut with(&[(KEY, keyed)]), [&track, &track], key, song);
        let added: Vec<f32> = out.iter().zip(&track).map(|(o, i)| o - i).collect();
        (level_at(&out, at), peak(&added))
    };
    let (stood, _) = of(1.0, &key);
    near(
        stood,
        -20.0,
        0.5,
        "the track's own hit, as loud as last time",
    );
    let (_, unheard) = of(0.0, &key);
    assert!(unheard < -80.0, "with the switch off: {unheard}");
    let (_, unrouted) = of(1.0, &[]);
    assert!(unrouted < -80.0, "with nothing routed: {unrouted}");
}

// ---- The kit's own

#[test]
fn dry_is_the_sound_itself() {
    let out = added(&mut with(&[(MIX, 0.0)]), &left_out(&[5]));
    assert!(peak(&out) < -120.0, "{}", peak(&out));
}

// Noise at `bed` over the groove, held, with the accent on the first
// beat left out from the third bar: how loud the last two bars go out,
// against how they came in. The accent is most of the bar's loudness,
// so standing in for it is plainly louder. The bed is loud enough that
// the matcher goes on listening where the accent was left out (it
// holds still where what comes in falls 20 dB under its level of
// late), and Missing low enough that the accent is missing over it.
fn stood_over(bed: f32, matched: f64, output: f64) -> f32 {
    let mut noise = signals::noise(5);
    let mut input = groove(8, |bar, beat| (beat > 0 || bar < 2).then_some(0.0));
    input.iter_mut().for_each(|x| *x += noise() * bed);
    let last = |x: &[f32]| signals::loudness(RATE, [&x[BAR * 6..BAR * 8]; 2]);
    let settings = [
        (MATCH, matched),
        (OUTPUT, output),
        (LEARN, HELD),
        (MISSING, 6.0),
    ];
    let [out, _] = play_at(&mut with(&settings), [&input, &input], &[], song);
    last(&out) / last(&input)
}

#[test]
fn matched_it_goes_out_as_loud_as_it_came_in() {
    let of = |matched, output| stood_over(0.1, matched, output);
    assert!(
        of(0.0, 0.0) > 1.05,
        "stood in for, it is louder: {}",
        of(0.0, 0.0)
    );
    assert!((of(1.0, 0.0) - 1.0).abs() < 0.1, "{}", of(1.0, 0.0));
    assert!((of(1.0, -6.0) - 0.501).abs() < 0.05, "Output is after it");
}

// The page works these out too: ui/test.js has the same numbers.
#[test]
fn the_share_played_is_what_the_page_draws() {
    for (under, missing, want) in [
        (12.0, 18.0, 0.0),
        (19.5, 18.0, 0.5),
        (21.0, 18.0, 1.0),
        (18.5, 18.0, 0.0740741),
    ] {
        near(stand_share(under, missing), want, 1e-4, "the share played");
    }
}

// An instance as a host has one, with its side.
fn whole() -> (Arc<Shared>, Desk, Runner<Understudy>) {
    let shared = Arc::new(Shared::new(&Spec::of::<Understudy>()));
    let keep = Arc::new(Keep::of::<Understudy>());
    let desk = Desk::of::<Understudy>(&shared, &keep).expect("it has a side");
    let mut runner = with(&[]);
    runner.keep(keep);
    runner.send_back_to(desk.back().expect("and a ring"));
    (shared, desk, runner)
}

#[test]
fn the_page_is_told_the_round_and_where_it_was_stood_in_for() {
    let (shared, desk, mut runner) = whole();
    let page = shared.scope().side().expect("the editor's way in");
    let back = desk.back().expect("a ring");
    let input = left_out(&[5]);
    // Played at a pace a host might, a picture's worth at a time: the
    // ring to the side has room for a few pictures and a full one
    // drops what comes, so played as fast as a machine can, the side
    // of a busy machine falls behind and the last pictures, the ones
    // that were stood in for, are never sent.
    let n = beat_at(5, 1) + 12_000;
    let mut start = 0;
    while start < n {
        let frames = BLOCK.min(n - start);
        runner.run(
            frames,
            song(start as f64 / BEAT as f64),
            |_, s, into| {
                for (i, x) in into.iter_mut().enumerate() {
                    *x = input[start + s + i];
                }
            },
            |_, _, _| {},
            |_| {},
        );
        start += frames;
        if start % (BLOCK * 16) == 0 {
            std::thread::sleep(std::time::Duration::from_millis(2));
        }
    }
    // Stood in for in some column of what the side was last sent.
    let stood = |said: &str| {
        said.split("],[")
            .filter(|column| !column.trim_end_matches("]]}").ends_with("null"))
            .count()
    };
    let until = std::time::Instant::now() + std::time::Duration::from_secs(5);
    let said = loop {
        page.hear("{}");
        if let Some(said) = page.said().filter(|said| stood(said) > 0) {
            break said;
        }
        let dropped = back.dropped();
        assert!(
            std::time::Instant::now() < until,
            "no picture stood in ({dropped} dropped by a full ring)"
        );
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
