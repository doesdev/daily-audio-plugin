//! What Out Wide promises: written before the code that keeps each
//! promise. Most of these play a bar of hits over and over, the same
//! on both sides, with one moment in one bar that is not as it
//! usually is, and look at what comes out on the sides: only that
//! moment should go out wide.

use kit::{Desk, Keep, Plugin, Runner, Shared, Spec, Transport};
use kit_test::signals;
use out_wide::{
    CLOSE, COLUMNS, FILLS, KEY, LISTEN, MARGIN, MATCH, MIX, OUTPUT, OutWide, SIDES_BY,
    SIDES_FURTHER, STRAYS, USUAL, closed_by, picture_json, stray_share, width_for,
};
use std::f32::consts::TAU;
use std::sync::Arc;

const RATE: f32 = 48_000.0;
// At 120 beats a minute: a beat and a bar of four.
const BEAT: usize = 24_000;
const BAR: usize = BEAT * 4;
const BLOCK: usize = 256;

fn with(settings: &[(usize, f64)]) -> Runner<OutWide> {
    let mut runner = Runner::<OutWide>::new(RATE, BLOCK);
    for &(index, value) in settings {
        runner.params[index] = OutWide::PARAMS[index].normalized(value);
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
    runner: &mut Runner<OutWide>,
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

// One sound on both sides, through it: the middle and the sides of
// what came out, put back as early as the plugin says it is late.
fn halves(runner: &mut Runner<OutWide>, input: &[f32]) -> [Vec<f32>; 2] {
    let [left, right] = play_at(runner, [input, input], &[], song);
    let late = runner.latency() as usize;
    let half = |sign: f32| -> Vec<f32> {
        let mut x: Vec<f32> = left
            .iter()
            .zip(&right)
            .map(|(l, r)| (l + sign * r) * 0.5)
            .skip(late)
            .collect();
        x.resize(input.len(), 0.0);
        x
    };
    [half(1.0), half(-1.0)]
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

fn peak(x: &[f32]) -> f32 {
    20.0 * x.iter().fold(1e-9f32, |m, s| m.max(s.abs())).log10()
}

fn rms(x: &[f32]) -> f32 {
    let power = x.iter().map(|s| s * s).sum::<f32>() / x.len() as f32;
    10.0 * (power + 1e-30).log10()
}

// How loud the sides are against the middle over the 100 ms from
// `at`, in dB. By power and not by peak: the sides are the middle
// spread over a few milliseconds, which is as loud but less peaked.
fn wide_at([mid, side]: &[Vec<f32>; 2], at: usize) -> f32 {
    let span = at..at + 4_800;
    rms(&side[span.clone()]) - rms(&mid[span])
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

// What a width of `percent` puts on the sides against the middle, in
// dB: the made sides are as loud as the middle times the width.
fn sides_db(percent: f32) -> f32 {
    20.0 * (percent / 100.0).log10()
}

// ---- What it opens

#[test]
fn a_groove_played_as_it_always_is_stays_in_the_middle() {
    let [_, side] = halves(&mut with(&[]), &groove(8, |_, _| 0.0));
    assert!(peak(&side) < -80.0, "sides at {} dB", peak(&side));
}

#[test]
fn a_fill_where_there_is_usually_none_goes_out_wide() {
    let (input, at) = with_a_fill(-12.0);
    let out = halves(&mut with(&[(STRAYS, 80.0)]), &input);
    near(wide_at(&out, at), sides_db(80.0), 1.5, "the fill");
    // And nothing else in the eight bars was opened.
    // It opens a little ahead of the fill, as the habit knows of a
    // hit as early as Slack lets one land, so the attack is wide too.
    let before: Vec<f32> = out[1][..at - 1_200].to_vec();
    assert!(peak(&before) < -80.0, "before it: {}", peak(&before));
}

#[test]
fn it_closes_back_over_close() {
    let (input, at) = with_a_fill(-12.0);
    let after = |close: f64| {
        let out = halves(&mut with(&[(CLOSE, close)]), &input);
        // The next hit, a quarter of a second on, as wide as it is
        // still kept.
        wide_at(&out, at + BEAT / 2)
    };
    let (quick, slow) = (after(50.0), after(2_000.0));
    assert!(quick < -40.0, "a quick Close has shut: {quick}");
    assert!(slow > -6.0, "a slow one is still open: {slow}");
}

#[test]
fn the_first_time_round_nothing_opens_since_nothing_is_usual_yet() {
    let [_, side] = halves(&mut with(&[]), &groove(1, |_, _| 0.0));
    assert!(peak(&side) < -80.0, "sides at {} dB", peak(&side));
}

#[test]
fn an_accent_past_its_margin_opens_and_one_within_it_does_not() {
    let wide = |margin: f64| {
        let (input, at) = with_an_accent(10.0);
        wide_at(&halves(&mut with(&[(MARGIN, margin)]), &input), at)
    };
    near(wide(2.0), sides_db(80.0), 1.5, "past it");
    assert!(wide(14.0) < -60.0, "within it: {}", wide(14.0));
}

#[test]
fn with_fills_at_nought_only_accents_open() {
    let (input, at) = with_a_fill(-12.0);
    let out = halves(&mut with(&[(FILLS, 0.0)]), &input);
    assert!(wide_at(&out, at) < -60.0, "{}", wide_at(&out, at));
    let (input, at) = with_an_accent(6.0);
    let out = halves(&mut with(&[(FILLS, 0.0), (MARGIN, 0.0)]), &input);
    near(wide_at(&out, at), sides_db(80.0), 1.5, "the accent");
}

#[test]
fn usual_is_how_wide_the_groove_is() {
    let out = halves(&mut with(&[(USUAL, 50.0)]), &groove(8, |_, _| 0.0));
    near(
        wide_at(&out, 6 * BAR + BEAT / 2),
        sides_db(50.0),
        1.5,
        "a beat",
    );
}

#[test]
fn made_by_pitch_a_wide_hit_is_still_one_hit() {
    // A click with only a top to it, put as wide as it goes: how much
    // of its sides is out within 3 ms of it.
    assert_eq!(OutWide::PARAMS[SIDES_BY].default, 0.0);
    let mut input = vec![0.0; 2 * BAR];
    let at = BAR + BEAT / 2;
    (input[at], input[at + 1]) = (0.5, -0.5);
    let soon = |[way, further]: [f64; 2]| {
        let settings = [(USUAL, 100.0), (SIDES_BY, way), (SIDES_FURTHER, further)];
        let [_, side] = halves(&mut with(&settings), &input);
        let power = |x: &[f32]| x.iter().map(|s| s * s).sum::<f32>();
        power(&side[at..at + 144]) / power(&side[at..at + BEAT])
    };
    let [smeared, parted, turned] = [[0.0, 0.0], [1.0, 0.0], [0.0, 1.0]].map(soon);
    assert!(parted > 0.95, "by pitch: {parted}");
    assert!(turned > 0.95, "a quarter turn: {turned}");
    assert!(smeared < 0.2, "smeared: {smeared}");
}

#[test]
fn while_the_song_is_stopped_nothing_opens() {
    let (input, _) = with_a_fill(-12.0);
    let [left, right] = play_at(&mut with(&[]), [&input, &input], &[], |b| Transport {
        playing: false,
        ..song(b)
    });
    let side: Vec<f32> = left.iter().zip(&right).map(|(l, r)| l - r).collect();
    assert!(peak(&side) < -80.0, "{}", peak(&side));
}

// ---- What it keeps

#[test]
fn what_is_heard_in_mono_is_the_sound_as_it_came_in() {
    let (input, _) = with_a_fill(-6.0);
    for (way, further) in [(0.0, 0.0), (1.0, 0.0), (2.0, 0.0), (0.0, 2.0)] {
        let settings = [
            (STRAYS, 100.0),
            (USUAL, 40.0),
            (SIDES_BY, way),
            (SIDES_FURTHER, further),
        ];
        let [mid, side] = halves(&mut with(&settings), &input);
        let off: Vec<f32> = mid.iter().zip(&input).map(|(m, i)| m - i).collect();
        assert!(
            peak(&off) < -90.0,
            "{way} {further}: mono moved by {} dB",
            peak(&off)
        );
        assert!(peak(&side) > -20.0, "{way} {further}: it did not widen");
    }
}

#[test]
fn it_is_as_late_as_it_tells_the_host() {
    // At Usual 0 and no stray the sound comes out as it went in, and
    // exactly the latency later.
    let input = groove(2, |_, _| 0.0);
    let [left, _] = play_at(&mut with(&[]), [&input, &input], &[], song);
    let late = with(&[]).latency() as usize;
    assert!(late > 0, "the habit answers late");
    let off: Vec<f32> = left[late..]
        .iter()
        .zip(&input)
        .map(|(o, i)| o - i)
        .collect();
    assert!(peak(&off) < -100.0, "{}", peak(&off));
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
        let mut runner = with(&[(KEY, keyed)]);
        let [left, right] = play_at(&mut runner, [&tone, &tone], key, song);
        let late = runner.latency() as usize;
        let side: Vec<f32> = left
            .iter()
            .zip(&right)
            .map(|(l, r)| (l - r) * 0.5)
            .collect();
        (peak(&side[at + late..at + late + 4_800]), peak(&side))
    };
    let (opened, _) = of(1.0, &key);
    assert!(opened > -30.0, "the tone where the fill was: {opened}");
    let (_, unheard) = of(0.0, &key);
    assert!(unheard < -80.0, "with the switch off: {unheard}");
    let (_, unrouted) = of(1.0, &[]);
    assert!(unrouted < -80.0, "with nothing routed: {unrouted}");
}

// ---- The kit's own

#[test]
fn dry_is_the_sound_itself() {
    let (input, _) = with_a_fill(-12.0);
    let [mid, side] = halves(&mut with(&[(MIX, 0.0), (USUAL, 100.0)]), &input);
    let off: Vec<f32> = mid.iter().zip(&input).map(|(m, i)| m - i).collect();
    assert!(peak(&off) < -100.0, "{}", peak(&off));
    assert!(peak(&side) < -100.0, "{}", peak(&side));
}

#[test]
fn the_sides_can_be_heard_alone() {
    let (input, at) = with_a_fill(-12.0);
    let [mid, side] = halves(&mut with(&[(LISTEN, 2.0)]), &input);
    assert!(peak(&mid) < -80.0, "the middle is gone: {}", peak(&mid));
    assert!(
        peak(&side[at..at + 1_920]) > -20.0,
        "the fill's sides are there"
    );
}

// Noise at `bed` with a burst in a new place every bar, each opened
// out: how loud the last two bars go out, against how they came in.
fn opened_over(matched: f64, output: f64) -> f32 {
    let mut noise = signals::noise(5);
    let mut input: Vec<f32> = (0..BAR * 8).map(|_| noise() * 0.1).collect();
    for bar in 2..8 {
        hit(&mut input, bar * BAR + bar * BEAT / 3, -3.0);
    }
    let last = |x: &[f32], y: &[f32]| {
        signals::loudness(RATE, [&x[BAR * 6..BAR * 8], &y[BAR * 6..BAR * 8]])
    };
    let settings = [
        (MATCH, matched),
        (OUTPUT, output),
        (USUAL, 100.0),
        (STRAYS, 100.0),
    ];
    let [left, right] = play_at(&mut with(&settings), [&input, &input], &[], song);
    last(&left, &right) / last(&input, &input)
}

#[test]
fn matched_it_goes_out_as_loud_as_it_came_in() {
    let of = opened_over;
    assert!(
        (of(0.0, 0.0) - 1.0).abs() > 0.1,
        "wide, it is louder: {}",
        of(0.0, 0.0)
    );
    assert!((of(1.0, 0.0) - 1.0).abs() < 0.1, "{}", of(1.0, 0.0));
    assert!((of(1.0, -6.0) - 0.501).abs() < 0.05, "Output is after it");
}

// The page works these out too: ui/test.js has the same numbers.
#[test]
fn the_widths_are_what_the_page_draws() {
    for (stray, margin, want) in [
        (3.0, 4.0, 0.0),
        (7.0, 4.0, 0.5),
        (10.0, 4.0, 1.0),
        (5.0, 4.0, 0.0740741),
    ] {
        near(stray_share(stray, margin), want, 1e-4, "the share");
    }
    near(width_for(0.0, 80.0, 10.0, 4.0), 0.8, 1e-4, "all the way");
    near(width_for(20.0, 80.0, 7.0, 4.0), 0.5, 1e-4, "half way");
    near(width_for(30.0, 90.0, 0.0, 4.0), 0.3, 1e-4, "usual");
    near(closed_by(300.0, 300.0), 0.950213, 1e-4, "Close itself");
    near(closed_by(0.0, 300.0), 0.0, 1e-6, "at once");
}

// An instance as a host has one, with its side.
fn whole() -> (Arc<Shared>, Desk, Runner<OutWide>) {
    let shared = Arc::new(Shared::new(&Spec::of::<OutWide>()));
    let keep = Arc::new(Keep::of::<OutWide>());
    let desk = Desk::of::<OutWide>(&shared, &keep).expect("it has a side");
    let mut runner = with(&[]);
    runner.keep(keep);
    runner.send_back_to(desk.back().expect("and a ring"));
    (shared, desk, runner)
}

#[test]
fn the_page_is_told_the_round_and_where_it_opened() {
    let (shared, desk, mut runner) = whole();
    let page = shared.scope().side().expect("the editor's way in");
    let (input, at) = with_a_fill(-12.0);
    let mut played = at + 12_000;
    halves(&mut runner, &input[..played]);
    // The fill's column, three quarters round, was put out wide. The
    // side keeps the latest picture it has read, and may not have read
    // the last ones yet when it is first asked, so the song plays on a
    // little (in silence, the fill's column still kept) and it is asked
    // again until one with the fill has come.
    let column = COLUMNS * 3 / 4;
    let widest = |said: &str| {
        let value: serde_json::Value = serde_json::from_str(said).unwrap();
        (column - 1..column + 3)
            .map(|k| value["columns"][k][2].as_f64().unwrap())
            .fold(0.0, f64::max)
    };
    let until = std::time::Instant::now() + std::time::Duration::from_secs(5);
    let said = loop {
        page.hear("{}");
        if let Some(said) = page.said().filter(|said| widest(said) > 0.7) {
            break said;
        }
        assert!(std::time::Instant::now() < until, "no picture of the fill");
        // No further than a beat on, well before the round comes back
        // to the fill's place and puts its column back in the middle.
        if played < at + 2 * BEAT {
            let from = played as f64 / BEAT as f64;
            let quiet = vec![0.0; BLOCK * 4];
            play_at(&mut runner, [&quiet, &quiet], &[], |b| song(from + b));
            played += quiet.len();
        }
        std::thread::sleep(std::time::Duration::from_millis(2));
    };
    assert!(said.contains("\"beats\":4"), "{said}");
    assert!(said.contains("\"stopped\":false"), "{said}");
    assert_eq!(said.matches('[').count(), COLUMNS + 1, "{said}");
    // And the groove's own columns stayed in the middle.
    let value: serde_json::Value = serde_json::from_str(&said).unwrap();
    let beat = value["columns"][COLUMNS / 8][2].as_f64().unwrap();
    assert!(beat < 0.01, "the first beat: {beat}");
    drop(desk);
}

#[test]
fn a_message_that_is_no_picture_is_no_picture() {
    assert_eq!(picture_json(&[]), None);
    assert_eq!(picture_json(&[1; 10]), None);
}
