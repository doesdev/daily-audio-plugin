//! What Well Timed itself promises: written before the code that keeps
//! each promise.

use kit::{Event, Param, Plugin, Runner, Transport};
use std::f64::consts::TAU;
use well_timed::tuning::{cents, count, hz_of, meeting, tuned};
use well_timed::{
    ABOVE, AGAINST, APART, ATTACK, BEATS, LANDS, MEET, MOST_CENTS, MOST_COUNT, MOST_KEY, PAIRS_AT,
    REACH, RELEASE, SHOWN, TWIN, WellTimed,
};

const RATE: f32 = 48_000.0;
const BLOCK: usize = 256;
const ON: u8 = 0x90;
const OFF: u8 = 0x80;
// A fifth, its swells the same on both sides and its notes up at once.
const PLAIN: [(usize, f64); 3] = [(APART, 0.0), (ATTACK, 2.0), (REACH, 50.0)];
const QUARTERS: f64 = 3.0;
const EIGHTHS: f64 = 5.0;

struct Played {
    left: Vec<f32>,
    right: Vec<f32>,
    meters: Vec<f64>,
}

// Where a host is: its tempo, and the quarter note it starts from.
#[derive(Clone, Copy)]
struct Song {
    tempo: f64,
    from: f64,
}

const SONG: Song = Song {
    tempo: 120.0,
    from: 0.0,
};

fn plain(more: &[(usize, f64)]) -> Runner<WellTimed> {
    let mut runner = Runner::<WellTimed>::new(RATE, BLOCK);
    for &(index, plain) in PLAIN.iter().chain(more) {
        let p: &Param = &WellTimed::PARAMS[index];
        runner.params[index] = p.normalized(plain);
    }
    runner
}

fn play(
    runner: &mut Runner<WellTimed>,
    notes: &[(f32, [u8; 3])],
    seconds: f32,
    song: Option<Song>,
) -> Played {
    let frames = (seconds * RATE) as usize;
    let (mut left, mut right) = (Vec::new(), Vec::new());
    let mut start = 0;
    while start < frames {
        let n = (frames - start).min(BLOCK);
        for &(at, data) in notes {
            let offset = (at * RATE) as usize;
            if (start..start + n).contains(&offset) {
                runner.push(Event {
                    offset: (offset - start) as u32,
                    data,
                });
            }
        }
        let gone = start as f64 / RATE as f64;
        let transport = Transport {
            playing: song.is_some(),
            tempo: song.map(|s| s.tempo),
            beats: song.map(|s| s.from + gone * s.tempo / 60.0),
            sample: None,
            ..Transport::default()
        };
        let mut made = [vec![0.0; n], vec![0.0; n]];
        runner.run(
            n,
            transport,
            |_, _, into| into.fill(0.0),
            |ch, at, from| made[ch][at..at + from.len()].copy_from_slice(from),
            |_| {},
        );
        left.extend_from_slice(&made[0]);
        right.extend_from_slice(&made[1]);
        start += n;
    }
    Played {
        left,
        right,
        meters: runner.meters().to_vec(),
    }
}

fn held(keys: &[u8]) -> Vec<(f32, [u8; 3])> {
    keys.iter().map(|k| (0.0, [ON, *k, 100])).collect()
}

fn during(x: &[f32], from: f64, to: f64) -> &[f32] {
    &x[(from * RATE as f64) as usize..(to * RATE as f64) as usize]
}

// The overtone two notes meet at, as loud as it is every 5 ms: the
// sound turned down by `hz` and averaged over 60 ms through a window.
fn swelling(x: &[f32], hz: f64) -> Vec<f64> {
    let (step, half) = (240, 1440);
    (0..x.len().saturating_sub(2 * half) / step)
        .map(|i| {
            let at = i * step;
            let (mut re, mut im) = (0.0, 0.0);
            for (j, s) in x[at..at + 2 * half].iter().enumerate() {
                let window = 1.0 - (TAU * j as f64 / (2 * half) as f64).cos();
                let turn = TAU * hz * (at + j) as f64 / RATE as f64;
                re += *s as f64 * window * turn.cos();
                im += *s as f64 * window * turn.sin();
            }
            (re * re + im * im) / (half * half) as f64
        })
        .collect()
}

// How strongly `swells` goes round `a_second` times, against how loud
// it is, and where in its turn it is loudest, 0 to 1. `from` is the
// second its first reading is centred on.
fn round(swells: &[f64], a_second: f64, from: f64) -> (f64, f64) {
    let all: f64 = swells.iter().sum();
    // About their middle, since a stretch that is not a whole number
    // of turns long would count some of the level as swelling.
    let mean = all / swells.len() as f64;
    let (mut re, mut im) = (0.0, 0.0);
    for (i, s) in swells.iter().enumerate() {
        let turn = TAU * a_second * (from + i as f64 * 0.005);
        re += (s - mean) * turn.cos();
        im += (s - mean) * turn.sin();
    }
    (
        2.0 * (re * re + im * im).sqrt() / all,
        (im.atan2(re) / TAU).rem_euclid(1.0),
    )
}

// How far apart two places in a turn are.
fn apart(a: f64, b: f64) -> f64 {
    let d = (a - b).rem_euclid(1.0);
    d.min(1.0 - d)
}

// The swelling of `keys`' meeting between `from` and `to` seconds, as
// `round` has it.
fn beating(x: &[f32], keys: [u8; 2], a_second: f64, from: f64, to: f64) -> (f64, f64) {
    let (p, _) = meeting(keys[1] as i32 - keys[0] as i32).unwrap();
    let swells = swelling(during(x, from, to), p as f64 * hz_of(keys[0]));
    round(&swells, a_second, from + 0.03)
}

#[test]
fn every_interval_meets_where_whole_numbers_put_it() {
    let cases = [
        (1, (16, 15)),
        (3, (6, 5)),
        (4, (5, 4)),
        (7, (3, 2)),
        (12, (2, 1)),
        (15, (12, 5)),
        (16, (5, 2)),
        (19, (3, 1)),
        (24, (4, 1)),
        (28, (5, 1)),
    ];
    for (semis, at) in cases {
        assert_eq!(meeting(semis), Some(at), "{semis} semitones");
    }
    assert_eq!(meeting(0), None);
    assert_eq!(meeting(25), None, "over the last overtone there is");
}

#[test]
fn a_note_is_never_moved_past_reach_to_beat_as_asked() {
    for semis in 1..=24 {
        for low in [36u8, 48, 60, 72] {
            for asked in [1.0, 4.0, 8.0, 12.0, 24.0] {
                for tempo in [70.0, 120.0, 174.0] {
                    let at = meeting(semis).unwrap();
                    let (hz, up) = (hz_of(low), hz_of(low + semis as u8));
                    let whole = tempo / 240.0;
                    let n = count(hz, up, at, whole, Some(asked), 22.0);
                    let moved = cents(tuned(hz, at, n, whole), up).abs();
                    assert_eq!(n.fract(), 0.0, "{semis} over {low}: {n} swells");
                    assert!(n != 0.0);
                    // Half of one swell is the nearest whole number
                    // there may be, where nothing asked for will do.
                    let least = cents(up + 0.51 * whole / at.1 as f64, up);
                    assert!(
                        moved <= 22f64.max(2.0 * least),
                        "{semis} over {low} at {asked}: {moved} cents"
                    );
                }
            }
        }
    }
}

#[test]
fn past_reach_it_beats_half_as_often_and_still_in_time() {
    // A fifth on C2 swelling sixteen times a whole note at 120 is half
    // a semitone out.
    let (hz, up, at) = (hz_of(36), hz_of(43), meeting(7).unwrap());
    let far = count(hz, up, at, 0.5, Some(16.0), 50.0).abs();
    let near = count(hz, up, at, 0.5, Some(16.0), 20.0).abs();
    let nearer = count(hz, up, at, 0.5, Some(16.0), 10.0).abs();
    assert_eq!((far, near, nearer), (8.0, 4.0, 2.0));
}

#[test]
fn a_fifth_swells_on_every_beat_of_the_song() {
    for (tempo, beats, a_second) in [
        (120.0, QUARTERS, 2.0),
        (120.0, EIGHTHS, 4.0),
        (90.0, EIGHTHS, 3.0),
        (150.0, QUARTERS, 2.5),
    ] {
        let song = Song { tempo, from: 0.0 };
        let mut runner = plain(&[(BEATS, beats)]);
        let played = play(&mut runner, &held(&[57, 64]), 4.5, Some(song));
        let (deep, at) = beating(&played.left, [57, 64], a_second, 0.4, 4.4);
        assert!(deep > 0.8, "{tempo} BPM: swells {deep} at {a_second} Hz");
        assert!(apart(at, 0.0) < 0.04, "{tempo} BPM: loudest at {at}");
    }
}

#[test]
fn every_note_of_a_chord_swells_on_the_beat_against_the_bass() {
    let chord = [48u8, 55, 64, 70];
    let settings = [(BEATS, EIGHTHS), (MEET, 100.0)];
    let played = play(&mut plain(&settings), &held(&chord), 4.5, Some(SONG));
    for key in &chord[1..] {
        let (deep, at) = beating(&played.left, [48, *key], 4.0, 0.4, 4.4);
        assert!(deep > 0.5, "{key}: swells {deep}");
        assert!(apart(at, 0.0) < 0.06, "{key}: loudest at {at}");
    }
}

#[test]
fn a_key_struck_off_the_beat_still_swells_on_it() {
    for late in [0.11f32, 0.37, 0.6] {
        let notes = [(0.0, [ON, 57, 100]), (late, [ON, 64, 100])];
        let played = play(&mut plain(&[]), &notes, 4.5, Some(SONG));
        let (deep, at) = beating(&played.left, [57, 64], 4.0, 0.9, 4.4);
        assert!(
            deep > 0.8 && apart(at, 0.0) < 0.04,
            "{late} late: {deep}, {at}"
        );
    }
}

#[test]
fn the_bass_stands_where_it_was_played_and_the_rest_move_round_it() {
    let hz = |meters: &[f64], row: usize| {
        let key = (meters[PAIRS_AT + 4 * row] * MOST_KEY).round() as u8;
        let moved = (meters[PAIRS_AT + 4 * row + 3] - 0.5) * 2.0 * MOST_CENTS;
        hz_of(key) * 2f64.powf(moved / 1200.0)
    };
    let mut runner = plain(&[(REACH, 22.0)]);
    let played = play(&mut runner, &held(&[48, 52, 55]), 4.5, Some(SONG));
    // Each tone alone is where it should be: the bass at its key, and
    // the others where the meters say they were moved to.
    let loud = |hz: f64| {
        let swells = swelling(during(&played.left, 0.5, 4.5), hz);
        swells.iter().sum::<f64>() / swells.len() as f64
    };
    for (at, name) in [
        (hz_of(48), "the bass"),
        (hz(&played.meters, 0), "the third"),
        (hz(&played.meters, 1), "the fifth"),
    ] {
        let x = during(&played.left, 0.5, 4.5);
        // The phase of it at each end of the four seconds.
        let turn = |x: &[f32], from: usize| {
            let (mut re, mut im) = (0.0, 0.0);
            for (j, s) in x[from..from + 24_000].iter().enumerate() {
                let w = 1.0 - (TAU * j as f64 / 24_000.0).cos();
                let t = TAU * at * (from + j) as f64 / RATE as f64;
                re += *s as f64 * w * t.cos();
                im += *s as f64 * w * t.sin();
            }
            im.atan2(re) / TAU
        };
        let off = apart(turn(x, 0), turn(x, 160_000)) / (160_000.0 / RATE as f64);
        assert!(loud(at) > 1e-6, "{name} is not there");
        assert!(off < 0.02, "{name} is {off} Hz from {at}");
    }
}

#[test]
fn nearest_gives_each_interval_a_beat_of_its_own() {
    let mut runner = plain(&[(BEATS, 0.0)]);
    let played = play(&mut runner, &held(&[48, 52, 55]), 0.5, Some(SONG));
    let counts: Vec<f64> = (0..2)
        .map(|n| (played.meters[PAIRS_AT + 4 * n + 2] * MOST_COUNT).round())
        .collect();
    // A third on C3 beats 5.2 times a second by itself and a fifth
    // 0.44, which at 120 is 10.4 and 0.9 in a whole note.
    assert_eq!(counts, [12.0, 1.0]);
}

#[test]
fn each_above_sets_how_the_swells_climb() {
    let counts = |above: f64| -> Vec<f64> {
        let mut runner = plain(&[(BEATS, QUARTERS), (ABOVE, above), (REACH, 50.0)]);
        let played = play(&mut runner, &held(&[60, 67, 76, 79]), 0.3, Some(SONG));
        (0..3)
            .map(|n| (played.meters[PAIRS_AT + 4 * n + 2] * MOST_COUNT).round())
            .collect()
    };
    assert_eq!(counts(0.0), [4.0, 4.0, 4.0]);
    assert_eq!(counts(1.0), [4.0, 8.0, 16.0]);
    assert_eq!(counts(2.0), [4.0, 2.0, 1.0]);
    assert_eq!(counts(3.0), [4.0, 6.0, 9.0]);
}

#[test]
fn against_the_note_below_each_swells_with_its_neighbour() {
    let settings = [(AGAINST, 1.0), (MEET, 100.0)];
    let played = play(&mut plain(&settings), &held(&[48, 55, 60]), 4.5, Some(SONG));
    let (deep, at) = beating(&played.left, [55, 60], 4.0, 0.4, 4.4);
    assert!(deep > 0.5 && apart(at, 0.0) < 0.06, "{deep}, {at}");
    let on = (played.meters[PAIRS_AT + 4 + 1] * MOST_KEY).round();
    assert_eq!(on, 55.0);
}

#[test]
fn lands_moves_the_swell_off_the_beat() {
    for (lands, want) in [(25.0, 0.25), (50.0, 0.5), (-25.0, 0.75)] {
        // Sharp of pure and flat of it: the fifth and the fourth.
        for up in [64u8, 62] {
            let settings = [(LANDS, lands)];
            let played = play(&mut plain(&settings), &held(&[57, up]), 4.5, Some(SONG));
            let (deep, at) = beating(&played.left, [57, up], 4.0, 0.4, 4.4);
            assert!(
                deep > 0.7 && apart(at, want) < 0.05,
                "{lands}% on {up}: {deep}, {at}"
            );
        }
    }
}

#[test]
fn it_finds_the_beat_again_when_the_song_jumps_or_changes_tempo() {
    let mut runner = plain(&[]);
    play(&mut runner, &held(&[57, 64]), 2.0, Some(SONG));
    let on = Song {
        tempo: 120.0,
        from: 9.3,
    };
    let played = play(&mut runner, &[], 6.0, Some(on));
    let offset = 9.3 * 2.0 % 4.0;
    let (deep, at) = beating(&played.left, [57, 64], 4.0, 2.0, 6.0);
    assert!(deep > 0.8, "after the jump: {deep}");
    assert!(apart(at, 1.0 - offset % 1.0) < 0.06, "after the jump: {at}");
    let slower = Song {
        tempo: 90.0,
        from: 0.0,
    };
    let played = play(&mut runner, &[], 6.0, Some(slower));
    let (deep, at) = beating(&played.left, [57, 64], 3.0, 2.0, 6.0);
    assert!(deep > 0.8 && apart(at, 0.0) < 0.06, "slower: {deep}, {at}");
}

#[test]
fn with_no_host_playing_it_still_beats_evenly() {
    let played = play(&mut plain(&[]), &held(&[57, 64]), 4.5, None);
    let (deep, _) = beating(&played.left, [57, 64], 4.0, 0.4, 4.4);
    assert!(deep > 0.8, "{deep}");
}

#[test]
fn a_chord_let_go_rings_out_in_time() {
    let mut notes = held(&[57, 64]);
    notes.extend([(1.0, [OFF, 57, 0]), (1.0, [OFF, 64, 0])]);
    let settings = [(RELEASE, 10_000.0)];
    let played = play(&mut plain(&settings), &notes, 5.5, Some(SONG));
    let (deep, at) = beating(&played.left, [57, 64], 4.0, 1.4, 5.4);
    assert!(deep > 0.7 && apart(at, 0.0) < 0.08, "{deep}, {at}");
}

#[test]
fn apart_makes_the_two_sides_take_turns() {
    let sides = |by: f64| {
        let played = play(
            &mut plain(&[(APART, by)]),
            &held(&[57, 64]),
            4.5,
            Some(SONG),
        );
        let left = beating(&played.left, [57, 64], 4.0, 0.4, 4.4).1;
        let right = beating(&played.right, [57, 64], 4.0, 0.4, 4.4).1;
        (left, right)
    };
    let (left, right) = sides(0.0);
    assert!(apart(left, right) < 0.01);
    let (left, right) = sides(100.0);
    assert!(apart(left, 0.0) < 0.04, "the left leaves the beat: {left}");
    assert!(apart(right, 0.5) < 0.04, "the right lands at {right}");
}

#[test]
fn a_second_string_makes_one_key_beat() {
    let deep = |twin: f64| {
        let played = play(&mut plain(&[(TWIN, twin)]), &held(&[64]), 4.5, Some(SONG));
        let swells = swelling(during(&played.left, 0.4, 4.4), hz_of(64));
        round(&swells, 4.0, 0.43)
    };
    assert!(deep(0.0).0 < 0.01, "one string beats: {}", deep(0.0).0);
    let (much, at) = deep(100.0);
    assert!(much > 0.8 && apart(at, 0.0) < 0.04, "{much}, {at}");
}

#[test]
fn meet_brings_the_beating_out_of_the_whole_sound() {
    // Not at the meeting alone: the level of everything there is.
    let deep = |meet: f64| {
        let played = play(
            &mut plain(&[(MEET, meet)]),
            &held(&[57, 64]),
            4.5,
            Some(SONG),
        );
        let level: Vec<f64> = during(&played.left, 0.4, 4.4)
            .chunks(240)
            .map(|x| x.iter().map(|s| (*s as f64).powi(2)).sum())
            .collect();
        round(&level, 4.0, 0.4).0
    };
    let (none, all) = (deep(0.0), deep(100.0));
    assert!(all > 0.5, "{all} at all of it");
    assert!(all > 2.0 * none, "{none} with none, {all} with all");
}

#[test]
fn the_pedal_keeps_a_chord_and_letting_go_ends_it() {
    let quiet = |x: &[f32]| x.iter().fold(0.0f32, |a, b| a.max(b.abs())) < 1e-4;
    let mut notes = vec![(0.0, [0xB0, 64, 127])];
    notes.extend(held(&[57, 64]));
    notes.extend([(0.5, [OFF, 57, 0]), (0.5, [OFF, 64, 0])]);
    notes.push((2.0, [0xB0, 64, 0]));
    let played = play(&mut plain(&[(RELEASE, 100.0)]), &notes, 3.0, Some(SONG));
    assert!(!quiet(during(&played.left, 1.5, 2.0)));
    assert!(quiet(during(&played.left, 2.5, 3.0)));
}

#[test]
fn nothing_clicks_as_keys_come_and_go() {
    // A step shows as high sound where notes this low have none.
    let notes = [
        (0.0, [ON, 45, 100]),
        (0.31, [ON, 52, 100]),
        (0.62, [ON, 40, 100]),
        (0.93, [OFF, 45, 0]),
        (1.2, [ON, 45, 100]),
        (1.5, [OFF, 40, 0]),
    ];
    let settings = [(ATTACK, 20.0), (MEET, 100.0), (TWIN, 50.0), (APART, 60.0)];
    let mut runner = plain(&[&settings[..], &[(well_timed::TONE, 0.0)]].concat());
    let played = play(&mut runner, &notes, 2.0, Some(SONG));
    let x = &played.left;
    let peak = x.iter().fold(0.0f32, |a, b| a.max(b.abs()));
    // The third difference: a sine at 1 kHz comes out 35 dB down, a
    // step whole.
    let most = x
        .windows(4)
        .map(|w| (w[3] - 3.0 * w[2] + 3.0 * w[1] - w[0]).abs())
        .fold(0.0f32, f32::max);
    assert!(most < 0.01 * peak, "{most} against {peak}");
}

#[test]
fn the_meters_tell_the_picture_what_it_draws() {
    let mut runner = plain(&[(REACH, 22.0)]);
    let played = play(&mut runner, &held(&[48, 55]), 1.25, Some(SONG));
    let m = &played.meters;
    let place = m[well_timed::PLACE];
    assert!((place - 0.625).abs() < 0.01, "{place}");
    let row = &m[PAIRS_AT..PAIRS_AT + 4];
    assert_eq!((row[0] * MOST_KEY).round(), 55.0);
    assert_eq!((row[1] * MOST_KEY).round(), 48.0);
    assert_eq!((row[2] * MOST_COUNT).round(), 8.0);
    assert_eq!(m[PAIRS_AT + 4], 0.0);
    assert_eq!(WellTimed::METERS.len(), PAIRS_AT + 4 * SHOWN);
    // The second string shows as a note over itself, before the rest.
    let mut runner = plain(&[(TWIN, 50.0)]);
    let played = play(&mut runner, &held(&[48, 55]), 0.5, Some(SONG));
    let row = &played.meters[PAIRS_AT..PAIRS_AT + 8];
    assert_eq!(row[0], row[1]);
    assert_eq!((row[4] * MOST_KEY).round(), 55.0);
}
