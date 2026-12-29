// A measurement, not a test: recordings of real rooms given to
// `likeness`, and what comes back read beside them, for docs/reverb.md.
// The reading here is not the one `likeness` does (filters in time, run
// backwards, and not a transform), so that it does not mark its own work.
//
// cargo run --release -p kit-dsp --example likened -- FILE...
//
// It takes WAV, or anything laid out as one is. No recording is kept
// with the kit: bring your own.
use kit_dsp::{Reverb, likeness};
use std::f64::consts::TAU;
use std::sync::atomic::{AtomicUsize, Ordering};

const OCTAVES: [f64; 8] = [63.0, 125.0, 250.0, 500.0, 1000.0, 2000.0, 4000.0, 8000.0];
// The moments what is heard is told apart by, in seconds.
const MOMENTS: [f64; 7] = [0.0, 0.02, 0.05, 0.1, 0.2, 0.4, 0.8];

type Sides = [Vec<f32>; 2];

fn u32_at(bytes: &[u8], at: usize) -> usize {
    u32::from_le_bytes(bytes[at..at + 4].try_into().unwrap()) as usize
}

fn read(path: &str) -> Option<(Sides, f32)> {
    let bytes = std::fs::read(path).ok()?;
    let (mut at, mut form) = (12, None);
    while at + 8 <= bytes.len() {
        let (name, size) = (&bytes[at..at + 4], u32_at(&bytes, at + 4));
        let from = at + 8;
        if name == b"fmt " {
            let whole = u16::from_le_bytes([bytes[from], bytes[from + 1]]);
            form = Some((
                whole,
                bytes[from + 2] as usize,
                u32_at(&bytes, from + 4) as f32,
                bytes[from + 12] as usize,
            ));
        } else if name == b"data" {
            let (kind, many, rate, frame) = form?;
            let wide = frame / many;
            let data = &bytes[from..(from + size).min(bytes.len())];
            let one = |b: &[u8]| match (kind, wide) {
                (3, 4) => f32::from_le_bytes([b[0], b[1], b[2], b[3]]),
                (_, 2) => i16::from_le_bytes([b[0], b[1]]) as f32 / 32768.0,
                (_, 3) => (i32::from_le_bytes([0, b[0], b[1], b[2]]) >> 8) as f32 / 8388608.0,
                _ => i32::from_le_bytes([b[0], b[1], b[2], b[3]]) as f32 / 2147483648.0,
            };
            let side = |ch: usize| {
                let at = ch.min(many - 1) * wide;
                data.chunks_exact(frame).map(|f| one(&f[at..])).collect()
            };
            return Some(([side(0), side(1)], rate));
        }
        at = from + size + (size & 1);
    }
    None
}

// An octave of a sound, by three band filters one after another.
fn octave(x: &[f32], rate: f64, hz: f64) -> Vec<f64> {
    let mut y: Vec<f64> = x.iter().rev().map(|v| *v as f64).collect();
    for _ in 0..3 {
        let w = TAU * hz / rate;
        let alpha = w.sin() / (2.0 * 0.9);
        let (b, a1, a2) = (
            alpha / (1.0 + alpha),
            -2.0 * w.cos() / (1.0 + alpha),
            (1.0 - alpha) / (1.0 + alpha),
        );
        let (mut z1, mut z2) = (0.0, 0.0);
        for v in &mut y {
            let out = b * *v + z1;
            z1 = z2 - a1 * out;
            z2 = -b * *v - a2 * out;
            *v = out;
        }
    }
    y.reverse();
    y
}

// What an octave of one comes to.
#[derive(Clone, Copy, Default)]
struct Read {
    // Seconds to fall 60 dB: by its first 10 dB, from 5 to 25, and from
    // 25 to 45, where each is clear of the noise.
    early: Option<f64>,
    secs: Option<f64>,
    late: Option<f64>,
    // dB in each moment against the whole.
    heard: [f64; MOMENTS.len()],
    // How alike the two sides are from 80 ms on.
    alike: f64,
}

fn secs(fall: &[f64], step: f64, from: f64, to: f64) -> Option<f64> {
    let a = fall.iter().position(|v| *v <= from)?;
    let b = fall.iter().position(|v| *v <= to)?;
    let n = (b - a) as f64;
    if n < 3.0 {
        return None;
    }
    let mid = (n - 1.0) / 2.0;
    let (mut top, mut under) = (0.0, 0.0);
    for (k, v) in fall[a..b].iter().enumerate() {
        top += (k as f64 - mid) * v;
        under += (k as f64 - mid).powi(2);
    }
    Some(-60.0 / (top / under) * step)
}

fn look(sound: &Sides, rate: f64, hz: f64) -> Read {
    let sides = [octave(&sound[0], rate, hz), octave(&sound[1], rate, hz)];
    let hop = (rate * 0.002) as usize;
    let step = hop as f64 / rate;
    let power: Vec<f64> = (0..sides[0].len() / hop)
        .map(|k| {
            let of = |x: &Vec<f64>| x[k * hop..(k + 1) * hop].iter().map(|v| v * v).sum::<f64>();
            of(&sides[0]) + of(&sides[1])
        })
        .collect();
    if power.len() < 50 {
        return Read::default();
    }
    let tenth = (power.len() / 10).max(1);
    let noise = power[power.len() - tenth..].iter().sum::<f64>() / tenth as f64;
    // As far as it stands 6 dB over the noise, by twentieths of a second.
    let wide = (0.05 / step) as usize;
    let end = power
        .chunks(wide)
        .position(|p| p.iter().sum::<f64>() / (p.len() as f64) < 4.0 * noise)
        .map_or(power.len(), |k| (k * wide).max(wide));
    let mut left = 0.0;
    let mut fall: Vec<f64> = power[..end]
        .iter()
        .rev()
        .map(|p| {
            left += (p - noise).max(0.0);
            left
        })
        .collect();
    fall.reverse();
    let whole = fall[0].max(1e-30);
    let room = 10.0 * (whole / (noise * wide as f64).max(whole * 1e-12)).log10();
    let fall: Vec<f64> = fall
        .iter()
        .map(|v| 10.0 * (v / whole).max(1e-12).log10())
        .collect();
    let clear = |to: f64| -to + 10.0 < room;
    let part = |k: usize| {
        let at = |s: f64| ((s / step) as usize).min(end);
        let to = MOMENTS.get(k + 1).map_or(end, |s| at(*s));
        let sum: f64 = power[at(MOMENTS[k])..to]
            .iter()
            .map(|p| (p - noise).max(0.0))
            .sum();
        10.0 * (sum / whole).max(1e-9).log10()
    };
    let from = (0.08 * rate) as usize;
    let till = (end * hop).max(from + hop).min(sides[0].len());
    let (mut ab, mut aa, mut bb) = (0.0, 1e-30, 1e-30);
    if from < till {
        for (a, b) in sides[0][from..till].iter().zip(&sides[1][from..till]) {
            ab += a * b;
            aa += a * a;
            bb += b * b;
        }
    }
    Read {
        early: clear(-10.0)
            .then(|| secs(&fall, step, -0.5, -10.0))
            .flatten(),
        secs: clear(-25.0)
            .then(|| secs(&fall, step, -5.0, -25.0))
            .flatten(),
        late: clear(-45.0)
            .then(|| secs(&fall, step, -25.0, -45.0))
            .flatten(),
        heard: std::array::from_fn(part),
        alike: ab / (aa * bb).sqrt(),
    }
}

// From its loudest moment on, less what rises to it.
fn begun(sound: Sides, rate: f32) -> Sides {
    let tall = sound.iter().flatten().fold(0.0f32, |a, v| a.max(v.abs()));
    let first = |x: &Vec<f32>| {
        x.iter()
            .position(|v| v.abs() > 0.25 * tall)
            .unwrap_or(x.len())
    };
    let at = first(&sound[0]).min(first(&sound[1]));
    let from = at.saturating_sub((0.0005 * rate) as usize);
    sound.map(|x| x[from.min(x.len())..].to_vec())
}

fn number(v: Option<f64>) -> String {
    v.filter(|v| v.is_finite())
        .map_or("null".into(), |v| format!("{v:.3}"))
}

fn told(sound: &Sides, rate: f32) -> String {
    let octaves: Vec<String> = OCTAVES
        .iter()
        .map(|hz| {
            let r = look(sound, rate as f64, *hz);
            let heard: Vec<String> = r.heard.iter().map(|v| format!("{v:.1}")).collect();
            format!(
                "{{\"early\":{},\"secs\":{},\"late\":{},\"alike\":{},\"heard\":[{}]}}",
                number(r.early),
                number(r.secs),
                number(r.late),
                number(Some(r.alike)),
                heard.join(",")
            )
        })
        .collect();
    format!("[{}]", octaves.join(","))
}

fn one(path: &str) -> String {
    let name = path.replace('\\', "/").replace('"', "'");
    let Some((sound, rate)) = read(path) else {
        return format!("{{\"name\":\"{name}\",\"why\":\"unread\"}}");
    };
    let at = std::time::Instant::now();
    let like = match likeness([&sound[0], &sound[1]], rate, 5) {
        Ok(like) => like,
        Err(why) => {
            let theirs = told(&begun(sound, rate), rate);
            return format!("{{\"name\":\"{name}\",\"why\":\"{why:?}\",\"theirs\":{theirs}}}");
        }
    };
    let took = at.elapsed().as_secs_f32();
    let secs = (sound[0].len() as f32 / rate).clamp(1.0, 12.0);
    let ring = |echoed: bool| -> Sides {
        let mut reverb = Reverb::new(rate).with_echoes();
        reverb.set(if echoed {
            &like.echoed.room
        } else {
            &like.room
        });
        reverb.set_echoes(echoed.then_some(&like.echoed.echoes));
        reverb.reset();
        let wait = if echoed {
            0.0
        } else {
            like.predelay_ms * 0.001 * rate
        } as usize;
        let click = |i: usize| if i == wait { 1.0 } else { 0.0 };
        let (left, right) = (0..(secs * rate) as usize)
            .map(|i| reverb.next(click(i), click(i)))
            .unzip();
        [left, right]
    };
    let points: Vec<String> = like
        .rung
        .iter()
        .map(|r| format!("[{:.0},{}]", r.hz, number(r.secs.map(|s| s as f64))))
        .collect();
    let sided: Vec<String> = like
        .sided
        .iter()
        .map(|one| format!("[{:.0},{:.3}]", one.hz, one.share))
        .collect();
    format!(
        "{{\"name\":\"{name}\",\"wide\":{:.2},\"lows\":{:.2},\"narrow_under\":{:.0},\"sided\":[{}],\"rate\":{rate},\"length\":{:.2},\"took\":{took:.2},\"style\":\"{:?}\",\"size\":{:.3},\"distance\":{:.2},\"walls\":\"{:?} {:.2}\",\"predelay\":{:.1},\"late_ms\":{:.1},\"out\":{:.4},\"echoed_out\":{:.4},\"rung\":[{}],\"theirs\":{},\"ours\":{},\"echoed\":{}}}",
        like.room.wide,
        like.room.lows,
        like.room.lows_under,
        sided.join(","),
        sound[0].len() as f32 / rate,
        like.room.style,
        like.room.size,
        like.room.distance,
        like.room.shape,
        like.room.walls,
        like.predelay_ms,
        like.late_ms,
        like.out,
        like.echoed.out,
        points.join(","),
        told(&begun(sound, rate), rate),
        told(&ring(false), rate),
        told(&ring(true), rate),
    )
}

fn main() {
    // One path a line on the way in, since a folder may have more than
    // a command line takes.
    let paths: Vec<String> = match std::env::args().nth(1) {
        Some(_) => std::env::args().skip(1).collect(),
        None => std::io::stdin().lines().map_while(Result::ok).collect(),
    };
    let next = AtomicUsize::new(0);
    std::thread::scope(|scope| {
        for _ in 0..8 {
            scope.spawn(|| {
                while let Some(path) = paths.get(next.fetch_add(1, Ordering::Relaxed)) {
                    println!("{}", one(path));
                }
            });
        }
    });
}
