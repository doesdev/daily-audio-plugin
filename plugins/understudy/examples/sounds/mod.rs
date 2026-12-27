//! The sounds the demos and the scenes play: a drummer and a bass
//! player who do not hit every note alike and now and then leave one
//! out, and the song they are in.

use kit::{Plugin, Runner, Transport};
use kit_test::signals;
use std::f32::consts::TAU;
use understudy::Understudy;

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

fn pluck(hz: f32) -> impl Iterator<Item = f32> {
    over(0.5).map(move |t| {
        let body: f32 = (1..=6)
            .map(|k| (TAU * hz * k as f32 * t).sin() * (-t * (3.0 + 2.0 * k as f32)).exp())
            .zip(1..)
            .map(|(x, k)| x / k as f32)
            .sum();
        body * (t / 0.003).min(1.0) * (1.0 - t / 0.5).max(0.0)
    })
}

/// How far a hand is out: up to `db` dB and 5 ms, the same each time.
fn hands(seed: u32, db: f32) -> impl FnMut() -> (f32, i64) {
    let mut random = signals::noise(seed);
    move || (random() * db, (random() * 240.0) as i64)
}

/// Which hits are left out: given the bar, the sixteenth and the drum
/// (0 a kick, 1 a snare, 2 a hat), true to leave it out.
pub type Out<'a> = &'a dyn Fn(usize, usize, usize) -> bool;

/// Nothing left out.
pub fn all(_: usize, _: usize, _: usize) -> bool {
    false
}

/// `bars` of a beat with ghost notes on the snare, each hit up to 5 dB
/// out, but for the hits `out` leaves out.
pub fn drums(bars: usize, out: Out) -> Vec<f32> {
    let mut sound = vec![0.0; bars * BAR];
    let mut hand = hands(21, 5.0);
    let step = BEAT / 4;
    for bar in 0..bars {
        let mut play = |at: usize, db: f32, which: usize| {
            // The hand moves on whether or not the hit is played, so a
            // hit left out changes nothing else.
            let (more, later) = hand();
            if out(bar, at, which) {
                return;
            }
            let from = (bar * BAR + at * step) as i64 + later + 480;
            let seed = (bar * 16 + from as usize % 977) as u32 | 1;
            match which {
                0 => put(&mut sound, from, db + more * 0.6, kick()),
                1 => put(&mut sound, from, db + more, snare(seed)),
                _ => put(&mut sound, from, db + more * 0.5, hat(seed)),
            }
        };
        [0, 7, 10].iter().for_each(|s| play(*s, -5.0, 0));
        [4, 12].iter().for_each(|s| play(*s, -7.0, 1));
        // The ghosts, a good way under.
        [2, 9, 15].iter().for_each(|s| play(*s, -24.0, 1));
        (0..16).step_by(2).for_each(|s| play(s, -22.0, 2));
    }
    sound
}

/// A line of eighths on a bass, the same each bar, unevenly played, but
/// for the notes `out` leaves out (given the bar and the eighth).
pub fn bass(bars: usize, out: &dyn Fn(usize, usize) -> bool) -> Vec<f32> {
    let mut sound = vec![0.0; bars * BAR];
    let mut hand = hands(5, 6.0);
    let line = [
        (55.0, -6.0),
        (55.0, -16.0),
        (82.4, -11.0),
        (55.0, -16.0),
        (65.4, -7.0),
        (65.4, -16.0),
        (98.0, -10.0),
        (82.4, -14.0),
    ];
    for bar in 0..bars {
        for (k, (hz, db)) in line.iter().enumerate() {
            let (more, later) = hand();
            if out(bar, k) {
                continue;
            }
            let at = (bar * BAR + k * BEAT / 2) as i64 + later + 480;
            put(&mut sound, at, db + more, pluck(*hz));
        }
    }
    sound
}

/// A runner with each setting at a value in its own terms.
pub fn with(settings: &[(usize, f64)]) -> Runner<Understudy> {
    let mut runner = Runner::<Understudy>::new(RATE, BLOCK);
    for &(index, plain) in settings {
        runner.params[index] = Understudy::PARAMS[index].normalized(plain);
    }
    runner
}

/// Plays `dry` through `runner` from the start of a song, and gives
/// back the first `n` samples to come out, as late as they come.
pub fn play(runner: &mut Runner<Understudy>, dry: &[f32], n: usize) -> Vec<f32> {
    let mut out = vec![0.0; n];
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
            |_, s, into| {
                for (i, x) in into.iter_mut().enumerate() {
                    *x = dry.get(start + s + i).copied().unwrap_or(0.0);
                }
            },
            |ch, s, from| {
                if ch == 0 {
                    out[start + s..start + s + from.len()].copy_from_slice(from);
                }
            },
            |_| {},
        );
        start += frames;
    }
    out
}
