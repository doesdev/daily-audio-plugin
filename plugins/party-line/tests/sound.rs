//! What Party Line itself promises: a console's input stage, with its
//! pad, and three bands that all meet at one point. Written before the
//! code that keeps each promise.

use kit::{Param, Plugin, Runner};
use kit_dsp::arms_at;
use kit_test::signals;
use party_line::values::{self, FULL_SCALE_VOLTS, PITCHES, RAIL_VOLTS, arm, node};
use party_line::{
    AMP_IN, AMP_OUT, BAND, DRIVE, FULL, GAIN_IN, HZ, IRON, IRON_DRIVE, MIX, OUTPUT, PAD, PartyLine,
    SIZE, SOURCE,
};

const RATE: f32 = 48_000.0;
const MIC: f64 = 1.0;

fn with(settings: &[(usize, f64)]) -> Runner<PartyLine> {
    let mut runner = Runner::<PartyLine>::new(RATE, 256);
    for &(index, plain) in settings {
        let p: &Param = &PartyLine::PARAMS[index];
        runner.params[index] = p.normalized(plain);
    }
    runner.settle();
    runner
}

fn both(runner: &mut Runner<PartyLine>, input: &[f32]) -> Vec<f32> {
    let sides = [input.to_vec(), input.to_vec()];
    runner.render(&sides, input.len(), 256).remove(0)
}

fn db(ratio: f64) -> f64 {
    20.0 * ratio.max(1e-12).log10()
}

// Every band's gain and which of its pitches it is at, with the coils
// pushed by nothing.
fn bands(set: [(f64, usize); 3]) -> Vec<(usize, f64)> {
    let mut all = vec![(DRIVE, 0.0), (IRON, 0.0)];
    for (n, (gain, at)) in set.into_iter().enumerate() {
        all.extend([(BAND + n * 2, gain), (BAND + n * 2 + HZ, at as f64)]);
    }
    all
}

fn flat() -> Vec<(usize, f64)> {
    bands([(0.0, 1), (0.0, 2), (0.0, 1)])
}

fn and(mut all: Vec<(usize, f64)>, more: &[(usize, f64)]) -> Vec<(usize, f64)> {
    all.extend_from_slice(more);
    all
}

// How loud a tone at `hz` comes out at its pitch and at each multiple of
// it to the fifth, over how loud it went in, in dB, and how far round it
// comes back, in degrees.
fn tone(settings: &[(usize, f64)], hz: f64, level: f64) -> ([f64; 5], f64) {
    let mut runner = with(settings);
    let n = RATE as usize / 2;
    let turn = |i: f64| std::f64::consts::TAU * hz * i / RATE as f64;
    let sound: Vec<f32> = (0..3 * n)
        .map(|i| (level * turn(i as f64).sin()) as f32)
        .collect();
    let out = both(&mut runner, &sound);
    let late = runner.latency() as f64;
    let (mut sums, mut weighed) = ([[0.0f64; 2]; 5], 0.0);
    for (i, y) in out.iter().enumerate().skip(2 * n) {
        let eased = (std::f64::consts::PI * (i - 2 * n) as f64 / n as f64)
            .sin()
            .powi(6);
        weighed += eased;
        for (by, sum) in (1..).zip(sums.iter_mut()) {
            let at = turn(i as f64 - late) * by as f64;
            sum[0] += eased * *y as f64 * at.sin();
            sum[1] += eased * *y as f64 * at.cos();
        }
    }
    let round = sums[0][1].atan2(sums[0][0]).to_degrees();
    (
        sums.map(|[s, c]| db(2.0 * s.hypot(c) / weighed / level)),
        round,
    )
}

fn lift(settings: &[(usize, f64)], hz: f64) -> f64 {
    tone(settings, hz, 0.01).0[0]
}

#[test]
fn with_nothing_turned_the_sound_comes_out_as_loud_as_it_went_in() {
    for hz in [30.0, 440.0, 5000.0, 15_000.0] {
        let ([first, second, third, ..], round) = tone(&flat(), hz, 0.25);
        assert!(first.abs() < 0.01, "{hz}: {first}");
        assert!(second < -90.0 && third < -90.0, "{hz}: {second}, {third}");
        assert!(round.abs() < 1.0, "{hz} is turned by {round}");
    }
}

#[test]
fn its_bands_are_the_circuits_all_three_at_once() {
    for set in [
        [(12.0, 1), (-9.0, 2), (9.0, 1)],
        [(-16.0, 3), (12.0, 3), (12.0, 0)],
        [(4.0, 0), (16.0, 0), (-6.0, 3)],
    ] {
        let mut arms = Vec::new();
        for (n, (gain, at)) in set.into_iter().enumerate() {
            arms.extend(arm(n, at, gain));
        }
        for hz in [30.0, 61.0, 170.0, 500.0, 1155.0, 2450.0, 5000.0, 11_000.0] {
            let [re, im] = arms_at(&node(), &arms, hz);
            let (want, got) = (db(re.hypot(im)), lift(&bands(set), hz));
            assert!((got - want).abs() < 0.45, "{set:?} at {hz}: {got}, {want}");
        }
    }
}

#[test]
fn every_pitch_is_the_one_it_says() {
    for (n, pitches) in PITCHES.iter().enumerate() {
        for (at, said) in pitches.iter().enumerate() {
            let own = arm(n, at, 16.0).unwrap().hz();
            let [number, unit] = said.split(' ').collect::<Vec<_>>()[..] else {
                panic!("{said}");
            };
            let by = if unit == "kHz" { 1000.0 } else { 1.0 };
            let hz = number.parse::<f64>().unwrap() * by;
            assert!((own / hz - 1.0).abs() < 0.04, "{said} is at {own}");
        }
    }
}

#[test]
fn two_lifts_side_by_side_come_to_hardly_more_than_one() {
    let one = lift(&bands([(0.0, 1), (12.0, 3), (0.0, 0)]), 2450.0);
    let other = lift(&bands([(0.0, 1), (0.0, 3), (12.0, 0)]), 2450.0);
    let together = lift(&bands([(0.0, 1), (12.0, 3), (12.0, 0)]), 2450.0);
    assert!(one + other > 20.0, "{one} and {other}");
    assert!((together - 11.5).abs() < 0.4, "together {together}");
}

#[test]
fn a_band_turned_down_is_broad_and_a_cut_is_narrow() {
    // An octave over its pitch: of a lift of 4 dB most is left, of one
    // of 16 less, and of a cut of 16 hardly any.
    let left = |gain: f64| {
        let at = |hz: f64| lift(&bands([(0.0, 1), (gain, 0), (0.0, 1)]), hz);
        at(1000.0) / at(500.0)
    };
    let (gentle, tall, cut) = (left(4.0), left(16.0), left(-16.0));
    assert!(
        gentle > tall + 0.1 && tall > cut + 0.3,
        "{gentle} {tall} {cut}"
    );
}

#[test]
fn the_pad_takes_off_twenty_and_the_gain_gives_it_back() {
    for source in [0.0, MIC] {
        let plain = and(flat(), &[(SOURCE, source), (IRON_DRIVE, 0.0)]);
        let padded = and(plain.clone(), &[(PAD, 1.0)]);
        let back = and(padded.clone(), &[(GAIN_IN, 20.0)]);
        let at = |set: &[(usize, f64)]| lift(set, 1000.0);
        let (one, other) = (at(&plain), at(&padded));
        assert!((one - other - 20.0).abs() < 0.02, "{one} and {other}");
        assert!((at(&back) - one).abs() < 0.02, "{} for {one}", at(&back));
    }
}

#[test]
fn padded_and_turned_back_up_the_transformer_is_the_only_thing_eased() {
    // A loud low note, into the mic side. With the pad in and the gain
    // up by as much the amplifiers work as hard as before, and the
    // transformer far less.
    let hot = and(flat(), &[(SOURCE, MIC), (GAIN_IN, -12.0)]);
    let eased = and(flat(), &[(SOURCE, MIC), (GAIN_IN, 8.0), (PAD, 1.0)]);
    let third = |set: &[(usize, f64)]| tone(set, 50.0, 0.7).0[2] + 12.0;
    let (hot, eased) = (third(&hot), third(&eased));
    assert!(hot > -50.0, "unpadded {hot}");
    assert!(eased < hot - 20.0, "{hot}, padded {eased}");
}

#[test]
fn the_line_side_has_no_transformer_in_it() {
    let quiet = and(flat(), &[(GAIN_IN, -12.0), (IRON_DRIVE, 100.0)]);
    let ([_, _, third, ..], _) = tone(&quiet, 50.0, 0.7);
    assert!(third < -100.0, "{third}");
}

#[test]
fn both_sides_come_out_the_way_round_they_went_in() {
    for source in [0.0, MIC] {
        let (_, round) = tone(&and(flat(), &[(SOURCE, source)]), 1000.0, 0.01);
        assert!(round.abs() < 5.0, "{source}: turned by {round}");
    }
}

#[test]
fn nothing_gets_past_the_supply_however_hard_it_is_driven() {
    let rail = RAIL_VOLTS / FULL_SCALE_VOLTS;
    let hard = and(
        bands([(16.0, 1), (16.0, 2), (16.0, 1)]),
        &[(GAIN_IN, 24.0), (OUTPUT, 0.0)],
    );
    for sound in [signals::sung(RATE), signals::sine(RATE, 0.5, 61.0, 1.0)] {
        let out = both(&mut with(&hard), &sound);
        let most = out.iter().fold(0.0f32, |m, s| m.max(s.abs())) as f64;
        // It is held to the supply itself in `strip`: the filters that
        // bring the rate down ring over a flat top, as any do.
        assert!(most > 0.9 * rail && most < 1.5 * rail, "{most} for {rail}");
    }
}

#[test]
fn a_lift_brings_the_last_amplifier_to_its_limit_and_a_cut_the_first() {
    // With nothing turned the last stands 6 dB nearer its limit; a cut
    // takes that away from it, and the first is where it always was.
    let read = |gain: f64| {
        let set = and(bands([(0.0, 1), (gain, 2), (0.0, 1)]), &[(GAIN_IN, 6.0)]);
        let mut runner = with(&set);
        both(&mut runner, &signals::sine(RATE, 0.5, 1155.0, 0.5));
        let meters = runner.meters();
        (meters[AMP_IN], meters[AMP_OUT])
    };
    let (first, last) = read(0.0);
    assert!((first - 0.53).abs() < 0.03, "{first}");
    assert!(last > 0.98, "{last}");
    let (first_cut, last_cut) = read(-16.0);
    assert!((first_cut - first).abs() < 0.01);
    assert!(last_cut < 0.3, "{last_cut}");
}

#[test]
fn a_lifted_coil_fills_and_a_cut_one_far_less() {
    let full = |gain: f64, level: f32| {
        let set = and(
            bands([(gain, 1), (0.0, 2), (0.0, 1)]),
            &[(DRIVE, 80.0), (SIZE, 200.0)],
        );
        let mut runner = with(&set);
        both(&mut runner, &signals::sine(RATE, 0.5, 61.0, level));
        runner.meters()[FULL]
    };
    // Loud, a lifted coil rings higher as it fills and so moves off the
    // note that fills it, which is why it is not further ahead there.
    assert!(full(12.0, 0.7) > 0.4 && full(12.0, 0.7) > 3.0 * full(-12.0, 0.7));
    assert!(full(12.0, 0.1) > 0.04 && full(12.0, 0.1) > 30.0 * full(-12.0, 0.1));
}

#[test]
fn a_band_switched_to_another_pitch_does_not_click() {
    // Over a steady low note the low band goes from 30 to 240 Hz: no
    // step in the sound is far past those of the note itself.
    let set = bands([(12.0, 0), (0.0, 2), (0.0, 1)]);
    let mut runner = with(&set);
    let sound = signals::sine(RATE, 1.0, 40.0, 0.1);
    let (before, after) = sound.split_at(24_000);
    let mut out = both(&mut runner, before);
    runner.params[BAND + HZ] = PartyLine::PARAMS[BAND + HZ].normalized(3.0);
    out.extend(both(&mut runner, after));
    let bend = |from: usize, to: usize| {
        out[from..to]
            .windows(3)
            .map(|w| (w[0] - 2.0 * w[1] + w[2]).abs())
            .fold(0.0f32, f32::max)
    };
    let (still, moving) = (bend(20_000, 23_900), bend(23_900, 30_000));
    assert!(moving < 40.0 * still, "{moving} for {still}");
    assert!(moving < 0.002, "{moving}");
}

#[test]
fn matched_what_goes_out_is_as_loud_as_what_came_in() {
    let set = and(
        bands([(9.0, 1), (6.0, 2), (6.0, 1)]),
        &[(GAIN_IN, 6.0), (party_line::MATCH, 1.0)],
    );
    let sound = signals::made_mix(RATE, 6.0);
    let out = both(&mut with(&set), &sound);
    let tail = RATE as usize * 3;
    let loud = |x: &[f32]| signals::loudness(RATE, [&x[tail..], &x[tail..]]) as f64;
    let (came, went) = (loud(&sound), loud(&out));
    assert!((came - went).abs() < 1.0, "{came} in, {went} out");
}

#[test]
fn with_none_of_it_in_the_mix_the_sound_comes_back_as_it_went_in() {
    let set = and(bands([(12.0, 1), (9.0, 2), (-9.0, 1)]), &[(MIX, 0.0)]);
    let mut runner = with(&set);
    let sound = signals::sung(RATE);
    let out = both(&mut runner, &sound);
    let late = runner.latency() as usize;
    for i in 24_000..sound.len() - late {
        assert!((out[i + late] - sound[i]).abs() < 1e-5, "sample {i}");
    }
}

#[test]
fn a_lopsided_sound_driven_hard_leaves_nothing_standing() {
    use kit_test::checks::the_bend_leaves_no_offset;
    the_bend_leaves_no_offset::<PartyLine>(&[]);
    the_bend_leaves_no_offset::<PartyLine>(&[
        (SOURCE, MIC),
        (GAIN_IN, 18.0),
        (BAND, 12.0),
        (DRIVE, 100.0),
        (IRON, 100.0),
    ]);
}

#[test]
fn every_value_says_where_it_came_from() {
    // Nothing in the table is measured yet, and it says so: the day a
    // reading replaces one, this is where it is marked.
    use values::Source::{Drawn, Fitted, Guessed, Measured, Read, Told};
    let all = values::sources();
    assert!(all.len() >= 20, "{}", all.len());
    for (what, from) in &all {
        assert!(!what.is_empty());
        assert!(matches!(
            from,
            Drawn | Read | Told | Fitted | Guessed | Measured
        ));
    }
    assert!(!all.iter().any(|(_, from)| *from == Measured));
}
