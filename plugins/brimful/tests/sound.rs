//! What Brimful itself promises: written before the code that keeps
//! each promise.

use brimful::RENDER;
use brimful::{
    AHEAD, BAND_LEVELS, Brimful, CEILING_GAIN, GAIN_IN, HEAR, HEAR_LOW, HEAR_OUT, HEAR_TAKEN, HOLD,
    LEAN, MATCH, OUTPUT, PUSH, RIDE, ROUND, TRUE_PEAK, lean_told,
};
use kit::level::fraction_to_db;
use kit::{Param, Plugin, Runner};
use kit_dsp::Loudness;

const RATE: f32 = 48_000.0;
const BLOCK: usize = 256;

// A runner with each named setting at a value in its own terms, started
// as a host would start it, so the latency is what they ask for.
fn with(settings: &[(usize, f64)]) -> Runner<Brimful> {
    let mut runner = Runner::<Brimful>::new(RATE, BLOCK);
    for &(index, plain) in settings {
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
