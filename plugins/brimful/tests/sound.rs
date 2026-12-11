//! What Brimful itself promises: written before the code that keeps
//! each promise.

use brimful::{
    AHEAD, BAND_LEVELS, Brimful, CEILING_GAIN, DITHER, GAIN_IN, HEAR, HEAR_LOW, HEAR_OUT,
    HEAR_TAKEN, HIGHEST, HOLD, INTEGRATED, LEAN, LOUDNESS_RANGE, LOUDNESS_SPAN, MATCH, MIX,
    MOMENTARY, OUTPUT, PEAK_SPAN, PUSH, RANGE_SPAN, RESTART, RIDE, ROUND, SHAPE, SHORT_TERM,
    TARGET, TRUE_PEAK, lean_told, read,
};
use brimful::{PLAYED, RENDER};
use kit::level::fraction_to_db;
use kit::{Param, Plugin, Runner, Transport};
use kit_dsp::Loudness;

const RATE: f32 = 48_000.0;
const BLOCK: usize = 256;

// A runner with each named setting at a value in its own terms, started
// as a host would start it, so the latency is what they ask for.
// The settings these tests were written at, and the first preset's:
// each band pushed as a loud mix wants, and the ceiling 1 dB down. A
// test's own settings come after and win.
const LOUD: [(usize, f64); 4] = [
    (PUSH, 4.1),
    (PUSH + 1, -0.5),
    (PUSH + 2, 2.2),
    (OUTPUT, -1.0),
];

fn with(settings: &[(usize, f64)]) -> Runner<Brimful> {
    let mut runner = Runner::<Brimful>::new(RATE, BLOCK);
    for &(index, plain) in LOUD.iter().chain(settings) {
        let p: &Param = &Brimful::PARAMS[index];
        runner.params[index] = p.normalized(plain);
    }
    runner.settle();
    runner
}

fn tone(hz: f64, level: f64, n: usize) -> Vec<f32> {
    (0..n)
        .map(|i| (level * (std::f64::consts::TAU * hz * i as f64 / RATE as f64).sin()) as f32)
        .collect()
}

fn sum(a: &[f32], b: &[f32]) -> Vec<f32> {
    a.iter().zip(b).map(|(x, y)| x + y).collect()
}

// A loud bar of a mix: a kick on every beat over a held bass, a snare
// on two and four, hats on the half beat and two notes held. Its
// highest sample is at full scale.
fn made_mix(seconds: f32) -> Vec<f32> {
    let n = (seconds * RATE) as usize;
    let mut seed = 0x2545_F491u32;
    let mut noise = move || {
        seed ^= seed << 13;
        seed ^= seed >> 17;
        seed ^= seed << 5;
        seed as f32 / u32::MAX as f32 * 2.0 - 1.0
    };
    let x: Vec<f32> = (0..n)
        .map(|i| {
            let t = i as f32 / RATE;
            let beat = (t * 2.0).fract() / 2.0;
            let half = (t * 4.0).fract() / 4.0;
            let bar = (t / 2.0).fract() * 2.0;
            let kick = (std::f32::consts::TAU * 55.0 * beat).sin() * (-beat * 25.0).exp();
            let bass = 0.45 * (std::f32::consts::TAU * 41.2 * t).sin();
            let snare = if (0.5..1.0).contains(&bar) || bar >= 1.5 {
                0.35 * noise() * (-(bar.fract() * 2.0).fract() * 30.0).exp()
            } else {
                0.0
            };
            let hats = 0.12 * noise() * (-half * 60.0).exp();
            let keys = 0.15
                * ((std::f32::consts::TAU * 440.0 * t).sin()
                    + (std::f32::consts::TAU * 659.3 * t).sin());
            kick + bass + snare + hats + keys
        })
        .collect();
    let top = x.iter().fold(0.0f32, |m, v| m.max(v.abs()));
    x.into_iter().map(|v| v / top).collect()
}

fn level_of(x: &[f32], hz: f64) -> f64 {
    let n = ((x.len() as f64 * hz / RATE as f64).floor() * RATE as f64 / hz) as usize;
    let (mut s, mut c) = (0.0, 0.0);
    for (i, v) in x[..n].iter().enumerate() {
        let a = std::f64::consts::TAU * hz * i as f64 / RATE as f64;
        s += *v as f64 * a.sin();
        c += *v as f64 * a.cos();
    }
    2.0 * (s * s + c * c).sqrt() / n as f64
}

fn db(x: f64) -> f64 {
    20.0 * x.log10()
}

fn render(runner: &mut Runner<Brimful>, input: &[f32]) -> Vec<Vec<f32>> {
    runner.render(&[input.to_vec(), input.to_vec()], input.len(), BLOCK)
}

// The same, with the host's transport playing or stopped throughout.
fn played(runner: &mut Runner<Brimful>, input: &[f32], playing: bool) -> Vec<Vec<f32>> {
    let mut out = vec![vec![0.0; input.len()]; 2];
    let mut start = 0;
    while start < input.len() {
        let n = (input.len() - start).min(BLOCK);
        let at = start;
        runner.run(
            n,
            Transport {
                playing,
                ..Transport::default()
            },
            |_, s, into| into.copy_from_slice(&input[at + s..at + s + into.len()]),
            |ch, s, from| out[ch][at + s..at + s + from.len()].copy_from_slice(from),
            |_| {},
        );
        start += n;
    }
    out
}

fn integrated(runner: &Runner<Brimful>) -> f32 {
    read(runner.meters()[INTEGRATED], LOUDNESS_SPAN).expect("an integrated loudness")
}

#[test]
fn under_its_marks_and_the_ceiling_the_sound_comes_out_as_it_went_in_late() {
    // Quiet enough that no band is over its mark: by the sample, the
    // very samples come back, late by what the plugin says.
    let input = made_mix(2.0)
        .into_iter()
        .map(|v| v * 0.1)
        .collect::<Vec<_>>();
    let mut runner = with(&[(TRUE_PEAK, 0.0)]);
    let late = runner.latency() as usize;
    let mut padded = input.clone();
    padded.extend(vec![0.0; late]);
    let out = render(&mut runner, &padded);
    for (i, v) in input.iter().enumerate() {
        assert_eq!(out[0][i + late], *v, "at {i}");
    }
}

#[test]
fn nothing_passes_the_ceiling_however_hard_it_is_driven() {
    for (drive, ceiling) in [(0.0, -1.0), (12.0, -1.0), (24.0, -0.1), (18.0, -6.0)] {
        let input = made_mix(4.0);
        let mut runner = with(&[(GAIN_IN, drive), (OUTPUT, ceiling)]);
        let out = render(&mut runner, &input);
        let most = out[0].iter().fold(0.0f32, |m, v| m.max(v.abs()));
        assert!(
            20.0 * most.log10() <= ceiling as f32,
            "{drive} dB in: a sample at {:.3} dB",
            20.0 * most.log10()
        );
        let mut meter = Loudness::new(RATE);
        for (l, r) in out[0].iter().zip(&out[1]) {
            meter.next(*l, *r);
        }
        assert!(
            meter.true_peak() <= ceiling as f32,
            "{drive} dB in: {:.3} dB true peak",
            meter.true_peak()
        );
    }
}

#[test]
fn the_latency_it_tells_is_the_latency_it_has() {
    for ahead in [0.5, 3.0, 10.0] {
        for true_peak in [0.0, 1.0] {
            let mut runner = with(&[(AHEAD, ahead), (TRUE_PEAK, true_peak)]);
            let late = runner.latency() as usize;
            let mut input = vec![0.0f32; late + 4096];
            input[100] = 0.25;
            let out = render(&mut runner, &input);
            let at = (0..out[0].len())
                .max_by(|&a, &b| out[0][a].abs().total_cmp(&out[0][b].abs()))
                .unwrap();
            assert_eq!(at, 100 + late, "{ahead} ms ahead, true peak {true_peak}");
        }
    }
}

#[test]
fn the_bands_are_ridden_down_and_hold_gives_them_their_place_back() {
    // A low note well over its mark against a middle note under its
    // own: ridden, the low note comes out lower beside the middle;
    // held, beside it as it came in. The ceiling is out of the way, so
    // what is read is the bands.
    let n = 20 * RATE as usize;
    let input = sum(&tone(60.0, 0.9, n), &tone(1000.0, 0.05, n));
    let came = db(level_of(&input[n - 48_000..], 60.0) / level_of(&input[n - 48_000..], 1000.0));
    let balance = |hold: f64| {
        let mut runner = with(&[(PUSH, 9.0), (OUTPUT, 0.0), (HOLD, hold), (ROUND, 0.0)]);
        let out = render(&mut runner, &input);
        let tail = &out[0][n - 48_000..];
        db(level_of(tail, 60.0) / level_of(tail, 1000.0))
    };
    let ridden = balance(0.0) - came;
    let held = balance(100.0) - came;
    assert!(
        ridden < -3.0,
        "ridden, the low note moves {ridden:.2} dB beside the middle"
    );
    assert!(held.abs() < 1.0, "held, it moves {held:.2} dB");
}

#[test]
fn ride_at_nought_leaves_the_bands_alone_and_the_ceiling_does_the_work() {
    let n = 4 * RATE as usize;
    let input = sum(&tone(60.0, 0.9, n), &tone(1000.0, 0.05, n));
    let mut runner = with(&[(GAIN_IN, 6.0), (OUTPUT, 0.0), (RIDE, 0.0)]);
    render(&mut runner, &input);
    let meters = runner.meters();
    let low = |k: usize| fraction_to_db(meters[BAND_LEVELS + k]);
    assert!(
        (low(0) - low(1)).abs() < 0.01,
        "in {:.2}, out {:.2}",
        low(0),
        low(1)
    );
    assert!(fraction_to_db(meters[CEILING_GAIN]) < -3.0);
}

#[test]
fn a_band_pushed_harder_is_ridden_harder() {
    let n = 4 * RATE as usize;
    let input = sum(&tone(60.0, 0.5, n), &tone(1000.0, 0.5, n));
    let taken = |push: f64| {
        let mut runner = with(&[(PUSH, push), (OUTPUT, 0.0), (GAIN_IN, 3.0)]);
        render(&mut runner, &input);
        let m = runner.meters();
        fraction_to_db(m[BAND_LEVELS]) - fraction_to_db(m[BAND_LEVELS + 1])
    };
    let (gentle, hard) = (taken(0.0), taken(9.0));
    assert!(
        hard > gentle + 3.0,
        "{gentle:.2} then {hard:.2} dB off the low band"
    );
}

#[test]
fn each_band_can_be_heard_alone() {
    let n = 2 * RATE as usize;
    let input = sum(
        &sum(&tone(60.0, 0.3, n), &tone(1000.0, 0.3, n)),
        &tone(9000.0, 0.3, n),
    );
    for (band, hz) in [60.0, 1000.0, 9000.0].into_iter().enumerate() {
        let mut runner = with(&[(HEAR, (HEAR_LOW + band) as f64)]);
        let out = render(&mut runner, &input);
        let tail = &out[0][n / 2..];
        for other in [60.0, 1000.0, 9000.0] {
            let level = db(level_of(tail, other) / 0.3);
            if other == hz {
                assert!(
                    level > -1.0,
                    "band {band}: its own {other} Hz at {level:.1} dB"
                );
            } else {
                assert!(level < -30.0, "band {band}: {other} Hz at {level:.1} dB");
            }
        }
    }
}

#[test]
fn what_was_taken_and_what_went_out_add_up_to_what_went_in() {
    let input = made_mix(2.0);
    let settings = [(GAIN_IN, 9.0)];
    let mut out = with(&[settings[0], (HEAR, HEAR_OUT as f64)]);
    let mut taken = with(&[settings[0], (HEAR, HEAR_TAKEN as f64)]);
    let late = out.latency() as usize;
    let mut padded = input.clone();
    padded.extend(vec![0.0; late]);
    let (out, taken) = (render(&mut out, &padded), render(&mut taken, &padded));
    // Once the drive has eased to where it was set.
    let gain = 10f32.powf(9.0 / 20.0);
    let worst = input
        .iter()
        .enumerate()
        .skip(RATE as usize / 2)
        .map(|(i, v)| (out[0][i + late] + taken[0][i + late] - v * gain).abs())
        .fold(0.0f32, f32::max);
    assert!(worst < 1e-5, "{worst}");
}

#[test]
fn matched_it_goes_out_no_louder_than_it_came_in_and_never_over_the_ceiling() {
    let input = made_mix(6.0)
        .into_iter()
        .map(|v| v * 0.3)
        .collect::<Vec<_>>();
    let tail = |x: &[f32]| {
        let t = &x[x.len() - 2 * RATE as usize..];
        (t.iter().map(|v| v * v).sum::<f32>() / t.len() as f32).sqrt()
    };
    let came = tail(&input);
    for drive in [6.0, 12.0, 18.0] {
        let mut loose = with(&[(GAIN_IN, drive)]);
        let mut matched = with(&[(GAIN_IN, drive), (MATCH, 1.0)]);
        let (loose, matched) = (render(&mut loose, &input), render(&mut matched, &input));
        assert!(
            tail(&loose[0]) > 1.5 * came,
            "{drive} dB: left alone it is louder"
        );
        assert!(
            (tail(&matched[0]) / came - 1.0).abs() < 0.05,
            "{drive} dB: matched {} for {came}",
            tail(&matched[0])
        );
        let most = matched[0].iter().fold(0.0f32, |m, v| m.max(v.abs()));
        assert!(most <= 10f32.powf(-1.0 / 20.0));
    }
}

#[test]
fn the_lean_of_each_band_is_told_to_the_page() {
    let n = 12 * RATE as usize;
    let input = sum(&tone(60.0, 0.9, n), &tone(1000.0, 0.05, n));
    for (hold, leans) in [(0.0, true), (100.0, false)] {
        let mut runner = with(&[(GAIN_IN, 6.0), (OUTPUT, 0.0), (HOLD, hold), (ROUND, 0.0)]);
        render(&mut runner, &input);
        let m = runner.meters();
        let (low, mid) = (m[LEAN], m[LEAN + 1]);
        if leans {
            assert!(low < lean_told(0.0) && mid > lean_told(3.0), "{low} {mid}");
        } else {
            assert!(
                (low - lean_told(0.0)).abs() < lean_told(0.5) - lean_told(0.0),
                "{low}"
            );
        }
    }
}

// A render has no hurry: at 96 kHz, with true peak on, the ceiling
// keeps the design of the plain rates, so a tone at 30 kHz well under
// it comes through, where playing takes off all over 22 kHz. It holds
// the ceiling the same, and is as late as it says.
#[test]
fn rendering_at_96_khz_the_ceiling_keeps_the_top_and_holds() {
    let rate = 96_000.0f32;
    let at_rate = |rendering: bool, ceiling_db: f64| {
        let mut runner = Runner::<Brimful>::new(rate, BLOCK);
        runner.params[OUTPUT] = Brimful::PARAMS[OUTPUT].normalized(ceiling_db);
        runner.params[TRUE_PEAK] = Brimful::PARAMS[TRUE_PEAK].normalized(1.0);
        runner.set_rendering(rendering);
        runner.settle();
        runner
    };
    // How strong a tone at `hz` is in `x`, as a peak.
    let strength = |x: &[f32], hz: f64| {
        let (mut s, mut c) = (0.0, 0.0);
        for (i, v) in x.iter().enumerate() {
            let a = std::f64::consts::TAU * hz * i as f64 / rate as f64;
            s += *v as f64 * a.sin();
            c += *v as f64 * a.cos();
        }
        2.0 * (s * s + c * c).sqrt() / x.len() as f64
    };
    let n = rate as usize;
    let high: Vec<f32> = (0..n)
        .map(|i| (0.05 * (std::f64::consts::TAU * 30_000.0 * i as f64 / rate as f64).sin()) as f32)
        .collect();
    let kept = |rendering: bool| {
        let mut runner = at_rate(rendering, 0.0);
        let out = runner.render(&[high.clone(), high.clone()], n, BLOCK);
        db(strength(&out[0][n / 2..], 30_000.0) / 0.05)
    };
    let (rendered, played) = (kept(true), kept(false));
    assert!(
        rendered.abs() < 0.01,
        "rendering, 30 kHz came out at {rendered:.3} dB"
    );
    assert!(played < -60.0, "playing, 30 kHz came out at {played:.1} dB");

    // Driven hard, the ceiling holds by true peak in the render too.
    let loud: Vec<f32> = (0..2 * n)
        .map(|i| {
            let t = i as f64 / rate as f64;
            let beat = (t * 4.0).fract() / 4.0;
            let kick = (std::f64::consts::TAU * 55.0 * beat).sin() * (-beat * 30.0).exp();
            (2.0 * (kick + 0.5 * (std::f64::consts::TAU * 41.2 * t).sin())) as f32
        })
        .collect();
    let mut runner = at_rate(true, -1.0);
    let out = runner.render(&[loud.clone(), loud], 2 * n, BLOCK);
    let mut meter = Loudness::new(rate);
    for (l, r) in out[0].iter().zip(&out[1]) {
        meter.next(*l, *r);
    }
    assert!(
        meter.true_peak() <= -1.0,
        "{:.3} dB true peak",
        meter.true_peak()
    );

    let mut runner = at_rate(true, 0.0);
    let late = runner.latency() as usize;
    let mut input = vec![0.0f32; late + 4096];
    input[100] = 0.25;
    let out = runner.render(&[input.clone(), input], late + 4096, BLOCK);
    let at = (0..out[0].len())
        .max_by(|&a, &b| out[0][a].abs().total_cmp(&out[0][b].abs()))
        .unwrap();
    assert_eq!(at, 100 + late, "rendering");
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
        let mut runner = Runner::<Brimful>::new(rate, 256);
        runner.params[RENDER] = Brimful::PARAMS[RENDER].normalized(1.0);
        runner.set_rendering(rendering);
        runner.render(&[busy.clone(), busy.clone()], n, 256)
    };
    assert!(
        out(false) == out(true),
        "a render at As playing is not what is heard"
    );
}

// Each reading, sent to the page as a share of its span, is what a
// loudness meter reads of what goes out.
#[test]
fn the_loudness_going_out_is_told_as_a_meter_reads_it() {
    let input = made_mix(8.0)
        .into_iter()
        .map(|v| v * 0.5)
        .collect::<Vec<_>>();
    let mut runner = with(&[(GAIN_IN, 9.0)]);
    let out = render(&mut runner, &input);
    let mut meter = Loudness::new(RATE);
    out[0]
        .iter()
        .zip(&out[1])
        .for_each(|(l, r)| meter.next(*l, *r));
    let m = runner.meters();
    for (name, at, span, want) in [
        ("momentary", MOMENTARY, LOUDNESS_SPAN, meter.momentary()),
        ("short term", SHORT_TERM, LOUDNESS_SPAN, meter.short_term()),
        ("integrated", INTEGRATED, LOUDNESS_SPAN, meter.integrated()),
        ("range", LOUDNESS_RANGE, RANGE_SPAN, meter.range()),
        ("true peak", HIGHEST, PEAK_SPAN, meter.true_peak()),
    ] {
        let got = read(m[at], span).expect(name);
        assert!((got - want).abs() < 0.1, "{name}: told {got}, read {want}");
    }
    assert!(read(0.0, LOUDNESS_SPAN).is_none());
    assert_eq!(Brimful::PARAMS[TARGET].default, -14.0);
}

// Integrated counts a pass from when the host starts playing, holds
// what it read once stopped, and starts again at Restart, either way.
#[test]
fn the_count_starts_again_when_the_host_plays_and_when_restart_is_flipped() {
    // Quiet enough that nothing is ridden: what goes out is what came
    // in, so the quieter pass reads 12 dB under the louder.
    let loud = made_mix(4.0)
        .into_iter()
        .map(|v| v * 0.1)
        .collect::<Vec<_>>();
    let quiet: Vec<f32> = loud.iter().map(|v| v * 0.25).collect();
    let silence = vec![0.0; RATE as usize];
    let mut runner = with(&[]);
    played(&mut runner, &loud, true);
    let first = integrated(&runner);
    // Stopping counts nothing again: it reads as it would had the
    // host played on into the same silence.
    let mut on = with(&[]);
    played(&mut on, &loud, true);
    played(&mut on, &silence, true);
    played(&mut runner, &silence, false);
    assert_eq!(integrated(&runner), integrated(&on), "held when stopped");
    played(&mut runner, &quiet, true);
    let second = integrated(&runner);
    assert!(
        (first - second - 12.04).abs() < 0.3,
        "the second pass alone: {first} then {second}"
    );
    runner.params[RESTART] = 1.0;
    played(&mut runner, &loud, true);
    assert!(
        (integrated(&runner) - first).abs() < 0.05,
        "from Restart: {}",
        integrated(&runner)
    );
}

// Off unless asked. Asked, every sample goes out on the word length,
// and the ceiling still holds, dither and all.
#[test]
fn dithered_every_sample_lands_on_the_word_length_and_the_ceiling_still_holds() {
    assert_eq!(Brimful::PARAMS[DITHER].default, 0.0);
    let input = made_mix(4.0);
    for (choice, bits) in [(1.0, 24), (5.0, 16)] {
        for shape in [0.0, 2.0] {
            let mut runner = with(&[(GAIN_IN, 12.0), (DITHER, choice), (SHAPE, shape)]);
            let out = render(&mut runner, &input);
            let top = (1u64 << (bits - 1)) as f64;
            for side in &out {
                for v in side {
                    let steps = *v as f64 * top;
                    assert_eq!(steps, steps.round(), "{bits} bits, shape {shape}");
                }
            }
            let mut meter = Loudness::new(RATE);
            out[0]
                .iter()
                .zip(&out[1])
                .for_each(|(l, r)| meter.next(*l, *r));
            assert!(
                meter.true_peak() <= -1.0,
                "{bits} bits, shape {shape}: {:.4} dB true peak",
                meter.true_peak()
            );
        }
    }
}

#[test]
fn dithered_digital_silence_comes_out_silent() {
    let mut input = vec![0.0; RATE as usize];
    input.extend(tone(440.0, 0.5, RATE as usize / 2));
    input.extend(vec![0.0; RATE as usize]);
    let mut runner = with(&[(DITHER, 5.0)]);
    let out = render(&mut runner, &input);
    let ends = [
        0..RATE as usize,
        input.len() - RATE as usize / 2..input.len(),
    ];
    for side in &out {
        for end in ends.clone() {
            assert!(side[end].iter().all(|v| *v == 0.0));
        }
    }
}

// As it opens, and at Init, nothing is pushed and the ceiling is at
// full scale: a sound that stays under full scale goes through as it
// came, only later. Tones, all under 20 kHz: reading true peak, the
// ceiling leaves out what is over 22 kHz, which is not a change heard.
#[test]
fn as_it_opens_nothing_is_pushed_and_a_sound_under_full_scale_goes_through_as_it_came() {
    for index in [GAIN_IN, PUSH, PUSH + 1, PUSH + 2, OUTPUT, HOLD, DITHER] {
        let p = &Brimful::PARAMS[index];
        assert_eq!(p.default, 0.0, "{}", p.key);
    }
    let n = 2 * RATE as usize;
    let mut input = vec![0.0f32; n];
    for (hz, level) in [
        (55.0, 0.4),
        (440.0, 0.2),
        (3000.0, 0.15),
        (9000.0, 0.1),
        (17_000.0, 0.05),
    ] {
        for (v, t) in input.iter_mut().zip(tone(hz, level, n)) {
            *v += t;
        }
    }
    let mut runner = Runner::<Brimful>::new(RATE, BLOCK);
    runner.settle();
    let late = runner.latency() as usize;
    let out = render(&mut runner, &input);
    let (mut off, mut was) = (0.0f64, 0.0f64);
    for i in late..n {
        off += (out[0][i] as f64 - input[i - late] as f64).powi(2);
        was += (input[i - late] as f64).powi(2);
    }
    let db = 10.0 * (off / was).log10();
    assert!(db < -70.0, "changed by {db:.1} dB of the sound");
}

// How far `a` is from `b`, in dB of `b`, from `from` on.
fn apart(a: &[f32], b: &[f32], from: usize) -> f64 {
    let (mut off, mut was) = (0.0f64, 0.0f64);
    for i in from..a.len().min(b.len()) {
        off += (a[i] as f64 - b[i] as f64).powi(2);
        was += (b[i] as f64).powi(2);
    }
    10.0 * (off / was).log10()
}

// The Mix is of the ridden bands with the sound as it was driven in,
// and it comes before the ceiling: under the ceiling, half a mix is
// half way between none and all of it.
#[test]
fn the_mix_is_of_the_ridden_bands_with_the_sound_driven_in_before_the_ceiling() {
    // Pushed 10 dB with the ceiling at full scale, the mix is ridden
    // and never reaches the ceiling, which holds by the sample here so
    // that under it the sound is left to the sample.
    let input: Vec<f32> = made_mix(4.0).into_iter().map(|v| v * 0.7).collect();
    let pushed = [
        (PUSH, 10.0),
        (PUSH + 1, 10.0),
        (PUSH + 2, 10.0),
        (OUTPUT, 0.0),
        (TRUE_PEAK, 0.0),
    ];
    let at = |mix: f64| {
        let mut settings = pushed.to_vec();
        settings.push((MIX, mix));
        let mut runner = with(&settings);
        let out = render(&mut runner, &input);
        assert!(fraction_to_db(runner.meters()[CEILING_GAIN]) > -0.01);
        (out[0].clone(), runner.latency() as usize)
    };
    let (none, late) = at(0.0);
    let (half, _) = at(50.0);
    let (all, _) = at(100.0);
    let came: Vec<f32> = vec![0.0; late]
        .into_iter()
        .chain(input.iter().copied())
        .collect();
    let kept = apart(&none, &came, late);
    assert!(
        kept < -100.0,
        "no mix is the sound driven in: {kept:.1} dB off"
    );
    let ridden = apart(&all, &came, late);
    assert!(
        ridden > -30.0,
        "all of it is ridden: {ridden:.1} dB from what came"
    );
    let between: Vec<f32> = none.iter().zip(&all).map(|(a, b)| 0.5 * (a + b)).collect();
    let off = apart(&half, &between, late);
    assert!(off < -80.0, "half a mix is {off:.1} dB from half way");
}

// Whatever the Mix, the ceiling comes after it and holds.
#[test]
fn at_any_mix_the_ceiling_still_holds() {
    let input = made_mix(4.0);
    for mix in [0.0, 35.0, 100.0] {
        let mut runner = with(&[(GAIN_IN, 12.0), (MIX, mix)]);
        let out = render(&mut runner, &input);
        let mut meter = Loudness::new(RATE);
        out[0]
            .iter()
            .zip(&out[1])
            .for_each(|(l, r)| meter.next(*l, *r));
        assert!(
            meter.true_peak() <= -1.0,
            "mix {mix}: {:.4} dB true peak",
            meter.true_peak()
        );
    }
}

// A runner for a render or for playing, the ridden bands off so the
// ceiling is all there is, at the When rendering setting given.
fn ceiling_alone(rendering: bool, render: f64) -> Runner<Brimful> {
    ceiling_alone_played(rendering, render, false)
}

// The same with When playing at As rendered, or at Light.
fn ceiling_alone_played(rendering: bool, render: f64, played: bool) -> Runner<Brimful> {
    let mut runner = Runner::<Brimful>::new(RATE, BLOCK);
    let played = if played { 1.0 } else { 0.0 };
    for (index, value) in [
        (RIDE, 0.0),
        (OUTPUT, 0.0),
        (RENDER, render),
        (PLAYED, played),
    ] {
        runner.params[index] = Brimful::PARAMS[index].normalized(value);
    }
    runner.set_rendering(rendering);
    runner.settle();
    runner
}

// A low drum struck four times a second, 6 dB over the ceiling at its
// highest, with a quiet steady tone at 5 kHz riding on it.
fn drum_and_tone(n: usize) -> Vec<f32> {
    (0..n)
        .map(|i| {
            let t = i as f64 / RATE as f64;
            let beat = (t * 4.0).fract() / 4.0;
            let drum = 2.1 * (std::f64::consts::TAU * 55.0 * beat).sin() * (-beat * 5.0).exp();
            (drum + 0.05 * (std::f64::consts::TAU * 5000.0 * t).sin()) as f32
        })
        .collect()
}

// A gain turns everything down for the sake of the drum, the tone
// with it. A render at Best holds the ceiling by the least change
// that holds it (`kit_dsp::LeastChange`), put where the drum hides
// it, and the tone rides through.
#[test]
fn in_a_render_at_best_what_rides_on_a_drum_over_the_ceiling_is_not_turned_down_with_it() {
    let n = 2 * RATE as usize;
    let input = drum_and_tone(n);
    let tone = |rendering: bool| {
        let mut runner = ceiling_alone(rendering, 0.0);
        let late = runner.latency() as usize;
        let mut padded = input.clone();
        padded.extend(std::iter::repeat_n(0.0, late));
        let out = render(&mut runner, &padded);
        let mut meter = Loudness::new(RATE);
        out[0].iter().for_each(|&v| meter.next(v, v));
        (
            db(level_of(&out[0][late + n / 2..late + n], 5000.0) / 0.05),
            meter.true_peak(),
        )
    };
    let ((rendered, rendered_peak), (played, played_peak)) = (tone(true), tone(false));
    assert!(
        played < -1.0,
        "playing, the tone came out at {played:.2} dB"
    );
    assert!(
        rendered > -0.2,
        "rendering, the tone came out at {rendered:.2} dB"
    );
    // And the ceiling holds by true peak either way.
    assert!(rendered_peak <= 0.0, "rendering: {rendered_peak:.3} dB");
    assert!(played_peak <= 0.0, "playing: {played_peak:.3} dB");
}

#[test]
fn in_a_render_at_best_it_is_a_frame_later_and_says_so() {
    let (mut rendering, mut playing) = (ceiling_alone(true, 0.0), ceiling_alone(false, 0.0));
    assert_eq!(rendering.latency(), playing.latency() + 1024);
    // A click well under the ceiling comes out as late as is said.
    let late = rendering.latency() as usize;
    let mut click = vec![0.0f32; late + 4096];
    click[1000] = 0.25;
    let out = render(&mut rendering, &click);
    let found = (0..out[0].len()).fold(0, |best, i| match out[0][i].abs() > out[0][best].abs() {
        true => i,
        false => best,
    });
    assert_eq!(found, 1000 + late);
    // And as it comes out when playing, a frame sooner.
    let played = render(&mut playing, &click);
    let same = (0..2048).all(|i| (out[0][i + 1024] - played[0][i]).abs() < 1e-6);
    assert!(same, "the click in a render is not the click as played");
}

#[test]
fn a_render_as_playing_is_what_was_played_to_the_last_bit() {
    let input = drum_and_tone(RATE as usize);
    let (mut rendering, mut playing) = (ceiling_alone(true, 1.0), ceiling_alone(false, 1.0));
    assert_eq!(rendering.latency(), playing.latency());
    let (a, b) = (render(&mut rendering, &input), render(&mut playing, &input));
    assert!(
        a[0].iter()
            .zip(&b[0])
            .all(|(x, y)| x.to_bits() == y.to_bits())
    );
}

// When playing at As rendered: the export's ceiling while playing, for whoever
// will wait for it. It is off until asked for.
#[test]
fn playing_is_light_until_asked() {
    assert_eq!(Brimful::PARAMS[PLAYED].default_norm(), 0.0);
}

#[test]
fn played_as_exported_is_the_export_at_best_to_the_last_bit_and_half_a_frame_later() {
    let input = drum_and_tone(RATE as usize);
    let mut exported = ceiling_alone(true, 0.0);
    let mut played = ceiling_alone_played(false, 0.0, true);
    let plain = ceiling_alone(false, 0.0).latency();
    // A frame for the export, and half a frame more to spread the
    // work over while playing.
    assert_eq!(exported.latency(), plain + 1024);
    assert_eq!(played.latency(), plain + 1536);
    let mut padded = input.clone();
    padded.extend(std::iter::repeat_n(0.0, 512));
    let (a, b) = (render(&mut exported, &input), render(&mut played, &padded));
    let same = a[0]
        .iter()
        .zip(&b[0][512..])
        .all(|(x, y)| x.to_bits() == y.to_bits());
    assert!(same, "played as exported is not the export");
    // And it is not the plain ceiling: what rides on the drum is kept.
    let late = played.latency() as usize;
    let n = input.len();
    let mut again = input.clone();
    again.extend(std::iter::repeat_n(0.0, late));
    let mut fresh = ceiling_alone_played(false, 0.0, true);
    let out = render(&mut fresh, &again);
    let tone = db(level_of(&out[0][late + n / 2..late + n], 5000.0) / 0.05);
    assert!(tone > -0.2, "the tone came out at {tone:.2} dB");
}

#[test]
fn played_as_exported_a_render_of_either_kind_is_what_was_played() {
    let input = drum_and_tone(RATE as usize);
    for render_as in [0.0, 1.0] {
        let mut playing = ceiling_alone_played(false, render_as, true);
        let mut rendering = ceiling_alone_played(true, render_as, true);
        assert_eq!(rendering.latency(), playing.latency());
        let (a, b) = (render(&mut playing, &input), render(&mut rendering, &input));
        assert!(
            a[0].iter()
                .zip(&b[0])
                .all(|(x, y)| x.to_bits() == y.to_bits()),
            "{render_as}"
        );
    }
}

// Not a check: what When playing at As rendered costs, printed, on a sound that
// is over the ceiling all the time, which is the most it can cost.
// `cargo test -p brimful what_playing_as_exported_costs -- --ignored --nocapture`
#[test]
#[ignore]
fn what_playing_as_exported_costs() {
    for rate in [44_100.0f32, 48_000.0, 96_000.0] {
        let hot: Vec<f32> = (0..(2.0 * rate) as usize)
            .map(|i| {
                let t = i as f64 / rate as f64;
                let turn = |hz: f64| (std::f64::consts::TAU * hz * t).sin();
                (0.9 * turn(60.0) + 0.6 * turn(220.0) + 0.4 * turn(1318.5) + 0.2 * turn(5000.0))
                    as f32
            })
            .collect();
        for block in [16usize, 64, 512] {
            for played in [false, true] {
                let cost = kit_test::budget::cost(
                    rate,
                    block,
                    &hot,
                    || {
                        let mut runner = Runner::<Brimful>::new(rate, block);
                        runner.params[PLAYED] = if played { 1.0 } else { 0.0 };
                        runner.settle();
                        runner
                    },
                    |runner, chunk| {
                        runner.run(
                            chunk.len(),
                            Transport::default(),
                            |_, s, into| into.copy_from_slice(&chunk[s..s + into.len()]),
                            |_, _, _| {},
                            |_| {},
                        );
                    },
                );
                println!(
                    "{rate} Hz, blocks of {block}, played as exported {played}: {:.0}% of a core, worst block {:.0}%",
                    cost.mean * 100.0,
                    cost.worst * 100.0
                );
            }
        }
    }
}
