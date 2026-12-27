//! The sounds brought in: some made here, which anyone can make again,
//! and some recordings named on the command line, which stay where they
//! are.

use std::f64::consts::TAU;
use std::path::Path;

pub const RATE: f64 = 48_000.0;

struct Noise(u32);

impl Noise {
    fn next(&mut self) -> f64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 17;
        self.0 ^= self.0 << 5;
        self.0 as f64 / u32::MAX as f64 * 2.0 - 1.0
    }
}

fn over(seconds: f64, mut f: impl FnMut(f64) -> f64) -> Vec<f64> {
    (0..(seconds * RATE) as usize)
        .map(|i| f(i as f64 / RATE))
        .collect()
}

fn rung(t: f64, modes: &[(f64, f64, f64)]) -> f64 {
    let one =
        |(hz, gain, ring): &(f64, f64, f64)| gain * (-6.9 * t / ring).exp() * (TAU * hz * t).sin();
    modes.iter().map(one).sum()
}

/// Named, and each made by other means than the instruments are.
pub fn made() -> Vec<(String, Vec<f64>)> {
    let mut hiss = Noise(7);
    let glass = over(1.8, |t| {
        let hit = hiss.next() * (-t / 0.0015).exp() * 0.5;
        // A wine glass: pairs a hair apart, which beat.
        let modes = [
            (812.0, 1.0, 1.8),
            (815.5, 0.6, 1.7),
            (1893.0, 0.6, 1.1),
            (3365.0, 0.4, 0.7),
            (5190.0, 0.25, 0.4),
            (7311.0, 0.15, 0.25),
        ];
        hit + rung(t, &modes)
    });
    let mut hiss = Noise(11);
    let snare = over(0.4, |t| {
        let wires = hiss.next() * (-t / 0.05).exp();
        wires * 0.7 + rung(t, &[(186.0, 1.0, 0.18), (331.0, 0.6, 0.12)])
    });
    let mut hiss = Noise(13);
    let wood = over(0.3, |t| {
        let hit = hiss.next() * (-t / 0.0008).exp() * 0.6;
        let modes = [(940.0, 1.0, 0.09), (2430.0, 0.7, 0.05), (4120.0, 0.3, 0.03)];
        hit + rung(t, &modes)
    });
    // A buzz through three resonances, saying ah and then ee.
    let (mut turn, mut z) = (0.0, [(0.0, 0.0); 3]);
    let voice = over(1.0, |t| {
        turn += 140.0 / RATE;
        let click = match turn >= 1.0 {
            true => {
                turn -= 1.0;
                1.0
            }
            false => 0.0,
        };
        let far = (t * 1.2).min(1.0);
        let between = |a: f64, b: f64| a + (b - a) * far;
        let mouths = [
            (between(730.0, 270.0), 90.0, 1.0),
            (between(1090.0, 2290.0), 110.0, 0.6),
            (between(2440.0, 3010.0), 170.0, 0.4),
        ];
        let mut said = 0.0;
        for (z, (hz, wide, gain)) in z.iter_mut().zip(mouths) {
            let keep = (-std::f64::consts::PI * wide / RATE).exp();
            let (s, c) = (TAU * hz / RATE).sin_cos();
            let x = z.0 + click;
            *z = (keep * (x * c - z.1 * s), keep * (x * s + z.1 * c));
            said += gain * z.1;
        }
        said * ((t / 0.02).min(1.0)) * ((1.0 - t) / 0.1).clamp(0.0, 1.0)
    });
    [
        ("glass", glass),
        ("snare", snare),
        ("wood", wood),
        ("voice", voice),
    ]
    .into_iter()
    .map(|(name, x)| (name.to_string(), x))
    .collect()
}

/// A WAV of any of the usual kinds, in one channel at `RATE`.
pub fn read(path: &Path, from_s: f64, long_s: f64) -> Option<Vec<f64>> {
    let b = std::fs::read(path).ok()?;
    let half = |at: usize| Some(u16::from_le_bytes(b.get(at..at + 2)?.try_into().ok()?));
    let word = |at: usize| Some(u32::from_le_bytes(b.get(at..at + 4)?.try_into().ok()?));
    let (mut at, mut form, mut data) = (12, None, None);
    while let (Some(name), Some(long)) = (b.get(at..at + 4), word(at + 4)) {
        let body = at + 8;
        match name {
            b"fmt " => {
                form = Some((
                    half(body)?,
                    half(body + 2)?,
                    word(body + 4)?,
                    half(body + 14)?,
                ))
            }
            b"data" => data = b.get(body..(body + long as usize).min(b.len())),
            _ => {}
        }
        at = body + long as usize + (long as usize & 1);
    }
    let (kind, channels, rate, bits) = form?;
    let one = |s: &[u8]| match (kind, bits) {
        (3, 32) => f32::from_le_bytes(s.try_into().unwrap_or_default()) as f64,
        (_, 16) => i16::from_le_bytes(s.try_into().unwrap_or_default()) as f64 / 32768.0,
        (_, 24) => (i32::from_le_bytes([0, s[0], s[1], s[2]]) >> 8) as f64 / 8_388_608.0,
        _ => i32::from_le_bytes(s.try_into().unwrap_or_default()) as f64 / 2_147_483_648.0,
    };
    let size = bits as usize / 8;
    let x: Vec<f64> = data?
        .chunks_exact(size * channels as usize)
        .map(|f| f.chunks_exact(size).map(one).sum::<f64>() / channels as f64)
        .collect();
    let step = rate as f64 / RATE;
    let out = (0..(long_s * RATE) as usize).map_while(|i| {
        let at = from_s * rate as f64 + i as f64 * step;
        let (a, b) = (x.get(at as usize)?, x.get(at as usize + 1)?);
        Some(a + (b - a) * at.fract())
    });
    Some(out.collect())
}

/// `NAME=FILE@FROM+LONG`, in seconds, as a sound and its name.
pub fn asked(arg: &str) -> Option<(String, Vec<f64>)> {
    let (name, rest) = arg.split_once('=')?;
    let (file, when) = rest.rsplit_once('@').unwrap_or((rest, "0+1.5"));
    let (from, long) = when.split_once('+')?;
    let x = read(Path::new(file), from.parse().ok()?, long.parse().ok()?);
    if x.is_none() {
        eprintln!("cannot read {file}");
    }
    Some((name.to_string(), x?))
}
