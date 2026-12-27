//! What Kit Meters promises: that it changes nothing, and that what
//! it shows is the kit's loudness meter. Written before the code
//! that keeps each promise.

use kit::{Desk, Keep, Param, Plugin, Runner, Shared, Spec, Transport};
use kit_meters::{
    HIGHEST, INTEGRATED, KitMeters, LEAST, LOUDEST, LOWEST, MOMENTARY, MOST, PLR, QUIETEST, RANGE,
    RESTART, SHORT, TOP_MOMENTARY, TOP_SHORT, TRUE_PEAK, WIDEST,
};
use kit_test::signals;
use std::sync::Arc;

const RATE: f32 = 48_000.0;

fn with(settings: &[(usize, f64)]) -> Runner<KitMeters> {
    let mut runner = Runner::<KitMeters>::new(RATE, 256);
    for &(index, plain) in settings {
        let p: &Param = &KitMeters::PARAMS[index];
        runner.params[index] = p.normalized(plain);
    }
    runner
}

// A 1 kHz tone on both sides at `db` against full scale.
fn tone(seconds: f32, db: f32) -> Vec<Vec<f32>> {
    let one = signals::sine(RATE, seconds, 1000.0, 10f32.powf(db / 20.0));
    vec![one.clone(), one]
}

// A loudness meter's reading, back from the share it was sent as.
fn lufs(runner: &Runner<KitMeters>, meter: usize) -> f32 {
    QUIETEST + runner.meters()[meter] as f32 * (LOUDEST - QUIETEST)
}

// The sound put through with the host's transport playing or stopped
// throughout.
fn played(runner: &mut Runner<KitMeters>, input: &[Vec<f32>], playing: bool) {
    let mut start = 0;
    while start < input[0].len() {
        let n = (input[0].len() - start).min(256);
        let at = start;
        runner.run(
            n,
            Transport {
                playing,
                ..Transport::default()
            },
            |ch, s, into| into.copy_from_slice(&input[ch][at + s..at + s + into.len()]),
            |_, _, _| {},
            |_| {},
        );
        start += n;
    }
}

// Every figure that is counted, and not only the one of the moment.
const COUNTED: [usize; 6] = [INTEGRATED, RANGE, TRUE_PEAK, TOP_MOMENTARY, TOP_SHORT, PLR];

fn counted(runner: &Runner<KitMeters>) -> Vec<f64> {
    COUNTED.map(|meter| runner.meters()[meter]).to_vec()
}

#[test]
fn the_sound_goes_out_as_it_came_in_to_the_bit() {
    let left = signals::sung(RATE);
    let right: Vec<f32> = signals::white(RATE, left.len() as f32 / RATE)[..left.len()].to_vec();
    let mut runner = with(&[]);
    let out = runner.render(&[left.clone(), right.clone()], left.len(), 256);
    assert!(
        out[0]
            .iter()
            .zip(&left)
            .all(|(a, b)| a.to_bits() == b.to_bits())
    );
    assert!(
        out[1]
            .iter()
            .zip(&right)
            .all(|(a, b)| a.to_bits() == b.to_bits())
    );
    assert_eq!(runner.latency(), 0);
}

#[test]
fn a_tone_reads_its_own_level_on_all_three() {
    // The EBU's first test: a 1 kHz tone at -23 reads -23.0 LUFS.
    let input = tone(20.0, -23.0);
    let mut runner = with(&[]);
    runner.render(&input, input[0].len(), 256);
    for (name, meter) in [
        ("momentary", MOMENTARY),
        ("short term", SHORT),
        ("integrated", INTEGRATED),
    ] {
        let got = lufs(&runner, meter);
        assert!((got + 23.0).abs() < 0.1, "{name} read {got}");
    }
    // One level throughout is no range, and a tone at -23 peaks there.
    assert!(runner.meters()[RANGE] as f32 * WIDEST < 0.3);
    let peak = LOWEST + runner.meters()[TRUE_PEAK] as f32 * (HIGHEST - LOWEST);
    assert!((peak + 23.0).abs() < 0.2, "true peak read {peak}");
}

#[test]
fn integrated_remembers_and_the_others_move_on() {
    // Loud for twenty seconds, then quiet for ten: momentary and short
    // term read the quiet, integrated still mostly the loud, and the
    // range is how far it moved.
    let (loud, quiet) = (tone(20.0, -14.0), tone(10.0, -30.0));
    let mut runner = with(&[]);
    runner.render(&loud, loud[0].len(), 256);
    runner.render(&quiet, quiet[0].len(), 256);
    assert!((lufs(&runner, MOMENTARY) + 30.0).abs() < 0.2);
    assert!((lufs(&runner, SHORT) + 30.0).abs() < 0.2);
    let integrated = lufs(&runner, INTEGRATED);
    assert!(
        (-16.5..-14.0).contains(&integrated),
        "integrated read {integrated}"
    );
    let range = runner.meters()[RANGE] as f32 * WIDEST;
    assert!((range - 16.0).abs() < 1.5, "a range of {range}");
}

#[test]
fn restart_flipped_either_way_starts_the_count_again() {
    let (loud, quiet) = (tone(10.0, -10.0), tone(10.0, -30.0));
    for (first, then) in [(0.0, 1.0), (1.0, 0.0)] {
        let mut runner = with(&[(RESTART, first)]);
        runner.render(&loud, loud[0].len(), 256);
        assert!((lufs(&runner, INTEGRATED) + 10.0).abs() < 0.2);
        runner.params[RESTART] = then;
        runner.render(&quiet, quiet[0].len(), 256);
        let got = lufs(&runner, INTEGRATED);
        assert!(
            (got + 30.0).abs() < 0.2,
            "after a restart integrated read {got}"
        );
    }
}

#[test]
fn silence_reads_nothing() {
    let mut runner = with(&[]);
    let silence = vec![vec![0.0; 48_000]; 2];
    runner.render(&silence, 48_000, 256);
    for meter in [
        MOMENTARY,
        SHORT,
        INTEGRATED,
        RANGE,
        TRUE_PEAK,
        TOP_MOMENTARY,
        TOP_SHORT,
        PLR,
    ] {
        assert_eq!(runner.meters()[meter], 0.0);
    }
}

#[test]
fn the_count_starts_again_when_the_song_does_and_is_kept_when_it_stops() {
    let (loud, quiet, silence) = (tone(10.0, -10.0), tone(10.0, -30.0), tone(2.0, -200.0));
    let mut runner = with(&[]);
    played(&mut runner, &loud, true);
    assert!((lufs(&runner, INTEGRATED) + 10.0).abs() < 0.2);
    // Stopping counts nothing again: it reads as it would had the song
    // played on into the same silence.
    let mut on = with(&[]);
    played(&mut on, &loud, true);
    played(&mut on, &silence, true);
    played(&mut runner, &silence, false);
    assert_eq!(counted(&runner), counted(&on), "kept once stopped");
    // Played again, it is the second pass alone.
    let mut fresh = with(&[]);
    played(&mut fresh, &quiet, true);
    played(&mut runner, &quiet, true);
    assert!((lufs(&runner, INTEGRATED) + 30.0).abs() < 0.2);
    assert_eq!(counted(&runner), counted(&fresh), "from the second start");
}

#[test]
fn a_host_that_resets_as_it_stops_leaves_the_count_to_be_read() {
    let (loud, quiet) = (tone(10.0, -10.0), tone(10.0, -30.0));
    let mut runner = with(&[]);
    played(&mut runner, &loud, true);
    let read = counted(&runner);
    // A host may stop a plugin with no block to say so, and ask it for
    // one before the song goes on.
    runner.reset();
    played(&mut runner, &tone(0.01, -200.0), false);
    let kept = lufs(&runner, INTEGRATED);
    assert!((kept + 10.0).abs() < 0.2, "integrated read {kept}");
    assert_eq!(counted(&runner)[2], read[2], "the true peak");
    // And with no block at all while stopped, the next start still
    // begins the count.
    runner.reset();
    played(&mut runner, &loud, true);
    runner.reset();
    played(&mut runner, &quiet, true);
    let got = lufs(&runner, INTEGRATED);
    assert!((got + 30.0).abs() < 0.2, "integrated read {got}");
}

#[test]
fn the_highest_are_kept_since_the_start() {
    // Four seconds at -20, one at -10, then six at -30.
    let mut runner = with(&[]);
    for (seconds, db) in [(4.0, -20.0), (1.0, -10.0), (6.0, -30.0)] {
        let part = tone(seconds, db);
        runner.render(&part, part[0].len(), 256);
    }
    assert!((lufs(&runner, MOMENTARY) + 30.0).abs() < 0.2);
    assert!((lufs(&runner, SHORT) + 30.0).abs() < 0.2);
    // 400 ms fit within the second at -10; three seconds hold that one
    // and two at -20, which is -14.0.
    let (moment, short) = (lufs(&runner, TOP_MOMENTARY), lufs(&runner, TOP_SHORT));
    assert!((moment + 10.0).abs() < 0.2, "highest momentary {moment}");
    let want = 10.0 * ((0.1f32 + 2.0 * 0.01) / 3.0).log10();
    assert!((short - want).abs() < 0.2, "highest short term {short}");
}

#[test]
fn a_highest_is_of_a_whole_stretch_and_the_same_at_any_block() {
    // A tenth of a second loud and then quiet: over the first tenth
    // alone it is far over what any 400 ms of it is.
    let mut input = tone(0.1, -6.0);
    for (ch, rest) in tone(3.9, -40.0).into_iter().enumerate() {
        input[ch].extend(rest);
    }
    let read = |block: usize| {
        let mut runner = Runner::<KitMeters>::new(RATE, 8192);
        // Under three seconds there is no whole stretch of them yet.
        let early: Vec<Vec<f32>> = input.iter().map(|x| x[..96_000].to_vec()).collect();
        runner.render(&early, 96_000, block);
        assert_eq!(runner.meters()[TOP_SHORT], 0.0);
        let late: Vec<Vec<f32>> = input.iter().map(|x| x[96_000..].to_vec()).collect();
        runner.render(&late, late[0].len(), block);
        (lufs(&runner, TOP_MOMENTARY), lufs(&runner, TOP_SHORT))
    };
    let (moment, short) = read(64);
    // A quarter of 400 ms is 6 dB down, and a thirtieth of 3 s is 14.8.
    assert!((moment + 12.0).abs() < 0.3, "highest momentary {moment}");
    assert!((short + 20.8).abs() < 0.3, "highest short term {short}");
    for block in [1000, 8192] {
        assert_eq!(read(block), (moment, short), "in blocks of {block}");
    }
}

#[test]
fn plr_is_the_true_peak_less_the_integrated_loudness() {
    // A tone on both sides peaks at its own loudness. On one side
    // alone it is 3 LU quieter with the same peak.
    let both = tone(5.0, -12.0);
    let one = vec![both[0].clone(), vec![0.0; both[0].len()]];
    for (input, want) in [(both, 0.0), (one, 3.0)] {
        let mut runner = with(&[]);
        runner.render(&input, input[0].len(), 256);
        let got = LEAST + runner.meters()[PLR] as f32 * (MOST - LEAST);
        assert!((got - want).abs() < 0.2, "{got}, not {want}");
    }
}

// What an editor opened now would be told of how the loudness went.
fn told_whole(desk: &Desk) -> String {
    desk.reach().hear(r#"{"have":[0,0,0]}"#);
    desk.reach().said().expect("it answers")
}

fn seconds_of(told: &str) -> f32 {
    let (_, rest) = told.split_once(r#""seconds":"#).expect("it says how long");
    rest.split_once(',').unwrap().0.parse().unwrap()
}

#[test]
fn an_editor_opened_when_the_song_is_over_is_told_how_all_of_it_went() {
    let shared = Arc::new(Shared::new(&Spec::of::<KitMeters>()));
    let keep = Arc::new(Keep::of::<KitMeters>());
    let desk = Desk::of::<KitMeters>(&shared, &keep).expect("it has a side");
    let mut runner = Runner::<KitMeters>::joined(RATE, 256, desk.common().as_ref());
    let quiet = tone(6.0, -30.0);
    let loud = tone(6.0, -12.0);
    // Twelve seconds with no editor to hear of them.
    played(&mut runner, &quiet, true);
    played(&mut runner, &loud, true);
    let told = told_whole(&desk);
    assert!((seconds_of(&told) - 12.0).abs() < 0.11, "{told}");
    assert!(told.contains("[-30.0,-30.0,-30.0],"), "{told}");
    assert!(told.contains("[-12.0,-12.0,-12.0],"), "{told}");
    // Stopped, silence is no part of the song, and what there was stays.
    played(&mut runner, &vec![vec![0.0; 48_000 * 5]; 2], false);
    let after = seconds_of(&told_whole(&desk));
    assert!(after < 12.6, "{after}");
    // Nor is it gone when the host makes the plugin again, as some do at
    // every stop.
    let mut runner = Runner::<KitMeters>::joined(RATE, 256, desk.common().as_ref());
    played(&mut runner, &vec![vec![0.0; 48_000]; 2], false);
    assert_eq!(seconds_of(&told_whole(&desk)), after);
    // And from the start again it is a new count.
    played(&mut runner, &quiet, true);
    let again = told_whole(&desk);
    assert!((seconds_of(&again) - 6.0).abs() < 0.11, "{again}");
    assert!(!again.contains("[-12.0"), "{again}");
}
