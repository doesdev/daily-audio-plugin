//! What Brimful itself promises: written before the code that keeps
//! each promise.

use brimful::{
    AHEAD, BAND_LEVELS, Brimful, CEILING_GAIN, DITHER, FALL, GAIN_IN, GAINS, HEAR, HEAR_LOW,
    HEAR_OUT, HEAR_TAKEN, HIGHEST, HOLD, INTEGRATED, LEAN, LOUDNESS_RANGE, LOUDNESS_SPAN, MATCH,
    MIX, MOMENTARY, OUTPUT, PACE, PUSH, RANGE_SPAN, RESTART, RIDE, ROUND, SHAPE, SHORT_TERM,
    TARGET, TOGETHER, TRUE_PEAK,
};
use brimful::{DEPTHS, FILE, FOLLOW, LIGHT, PLAYING, PRISTINE, TONES};
use kit::level::{PEAK_SPAN, fraction_to_db, lean_told, read};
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

// A loud bar of a mix, its highest sample at full scale.
fn made_mix(seconds: f32) -> Vec<f32> {
    kit_test::signals::made_mix(RATE, seconds)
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

// What each band has lost after a loud second and then a while of quiet,
// in dB, by its own meters.
fn lost(settings: &[(usize, f64)], quiet: f32) -> [f32; 3] {
    let (loud, soft) = (RATE as usize, (quiet * RATE) as usize);
    let input: Vec<f32> = [100.0, 1000.0, 12_000.0]
        .map(|hz| tone(hz, 0.6, loud + soft))
        .into_iter()
        .reduce(|a, b| sum(&a, &b))
        .unwrap();
    let mut runner = with(&[&[(OUTPUT, 0.0), (ROUND, 0.0), (FALL, 300.0)], settings].concat());
    render(&mut runner, &input[..loud]);
    let input: Vec<f32> = input[loud..].iter().map(|x| x * 0.1).collect();
    if soft > 0 {
        render(&mut runner, &input);
    }
    let meters = runner.meters();
    [0, 1, 2].map(|band| {
        let at = |k: usize| fraction_to_db(meters[BAND_LEVELS + 2 * band + k]);
        at(0) - at(1)
    })
}

#[test]
fn each_band_comes_back_in_its_own_time() {
    let pushed = [(PUSH, 10.0), (PUSH + 1, 10.0), (PUSH + 2, 10.0)];
    let after = |paces: [f64; 3]| {
        let paces = [0, 1, 2].map(|band| (PACE + band, paces[band]));
        lost(&[pushed, paces].concat(), 0.1)
    };
    let alike = after([100.0; 3]);
    let [low, middle, top] = after([300.0, 100.0, 50.0]);
    assert!(
        low > alike[0] + 1.0,
        "slower, the low end is down {low}, was {}",
        alike[0]
    );
    assert!((middle - alike[1]).abs() < 0.01, "the middle is as it was");
    assert!(
        top < alike[2] - 1.0,
        "sooner, the top is down {top}, was {}",
        alike[2]
    );
}

#[test]
fn kept_together_the_bands_go_down_with_the_one_ridden_hardest() {
    let low_only = |together: f64| {
        let quiet = [(PUSH, 10.0), (PUSH + 1, -5.0), (PUSH + 2, -5.0)];
        lost(&[&quiet[..], &[(TOGETHER, together)]].concat(), 0.0)
    };
    let [low, middle, top] = low_only(0.0);
    assert!(
        low > 1.5 && middle.abs() < 0.1 && top.abs() < 0.1,
        "{low} {middle} {top}"
    );
    let [low, middle, top] = low_only(100.0);
    assert!(
        (middle - low).abs() < 0.3 && (top - low).abs() < 0.3,
        "{low} {middle} {top}"
    );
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
        // The file its own, at Pristine.
        runner.params[FOLLOW] = 0.0;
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

// A file that follows is what is heard, to the bit, at 96 kHz, where
// Light makes things cheaper and Pristine does not.
#[test]
fn a_file_as_heard_is_what_is_heard_to_the_bit_at_96_khz() {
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
        runner.set_rendering(rendering);
        runner.render(&[busy.clone(), busy.clone()], n, 256)
    };
    assert!(out(false) == out(true), "the file is not what is heard");
}

// Each reading, sent to the page as a share of its span, is what a
// loudness meter reads of what goes out.
#[test]
fn the_loudness_going_out_is_told_as_a_meter_reads_it() {
    // Quieter at first: a sound that is as loud all through has no range
    // to tell.
    let input = made_mix(8.0)
        .into_iter()
        .enumerate()
        .map(|(i, v)| v * if i < 4 * RATE as usize { 0.1 } else { 0.5 })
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
// ceiling is all there is: playing at one of `DEPTHS`, the file
// following or at a depth of its own.
fn ceiling_alone(rendering: bool, playing: usize, file: Option<usize>) -> Runner<Brimful> {
    let mut runner = Runner::<Brimful>::new(RATE, BLOCK);
    for (index, value) in [
        (RIDE, 0.0),
        (OUTPUT, 0.0),
        (PLAYING, playing as f64),
        (FOLLOW, file.is_none() as u8 as f64),
        (FILE, file.unwrap_or(PRISTINE) as f64),
    ] {
        runner.params[index] = Brimful::PARAMS[index].normalized(value);
    }
    runner.set_rendering(rendering);
    runner.settle();
    runner
}

fn same_bits(a: &[f32], b: &[f32]) -> bool {
    a.iter().zip(b).all(|(x, y)| x.to_bits() == y.to_bits())
}

// How the quiet tone riding on the drum came out, in dB against how
// it went in, and the true peak of what came out, in dB.
fn tone_kept(mut runner: Runner<Brimful>) -> (f64, f32) {
    let n = 2 * RATE as usize;
    let late = runner.latency() as usize;
    let mut padded = drum_and_tone(n);
    padded.extend(std::iter::repeat_n(0.0, late));
    let out = render(&mut runner, &padded);
    let mut meter = Loudness::new(RATE);
    out[0].iter().for_each(|&v| meter.next(v, v));
    (
        db(level_of(&out[0][late + n / 2..late + n], 5000.0) / 0.05),
        meter.true_peak(),
    )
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

// A new Brimful plays Light, and its file is what is heard.
#[test]
fn a_new_one_plays_light_and_its_file_is_as_heard() {
    let at = |index: usize| Brimful::PARAMS[index].default_norm();
    assert_eq!((at(PLAYING), at(FOLLOW), at(FILE)), (0.0, 1.0, 1.0));
    assert_eq!(Brimful::PARAMS[TONES].default, kit_dsp::TONE as f64);
    let input = drum_and_tone(RATE as usize);
    let out = |rendering: bool| {
        let mut runner = Runner::<Brimful>::new(RATE, BLOCK);
        runner.set_rendering(rendering);
        runner.settle();
        (runner.latency(), render(&mut runner, &input))
    };
    let ((late, played), (file_late, file)) = (out(false), out(true));
    assert_eq!(late, file_late);
    assert!(same_bits(&played[0], &file[0]));
}

// A gain turns everything down for the sake of the drum, the tone
// with it. Past Light the ceiling is held by the least change that
// holds it (`kit_dsp::LeastChange`), put where the drum hides it, and
// the tone rides through: more of it at each depth.
#[test]
fn past_light_what_rides_on_a_drum_over_the_ceiling_is_not_turned_down_with_it() {
    let kept: Vec<(f64, f32)> = (0..DEPTHS.len())
        .map(|depth| tone_kept(ceiling_alone(false, depth, None)))
        .collect();
    for (depth, (_, peak)) in kept.iter().enumerate() {
        assert!(*peak <= 0.0, "{}: true peak {peak:.3} dB", DEPTHS[depth]);
    }
    let tone = |depth: usize| kept[depth].0;
    assert!(tone(LIGHT) < -1.0, "Light: {:.2} dB", tone(LIGHT));
    assert!(tone(1) > -0.5, "Fair: {:.2} dB", tone(1));
    assert!(tone(2) > -0.3, "Fine: {:.2} dB", tone(2));
    assert!(tone(PRISTINE) > -0.2, "Pristine: {:.2} dB", tone(PRISTINE));
}

// Each depth is a different sound, and the three past Light are as
// late as each other: 32 ms more than Light at 48 kHz.
#[test]
fn the_three_depths_past_light_are_as_late_as_each_other_and_do_not_sound_alike() {
    let input = drum_and_tone(RATE as usize);
    let light = ceiling_alone(false, LIGHT, None).latency();
    let outs: Vec<Vec<f32>> = (1..DEPTHS.len())
        .map(|depth| {
            let mut runner = ceiling_alone(false, depth, None);
            assert_eq!(runner.latency(), light + 1536, "{}", DEPTHS[depth]);
            render(&mut runner, &input).swap_remove(0)
        })
        .collect();
    assert!(!same_bits(&outs[0], &outs[1]) && !same_bits(&outs[1], &outs[2]));
}

// A depth changed between the three past Light is taken as it plays,
// with no restart: what follows is what that depth makes.
#[test]
fn a_depth_past_light_changed_while_playing_is_taken_without_a_restart() {
    let input = drum_and_tone(RATE as usize);
    let mut runner = ceiling_alone(false, PRISTINE, None);
    render(&mut runner, &input);
    runner.params[PLAYING] = Brimful::PARAMS[PLAYING].normalized(1.0);
    render(&mut runner, &input);
    let moved = render(&mut runner, &input);
    let mut fair = ceiling_alone(false, 1, None);
    (0..2).for_each(|_| {
        render(&mut fair, &input);
    });
    let was = render(&mut fair, &input);
    let off = apart(&moved[0], &was[0], 0);
    assert!(off < -100.0, "{off:.0} dB from what Fair makes");
    // Which is not what Pristine makes.
    let mut pristine = ceiling_alone(false, PRISTINE, None);
    (0..2).for_each(|_| {
        render(&mut pristine, &input);
    });
    let off = apart(&render(&mut pristine, &input)[0], &was[0], 0);
    assert!(off > -80.0, "Pristine is {off:.0} dB from Fair");
}

// A file that follows is what was played, to the last bit and as
// late, at every depth.
#[test]
fn a_file_as_heard_is_what_was_played_to_the_last_bit_at_every_depth() {
    let input = drum_and_tone(RATE as usize);
    for (depth, name) in DEPTHS.iter().enumerate() {
        let mut playing = ceiling_alone(false, depth, None);
        let mut rendering = ceiling_alone(true, depth, None);
        assert_eq!(rendering.latency(), playing.latency(), "{name}");
        let (a, b) = (render(&mut playing, &input), render(&mut rendering, &input));
        assert!(same_bits(&a[0], &b[0]), "{name}");
    }
}

// A file of its own is made at its own depth, whatever is played:
// Pristine under Light keeps the tone, a frame later, and says so;
// Light under Pristine is the gain.
#[test]
fn a_file_of_its_own_is_made_at_its_own_depth_whatever_is_played() {
    let (file, _) = tone_kept(ceiling_alone(true, LIGHT, Some(PRISTINE)));
    assert!(file > -0.2, "a Pristine file under Light: {file:.2} dB");
    let (file, _) = tone_kept(ceiling_alone(true, PRISTINE, Some(LIGHT)));
    assert!(file < -1.0, "a Light file under Pristine: {file:.2} dB");
    let mut rendering = ceiling_alone(true, LIGHT, Some(PRISTINE));
    let mut playing = ceiling_alone(false, LIGHT, Some(PRISTINE));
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
    assert!(same, "the click in a file is not the click as played");
}

// Pristine played is the Pristine file of its own, to the last bit,
// half a frame later: the same work, spread.
#[test]
fn pristine_played_is_the_pristine_file_to_the_last_bit_half_a_frame_later() {
    let input = drum_and_tone(RATE as usize);
    let mut file = ceiling_alone(true, LIGHT, Some(PRISTINE));
    let mut played = ceiling_alone(false, PRISTINE, None);
    assert_eq!(played.latency(), file.latency() + 512);
    let mut padded = input.clone();
    padded.extend(std::iter::repeat_n(0.0, 512));
    let (a, b) = (render(&mut file, &input), render(&mut played, &padded));
    assert!(same_bits(&a[0], &b[0][512..]));
}

// A project saved before the depths opens as it was: When rendering
// at Best and When playing at Light is a file of its own at Pristine
// under Light; As rendered is Pristine played; As playing follows.
#[test]
fn a_project_saved_before_the_depths_opens_as_it_was() {
    let opened = |render: f64, played: f64| {
        let mut runner = Runner::<Brimful>::new(RATE, BLOCK);
        // As 0.1.7 saved them: its two choices of two, and nothing
        // for what it did not have, which then stands at its start.
        (runner.params[FOLLOW], runner.params[PLAYING]) = (render, played);
        let at = |index: usize| Brimful::PARAMS[index].plain(runner.params[index]);
        (at(PLAYING) as usize, at(FOLLOW) >= 0.5, at(FILE) as usize)
    };
    assert_eq!(opened(0.0, 0.0), (LIGHT, false, PRISTINE));
    assert_eq!(opened(0.0, 1.0), (PRISTINE, false, PRISTINE));
    assert_eq!(opened(1.0, 0.0), (LIGHT, true, PRISTINE));
}

// Spare tones is a lever of the least change: past Light it is a
// different sound that holds the ceiling as well, and at Light, a
// gain, it is nothing. What it does to the sound is the kit's to
// test (`kit_dsp::LeastChange::set_tone`).
#[test]
fn spare_tones_changes_what_is_heard_past_light_and_nothing_at_light() {
    let input = drum_and_tone(RATE as usize);
    let out = |depth: usize, tones: f64| {
        let mut runner = ceiling_alone(false, depth, None);
        runner.params[TONES] = Brimful::PARAMS[TONES].normalized(tones);
        let out = render(&mut runner, &input).swap_remove(0);
        let mut meter = Loudness::new(RATE);
        out.iter().for_each(|&v| meter.next(v, v));
        assert!(meter.true_peak() <= 0.0, "{}, {tones}", DEPTHS[depth]);
        out
    };
    assert!(same_bits(&out(LIGHT, 0.0), &out(LIGHT, 18.0)));
    let off = apart(&out(PRISTINE, 0.0), &out(PRISTINE, 18.0), 0);
    assert!(off > -80.0, "the two are {off:.0} dB apart");
}

// Not a check: what each depth costs to play, printed, on a sound
// that is over the ceiling all the time, which is the most it can
// cost.
// `cargo test --release -p brimful what_each_depth_costs_to_play -- --ignored --nocapture`
#[test]
#[ignore]
fn what_each_depth_costs_to_play() {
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
            for (depth, name) in DEPTHS.iter().enumerate() {
                let cost = kit_test::budget::cost(
                    rate,
                    block,
                    &hot,
                    || {
                        let mut runner = Runner::<Brimful>::new(rate, block);
                        runner.params[PLAYING] = Brimful::PARAMS[PLAYING].normalized(depth as f64);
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
                    "{rate} Hz, blocks of {block}, {}: {:.1}% of a core, worst block {:.0}%",
                    name,
                    cost.mean * 100.0,
                    cost.worst * 100.0
                );
            }
        }
    }
}

// An editor looks a few times for every ten blocks or so. What it is
// shown is the most that was taken since, not the least.
#[test]
fn what_the_ceiling_took_between_two_looks_is_not_lost_to_the_blocks_it_took_nothing_in() {
    let mut runner = with(&[(RIDE, 0.0), (OUTPUT, -6.0)]);
    let row = &Brimful::METERS[CEILING_GAIN];
    let hum = |i: usize| (i as f32 * 0.03).sin();
    // Loud for a moment, then well under the ceiling for longer than
    // the gain takes to come back.
    let x: Vec<f32> = (0..BLOCK * 600)
        .map(|i| hum(i) * if i < BLOCK * 20 { 1.0 } else { 0.1 })
        .collect();
    let mut told = Vec::new();
    for piece in x.as_chunks::<BLOCK>().0 {
        runner.render(&[piece.to_vec(), piece.to_vec()], BLOCK, BLOCK);
        told.push(runner.meters()[CEILING_GAIN]);
    }
    let least = told.iter().skip(1).copied().fold(1.0, f64::min);
    assert!(least < 0.95, "it took {least} of a meter");
    assert!(*told.last().expect("some") > 0.999, "and then nothing");
    let kept = told.iter().skip(1).map(|&t| row.kept(t)).max();
    let shown = row.from_kept(kept.expect("some")).expect("told");
    assert!((shown - least).abs() < 1e-9, "{shown} for {least}");
}

// What the owner's ear went by when he ranked ways to do this on a mix
// of his (`docs/limiter.md`): how much is left of the front of a
// strike, and how far the middle of the sound is moved.
#[test]
fn as_it_opens_a_strike_keeps_more_of_its_front_and_no_more_is_moved_than_by_one_gain() {
    let left = made_mix(8.0).iter().map(|v| v * 1.4).collect::<Vec<f32>>();
    let before: Vec<[f32; 2]> = left.iter().map(|v| [*v, *v]).collect();
    let said = |settings: &[(usize, f64)]| {
        let mut runner = with(settings);
        let late = runner.latency() as usize;
        let mut long = left.clone();
        long.resize(left.len() + late, 0.0);
        let out = render(&mut runner, &long);
        let after: Vec<[f32; 2]> = out[0][late..]
            .iter()
            .zip(&out[1][late..])
            .map(|(l, r)| [*l, *r])
            .collect();
        let said = kit_test::words::said(RATE, &before, &after);
        (said.edge_db, said.moved_db.iter().sum::<f64>() / 5.0)
    };
    let (now, one) = (said(&[]), said(&[(GAINS, 0.0), (AHEAD, 3.0)]));
    println!("edge and moved: {now:.2?} as it opens, {one:.2?} by one gain");
    assert!(
        now.0 > one.0 + 0.5,
        "the front: {:.2} for {:.2} dB",
        now.0,
        one.0
    );
    assert!(
        now.1 < one.1 + 0.01,
        "moved: {:.2} for {:.2} dB",
        now.1,
        one.1
    );
}
