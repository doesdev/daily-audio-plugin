//! The sounds the demos and the scenes play: a pad that swells and
//! falls back, and a drummer who plays softly and then hard, and the
//! song they are in.

use kit::{Plugin, Runner, Transport};
use kit_test::signals;
use std::f32::consts::TAU;
use trickle::Trickle;

pub const RATE: f32 = 48_000.0;
pub const BLOCK: usize = 480;
/// 100 beats a minute: a beat and a bar of four, in samples.
pub const BEAT: usize = 28_800;
pub const BAR: usize = BEAT * 4;

fn gain(db: f32) -> f32 {
    10f32.powf(db / 20.0)
}

fn put(out: &mut [f32], at: i64, db: f32, sound: impl Iterator<Item = f32>) {
    let from = at.max(0) as usize;
    if let Some(out) = out.get_mut(from..) {
        out.iter_mut()
            .zip(sound)
            .for_each(|(o, s)| *o += s * gain(db));
    }
}

fn over(seconds: f32) -> impl Iterator<Item = f32> {
    (0..(seconds * RATE) as usize).map(|i| i as f32 / RATE)
}

fn kick() -> impl Iterator<Item = f32> {
    over(0.4)
        .map(|t| (TAU * (48.0 * t + 2.2 * (1.0 - (-t / 0.025).exp()))).sin() * (-t / 0.11).exp())
}

fn snare(seed: u32) -> impl Iterator<Item = f32> {
    let mut noise = signals::noise(seed);
    let mut low = 0.0f32;
    over(0.35).map(move |t| {
        let n = noise();
        low += 0.35 * (n - low);
        let tone = (TAU * 185.0 * t).sin() * (-t / 0.05).exp();
        0.5 * tone + 0.55 * (n - low) * (-t / 0.07).exp()
    })
}

fn hat(seed: u32) -> impl Iterator<Item = f32> {
    let mut noise = signals::noise(seed);
    let (mut a, mut b) = (0.0f32, 0.0f32);
    over(0.12).map(move |t| {
        let n = noise();
        let high = n - a;
        a = n;
        let out = high - b;
        b = high;
        out * 0.3 * (-t / 0.018).exp()
    })
}

/// How far a hand is out: up to `db` dB and 5 ms, the same each time.
fn hands(seed: u32, db: f32) -> impl FnMut() -> (f32, i64) {
    let mut random = signals::noise(seed);
    move || (random() * db, (random() * 240.0) as i64)
}

/// `bars` of a beat with ghost notes on the snare, each hit up to 5 dB
/// out. With `fill`, the last bar but one goes round the snare.
pub fn drums(bars: usize, fill: bool) -> Vec<f32> {
    let mut out = vec![0.0; bars * BAR];
    let mut hand = hands(21, 5.0);
    let step = BEAT / 4;
    for bar in 0..bars {
        let mut play = |at: usize, db: f32, which: usize| {
            let (more, later) = hand();
            let at = (bar * BAR + at * step) as i64 + later + 480;
            let seed = (bar * 16 + at as usize % 977) as u32 | 1;
            match which {
                0 => put(&mut out, at, db + more * 0.6, kick()),
                1 => put(&mut out, at, db + more, snare(seed)),
                _ => put(&mut out, at, db + more * 0.5, hat(seed)),
            }
        };
        [0, 7, 10].iter().for_each(|s| play(*s, -5.0, 0));
        [4, 12].iter().for_each(|s| play(*s, -7.0, 1));
        // The ghosts, a good way under.
        [2, 9, 15].iter().for_each(|s| play(*s, -24.0, 1));
        (0..16).step_by(2).for_each(|s| play(s, -22.0, 2));
        if fill && bar + 2 == bars {
            [11, 13, 14].iter().for_each(|s| play(*s, -8.0, 1));
        }
    }
    out
}

/// `bars` of a held chord of four saws, a little dark, and with
/// `swells` going from 30 dB under to full and back again over the
/// whole of it; without, 12 dB under all through.
pub fn pad(bars: usize, swells: bool) -> Vec<f32> {
    let n = bars * BAR;
    let hz = [110.0, 164.8, 220.0, 277.2];
    let mut low = [0.0f32; 2];
    let cut = 1.0 - (-TAU * 1800.0 / RATE).exp();
    (0..n)
        .map(|i| {
            let t = i as f32 / RATE;
            let saws: f32 = hz
                .iter()
                .enumerate()
                .map(|(k, hz)| 2.0 * ((hz * (1.0 + 0.002 * k as f32)) * t).fract() - 1.0)
                .sum::<f32>()
                / 4.0;
            low[0] += (saws - low[0]) * cut;
            low[1] += (low[0] - low[1]) * cut;
            let along = i as f32 / n as f32;
            let db = match swells {
                true => -30.0 + 30.0 * (std::f32::consts::PI * along).sin(),
                false => -12.0,
            };
            0.5 * low[1] * gain(db) * (t / 0.05).min(1.0)
        })
        .collect()
}

/// The same `drums` played softly for half of them and hard after.
pub fn drums_softly_then_hard(bars: usize) -> Vec<f32> {
    let mut out = drums(bars, false);
    let half = out.len() / 2;
    out[..half].iter_mut().for_each(|x| *x *= gain(-24.0));
    out
}

/// A runner with each setting at a value in its own terms.
pub fn with(settings: &[(usize, f64)]) -> Runner<Trickle> {
    let mut runner = Runner::<Trickle>::new(RATE, BLOCK);
    for &(index, plain) in settings {
        runner.params[index] = Trickle::PARAMS[index].normalized(plain);
    }
    runner
}

/// Plays `dry` through `runner` from the start of a song, with `key`
/// on the sidechain, and gives back each side; `each` is told the
/// meters after every block.
pub fn play(
    runner: &mut Runner<Trickle>,
    dry: &[f32],
    key: &[f32],
    mut each: impl FnMut(usize, &[f64]),
) -> [Vec<f32>; 2] {
    let n = dry.len();
    let mut out = [vec![0.0; n], vec![0.0; n]];
    let mut start = 0;
    while start < n {
        let frames = BLOCK.min(n - start);
        let beats = start as f64 / BEAT as f64;
        let song = Transport {
            playing: true,
            tempo: Some(100.0),
            beats: Some(beats),
            signature: Some((4, 4)),
            bar: Some((beats / 4.0).floor() * 4.0),
            ..Transport::default()
        };
        runner.run(
            frames,
            song,
            |ch, s, into| {
                let from = if ch < 2 { dry } else { key };
                for (i, x) in into.iter_mut().enumerate() {
                    *x = from.get(start + s + i).copied().unwrap_or(0.0);
                }
            },
            |ch, s, from| out[ch][start + s..start + s + from.len()].copy_from_slice(from),
            |_| {},
        );
        start += frames;
        each(start, runner.meters());
    }
    out
}
