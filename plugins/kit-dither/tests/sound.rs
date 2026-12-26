//! What Kit Dither promises: that it is the kit's dither and nothing
//! else. Written before the code that keeps each promise.

use kit::{Param, Plugin, Runner};
use kit_dither::{
    BITS_IN, BITS_OUT, BYPASS, DITHER, HEAR, HISS_HEARD, KitDither, MOST_BITS, SHAPE, bits_used,
};
use kit_dsp::{Dither, DitherShape};
use kit_test::signals;

const RATE: f32 = 48_000.0;

fn at_rate(rate: f32, settings: &[(usize, f64)]) -> Runner<KitDither> {
    let mut runner = Runner::<KitDither>::new(rate, 256);
    for &(index, plain) in settings {
        let p: &Param = &KitDither::PARAMS[index];
        runner.params[index] = p.normalized(plain);
    }
    runner.settle();
    runner
}

fn with(settings: &[(usize, f64)]) -> Runner<KitDither> {
    at_rate(RATE, settings)
}

fn render(runner: &mut Runner<KitDither>, x: &[f32]) -> Vec<Vec<f32>> {
    let other: Vec<f32> = x.iter().map(|v| v * 0.6).collect();
    runner.render(&[x.to_vec(), other], x.len(), 256)
}

// Each choice of Dither past Off, and its word length.
const LENGTHS: [(f64, u32); 5] = [(1.0, 24), (2.0, 22), (3.0, 20), (4.0, 18), (5.0, 16)];

#[test]
fn it_is_the_kits_dither_to_the_last_bit_at_every_length_and_shape() {
    let voice = signals::sung(RATE);
    for (choice, bits) in LENGTHS {
        for shape in 0..3 {
            let out = render(
                &mut with(&[(DITHER, choice), (SHAPE, shape as f64)]),
                &voice,
            );
            let mut kits = Dither::new(RATE);
            kits.set(Some(bits), DitherShape::from_choice(shape));
            for (i, v) in voice.iter().enumerate() {
                let (l, r) = kits.next(*v, v * 0.6);
                assert_eq!(
                    (out[0][i], out[1][i]),
                    (l, r),
                    "{bits} bits, shape {shape}, at {i}"
                );
            }
        }
    }
}

#[test]
fn every_sample_lands_on_the_word_length() {
    let voice = signals::sung(RATE);
    for (choice, bits) in LENGTHS {
        let out = render(&mut with(&[(DITHER, choice)]), &voice);
        let longest = out.iter().flatten().map(|v| bits_used(*v)).max();
        assert_eq!(longest, Some(bits));
    }
}

#[test]
fn off_and_bypassed_the_sound_goes_through_to_the_bit() {
    let voice = signals::sung(RATE);
    for settings in [
        &[(DITHER, 0.0)] as &[(usize, f64)],
        &[(DITHER, 5.0), (BYPASS, 1.0)],
    ] {
        let mut runner = with(settings);
        // Past the moment a bypass is crossed to in.
        runner.render(&vec![vec![0.0; 9600]; 2], 9600, 256);
        let out = render(&mut runner, &voice);
        assert!(out[0].iter().zip(&voice).all(|(a, b)| a == b));
    }
}

#[test]
fn it_opens_dithering_to_24_bits_with_its_hiss_out_of_the_way() {
    let shown = |i: usize| {
        let p = &KitDither::PARAMS[i];
        p.display(p.default_norm())
    };
    assert_eq!(
        (shown(DITHER), shown(SHAPE)),
        ("24 bits".into(), "Strong".into())
    );
    assert_eq!(with(&[]).latency(), 0);
}

#[test]
fn silence_stays_silent() {
    let out = render(&mut with(&[(DITHER, 5.0)]), &vec![0.0; 48_000]);
    assert!(out.iter().flatten().all(|v| *v == 0.0));
}

// The page is told how long the words are, coming in and going out.
#[test]
fn it_tells_how_many_bits_come_in_and_go_out() {
    let told = |runner: &Runner<KitDither>, meter: usize| {
        (runner.meters()[meter] * MOST_BITS as f64).round() as u32
    };
    let step = |bits: i32| 2f32.powi(bits - 1);
    let voice = signals::sung(RATE);
    let cut = |bits: i32| -> Vec<f32> {
        voice
            .iter()
            .map(|v| (v * step(bits)).round() / step(bits))
            .collect()
    };
    for (choice, bits) in LENGTHS {
        let mut runner = with(&[(DITHER, choice)]);
        render(&mut runner, &voice);
        assert_eq!(told(&runner, BITS_OUT), bits);
        // What was made in floating point has no word length to speak
        // of: longer than any file's.
        assert!(told(&runner, BITS_IN) > 24);
    }
    // The right side is the left at another level, so both are given
    // the same here: a sound already cut to 16 bits says so.
    for bits in [16, 24] {
        let mut runner = with(&[(DITHER, 0.0)]);
        let x = cut(bits);
        runner.render(&[x.clone(), x.clone()], x.len(), 256);
        assert_eq!(told(&runner, BITS_IN), bits as u32);
        assert_eq!(told(&runner, BITS_OUT), bits as u32);
        // And silence uses none, once the last of the sound is out of
        // mind.
        let quiet = vec![0.0; RATE as usize];
        runner.render(&[quiet.clone(), quiet], RATE as usize, 256);
        assert_eq!(told(&runner, BITS_IN), 0);
    }
}

#[test]
fn a_word_is_as_long_as_the_lowest_bit_it_uses() {
    for (x, bits) in [
        (0.0, 0),
        (-1.0, 1),
        (0.5, 2),
        (0.75, 3),
        (2f32.powi(-15), 16),
        (0.5 + 2f32.powi(-15), 16),
        (-3.0 * 2f32.powi(-23), 24),
        (f32::NAN, 0),
    ] {
        assert_eq!(bits_used(x), bits, "{x}");
    }
}

// Hear plays the hiss alone, as loud at any word length.
#[test]
fn the_hiss_alone_is_what_was_put_on_turned_up_to_be_heard() {
    let voice = signals::sung(RATE);
    for (choice, bits) in LENGTHS {
        let settings = [(DITHER, choice), (SHAPE, 0.0)];
        let out = render(&mut with(&settings), &voice);
        let alone = render(&mut with(&[settings[0], settings[1], (HEAR, 1.0)]), &voice);
        let up = HISS_HEARD * 2f32.powi(bits as i32);
        for (i, v) in voice.iter().enumerate() {
            assert!((alone[0][i] - (out[0][i] - v) * up).abs() < 1e-6);
        }
        let loud = (alone[0].iter().map(|v| v * v).sum::<f32>() / voice.len() as f32).sqrt();
        assert!(
            (0.8..1.2).contains(&(loud / HISS_HEARD)),
            "{bits} bits: {loud}"
        );
    }
}

/// How loud the hiss of 16 bits is at a pitch, in dB against a sine at
/// full scale, over as wide a band as the ear hears together there. The
/// page draws it from the same sums as the sound's, and `ui/test.js`
/// holds the drawing to this table.
const HISS: [(f32, usize, [f64; 3]); 6] = [
    (44_100.0, 0, [-115.5, -110.7, -105.5]),
    (44_100.0, 1, [-120.9, -120.0, -101.8]),
    (44_100.0, 2, [-130.3, -133.3, -100.5]),
    (48_000.0, 2, [-132.1, -134.9, -102.5]),
    (96_000.0, 1, [-127.8, -125.8, -109.1]),
    (96_000.0, 2, [-143.9, -145.8, -113.5]),
];
const PITCHES: [f64; 3] = [1000.0, 3500.0, 12_000.0];

#[test]
fn the_hiss_is_as_loud_at_each_pitch_as_the_page_draws_it() {
    for (rate, shape, want) in HISS {
        // A steady sound far over a step of the last bit, so what is
        // put on is hiss and nothing else.
        let n = 1 << 18;
        let x: Vec<f32> = (0..n)
            .map(|i| (0.3 * (i as f64 * 0.0137).sin() + 0.2 * (i as f64 * 0.311).sin()) as f32)
            .collect();
        let settings = [(DITHER, 5.0), (SHAPE, shape as f64)];
        let out = at_rate(rate, &settings).render(&[x.clone(), x.clone()], n, 256);
        let hiss: Vec<f64> = out[0]
            .iter()
            .zip(&x)
            .map(|(o, x)| *o as f64 - *x as f64)
            .collect();
        for (hz, want) in PITCHES.into_iter().zip(want) {
            let got = level_at(&hiss, rate as f64, hz);
            assert!(
                (got - want).abs() < 0.8,
                "{rate} Hz, shape {shape}, {hz} Hz: {got:.1} dB for {want}"
            );
        }
    }
}

// The power of `x` within half the ear's width either side of `hz`, in
// dB against a sine at full scale.
fn level_at(x: &[f64], rate: f64, hz: f64) -> f64 {
    const SIZE: usize = 4096;
    let fft = kit_dsp::Fft::new(SIZE);
    let wide = 24.7 * (4.37 * hz / 1000.0 + 1.0);
    let window: Vec<f64> = (0..SIZE)
        .map(|i| 0.5 - 0.5 * (std::f64::consts::TAU * i as f64 / SIZE as f64).cos())
        .collect();
    let whole: f64 = window.iter().map(|w| w * w).sum();
    let mut density = 0.0;
    let parts = x.len() / SIZE;
    let bins: Vec<usize> = (1..SIZE / 2)
        .filter(|k| (*k as f64 * rate / SIZE as f64 - hz).abs() <= wide / 2.0)
        .collect();
    for part in x.as_chunks::<SIZE>().0 {
        let mut re: Vec<f64> = part.iter().zip(&window).map(|(x, w)| x * w).collect();
        let mut im = vec![0.0; SIZE];
        fft.run(&mut re, &mut im, false);
        density += bins
            .iter()
            .map(|&k| re[k] * re[k] + im[k] * im[k])
            .sum::<f64>()
            / bins.len() as f64;
    }
    // Power for each hertz, both halves of the spectrum together.
    let a_hertz = 2.0 * density / parts as f64 / whole / rate;
    10.0 * (a_hertz * wide / 0.5).log10()
}
