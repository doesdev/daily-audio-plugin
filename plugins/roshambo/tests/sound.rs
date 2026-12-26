//! What Roshambo itself promises: written before the code that keeps
//! each promise.

use kit::{Event, Param, Plugin, Runner, Transport};
use roshambo::game::{floor_of, play, turn_of};
use roshambo::{
    DRIFT, HANDS_AT, LEVELS_AT, LOSERS, ORDER, OUTPUT, OVERLAP, OVERTONES, RELEASE, REST_HAND,
    RESTS, Roshambo, SHOWN, STRIKE, SYNC, TONE, TURN, WEIGHT, WIDTH,
};

const RATE: f32 = 48_000.0;
const BLOCK: usize = 256;
const ON: u8 = 0x90;
const OFF: u8 = 0x80;
const CHORD: [u8; 3] = [57, 61, 64];
// Only the game: no strike, no drift, nothing inside a note moving,
// and the losers as good as silent.
const PLAIN: [(usize, f64); 5] = [
    (STRIKE, 0.0),
    (DRIFT, 0.0),
    (OVERTONES, 0.0),
    (LOSERS, -60.0),
    (WIDTH, 0.0),
];

fn with(settings: &[(usize, f64)]) -> Runner<Roshambo> {
    let mut runner = Runner::<Roshambo>::new(RATE, BLOCK);
    for &(index, plain) in settings {
        let p: &Param = &Roshambo::PARAMS[index];
        runner.params[index] = p.normalized(plain);
    }
    runner
}

fn plain(more: &[(usize, f64)]) -> Runner<Roshambo> {
    with(&[&PLAIN[..], more].concat())
}

struct Played {
    left: Vec<f32>,
    right: Vec<f32>,
    /// Each block's meters.
    meters: Vec<Vec<f64>>,
}

fn play_on(runner: &mut Runner<Roshambo>, notes: &[(f32, [u8; 3])], seconds: f32) -> Played {
    play_at(runner, notes, seconds, None)
}

// The same with a host running at `tempo`, if there is one.
fn play_at(
    runner: &mut Runner<Roshambo>,
    notes: &[(f32, [u8; 3])],
    seconds: f32,
    tempo: Option<f64>,
) -> Played {
    let frames = (seconds * RATE) as usize;
    let mut out = Played {
        left: Vec::new(),
        right: Vec::new(),
        meters: Vec::new(),
    };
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
        let transport = Transport {
            playing: tempo.is_some(),
            tempo,
            beats: tempo.map(|bpm| start as f64 / RATE as f64 * bpm / 60.0),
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
        out.left.extend_from_slice(&made[0]);
        out.right.extend_from_slice(&made[1]);
        out.meters.push(runner.meters().to_vec());
        start += n;
    }
    out
}

fn held(keys: &[u8], velocity: u8) -> Vec<(f32, [u8; 3])> {
    keys.iter().map(|k| (0.0, [ON, *k, velocity])).collect()
}

fn hz_of(key: u8) -> f32 {
    440.0 * 2f32.powf((key as f32 - 69.0) / 12.0)
}

fn rms(x: &[f32]) -> f32 {
    (x.iter().map(|s| s * s).sum::<f32>() / x.len().max(1) as f32).sqrt()
}

fn during(x: &[f32], from: f32, to: f32) -> &[f32] {
    &x[(from * RATE) as usize..(to * RATE) as usize]
}

// How loud `x` is at `hz`, through a window so that the next note of a
// chord is not read as this one.
fn at_hz(x: &[f32], hz: f32) -> f32 {
    let w = std::f64::consts::TAU * hz as f64 / RATE as f64;
    let n = x.len() as f64;
    let (mut re, mut im) = (0.0f64, 0.0f64);
    for (i, &s) in x.iter().enumerate() {
        let window = 1.0 - (std::f64::consts::TAU * i as f64 / n).cos();
        re += s as f64 * window * (w * i as f64).cos();
        im += s as f64 * window * (w * i as f64).sin();
    }
    (2.0 * (re * re + im * im).sqrt() / n) as f32
}

// Which of `keys` is loudest in the sound itself, every 50 ms.
fn heard_leading(x: &[f32], keys: &[u8]) -> Vec<u8> {
    x.as_chunks::<{ (0.05 * RATE) as usize }>()
        .0
        .iter()
        .map(|piece| {
            *keys
                .iter()
                .max_by(|a, b| at_hz(piece, hz_of(**a)).total_cmp(&at_hz(piece, hz_of(**b))))
                .unwrap()
        })
        .collect()
}

// Who took the lead and when, in seconds, by the meters.
fn turns(played: &Played) -> Vec<(f32, u8)> {
    let mut out: Vec<(f32, u8)> = Vec::new();
    for (b, m) in played.meters.iter().enumerate() {
        let lead = (0..SHOWN).max_by(|a, b| m[LEVELS_AT + a].total_cmp(&m[LEVELS_AT + b]));
        let hand = (m[HANDS_AT + lead.unwrap()] * REST_HAND as f64).round() as u8;
        if hand > 0 && out.last().is_none_or(|(_, last)| *last != hand) {
            out.push(((b + 1) as f32 * BLOCK as f32 / RATE, hand));
        }
    }
    out
}

// How long turns last on average, once the first few are over.
fn turn_s(played: &Played) -> f32 {
    let t = turns(played);
    let t = &t[3.min(t.len())..];
    assert!(t.len() > 2, "the lead never went round: {t:?}");
    (t[t.len() - 1].0 - t[0].0) / (t.len() - 1) as f32
}

fn deduped(mut x: Vec<u8>) -> Vec<u8> {
    x.dedup();
    x
}

#[test]
fn with_three_hands_or_more_nobody_wins() {
    for n in [3, 4, 7, 12] {
        let mut x: Vec<f64> = (0..n).map(|i| 0.5f64.powi(i)).collect();
        let grow = vec![1.0; n as usize];
        let mut led = vec![0; n as usize];
        let floor = floor_of(0.5);
        for _ in 0..40 * n {
            play(&mut x, &grow, floor, turn_of(0.5) / 8.0);
            let lead = (0..x.len()).max_by(|a, b| x[*a].total_cmp(&x[*b])).unwrap();
            led[lead] += 1;
        }
        let (least, most) = (led.iter().min().unwrap(), led.iter().max().unwrap());
        assert!(
            *least > 0 && *most < 3 * *least,
            "{n} hands, led for {led:?}"
        );
    }
}

#[test]
fn a_turn_is_as_long_as_it_is_said_to_be_however_many_hands() {
    for overlap in [0.0, 0.3, 0.6, 1.0] {
        for n in [3usize, 5, 8] {
            let mut x: Vec<f64> = (0..n).map(|i| 0.5f64.powi(i as i32)).collect();
            let (grow, floor) = (vec![1.0; n], floor_of(overlap));
            let (mut changes, mut last, mut lead) = (Vec::new(), 0, 0);
            for i in 0..60_000 {
                play(&mut x, &grow, floor, 0.02);
                for k in 0..n {
                    if x[k] > x[lead] {
                        lead = k;
                    }
                }
                if lead != last {
                    changes.push(i as f64 * 0.02);
                    last = lead;
                }
            }
            let t = &changes[changes.len() / 2..];
            let long = (t[t.len() - 1] - t[0]) / (t.len() - 1) as f64;
            let off = long / turn_of(overlap) - 1.0;
            assert!(
                off.abs() < 0.16,
                "overlap {overlap}, {n} hands: {off} off what it says"
            );
        }
    }
}

#[test]
fn a_held_chord_plays_itself_upwards_one_note_at_a_time() {
    let played = play_on(&mut plain(&[(TURN, 400.0)]), &held(&CHORD, 100), 6.0);
    let order = deduped(heard_leading(during(&played.left, 1.0, 6.0), &CHORD));
    assert!(order.len() > 8, "the lead hardly moved: {order:?}");
    for pair in order.windows(2) {
        let at = CHORD.iter().position(|k| *k == pair[0]).unwrap();
        assert_eq!(pair[1], CHORD[(at + 1) % 3], "{order:?}");
    }
}

#[test]
fn the_order_is_the_one_asked_for() {
    // Pressed in this order.
    let pressed = [64u8, 57, 61];
    let cases = [
        (0.0, [57, 61, 64]),
        (1.0, [64, 61, 57]),
        (2.0, [64, 57, 61]),
    ];
    for (order, want) in cases {
        let notes: Vec<(f32, [u8; 3])> = pressed
            .iter()
            .enumerate()
            .map(|(i, k)| (i as f32 * 0.01, [ON, *k, 100]))
            .collect();
        let played = play_on(&mut plain(&[(TURN, 200.0), (ORDER, order)]), &notes, 4.0);
        let took: Vec<u8> = turns(&played).iter().skip(3).map(|t| t.1).collect();
        assert!(took.len() > 8, "order {order}: {took:?}");
        for pair in took.windows(2) {
            let at = want.iter().position(|k| *k == pair[0]).unwrap();
            assert_eq!(pair[1], want[(at + 1) % 3], "order {order}: {took:?}");
        }
    }
}

#[test]
fn a_turn_lasts_as_long_as_is_set_whatever_the_chord() {
    for keys in [&CHORD[..], &[50, 57, 61, 64, 69]] {
        for ms in [120.0, 500.0] {
            for overlap in [0.0, 50.0] {
                let settings = [(TURN, ms), (OVERLAP, overlap)];
                let played = play_on(&mut plain(&settings), &held(keys, 100), 8.0);
                let got = turn_s(&played) * 1000.0;
                assert!(
                    (got / ms as f32 - 1.0).abs() < 0.08,
                    "{} keys, {ms} ms at {overlap}% lasted {got}",
                    keys.len()
                );
            }
        }
    }
}

#[test]
fn overlap_is_how_much_of_the_chord_is_heard_at_once() {
    let others = |overlap: f64| {
        let settings = [(TURN, 400.0), (OVERLAP, overlap)];
        let played = play_on(&mut plain(&settings), &held(&CHORD, 100), 8.0);
        let blocks = &played.meters[played.meters.len() / 2..];
        let (mut all, mut lead) = (0.0, 0.0);
        for m in blocks {
            let levels = &m[LEVELS_AT..LEVELS_AT + 3];
            all += levels.iter().sum::<f64>();
            lead += levels.iter().fold(0.0f64, |a, b| a.max(*b));
        }
        all / lead - 1.0
    };
    let (apart, together) = (others(0.0), others(100.0));
    assert!(apart < 0.15, "{apart} of the leader beside it at none");
    assert!(together > 2.5 * apart, "{apart}, then only {together}");
}

#[test]
fn a_harder_key_holds_its_turn_longer_only_as_weight_says() {
    let share = |weight: f64| {
        let notes = [
            (0.0, [ON, 57, 60]),
            (0.0, [ON, 61, 127]),
            (0.0, [ON, 64, 60]),
        ];
        let settings = [(TURN, 200.0), (WEIGHT, weight)];
        let played = play_on(&mut plain(&settings), &notes, 10.0);
        let t = turns(&played);
        let mut led = [0.0f32; 128];
        for pair in t[3..].windows(2) {
            led[pair[0].1 as usize] += pair[1].0 - pair[0].0;
        }
        led[61] / (led[57] + led[61] + led[64])
    };
    let (even, weighed) = (share(0.0), share(50.0));
    assert!((even - 1.0 / 3.0).abs() < 0.03, "{even} with no weight");
    assert!(weighed > 0.4, "{weighed} with it");
}

#[test]
fn a_key_too_soft_to_overthrow_the_one_before_it_stops_the_game() {
    let notes = [
        (0.0, [ON, 57, 127]),
        (0.0, [ON, 61, 10]),
        (0.0, [ON, 64, 100]),
    ];
    let late = |weight: f64| {
        let settings = [(TURN, 150.0), (WEIGHT, weight)];
        let played = play_on(&mut plain(&settings), &notes, 8.0);
        deduped(heard_leading(during(&played.left, 4.0, 8.0), &CHORD))
    };
    assert!(late(0.0).len() > 12, "with no weight it goes round");
    assert_eq!(late(100.0), [57], "with it the hard one is never beaten");
}

#[test]
fn two_notes_take_turns_with_no_silence_between() {
    let played = play_on(
        &mut plain(&[(TURN, 250.0), (OVERLAP, 30.0)]),
        &held(&[57, 64], 100),
        6.0,
    );
    let order = deduped(heard_leading(during(&played.left, 1.0, 6.0), &[57, 64]));
    assert!(order.len() > 12, "{order:?}");
    let pieces: Vec<f32> = during(&played.left, 1.0, 6.0)
        .chunks(2400)
        .map(rms)
        .collect();
    let most = pieces.iter().fold(0.0f32, |a, b| a.max(*b));
    let least = pieces.iter().fold(f32::MAX, |a, b| a.min(*b));
    assert!(least > 0.4 * most, "{least} at the quietest of {most}");
}

#[test]
fn one_note_alone_stands_and_with_a_rest_beside_it_comes_and_goes() {
    let pieces = |rests: f64| {
        let played = play_on(
            &mut plain(&[(TURN, 250.0), (OVERLAP, 0.0), (RESTS, rests)]),
            &held(&[57], 100),
            5.0,
        );
        let levels: Vec<f32> = during(&played.left, 1.0, 5.0)
            .chunks(2400)
            .map(rms)
            .collect();
        let most = levels.iter().fold(0.0f32, |a, b| a.max(*b));
        // A hand swells in and dies away, so a rest is where the note is
        // well down, not where there is nothing at all.
        let quiet = levels.iter().filter(|l| **l < 0.2 * most).count();
        (quiet as f32 / levels.len() as f32, most)
    };
    let ((none, level), (some, _), (more, _)) = (pieces(0.0), pieces(1.0), pieces(3.0));
    assert!(level > 0.01, "it sounds: {level}");
    assert_eq!(none, 0.0, "alone it never drops");
    assert!((0.25..0.6).contains(&some), "silent {some} of the time");
    assert!(more > some + 0.1, "more rests, more silence: {more}");
}

#[test]
fn a_losing_note_drops_as_far_as_losers_says() {
    for db in [-12.0, -24.0] {
        let played = play_on(
            &mut plain(&[(TURN, 800.0), (OVERLAP, 0.0), (LOSERS, db), (TONE, 0.0)]),
            &held(&CHORD, 100),
            8.0,
        );
        let levels: Vec<f32> = during(&played.left, 2.0, 8.0)
            .as_chunks::<4800>()
            .0
            .iter()
            .map(|p| at_hz(p, hz_of(57)))
            .collect();
        let most = levels.iter().fold(0.0f32, |a, b| a.max(*b));
        let least = levels.iter().fold(f32::MAX, |a, b| a.min(*b));
        let got = 20.0 * (least / most).log10();
        assert!((got - db as f32).abs() < 2.0, "{db} asked, {got} got");
    }
}

#[test]
fn a_struck_key_is_heard_before_its_turn_as_strike_says() {
    // The first holds the lead; the third has longest to wait.
    let first = |strike: f64| {
        let settings = [(TURN, 2000.0), (OVERLAP, 0.0), (STRIKE, strike)];
        let notes = [
            (0.0, [ON, 57, 100]),
            (0.5, [ON, 61, 100]),
            (0.5, [ON, 64, 100]),
        ];
        let played = play_on(&mut plain(&settings), &notes, 1.0);
        at_hz(during(&played.left, 0.5, 0.6), hz_of(64))
            / at_hz(during(&played.left, 0.2, 0.4), hz_of(57))
    };
    assert!(first(100.0) > 0.4, "{}", first(100.0));
    assert!(first(0.0) < 0.5 * first(100.0), "{}", first(0.0));
}

#[test]
fn the_first_key_speaks_at_once() {
    let played = play_on(&mut with(&[]), &held(&[57], 100), 1.0);
    let early = rms(during(&played.left, 0.02, 0.06));
    let settled = rms(during(&played.left, 0.5, 1.0));
    assert!(settled > 0.01);
    assert!(early > 0.5 * settled, "{early} early, {settled} later");
}

#[test]
fn overtones_take_turns_inside_one_note() {
    // How much each of the first three overtones moves over the note.
    let moves = |depth: f64| {
        let played = play_on(
            &mut plain(&[(OVERTONES, depth), (roshambo::INNER, 300.0)]),
            &held(&[57], 100),
            6.0,
        );
        [1.0, 2.0, 3.0].map(|k| {
            let l: Vec<f32> = during(&played.left, 1.0, 6.0)
                .as_chunks::<4800>()
                .0
                .iter()
                .map(|p| at_hz(p, k * hz_of(57)))
                .collect();
            let most = l.iter().fold(0.0f32, |a, b| a.max(*b));
            l.iter().fold(f32::MAX, |a, b| a.min(*b)) / most
        })
    };
    for (k, m) in moves(0.0).iter().enumerate() {
        assert!(*m > 0.95, "overtone {}: {m} with none asked", k + 1);
    }
    for (k, m) in moves(100.0).iter().enumerate() {
        assert!(*m < 0.2, "overtone {}: only down to {m}", k + 1);
    }
}

#[test]
fn turns_fall_on_the_beat_when_a_tempo_is_taken() {
    let mut runner = plain(&[(SYNC, 4.0), (OVERLAP, 20.0)]);
    // Struck off the beat, so it has to find it.
    let notes: Vec<(f32, [u8; 3])> = CHORD.iter().map(|k| (0.2, [ON, *k, 100])).collect();
    let played = play_at(&mut runner, &notes, 16.0, Some(130.0));
    let t = turns(&played);
    let late: Vec<f32> = t
        .iter()
        .filter(|t| t.0 > 5.0)
        .map(|t| {
            let beat = t.0 * 130.0 / 60.0;
            (beat - beat.round()).abs()
        })
        .collect();
    assert!((20..=26).contains(&late.len()), "{} turns", late.len());
    for off in &late {
        assert!(*off < 0.06, "{off} of a beat off: {late:?}");
    }
}

#[test]
fn letting_go_takes_a_note_out_of_the_ring_and_fades_it() {
    let mut notes = held(&[57, 61, 64, 69], 100);
    notes.push((2.0, [OFF, 69, 0]));
    let settings = [(TURN, 150.0), (RELEASE, 200.0)];
    let played = play_on(&mut plain(&settings), &notes, 6.0);
    let late: Vec<u8> = turns(&played)
        .iter()
        .filter(|t| t.0 > 2.2)
        .map(|t| t.1)
        .collect();
    assert!(late.len() > 10 && !late.contains(&69), "{late:?}");
    assert!(
        turns(&played).iter().any(|t| t.1 == 69),
        "it had turns before"
    );

    let mut alone = held(&[57], 100);
    alone.push((1.0, [OFF, 57, 0]));
    let played = play_on(&mut plain(&[(RELEASE, 400.0)]), &alone, 2.0);
    let level = |a: f32, b: f32| rms(during(&played.left, a, b));
    let before = level(0.8, 1.0);
    let db = |x: f32| 20.0 * (x / before).log10();
    assert!((db(level(1.18, 1.22)) + 30.0).abs() < 3.0, "half way");
    assert!(level(1.9, 2.0) < 1e-5, "and gone");
}

#[test]
fn letting_go_of_the_leader_leaves_no_hole() {
    let mut runner = plain(&[(TURN, 1000.0), (OVERLAP, 0.0), (RELEASE, 20.0)]);
    let before = play_on(&mut runner, &held(&CHORD, 100), 3.0);
    let lead = turns(&before).last().unwrap().1;
    let after = play_on(&mut runner, &[(0.0, [OFF, lead, 0])], 0.5);
    let was = rms(during(&before.left, 2.7, 3.0));
    let soon = rms(during(&after.left, 0.05, 0.15));
    assert!(soon > 0.5 * was, "{soon} after {was}");
    let next = CHORD[(CHORD.iter().position(|k| *k == lead).unwrap() + 1) % 3];
    assert_eq!(
        turns(&after)[0].1,
        next,
        "and the one it was losing to leads"
    );
}

#[test]
fn the_pedal_keeps_a_note_in_the_game() {
    let mut notes = held(&CHORD, 100);
    notes.insert(0, (0.0, [0xB0, 64, 127]));
    notes.extend(CHORD.iter().map(|k| (0.5, [OFF, *k, 0])));
    notes.push((3.0, [0xB0, 64, 0]));
    let settings = [(TURN, 150.0), (RELEASE, 100.0)];
    let played = play_on(&mut plain(&settings), &notes, 4.0);
    assert!(
        turns(&played).iter().filter(|t| t.0 > 1.0).count() > 8,
        "still going round"
    );
    assert!(rms(during(&played.left, 3.5, 4.0)) < 1e-5, "until it is up");
}

#[test]
fn width_sends_the_chord_across_from_left_to_right() {
    let lean = |width: f64, key: u8| {
        let settings = [(TURN, 200.0), (WIDTH, width)];
        let played = play_on(&mut plain(&settings), &held(&CHORD, 100), 5.0);
        let l = at_hz(during(&played.left, 1.0, 5.0), hz_of(key));
        let r = at_hz(during(&played.right, 1.0, 5.0), hz_of(key));
        (l - r) / (l + r)
    };
    for key in CHORD {
        assert!(lean(0.0, key).abs() < 1e-3, "in the middle with none");
    }
    assert!(lean(100.0, 57) > 0.8, "the first to the left");
    assert!(lean(100.0, 61).abs() < 0.05, "the next between");
    assert!(lean(100.0, 64) < -0.8, "the last to the right");
}

#[test]
fn drift_parts_the_overtones_of_the_two_sides_and_never_the_note() {
    // Summed, two pitches beat: how far down each overtone goes.
    let beat = |cents: f64, overtone: f32| {
        let settings = [(DRIFT, cents), (TONE, 80.0)];
        let played = play_on(&mut plain(&settings), &held(&[69], 100), 5.0);
        let sum: Vec<f32> = played
            .left
            .iter()
            .zip(&played.right)
            .map(|(l, r)| l + r)
            .collect();
        let l: Vec<f32> = during(&sum, 0.5, 5.0)
            .as_chunks::<2400>()
            .0
            .iter()
            .map(|p| at_hz(p, overtone * hz_of(69)))
            .collect();
        let most = l.iter().fold(0.0f32, |a, b| a.max(*b));
        l.iter().fold(f32::MAX, |a, b| a.min(*b)) / most
    };
    assert!(beat(0.0, 3.0) > 0.95, "{}", beat(0.0, 3.0));
    assert!(beat(10.0, 3.0) < 0.3, "{}", beat(10.0, 3.0));
    assert!(beat(10.0, 1.0) > 0.95, "{}", beat(10.0, 1.0));
}

#[test]
fn nothing_it_adds_lies_over_the_top_of_hearing_or_folds_back() {
    // C8, whose fifth overtone is over 20 kHz.
    let settings = [(TONE, 100.0), (DRIFT, 0.0), (OVERTONES, 0.0)];
    let played = play_on(&mut with(&settings), &held(&[108], 127), 2.0);
    let x = during(&played.left, 1.0, 2.0);
    let all = rms(x);
    let hz = hz_of(108);
    let known: f32 = (1..=4)
        .map(|k| at_hz(x, k as f32 * hz).powi(2) / 2.0)
        .sum::<f32>()
        .sqrt();
    assert!(all > 0.005);
    assert!((known / all - 1.0).abs() < 0.01, "{known} of {all}");
}

#[test]
fn no_turn_or_key_clicks() {
    // A pure low note: any step between samples stands far over it.
    let mut notes = held(&[45, 52, 57], 110);
    for i in 0..8 {
        let at = 1.0 + i as f32 * 0.37;
        notes.push((at, [ON, 60 + i, 100]));
        notes.push((at + 0.2, [OFF, 60 + i, 0]));
    }
    let settings = [(TURN, 80.0), (TONE, 0.0), (RELEASE, 30.0), (OVERLAP, 0.0)];
    let out = play_on(&mut plain(&settings), &notes, 5.0).left;
    let peak = out.iter().fold(0.0f32, |m, s| m.max(s.abs()));
    // The second difference of a sum of sines is small; a click's is not.
    let worst = out
        .windows(3)
        .map(|w| (w[0] - 2.0 * w[1] + w[2]).abs())
        .fold(0.0f32, f32::max);
    assert!(peak > 0.02);
    assert!(worst < 0.03 * peak, "{worst} against {peak}");
}

#[test]
fn more_keys_than_there_are_voices_go_on_sounding() {
    let keys: Vec<u8> = (40..70).collect();
    let played = play_on(&mut with(&[(TURN, 100.0)]), &held(&keys, 100), 3.0);
    let peak = played.left.iter().fold(0.0f32, |m, s| m.max(s.abs()));
    assert!(rms(during(&played.left, 2.0, 3.0)) > 0.005);
    assert!(peak < 1.0, "thirty keys at once reach {peak}");
}

#[test]
fn output_is_the_level_after_everything() {
    let level = |db: f64| {
        let played = play_on(&mut plain(&[(OUTPUT, db)]), &held(&[57], 100), 1.0);
        rms(during(&played.left, 0.5, 1.0))
    };
    assert!((level(-6.0) / level(0.0) - 0.501).abs() < 0.01);
}

// The page reads the meters as these say: `ui/ring.js` and its test
// have the same numbers.
#[test]
fn the_meters_name_the_hands_in_their_order() {
    let notes = held(&[64, 57], 100);
    let played = play_on(&mut plain(&[(RESTS, 1.0)]), &notes, 0.5);
    let m = played.meters.last().unwrap();
    let hands: Vec<f64> = (0..SHOWN).map(|i| m[HANDS_AT + i] * 129.0).collect();
    for (got, want) in hands.iter().zip([57.0, 64.0, 129.0, 0.0]) {
        assert!((got - want).abs() < 1e-9, "{hands:?}");
    }
    assert!(m[LEVELS_AT..LEVELS_AT + 3].iter().any(|l| *l > 0.2));
    assert!(m[LEVELS_AT + 3..].iter().all(|l| *l == 0.0));
}
