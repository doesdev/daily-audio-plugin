//! What Kit Room promises: that it is the kit's reverb and nothing
//! else. Written before the code that keeps each promise.

use kit::{Param, Plugin, Runner};
use kit_dsp::{Reverb, Room};
use kit_room::{DECAY, FREEZE, KitRoom, MIX, OUTPUT, SIZE, WANDER};
use kit_room::{PLAYED, PREDELAY, RENDER};
use kit_test::signals;

const RATE: f32 = 48_000.0;

fn with(settings: &[(usize, f64)]) -> Runner<KitRoom> {
    let mut runner = Runner::<KitRoom>::new(RATE, 256);
    for &(index, plain) in settings {
        let p: &Param = &KitRoom::PARAMS[index];
        runner.params[index] = p.normalized(plain);
    }
    runner
}

// Half a second of silence the plugin is run for first, so that its
// settings have been eased to.
const LEAD: usize = RATE as usize / 2;

// Both channels out for a sound on both sides, then `after` seconds
// of silence for the room to ring into.
fn rung(runner: &mut Runner<KitRoom>, input: &[f32], after: f32) -> (Vec<f32>, Vec<f32>) {
    let lead = vec![vec![0.0; LEAD]; 2];
    runner.render(&lead, LEAD, 256);
    let whole: Vec<f32> = input
        .iter()
        .copied()
        .chain(vec![0.0; (after * RATE) as usize])
        .collect();
    let mut out = runner.render(&[whole.clone(), whole.clone()], whole.len(), 256);
    let right = out.remove(1);
    (out.remove(0), right)
}

fn rms(x: &[f32]) -> f32 {
    (x.iter().map(|s| s * s).sum::<f32>() / x.len().max(1) as f32).sqrt()
}

fn db(ratio: f32) -> f32 {
    20.0 * ratio.max(1e-12).log10()
}

// A tenth of a second of a tone, which then stops dead.
fn burst(hz: f32) -> Vec<f32> {
    signals::sine(RATE, 0.1, hz, 0.5)
}

// How many dB a room's tail falls between two stretches a second
// apart, after a burst at `hz`.
fn falls(settings: &[(usize, f64)], hz: f32) -> f32 {
    let (left, _) = rung(&mut with(settings), &burst(hz), 2.0);
    // The level round that pitch in a quarter of a second: the burst
    // starts and stops dead, which rings every pitch a little, and
    // those ring for their own times. Forty-one pitches within a
    // sixth either side are taken together, since any one pitch of a
    // room's tail comes and goes by chance.
    let at = |from: f32| {
        let start = (from * RATE) as usize;
        let part = &left[start..start + (0.25 * RATE) as usize];
        let power: f64 = (-20..=20)
            .map(|k| {
                let w = std::f32::consts::TAU * hz * (1.0 + k as f32 / 120.0) / RATE;
                let (re, im) =
                    part.iter()
                        .enumerate()
                        .fold((0.0f64, 0.0f64), |(re, im), (i, s)| {
                            let (sin, cos) = (w * i as f32).sin_cos();
                            (re + (*s * cos) as f64, im + (*s * sin) as f64)
                        });
                re * re + im * im
            })
            .sum();
        power.sqrt() as f32
    };
    db(at(0.4) / at(1.4))
}

// The five times, in the plugin's terms.
fn times(secs: [f64; 5]) -> Vec<(usize, f64)> {
    secs.iter()
        .enumerate()
        .map(|(k, s)| (DECAY + k, *s))
        .collect()
}

#[test]
fn it_is_the_kit_s_reverb_sample_for_sample() {
    // The plugin with Mix full and its output at nought, against
    // `kit_dsp::Reverb` set the same and fed the same.
    let input = signals::sung(RATE);
    let settings = [
        times([3.1, 2.6, 1.9, 1.2, 0.6]),
        vec![(SIZE, 140.0), (WANDER, 30.0), (MIX, 100.0), (OUTPUT, 0.0)],
    ]
    .concat();
    let (left, right) = rung(&mut with(&settings), &input, 0.5);

    let mut reverb = Reverb::new(RATE);
    reverb.set(&Room {
        size: 1.4,
        decay: [3.1, 2.6, 1.9, 1.2, 0.6].into(),
        wander: 0.3,
        frozen: false,
    });
    // The plugin ran half a second of silence first, as `rung` does.
    (0..LEAD).for_each(|_| {
        reverb.next(0.0, 0.0);
    });
    let padded = input.iter().copied().chain(vec![0.0; RATE as usize / 2]);
    let own: Vec<(f32, f32)> = padded.map(|x| reverb.next(x, x)).collect();
    let worst = own
        .iter()
        .zip(left.iter().zip(&right))
        .map(|((l, r), (a, b))| (l - a).abs().max((r - b).abs()))
        .fold(0.0f32, f32::max);
    assert!(worst < 1e-5, "off the kit's reverb by up to {worst}");
}

#[test]
fn each_pitch_rings_for_the_time_it_is_given() {
    // A tail that takes T seconds to fall 60 dB falls 60 / T in one.
    // Within a fifth: this is two quarter seconds of one tail, a
    // rough rule to check each setting reaches its own pitch. The
    // kit's own tests hold the room's times far closer, and the test
    // above holds this plugin to the kit's room.
    for (hz, secs) in [
        (250.0, 1.5),
        (250.0, 4.0),
        (1000.0, 2.0),
        (4000.0, 1.0),
        (4000.0, 3.0),
    ] {
        let settings = [times([secs; 5]), vec![(MIX, 100.0)]].concat();
        let got = falls(&settings, hz);
        let want = 60.0 / secs as f32;
        assert!(
            (got / want - 1.0).abs() < 0.2,
            "{hz} Hz set to {secs} s fell {got} dB in a second, not {want}"
        );
    }
}

#[test]
fn a_dark_room_loses_its_top_first() {
    // Long at the bottom and short at the top: a low burst is still
    // ringing when a high one has gone.
    let settings = [times([4.0, 4.0, 2.5, 1.0, 0.5]), vec![(MIX, 100.0)]].concat();
    let (low, high) = (falls(&settings, 250.0), falls(&settings, 4000.0));
    assert!((low - 15.0).abs() < 3.0, "250 Hz fell {low} dB in a second");
    assert!(
        (high - 60.0).abs() < 9.0,
        "4 kHz fell {high} dB in a second"
    );
}

#[test]
fn frozen_the_room_holds_what_is_in_it_and_takes_nothing_in() {
    let mut runner = with(&[(MIX, 100.0)]);
    let noise = signals::white(RATE, 1.0);
    runner.render(&[noise.clone(), noise.clone()], noise.len(), 256);
    runner.params[FREEZE] = 1.0;
    let silence = vec![vec![0.0; RATE as usize * 2]; 2];
    let first = rms(&runner.render(&silence, silence[0].len(), 256)[0]);
    // Loud noise now goes in: none of it should be heard.
    let loud: Vec<f32> = noise.iter().map(|x| x * 4.0).collect();
    runner.render(&[loud.clone(), loud], noise.len(), 256);
    let last = rms(&runner.render(&silence, silence[0].len(), 256)[0]);
    assert!(first > 1e-3, "nothing was held: {first}");
    assert!(
        db(last / first).abs() < 0.5,
        "held, it moved {} dB",
        db(last / first)
    );
}

#[test]
fn with_no_mix_the_sound_goes_out_as_it_came_in() {
    let input = signals::sung(RATE);
    let (left, _) = rung(&mut with(&[(MIX, 0.0), (OUTPUT, 0.0)]), &input, 0.0);
    let worst = left
        .iter()
        .zip(&input)
        .map(|(a, b)| (a - b).abs())
        .fold(0.0f32, f32::max);
    assert!(worst < 1e-6, "off the dry signal by up to {worst}");
}

#[test]
fn silence_in_is_silence_out_and_the_host_is_told_how_long_it_rings() {
    let mut runner = with(&times([1.0, 7.5, 2.0, 1.0, 0.5]));
    let silence = vec![vec![0.0; 4800]; 2];
    let out = runner.render(&silence, 4800, 256);
    assert!(out[0].iter().all(|s| *s == 0.0));
    // The longest of the five, in samples.
    runner.settle();
    assert_eq!(runner.tail(), (7.5 * RATE) as u32);
    assert_eq!(runner.latency(), 0);
}

// ---- the equalisers, before the room and after it

use kit::{
    EQ_BAND_SETTINGS, EQ_FOLLOWS, EQ_GAIN, EQ_HZ, EQ_ON, EQ_RANGE, EQ_SHAPE, EQ_SLOPE, EQ_THRESHOLD,
};
use kit_room::{MOVED_AFTER, POST, PRE};

// The settings of band `n` (from 0) of the equaliser that starts at
// `first`: on, and whatever `more` says, each by which setting of the
// band it is.
fn band(first: usize, n: usize, more: &[(usize, f64)]) -> Vec<(usize, f64)> {
    let at = first + n * EQ_BAND_SETTINGS;
    std::iter::once((at + EQ_ON, 1.0))
        .chain(more.iter().map(|&(field, plain)| (at + field, plain)))
        .collect()
}

// How loud the room rings, in dB, after a burst at `hz` has stopped,
// all of it the room (`MIX` at 100).
fn ring_db(settings: &[(usize, f64)], hz: f32) -> f32 {
    let all: Vec<(usize, f64)> = settings.iter().copied().chain([(MIX, 100.0)]).collect();
    let tone = burst(hz);
    let (left, _) = rung(&mut with(&all), &tone, 0.5);
    db(rms(&left[tone.len()..]))
}

const LOW_CUT: f64 = 3.0;
const HIGH_CUT: f64 = 4.0;
// 24 dB an octave, as the list of slopes counts it.
const STEEP: f64 = 3.0;

#[test]
fn a_low_cut_before_the_room_keeps_the_bass_out_of_it() {
    let cut = band(
        PRE,
        0,
        &[(EQ_SHAPE, LOW_CUT), (EQ_HZ, 500.0), (EQ_SLOPE, STEEP)],
    );
    let bass = ring_db(&[], 60.0) - ring_db(&cut, 60.0);
    let top = ring_db(&[], 4000.0) - ring_db(&cut, 4000.0);
    assert!(bass > 30.0, "the bass rings {bass} dB less");
    assert!(top.abs() < 1.0, "the top is moved by {top} dB");
}

#[test]
fn a_high_cut_after_the_room_darkens_what_comes_out_of_it() {
    let cut = band(
        POST,
        0,
        &[(EQ_SHAPE, HIGH_CUT), (EQ_HZ, 800.0), (EQ_SLOPE, STEEP)],
    );
    let top = ring_db(&[], 6000.0) - ring_db(&cut, 6000.0);
    let low = ring_db(&[], 200.0) - ring_db(&cut, 200.0);
    assert!(top > 30.0, "the top rings {top} dB less");
    assert!(low.abs() < 1.0, "the low middle is moved by {low} dB");
}

#[test]
fn the_equalisers_work_on_the_room_and_leave_the_sound_itself_alone() {
    // With none of the room in the Mix, what comes out is what went
    // in, whatever the equalisers are set to.
    let mut cuts = band(PRE, 0, &[(EQ_GAIN, -18.0), (EQ_HZ, 1000.0)]);
    cuts.extend(band(POST, 0, &[(EQ_GAIN, -18.0), (EQ_HZ, 1000.0)]));
    cuts.push((MIX, 0.0));
    let tone = signals::sine(RATE, 0.5, 1000.0, 0.5);
    let (left, _) = rung(&mut with(&cuts), &tone, 0.0);
    let moved = db(rms(&left[4800..]) / rms(&tone[4800..]));
    assert!(moved.abs() < 0.1, "the dry sound is moved by {moved} dB");
}

#[test]
fn a_band_that_follows_the_level_says_how_far_it_has_moved() {
    let settings = band(
        POST,
        0,
        &[
            (EQ_HZ, 1000.0),
            (EQ_FOLLOWS, 1.0),
            (EQ_THRESHOLD, -70.0),
            (EQ_RANGE, -12.0),
        ],
    );
    let mut all = settings.clone();
    all.push((MIX, 100.0));
    let mut runner = with(&all);
    let tone = signals::sine(RATE, 1.0, 1000.0, 0.5);
    rung(&mut runner, &tone, 0.0);
    let moved = runner.meters()[MOVED_AFTER];
    assert!(
        moved < 0.45,
        "its meter reads {moved}, and half is not moved"
    );
    // A band that does not follow has not moved.
    assert!((runner.meters()[MOVED_AFTER + 1] - 0.5).abs() < 1e-6);
}

// Playing at 96 kHz it is the kit's room, run at half the rate; in a
// render, or played As rendered, it is the kit's room run whole, sample
// for sample every way.
#[test]
fn rendering_or_asked_to_it_is_the_kit_s_room_run_whole_and_playing_halved() {
    let rate = 96_000.0;
    let input = signals::sung(rate);
    let room = Room {
        size: 1.4,
        decay: [3.1, 2.6, 1.9, 1.2, 0.6].into(),
        wander: 0.3,
        frozen: false,
    };
    for (rendering, played) in [(false, 0.0), (true, 0.0), (false, 1.0)] {
        let mut runner = Runner::<KitRoom>::new(rate, 256);
        let settings = [
            times([3.1, 2.6, 1.9, 1.2, 0.6]),
            vec![(SIZE, 140.0), (WANDER, 30.0), (MIX, 100.0), (OUTPUT, 0.0)],
        ]
        .concat();
        for (index, plain) in settings {
            runner.params[index] = KitRoom::PARAMS[index].normalized(plain);
        }
        runner.params[PLAYED] = played;
        runner.set_rendering(rendering);
        runner.settle();
        let lead = rate as usize / 2;
        runner.render(&[vec![0.0; lead], vec![0.0; lead]], lead, 256);
        let whole: Vec<f32> = input.iter().copied().chain(vec![0.0; lead]).collect();
        let out = runner.render(&[whole.clone(), whole.clone()], whole.len(), 256);

        let mut reverb = match rendering || played > 0.5 {
            true => Reverb::whole(rate),
            false => Reverb::new(rate),
        };
        reverb.set(&room);
        (0..lead).for_each(|_| {
            reverb.next(0.0, 0.0);
        });
        let worst = whole
            .iter()
            .zip(&out[0])
            .map(|(x, got)| (reverb.next(*x, *x).0 - got).abs())
            .fold(0.0f32, f32::max);
        assert!(
            worst < 1e-5,
            "rendering {rendering}, played {played}: off by up to {worst}"
        );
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
        let mut runner = Runner::<KitRoom>::new(rate, 256);
        runner.params[RENDER] = KitRoom::PARAMS[RENDER].normalized(1.0);
        runner.set_rendering(rendering);
        runner.render(&[busy.clone(), busy.clone()], n, 256)
    };
    assert!(
        out(false) == out(true),
        "a render at As playing is not what is heard"
    );
}

// ---- the predelay

#[test]
fn it_opens_with_no_predelay_so_a_project_saved_before_there_was_one_sounds_as_it_did() {
    // A setting a project says nothing of is at its default. And it
    // is last, with the next id, so no setting from before has moved.
    let p = &KitRoom::PARAMS[PREDELAY];
    assert_eq!((p.key, p.id), ("predelay", 29));
    assert_eq!(p.plain(p.normalized(p.default)), 0.0);
    assert_eq!(PREDELAY, KitRoom::PARAMS.len() - 1);
    assert_eq!(
        [RENDER, PLAYED].map(|i| KitRoom::PARAMS[i].id),
        [27, 28],
        "a setting from before has moved"
    );
}

#[test]
fn the_predelay_is_the_kit_s_sample_for_sample_at_every_rate() {
    for rate in [44_100.0, 48_000.0, 96_000.0, 192_000.0] {
        for rendering in [false, true] {
            let mut runner = Runner::<KitRoom>::new(rate, 256);
            for (index, plain) in [(MIX, 100.0), (OUTPUT, 0.0), (PREDELAY, 85.0)] {
                runner.params[index] = KitRoom::PARAMS[index].normalized(plain);
            }
            runner.set_rendering(rendering);
            runner.settle();
            let input = &signals::sung(rate)[..rate as usize];
            let out = runner.render(&[input.to_vec(), input.to_vec()], input.len(), 256);

            let mut reverb = match rendering {
                true => Reverb::whole(rate),
                false => Reverb::new(rate),
            };
            let secs: [f32; 5] = std::array::from_fn(|k| KitRoom::PARAMS[DECAY + k].default as f32);
            reverb.set(&Room {
                decay: secs.into(),
                ..Room::default()
            });
            reverb.set_predelay(85.0);
            let (mut worst, mut loudest) = (0.0f32, 0.0f32);
            for (x, got) in input.iter().zip(&out[0]) {
                let want = reverb.next(*x, *x).0;
                worst = worst.max((want - got).abs());
                loudest = loudest.max(want.abs());
            }
            assert!(loudest > 0.01, "{rate}: nothing to compare");
            assert!(
                worst < 1e-5,
                "{rate}, rendering {rendering}: off by up to {worst}"
            );
        }
    }
}

#[test]
fn the_predelay_moves_the_room_and_leaves_the_sound_itself_where_it_was() {
    // A click at half Mix: the click comes out where it went in, and
    // the room 100 ms further off than it was. The host is told of no
    // latency, since the sound itself has none.
    let click: Vec<f32> = std::iter::once(0.5)
        .chain(vec![0.0; RATE as usize / 2])
        .collect();
    let first = |predelay: f64| {
        let mut runner = with(&[(MIX, 50.0), (PREDELAY, predelay)]);
        let (left, _) = rung(&mut runner, &click, 0.0);
        assert_eq!(runner.latency(), 0);
        assert!(left[0].abs() > 0.1, "the click itself is {}", left[0]);
        1 + left[1..].iter().position(|s| s.abs() > 1e-6).unwrap()
    };
    assert_eq!(first(100.0) - first(0.0), RATE as usize / 10);
}

#[test]
fn the_host_is_told_the_predelay_is_part_of_how_long_it_rings() {
    let mut runner = with(&[(DECAY + 1, 7.5), (PREDELAY, 200.0)]);
    runner.settle();
    let want = 7.7 * RATE;
    assert!(
        (runner.tail() as f32 - want).abs() < 2.0,
        "told {}, not {want}",
        runner.tail()
    );
}
