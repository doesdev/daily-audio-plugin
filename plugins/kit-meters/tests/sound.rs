//! What Kit Meters promises: that it changes nothing, and that what
//! it shows is the kit's loudness meter. Written before the code
//! that keeps each promise.

use kit::{Param, Plugin, Runner};
use kit_meters::{
    HIGHEST, INTEGRATED, KitMeters, LOUDEST, LOWEST, MOMENTARY, QUIETEST, RANGE, RESTART, SHORT,
    TRUE_PEAK, WIDEST,
};
use kit_test::signals;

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
    for meter in [MOMENTARY, SHORT, INTEGRATED, RANGE, TRUE_PEAK] {
        assert_eq!(runner.meters()[meter], 0.0);
    }
}
