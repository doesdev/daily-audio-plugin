//! What Stillroom itself promises: written before the code that keeps
//! each promise.

use kit::{Param, Plugin, Runner};
use kit_dsp::{PitchRead, Stillness};
use kit_test::signals;
use stillroom::{
    AS_HELD, AS_MOVING, BLOOM, HEARS, HELD, KEEP, KEY, LET_GO, MATCH, MIX, MOVING, OUTPUT,
    PREDELAY, SETTLE, STEADY, STILL, STRUCK, Stillroom, decay_at, feed, note_fraction,
    room_fraction, tilt,
};
use stillroom::{PLAYED, RENDER};

const RATE: f32 = 48_000.0;
const SECOND: usize = RATE as usize;

// A runner with each named setting at a value in its own terms.
fn with(settings: &[(usize, f64)]) -> Runner<Stillroom> {
    let mut runner = Runner::<Stillroom>::new(RATE, 256);
    for &(index, plain) in settings {
        let p: &Param = &Stillroom::PARAMS[index];
        runner.params[index] = p.normalized(plain);
    }
    runner.settle();
    runner
}

// Renders a mono `input` on both sides after half a second of silence
// to settle the settings, and gives back the left.
fn through(runner: &mut Runner<Stillroom>, input: &[f32]) -> Vec<f32> {
    let lead = vec![vec![0.0; SECOND / 2]; 2];
    runner.render(&lead, lead[0].len(), 256);
    let both = vec![input.to_vec(), input.to_vec()];
    runner.render(&both, input.len(), 256).remove(0)
}

// The same with a sidechain beside it.
fn keyed(runner: &mut Runner<Stillroom>, input: &[f32], key: &[f32]) -> Vec<f32> {
    let lead = vec![vec![0.0; SECOND / 2]; 4];
    runner.render(&lead, lead[0].len(), 256);
    let all = vec![input.to_vec(), input.to_vec(), key.to_vec(), key.to_vec()];
    runner.render(&all, input.len(), 256).remove(0)
}

// Both sides, for what is held across the two.
fn both(runner: &mut Runner<Stillroom>, input: &[f32]) -> Vec<Vec<f32>> {
    let lead = vec![vec![0.0; SECOND / 2]; 2];
    runner.render(&lead, lead[0].len(), 256);
    runner.render(&[input.to_vec(), input.to_vec()], input.len(), 256)
}

fn rms(x: &[f32]) -> f32 {
    (x.iter().map(|s| s * s).sum::<f32>() / x.len().max(1) as f32).sqrt()
}

fn db(ratio: f32) -> f32 {
    20.0 * ratio.max(1e-12).log10()
}

// A tone at `hz`, its pitch swung by `swing` cents at 5.5 Hz, from
// sample `from` for `n` samples: soft edges so no click starts a
// tail of its own.
fn tone(hz: f32, swing: f32, n: usize) -> Vec<f32> {
    let mut phase = 0.0f32;
    (0..n)
        .map(|i| {
            let t = i as f32 / RATE;
            let edge = (t / 0.02).min((n - i) as f32 / RATE / 0.02).min(1.0);
            let bend = 2f32.powf(swing / 1200.0 * (std::f32::consts::TAU * 5.5 * t).sin());
            phase = (phase + hz * bend / RATE).fract();
            0.3 * edge * (std::f32::consts::TAU * phase).sin()
        })
        .collect()
}

// Three seconds of one note held, then three of silence.
fn held_note() -> Vec<f32> {
    [tone(220.0, 0.0, 3 * SECOND), vec![0.0; 3 * SECOND]].concat()
}

// Three seconds of a run up and down a scale, a note every 120 ms,
// as loud as the held note, then three of silence.
fn run() -> Vec<f32> {
    let scale = [220.0, 247.0, 277.0, 294.0, 330.0, 370.0, 415.0, 440.0];
    let step = (0.12 * RATE) as usize;
    let notes = (0..3 * SECOND / step)
        .flat_map(|k| {
            let up = k % 14;
            let at = if up < 8 { up } else { 14 - up };
            tone(scale[at], 0.0, step)
        })
        .collect::<Vec<_>>();
    [notes, vec![0.0; 3 * SECOND]].concat()
}

// The room alone, a second to two seconds after the sound stopped.
fn tail_of(x: &[f32]) -> f32 {
    rms(&x[4 * SECOND..5 * SECOND])
}

const WET: (usize, f64) = (MIX, 100.0);

#[test]
fn the_decay_runs_from_moving_to_held_evenly_in_a_log() {
    // The same numbers are in ui/test.js.
    let cases = [
        (0.8, 12.0, 0.0, 0.8),
        (0.8, 12.0, 1.0, 12.0),
        (1.0, 16.0, 0.5, 4.0),
        (2.0, 0.5, 1.0, 0.5),
        (0.8, 12.0, -1.0, 0.8),
        (0.8, 12.0, 2.0, 12.0),
    ];
    for (moving, held, still, want) in cases {
        let got = decay_at(moving, held, still);
        assert!(
            (got - want).abs() / want < 1e-5,
            "{moving} {held} {still}: {got}"
        );
    }
}

#[test]
fn the_meters_scales_are_an_octave_and_a_ratio_apart() {
    // The same numbers are in ui/test.js.
    let notes = [(100.0, 0.0), (1200.0, 1.0), (346.41, 0.5), (30.0, 0.0)];
    for (hz, want) in notes {
        let got = note_fraction(hz);
        assert!((got - want).abs() < 1e-3, "{hz} Hz: {got}");
    }
    let rooms = [(0.2, 0.0), (60.0, 1.0), (3.4641, 0.5), (100.0, 1.0)];
    for (seconds, want) in rooms {
        let got = room_fraction(seconds);
        assert!((got - want).abs() < 1e-3, "{seconds} s: {got}");
    }
}

#[test]
fn a_longer_room_is_only_a_little_louder() {
    for seconds in [0.2f32, 1.0, 4.0, 12.0, 60.0] {
        let energy = seconds * feed(seconds).powi(2);
        let want = seconds.powf(BLOOM);
        assert!((energy / want - 1.0).abs() < 1e-4, "{seconds} s: {energy}");
    }
}

// A low note into the room while the pre-delay is thrown about: what is
// heard at the top is what the throwing made.
#[test]
fn a_moved_pre_delay_does_not_click() {
    let top = |moves: bool| {
        let n = RATE as usize * 2;
        let input = tone(110.0, 0.0, n);
        let mut runner = with(&[WET, (MOVING, 0.4), (HELD, 0.4), (PREDELAY, 20.0)]);
        let out: Vec<f32> = input
            .chunks(2400)
            .enumerate()
            .flat_map(|(at, part)| {
                let ms = if moves && at % 2 == 1 { 113.0 } else { 20.0 };
                runner.params[PREDELAY] = Stillroom::PARAMS[PREDELAY].normalized(ms);
                runner
                    .render(&[part.to_vec(), part.to_vec()], part.len(), 256)
                    .remove(0)
            })
            .collect();
        // What is left of a low note taken from itself a sample on,
        // three times over, is next to nothing; of a step it is most.
        let high: Vec<f32> = out
            .windows(4)
            .map(|x| x[3] - 3.0 * x[2] + 3.0 * x[1] - x[0])
            .collect();
        db(rms(&high[n / 2..n - 2400]) / rms(&out[n / 2..n - 2400]))
    };
    let (still, moved) = (top(false), top(true));
    assert!(moved < -80.0, "{moved} dB, and {still} left alone");
}

#[test]
fn dark_shortens_the_top_and_leaves_the_middle() {
    let flat = tilt(2.0, 0.0);
    assert!(flat.iter().all(|&d| (d - 2.0).abs() < 1e-6), "{flat:?}");
    let dark = tilt(2.0, 1.0);
    assert!((dark[2] - 2.0).abs() < 1e-6, "{dark:?}");
    assert!(dark[4] < dark[3] && dark[3] < dark[2], "{dark:?}");
    assert!(dark[0] > dark[2], "{dark:?}");
}

// Readings of `hz` for `seconds`, through `stillness`; the last
// stillness.
fn hold(stillness: &mut Stillness, hz: Option<f32>, seconds: f32) -> f32 {
    let read = hz.map(|hz| PitchRead { hz, sure: 0.9 });
    (0..(seconds * RATE) as usize).fold(0.0, |_, _| stillness.next(read))
}

#[test]
fn a_note_held_for_settle_is_still_and_a_new_one_lets_it_go() {
    let mut s = Stillness::new(RATE);
    s.set(500.0, 100.0, 50.0, KEEP);
    let half = hold(&mut s, Some(220.0), 0.25);
    assert!((half - 0.5).abs() < 0.02, "half way through Settle: {half}");
    let full = hold(&mut s, Some(221.0), 0.3);
    assert!(full > 0.999, "past Settle, within Steady: {full}");
    // A tone higher is a new note: most of the way down in Let go.
    let gone = hold(&mut s, Some(247.0), 0.1);
    assert!(gone < 0.25, "a new note, Let go later: {gone}");
}

#[test]
fn a_run_keeps_the_room_moving() {
    let mut s = Stillness::new(RATE);
    s.set(500.0, 100.0, 50.0, KEEP);
    let scale = [220.0, 247.0, 277.0, 294.0, 330.0];
    let most = (0..40)
        .map(|k| hold(&mut s, Some(scale[k % 5]), 0.1))
        .fold(0.0f32, f32::max);
    assert!(most < 0.25, "a note every 100 ms never gets far: {most}");
}

#[test]
fn a_rest_keeps_grows_or_shortens_the_room_as_asked() {
    let cases = [
        (KEEP, 0.5, 0.5),
        (AS_HELD, 0.5, 1.0),
        (AS_MOVING, 0.0, 0.05),
    ];
    for (rests, low, high) in cases {
        let mut s = Stillness::new(RATE);
        s.set(1000.0, 100.0, 50.0, rests);
        hold(&mut s, Some(220.0), 0.5);
        let after = hold(&mut s, None, 0.6);
        assert!(
            (low - 0.02..=high + 0.02).contains(&after),
            "{rests}: {after}"
        );
    }
}

#[test]
fn vibrato_within_steady_is_held_and_past_it_is_moving() {
    let swung = |steady: f32| {
        let mut s = Stillness::new(RATE);
        s.set(500.0, 100.0, steady, KEEP);
        (0..(2.0 * RATE) as usize)
            .map(|i| {
                let t = i as f32 / RATE;
                let cents = 40.0 * (std::f32::consts::TAU * 5.5 * t).sin();
                let hz = 220.0 * 2f32.powf(cents / 1200.0);
                s.next(Some(PitchRead { hz, sure: 0.9 }))
            })
            .last()
            .unwrap()
    };
    assert!(swung(60.0) > 0.99, "40 cents of vibrato, Steady 60");
    assert!(swung(15.0) < 0.3, "40 cents of vibrato, Steady 15");
}

#[test]
fn a_held_note_leaves_a_long_room_and_a_run_a_short_one() {
    let settings = [WET, (MOVING, 0.6), (HELD, 12.0)];
    let held = tail_of(&through(&mut with(&settings), &held_note()));
    let ran = tail_of(&through(&mut with(&settings), &run()));
    assert!(
        db(held / ran) > 20.0,
        "a second after: held {held}, run {ran}, {} dB",
        db(held / ran)
    );
}

#[test]
fn with_held_and_moving_alike_a_run_and_a_held_note_ring_alike() {
    let settings = [WET, (MOVING, 3.0), (HELD, 3.0)];
    let held = tail_of(&through(&mut with(&settings), &held_note()));
    let ran = tail_of(&through(&mut with(&settings), &run()));
    assert!(db(held / ran).abs() < 6.0, "held {held}, run {ran}");
}

#[test]
fn the_room_after_a_held_note_dies_away_at_the_held_decay() {
    let settings = [WET, (MOVING, 0.4), (HELD, 6.0), (PREDELAY, 0.0)];
    // From one to two seconds after it stopped: a sixth of the way
    // to 60 dB down is 10 dB. One note is a few of the room's pitches,
    // which beat as they go, so it is a few notes in the middle.
    let notes = [174.6, 196.0, 220.0, 247.0, 277.2, 311.1, 349.2];
    let falls = notes.map(|hz| {
        let note = [tone(hz, 0.0, 3 * SECOND), vec![0.0; 3 * SECOND]].concat();
        let out = through(&mut with(&settings), &note);
        let (a, b) = (
            rms(&out[3 * SECOND + SECOND / 2..4 * SECOND]),
            rms(&out[4 * SECOND + SECOND / 2..5 * SECOND]),
        );
        db(a / b)
    });
    let fell = falls.iter().sum::<f32>() / falls.len() as f32;
    assert!((8.0..12.0).contains(&fell), "fell {falls:?} dB in a second");
}

#[test]
fn vibrato_inside_steady_still_blooms() {
    let sung = |steady: f64| {
        let note = [tone(220.0, 40.0, 3 * SECOND), vec![0.0; 3 * SECOND]].concat();
        let settings = [WET, (MOVING, 0.6), (HELD, 12.0), (STEADY, steady)];
        tail_of(&through(&mut with(&settings), &note))
    };
    let (wide, narrow) = (sung(80.0), sung(10.0));
    assert!(db(wide / narrow) > 15.0, "Steady 80 {wide}, 10 {narrow}");
}

#[test]
fn settle_and_let_go_are_heard() {
    // A note held only half a second blooms with a short Settle and
    // not with a long one.
    let short_note = [tone(220.0, 0.0, SECOND / 2), vec![0.0; 3 * SECOND]].concat();
    let tail = |x: &[f32]| rms(&x[SECOND + SECOND / 2..2 * SECOND + SECOND / 2]);
    let quick = tail(&through(
        &mut with(&[WET, (MOVING, 0.5), (HELD, 10.0), (SETTLE, 150.0)]),
        &short_note,
    ));
    let slow = tail(&through(
        &mut with(&[WET, (MOVING, 0.5), (HELD, 10.0), (SETTLE, 4000.0)]),
        &short_note,
    ));
    assert!(db(quick / slow) > 10.0, "Settle 150 {quick}, 4000 {slow}");
    // And a long Let go keeps more of a held note's room through the
    // first moments of the next note: here the next is held only a
    // quarter of a second before a rest, which keeps the room as it
    // was then.
    let then_another = [
        tone(220.0, 0.0, 3 * SECOND),
        tone(330.0, 0.0, SECOND / 4),
        vec![0.0; 3 * SECOND],
    ]
    .concat();
    let late = |x: &[f32]| rms(&x[4 * SECOND + SECOND / 4..5 * SECOND + SECOND / 4]);
    let held_on = late(&through(
        &mut with(&[WET, (MOVING, 0.5), (HELD, 10.0), (LET_GO, 1000.0)]),
        &then_another,
    ));
    let let_go = late(&through(
        &mut with(&[WET, (MOVING, 0.5), (HELD, 10.0), (LET_GO, 20.0)]),
        &then_another,
    ));
    assert!(
        db(held_on / let_go) > 6.0,
        "Let go 1000 {held_on}, 20 {let_go}"
    );
}

#[test]
fn a_held_note_on_the_sidechain_lengthens_the_room_on_this_track() {
    let settings = [WET, (MOVING, 0.6), (HELD, 12.0), (KEY, 1.0)];
    let key = held_note();
    let on = tail_of(&keyed(&mut with(&settings), &run(), &key));
    let off = tail_of(&keyed(
        &mut with(&[WET, (MOVING, 0.6), (HELD, 12.0)]),
        &run(),
        &key,
    ));
    assert!(db(on / off) > 20.0, "keyed {on}, not {off}");
    // Routed nothing, nothing is held, whatever this track plays.
    let unrouted = tail_of(&keyed(
        &mut with(&settings),
        &held_note(),
        &vec![0.0; 6 * SECOND],
    ));
    let own = tail_of(&through(
        &mut with(&[WET, (MOVING, 0.6), (HELD, 12.0)]),
        &held_note(),
    ));
    assert!(db(own / unrouted) > 20.0, "own {own}, unrouted {unrouted}");
}

#[test]
fn dry_is_the_input_at_the_output_level() {
    let input = signals::sung(RATE);
    let out = through(&mut with(&[(MIX, 0.0), (OUTPUT, 0.0)]), &input);
    let worst = out
        .iter()
        .zip(&input)
        .map(|(o, i)| (o - i).abs())
        .fold(0.0f32, f32::max);
    assert!(worst < 1e-4, "off the dry signal by up to {worst}");
}

#[test]
fn matched_it_goes_out_as_loud_as_it_came_in_whatever_the_room() {
    // Long enough for the longest room to have filled.
    let note = tone(220.0, 0.0, 10 * SECOND);
    let last = |x: &[f32]| rms(&x[6 * SECOND..9 * SECOND]);
    let came = last(&note);
    for (mix, held) in [(35.0, 12.0), (100.0, 2.0), (100.0, 40.0)] {
        let settings = [(MIX, mix), (HELD, held), (OUTPUT, 0.0), (MATCH, 1.0)];
        // Matching holds the two sides together, and a room is not
        // the same in each, so both are measured.
        let out = both(&mut with(&settings), &note);
        let held = ((last(&out[0]).powi(2) + last(&out[1]).powi(2)) / 2.0).sqrt();
        assert!(
            (held / came - 1.0).abs() < 0.05,
            "Mix {mix}: {held} for {came}"
        );
    }
}

#[test]
fn the_host_is_told_the_tail_is_as_long_as_the_longest_room() {
    let runner = with(&[(HELD, 30.0), (MOVING, 1.0)]);
    assert!(runner.tail() as f32 >= 30.0 * RATE, "{}", runner.tail());
    let runner = with(&[(HELD, 2.0), (MOVING, 5.0)]);
    assert!(runner.tail() as f32 >= 5.0 * RATE, "{}", runner.tail());
}

// ---- the equalisers, before the room and after it

use kit::{EQ_BAND_SETTINGS, EQ_GAIN, EQ_HZ, EQ_ON, EQ_SHAPE, EQ_SLOPE};
use stillroom::{AUTO_GAIN, EQ_AFTER, EQ_BEFORE};

// The settings of band `n` (from 0) of the equaliser that starts at
// `first`: on, and whatever `more` says.
fn band(first: usize, n: usize, more: &[(usize, f64)]) -> Vec<(usize, f64)> {
    let at = first + n * EQ_BAND_SETTINGS;
    std::iter::once((at + EQ_ON, 1.0))
        .chain(more.iter().map(|&(field, plain)| (at + field, plain)))
        .collect()
}

// How loud the room rings, in dB, in the half second after a burst
// at `hz` has stopped, all of it the room.
fn ring_db(settings: &[(usize, f64)], hz: f32) -> f32 {
    let all: Vec<(usize, f64)> = settings.iter().copied().chain([(MIX, 100.0)]).collect();
    let tone = signals::sine(RATE, 0.2, hz, 0.5);
    let whole: Vec<f32> = tone.iter().copied().chain(vec![0.0; SECOND / 2]).collect();
    let out = through(&mut with(&all), &whole);
    db(rms(&out[tone.len()..]))
}

#[test]
fn a_low_cut_before_the_room_keeps_the_bass_out_of_it() {
    let cut = band(
        EQ_BEFORE,
        0,
        &[(EQ_SHAPE, 3.0), (EQ_HZ, 500.0), (EQ_SLOPE, 18.0)],
    );
    let bass = ring_db(&[], 80.0) - ring_db(&cut, 80.0);
    let top = ring_db(&[], 3000.0) - ring_db(&cut, 3000.0);
    assert!(bass > 30.0, "the bass rings {bass} dB less");
    assert!(top.abs() < 1.0, "the top is moved by {top} dB");
}

#[test]
fn a_high_cut_after_the_room_darkens_what_comes_out_of_it() {
    let cut = band(
        EQ_AFTER,
        0,
        &[(EQ_SHAPE, 4.0), (EQ_HZ, 800.0), (EQ_SLOPE, 18.0)],
    );
    let top = ring_db(&[], 5000.0) - ring_db(&cut, 5000.0);
    let low = ring_db(&[], 200.0) - ring_db(&cut, 200.0);
    assert!(top > 30.0, "the top rings {top} dB less");
    assert!(low.abs() < 1.0, "the low middle is moved by {low} dB");
}

#[test]
fn the_equalisers_shape_the_room_and_not_the_sound_or_what_the_pitch_is_read_from() {
    // With none of the room in the Mix, what comes out is what went
    // in, whatever the equalisers are set to.
    let mut cuts = band(EQ_BEFORE, 0, &[(EQ_GAIN, -18.0), (EQ_HZ, 440.0)]);
    cuts.extend(band(EQ_AFTER, 0, &[(EQ_GAIN, -18.0), (EQ_HZ, 440.0)]));
    let tone = signals::sine(RATE, 1.0, 440.0, 0.5);
    let mut dry = cuts.clone();
    dry.push((MIX, 0.0));
    let out = through(&mut with(&dry), &tone);
    let moved = db(rms(&out[4800..]) / rms(&tone[4800..]));
    assert!(moved.abs() < 0.1, "the dry sound is moved by {moved} dB");
    // And the note is still read, and held, with its own pitch cut
    // out of the room: the reader hears the sound, not the room's
    // feed.
    let mut runner = with(&cuts);
    through(&mut runner, &tone);
    assert!(
        runner.meters()[STILL] > 0.9,
        "still {}",
        runner.meters()[STILL]
    );
}

#[test]
fn an_equaliser_s_auto_gain_makes_up_for_its_bands_and_leaves_the_sound_alone() {
    let first = kit_dsp::EqBand {
        on: true,
        shape: kit_dsp::EqShape::HighShelf,
        hz: 2000.0,
        gain_db: 12.0,
        slope: 12,
        ..kit_dsp::EqBand::default()
    };
    let mut makes = kit_dsp::EqMakeUp::default();
    makes.set(0, &first);
    let asked = makes.db();
    assert!(asked < -3.0, "{asked}");
    for (k, set) in [EQ_BEFORE, EQ_AFTER].into_iter().enumerate() {
        let lift = band(set, 0, &[(EQ_SHAPE, 2.0), (EQ_HZ, 2000.0), (EQ_GAIN, 12.0)]);
        let made_up = [lift.clone(), vec![(AUTO_GAIN + k, 1.0)]].concat();
        // Well under the shelf, where all that moves is the level.
        let moved = ring_db(&made_up, 200.0) - ring_db(&lift, 200.0);
        assert!((moved - asked).abs() < 0.1, "{k}: {moved}, not {asked}");
        // With no band on there is nothing to make up for.
        let bare = ring_db(&[(AUTO_GAIN + k, 1.0)], 200.0) - ring_db(&[], 200.0);
        assert!(bare.abs() < 1e-3, "{k}: {bare}");
        // And of the sound itself, in the Mix, none is turned.
        let dry = [made_up, vec![(MIX, 0.0)]].concat();
        let tone = signals::sine(RATE, 0.5, 200.0, 0.5);
        let out = through(&mut with(&dry), &tone);
        let off = db(rms(&out[4800..]) / rms(&tone[4800..]));
        assert!(off.abs() < 0.01, "{k}: the sound is moved by {off} dB");
    }
}

// How much of a sound is over 34 kHz, through eight high-passes, in dB
// of all of it.
fn over_34_khz_db(x: &[f32], rate: f32) -> f32 {
    let mut highs = [kit_dsp::Svf::new(rate); 8];
    highs.iter_mut().for_each(|f| f.set(34_000.0, 0.707));
    let high: f32 = x
        .iter()
        .map(|v| highs.iter_mut().fold(*v, |x, f| f.next(x).high).powi(2))
        .sum();
    let all: f32 = x.iter().map(|v| v * v).sum();
    10.0 * (high / all).log10()
}

// Playing at 96 kHz the room runs at half the rate and carries next
// to nothing over 34 kHz; in a render, or played As rendered, it runs
// whole and carries the click's top as a room does.
#[test]
fn at_96_khz_the_room_runs_whole_in_a_render_and_when_asked_to_playing() {
    let rate = 96_000.0;
    let over = |rendering: bool, played: f64| {
        let mut runner = Runner::<Stillroom>::new(rate, 256);
        runner.params[MIX] = Stillroom::PARAMS[MIX].normalized(100.0);
        runner.params[PLAYED] = played;
        runner.set_rendering(rendering);
        runner.settle();
        let lead = rate as usize / 2;
        runner.render(&[vec![0.0; lead], vec![0.0; lead]], lead, 256);
        let mut click = vec![0.0f32; rate as usize];
        click[10] = 1.0;
        let out = runner.render(&[click.clone(), click], rate as usize, 256);
        over_34_khz_db(&out[0][200..], rate)
    };
    let light = over(false, 0.0);
    assert!(light < -60.0, "playing, {light} dB of it is over 34 kHz");
    for (name, top) in [
        ("rendering", over(true, 0.0)),
        ("played as rendered", over(false, 1.0)),
    ] {
        assert!(top > -40.0, "{name}, {top} dB of it is over 34 kHz");
    }
}

// A render at As playing is what is heard, to the bit, at 96 kHz,
// where playing makes things cheaper and a render at Best does not.
#[test]
fn rendering_as_playing_is_what_is_heard_to_the_bit() {
    let rate = 96_000.0f32;
    let n = rate as usize;
    let mut seed = 0x2545_F491u32;
    let busy: Vec<f32> = (0..n)
        .map(|i| {
            seed ^= seed << 13;
            seed ^= seed >> 17;
            seed ^= seed << 5;
            let t = i as f32 / rate;
            let beat = (t * 4.0).fract() / 4.0;
            let hit = (-beat * 60.0).exp() * (seed as f32 / u32::MAX as f32 - 0.5);
            let note = 0.2 * (std::f32::consts::TAU * 220.0 * t).sin();
            let top = 0.02 * (std::f32::consts::TAU * 30_000.0 * t).sin();
            hit + note + top
        })
        .collect();
    let out = |rendering: bool| {
        let mut runner = Runner::<Stillroom>::new(rate, 256);
        runner.params[RENDER] = Stillroom::PARAMS[RENDER].normalized(1.0);
        runner.set_rendering(rendering);
        runner.render(&[busy.clone(), busy.clone()], n, 256)
    };
    assert!(
        out(false) == out(true),
        "a render at As playing is not what is heard"
    );
}

// Notes that ring together and die away as strings do.
fn strings(hz: &[f32], n: usize) -> Vec<f32> {
    let wave = |hz: f32, t: f32| {
        (1..4)
            .map(|k| (std::f32::consts::TAU * hz * k as f32 * t).sin() / k as f32)
            .sum()
    };
    (0..n)
        .map(|i| {
            let t = i as f32 / RATE;
            let all: f32 = hz.iter().map(|&hz| -> f32 { wave(hz, t) }).sum();
            0.12 * all * (t / 0.003).min(1.0) * 0.5f32.powf(t / 0.7)
        })
        .collect()
}

#[test]
fn a_note_struck_again_and_a_chord_are_told_as_asked() {
    let string = strings(&[220.0], SECOND);
    let chord = strings(&[196.0, 246.9, 293.7], SECOND);
    let other = strings(&[174.6, 220.0, 261.6], SECOND);
    // How still it is a tenth of a second into the second of two sounds,
    // and at the end of it.
    let still = |settings: &[(usize, f64)], second: &[f32]| {
        let first = if second == string { &string } else { &chord };
        let all = [settings, &[(SETTLE, 500.0), (LET_GO, 60.0)]].concat();
        let mut runner = with(&all);
        let mut after = |part: &[f32]| {
            runner.render(&[part.to_vec(), part.to_vec()], part.len(), 256);
            runner.meters()[STILL]
        };
        after(first);
        (after(&second[..SECOND / 8]), after(&second[SECOND / 8..]))
    };
    assert!(still(&[], &string).0 > 0.99, "as it comes, it holds on");
    let struck = still(&[(STRUCK, 2.0)], &string);
    assert!(
        struck.0 < 0.5 && struck.1 > 0.99,
        "struck again: {struck:?}"
    );
    let chords = [(HEARS, 1.0)];
    let moved = still(&chords, &other);
    assert!(moved.0 < 0.5 && moved.1 > 0.99, "another chord: {moved:?}");
}
