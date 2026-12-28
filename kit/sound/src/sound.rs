//! One sound as it is kept: a name, its samples and what it was found
//! to be made of, in one part, so that the two never part company.

use kit::{Carries, Parts};
use kit_dsp::{BODY_MODES, Body, Mode};

/// The rate every sound is kept at.
pub const RATE: f64 = 48_000.0;
/// The most of a sound that is taken in.
pub const LONGEST_S: f64 = 1.5;
/// The part it is kept as.
pub const PART: &str = "sound";

/// What a preset of a plugin that takes a sound carries.
pub const CARRIES: Carries = Carries {
    takes: |name, _| name == PART,
    words: |parts| Sound::kept(parts).map_or(String::new(), |sound| sound.name),
};

/// The longest name kept, in letters.
const NAME: usize = 40;
const VERSION: u8 = 1;
/// As quiet as nothing at all, on the scale a file is on.
const QUIET: f64 = 1e-4;
/// The first mode of one put to a file is how loud a hundredth is.
const FULL: f64 = 32_767.0;
/// Copies of it at half the rate and half again, for keys far over its
/// own: a sound read faster than it was made has tops with nowhere to
/// go, and they fold back down as tones that were never in it.
const HALVED: usize = 5;
/// How far one sound may be from another and be the same one read
/// again: 40 dB under it, and a hundredth of a second in how long.
const LIKE: f64 = 1e-4;
const LIKE_LONG: usize = 480;

/// A sound that was brought in.
#[derive(Debug, Clone, PartialEq)]
pub struct Sound {
    pub name: String,
    /// In one channel at `RATE`, from where it starts, at a peak of
    /// one.
    pub samples: Vec<f32>,
    pub body: Body,
    // Each half the one before, from half of `samples`.
    halves: Vec<Vec<f32>>,
}

impl Sound {
    /// Takes in `samples`, one channel at `RATE`, as `name`. What went
    /// wrong is said in words for a person.
    ///
    /// What is given back is as it will be read again: the bytes kept
    /// are coarser than what they are made of, and a project has to
    /// sound the same when it is opened as when it was saved.
    pub fn new(name: &str, samples: &[f64]) -> Result<Self, &'static str> {
        Self::part_of(name, samples, 0, samples.len())
    }

    /// Takes in `long` samples of `whole` from `from` on. Where the
    /// whole goes on either side of that, it is let in and let down, so
    /// that the cut is not heard.
    pub fn part_of(
        name: &str,
        whole: &[f64],
        from: usize,
        long: usize,
    ) -> Result<Self, &'static str> {
        let sound = cut(whole, from, long).ok_or("There is nothing to hear in it")?;
        let body = Body::of(&sound, RATE).ok_or("It is too short to play with")?;
        let made = Self {
            name: named(name),
            samples: sound.iter().map(|x| *x as f32).collect(),
            body,
            halves: Vec::new(),
        };
        Self::read(&made.written()).ok_or("It could not be kept")
    }

    /// Whether this is what `part_of` makes of the same part of `whole`,
    /// but for the last few digits: a file is read again by a webview
    /// that may be newer than the one that read it first.
    pub fn is_part_of(&self, whole: &[f64], from: usize, long: usize) -> bool {
        let Some(cut) = cut(whole, from, long) else {
            return false;
        };
        let pairs = || cut.iter().zip(&self.samples);
        let off: f64 = pairs().map(|(a, b)| (a - f64::from(*b)).powi(2)).sum();
        let all: f64 = pairs().map(|(a, _)| a * a).sum();
        cut.len().abs_diff(self.samples.len()) <= LIKE_LONG && off < LIKE * all
    }

    /// The one kept in `parts`, if there is one.
    pub fn kept(parts: &Parts) -> Option<Self> {
        Self::read(parts.get(PART)?)
    }

    /// `parts` with this in them alone, for a test or a demo.
    pub fn parts(&self) -> Parts {
        let mut parts = Parts::new();
        parts.put(PART, &self.written());
        parts
    }

    /// Its bytes.
    pub fn written(&self) -> Vec<u8> {
        let mut out = vec![VERSION, self.name.len() as u8];
        out.extend(self.name.as_bytes());
        let body = &self.body;
        let word = |out: &mut Vec<u8>, x: f64| out.extend((x as f32).to_le_bytes());
        out.extend((self.samples.len() as u32).to_le_bytes());
        for x in &self.samples {
            let x = (f64::from(*x) * FULL).round().clamp(-FULL, FULL);
            out.extend((x as i16).to_le_bytes());
        }
        out.push(u8::from(body.pitched));
        for x in [body.root_hz, body.ring_s, body.explained] {
            word(&mut out, x);
        }
        out.push(body.modes.len() as u8);
        for m in &body.modes {
            for x in [m.ratio, m.gain, m.ring] {
                word(&mut out, x);
            }
        }
        let tall = body.hit.iter().fold(1e-9f64, |m, x| m.max(x.abs()));
        word(&mut out, tall);
        out.extend((body.hit.len() as u32).to_le_bytes());
        for x in &body.hit {
            out.extend(((x / tall * FULL).round() as i16).to_le_bytes());
        }
        out
    }

    /// `None` for bytes that are not one, or are cut short.
    pub fn read(bytes: &[u8]) -> Option<Self> {
        let mut from = Bytes(bytes);
        if from.byte()? != VERSION {
            return None;
        }
        let long = usize::from(from.byte()?);
        let name = String::from_utf8(from.take(long)?.to_vec()).ok()?;
        let samples = from.shorts(1.0, (LONGEST_S * RATE) as usize)?;
        let pitched = from.byte()? != 0;
        let (root_hz, ring_s, explained) = (from.word()?, from.word()?, from.word()?);
        let count = usize::from(from.byte()?);
        if !(1..=BODY_MODES).contains(&count) || root_hz <= 0.0 || ring_s <= 0.0 {
            return None;
        }
        let mut modes = Vec::with_capacity(count);
        for _ in 0..count {
            let (ratio, gain, ring) = (from.word()?, from.word()?, from.word()?);
            modes.push(Mode { ratio, gain, ring });
        }
        let tall = from.word()?;
        let hit = from.shorts(tall, RATE as usize)?;
        let mut halves: Vec<Vec<f32>> = Vec::new();
        for _ in 0..HALVED {
            halves.push(halved(halves.last().unwrap_or(&samples)));
        }
        Some(Self {
            name,
            samples,
            body: Body {
                modes,
                root_hz,
                pitched,
                ring_s,
                hit: hit.iter().map(|x| f64::from(*x)).collect(),
                explained,
            },
            halves,
        })
    }

    /// How long it is, in samples at `RATE`.
    pub fn long(&self) -> f64 {
        self.samples.len() as f64
    }

    /// What it is at `at` samples at `RATE` from its start, between
    /// two of them or not, for one being read `step` of them at a
    /// time. Nought off either end. For the audio thread.
    #[inline]
    pub fn at(&self, at: f64, step: f64) -> f32 {
        let (mut from, mut at, mut step) = (&self.samples, at, step);
        for half in &self.halves {
            // Three parts in a hundred over is under half a semitone,
            // and folds nothing anyone can hear.
            if step <= 1.03 {
                break;
            }
            (from, at, step) = (half, at * 0.5, step * 0.5);
        }
        between(from, at)
    }

    /// The tallest it stands in each of `many` parts of it, for a
    /// picture.
    pub fn shape(&self, many: usize) -> Vec<f32> {
        shape(&self.samples, many)
    }

    /// A name for this sound and no other, from what is in it.
    pub fn id(&self) -> String {
        let grown = |hash: u64, byte: &u8| (hash ^ u64::from(*byte)).wrapping_mul(0x0100_0000_01b3);
        format!(
            "{:016x}",
            self.written().iter().fold(0xcbf2_9ce4_8422_2325, grown)
        )
    }
}

// `long` samples of `whole` from `from` on, as they are played.
fn cut(whole: &[f64], from: usize, long: usize) -> Option<Vec<f64>> {
    let from = from.min(whole.len());
    let to = whole.len().min(from + long);
    let goes_on = |x: &[f64]| x.iter().any(|x| x.abs() > QUIET);
    let (before, after) = (goes_on(&whole[..from]), goes_on(&whole[to..]));
    trimmed(&whole[from..to], before, after)
}

pub(crate) fn tallest(x: &[f32]) -> f32 {
    x.iter().fold(0.0f32, |m, x| m.max(x.abs()))
}

// The tallest `x` stands in each of `many` parts of it.
pub(crate) fn shape(x: &[f32], many: usize) -> Vec<f32> {
    let end = |k: usize| k * x.len() / many;
    (0..many).map(|k| tallest(&x[end(k)..end(k + 1)])).collect()
}

// Four points and the cubic through the middle two that leaves each
// the way its neighbours lie.
#[inline]
fn between(x: &[f32], at: f64) -> f32 {
    let floor = at.floor();
    let part = (at - floor) as f32;
    let i = floor as isize;
    let get = |k: isize| match usize::try_from(i + k) {
        Ok(k) => x.get(k).copied().unwrap_or(0.0),
        Err(_) => 0.0,
    };
    let (a, b, c, d) = (get(-1), get(0), get(1), get(2));
    let slope = 0.5 * (c - a);
    let bend = a - 2.5 * b + 2.0 * c - 0.5 * d;
    let turn = 0.5 * (d - a) + 1.5 * (b - c);
    ((turn * part + bend) * part + slope) * part + b
}

// At half the rate, with what that cannot hold taken out first.
fn halved(x: &[f32]) -> Vec<f32> {
    const REACH: isize = 31;
    const EDGE: f64 = 0.22;
    let taps: Vec<f64> = (-REACH..=REACH)
        .map(|k| {
            let t = k as f64;
            let sinc = match k {
                0 => 2.0 * EDGE,
                _ => (std::f64::consts::TAU * EDGE * t).sin() / (std::f64::consts::PI * t),
            };
            let turn = std::f64::consts::PI * t / (REACH as f64 + 1.0);
            sinc * (0.42 + 0.5 * turn.cos() + 0.08 * (2.0 * turn).cos())
        })
        .collect();
    let whole: f64 = taps.iter().sum();
    (0..x.len().div_ceil(2) as isize)
        .map(|i| {
            let near = taps.iter().enumerate().map(|(k, tap)| {
                let at = usize::try_from(2 * i + k as isize - REACH).ok();
                tap * f64::from(at.and_then(|at| x.get(at)).copied().unwrap_or(0.0))
            });
            (near.sum::<f64>() / whole) as f32
        })
        .collect()
}

// From where it starts to where it has gone or as much as is taken in,
// at a peak of one. `None` where there is nothing. `before` and `after`
// are whether it was cut out of something that is heard either side.
fn trimmed(x: &[f64], before: bool, after: bool) -> Option<Vec<f64>> {
    let tallest = |x: &[f64]| x.iter().fold(0.0f64, |m, x| m.max(x.abs()));
    let peak = tallest(x);
    if !peak.is_finite() || peak < QUIET {
        return None;
    }
    let edge = (0.001 * RATE) as usize;
    let first = x.iter().position(|x| x.abs() > 0.05 * peak)?;
    let from = first.saturating_sub(edge);
    let last = x.iter().rposition(|x| x.abs() > 0.001 * peak)?;
    let most = (LONGEST_S * RATE) as usize;
    let cut = last + 1 - from > most || (after && last + edge >= x.len());
    let to = (last + 1).min(from + most);
    let peak = tallest(&x[from..to]);
    let mut out: Vec<f64> = x[from..to].iter().map(|x| x / peak).collect();
    let edge = edge.min(out.len() / 2);
    // Only what comes before it starts is faded: a hit begins at once.
    // One that was begun already is let in.
    let lets_in = match before && first == 0 {
        true => edge,
        false => edge.min(first - from),
    };
    for (i, x) in out.iter_mut().take(lets_in).enumerate() {
        *x *= i as f64 / edge as f64;
    }
    // One cut off short is let down over a fiftieth of a second.
    if cut {
        let down = (0.02 * RATE) as usize;
        let down = down.min(out.len() / 2);
        for (i, x) in out.iter_mut().rev().take(down).enumerate() {
            *x *= i as f64 / down as f64;
        }
    }
    Some(out)
}

// A name fit for a list: one line, not long, and never nothing.
fn named(name: &str) -> String {
    let plain: String = name.chars().filter(|c| !c.is_control()).collect();
    let short: String = plain.trim().chars().take(NAME).collect();
    match short.trim() {
        "" => String::from("A sound"),
        name => name.to_string(),
    }
}

struct Bytes<'a>(&'a [u8]);

impl<'a> Bytes<'a> {
    fn take(&mut self, n: usize) -> Option<&'a [u8]> {
        let (now, rest) = self.0.split_at_checked(n)?;
        self.0 = rest;
        Some(now)
    }

    fn byte(&mut self) -> Option<u8> {
        Some(self.take(1)?[0])
    }

    fn word(&mut self) -> Option<f64> {
        let x = f32::from_le_bytes(self.take(4)?.try_into().ok()?);
        x.is_finite().then_some(f64::from(x))
    }

    // As many as it says, and no more than `most`.
    fn shorts(&mut self, tall: f64, most: usize) -> Option<Vec<f32>> {
        let n = u32::from_le_bytes(self.take(4)?.try_into().ok()?) as usize;
        if n > most {
            return None;
        }
        let one = |b: &[u8; 2]| (f64::from(i16::from_le_bytes(*b)) / FULL * tall) as f32;
        Some(self.take(2 * n)?.as_chunks().0.iter().map(one).collect())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::f64::consts::TAU;

    fn tone(hz: f64, seconds: f64) -> Vec<f64> {
        let falls = |t: f64| (-6.9 * t / seconds).exp() * (TAU * hz * t).sin();
        (0..(seconds * RATE) as usize)
            .map(|i| 0.3 * falls(i as f64 / RATE))
            .collect()
    }

    #[test]
    fn a_part_cut_out_of_a_sound_begins_and_ends_without_a_click() {
        let whole: Vec<f64> = (0..(3.0 * RATE) as usize)
            .map(|i| 0.5 * (TAU * 220.0 * (i as f64 + 40.0) / RATE).sin())
            .collect();
        let second = RATE as usize;
        // Within 5 ms of the start and of the end, how tall.
        let ends = |sound: &Sound| {
            let x = &sound.samples;
            let tall = |x: &[f32]| x.iter().fold(0.0f32, |m, x| m.max(x.abs()));
            (tall(&x[..3]), tall(&x[x.len() - 3..]))
        };
        let cases = [
            ("out of the middle", second, second, true, true),
            ("from the start", 0, second, false, true),
            ("to the end", 2 * second, second, true, false),
            (
                "as long as is taken",
                second / 2,
                second * 3 / 2,
                true,
                true,
            ),
        ];
        for (what, from, long, begins, stops) in cases {
            let sound = Sound::part_of("x", &whole, from, long).unwrap();
            let (first, last) = ends(&sound);
            assert_eq!(first < 0.05, begins, "{what} begins at {first}");
            assert_eq!(last < 0.05, stops, "{what} ends at {last}");
        }
        let all = Sound::part_of("x", &whole[..second], 0, second).unwrap();
        assert_eq!(all, Sound::new("x", &whole[..second]).unwrap());
    }

    #[test]
    fn a_sound_is_kept_and_read_again_as_it_was() {
        let sound = Sound::new("  Glass\n tap ", &tone(440.0, 0.8)).unwrap();
        assert_eq!(sound.name, "Glass tap");
        let peak = sound.samples.iter().fold(0.0f32, |m, x| m.max(x.abs()));
        assert!((peak - 1.0).abs() < 1e-3, "{peak}");
        let again = Sound::kept(&sound.parts()).expect("a sound");
        assert_eq!(again, sound);
        assert_eq!(again.id(), sound.id());
        assert_eq!((CARRIES.words)(&sound.parts()), "Glass tap");
    }

    #[test]
    fn what_is_cut_short_or_is_no_sound_is_none_and_never_a_panic() {
        let whole = Sound::new("x", &tone(440.0, 0.1)).unwrap().written();
        for n in 0..whole.len() {
            assert!(Sound::read(&whole[..n]).is_none(), "{n}");
        }
        for at in 0..60 {
            let mut spoiled = whole.clone();
            spoiled[at] ^= 0xff;
            let _ = Sound::read(&spoiled);
        }
        assert!(Sound::read(b"not one at all").is_none());
    }

    #[test]
    fn silence_a_click_and_what_is_no_number_are_refused_in_words() {
        let cases: [(&[f64], &str); 4] = [
            (&[], "There is nothing to hear in it"),
            (&[0.0; 9000], "There is nothing to hear in it"),
            (&[f64::INFINITY; 9000], "There is nothing to hear in it"),
            (&[1.0, 0.5, 0.0], "It is too short to play with"),
        ];
        for (x, why) in cases {
            assert_eq!(Sound::new("x", x), Err(why));
        }
    }

    #[test]
    fn a_long_one_is_taken_from_where_it_starts_for_as_long_as_is_kept() {
        let mut long = vec![0.0; 24_000];
        long.extend(tone(330.0, 9.0));
        let sound = Sound::new("x", &long).unwrap();
        assert_eq!(sound.samples.len(), (LONGEST_S * RATE) as usize);
        let first = sound.samples.iter().position(|x| x.abs() > 0.1).unwrap();
        assert!(first < 200, "it starts at once, not at {first}");
        assert!(
            sound.samples.last().unwrap().abs() < 1e-3,
            "and is let down"
        );
    }

    #[test]
    fn a_name_is_never_too_long_to_keep_in_any_alphabet() {
        let sound = Sound::new(&"\u{1f514}".repeat(200), &tone(440.0, 0.1)).unwrap();
        assert_eq!(sound.name.chars().count(), NAME);
        assert_eq!(Sound::new("\t", &tone(440.0, 0.1)).unwrap().name, "A sound");
    }

    // How loud `x` is at `hz`.
    fn at(x: &[f64], hz: f64) -> f64 {
        let turn = |i: usize| TAU * hz * i as f64 / RATE;
        let (c, s) = x.iter().enumerate().fold((0.0, 0.0), |(c, s), (i, x)| {
            (c + x * turn(i).cos(), s + x * turn(i).sin())
        });
        2.0 * c.hypot(s) / x.len() as f64
    }

    #[test]
    fn a_key_far_over_its_own_folds_nothing_back_down() {
        // 9 kHz read three times as fast would be at 27 kHz, which is
        // heard at 21 if it is let fold.
        let high: Vec<f64> = (0..48_000)
            .map(|i| (TAU * 9000.0 * i as f64 / RATE).sin())
            .collect();
        let sound = Sound::new("x", &high).unwrap();
        let read = |step: f64| -> Vec<f64> {
            (0..12_000)
                .map(|i| f64::from(sound.at(100.0 + i as f64 * step, step)))
                .collect()
        };
        assert!(at(&read(3.0), 21_000.0) < 0.002);
        assert!((at(&read(0.5), 4500.0) - 1.0).abs() < 0.03);
        assert_eq!(sound.at(-3.0, 1.0), 0.0);
        assert_eq!(sound.at(1e9, 1.0), 0.0);
    }
}
