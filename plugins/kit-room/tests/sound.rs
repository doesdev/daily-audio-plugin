//! What Kit Room promises: that it is the kit's reverb and nothing
//! else. Written before the code that keeps each promise.

use kit::{Param, Plugin, Runner};
use kit_dsp::{Decay, NEAREST, Plan, Point, Reverb, Room, Shape, Stands, Style, Svf};
use kit_room::{BACK, BANDS, DISTANCE, DUCK, GATE, PITCH, PLAYED, PREDELAY, RENDER, WIDE};
use kit_room::{BREADTH, CLOSE, POINTS, SWELL, THICKNESS, point_at};
use kit_room::{DECAY, FREEZE, KitRoom, MIX, OUTPUT, SHAPE, SIZE, STYLE, WALLS, WANDER};
use kit_test::signals;
use kit_webui::pitches::{Pitches, STEPS};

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
// What the sound is late going into the room while playing, which the
// kit's own is made to wait as well: how its lines wander goes by the
// clock, so a room is the same one only from the same moment.
const LATE: usize = 39;

// What comes out for what goes in, without the few samples it is late.
fn in_step(runner: &mut Runner<KitRoom>, input: &[f32]) -> Vec<Vec<f32>> {
    let late = runner.latency() as usize;
    let whole: Vec<f32> = input.iter().copied().chain(vec![0.0; late]).collect();
    let out = runner.render(&[whole.clone(), whole.clone()], whole.len(), 256);
    out.into_iter().map(|ch| ch[late..].to_vec()).collect()
}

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
    let mut out = in_step(runner, &whole);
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
fn a_host_lists_each_of_the_ten_points_with_its_own_five_settings() {
    let spec = kit::Spec::of::<KitRoom>();
    let points = spec.params.iter().filter(|p| p.group == "Decay");
    let mut listed = std::collections::BTreeMap::<String, Vec<&str>>::new();
    for p in points {
        listed.entry(p.path()).or_default().push(p.title);
    }
    // And one that is about them all.
    assert_eq!(listed.remove("Decay"), Some(vec!["Close points"]));
    assert_eq!(listed.len(), 10);
    assert_eq!(
        listed["Decay/Low mid"],
        [
            "Low mid time",
            "Low mid pitch",
            "Low mid width",
            "Low mid point",
            "Low mid shape"
        ]
    );
    assert_eq!(
        listed["Decay/Point 10"],
        ["Time 10", "Pitch 10", "Width 10", "Point 10", "Shape 10"]
    );
    for (path, titles) in listed {
        assert_eq!(titles.len(), 5, "{path}");
    }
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
        distance: 1.0,
        frozen: false,
        ..Room::default()
    });
    // The plugin ran half a second of silence first, as `rung` does.
    (0..LEAD + LATE).for_each(|_| {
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
fn a_time_can_be_moved_to_another_pitch_and_made_narrow() {
    // A room that rings two seconds, but for the middle time, which is
    // a third of that: moved to 2 kHz and narrow, it is 2 kHz that
    // falls fast, and 700 Hz, where nothing stands now, does not.
    let settings = [
        times([2.0, 2.0, 0.6, 2.0, 2.0]),
        vec![(MIX, 100.0), (PITCH + 2, 2000.0), (WIDE + 2, 0.7)],
    ]
    .concat();
    let (there, beside) = (falls(&settings, 2000.0), falls(&settings, 700.0));
    assert!(there > 60.0, "at 2 kHz it fell {there} dB in a second");
    assert!(
        (beside / 30.0 - 1.0).abs() < 0.25,
        "at 700 Hz it fell {beside} dB in a second, not 30"
    );
}

// How much of the room is in its sides, the first tenth of a second left
// out, as a share: with everything over `hz` out of it, or under it.
fn sided(settings: &[(usize, f64)], hz: f32, over: bool) -> f32 {
    let mut runner = with(settings);
    let (l, r) = rung(&mut runner, &[0.5], 1.0);
    let part = |sign: f32| {
        let mut two = [Svf::new(RATE); 2];
        two.iter_mut().for_each(|f| f.set(hz, 0.7));
        let x = l.iter().zip(&r).map(|(l, r)| l + sign * r);
        let x: Vec<f32> = x
            .map(|x| {
                two.iter_mut().fold(x, |x, f| {
                    let y = f.next(x);
                    if over { y.high } else { y.low }
                })
            })
            .collect();
        rms(&x[4800..]).powi(2)
    };
    let (mid, side) = (part(1.0), part(-1.0));
    side / (mid + side)
}

#[test]
fn its_lows_can_be_in_the_middle_while_the_rest_is_wide() {
    let mix = (MIX, 100.0);
    let narrow = [mix, (BREADTH + 1, 0.0), (BREADTH + 2, 400.0)];
    for (settings, low, high) in [
        (&[mix][..], 0.35..0.65, 0.35..0.65),
        (&narrow, 0.0..0.03, 0.35..0.65),
        (&[mix, (BREADTH, 0.0)], 0.0..0.001, 0.0..0.001),
    ] {
        let (is_low, is_high) = (sided(settings, 100.0, false), sided(settings, 1500.0, true));
        assert!(low.contains(&is_low), "{settings:?}: {is_low} of the lows");
        assert!(
            high.contains(&is_high),
            "{settings:?}: {is_high} of the top"
        );
    }
}

#[test]
fn nearer_the_first_echoes_stand_over_the_room() {
    let over = |distance: f64| {
        let settings = [(MIX, 100.0), (DISTANCE, distance)];
        let (left, _) = rung(&mut with(&settings), &burst(900.0), 1.5);
        let part = |from: f32, to: f32| &left[(from * RATE) as usize..(to * RATE) as usize];
        db(rms(part(0.0, 0.12)) / rms(part(0.5, 1.0)))
    };
    let (far, near) = (over(100.0), over(0.0));
    assert!(near > far + 6.0, "{near} dB near, {far} far off");
}

#[test]
fn a_ducked_room_is_low_under_the_sound_and_comes_back_after_it() {
    // Half a second of a tone and then nothing, at two levels.
    let tail = |settings: &[(usize, f64)], level: f32, from: f32, to: f32| {
        let input: Vec<f32> = signals::sine(RATE, 0.5, 600.0, level);
        let all = [&[(MIX, 100.0)], settings].concat();
        let (left, _) = rung(&mut with(&all), &input, 1.5);
        rms(&left[(from * RATE) as usize..(to * RATE) as usize])
    };
    for level in [0.5, 0.01] {
        let than = |settings: &[(usize, f64)], from: f32, to: f32| {
            db(tail(settings, level, from, to) / tail(&[], level, from, to))
        };
        let ducked = [(DUCK, 12.0), (BACK, 100.0)];
        let (under, after) = (than(&ducked, 0.3, 0.45), than(&ducked, 1.3, 1.6));
        assert!(
            (-12.5..-3.0).contains(&under),
            "{level}: {under} dB under it"
        );
        assert!(after.abs() < 0.3, "{level}: {after} dB after it");
        let gated = [(GATE, 200.0)];
        let (open, shut) = (than(&gated, 0.52, 0.62), than(&gated, 1.2, 1.6));
        assert!(
            open.abs() < 0.1,
            "{level}: {open} dB while the gate is open"
        );
        assert!(shut < -60.0, "{level}: {shut} dB once it is shut");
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

// By ear, walls that gave the sound back a millisecond later as loud as it
// was were a Mix that never got to the top.
#[test]
fn at_a_full_mix_none_of_the_sound_itself_goes_out() {
    let mut click = vec![0.0; 9600];
    click[0] = 1.0;
    for shape in 0..=5 {
        for bands in [1.0, 3.0] {
            let settings = [(MIX, 100.0), (SHAPE, shape as f64), (BANDS, bands)];
            let (left, right) = rung(&mut with(&settings), &click, 1.0);
            for side in [&left, &right] {
                let soon = side[..(0.0025 * RATE) as usize]
                    .iter()
                    .fold(0.0f32, |most, x| most.max(x.abs()));
                assert!(db(soon) < -100.0, "shape {shape}, {bands}: {} dB", db(soon));
                assert!(rms(side) > 1e-4, "shape {shape}: no room either");
            }
        }
    }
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
    assert_eq!(runner.latency() as usize, LATE);
}

// ---- the equalisers, before the room and after it

use kit::{
    EQ_BAND_SETTINGS, EQ_FOLLOWS, EQ_GAIN, EQ_HZ, EQ_ON, EQ_RANGE, EQ_SHAPE, EQ_SLOPE, EQ_THRESHOLD,
};
use kit_room::{AUTO_GAIN, MOVED_AFTER, POST, PRE};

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
const STEEP: f64 = 18.0;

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
    for (k, set) in [PRE, POST].into_iter().enumerate() {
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
        let out = rung(&mut with(&dry), &tone, 0.0).0;
        let off = db(rms(&out[4800..]) / rms(&tone[4800..]));
        assert!(off.abs() < 0.01, "{k}: the sound is moved by {off} dB");
    }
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
        distance: 1.0,
        frozen: false,
        ..Room::default()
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
        let out = in_step(&mut runner, &whole);

        let mut reverb = match rendering || played > 0.5 {
            true => Reverb::whole(rate),
            false => Reverb::new(rate),
        };
        reverb.set(&room);
        (0..lead + runner.latency() as usize).for_each(|_| {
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
    // has the next id, so no setting from before has moved.
    let p = &KitRoom::PARAMS[PREDELAY];
    assert_eq!((p.key, p.id), ("predelay", 29));
    assert_eq!(p.plain(p.normalized(p.default)), 0.0);
    // Those that came after it follow it, each with the next id, and
    // each opens where it does nothing.
    let after = &KitRoom::PARAMS[PREDELAY + 1..];
    assert!(after.iter().zip(30..).all(|(p, id)| p.id == id));
    let opens = [
        (DISTANCE, 100.0),
        (DUCK, 0.0),
        (GATE, 0.0),
        (PITCH, 63.0),
        (PITCH + 1, 250.0),
        (PITCH + 2, 1000.0),
        (PITCH + 3, 4000.0),
        (PITCH + 4, 16_000.0),
        (WIDE, 0.2),
        (WIDE + 4, 0.2),
    ];
    for (index, plain) in opens {
        assert_eq!(KitRoom::PARAMS[index].default, plain);
    }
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
            let out = in_step(&mut runner, input);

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
            (0..runner.latency()).for_each(|_| {
                reverb.next(0.0, 0.0);
            });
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
    // the room 100 ms further off than it was. The host is told of no more
    // than what thickens the room is late.
    let click: Vec<f32> = std::iter::once(0.5)
        .chain(vec![0.0; RATE as usize / 2])
        .collect();
    let first = |predelay: f64| {
        let mut runner = with(&[(MIX, 50.0), (PREDELAY, predelay)]);
        let (left, _) = rung(&mut runner, &click, 0.0);
        assert_eq!(runner.latency() as usize, LATE);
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

#[test]
fn a_gate_leaves_a_frozen_room_open() {
    // Freeze holds the room for as long as it is on, so the gate waits
    // until it is let go.
    let mut runner = with(&[(MIX, 100.0), (GATE, 200.0)]);
    let noise = signals::white(RATE, 1.0);
    runner.render(&[noise.clone(), noise.clone()], noise.len(), 256);
    runner.params[FREEZE] = 1.0;
    let silence = vec![vec![0.0; RATE as usize]; 2];
    let first = rms(&runner.render(&silence, silence[0].len(), 256)[0]);
    let last = rms(&runner.render(&silence, silence[0].len(), 256)[0]);
    assert!(first > 1e-3, "nothing was held: {first}");
    assert!(db(last / first).abs() < 0.5, "{} dB", db(last / first));
    runner.params[FREEZE] = 0.0;
    runner.render(&silence, silence[0].len(), 256);
    let shut = rms(&runner.render(&silence, silence[0].len(), 256)[0]);
    assert!(db(shut / first) < -60.0, "{} dB let go", db(shut / first));
}

// ---- points added and taken away

// A point in use, as the settings of place `k`: seconds, Hz and octaves.
fn put(k: usize, secs: f64, hz: f64, wide: f64) -> Vec<(usize, f64)> {
    let at = point_at(k);
    vec![
        (at.secs, secs),
        (at.hz, hz),
        (at.wide, wide),
        (at.used, 1.0),
    ]
}

// The same with a shape of its own: 0 a bell, 1 a notch, 2 a shelf.
fn shaped(k: usize, stands: usize) -> Vec<(usize, f64)> {
    vec![(point_at(k).stands, stands as f64)]
}

const SHAPES: [Stands; 3] = [Stands::Bell, Stands::Notch, Stands::Shelf];

fn away(k: usize) -> Vec<(usize, f64)> {
    vec![(point_at(k).used, 0.0)]
}

// What comes out of the plugin set so, against the kit's room with these
// points.
fn off_the_kit_s(settings: &[(usize, f64)], points: &[(f32, f32, f32)]) -> f32 {
    let points: Vec<Point> = points.iter().map(|p| point(*p)).collect();
    off_the_kit_s_own(settings, &points)
}

fn point((hz, secs, wide): (f32, f32, f32)) -> Point {
    Point {
        wide,
        ..Point::at(hz, secs)
    }
}

fn off_the_kit_s_own(settings: &[(usize, f64)], points: &[Point]) -> f32 {
    off_the_room(settings, Decay::of(points).as_near_as(NEAREST))
}

fn off_the_room(settings: &[(usize, f64)], decay: Decay) -> f32 {
    let input = signals::sung(RATE);
    let all = [settings, &[(MIX, 100.0)]].concat();
    let (left, right) = rung(&mut with(&all), &input, 0.5);
    let mut reverb = Reverb::new(RATE);
    reverb.set(&Room {
        decay,
        ..Room::default()
    });
    (0..LEAD + LATE).for_each(|_| {
        reverb.next(0.0, 0.0);
    });
    let padded = input.iter().copied().chain(vec![0.0; RATE as usize / 2]);
    padded
        .zip(left.iter().zip(&right))
        .map(|(x, (a, b))| {
            let (l, r) = reverb.next(x, x);
            (l - a).abs().max((r - b).abs())
        })
        .fold(0.0, f32::max)
}

const FIVE: [(f32, f32, f32); 5] = [
    (63.0, 2.6, 0.0),
    (250.0, 2.2, 0.0),
    (1000.0, 2.0, 0.0),
    (4000.0, 1.6, 0.0),
    (16_000.0, 0.8, 0.0),
];

#[test]
fn it_opens_with_the_five_it_always_had_and_the_rest_out_of_use() {
    let used: Vec<f64> = (0..POINTS)
        .map(|k| KitRoom::PARAMS[point_at(k).used].default)
        .collect();
    assert_eq!(used, [1., 1., 1., 1., 1., 0., 0., 0., 0., 0.]);
    // The first five are the settings they were, and what came with the
    // rest has ids of its own, one after another.
    for k in 0..5 {
        let at = point_at(k);
        assert_eq!(
            [at.secs, at.hz, at.wide],
            [DECAY + k, PITCH + k, WIDE + k],
            "{k}"
        );
    }
    let mut ids: Vec<u32> = (0..POINTS)
        .flat_map(|k| {
            let at = point_at(k);
            let all = [at.secs, at.hz, at.wide, at.used];
            all.into_iter().skip(if k < 5 { 3 } else { 0 })
        })
        .map(|index| KitRoom::PARAMS[index].id)
        .collect();
    ids.sort_unstable();
    assert_eq!(ids, (48..73).collect::<Vec<_>>());
    // Their shapes came later still, and each is a bell as it was.
    let shapes: Vec<(u32, f64)> = (0..POINTS)
        .map(|k| &KitRoom::PARAMS[point_at(k).stands])
        .map(|p| (p.id, p.default))
        .collect();
    assert_eq!(shapes, (73..83).map(|id| (id, 0.0)).collect::<Vec<_>>());
}

#[test]
fn a_dot_is_the_shape_it_is_set_to_and_as_wide() {
    let of = |hz, secs, wide, stands| Point {
        hz,
        secs,
        wide,
        stands,
    };
    let five = |k: usize, point: Point| {
        let mut points = FIVE.map(self::point).to_vec();
        points[k] = point;
        points
    };
    for (n, stands) in SHAPES.into_iter().enumerate() {
        // One of the five, as wide as it comes and with a width.
        let middle = [shaped(2, n), vec![(point_at(2).secs, 0.7)]].concat();
        let auto = five(2, of(1000.0, 0.7, 0.0, stands));
        let worst = off_the_kit_s_own(&middle, &auto);
        assert!(worst < 1e-5, "{stands:?}: off by up to {worst}");
        let wide = [middle, vec![(point_at(2).wide, 1.5)]].concat();
        let points = five(2, of(1000.0, 0.7, 1.5, stands));
        let worst = off_the_kit_s_own(&wide, &points);
        assert!(worst < 1e-5, "{stands:?} set wide: off by up to {worst}");
        // One that was added goes by its pitch with its shape.
        let added = [put(7, 0.6, 500.0, 0.5), shaped(7, n)].concat();
        let mut six = FIVE.map(self::point).to_vec();
        six.insert(2, of(500.0, 0.6, 0.5, stands));
        let worst = off_the_kit_s_own(&added, &six);
        assert!(worst < 1e-5, "{stands:?} added: off by up to {worst}");
    }
}

#[test]
fn a_point_out_of_use_is_nothing_to_the_room_to_the_bit() {
    let moved: Vec<(usize, f64)> = (5..POINTS)
        .flat_map(|k| [put(k, 9.0, 700.0, 0.5), away(k)].concat())
        .collect();
    let input = signals::sung(RATE);
    let out = |settings: &[(usize, f64)]| rung(&mut with(settings), &input, 0.5);
    assert!(out(&moved) == out(&[]), "it was heard");
}

#[test]
fn any_points_in_use_are_the_kit_s_room_with_those_points_lowest_first() {
    let [bass, low, middle, high, top] = FIVE;
    let cases = [
        // One among the five, and one below them all.
        (
            [put(5, 3.0, 500.0, 0.2), put(9, 1.5, 30.0, 0.2)].concat(),
            vec![
                (30.0, 1.5, 0.0),
                bass,
                low,
                (500.0, 3.0, 0.0),
                middle,
                high,
                top,
            ],
        ),
        // One of the five gone, and in its place a narrow one.
        (
            [away(2), put(7, 0.8, 1200.0, 0.5)].concat(),
            vec![bass, low, (1200.0, 0.8, 0.5), high, top],
        ),
        // Only one left.
        ([away(0), away(1), away(3), away(4)].concat(), vec![middle]),
        // Added ones in no order, with the five moved among them.
        (
            [
                put(5, 1.0, 9000.0, 0.2),
                put(6, 2.0, 120.0, 0.2),
                put(7, 1.4, 2000.0, 0.2),
                put(8, 2.4, 500.0, 0.2),
                put(9, 3.0, 31.0, 0.2),
            ]
            .concat(),
            vec![
                (31.0, 3.0, 0.0),
                bass,
                (120.0, 2.0, 0.0),
                low,
                (500.0, 2.4, 0.0),
                middle,
                (2000.0, 1.4, 0.0),
                high,
                (9000.0, 1.0, 0.0),
                top,
            ],
        ),
        // None at all, which only a host can ask for: two seconds at
        // every pitch.
        ((0..5).flat_map(away).collect(), vec![(1000.0, 2.0, 0.0)]),
    ];
    for (settings, points) in cases {
        let worst = off_the_kit_s(&settings, &points);
        assert!(worst < 1e-5, "{points:?}: off by up to {worst}");
    }
}

#[test]
fn the_five_alone_keep_their_order_as_they_did() {
    // The second asked for over the third: the room has always moved the
    // third up past it, and a song made so rings as it did.
    let crossed = [(PITCH + 1, 1500.0)];
    let mut points = FIVE;
    points[1].0 = 1500.0;
    let worst = off_the_kit_s(&crossed, &points);
    assert!(worst < 1e-5, "off by up to {worst}");
}

#[test]
fn points_stand_as_close_as_a_quarter_tone_unless_they_are_kept_apart() {
    // Two notches a semitone from each other, and a third asked for on top
    // of the second: at 48 Hz more than it, once they may stand close.
    let mut points = FIVE.map(point).to_vec();
    let notch = |hz, secs| Point {
        stands: Stands::Notch,
        ..point((hz, secs, 0.25))
    };
    points.splice(3..3, [notch(1059.0, 0.6), notch(1060.0, 0.7)]);
    let set = [
        put(5, 0.6, 1059.0, 0.25),
        put(6, 0.7, 1060.0, 0.25),
        shaped(5, 1),
        shaped(6, 1),
    ]
    .concat();
    let (near, apart) = (Decay::of(&points).as_near_as(NEAREST), Decay::of(&points));
    let worst = off_the_room(&set, near);
    assert!(worst < 1e-5, "let close: off by up to {worst}");
    let set = [set, vec![(CLOSE, 0.0)]].concat();
    let worst = off_the_room(&set, apart);
    assert!(worst < 1e-5, "kept apart: off by up to {worst}");
}

#[test]
fn a_song_from_before_points_could_be_close_keeps_them_apart_and_a_new_room_does_not() {
    // It came after all there was then, and only the two auto gains, the
    // thickness and its two of quality, and the swell have come since, so
    // nothing before it moved.
    let close = &KitRoom::PARAMS[CLOSE];
    assert_eq!((close.id, close.default), (86, 1.0));
    assert_eq!(
        (AUTO_GAIN, THICKNESS + 3, SWELL + 1),
        (CLOSE + 1, SWELL, KitRoom::PARAMS.len())
    );
    assert_eq!(KitRoom::PARAMS[THICKNESS].id, 89);
    // A song as 0.15 saved it, which has no such setting.
    let spec = kit::Spec::of::<KitRoom>();
    let was = kit::Spec {
        params: &KitRoom::PARAMS[..CLOSE],
        own: CLOSE,
        ..spec
    };
    let mut values = was.defaults();
    values[PITCH + 1] = KitRoom::PARAMS[PITCH + 1].normalized(900.0);
    let song = kit::state::decode(&spec, &kit::state::encode(&was, &values)).unwrap();
    assert_eq!(song[CLOSE], 0.0);
    assert_eq!(song[..CLOSE], values);
    let again = kit::state::decode(&spec, &kit::state::encode(&spec, &spec.defaults()));
    assert_eq!(again.unwrap()[CLOSE], 1.0);
}

#[test]
fn a_point_added_on_the_line_leaves_the_room_as_it_rang() {
    // Where the page puts a new one: at the time the line has there.
    let at = |points: &[Point], hz: f32| {
        let mut reverb = Reverb::new(RATE);
        reverb.set(&Room {
            decay: Decay::of(points),
            ..Room::default()
        });
        reverb.time_at(hz)
    };
    let five: Vec<Point> = FIVE.map(point).to_vec();
    for hz in [120.0f32, 500.0, 2200.0, 8000.0] {
        let above = five.iter().position(|p| p.hz > hz).unwrap();
        let (a, b) = (five[above - 1], five[above]);
        let along = (hz / a.hz).ln() / (b.hz / a.hz).ln();
        let secs = 1.0 / ((1.0 - along) / a.secs + along / b.secs);
        let mut six = five.clone();
        six.insert(above, point((hz, secs, 0.0)));
        for step in 0..40 {
            let there = 30.0 * 2f32.powf(step as f32 * 0.23);
            let moved = at(&six, there) / at(&five, there) - 1.0;
            // Under the lowest, where the room levels off, is the most.
            assert!(
                moved.abs() < 0.06,
                "one at {hz} Hz moved {there} Hz by {moved}"
            );
        }
    }
}

#[test]
fn the_host_is_told_how_long_the_points_in_use_ring_and_no_other() {
    let told = |settings: &[(usize, f64)]| {
        let mut runner = with(settings);
        runner.settle();
        runner.tail() as f32 / RATE
    };
    let near = |got: f32, want: f32| assert!((got - want).abs() < 0.01, "{got}, not {want}");
    near(told(&[]), 2.6);
    near(told(&put(6, 7.5, 500.0, 0.2)), 7.5);
    near(told(&[put(6, 7.5, 500.0, 0.2), away(6)].concat()), 2.6);
    near(told(&away(0)), 2.2);
    near(told(&(0..5).flat_map(away).collect::<Vec<_>>()), 2.0);
}

// ---- how thick it is

// How loud the room is in the half second after a hiss at `level` dB stops.
fn rings_on(settings: &[(usize, f64)], level: f32) -> f32 {
    let hiss: Vec<f32> = std::iter::repeat_with(signals::noise(11))
        .take(RATE as usize / 2)
        .map(|x| x * 12f32.sqrt() * 10f32.powf(level / 20.0))
        .collect();
    let (left, _) = rung(&mut with(settings), &hiss, 0.5);
    db(rms(&left[hiss.len()..]))
}

#[test]
fn thicker_a_quiet_sound_rings_on_nearly_as_loud_as_a_loud_one() {
    let apart = |thick: f64| {
        let settings = [(MIX, 100.0), (THICKNESS, thick)];
        rings_on(&settings, -12.0) - rings_on(&settings, -36.0)
    };
    let [thin, half, full] = [0.0, 50.0, 100.0].map(apart);
    assert!((thin - 24.0).abs() < 0.1, "{thin}");
    assert!(
        half < thin - 4.0 && full < half - 4.0,
        "{thin} {half} {full}"
    );
}

#[test]
fn a_thick_room_is_as_loud_as_a_thin_one_for_a_sound_at_mix_level() {
    let at = |thick: f64| rings_on(&[(MIX, 100.0), (THICKNESS, thick)], -18.0);
    let moved = [25.0, 50.0, 100.0].map(|thick| at(thick) - at(0.0));
    assert!(moved.iter().all(|db| db.abs() < 1.0), "{moved:?}");
}

#[test]
fn thinner_its_first_echoes_can_be_told_apart_and_it_is_as_loud() {
    // The share of a stretch further from nought than its own spread,
    // against what noise has: one is smooth, and under a half is echoes.
    let density = |x: &[f32]| {
        let spread = rms(x);
        let outside = x.iter().filter(|x| x.abs() > spread).count();
        outside as f32 / x.len() as f32 / 0.3173
    };
    let at = |thick: f64| {
        let mut click = vec![0.0; RATE as usize * 2];
        click[0] = 1.0;
        let settings = [(MIX, 100.0), (THICKNESS, thick)];
        let (left, _) = rung(&mut with(&settings), &click, 0.0);
        let begun = left.iter().position(|x| x.abs() > 1e-3).unwrap();
        let ms = |ms: usize| begun + ms * RATE as usize / 1000;
        (density(&left[ms(20)..ms(120)]), db(rms(&left)))
    };
    let [thin, half, as_was] = [-100.0, -50.0, 0.0].map(at);
    assert!(as_was.0 > 0.85, "{as_was:?}");
    assert!(half.0 < as_was.0 - 0.1, "{half:?} {as_was:?}");
    assert!(thin.0 < 0.5 && thin.0 < half.0 - 0.1, "{thin:?} {half:?}");
    for (_, loud) in [thin, half] {
        assert!((loud - as_was.1).abs() < 0.5, "{loud} {}", as_was.1);
    }
}

#[test]
fn thickness_leaves_the_sound_itself_alone_and_opens_at_nought() {
    assert_eq!(KitRoom::PARAMS[THICKNESS].default, 0.0);
    let input = signals::sung(RATE);
    for thick in [-100.0, 100.0] {
        let (left, _) = rung(&mut with(&[(MIX, 0.0), (THICKNESS, thick)]), &input, 0.0);
        let worst = left.iter().zip(&input).map(|(a, b)| (a - b).abs());
        assert!(worst.fold(0.0f32, f32::max) < 1e-6);
    }
}

// ---- how slowly it comes up

#[test]
fn it_opens_with_no_swell_and_the_sound_itself_is_never_touched() {
    let p = &KitRoom::PARAMS[SWELL];
    assert_eq!((p.key, p.id, p.default), ("swell", 92, 0.0));
    let input = signals::sung(RATE);
    let (left, _) = rung(&mut with(&[(MIX, 0.0), (SWELL, 500.0)]), &input, 0.0);
    let worst = left.iter().zip(&input).map(|(a, b)| (a - b).abs());
    assert!(worst.fold(0.0f32, f32::max) < 1e-6);
}

#[test]
fn a_room_that_swells_is_at_its_loudest_later_and_as_loud_in_all_at_any_rate() {
    for rate in [RATE, 96_000.0] {
        // When it is loudest, over a twentieth of a second, and how loud
        // all of it is.
        let at = |swell: f64| {
            let mut click = vec![0.0; rate as usize * 2];
            click[0] = 1.0;
            let settings = [(MIX, 100.0), (SWELL, swell)];
            let mut runner = Runner::<KitRoom>::new(rate, 256);
            for (index, plain) in settings {
                runner.params[index] = KitRoom::PARAMS[index].normalized(plain);
            }
            runner.settle();
            let left = &runner.render(&[click.clone(), click.clone()], click.len(), 256)[0];
            let loud: Vec<f32> = left.chunks(rate as usize / 20).map(rms).collect();
            let most = loud.iter().copied().fold(0.0, f32::max);
            let when = loud.iter().rposition(|x| *x > 0.8 * most).unwrap() * 50;
            (when, db(rms(left)))
        };
        let [none, some, most] = [0.0, 200.0, 500.0].map(at);
        println!("{rate}: {none:?} {some:?} {most:?}");
        assert!(some.0 >= none.0 + 100 && most.0 >= none.0 + 300);
        assert!((some.1 - none.1).abs() < 0.6 && (most.1 - none.1).abs() < 0.6);
    }
}

#[test]
fn the_host_is_told_the_swell_is_part_of_how_long_it_rings() {
    let mut runner = with(&[(DECAY + 1, 7.5), (SWELL, 500.0)]);
    runner.settle();
    let told = runner.tail() as f32 / RATE;
    assert!((told - 8.0).abs() < 0.01, "told {told}");
}

// ---- the picture

#[test]
fn the_figures_the_picture_is_held_to_are_what_the_room_does() {
    // `figures.txt` has rooms as the page may ask for them, and the
    // seconds each really takes at pitches between and past its dots.
    // The page's own test holds its line to the same figures.
    let rows = include_str!("figures.txt")
        .lines()
        .filter(|row| !row.is_empty() && !row.starts_with('#'));
    let read = |part: &str| -> Vec<Vec<f32>> {
        let numbers = |one: &str| one.split(':').map(|x| x.parse().unwrap()).collect();
        part.split_whitespace().map(numbers).collect()
    };
    let mut print = String::new();
    let mut worst = 0.0f32;
    for row in rows {
        let (asked, does) = row.split_once('|').unwrap();
        let points: Vec<Point> = read(asked)
            .iter()
            .map(|p| Point {
                hz: p[0],
                secs: p[1],
                wide: if p[2] > 0.2 { p[2] } else { 0.0 },
                stands: SHAPES[p.get(3).map_or(0, |n| *n as usize)],
            })
            .collect();
        let mut reverb = Reverb::new(RATE);
        reverb.set(&Room {
            decay: Decay::of(&points).as_near_as(NEAREST),
            ..Room::default()
        });
        print += &format!("{asked}|");
        for at in [
            40.0f32, 90.0, 160.0, 400.0, 700.0, 1500.0, 2500.0, 6000.0, 12_000.0,
        ] {
            print += &format!(" {at}:{:.3}", reverb.time_at(at));
        }
        print += "\n";
        for at in read(does) {
            worst = worst.max((reverb.time_at(at[0]) / at[1] - 1.0).abs());
        }
    }
    assert!(worst < 0.01, "off by {worst}. What it does now:\n{print}");
}

// What the glass says is left of a pitch is its level over where it is
// gone, in the seconds the room takes to fall 60 dB there. So it must
// come down by a second in a second, all the way.
#[test]
fn what_the_picture_has_left_of_each_pitch_runs_out_by_the_clock() {
    let times = [
        (63.0f32, 3.0f32),
        (250.0, 2.0),
        (1000.0, 1.5),
        (4000.0, 1.2),
        (16_000.0, 0.8),
    ];
    let settings: Vec<_> = (0..5).map(|n| (DECAY + n, f64::from(times[n].1))).collect();
    let long = kit::long_for(RATE);
    // From when the room has begun to fall to when the shortest is near
    // its end.
    let (start, apart) = (0.9, 0.6);
    // How loud each of the five is at both, as a power: over a few
    // hisses, since a bass pitch is only a few notes of any one.
    let mut heard = [[0.0f32; 5]; 2];
    for seed in 1..=12 {
        let hiss: Vec<f32> = std::iter::repeat_with(signals::noise(seed * 7919))
            .take(RATE as usize / 2)
            .map(|x| 0.5 * x)
            .collect();
        let (left, right) = rung(&mut with(&settings), &hiss, 2.0);
        let mut pitches = Pitches::default();
        for (end, heard) in [start, start + apart].into_iter().zip(&mut heard) {
            let end = (end * RATE) as usize;
            let mut levels = Vec::new();
            pitches.levels(
                RATE,
                &left[end - long..end],
                &right[end - long..end],
                &mut levels,
            );
            for ((hz, _), sum) in times.iter().zip(heard) {
                let step = ((hz / 20.0).log(1000.0) * STEPS as f32) as usize;
                let near = step.saturating_sub(4)..(step + 5).min(STEPS);
                *sum += near
                    .map(|i| 10f32.powf(levels[i] as f32 / 100.0))
                    .sum::<f32>();
            }
        }
    }
    for (n, (hz, secs)) in times.into_iter().enumerate() {
        let ran = secs * 10.0 * (heard[0][n] / heard[1][n]).log10() / 60.0;
        assert!(
            (ran / apart - 1.0).abs() < 0.15,
            "{hz} Hz: {ran} s in {apart}"
        );
    }
}

// The plans the page draws, as the room has them: a shape, a size and a
// distance, and after the bar where the left of the sound stands, where
// it is heard, and the corners.
#[test]
fn the_plans_the_page_draws_are_the_room_s_own() {
    let mut now = String::new();
    for shape in Shape::ALL {
        for (size, distance) in [(1.0, 1.0), (0.25, 0.0), (2.0, 0.5), (0.7, 0.25)] {
            let plan = Plan::of(shape, size, distance);
            now += &format!("{shape:?} {size} {distance} |");
            for [x, y] in [plan.from, plan.to].iter().chain(plan.corners()) {
                now += &format!(" {x:.3}:{y:.3}");
            }
            now += "\n";
        }
    }
    let kept: Vec<&str> = include_str!("plans.txt")
        .lines()
        .filter(|row| !row.starts_with('#'))
        .collect();
    let now: Vec<&str> = now.lines().collect();
    assert_eq!(kept, now, "what they are now:\n{}", now.join("\n"));
}

// ---- what it is made of, and its walls

#[test]
fn every_style_and_shape_is_the_kit_s_sample_for_sample() {
    let input = signals::sung(RATE);
    let host = |index: usize, plain: f64| {
        let p = &KitRoom::PARAMS[index];
        p.plain(p.normalized(plain)) as f32
    };
    for (style, shape, walls_db) in [
        (1, 0usize, 0.0f32),
        (2, 0, 0.0),
        (3, 0, 0.0),
        (0, 1, 0.0),
        (1, 4, 6.0),
        (2, 5, -12.0),
    ] {
        let settings = [
            times([3.1, 2.6, 1.9, 1.2, 0.6]),
            vec![
                (DISTANCE, 40.0),
                (MIX, 100.0),
                (STYLE, style as f64),
                (SHAPE, shape as f64),
                (WALLS, walls_db as f64),
            ],
        ]
        .concat();
        let (left, _) = rung(&mut with(&settings), &input, 0.5);
        let mut reverb = Reverb::new(RATE);
        reverb.set(&Room {
            decay: [3.1, 2.6, 1.9, 1.2, 0.6].into(),
            // As it comes back from a host, which keeps it as 0 to 1.
            distance: host(DISTANCE, 40.0) / 100.0,
            style: Style::ALL[style],
            shape: shape.checked_sub(1).map(|k| Shape::ALL[k]),
            walls: 10f32.powf(host(WALLS, walls_db as f64) / 20.0),
            ..Room::default()
        });
        reverb.reset();
        (0..LEAD + LATE).for_each(|_| {
            reverb.next(0.0, 0.0);
        });
        let padded = input.iter().copied().chain(vec![0.0; RATE as usize / 2]);
        let worst = padded
            .zip(&left)
            .map(|(x, got)| (reverb.next(x, x).0 - got).abs())
            .fold(0.0f32, f32::max);
        assert!(worst < 1e-5, "{style} {shape}: off by up to {worst}");
    }
}

#[test]
fn it_opens_clean_and_with_no_walls_so_a_saved_project_sounds_as_it_did() {
    let plain = |i: usize| KitRoom::PARAMS[i].default;
    assert_eq!((plain(STYLE), plain(SHAPE), plain(WALLS)), (0.0, 0.0, 0.0));
    assert_eq!(KitRoom::PARAMS[STYLE].choices().len(), Style::ALL.len());
    assert_eq!(KitRoom::PARAMS[SHAPE].choices().len(), Shape::ALL.len() + 1);
}
