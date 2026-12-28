//! The first echoes of a recorded room, played as they were recorded:
//! what comes back in the first fifth of a second, which is what says
//! which room it is. After them the room is `Reverb`'s own, which can be
//! moved as a recording cannot. They fade as that gathers.
//!
//! `FirstEchoes` is what there is to keep of a recording, for a project.
//! `Echoes` plays one. It adds no delay: the first of it is summed as it
//! is and the rest by transform (`Bands`). Another is worked out a
//! little a block and crossed to, and at any rate, since a room runs at
//! more than one.

use crate::bands::{BETA, Bands, bessel};
use crate::reverb::Toned;
use std::f64::consts::PI;
use std::sync::OnceLock;

/// The rate they are kept at.
pub const ECHOES_RATE: f32 = 48_000.0;
/// The most of a recording that is kept, in seconds.
pub const ECHOES_LONGEST_S: f32 = 0.2;
/// The pitches at which it is said how loud the room after them is: 63
/// Hz and every octave to 16 kHz.
pub const TONES: usize = 9;
/// The most the room after them is turned up or down at a pitch, in dB.
pub const TONE_DB: f32 = 30.0;

/// The first of them, and the pitches of `TONES`.
pub fn tone_hz(k: usize) -> f32 {
    63.0 * 2.0f32.powi(k as i32)
}

const LONGEST: usize = (ECHOES_LONGEST_S * ECHOES_RATE) as usize;
// What a kept one begins with, so that another way of keeping one can
// be told from it.
const KEPT_AS: u8 = 1;
// Before the samples: how it is kept, how loud its loudest is, the
// tones, and how many samples there are.
const HEAD: usize = 1 + 4 + 4 * TONES + 4;

/// A recorded room's first echoes, left and right, and how loud the
/// room that follows them is at each pitch.
#[derive(Debug, Clone, PartialEq)]
pub struct FirstEchoes {
    sides: [Vec<f32>; 2],
    tone: [f32; TONES],
    // One number for all of it, by which another is told from it.
    mark: u64,
    toned: Toned,
}

impl FirstEchoes {
    /// They begin from nothing and end in it, or they are not the same
    /// at another rate. None if the two sides are not as long as each
    /// other, are longer than `ECHOES_LONGEST_S`, or are not all numbers.
    pub fn new(sides: [Vec<f32>; 2], tone: [f32; TONES]) -> Option<Self> {
        let len = sides[0].len();
        let numbers = sides.iter().flatten().chain(&tone).all(|x| x.is_finite());
        if len == 0 || len != sides[1].len() || len > LONGEST || !numbers {
            return None;
        }
        let tone = tone.map(|db| db.clamp(-TONE_DB, TONE_DB));
        // FNV-1a.
        let mark = sides
            .iter()
            .flatten()
            .chain(&tone)
            .flat_map(|x| x.to_le_bytes())
            .fold(0xcbf2_9ce4_8422_2325u64, |mark, byte| {
                (mark ^ byte as u64).wrapping_mul(0x0100_0000_01b3)
            });
        // Nought is none at all (`Echoes`).
        let mark = mark.max(1);
        Some(Self {
            sides,
            toned: Toned::new(&tone),
            tone,
            mark,
        })
    }

    pub fn sides(&self) -> [&[f32]; 2] {
        [&self.sides[0], &self.sides[1]]
    }

    // The filter for that, ready made.
    pub(crate) fn toned(&self) -> &Toned {
        &self.toned
    }

    /// In dB, at `tone_hz`.
    pub fn tone(&self) -> &[f32; TONES] {
        &self.tone
    }

    pub fn mark(&self) -> u64 {
        self.mark
    }

    /// As it is kept with a project: sixteen bits a sample.
    pub fn bytes(&self) -> Vec<u8> {
        let loudest = self
            .sides
            .iter()
            .flatten()
            .fold(0.0f32, |most, x| most.max(x.abs()));
        let mut out = Vec::with_capacity(HEAD + 4 * self.sides[0].len());
        out.push(KEPT_AS);
        out.extend(loudest.to_le_bytes());
        out.extend(self.tone.iter().flat_map(|db| db.to_le_bytes()));
        out.extend((self.sides[0].len() as u32).to_le_bytes());
        let by = if loudest > 0.0 {
            32_767.0 / loudest
        } else {
            0.0
        };
        for (left, right) in self.sides[0].iter().zip(&self.sides[1]) {
            for x in [left, right] {
                out.extend(((x * by).round() as i16).to_le_bytes());
            }
        }
        out
    }

    /// One that was kept, or none if it is spoiled or cut short.
    pub fn read(bytes: &[u8]) -> Option<Self> {
        let (head, samples) = bytes.split_at_checked(HEAD)?;
        let (kept_as, numbers) = head.split_first()?;
        let numbers = numbers.as_chunks::<4>().0;
        let len = u32::from_le_bytes(*numbers.last()?) as usize;
        if *kept_as != KEPT_AS || len > LONGEST || samples.len() != 4 * len {
            return None;
        }
        let loudest = f32::from_le_bytes(numbers[0]);
        let tone = std::array::from_fn(|k| f32::from_le_bytes(numbers[1 + k]));
        let one = |frame: &[u8; 4], side: usize| {
            let x = i16::from_le_bytes([frame[2 * side], frame[2 * side + 1]]);
            x as f32 / 32_767.0 * loudest
        };
        let frames = samples.as_chunks::<4>().0;
        let sides = [0, 1].map(|side| frames.iter().map(|frame| one(frame, side)).collect());
        Self::new(sides, tone)
    }
}

// How many samples either side one that falls between them is made of,
// and how finely the curve they are weighed by is kept.
const AROUND: usize = 32;
const FINE: usize = 256;

// The curve, from its middle out.
fn curve() -> &'static [f32] {
    static CURVE: OnceLock<Vec<f32>> = OnceLock::new();
    CURVE.get_or_init(|| {
        let of = |i: usize| {
            let x = i as f64 / FINE as f64;
            let along = (x / AROUND as f64).min(1.0);
            let window = bessel(BETA * (1.0 - along * along).sqrt()) / bessel(BETA);
            let turn = PI * x;
            let sinc = if i == 0 { 1.0 } else { turn.sin() / turn };
            (sinc * window) as f32
        };
        (0..=AROUND * FINE + 1).map(of).collect()
    })
}

/// A sound read between its samples, for a rate `step` times as slow as
/// its own, as loud a filter as it was.
#[derive(Debug, Clone)]
pub(crate) struct Between {
    step: f64,
    // How many samples either side are weighed: more going down in rate,
    // since what is over the new top is left out.
    reach: usize,
    // The weights of all of them for a sample that falls so many
    // `FINE`ths of the way from one to the next, one way after another.
    weights: Vec<f32>,
}

impl Between {
    pub fn new(step: f64) -> Self {
        let wide = step.max(1.0);
        let reach = (AROUND as f64 * wide).ceil() as usize;
        let curve = curve();
        // A filter's taps are each worth as long as a sample is, and one
        // that keeps out the top is a sum over that many more.
        let each = (step / wide) as f32;
        let weights = (0..=FINE)
            .flat_map(|k| (0..2 * reach).map(move |i| (k, i)))
            .map(|(k, i)| {
                let from = i as f64 - (reach - 1) as f64 - k as f64 / FINE as f64;
                let along = from.abs() / wide * FINE as f64;
                let at = along as usize;
                match at < AROUND * FINE {
                    true => {
                        let (a, b) = (curve[at], curve[at + 1]);
                        each * (a + (b - a) * (along - at as f64) as f32)
                    }
                    false => 0.0,
                }
            })
            .collect();
        Self {
            step,
            reach,
            weights,
        }
    }

    /// Sample `n` at that rate.
    pub fn at(&self, sound: &[f32], n: usize) -> f32 {
        if self.step == 1.0 {
            return sound.get(n).copied().unwrap_or(0.0);
        }
        let at = n as f64 * self.step;
        let base = at as usize;
        let past = (at - base as f64) * FINE as f64;
        let (k, share) = (past as usize, past.fract() as f32);
        let many = 2 * self.reach;
        // The first that is weighed, and how many are before there is
        // any sound.
        let from = (base + 1).saturating_sub(self.reach);
        let before = self.reach.saturating_sub(base + 1);
        let Some(sound) = sound.get(from..) else {
            return 0.0;
        };
        let row = |k: usize| &self.weights[k * many + before..(k + 1) * many];
        let mut sum = 0.0;
        for ((x, a), b) in sound.iter().zip(row(k)).zip(row(k + 1)) {
            sum += x * (a + (b - a) * share);
        }
        sum
    }
}

// How many of each side's are worked out for every sample played, and
// the fewest and the most in one go.
const A_SAMPLE: usize = 2;
const AT_A_GO: (usize, usize) = (64, 4096);
// How long the sound takes to be let in where they begin in the middle
// of it, in milliseconds: let in at once, each echo would begin with a
// click.
const LET_IN_MS: f32 = 30.0;

// How many times a room halves the rate of its host, at the most.
const HALVINGS: usize = 4;

// How many of their samples go by in one at `rate`.
fn step_of(rate: f32) -> f64 {
    (ECHOES_RATE / rate) as f64
}

// How far those in use while they are worked out have got: whose are
// next, how many there are of them, and how many samples until more are
// due.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Early {
    side: usize,
    given: usize,
    due: usize,
}

/// Plays one `FirstEchoes`, or none.
pub(crate) struct Echoes {
    rate: f32,
    engines: [Bands; 2],
    // For each rate it can be at.
    between: Vec<Between>,
    // The ones being worked out, as they are kept.
    own: [Vec<f32>; 2],
    // The mark of the ones in use or being crossed to, nought for none,
    // and of those being worked out with how far that has got.
    has: u64,
    making: Option<(u64, usize)>,
    // Those in use from the first sample on, while the rest of them is
    // still worked out.
    early: Option<Early>,
    // Whether there is anything to run for, and whether anything has
    // been heard since a reset.
    on: bool,
    fresh: bool,
    // How many samples have been played since the last block, how much of
    // the sound is let in, and how much more is with each sample.
    played: usize,
    open: f32,
    opens: f32,
}

impl Echoes {
    pub fn new(highest_rate: f32) -> Self {
        // An engine reaches twice what it is told.
        let ms = (500.0 * ECHOES_LONGEST_S).ceil() as u32;
        let engine = || Bands::shaped(highest_rate, ms, |_| 0.0);
        let mut echoes = Self {
            rate: highest_rate,
            engines: [engine(), engine()],
            between: (0..=HALVINGS)
                .map(|k| Between::new(step_of(highest_rate / (1 << k) as f32)))
                .collect(),
            // Written to now, so that the memory is there.
            own: [0, 1].map(|_| vec![0.0; LONGEST]),
            has: 0,
            making: None,
            early: None,
            on: false,
            fresh: true,
            played: 0,
            open: 1.0,
            opens: 1000.0 / (LET_IN_MS * highest_rate),
        };
        echoes.apart();
        echoes
    }

    /// Another rate, no higher than it was made for: what it had is to
    /// be worked out again.
    pub fn at_rate(&mut self, rate: f32) {
        if rate == self.rate {
            return;
        }
        self.rate = rate;
        self.opens = 1000.0 / (LET_IN_MS * rate);
        self.reset();
        // Not a mark that anything has.
        (self.has, self.making, self.on) = (u64::MAX, None, false);
        self.early = None;
    }

    pub fn reset(&mut self) {
        if self.fresh {
            return;
        }
        self.engines.iter_mut().for_each(Bands::reset);
        self.apart();
        (self.fresh, self.open) = (true, 1.0);
    }

    // The right half a small block behind the left, so that no block of
    // sound has the sums of both to do.
    fn apart(&mut self) {
        for _ in 0..self.engines[1].smallest() / 2 {
            self.engines[1].next(0, 0.0, 0.0);
        }
    }

    pub fn is_on(&self) -> bool {
        self.on
    }

    /// What is to be heard from here on: `at_once` before anything has
    /// been, or else faded to. Once a block. True when it has gone over
    /// to it.
    pub fn tend(&mut self, want: Option<&FirstEchoes>, at_once: bool) -> bool {
        let mark = want.map_or(0, FirstEchoes::mark);
        let many = (A_SAMPLE * std::mem::take(&mut self.played)).clamp(AT_A_GO.0, AT_A_GO.1);
        for engine in &mut self.engines {
            engine.shape_on();
        }
        if mark == self.has && self.making.is_none() {
            if mark == 0 && self.on && self.engines.iter().all(Bands::has_landed) {
                self.on = false;
                self.engines.iter_mut().for_each(Bands::reset);
                self.apart();
            }
            return false;
        }
        if at_once {
            (self.has, self.making, self.on) = (mark, None, mark != 0);
            self.early = None;
            match want {
                Some(want) => {
                    self.take(want);
                    self.engines.iter_mut().for_each(Bands::reshape_early);
                    let many = self.engines[0].smallest();
                    self.more_early(0, 0, many);
                    self.more_early(1, 0, many);
                    // The right is half a block on, and is wanted first.
                    self.early = self.early.map(|early| Early {
                        side: 1,
                        given: many,
                        ..early
                    });
                }
                None => self.engines.iter_mut().for_each(Bands::reshape_to_none),
            }
            return true;
        }
        if self.early.is_some() {
            return false;
        }
        let from = match self.making {
            Some((making, at)) if making == mark => at,
            Some(_) => 0,
            // One is still being crossed to: ask again.
            None if !self.engines.iter().all(Bands::has_landed) => return false,
            None => {
                self.engines.iter_mut().for_each(|engine| {
                    engine.reshape_open();
                });
                0
            }
        };
        if !self.on {
            (self.on, self.open) = (true, 0.0);
        }
        if from == 0 {
            match want {
                Some(want) => self.take(want),
                None => self.own.iter_mut().for_each(Vec::clear),
            }
        }
        self.fill(0, from, many);
        self.fill(1, from, many);
        let at = from + many;
        if at < self.engines[0].reach() {
            self.making = Some((mark, at));
            return false;
        }
        self.engines.iter_mut().for_each(Bands::reshape_close);
        (self.has, self.making) = (mark, None);
        true
    }

    fn take(&mut self, want: &FirstEchoes) {
        for (own, side) in self.own.iter_mut().zip(&want.sides) {
            own.clear();
            own.extend_from_slice(side);
        }
    }

    // One side's taps `from` on, `many` of them, at the rate it runs at.
    fn fill(&mut self, side: usize, from: usize, many: usize) {
        let step = step_of(self.rate);
        // One it was not made for is as near as there is.
        let Some(between) = self
            .between
            .iter()
            .min_by(|a, b| (a.step - step).abs().total_cmp(&(b.step - step).abs()))
        else {
            return;
        };
        let (own, engine) = (&self.own[side], &mut self.engines[side]);
        for first in (from..from + many).step_by(64) {
            let taps: [f32; 64] = std::array::from_fn(|i| between.at(own, first + i));
            engine.reshape_fill_late(first, &taps[..(from + many - first).min(64)]);
        }
    }

    // The next of those in use already, each before its echo is due: one
    // side's, and then in a while the other's.
    fn more_early(&mut self, side: usize, from: usize, many: usize) {
        self.fill(side, from, many);
        let engine = &mut self.engines[side];
        if !engine.has_landed() {
            engine.reshape_along(from + many);
        }
        let whole = self.engines.iter().all(Bands::has_landed);
        self.early = (!whole).then_some(Early {
            side: 1 - side,
            given: from + if side == 0 { many } else { 0 },
            due: self.engines[0].smallest() / 8 - 1,
        });
    }

    /// A sample of each side in, and what comes back of it.
    #[inline]
    pub fn next(&mut self, left: f32, right: f32) -> [f32; 2] {
        self.fresh = false;
        self.played += 1;
        if let Some(early) = &mut self.early {
            match early.due {
                0 => {
                    let Early { side, given, .. } = *early;
                    self.more_early(side, given, self.engines[side].smallest());
                }
                _ => early.due -= 1,
            }
        }
        let (left, right) = match self.open < 1.0 {
            true => {
                self.open = (self.open + self.opens).min(1.0);
                let open = self.open * self.open * (3.0 - 2.0 * self.open);
                (left * open, right * open)
            }
            false => (left, right),
        };
        [
            self.engines[0].next(0, 0.0, left),
            self.engines[1].next(0, 0.0, right),
        ]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // A few echoes, unlike on each side.
    fn some(seed: u32, len: usize) -> FirstEchoes {
        let mut x = seed;
        let mut next = || {
            x = x.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            (x >> 8) as f32 / 8_388_608.0 - 1.0
        };
        let side = |_| {
            (0..len)
                .map(|i| {
                    // From nothing and to nothing, as they are cut.
                    let ends = (i.min(len - 1 - i) as f32 / 96.0).min(1.0);
                    next() * ends * (-(i as f32) / 2000.0).exp() * 0.1
                })
                .collect()
        };
        let sides = [0, 1].map(side);
        FirstEchoes::new(sides, [-3.0; TONES]).unwrap()
    }

    fn sung(i: usize) -> f32 {
        (i as f32 * 0.031).sin() * 0.5 + (i as f32 * 0.27).sin() * 0.2
    }

    #[test]
    fn what_is_kept_is_what_is_read_back() {
        for len in [1, 480, LONGEST] {
            let echoes = some(7, len);
            let bytes = echoes.bytes();
            assert_eq!(bytes.len(), HEAD + 4 * len);
            let back = FirstEchoes::read(&bytes).unwrap();
            assert_eq!(back.tone(), echoes.tone());
            for (a, b) in back
                .sides
                .iter()
                .flatten()
                .zip(echoes.sides.iter().flatten())
            {
                assert!((a - b).abs() < 1e-5, "{a} {b}");
            }
            // Read from what it was kept as, it is the same to the last
            // bit each time, so nothing is crossed to for no reason.
            assert_eq!(FirstEchoes::read(&bytes).unwrap().mark(), back.mark());
        }
    }

    #[test]
    fn what_is_spoiled_is_none_and_no_harm() {
        let bytes = some(7, 300).bytes();
        for cut in [0, 1, HEAD - 1, HEAD, bytes.len() - 1] {
            assert_eq!(FirstEchoes::read(&bytes[..cut]), None, "{cut}");
        }
        for at in 0..HEAD {
            let mut spoiled = bytes.clone();
            spoiled[at] = 0xff;
            // Whatever it makes of that, it is all numbers.
            if let Some(echoes) = FirstEchoes::read(&spoiled) {
                assert!(echoes.sides.iter().flatten().all(|x| x.is_finite()));
            }
        }
        let too_long = vec![0.0; LONGEST + 1];
        assert_eq!(
            FirstEchoes::new([too_long.clone(), too_long], [0.0; TONES]),
            None
        );
        assert_eq!(
            FirstEchoes::new([vec![0.1; 4], vec![0.1; 5]], [0.0; TONES]),
            None
        );
        assert_eq!(
            FirstEchoes::new([vec![f32::NAN], vec![0.1]], [0.0; TONES]),
            None
        );
    }

    #[test]
    fn each_side_comes_back_as_it_was_recorded_and_no_later() {
        let want = some(3, LONGEST);
        let mut echoes = Echoes::new(ECHOES_RATE);
        assert!(echoes.tend(Some(&want), true));
        for i in 0..LONGEST + 500 {
            let click = if i == 0 { 1.0 } else { 0.0 };
            let [left, right] = echoes.next(click, -click);
            let at = |side: usize| want.sides[side].get(i).copied().unwrap_or(0.0);
            assert!((left - at(0)).abs() < 1e-6, "{i}: {left} {}", at(0));
            assert!((right + at(1)).abs() < 1e-6, "{i}: {right} {}", at(1));
        }
    }

    #[test]
    fn worked_out_as_it_plays_nothing_is_missed_of_a_sound_from_its_first_sample() {
        // Whatever rate it is made for and at, and however it is cut.
        let want = some(5, LONGEST);
        for (highest, rate) in [
            (48e3, 48e3),
            (44_100.0, 44_100.0),
            (96e3, 96e3),
            (192e3, 48e3),
        ] {
            let sound: Vec<f32> = (0..(0.3 * rate) as usize).map(sung).collect();
            let heard = |early: bool| -> Vec<f32> {
                let mut echoes = Echoes::new(highest);
                echoes.at_rate(rate);
                echoes.tend(Some(&want), true);
                if !early {
                    // With silence before it all of it is worked out.
                    for _ in 0..(0.3 * rate) as usize {
                        echoes.next(0.0, 0.0);
                    }
                    assert_eq!(echoes.early, None);
                    echoes.reset();
                }
                sound.iter().map(|x| echoes.next(*x, 0.0)[0]).collect()
            };
            let off = heard(true)
                .iter()
                .zip(heard(false))
                .fold(0.0f32, |most, (a, b)| most.max((a - b).abs()));
            assert!(off < 1e-6, "{highest} at {rate}: {off}");
        }
    }

    #[test]
    fn at_any_rate_it_is_as_loud_at_every_pitch() {
        // By what it does to a tone, a thousandth of a second in.
        let want = some(11, 4800);
        let gain = |rate: f32, hz: f32| {
            // Whole, or halved once or more, as a room runs.
            let whole = if rate % 11_025.0 == 0.0 {
                176_400.0
            } else {
                192_000.0
            };
            let mut echoes = Echoes::new(whole);
            echoes.at_rate(rate);
            echoes.tend(Some(&want), true);
            let turn = 2.0 * PI * (hz / rate) as f64;
            let (mut re, mut im) = (0.0, 0.0);
            for i in 0..(0.21 * rate) as usize {
                let click = if i == 0 { 1.0 } else { 0.0 };
                let y = echoes.next(click, click)[0] as f64;
                re += y * (turn * i as f64).cos();
                im -= y * (turn * i as f64).sin();
            }
            (re, im)
        };
        for hz in [100.0, 1000.0, 5000.0, 9000.0] {
            let (re, im) = gain(ECHOES_RATE, hz);
            for rate in [24_000.0, 44_100.0, 88_200.0, 96_000.0, 192_000.0] {
                let (a, b) = gain(rate, hz);
                let off = ((a - re).powi(2) + (b - im).powi(2)).sqrt();
                let size = (re * re + im * im).sqrt();
                assert!(
                    off < 0.01 * size.max(0.1),
                    "{hz} Hz at {rate}: {off} of {size}"
                );
            }
        }
    }

    #[test]
    fn another_is_crossed_to_with_no_click_and_none_is_silence() {
        struct Heard {
            echoes: Echoes,
            at: usize,
            last: f32,
        }
        // The furthest one sample is from the last, and the loudest.
        let run = |it: &mut Heard, want: Option<&FirstEchoes>| {
            let (mut step, mut loud) = (0.0f32, 0.0f32);
            for _ in 0..400 {
                it.echoes.tend(want, it.at == 0);
                for _ in 0..64 {
                    let x = sung(it.at);
                    let y = match it.echoes.is_on() {
                        true => it.echoes.next(x, x)[0],
                        false => 0.0,
                    };
                    step = step.max((y - it.last).abs());
                    loud = loud.max(y.abs());
                    (it.last, it.at) = (y, it.at + 1);
                }
            }
            (step, loud)
        };
        let new = || Heard {
            echoes: Echoes::new(ECHOES_RATE),
            at: 0,
            last: 0.0,
        };
        let (first, second) = (some(3, 6000), some(9, 6000));
        let still = [&first, &second].map(|one| run(&mut new(), Some(one)).0);
        let most = 1.05 * still[0].max(still[1]);
        let mut it = new();
        for want in [Some(&first), Some(&second), None, Some(&first), None] {
            let (step, loud) = run(&mut it, want);
            assert!(step < most, "{step} where unmoved it is {still:?}");
            assert_eq!(it.echoes.has, want.map_or(0, FirstEchoes::mark));
            assert_eq!(it.echoes.is_on(), want.is_some());
            assert!(loud > 0.01, "{loud}");
        }
        assert_eq!(run(&mut it, None), (0.0, 0.0));
    }

    #[test]
    fn asked_for_another_before_the_last_is_there_it_ends_on_the_newest() {
        let all: Vec<_> = (1..6).map(|seed| some(seed, 6000)).collect();
        let mut echoes = Echoes::new(ECHOES_RATE);
        echoes.tend(Some(&all[0]), true);
        echoes.next(0.1, 0.1);
        for (k, want) in all.iter().enumerate() {
            for _ in 0..7 * (k + 1) {
                echoes.tend(Some(want), false);
                for i in 0..32 {
                    echoes.next(sung(i), 0.0);
                }
            }
        }
        for _ in 0..800 {
            echoes.tend(all.last(), false);
            for _ in 0..32 {
                echoes.next(0.0, 0.0);
            }
        }
        let last = all.last().unwrap();
        for i in 0..6000 {
            let y = echoes.next(if i == 0 { 1.0 } else { 0.0 }, 0.0)[0];
            assert!((y - last.sides[0][i]).abs() < 1e-6, "{i}");
            if i % 32 == 31 {
                echoes.tend(Some(last), false);
            }
        }
    }
}
