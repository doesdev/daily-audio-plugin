//! What Fall In itself promises: written before the code that keeps
//! each promise.

use fall_in::law::{BAR, BOWL, DRUM, PARTIALS, WIRE, caught_at, harmonic, heard_off, ratios};
use fall_in::{
    BODY, BRIGHT, DAMP, DECAY, FallIn, HOLD, LOUD_AT, OFF_AT, OWN, PULL, RELEASE, SETTLE, STRAY,
    TOUCH,
};
use kit::{Event, Keep, Param, Plugin, Runner, Transport};
use kit_sound::{STARTERS, Sound};
use std::f64::consts::TAU;
use std::sync::Arc;

#[global_allocator]
static COUNTING: kit_test::Counting = kit_test::Counting;

const RATE: f32 = 48_000.0;
const BLOCK: usize = 256;
const ON: u8 = 0x90;
const OFF: u8 = 0x80;
// A3, whose harmonics stand 220 Hz apart.
const KEY: u8 = 57;
const HZ: f64 = 220.0;

struct Played {
    left: Vec<f32>,
    right: Vec<f32>,
    meters: Vec<f64>,
}

fn set(more: &[(usize, f64)]) -> Runner<FallIn> {
    let mut runner = Runner::<FallIn>::new(RATE, BLOCK);
    // Nothing dies early, so that every overtone can be heard.
    for &(index, plain) in [(DAMP, 0.0)].iter().chain(more) {
        let p: &Param = &FallIn::PARAMS[index];
        runner.params[index] = p.normalized(plain);
    }
    runner
}

fn play(runner: &mut Runner<FallIn>, notes: &[(f32, [u8; 3])], seconds: f32) -> Played {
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
        let mut made = [vec![0.0; n], vec![0.0; n]];
        runner.run(
            n,
            Transport::default(),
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

fn struck(velocity: u8) -> Vec<(f32, [u8; 3])> {
    vec![(0.0, [ON, KEY, velocity])]
}

fn mono(p: &Played) -> Vec<f64> {
    p.left
        .iter()
        .zip(&p.right)
        .map(|(l, r)| 0.5 * (*l as f64 + *r as f64))
        .collect()
}

fn sides(p: &Played) -> Vec<f64> {
    p.left
        .iter()
        .zip(&p.right)
        .map(|(l, r)| 0.5 * (*l as f64 - *r as f64))
        .collect()
}

// The sound near `hz`, turned down by it through a window of `ms` that
// starts at `at` seconds: its phase.
fn phase(x: &[f64], hz: f64, at: f64, ms: f64) -> f64 {
    let (from, n) = (
        (at * RATE as f64) as usize,
        (ms * RATE as f64 / 1000.0) as usize,
    );
    let (mut re, mut im) = (0.0, 0.0);
    for j in 0..n {
        let window = 1.0 - (TAU * j as f64 / n as f64).cos();
        let turn = TAU * hz * (from + j) as f64 / RATE as f64;
        re += x[from + j] * window * turn.cos();
        im -= x[from + j] * window * turn.sin();
    }
    let level = (re * re + im * im).sqrt() / n as f64;
    assert!(level > 1e-6, "nothing near {hz} Hz at {at} s");
    im.atan2(re)
}

// How fast the part of the sound near `hz` turns about `at`, in Hz.
fn pitch_near(x: &[f64], hz: f64, at: f64) -> f64 {
    let gap = 0.01;
    let turned = phase(x, hz, at + gap, 80.0) - phase(x, hz, at, 80.0);
    let turned = (turned + TAU / 2.0).rem_euclid(TAU) - TAU / 2.0;
    hz + turned / (TAU * gap)
}

// Where the loudest thing within half a note of `hz` is, in a window
// of 100 ms from `at`: looked for Hz by Hz, and between by a parabola.
fn peak_near(x: &[f64], hz: f64, at: f64) -> f64 {
    let (from, n) = ((at * RATE as f64) as usize, (RATE / 10.0) as usize);
    let level = |f: f64| {
        let (mut re, mut im) = (0.0, 0.0);
        for j in 0..n {
            let window = 1.0 - (TAU * j as f64 / n as f64).cos();
            let turn = TAU * f * j as f64 / RATE as f64;
            re += x[from + j] * window * turn.cos();
            im += x[from + j] * window * turn.sin();
        }
        re * re + im * im
    };
    let reach = (0.48 * HZ) as i32;
    let levels: Vec<f64> = (-reach..=reach).map(|d| level(hz + d as f64)).collect();
    let best = (1..levels.len() - 1)
        .max_by(|a, b| levels[*a].total_cmp(&levels[*b]))
        .unwrap();
    let (a, b, c) = (levels[best - 1], levels[best], levels[best + 1]);
    let between = 0.5 * (a - c) / (a - 2.0 * b + c);
    hz + (best as i32 - reach) as f64 + between
}

// The first moment, every 20 ms from the strike, that the overtone
// near `rung` stays within 1 Hz of it from then on.
fn caught_when(x: &[f64], rung: f64, until: f64) -> f64 {
    let times: Vec<f64> = (0..((until / 0.02) as usize))
        .map(|i| i as f64 * 0.02)
        .collect();
    let off: Vec<bool> = times
        .iter()
        .map(|t| (peak_near(x, rung, *t) - rung).abs() > 1.0)
        .collect();
    let last_off = off.iter().rposition(|o| *o).map_or(0, |i| i + 1);
    times.get(last_off).copied().unwrap_or(until)
}

fn power(x: &[f64]) -> f64 {
    x.iter().map(|s| s * s).sum::<f64>() / x.len().max(1) as f64
}

fn during(x: &[f64], from: f64, to: f64) -> &[f64] {
    &x[(from * RATE as f64) as usize..(to * RATE as f64) as usize]
}

#[test]
fn the_rule_and_the_bodies_are_the_pictures_numbers() {
    // The same numbers as `ui/test.js`.
    let bowl = ratios(BOWL);
    assert!((bowl[1] - 2.828_427).abs() < 1e-5, "{}", bowl[1]);
    assert!((bowl[2] - 5.423_261).abs() < 1e-5, "{}", bowl[2]);
    assert!(
        (ratios(BAR)[1] - 2.756_536).abs() < 1e-5,
        "{}",
        ratios(BAR)[1]
    );
    assert!(
        (ratios(BAR)[5] - 18.637_89).abs() < 1e-4,
        "{}",
        ratios(BAR)[5]
    );
    assert_eq!(ratios(DRUM)[3], 2.296);
    assert!(
        (ratios(WIRE)[3] - 4.550_372).abs() < 1e-5,
        "{}",
        ratios(WIRE)[3]
    );
    assert_eq!(harmonic(0.4), 1.0);
    assert_eq!(harmonic(5.42), 5.0);
    for (off, pull, heard) in [
        (0.42, 0.2, -0.369_324),
        (-0.42, 0.2, 0.369_324),
        (0.17, 0.2, 0.0),
        (0.3, 0.0, -0.3),
    ] {
        assert!((heard_off(off, pull) - heard).abs() < 1e-6, "{off} {pull}");
    }
    assert_eq!(caught_at(0.42, 0.2, 1.0), None);
    assert!((caught_at(-0.1, 0.4, 2.0).unwrap() - 0.5).abs() < 1e-12);
}

#[test]
fn with_no_pull_each_overtone_rings_where_the_body_puts_it() {
    let mut runner = set(&[(PULL, 0.0)]);
    let x = mono(&play(&mut runner, &struck(100), 1.5));
    for ratio in &ratios(BOWL)[1..4] {
        let heard = pitch_near(&x, ratio * HZ, 0.8);
        assert!((heard - ratio * HZ).abs() < 0.5, "{ratio}: {heard}");
    }
}

#[test]
fn under_the_full_pull_every_overtone_lands_on_its_harmonic() {
    for body in [BAR, BOWL, DRUM, WIRE] {
        let mut runner = set(&[(BODY, body as f64), (PULL, 100.0), (SETTLE, 10.0)]);
        let x = mono(&play(&mut runner, &struck(100), 1.5));
        // Whichever overtones land on a harmonic of their own, the
        // note there is the harmonic and not the body's own pitch.
        let rungs: Vec<f64> = ratios(body)[1..5].iter().map(|r| harmonic(*r)).collect();
        for (ratio, rung) in ratios(body)[1..5].iter().zip(&rungs) {
            if rungs.iter().filter(|r| *r == rung).count() > 1 || rung * HZ > 20_000.0 {
                continue;
            }
            let heard = pitch_near(&x, rung * HZ, 1.0);
            assert!(
                (heard - rung * HZ).abs() < 0.3,
                "body {body}, {ratio}: {heard}"
            );
        }
    }
}

#[test]
fn an_overtone_too_far_off_for_the_pull_beats_as_adlers_rule_says() {
    // Pull at 40% holds an overtone 0.2 of the note off its harmonic.
    let mut runner = set(&[(PULL, 40.0), (SETTLE, 10.0)]);
    let x = mono(&play(&mut runner, &struck(100), 1.5));
    let bowl = ratios(BOWL);
    // The second, 0.17 off, is caught.
    let heard = pitch_near(&x, 3.0 * HZ, 1.0);
    assert!((heard - 3.0 * HZ).abs() < 0.3, "{heard}");
    // The third, 0.42 off, is drawn nearer and never caught.
    let off = 5.0 - bowl[2];
    let want = (5.0 + heard_off(off, 0.2)) * HZ;
    let heard = pitch_near(&x, want, 1.0);
    assert!((heard - want).abs() < 1.0, "{heard} against {want}");
    assert!((heard - 5.0 * HZ).abs() > 60.0, "{heard}");
    assert!((heard - bowl[2] * HZ).abs() > 5.0, "{heard}");
}

#[test]
fn the_nearer_an_overtone_starts_the_sooner_it_is_caught() {
    let mut runner = set(&[(PULL, 100.0), (SETTLE, 2000.0), (HOLD, 0.0)]);
    let x = mono(&play(&mut runner, &struck(100), 3.5));
    let bowl = ratios(BOWL);
    let near = caught_when(&x, 3.0 * HZ, 3.0);
    let far = caught_when(&x, 5.0 * HZ, 3.0);
    assert!(near < far - 0.4, "near {near}, far {far}");
    // Each about when the rule says, the pull growing past it.
    for (rung, ratio, heard) in [(3.0, bowl[1], near), (5.0, bowl[2], far)] {
        let said = caught_at(rung - ratio, 0.5, 2.0).unwrap();
        assert!(
            (heard - said).abs() < 0.25,
            "{rung}: {heard} against {said}"
        );
    }
}

#[test]
fn a_harder_strike_holds_out_longer() {
    let when = |velocity: u8| {
        let mut runner = set(&[(PULL, 100.0), (SETTLE, 800.0), (HOLD, 100.0)]);
        let x = mono(&play(&mut runner, &struck(velocity), 4.0));
        caught_when(&x, 5.0 * HZ, 3.8)
    };
    let (soft, hard) = (when(30), when(127));
    assert!(hard > 2.0 * soft, "soft {soft}, hard {hard}");
}

#[test]
fn what_is_not_yet_caught_stands_to_the_sides_and_comes_to_the_middle() {
    let mut runner = set(&[(PULL, 100.0), (SETTLE, 1000.0), (STRAY, 100.0)]);
    let p = play(&mut runner, &struck(100), 3.0);
    let (m, s) = (mono(&p), sides(&p));
    let early = power(during(&s, 0.05, 0.3)) / power(during(&m, 0.05, 0.3));
    let late = power(during(&s, 2.5, 3.0)) / power(during(&m, 2.5, 3.0));
    assert!(early > 0.01, "early {early}");
    assert!(late < 1e-4, "late {late}");
}

#[test]
fn strays_never_touch_what_is_heard_in_mono() {
    let at = |stray: f64| {
        let mut runner = set(&[(PULL, 80.0), (STRAY, stray)]);
        let p = play(&mut runner, &struck(100), 1.0);
        (mono(&p), sides(&p))
    };
    let ((wide, wide_sides), (narrow, narrow_sides)) = (at(100.0), at(0.0));
    let most = wide
        .iter()
        .zip(&narrow)
        .map(|(a, b)| (a - b).abs())
        .fold(0.0, f64::max);
    assert!(most < 1e-6, "{most}");
    assert!(narrow_sides.iter().all(|s| *s == 0.0));
    assert!(power(&wide_sides) > 0.0);
}

#[test]
fn a_note_let_go_dies_over_release() {
    let mut runner = set(&[(RELEASE, 200.0)]);
    let notes = [(0.0, [ON, KEY, 100]), (0.5, [OFF, KEY, 0])];
    let x = mono(&play(&mut runner, &notes, 1.5));
    let held = power(during(&x, 0.4, 0.5));
    assert!(held > 1e-5, "{held}");
    assert!(power(during(&x, 1.0, 1.5)) < held * 1e-5);
}

#[test]
fn the_picture_is_told_where_each_overtone_is() {
    let bowl = ratios(BOWL);
    let mut runner = set(&[(PULL, 0.0)]);
    let free = play(&mut runner, &struck(100), 0.5);
    let off = free.meters[OFF_AT + 1] - 0.5;
    assert!((off - (bowl[1] - 3.0)).abs() < 1e-3, "{off}");
    assert!(free.meters[LOUD_AT + 1] > 0.0);
    assert!((free.meters[TOUCH] - 100.0 / 127.0).abs() < 1e-6);
    let mut runner = set(&[(PULL, 100.0), (SETTLE, 10.0)]);
    let pulled = play(&mut runner, &struck(100), 1.0);
    for k in 1..4 {
        let off = pulled.meters[OFF_AT + k] - 0.5;
        assert!(off.abs() < 1e-3, "{k}: {off}");
    }
}

// ---- a sound brought in

// How tall the sound stands at `hz`, over a tenth of a second.
fn height(x: &[f64], hz: f64, at: f64) -> f64 {
    let run = during(x, at, at + 0.1);
    let (mut re, mut im) = (0.0, 0.0);
    for (j, x) in run.iter().enumerate() {
        let window = 1.0 - (TAU * j as f64 / run.len() as f64).cos();
        let (sn, c) = (TAU * hz * j as f64 / RATE as f64).sin_cos();
        re += x * window * c;
        im += x * window * sn;
    }
    (re * re + im * im).sqrt() / run.len() as f64
}

fn with(mut runner: Runner<FallIn>, sound: &Sound) -> Runner<FallIn> {
    let keep = Arc::new(Keep::of::<FallIn>());
    keep.load(sound.parts());
    runner.keep(keep);
    runner
}

// A second of tones that fall: each its pitch, how loud and the time
// it takes to fall 60 dB.
fn falling(tones: &[(f64, f64, f64)]) -> Sound {
    let made: Vec<f64> = (0..48_000)
        .map(|i| {
            let t = i as f64 / 48_000.0;
            let one = |&(hz, gain, ring): &(f64, f64, f64)| {
                gain * (-6.907_755 * t / ring).exp() * (TAU * hz * t).sin()
            };
            tones.iter().map(one).sum()
        })
        .collect();
    Sound::new("Made", &made).expect("a sound")
}

// On no harmonic of the first: 2.3 and 3.6 of it.
fn odd() -> Sound {
    falling(&[(500.0, 1.0, 1.0), (1150.0, 0.5, 0.5), (1800.0, 0.25, 1.0)])
}

// Bright and Damp where a sound keeps its own balance and its rings.
const ITS_OWN: [(usize, f64); 3] = [(OWN, 1.0), (DAMP, 40.0), (PULL, 0.0)];

#[test]
fn own_strikes_the_body_while_there_is_no_sound() {
    let of = |own: f64| play(&mut set(&[(OWN, own)]), &struck(100), 0.5).left;
    assert!(of(0.0).iter().any(|x| *x != 0.0));
    assert_eq!(of(1.0), of(0.0));
}

#[test]
fn a_sound_changes_nothing_until_it_is_struck() {
    let without = play(&mut set(&[]), &struck(100), 0.5).left;
    let mut runner = with(set(&[]), &odd());
    assert_eq!(play(&mut runner, &struck(100), 0.5).left, without);
}

#[test]
fn a_sound_struck_has_its_own_pitches_and_levels_on_the_key() {
    let mut runner = with(set(&ITS_OWN), &odd());
    // As hard as a strike is that leaves Bright where it is.
    let x = mono(&play(&mut runner, &struck(76), 1.0));
    let first = height(&x, HZ, 0.05);
    for (ratio, gain) in [(2.3, 0.5), (3.6, 0.25)] {
        let heard = pitch_near(&x, ratio * HZ, 0.1);
        assert!(
            (heard / (ratio * HZ) - 1.0).abs() < 0.002,
            "{ratio}: {heard} Hz"
        );
        let loud = 20.0 * (height(&x, ratio * HZ, 0.05) / first / gain).log10();
        assert!(loud.abs() < 1.5, "{ratio}: {loud} dB from its own");
    }
}

#[test]
fn an_overtone_that_rang_half_as_long_does_when_it_is_struck() {
    let more = [ITS_OWN.as_slice(), &[(DECAY, 2.0)]].concat();
    let mut runner = with(set(&more), &odd());
    let x = mono(&play(&mut runner, &struck(76), 1.2));
    let fell = |ratio: f64| {
        let at = |t: f64| height(&x, ratio * HZ, t);
        20.0 * (at(0.1) / at(0.6)).log10()
    };
    // Half a second of a Decay of two is 15 dB of the 60.
    for (ratio, want) in [(1.0, 15.0), (2.3, 30.0), (3.6, 15.0)] {
        assert!(
            (fell(ratio) - want).abs() < 1.5,
            "{ratio}: {} dB",
            fell(ratio)
        );
    }
}

#[test]
fn a_sound_struck_falls_in_as_a_body_does() {
    let more = [(OWN, 1.0), (PULL, 100.0), (SETTLE, 200.0), (HOLD, 0.0)];
    let mut runner = with(set(&more), &odd());
    let x = mono(&play(&mut runner, &struck(100), 1.5));
    for rung in [2.0, 4.0] {
        let heard = pitch_near(&x, rung * HZ, 1.0);
        assert!(
            (heard / (rung * HZ) - 1.0).abs() < 1e-3,
            "{rung}: {heard} Hz"
        );
    }
}

#[test]
fn bright_and_damp_still_shape_a_sound() {
    let third = |more: &[(usize, f64)], at: f64| {
        let more = [ITS_OWN.as_slice(), more].concat();
        let x = mono(&play(&mut with(set(&more), &odd()), &struck(76), 1.0));
        height(&x, 3.6 * HZ, at) / height(&x, HZ, at)
    };
    assert!(third(&[(BRIGHT, 100.0)], 0.05) > 1.5 * third(&[(BRIGHT, 20.0)], 0.05));
    assert!(third(&[(DAMP, 0.0)], 0.8) > 1.2 * third(&[(DAMP, 100.0)], 0.8));
}

#[test]
fn every_sound_struck_is_about_as_loud_as_a_bowl() {
    let loud = |own: f64, sound: &Sound| {
        let x = mono(&play(
            &mut with(set(&[(OWN, own)]), sound),
            &struck(100),
            0.5,
        ));
        10.0 * power(during(&x, 0.01, 0.11)).log10()
    };
    for one in &STARTERS {
        let sound = one.sound();
        let by = loud(1.0, &sound) - loud(0.0, &sound);
        println!("{}: {by:.1} dB", one.name);
        assert!(by.abs() < 6.0, "{}: {by} dB", one.name);
    }
}

#[test]
fn the_page_takes_the_same_overtones_from_a_sound() {
    // Heard most first, as a sound has them; the same numbers are in
    // ui/test.js.
    let mode = |ratio: f64| kit_dsp::Mode {
        ratio,
        gain: 1.0,
        ring: 1.0,
    };
    let modes: Vec<_> = (0..14).map(|k| mode(3.5 - 0.25 * k as f64)).collect();
    let own = fall_in::law::own(&modes);
    assert_eq!(own.len(), PARTIALS);
    let got = own.map(|one| one.ratio);
    let want: [f64; PARTIALS] = std::array::from_fn(|k| 0.75 + 0.25 * k as f64);
    assert_eq!(got, want);
}

#[test]
fn a_note_rings_on_as_struck_when_the_sound_is_taken_out() {
    let of = |taken: bool| {
        let keep = Arc::new(Keep::of::<FallIn>());
        keep.load(odd().parts());
        let mut runner = set(&ITS_OWN);
        runner.keep(keep.clone());
        let mut all = play(&mut runner, &struck(100), 0.2).left;
        if taken {
            keep.remove(kit_sound::PART);
        }
        all.extend(play(&mut runner, &[], 0.3).left);
        // The next key strikes the body, there being no sound now.
        let next = play(&mut runner, &struck(100), 0.3).left;
        (all, next)
    };
    let (kept, again) = of(false);
    let (taken, body) = of(true);
    assert!(kept.iter().any(|x| *x != 0.0));
    assert_eq!(taken, kept);
    assert_ne!(again, body);
}

// `keys` ringing at once, on a sound with as many overtones as a key
// strikes.
fn full(rate: f32, block: usize, keys: u8) -> Runner<FallIn> {
    let sound = (STARTERS.iter().map(|one| one.sound()))
        .max_by_key(|sound| sound.body.modes.len())
        .expect("a sound");
    assert!(sound.body.modes.len() >= PARTIALS);
    let mut runner = Runner::<FallIn>::new(rate, block);
    for (index, plain) in [(OWN, 1.0), (DECAY, 30.0), (STRAY, 100.0)] {
        runner.params[index] = FallIn::PARAMS[index].normalized(plain);
    }
    let mut runner = with(runner, &sound);
    for key in 0..keys {
        let data = [ON, 36 + 2 * key, 100];
        runner.push(Event { offset: 0, data });
    }
    runner
}

#[test]
fn a_sound_struck_allocates_nothing() {
    let mut runner = full(RATE, BLOCK, 12);
    let mut left = 0;
    let made = kit_test::allocations(|| {
        for block in 0..200u32 {
            if block % 20 == 0 {
                let data = [ON, 40 + block as u8 / 4, 100];
                runner.push(Event { offset: 3, data });
            }
            runner.run(
                BLOCK,
                Transport::default(),
                |_, _, into| into.fill(0.0),
                |_, _, from| left += from.len(),
                |_| {},
            );
        }
    });
    assert!(left > 0);
    assert_eq!(made, 0, "allocations or frees");
}
