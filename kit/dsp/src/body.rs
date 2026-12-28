//! A sound taken apart into what a struck body is made of: a handful
//! of modes, each a pitch, a loudness and how long it rings, and what
//! is left once they are taken out, which is the noise of the hit.
//!
//! What is struck and falls is taken apart one mode at a time: the
//! loudest is found, fitted and taken away, and then the next of what
//! is left, so that a loud one does not hide a quiet one beside it and
//! what remains at the end is the hit. Two that beat pull at each
//! other's fit, so they are fitted by turns. What is held wanders, and
//! no falling sine follows it for long: its partials are read from the
//! loudest stretch of it, one mode to each, and how long each rings
//! from the whole.
//!
//! It takes from a fiftieth of a second to two seconds and allocates,
//! so it is done once, off the audio thread, when a sound is brought
//! in (`kit::Sound`), and what it found is kept.

use crate::{PartialShape, Pitch, find_partials};
use std::f64::consts::TAU;

/// The most modes a body keeps.
pub const BODY_MODES: usize = 24;
/// The most of a sound that is read.
const READ_S: f64 = 1.5;
/// How much of the residue is kept: the hit, not the hiss after it.
const HIT_S: f64 = 0.08;
/// A mode this far under the loudest is not one.
const FLOOR: f64 = 0.003;
/// The longest a mode is taken to ring, in seconds to fall 60 dB.
const LONGEST_RING_S: f64 = 10.0;
/// The tallest the modes may stand together, struck, against one of a
/// gain of one: past it they are quieter than that one instead.
const TALLEST: f64 = 3.0;
const FRAME: usize = 1024;
const HOP: usize = 256;

/// One mode, against the body's own note.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Mode {
    /// Its pitch over the body's.
    pub ratio: f64,
    pub gain: f64,
    /// How long it rings over how long the body's own note does.
    pub ring: f64,
}

/// What a sound was found to be made of.
#[derive(Debug, Clone, PartialEq)]
pub struct Body {
    /// Those heard most of first, never none and never more than
    /// `BODY_MODES`. As loud together, over their ring, as one mode of
    /// a gain of one.
    pub modes: Vec<Mode>,
    /// The note the sound was on, or its loudest mode where it was on
    /// none.
    pub root_hz: f64,
    /// Whether it was heard to be on a note.
    pub pitched: bool,
    /// How long the mode most is heard of took to fall 60 dB.
    pub ring_s: f64,
    /// The hit, with the modes taken out, on the modes' own scale and
    /// at the sound's rate.
    pub hit: Vec<f64>,
    /// How much of the sound the modes account for, 0 to 1.
    pub explained: f64,
}

type C = (f64, f64);

// A transform of one size, with its turns worked out once: a sound is
// put through it for every mode looked for.
struct Fft(Vec<C>);

impl Fft {
    // `size` is a power of two.
    fn new(size: usize) -> Self {
        let turn = |k: usize| {
            let (s, c) = (-TAU * k as f64 / size as f64).sin_cos();
            (c, s)
        };
        Self((0..size / 2).map(turn).collect())
    }

    fn size(&self) -> usize {
        2 * self.0.len()
    }

    // The bins of `x`, with nought after it.
    fn of(&self, x: impl Iterator<Item = f64>) -> Vec<C> {
        let n = self.size();
        let mut z: Vec<C> = x.map(|x| (x, 0.0)).collect();
        z.resize(n, (0.0, 0.0));
        let bits = n.trailing_zeros();
        for i in 0..n {
            let j = i.reverse_bits() >> (usize::BITS - bits);
            if i < j {
                z.swap(i, j);
            }
        }
        let mut half = 1;
        while half < n {
            for run in z.chunks_exact_mut(2 * half) {
                let (low, high) = run.split_at_mut(half);
                let turns = self.0.iter().step_by(n / 2 / half);
                for ((a, b), t) in low.iter_mut().zip(high).zip(turns) {
                    let u = (b.0 * t.0 - b.1 * t.1, b.0 * t.1 + b.1 * t.0);
                    *b = (a.0 - u.0, a.1 - u.1);
                    *a = (a.0 + u.0, a.1 + u.1);
                }
            }
            half *= 2;
        }
        z
    }
}

// The note it is on: the middle of what the pitch reading says of it,
// where that says one thing for most of its reading.
fn note_of(x: &[f64], rate: f64) -> Option<f64> {
    let mut pitch = Pitch::new(rate as f32, 50.0, 2000.0);
    let mut heard = Vec::new();
    let mut read = 0;
    for (i, x) in x.iter().take(rate as usize).enumerate() {
        let said = pitch.next(*x as f32);
        if i % 256 == 255 && i > pitch.late() {
            read += 1;
            heard.extend(said.map(|r| r.hz as f64));
        }
    }
    if heard.len() < 3 || heard.len() * 2 < read {
        return None;
    }
    heard.sort_by(f64::total_cmp);
    let middle = heard[heard.len() / 2];
    let near = |hz: &&f64| (**hz / middle).log2().abs() < 1.0 / 12.0;
    (heard.iter().filter(near).count() * 5 > heard.len() * 3).then_some(middle)
}

// A decaying sine: how it turns and what it keeps a sample, and what
// it starts as.
#[derive(Clone, Copy)]
struct Damped {
    hz: f64,
    fall: f64,
    at: C,
}

impl Damped {
    // As far as it is to be heard: once it is 120 dB down it is gone,
    // and most modes are gone long before the sound is.
    fn each(&self, n: usize, rate: f64, mut f: impl FnMut(usize, C)) {
        let (s, c) = (TAU * self.hz / rate).sin_cos();
        let turn = (self.fall * c, self.fall * s);
        let gone = 1e-6f64.ln() / self.fall.ln();
        let mut z = (1.0, 0.0);
        for i in 0..n.min(gone as usize + 1) {
            f(i, z);
            z = (z.0 * turn.0 - z.1 * turn.1, z.0 * turn.1 + z.1 * turn.0);
        }
    }
}

fn loudest(left: &[f64], fft: &Fft, rate: f64) -> f64 {
    let z = fft.of(left.iter().copied());
    let hz = rate / fft.size() as f64;
    let from = (40.0 / hz) as usize;
    let to = ((16_000.0f64).min(0.45 * rate) / hz) as usize;
    let power = |k: usize| z[k].0 * z[k].0 + z[k].1 * z[k].1;
    let k = (from..to)
        .max_by(|a, b| power(*a).total_cmp(&power(*b)))
        .unwrap_or(from);
    k as f64 * hz
}

// Brought down to nought by its own pitch, a mode is a level that
// falls: how fast is a line through its log, and how far its pitch was
// out is how fast it still turns.
fn fitted(left: &[f64], hz: f64, rate: f64) -> Damped {
    let window: Vec<f64> = (0..FRAME)
        .map(|i| 0.5 - 0.5 * (TAU * (i as f64 + 0.5) / FRAME as f64).cos())
        .collect();
    let down: Vec<C> = left
        .iter()
        .enumerate()
        .map(|(i, x)| {
            let (s, c) = (-TAU * hz * i as f64 / rate).sin_cos();
            (x * c, x * s)
        })
        .collect();
    let frames: Vec<C> = down
        .windows(FRAME)
        .step_by(HOP)
        .map(|w| {
            w.iter()
                .zip(&window)
                .fold((0.0, 0.0), |a, (z, w)| (a.0 + z.0 * w, a.1 + z.1 * w))
        })
        .collect();
    let size = |z: &C| (z.0 * z.0 + z.1 * z.1).sqrt();
    let top = (0..frames.len())
        .max_by(|a, b| size(&frames[*a]).total_cmp(&size(&frames[*b])))
        .unwrap_or(0);
    let most = frames.get(top).map_or(0.0, size);
    let run: Vec<C> = frames[top.min(frames.len())..]
        .iter()
        .copied()
        .take_while(|z| size(z) > 0.05 * most)
        .collect();
    if run.len() < 3 {
        // Gone within a frame or two.
        let fall = (-6.9 / (0.02 * rate)).exp();
        return solved(left, hz, fall, rate).0;
    }
    let (mut w, mut t, mut y, mut tt, mut ty) = (0.0, 0.0, 0.0, 0.0, 0.0);
    for (j, z) in run.iter().enumerate() {
        let (weight, at, log) = (size(z).powi(2), j as f64, size(z).ln());
        w += weight;
        t += weight * at;
        y += weight * log;
        tt += weight * at * at;
        ty += weight * at * log;
    }
    let slope = (w * ty - t * y) / (w * tt - t * t).max(1e-12) / HOP as f64;
    let turned = run.windows(2).fold((0.0, 0.0), |a, z| {
        let (p, q) = (z[0], z[1]);
        (a.0 + q.0 * p.0 + q.1 * p.1, a.1 + q.1 * p.0 - q.0 * p.1)
    });
    let off = turned.1.atan2(turned.0) / HOP as f64 * rate / TAU;
    // Between a fiftieth of a second and ten to fall 60 dB.
    let slope = slope.clamp(-6.9 / (0.02 * rate), -6.9 / (LONGEST_RING_S * rate));
    solved(left, hz + off, slope.exp(), rate).0
}

// How much of a decaying sine of that pitch is in it, by least squares,
// and how much of its energy goes with it. The sine and the cosine are
// solved for together: where a mode is gone in a few turns they are not
// strangers, and taken one by one the best pitch is not the true one.
fn solved(left: &[f64], hz: f64, fall: f64, rate: f64) -> (Damped, f64) {
    let mut d = Damped {
        hz,
        fall,
        at: (0.0, 0.0),
    };
    let (mut cc, mut ss, mut cs, mut xc, mut xs) = (1e-12, 1e-12, 0.0, 0.0, 0.0);
    d.each(left.len(), rate, |i, (c, s)| {
        cc += c * c;
        ss += s * s;
        cs += c * s;
        xc += left[i] * c;
        xs += left[i] * s;
    });
    let det = cc * ss - cs * cs;
    if det > 1e-9 {
        d.at = ((xc * ss - xs * cs) / det, (xs * cc - xc * cs) / det);
    }
    (d, d.at.0 * xc + d.at.1 * xs)
}

fn energy(x: &[f64]) -> f64 {
    x.iter().map(|x| x * x).sum()
}

// Moved about where it was first put until no move takes more of the
// sound away: a peak in a spectrum is near a mode, and near is not
// enough for two that beat.
fn refined(left: &[f64], first: Damped, rate: f64) -> Damped {
    let (mut best, mut most) = solved(left, first.hz, first.fall, rate);
    // No slower than the slowest a mode is let ring: one that hardly
    // falls would count as heard for ever, however faint.
    let slowest = (-6.9 / (LONGEST_RING_S * rate)).exp();
    let (mut hz_step, mut fall_step) = (0.25 * rate / left.len() as f64, 1.3f64);
    for _ in 0..7 {
        let tries = [
            (best.hz + hz_step, best.fall),
            (best.hz - hz_step, best.fall),
            (best.hz, best.fall.powf(fall_step)),
            (best.hz, best.fall.powf(1.0 / fall_step).min(slowest)),
        ];
        let was = most;
        for (hz, fall) in tries {
            let (d, t) = solved(left, hz, fall, rate);
            if t > most {
                (best, most) = (d, t);
            }
        }
        if most <= was {
            hz_step *= 0.5;
            fall_step = fall_step.sqrt();
        }
    }
    best
}

fn add(left: &mut [f64], d: &Damped, by: f64, rate: f64) {
    d.each(left.len(), rate, |i, (c, s)| {
        left[i] += by * (d.at.0 * c + d.at.1 * s);
    });
}

fn loud(d: &Damped) -> f64 {
    d.at.0.hypot(d.at.1)
}

// Louder for longer is heard as more of the sound.
fn heard(d: &Damped) -> f64 {
    loud(d) * (-1.0 / d.fall.ln()).sqrt()
}

// The modes in a stretch, loudest first, and what they leave of it.
fn taken_apart(from: &[f64], most: usize, rate: f64) -> (Vec<Damped>, Vec<f64>) {
    let mut left = from.to_vec();
    let fft = Fft::new(left.len().next_power_of_two());
    let whole = energy(&left);
    let mut found: Vec<Damped> = Vec::new();
    for _ in 0..most {
        let d = fitted(&left, loudest(&left, &fft, rate), rate);
        let d = refined(&left, d, rate);
        add(&mut left, &d, -1.0, rate);
        found.push(d);
        // Two that beat pull at each other's fit, so they are fitted by
        // turns until each has its own. One far fainter than the one it
        // is beside is what that one's fit left, and pulls at nothing.
        let new = found.len() - 1;
        let near = |k: &usize| {
            let one = &found[*k];
            (one.hz - d.hz).abs() < 12.0 && heard(&d) > 0.02 * heard(one)
        };
        if let Some(old) = (0..new).find(near) {
            for k in [old, new].repeat(3) {
                add(&mut left, &found[k], 1.0, rate);
                found[k] = refined(&left, found[k], rate);
                add(&mut left, &found[k], -1.0, rate);
            }
        }
        if energy(&left) < 1e-5 * whole {
            break;
        }
    }
    // Each again with the others gone, since the first were fitted
    // with every later one still in the way.
    for d in found.iter_mut() {
        add(&mut left, d, 1.0, rate);
        *d = refined(&left, *d, rate);
        add(&mut left, d, -1.0, rate);
    }
    (found, left)
}

// A held sound's partials, one mode to each: its pitches and levels
// as they are in a stretch, and how long each rings from all of it.
fn held(stretch: &[f64], read: &[f64], rate: f64) -> (Vec<Damped>, Vec<f64>) {
    let n = stretch.len();
    let size = (2 * n).next_power_of_two();
    let window = |i: usize| 0.5 - 0.5 * (TAU * i as f64 / n as f64).cos();
    let z = Fft::new(size).of(stretch.iter().enumerate().map(|(i, x)| x * window(i)));
    // A Hann window's mean is a half, and half of a sine is at the
    // other side of nought.
    let sizes: Vec<f64> = z[..size / 2]
        .iter()
        .map(|z| z.0.hypot(z.1) * 4.0 / n as f64)
        .collect();
    let mut peaks = vec![(0.0, 0.0); BODY_MODES];
    let shape = PartialShape {
        highest_hz: 16_000.0,
        floor: FLOOR,
        silence: 1e-5,
        neighbours: 4.0 * size as f64 / n as f64,
        sidelobe: 5.0,
    };
    let room = &mut Vec::with_capacity(size / 2);
    let count = find_partials(&sizes, room, &mut peaks, rate / size as f64, &shape);
    let mut left = stretch.to_vec();
    let mut found = Vec::new();
    for &(hz, gain) in &peaks[..count] {
        // Taken out as it sounds, and kept as tall as its peak: what a
        // wander spreads is the one partial's all the same.
        let d = refined(&left, solved(&left, hz, 1.0 - 1e-6, rate).0, rate);
        add(&mut left, &d, -1.0, rate);
        let fall = fitted(read, hz, rate).fall;
        found.push(Damped {
            hz,
            fall,
            at: (gain, 0.0),
        });
    }
    (found, left)
}

// The loudest stretch of it, of a length a voice holds still for.
fn steady(x: &[f64]) -> &[f64] {
    const LONG: usize = 6144;
    if x.len() <= LONG {
        return x;
    }
    let at = (0..=x.len() - LONG)
        .step_by(LONG / 4)
        .max_by(|a, b| energy(&x[*a..*a + LONG]).total_cmp(&energy(&x[*b..*b + LONG])))
        .unwrap_or(0);
    &x[at..at + LONG]
}

// Within a third of a semitone of one of its overtones.
fn on_a_multiple(ratio: f64) -> bool {
    let whole = ratio.round().max(1.0);
    (ratio / whole).log2().abs() < 0.35 / 12.0
}

// The tallest they stand in the first few turns of the lowest, all
// struck at once.
fn tallest(modes: &[Mode]) -> f64 {
    const TURNS: f64 = 4.0;
    const MANY: usize = 4096;
    let lowest = modes.iter().fold(f64::MAX, |m, x| m.min(x.ratio));
    (0..MANY)
        .map(|i| {
            let t = TURNS * i as f64 / MANY as f64 / lowest;
            let one = |m: &Mode| m.gain * (TAU * m.ratio * t).sin();
            modes.iter().map(one).sum::<f64>().abs()
        })
        .fold(1e-9, f64::max)
}

impl Body {
    /// The body in `sound`, which starts where the sound does, or
    /// `None` for one with nothing in it.
    pub fn of(sound: &[f64], rate: f64) -> Option<Self> {
        if sound.len() < FRAME || energy(sound) < 1e-9 {
            return None;
        }
        let read = &sound[..sound.len().min((READ_S * rate) as usize)];
        // Struck, it is modes that fall from its start; held, it is
        // partials that wander, which no falling sine follows for long.
        let quarter = |k: usize| energy(&read[k * read.len() / 4..(k + 1) * read.len() / 4]);
        let loudest = (0..4).map(quarter).fold(0.0, f64::max);
        let struck = quarter(3) < 0.02 * loudest;
        let stretch = match struck {
            true => read,
            false => steady(read),
        };
        let (mut found, left) = match struck {
            true => taken_apart(stretch, BODY_MODES + BODY_MODES / 2, rate),
            false => held(stretch, read, rate),
        };
        let whole = energy(stretch);
        found.retain(|d| d.hz > 30.0 && d.hz < 0.45 * rate);
        found.sort_by(|a, b| heard(b).total_cmp(&heard(a)));
        let most = found.first().map(heard)?;
        found.retain(|d| heard(d) > FLOOR * most);
        // Beside a louder one, a mode is that one's own wander and not a
        // mode, unless both ring and are near enough as loud to beat.
        let mut kept: Vec<Damped> = Vec::new();
        for d in found {
            let rings = -6.9 / d.fall.ln() / rate > 0.4;
            let near = |k: &&Damped| (k.hz - d.hz).abs() < (0.02 * d.hz).max(12.0);
            let own = match kept.iter().find(near) {
                Some(k) => struck && rings && heard(&d) > 0.25 * heard(k),
                None => true,
            };
            if own && kept.len() < BODY_MODES {
                kept.push(d);
            }
        }
        // Two modes with nothing to do with each other can be heard as
        // a note that neither is on. A key would then play what nobody
        // can hear, so it is a note only if they lie on it.
        let note = note_of(sound, rate).filter(|hz| {
            let (on, off): (Vec<&Damped>, Vec<&Damped>) = kept
                .iter()
                .filter(|d| d.hz / hz < 12.5)
                .partition(|d| on_a_multiple(d.hz / hz));
            let much = |of: &[&Damped]| of.iter().map(|d| heard(d)).sum::<f64>();
            much(&on) >= much(&off)
        });
        // On the loudest mode there, so that the key is what is heard.
        let loudest_at = |hz: f64| {
            let near = kept.iter().filter(|d| (d.hz / hz).log2().abs() < 0.04);
            near.max_by(|a, b| heard(a).total_cmp(&heard(b)))
                .map_or(hz, |d| d.hz)
        };
        let root_hz = note.map_or(kept[0].hz, loudest_at);
        let ring_of = |d: &Damped| (-6.9 / d.fall.ln() / rate).min(LONGEST_RING_S);
        // The ring of the body is that of the mode most is heard of.
        let ring_s = ring_of(&kept[0]);
        let modes: Vec<Mode> = kept
            .iter()
            .map(|d| Mode {
                ratio: d.hz / root_hz,
                gain: loud(d),
                ring: (ring_of(d) / ring_s).clamp(0.05, 4.0),
            })
            .collect();
        // As loud over its ring as the one sine it stands in for.
        let power: f64 = modes.iter().map(|m| m.gain * m.gain * m.ring).sum();
        let level = (1.0 / power.sqrt()).min(TALLEST / tallest(&modes));
        let hit_long = ((HIT_S * rate) as usize).min(left.len());
        let hit = left[..hit_long]
            .iter()
            .enumerate()
            .map(|(i, x)| {
                let gone = i as f64 / hit_long as f64;
                level * x * (1.0 - gone).powi(2)
            })
            .collect();
        Some(Body {
            modes: modes
                .iter()
                .map(|m| Mode {
                    gain: m.gain * level,
                    ..*m
                })
                .collect(),
            root_hz,
            pitched: note.is_some(),
            ring_s,
            hit,
            explained: (1.0 - energy(&left) / whole).clamp(0.0, 1.0),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const RATE: f64 = 48_000.0;

    fn struck(modes: &[(f64, f64, f64)]) -> Vec<f64> {
        (0..RATE as usize)
            .map(|i| {
                let t = i as f64 / RATE;
                let one = |(hz, gain, ring): &(f64, f64, f64)| {
                    gain * (-6.9 * t / ring).exp() * (TAU * hz * t).sin()
                };
                modes.iter().map(one).sum()
            })
            .collect()
    }

    #[test]
    fn the_modes_put_in_are_the_modes_found() {
        let put = [(523.0, 1.0, 1.2), (1441.0, 0.5, 0.6), (2826.0, 0.3, 0.25)];
        let body = Body::of(&struck(&put), RATE).expect("a body");
        for (hz, _, ring) in put {
            let near = body.modes.iter().find(|m| {
                let cents = 1200.0 * (m.ratio * body.root_hz / hz).log2();
                cents.abs() < 3.0
            });
            let mode = near.unwrap_or_else(|| panic!("{hz} was not found: {:?}", body.modes));
            let found = mode.ring * body.ring_s;
            assert!(
                (found / ring - 1.0).abs() < 0.15,
                "{hz}: {found} for {ring}"
            );
        }
        assert!(body.explained > 0.999, "{}", body.explained);
    }

    #[test]
    fn two_modes_that_beat_are_found_as_two() {
        let put = [(812.0, 1.0, 1.8), (815.5, 0.6, 1.7), (1893.0, 0.5, 1.1)];
        let body = Body::of(&struck(&put), RATE).expect("a body");
        for (hz, ..) in put {
            let near = |m: &Mode| (m.ratio * body.root_hz - hz).abs() < 0.3;
            assert!(body.modes.iter().any(near), "{hz}: {:?}", body.modes);
        }
        let ringing = body.modes.iter().filter(|m| m.ring > 0.1).count();
        assert_eq!(ringing, 3, "{:?}", body.modes);
    }

    #[test]
    fn a_glass_with_a_hit_and_a_pair_that_beats_is_found_whole() {
        let mut glass = struck(&[
            (812.0, 1.0, 1.8),
            (815.5, 0.6, 1.7),
            (1893.0, 0.55, 1.1),
            (3365.0, 0.4, 0.7),
            (5190.0, 0.25, 0.4),
            (7311.0, 0.15, 0.25),
        ]);
        // The tap itself: a hundredth of a second of noise.
        let mut seed = 7u32;
        for (i, x) in glass.iter_mut().take(480).enumerate() {
            seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            let noise = f64::from(seed as i32) / f64::from(i32::MAX);
            *x += 0.5 * noise * (1.0 - i as f64 / 480.0).powi(2);
        }
        let body = Body::of(&glass, RATE).expect("a glass");
        for hz in [812.0, 815.5, 1893.0, 3365.0, 5190.0, 7311.0] {
            let near = |m: &Mode| (m.ratio * body.root_hz - hz).abs() < 1.0;
            assert!(body.modes.iter().any(near), "{hz}: {:?}", body.modes);
        }
    }

    #[test]
    fn a_voice_that_wanders_still_has_its_overtones_found() {
        let mut turn = 0.0;
        let sung: Vec<f64> = (0..RATE as usize)
            .map(|i| {
                let t = i as f64 / RATE;
                turn += 220.0 * (1.0 + 0.015 * (TAU * 5.5 * t).sin()) / RATE;
                (1..=6)
                    .map(|k| (TAU * k as f64 * turn).sin() / k as f64)
                    .sum()
            })
            .collect();
        let body = Body::of(&sung, RATE).expect("a body");
        for k in 1..=6 {
            let near = |m: &Mode| (m.ratio / k as f64 - 1.0).abs() < 0.03;
            assert!(body.modes.iter().any(near), "{k}: {:?}", body.modes);
        }
    }

    #[test]
    fn a_lone_tone_is_found_as_it_was_made() {
        let body = Body::of(&struck(&[(500.0, 0.7, 0.345)]), RATE).expect("a body");
        assert!((body.root_hz - 500.0).abs() < 0.01, "{}", body.root_hz);
        assert!((body.ring_s - 0.345).abs() < 0.002, "{}", body.ring_s);
        assert!((body.modes[0].gain - 1.0).abs() < 1e-3);
    }

    #[test]
    fn modes_on_no_one_note_are_keyed_on_the_one_heard_most() {
        for other in [1190.0, 1350.0, 1430.0, 1700.0] {
            let put = [(500.0, 1.0, 0.8), (other, 0.5, 0.8)];
            let body = Body::of(&struck(&put), RATE).expect("a body");
            assert!((body.root_hz - 500.0).abs() < 1.0, "{}", body.root_hz);
        }
    }

    #[test]
    fn a_body_of_many_modes_is_as_loud_as_one() {
        // A plucked string's: every overtone, none far under the first.
        let put: Vec<(f64, f64, f64)> = (1..=20)
            .map(|k| (196.0 * k as f64, 1.0 / k as f64, 1.2))
            .collect();
        let body = Body::of(&struck(&put), RATE).expect("a body");
        let power: f64 = body.modes.iter().map(|m| m.gain * m.gain * m.ring).sum();
        assert!((power - 1.0).abs() < 0.05, "{power}");
    }

    #[test]
    fn silence_and_a_click_have_no_body_to_find() {
        assert!(Body::of(&[0.0; 9000], RATE).is_none());
        assert!(Body::of(&[1.0, 0.0, 0.0], RATE).is_none());
        assert!(Body::of(&[], RATE).is_none());
    }

    #[test]
    fn a_note_is_read_as_the_note_and_not_its_loudest_overtone() {
        let put = [(220.0, 0.4, 1.0), (440.0, 1.0, 1.0), (660.0, 0.5, 1.0)];
        let body = Body::of(&struck(&put), RATE).expect("a body");
        assert!(body.pitched);
        assert!((body.root_hz - 220.0).abs() < 1.0, "{}", body.root_hz);
    }
}
