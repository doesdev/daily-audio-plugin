//! What Tickler itself promises: a valve tank that chokes itself and
//! builds again, which builds sooner the more of the track there is
//! at its pitch, is held up by enough of it, and stops when the track
//! does. Written before the code that keeps each promise.

use kit::{Param, Plugin, Runner};
use kit_dsp::{TubeShape, ValveLoop};
use kit_test::signals;
use tickler::{
    AERIAL, CHARGE, GAIN_IN, HEARD, HEARD_AT, LEAK, MATCH, MIX, OUTPUT, OVERSAMPLING, REGEN, RING,
    SPREAD, TIE, TUNED, Tickler, tuned_q,
};

const RATE: f32 = 48_000.0;
const BLOCK: usize = 256;
// Oversampling off: the loop at the host's own rate.
const OFF: f64 = 1.0;

fn with(settings: &[(usize, f64)]) -> Runner<Tickler> {
    let mut runner = Runner::<Tickler>::new(RATE, BLOCK);
    for &(index, plain) in settings {
        let p: &Param = &Tickler::PARAMS[index];
        runner.params[index] = p.normalized(plain);
    }
    runner.settle();
    runner
}

// The tank alone: no Mix, no trim, no matching, the two sides apart.
fn wet(more: &[(usize, f64)]) -> Vec<(usize, f64)> {
    let mut settings = vec![
        (MIX, 100.0),
        (OUTPUT, 0.0),
        (GAIN_IN, 0.0),
        (MATCH, 0.0),
        (OVERSAMPLING, OFF),
        (TIE, 0.0),
        (SPREAD, 0.0),
    ];
    settings.extend_from_slice(more);
    settings
}

fn tone(hz: f64, db: f64, seconds: f64) -> Vec<f32> {
    let level = 10f64.powf(db / 20.0);
    (0..(seconds * RATE as f64) as usize)
        .map(|i| (level * (std::f64::consts::TAU * hz * i as f64 / RATE as f64).sin()) as f32)
        .collect()
}

fn both(runner: &mut Runner<Tickler>, input: &[f32]) -> [Vec<f32>; 2] {
    let sides = [input.to_vec(), input.to_vec()];
    let mut out = runner.render(&sides, input.len(), BLOCK);
    let right = out.remove(1);
    [out.remove(0), right]
}

fn rms(x: &[f32]) -> f64 {
    (x.iter().map(|s| (*s as f64).powi(2)).sum::<f64>() / x.len() as f64).sqrt()
}

// How the tank swings: its envelope, falling over 20 ms.
fn envelope(x: &[f32]) -> Vec<f64> {
    let fall = (-1.0 / (0.02 * RATE as f64)).exp();
    let mut env = 0.0f64;
    x.iter()
        .map(|s| {
            env = (*s as f64).abs().max(env * fall);
            env
        })
        .collect()
}

// After the first second: how many times a second the swing builds
// past half its most from under a tenth of it, and the least it falls
// to as a part of the most.
fn pace(x: &[f32]) -> (f64, f64) {
    let env = envelope(x);
    let tail = &env[RATE as usize..];
    let most = tail.iter().copied().fold(0.0, f64::max);
    let least = tail.iter().copied().fold(f64::MAX, f64::min);
    // A swing already up when the count starts is not a build.
    let (mut builds, mut up) = (0, true);
    for e in tail {
        if !up && *e > 0.5 * most {
            builds += 1;
            up = true;
        }
        if up && *e < 0.1 * most {
            up = false;
        }
    }
    let seconds = tail.len() as f64 / RATE as f64;
    (builds as f64 / seconds, least / most.max(1e-12))
}

fn pace_of(settings: &[(usize, f64)], hz: f64, db: f64) -> (f64, f64) {
    let mut runner = with(&wet(settings));
    pace(&both(&mut runner, &tone(hz, db, 7.0))[0])
}

#[test]
fn it_is_the_kits_valve_loop_sample_for_sample() {
    let mut runner = with(&wet(&[]));
    // A tone and a little noise, never silent, so the valve is never
    // let go.
    let mut noise = signals::noise(3);
    let sound: Vec<f32> = tone(220.0, -30.0, 2.0)
        .iter()
        .map(|x| x + 0.01 * noise())
        .collect();
    let ours = both(&mut runner, &sound);
    let late = runner.latency() as usize;
    let mut lp = ValveLoop::new(RATE, 0x9E37_79B9);
    lp.set_note(220.0, 15.0);
    lp.set_grid(0.15, 0.002, 0.0);
    lp.set_tube(TubeShape::default(), kit_dsp::PLAYING_TURNS);
    // The Mix eases from where it starts to all of the tank over its
    // first few milliseconds; after that it is the tank alone.
    let eased = RATE as usize / 10;
    for (i, x) in sound.iter().enumerate().take(sound.len() - late) {
        let want = HEARD_AT * lp.next((x * AERIAL) as f64, 5.0) as f32;
        let got = ours[0][i + late];
        if i < eased {
            continue;
        }
        assert!(
            (want - got).abs() < 1e-4,
            "sample {i}: {got}, the kit's {want}"
        );
    }
}

#[test]
fn played_its_note_it_pulses_sooner_than_played_another_as_loud() {
    // Tuned to, a tone at its pitch, and one as loud two octaves away.
    let cases = [
        (220.0, 220.0, 880.0),
        (440.0, 440.0, 110.0),
        (110.0, 110.0, 440.0),
    ];
    for (tuned, on, off) in cases {
        let settings = [(TUNED, tuned)];
        let (hurried, _) = pace_of(&settings, on, -30.0);
        let (own, _) = pace_of(&settings, off, -30.0);
        assert!(
            own > 1.0,
            "tuned to {tuned}, its own pace is {own} a second"
        );
        assert!(
            hurried > own * 1.25,
            "tuned to {tuned}: {hurried} a second at its pitch, {own} at {off} Hz"
        );
    }
}

#[test]
fn the_more_of_its_note_the_sooner_each_pulse_comes() {
    let quiet = pace_of(&[], 220.0, -50.0).0;
    let louder = pace_of(&[], 220.0, -20.0).0;
    assert!(louder > quiet * 1.1, "{louder} a second, {quiet} quieter");
}

#[test]
fn between_pulses_it_falls_nearly_silent() {
    let (_, least) = pace_of(&[], 880.0, -30.0);
    assert!(least < 0.02, "it falls to {least} of its most");
}

#[test]
fn enough_of_its_note_holds_it_up_where_as_much_elsewhere_does_not() {
    let (_, held) = pace_of(&[], 220.0, -6.0);
    let (_, elsewhere) = pace_of(&[], 880.0, -6.0);
    assert!(held > 0.05, "at its pitch it falls to {held} of its most");
    assert!(
        elsewhere < 0.03,
        "two octaves up it falls to {elsewhere} of its most"
    );
}

#[test]
fn under_the_edge_it_only_rings_with_the_track() {
    let settings = wet(&[(REGEN, 80.0)]);
    let ring = |hz: f64| {
        let mut runner = with(&settings);
        let out = both(&mut runner, &tone(hz, -20.0, 2.0));
        (rms(&out[0][RATE as usize..]), pace(&out[0]).0)
    };
    let (on, pulses) = ring(220.0);
    let (off, _) = ring(880.0);
    assert!(on > 4.0 * off, "at its pitch {on}, two octaves up {off}");
    assert!(pulses <= 0.5, "it pulses {pulses} a second");
}

#[test]
fn when_the_track_stops_the_pulses_stop() {
    let mut runner = with(&wet(&[]));
    let mut sound = tone(880.0, -30.0, 1.0);
    sound.extend(std::iter::repeat_n(0.0, 3 * RATE as usize));
    let out = both(&mut runner, &sound);
    let last = &out[0][3 * RATE as usize..];
    let left = rms(last);
    assert!(left < 1e-4, "a second after it should be quiet: {left}");
    // And it was pulsing while the track played.
    let playing = rms(&out[0][..RATE as usize]);
    assert!(playing > 0.01, "while the track played: {playing}");
}

#[test]
fn with_matching_on_what_goes_out_is_as_loud_as_what_came_in() {
    let settings = [(MATCH, 1.0), (MIX, 50.0), (OVERSAMPLING, OFF)];
    let mut runner = with(&settings);
    let sound: Vec<f32> = signals::sung(RATE).iter().map(|x| x * 0.5).collect();
    let out = both(&mut runner, &sound);
    let half = sound.len() / 2;
    let (came, went) = (rms(&sound[half..]), rms(&out[0][half..]));
    let off = 20.0 * (went / came).log10();
    assert!(off.abs() < 1.5, "{off:.2} dB from what came in");
}

// How alike the two sides' pulses are: the correlation of their
// envelopes after the first second.
fn alike(settings: &[(usize, f64)]) -> f64 {
    let mut runner = with(&wet(settings));
    let out = both(&mut runner, &tone(880.0, -30.0, 7.0));
    let (l, r) = (envelope(&out[0]), envelope(&out[1]));
    let (l, r) = (&l[RATE as usize..], &r[RATE as usize..]);
    let mean = |x: &[f64]| x.iter().sum::<f64>() / x.len() as f64;
    let (ml, mr) = (mean(l), mean(r));
    let (mut lr, mut ll, mut rr) = (0.0, 0.0, 0.0);
    for (a, b) in l.iter().zip(r) {
        lr += (a - ml) * (b - mr);
        ll += (a - ml).powi(2);
        rr += (b - mr).powi(2);
    }
    lr / (ll * rr).sqrt().max(1e-12)
}

#[test]
fn tied_the_sides_pulse_as_one_and_spread_apart_they_drift() {
    let tied = alike(&[(TIE, 60.0), (SPREAD, 0.0)]);
    let apart = alike(&[(TIE, 0.0), (SPREAD, 100.0)]);
    assert!(tied > 0.9, "tied, the sides go together by {tied}");
    assert!(apart < 0.3, "apart, the sides go together by {apart}");
}

#[test]
fn its_meter_says_how_much_of_the_track_is_at_its_pitch() {
    let heard = |hz: f64| {
        let mut runner = with(&wet(&[]));
        both(&mut runner, &tone(hz, -20.0, 1.0));
        runner.meters()[HEARD]
    };
    let (on, off) = (heard(220.0), heard(880.0));
    assert!(
        on > 0.0 && off < on,
        "at its pitch {on}, two octaves up {off}"
    );
    let (on_db, off_db) = (
        kit::level::fraction_to_db(on),
        kit::level::fraction_to_db(off),
    );
    assert!(
        on_db - off_db > 12.0,
        "at its pitch {on_db} dB, two octaves up {off_db}"
    );
}

// The picture draws the tank's tuning by the same sum: `ui/test.js`
// holds the page to these same numbers.
#[test]
fn the_tanks_tuning_is_the_one_the_picture_draws() {
    for (ring, hz, q) in [
        (15.0, 220.0, 2.0),
        (40.0, 440.0, 8.0045),
        (100.0, 1000.0, 45.479),
    ] {
        let got = tuned_q(ring, hz);
        assert!(
            (got - q).abs() < 1e-3,
            "ring {ring} at {hz}: {got}, not {q}"
        );
    }
}

#[test]
fn ring_and_leak_and_charge_are_quenchs_own() {
    // Linked to Quench by key, the same words mean the same thing.
    for (index, key) in [
        (REGEN, "regen"),
        (LEAK, "leak"),
        (CHARGE, "charge"),
        (RING, "ring"),
    ] {
        assert_eq!(Tickler::PARAMS[index].key, key);
    }
}
