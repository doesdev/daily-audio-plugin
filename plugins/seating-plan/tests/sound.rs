//! What Seating Plan itself promises: written before the code that
//! keeps each promise.

use kit::{Param, Plugin, Runner};
use kit_test::signals;
use seating_plan::seats::seat_of;
use seating_plan::{
    FIT, FRAME, FROM_THE_MIDDLE, GLIDE, HIGH_TO_LOW, LOW_TO_HIGH, MATCH, MIX, ORDER, SEATS, SPREAD,
    SeatingPlan, pitch_fraction,
};

const RATE: f32 = 48_000.0;

fn with(settings: &[(usize, f64)]) -> Runner<SeatingPlan> {
    let mut runner = Runner::<SeatingPlan>::new(RATE, 256);
    for &(index, plain) in settings {
        let p: &Param = &SeatingPlan::PARAMS[index];
        runner.params[index] = p.normalized(plain);
    }
    runner.settle();
    runner
}

// `input` on both sides, and both sides of what comes out, with the
// lateness taken off so that it lies over what went in.
fn both(settings: &[(usize, f64)], input: &[f32]) -> Vec<Vec<f32>> {
    let mut runner = with(settings);
    let late = runner.latency() as usize;
    let input = [input, &vec![0.0; late]].concat();
    let out = runner.render(&[input.clone(), input.clone()], input.len(), 256);
    out.iter().map(|side| side[late..].to_vec()).collect()
}

fn add(parts: &[Vec<f32>]) -> Vec<f32> {
    (0..parts[0].len())
        .map(|i| parts.iter().map(|p| p[i]).sum())
        .collect()
}

// A note at `hz` with eight overtones, each the next whole multiple
// and quieter as it goes up, as a plucked or bowed string has.
fn note(hz: f32, seconds: f32, gain: f32) -> Vec<f32> {
    let overtones: Vec<Vec<f32>> = (1..=8)
        .filter(|k| hz * *k as f32 <= 9_000.0)
        .map(|k| signals::sine(RATE, seconds, hz * k as f32, gain / k as f32))
        .collect();
    add(&overtones)
}

fn chord(hzs: &[f32], seconds: f32) -> Vec<f32> {
    add(&hzs
        .iter()
        .map(|hz| note(*hz, seconds, 0.12))
        .collect::<Vec<_>>())
}

fn db(ratio: f64) -> f64 {
    20.0 * ratio.max(1e-12).log10()
}

// How loud the tone at `hz` is in `x` from `from` to `to` seconds,
// whatever else is playing.
fn level_at(x: &[f32], hz: f32, from: f32, to: f32) -> f64 {
    let (a, b) = ((from * RATE) as usize, (to * RATE) as usize);
    let (re, im) = x[a..b]
        .iter()
        .enumerate()
        .fold((0.0f64, 0.0f64), |(re, im), (i, s)| {
            let turn = std::f64::consts::TAU * hz as f64 * (a + i) as f64 / RATE as f64;
            (re + *s as f64 * turn.cos(), im + *s as f64 * turn.sin())
        });
    2.0 * (re * re + im * im).sqrt() / (b - a) as f64
}

// How much louder the note at `hz` is on the left than on the right,
// in dB, over the last second of `out`.
fn leans_left(out: &[Vec<f32>], hz: f32) -> f64 {
    let end = out[0].len() as f32 / RATE;
    let left = level_at(&out[0], hz, end - 1.0, end);
    let right = level_at(&out[1], hz, end - 1.0, end);
    db(left / right)
}

fn rms(x: &[f32]) -> f64 {
    (x.iter().map(|s| (*s as f64).powi(2)).sum::<f64>() / x.len().max(1) as f64).sqrt()
}

// The middle and the sides of `out`, each from `from` seconds on.
fn halves(out: &[Vec<f32>], from: f32) -> (Vec<f32>, Vec<f32>) {
    let a = (from * RATE) as usize;
    out[0][a..]
        .iter()
        .zip(&out[1][a..])
        .map(|(l, r)| ((l + r) * 0.5, (l - r) * 0.5))
        .unzip()
}

const LOW: f32 = 200.0;
const HIGH: f32 = 310.0;

#[test]
fn the_low_note_sits_on_the_left_and_the_high_note_on_the_right() {
    let out = both(&[(ORDER, LOW_TO_HIGH as f64)], &chord(&[LOW, HIGH], 3.0));

    let (low, high) = (leans_left(&out, LOW), leans_left(&out, HIGH));
    assert!(low > 12.0, "the low note leans {low} dB left");
    assert!(high < -12.0, "the high note leans {high} dB left");
}

// Whether `hz` lies further than a frame can part from every overtone
// of the note at `other`: two partials closer than that go together.
fn clear_of(hz: f32, other: f32) -> bool {
    (1..=8).all(|k| (hz - other * k as f32).abs() > 40.0)
}

#[test]
fn each_note_takes_its_overtones_with_it() {
    let out = both(&[], &chord(&[LOW, HIGH], 3.0));
    let mut looked = 0;

    for k in 2..=6 {
        let (low, high) = (LOW * k as f32, HIGH * k as f32);
        if clear_of(low, HIGH) {
            let lean = leans_left(&out, low);
            assert!(
                lean > 9.0,
                "overtone {k} of the low note leans {lean} dB left"
            );
            looked += 1;
        }
        if clear_of(high, LOW) {
            let lean = leans_left(&out, high);
            assert!(
                lean < -9.0,
                "overtone {k} of the high note leans {lean} dB left"
            );
            looked += 1;
        }
    }
    assert!(looked >= 5, "only {looked} overtones were clear to look at");
}

#[test]
fn high_to_low_turns_the_seats_round() {
    let out = both(&[(ORDER, HIGH_TO_LOW as f64)], &chord(&[LOW, HIGH], 3.0));

    assert!(leans_left(&out, LOW) < -12.0);
    assert!(leans_left(&out, HIGH) > 12.0);
}

#[test]
fn a_note_alone_stays_in_the_middle() {
    let out = both(&[(SPREAD, 100.0)], &note(220.0, 3.0, 0.3));
    let (mid, side) = halves(&out, 1.0);

    let apart = db(rms(&side) / rms(&mid));
    assert!(apart < -40.0, "the sides are {apart} dB under the middle");
}

#[test]
fn in_mono_it_is_the_sound_as_it_came_in() {
    let input = chord(&[LOW, HIGH, 470.0], 3.0);
    let out = both(&[(SPREAD, 100.0)], &input);
    let (mid, _) = halves(&out, 0.0);

    let worst = mid
        .iter()
        .zip(&input)
        .map(|(m, x)| (m - x).abs())
        .fold(0.0f32, f32::max);
    assert!(worst < 1e-5, "mono is off by {worst}");
}

#[test]
fn with_no_spread_it_is_the_sound_as_it_came_in() {
    let input = chord(&[LOW, HIGH], 2.0);
    let out = both(&[(SPREAD, 0.0)], &input);

    for side in &out {
        let worst = side
            .iter()
            .zip(&input)
            .map(|(o, x)| (o - x).abs())
            .fold(0.0f32, f32::max);
        assert!(worst < 1e-5, "a side is off by {worst}");
    }
}

#[test]
fn of_three_notes_low_to_high_the_middle_one_sits_in_the_middle() {
    let out = both(&[], &chord(&[150.0, 233.0, 370.0], 3.0));

    let (low, middle, high) = (
        leans_left(&out, 150.0),
        leans_left(&out, 233.0),
        leans_left(&out, 370.0),
    );
    assert!(low > 12.0, "the low note leans {low} dB left");
    assert!(middle.abs() < 2.0, "the middle note leans {middle} dB left");
    assert!(high < -12.0, "the high note leans {high} dB left");
}

#[test]
fn from_the_middle_the_lowest_sits_in_the_middle_and_the_rest_open_out() {
    let out = both(
        &[(ORDER, FROM_THE_MIDDLE as f64)],
        &chord(&[150.0, 233.0, 370.0], 3.0),
    );

    let (low, middle, high) = (
        leans_left(&out, 150.0),
        leans_left(&out, 233.0),
        leans_left(&out, 370.0),
    );
    assert!(low.abs() < 2.0, "the low note leans {low} dB left");
    assert!(middle > 12.0, "the second note leans {middle} dB left");
    assert!(high < -12.0, "the third note leans {high} dB left");
}

#[test]
fn only_so_many_are_seated_and_the_quietest_stays_in_the_middle() {
    let input = add(&[
        note(LOW, 3.0, 0.12),
        note(HIGH, 3.0, 0.12),
        note(470.0, 3.0, 0.03),
    ]);
    let out = both(&[(SEATS, 2.0)], &input);

    assert!(leans_left(&out, LOW) > 12.0);
    assert!(leans_left(&out, HIGH) < -12.0);
    let quiet = leans_left(&out, 470.0);
    assert!(quiet.abs() < 2.0, "the quiet note leans {quiet} dB left");
}

#[test]
fn what_is_not_a_note_stays_where_it_was() {
    let noise: Vec<f32> = signals::white(RATE, 3.0).iter().map(|x| x * 0.2).collect();
    let out = both(&[(SPREAD, 100.0)], &noise);
    let (mid, side) = halves(&out, 0.5);

    let apart = db(rms(&side) / rms(&mid));
    assert!(apart < -20.0, "noise is put {apart} dB under on the sides");
}

// The chord of two for two seconds, then a third note above them.
fn joined() -> Vec<f32> {
    let silent = vec![0.0; (2.0 * RATE) as usize];
    let third = [silent, note(470.0, 2.0, 0.12)].concat();
    add(&[chord(&[LOW, HIGH], 4.0), third])
}

// How far left the high note leans over a stretch just after the
// third note joins: it walks from the right end to the middle.
fn just_after(glide: f64) -> f64 {
    let out = both(&[(GLIDE, glide)], &joined());
    let left = level_at(&out[0], HIGH, 2.25, 2.45);
    let right = level_at(&out[1], HIGH, 2.25, 2.45);
    db(left / right)
}

#[test]
fn a_note_that_joins_moves_the_others_over_within_glide() {
    let quick = just_after(0.0);
    let slow = just_after(2000.0);

    assert!(
        quick.abs() < 3.0,
        "with no glide the high note leans {quick} dB left"
    );
    assert!(
        slow < -9.0,
        "with a slow glide it still leans {slow} dB left"
    );
}

#[test]
fn an_overtone_off_its_multiple_goes_with_its_note_only_within_fit() {
    // The low note's third overtone 40 cents flat.
    let flat = LOW * 3.0 * 2f32.powf(-40.0 / 1200.0);
    let input = add(&[
        signals::sine(RATE, 3.0, LOW, 0.12),
        signals::sine(RATE, 3.0, LOW * 2.0, 0.06),
        signals::sine(RATE, 3.0, flat, 0.04),
        note(HIGH, 3.0, 0.12),
    ]);
    let wide = both(&[(FIT, 60.0)], &input);
    let narrow = both(&[(FIT, 15.0)], &input);

    assert!(leans_left(&wide, flat) > 9.0);
    assert!(leans_left(&narrow, flat) < 6.0);
}

#[test]
fn matched_it_goes_out_as_loud_as_it_came_in() {
    let input = chord(&[LOW, HIGH, 470.0], 3.0);
    let out = both(&[(SPREAD, 100.0), (MATCH, 1.0), (MIX, 100.0)], &input);
    let a = RATE as usize;

    let went = (rms(&out[0][a..]).powi(2) + rms(&out[1][a..]).powi(2)).sqrt();
    let came = rms(&input[a..]) * 2f64.sqrt();
    let off = db(went / came);
    assert!(off.abs() < 1.0, "it goes out {off} dB louder");
}

// The page works the seats out too (`ui/plan.js`): the same numbers.
#[test]
fn a_seat_is_where_the_page_draws_it() {
    let cases = [
        (0, 1, LOW_TO_HIGH, 0.0),
        (0, 2, LOW_TO_HIGH, -1.0),
        (1, 2, LOW_TO_HIGH, 1.0),
        (1, 3, LOW_TO_HIGH, 0.0),
        (1, 5, LOW_TO_HIGH, -0.5),
        (0, 2, HIGH_TO_LOW, 1.0),
        (3, 4, HIGH_TO_LOW, -1.0),
        (0, 3, FROM_THE_MIDDLE, 0.0),
        (1, 3, FROM_THE_MIDDLE, -1.0),
        (2, 3, FROM_THE_MIDDLE, 1.0),
        (1, 5, FROM_THE_MIDDLE, -0.5),
        (4, 5, FROM_THE_MIDDLE, 1.0),
        (3, 4, FROM_THE_MIDDLE, -1.0),
    ];

    for (rank, count, order, want) in cases {
        let got = seat_of(rank, count, order);
        assert!(
            (got - want).abs() < 1e-9,
            "{rank} of {count}, order {order}: {got}"
        );
    }
}

#[test]
fn a_pitch_is_read_on_the_page_as_it_is_sent() {
    let cases = [
        (40.0, 0.0),
        (80.0, 1.0 / 7.0),
        (5_120.0, 1.0),
        (20.0, 0.0),
        (640.0, 4.0 / 7.0),
    ];

    for (hz, want) in cases {
        let got = pitch_fraction(hz);
        assert!((got - want).abs() < 1e-6, "{hz} Hz reads {got}");
    }
}

// A chord of `root` and the note `steps` semitones over it, read in
// frames of each length: whether the low one goes left and the high one
// right.
fn parted(frame: usize, root: f32, steps: f32) -> bool {
    let other = root * (steps / 12.0).exp2();
    let out = both(&[(FRAME, frame as f64)], &chord(&[root, other], 3.0));
    leans_left(&out, root) > 9.0 && leans_left(&out, other) < -9.0
}

#[test]
fn a_longer_frame_parts_notes_an_octave_lower_and_a_shorter_one_is_sooner() {
    // A tone and a major third, each at its lowest root in every frame:
    // what one parts there the next shorter runs together.
    let lowest = [[392.0, 196.0], [196.0, 92.5], [98.0, 46.2]];
    for (frame, roots) in lowest.into_iter().enumerate() {
        for (root, steps) in roots.into_iter().zip([2.0, 4.0]) {
            assert!(parted(frame, root, steps), "frame {frame} at {root} Hz");
            assert!(
                frame == 0 || !parted(frame - 1, root, steps),
                "frame {} parts {root} Hz as well",
                frame - 1
            );
        }
    }
    let late = [0, 1, 2].map(|frame| with(&[(FRAME, frame as f64)]).latency());
    assert_eq!(late, [2_176, 4_352, 8_704]);
}

#[test]
fn it_opens_reading_as_it_always_did_and_the_host_hears_of_another_frame() {
    let mut settings: Vec<f64> = SeatingPlan::PARAMS
        .iter()
        .map(Param::default_norm)
        .collect();
    assert_eq!(with(&[]).latency(), 4_352);
    let mut keys = vec![];
    for frame in 0..3 {
        settings[FRAME] = SeatingPlan::PARAMS[FRAME].normalized(frame as f64);
        keys.push(SeatingPlan::latency_key(&settings));
    }
    keys.dedup();
    assert_eq!(keys.len(), 3, "{keys:?}");
}
