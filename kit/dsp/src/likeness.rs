//! A room set to ring like one that was recorded. What is given is an
//! impulse response: a real room, or somebody's box, answering a click.
//! What comes back is a `Room` and a predelay for `Reverb`, and how loud
//! each of the two is at each pitch, for an equaliser after it to make
//! up. None of the recording is kept or played.
//!
//! How long it rings is read at every third of an octave: the energy of
//! about half an octave, followed down to where it goes under the
//! recording's own noise (Lundeby's way), and the slope of what was
//! still to come (Schroeder's). A point is put where it helps most.
//! How big it is, how far off and how late have no such sum, so rooms of
//! our own are rung and the one whose first moments are nearest is kept.
//!
//! It allocates, and takes a second or two: never on the audio thread.
//! Whoever asks can have it stop (`likeness_while`), as a plugin that is
//! closed must.

use crate::echoes::{Between, ECHOES_LONGEST_S, ECHOES_RATE, FirstEchoes, TONES, tone_hz};
use crate::reverb::{LOWS_UNDER, SIZE};
use crate::{Decay, Fft, PREDELAY_MS, Point, Reverb, Room, Shape, Style, Svf};

/// The shortest and longest a pitch may be set to ring, in seconds.
const SECONDS: (f64, f64) = (0.1, 30.0);
/// The rates one may be recorded at.
const RATES: (f32, f32) = (44_100.0, 192_000.0);
/// The most of one that is listened to, in seconds.
pub const LONGEST_S: f32 = 30.0;
// The least there can be of one, in seconds.
const LEAST_S: f32 = 0.05;
// The lowest and highest pitch that is read, a third of an octave apart.
const LOWEST: f64 = 31.5;
const HIGHEST: f64 = 16_000.0;
// How far a band reaches either way before nothing of it is left, in
// octaves: at 0.75 half its power is within about a quarter of one.
const REACH: f64 = 0.75;
// How many times as large or small each plan is tried as well.
const SIZES_TOO: [f32; 6] = [0.55, 0.67, 0.82, 1.22, 1.5, 1.8];
// What follows the first arrival by less than this is that arrival.
const ARRIVAL_S: f64 = 0.0025;
// The slope is read from 5 dB under where it starts, over 30 dB if there
// are as many clear of the noise and no fewer than 15. Where that is no
// straight line, which of a real room is common, over 20: what is heard of
// it, and what the standard asks for.
const FROM_DB: f64 = 5.0;
const OVER_DB: [f64; 2] = [30.0, 20.0];
const BENT_DB: f64 = 1.2;
const LEAST_DB: f64 = 15.0;
// How far over the noise a fall is still a fall.
const CLEAR_DB: f64 = 8.0;
// How far over what is guessed of the end of one it is still followed.
const HEARD_DB: f64 = 3.0;
// How far from a straight line a fall may stray, in dB, and be one, and
// how near to one is as good as it gets.
const STRAIGHT_DB: f64 = 2.5;
const STRAIGHT_ENOUGH_DB: f64 = 0.4;
// Where a fall is looked for from, in seconds after the first arrival.
const STARTS_S: [f64; 7] = [0.0, 0.03, 0.06, 0.1, 0.16, 0.24, 0.35];
// How much of a pitch may have gone by where its fall is read from, in dB.
// Later than that it is what lies behind the room that is read.
const GONE_DB: f64 = 8.0;
// How many times as long as the pitch beside it one may ring.
const LEAPS: f64 = 2.2;
// The latest that a pitch may be at its loudest, in seconds. In a room
// all of them begin together, and in a sweep one after another.
const TOGETHER_S: f64 = 0.45;
// What a room twice or half the size its time would have counts against
// it, beside how far off its first moments are.
const UNUSUAL: f64 = 1.0;
// How loud walls are tried, against the sound as it would be there, the
// least and most they may be after that, and how much nearer they must
// bring a room, which is more than chance does for one that has none.
const WALLS: [f32; 6] = [0.063, 0.125, 0.25, 0.5, 1.0, 2.0];
const WALLS_ARE: (f32, f32) = (0.063, 4.0);
const WORTH_WALLS: f64 = 1.0;
// In steel a wave goes faster the higher it is, so the top of a sound is
// across a plate before the bottom: the pitches that is read at, the
// longest a plate can hold one of them back, how far out of their order
// two may come, and when one has come, against the most there is of it.
const ACROSS_HZ: [f64; 9] = [
    250.0, 354.0, 500.0, 707.0, 1000.0, 1414.0, 2000.0, 2828.0, 4000.0,
];
const ACROSS_S: f64 = 0.3;
const OUT_OF_ORDER_MS: f64 = 0.8;
const COME: f64 = 0.1;
// The plates that are tried, by size, and how much nearer one must be.
// Set on 23 captures of plates and 178 of rooms: 21 of the one are taken
// for a plate, and 3 of the other (docs/reverb.md, "Held to real
// plates").
const PLATES: [f64; 5] = [0.25, 0.35, 0.5, 0.7, 1.0];
const WORTH_STEEL: f64 = 0.45;
// The same for one whose pitches come out of order: small tiled rooms do
// too, and come within half as much again of this.
const WORTH_ANY_ORDER: f64 = 0.1;
// And how much nearer than a room with walls of its own.
const WORTH_STEEL_OVER_WALLS: f64 = 0.75;
// The pitches a room's first moments are read at, each about an octave and
// a half wide.
const PARTS_HZ: [f32; PARTS] = [250.0, 1000.0, 4000.0];
const PARTS_Q: f32 = 0.9;
const PARTS: usize = 3;
// How many pitches must be read for it to be a room.
const LEAST_READ: usize = 6;

// How wide a room is, is read once its first echoes are over, which are
// from this side or that, and from as many moments as are clear of noise.
const SIDED_FROM_S: f64 = 0.08;
const SIDED_LEAST: usize = 4;
// As wide as this and it is as wide as may be. And how much nearer lows of
// their own width have to bring a room to the one recorded, as a share of
// how far off it is and in all: one band alone is a chance.
const WHOLE: f64 = 0.96;
const WORTH_NARROW: (f64, f64) = (0.8, 0.08);

/// How long a recorded room rings at one pitch.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Rung {
    pub hz: f32,
    /// Seconds to fall 60 dB, where that could be read.
    pub secs: Option<f32>,
}

/// How loud a pitch is, in dB, in the recording and in our room, each
/// against its own loudest.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Loud {
    pub hz: f32,
    pub theirs: f32,
    pub ours: f32,
}

/// How much of a recorded room is in its sides at one pitch, once its
/// first echoes are over: a half where its two sides have nothing in
/// common, and nought where they are the same.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Sided {
    pub hz: f32,
    pub share: f32,
}

/// A room of ours that rings like one that was recorded.
#[derive(Debug, Clone, PartialEq)]
pub struct Likeness {
    pub room: Room,
    pub predelay_ms: f32,
    /// How long after theirs it begins, which nothing can mend.
    pub late_ms: f32,
    /// What was read of the recording, lowest first.
    pub rung: Vec<Rung>,
    /// How wide it was, where that could be read, lowest first.
    pub sided: Vec<Sided>,
    /// The two, side by side, wherever the recording has anything.
    pub loud: Vec<Loud>,
    /// How far our times are from those read, on average, as a share.
    pub out: f32,
    /// The same room begun with the recording's own first echoes.
    pub echoed: Echoed,
}

/// The recording's own first echoes, and a room of ours to follow them.
#[derive(Debug, Clone, PartialEq)]
pub struct Echoed {
    /// For `Reverb::set_echoes`. They begin as long after the sound as
    /// they did there, so there is no predelay to go with them.
    pub echoes: FirstEchoes,
    pub room: Room,
    /// How far the times of the two together are from those read, on
    /// average, as a share.
    pub out: f32,
}

/// Why a sound is not a room.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Unlike {
    /// Too short, silent, or at a rate that is not read.
    Nothing,
    /// It does not fall away as a room does: music, or a sweep that
    /// has not been made into an impulse response.
    NotARoom,
    /// It was told to stop before it was done.
    Stopped,
}

// A recording from its first arrival on, both sides, and its transform.
struct Heard {
    rate: f64,
    len: usize,
    sides: [Vec<f32>; 2],
    fft: usize,
    spectra: Vec<(Vec<f64>, Vec<f64>)>,
}

// A sound as it goes, and the same a quarter of a turn on.
type Turning = (Vec<f64>, Vec<f64>);

// One band of one: its power moment by moment.
struct Band {
    power: Vec<f64>,
    step: f64,
}

// What a band comes to.
#[derive(Debug, Clone, Copy)]
struct Fall {
    secs: Option<f64>,
    energy: f64,
}

fn pitches(rate: f64) -> Vec<f64> {
    (0..)
        .map(|k| LOWEST * 2f64.powf(k as f64 / 3.0))
        .take_while(|hz| *hz <= HIGHEST * 1.02 && *hz <= 0.36 * rate)
        .collect()
}

// Where the first of it arrives: the first sample within 20 dB of the
// loudest, which a recording's noise is far under.
fn arrival(sides: &[&[f32]; 2]) -> Option<usize> {
    let tall = |i: usize| sides[0][i].abs().max(sides[1][i].abs());
    let len = sides[0].len();
    let most = (0..len).map(tall).fold(0.0, f32::max);
    if most <= 1e-7 || !most.is_finite() {
        return None;
    }
    (0..len).find(|i| tall(*i) >= 0.1 * most)
}

impl Heard {
    // `skip` leaves out the first arrival, which is the sound itself and
    // not the room.
    fn of(sides: [&[f32]; 2], rate: f64, skip: bool) -> Option<Self> {
        Self::from(sides, arrival(&sides)?, rate, skip)
    }

    // The same, with where it begins known.
    fn from(sides: [&[f32]; 2], from: usize, rate: f64, skip: bool) -> Option<Self> {
        let most = (LONGEST_S as f64 * rate) as usize;
        let sides = sides.map(|side| side[from..].iter().take(most).copied().collect::<Vec<_>>());
        let len = sides[0].len();
        if len < (LEAST_S as f64 * rate) as usize {
            return None;
        }
        let lead = if skip { (ARRIVAL_S * rate) as usize } else { 0 };
        // Room after it, so that a band's ringing back from its start
        // does not come round into its end.
        let fft = (len + (0.1 * rate) as usize).next_power_of_two();
        let plan = Fft::new(fft);
        let spectra = sides
            .iter()
            .map(|side| {
                let mut re = vec![0.0f64; fft];
                let mut im = vec![0.0f64; fft];
                for (to, x) in re.iter_mut().zip(side).skip(lead) {
                    *to = *x as f64;
                }
                plan.run(&mut re, &mut im, false);
                (re, im)
            })
            .collect();
        Some(Self {
            rate,
            len,
            sides,
            fft,
            spectra,
        })
    }

    // How much of what is round `hz` is in the sides, from when its first
    // echoes are over to when its noise is near. Each moment counts as
    // much as any other: by their power, the first would be all there is.
    fn sided(&self, hz: f64) -> Option<f64> {
        let (parts, step) = self.parts(hz);
        let [(left, left_im), (right, right_im)] = &parts[..] else {
            return None;
        };
        let powers: Vec<[f64; 2]> = (0..left.len())
            .map(|i| {
                let half = |sign: f64| {
                    let re = left[i] + sign * right[i];
                    let im = left_im[i] + sign * right_im[i];
                    0.25 * (re * re + im * im)
                };
                [half(1.0), half(-1.0)]
            })
            .collect();
        let span = ((0.03f64.max(3.0 / hz)) / step).ceil().max(1.0) as usize;
        let evened: Vec<[f64; 2]> = powers
            .chunks(span)
            .map(|some| [0, 1].map(|k| some.iter().map(|p| p[k]).sum::<f64>() / some.len() as f64))
            .collect();
        let whole = |k: usize| evened[k][0] + evened[k][1];
        let last = evened.len() - (evened.len() / 10).max(1)..evened.len();
        let most = (0..evened.len()).map(whole).fold(0.0, f64::max);
        let count = last.len() as f64;
        let noise = (last.map(whole).sum::<f64>() / count).max(most * 1e-10);
        let clear = noise * 10f64.powf(CLEAR_DB / 10.0);
        let from = (SIDED_FROM_S / (span as f64 * step)).ceil() as usize;
        let shares: Vec<f64> = (from..evened.len())
            .take_while(|k| whole(*k) > clear)
            .map(|k| evened[k][1] / whole(k))
            .collect();
        (shares.len() >= SIDED_LEAST).then(|| shares.iter().sum::<f64>() / shares.len() as f64)
    }

    // The power round `hz` over time.
    fn band(&self, hz: f64) -> Band {
        let (parts, step) = self.parts(hz);
        let mut power = vec![0.0f64; parts[0].0.len()];
        for (re, im) in &parts {
            for (sum, (re, im)) in power.iter_mut().zip(re.iter().zip(im)) {
                *sum += (*re).powi(2) + (*im).powi(2);
            }
        }
        // The transforms are unscaled, and each band's is its own size.
        let scale = 2.0 * step / (self.fft as f64).powi(2);
        power.iter_mut().for_each(|p| *p *= scale);
        Band { power, step }
    }

    // Each side round `hz`, as it goes and a quarter of a turn on. Only
    // the band's own part of the transform is brought back, so it comes
    // at a rate of its own, which is given with it as a step.
    fn parts(&self, hz: f64) -> (Vec<Turning>, f64) {
        let bin = self.rate / self.fft as f64;
        let first = ((hz * 2f64.powf(-REACH)) / bin).ceil().max(1.0) as usize;
        let last = ((hz * 2f64.powf(REACH)) / bin).floor() as usize;
        let last = last.min(self.fft / 2 - 1).max(first);
        let size = (last - first + 1).next_power_of_two().max(64);
        let plan = Fft::new(size);
        let step = self.fft as f64 / self.rate / size as f64;
        let there = ((self.len as f64 / self.rate / step) as usize).clamp(1, size);
        let one = |(from_re, from_im): &(Vec<f64>, Vec<f64>)| {
            let mut re = vec![0.0f64; size];
            let mut im = vec![0.0f64; size];
            for (k, at) in (first..=last).enumerate() {
                let away = (at as f64 * bin / hz).log2() / REACH;
                let much = (0.5 * std::f64::consts::PI * away).cos().powi(2);
                (re[k], im[k]) = (from_re[at] * much, from_im[at] * much);
            }
            plan.run(&mut re, &mut im, true);
            re.truncate(there);
            im.truncate(there);
            (re, im)
        };
        (self.spectra.iter().map(one).collect(), step)
    }

    // How each pitch falls, or nothing if it was told to stop.
    fn falls(&self, wanted: &impl Fn() -> bool) -> Option<Vec<(f64, Fall)>> {
        let falls: Option<Vec<_>> = pitches(self.rate)
            .into_iter()
            .map(|hz| wanted().then(|| (hz, self.band(hz).fall(hz))))
            .collect();
        falls.map(less_leaps)
    }
}

// Leaves unread a pitch that rings for so much longer or shorter than the
// one beside it, going out from the middle, that it is no room's: where
// there is little of the room, what is read is the rumble or hiss behind.
fn less_leaps(mut falls: Vec<(f64, Fall)>) -> Vec<(f64, Fall)> {
    let middle = falls.partition_point(|(hz, _)| *hz < 950.0);
    let near = middle.saturating_sub(4)..(middle + 5).min(falls.len());
    let mut usual: Vec<f64> = falls[near]
        .iter()
        .filter_map(|(_, fall)| fall.secs)
        .collect();
    usual.sort_by(f64::total_cmp);
    let Some(usual) = usual.get(usual.len() / 2).copied() else {
        return falls;
    };
    let keep = |last: &mut f64, fall: &mut Fall| {
        let leaps = |secs: &f64| (secs / *last).ln().abs() > LEAPS.ln();
        fall.secs = fall.secs.filter(|secs| !leaps(secs));
        *last = fall.secs.unwrap_or(*last);
    };
    let (low, high) = falls.split_at_mut(middle);
    let mut last = usual;
    low.iter_mut()
        .rev()
        .for_each(|(_, fall)| keep(&mut last, fall));
    last = usual;
    high.iter_mut().for_each(|(_, fall)| keep(&mut last, fall));
    falls
}

fn db(power: f64) -> f64 {
    10.0 * power.max(1e-300).log10()
}

// The slope of `y` over `x`, and how far `y` strays from it.
fn line(points: impl Iterator<Item = (f64, f64)> + Clone) -> Option<(f64, f64)> {
    let n = points.clone().count() as f64;
    if n < 4.0 {
        return None;
    }
    let (sx, sy) = points
        .clone()
        .fold((0.0, 0.0), |(a, b), (x, y)| (a + x, b + y));
    let (mx, my) = (sx / n, sy / n);
    let (xx, xy) = points.clone().fold((0.0, 0.0), |(a, b), (x, y)| {
        (a + (x - mx).powi(2), b + (x - mx) * (y - my))
    });
    let slope = xy / xx;
    let off = points.map(|(x, y)| (y - my - slope * (x - mx)).powi(2));
    Some((slope, (off.sum::<f64>() / n).sqrt()))
}

impl Band {
    // Seconds to fall 60 dB by what is still to come from `from` on, and
    // how far that strays from a straight line.
    fn slope(&self, to_come: &[f64], from: usize, rest: f64, over: f64) -> Option<(f64, f64)> {
        let whole = db(*to_come.get(from)?);
        let under = |i: &usize| whole - db(to_come[*i]);
        let first = (from..to_come.len()).find(|i| under(i) >= FROM_DB)?;
        // As far as what is still to come was heard and not guessed.
        let until = (FROM_DB + over).min(whole - db(rest) - HEARD_DB);
        if until - FROM_DB < LEAST_DB {
            return None;
        }
        let last = (first..to_come.len()).find(|i| under(i) >= until);
        let last = last.unwrap_or(to_come.len());
        let (slope, off) = line((first..last).map(|i| (i as f64 * self.step, -under(&i))))?;
        (slope < 0.0).then(|| (-60.0 / slope, off))
    }

    // How fast it falls, and how much there is of it but for the noise.
    fn fall(&self, hz: f64) -> Fall {
        let n = self.power.len();
        // Evened over long enough that a band's own beating does not
        // look like the end of it.
        let span = ((0.03f64.max(3.0 / hz)) / self.step).ceil().max(1.0) as usize;
        let evened: Vec<f64> = self
            .power
            .chunks(span)
            .map(|some| some.iter().sum::<f64>() / some.len() as f64)
            .collect();
        let most = evened.iter().copied().fold(0.0, f64::max);
        let start = evened.iter().position(|p| *p == most).unwrap_or(0);
        // The last tenth of it is taken for the noise, and never less
        // than what sixteen bits have under the loudest.
        let last = &self.power[n - (n / 10).max(1)..];
        let noise = (last.iter().sum::<f64>() / last.len() as f64).max(most * 1e-10);
        let clear = noise * 10f64.powf(CLEAR_DB / 10.0);
        // Where it goes under and stays there: between a room's first
        // echoes and the rest of it there may be next to nothing.
        let stays = ((0.25 / self.step) as usize / span).max(2);
        let under = |k: &usize| evened[*k..].iter().take(stays).all(|p| *p < clear);
        let knee = (start..evened.len())
            .position(|k| under(&k))
            .map_or(n, |k| ((start + k) * span).min(n));
        let above = |i: usize| (self.power[i] - noise).max(0.0);
        let energy = (0..knee).map(above).sum::<f64>() * self.step;
        if (start * span) as f64 * self.step > TOGETHER_S {
            return Fall { secs: None, energy };
        }
        // A first word on how fast it falls, from its level alone.
        let whole = knee.div_ceil(span).min(evened.len());
        let levels = (start..whole).map(|k| ((k * span) as f64 * self.step, db(evened[k])));
        let mut secs = line(levels)
            .filter(|(slope, _)| *slope < 0.0)
            .map(|(slope, _)| -60.0 / slope);
        // What is under the noise is left out of what is still to come,
        // and is put back as the fall that has been read would have it.
        for _ in 0..5 {
            let Some(guess) = secs else { break };
            let from = knee.saturating_sub(span);
            let level = (from..knee).map(above).sum::<f64>() / span as f64;
            let half = 10f64.powf(-3.0 * span as f64 * self.step / guess);
            let rest = level * half * guess / (6.0 * std::f64::consts::LN_10);
            let mut left = rest / self.step;
            let mut to_come: Vec<f64> = (0..knee)
                .rev()
                .map(|i| {
                    left += above(i);
                    left
                })
                .collect();
            to_come.reverse();
            // From the first moment that what follows falls in a
            // straight line, or the one it is straightest from: close
            // by, a room's first echoes stand over the rest of it, and
            // a large one is still gathering for a while.
            let mut read: Option<(f64, f64)> = None;
            for over in OVER_DB {
                if read.is_some_and(|(_, off)| off < BENT_DB) {
                    break;
                }
                for late in STARTS_S {
                    let from = ((late / self.step) as usize).max(if late > 0.0 {
                        start * span
                    } else {
                        0
                    });
                    if from >= knee || db(to_come[0]) - db(to_come[from]) > GONE_DB {
                        break;
                    }
                    let Some(found) = self.slope(&to_come, from, rest / self.step, over) else {
                        continue;
                    };
                    if read.is_none_or(|(_, off)| found.1 < 0.8 * off) {
                        read = Some(found);
                    }
                    if found.1 < STRAIGHT_ENOUGH_DB {
                        break;
                    }
                }
            }
            let read = read
                .filter(|(_, off)| *off < STRAIGHT_DB)
                .map(|(secs, _)| secs);
            secs = read;
        }
        Fall { secs, energy }
    }
}

// Where the points go: of the pitches that were read, those that leave a
// line from each to the next, in how fast it falls, nearest to all.
fn drawn(read: &[(f64, f64)], count: usize) -> Vec<(f64, f64)> {
    let count = count.clamp(1, crate::reverb::MOST).min(read.len());
    let at: Vec<f64> = read.iter().map(|(hz, _)| hz.log2()).collect();
    // Evened with its neighbours, as one band alone is a chance.
    let secs: Vec<f64> = (0..read.len())
        .map(|i| {
            let near = &read[i.saturating_sub(1)..(i + 2).min(read.len())];
            let own = read[i].1.ln();
            let all: f64 = near.iter().map(|(_, secs)| secs.ln()).sum::<f64>() + own;
            (all / (near.len() + 1) as f64).exp()
        })
        .collect();
    let n = read.len();
    if count == 1 {
        let mean = secs.iter().map(|s| s.ln()).sum::<f64>() / n as f64;
        return vec![(read[n / 2].0, mean.exp())];
    }
    // How far out the pitches from `a` to `b` are on the line between.
    let cost = |a: usize, b: usize| -> f64 {
        (a..b)
            .map(|i| {
                let along = (at[i] - at[a]) / (at[b] - at[a]);
                let rate = (1.0 - along) / secs[a] + along / secs[b];
                (1.0 / rate / secs[i]).ln().powi(2)
            })
            .sum()
    };
    // Past the first and the last point the room levels off.
    let level = |all: std::ops::Range<usize>, at: usize| -> f64 {
        all.map(|i| (secs[at] / secs[i]).ln().powi(2)).sum()
    };
    // The best way to each pitch by so many points, a point at a time.
    let mut best: Vec<f64> = (0..n).map(|a| level(0..a, a)).collect();
    let mut ways = Vec::new();
    for _ in 1..count {
        let mut next = vec![f64::INFINITY; n];
        let mut from = vec![0; n];
        for b in 1..n {
            for a in (0..b).filter(|a| best[*a].is_finite()) {
                let all = best[a] + cost(a, b);
                if all < next[b] {
                    (next[b], from[b]) = (all, a);
                }
            }
        }
        ways.push(from);
        best = next;
    }
    let ends = |b: &usize| best[*b] + level(*b..n, *b);
    let mut at = (0..n)
        .min_by(|a, b| ends(a).total_cmp(&ends(b)))
        .unwrap_or(n - 1);
    let mut points = vec![at];
    for from in ways.iter().rev() {
        at = from[at];
        points.push(at);
    }
    points.reverse();
    points.into_iter().map(|i| (read[i].0, secs[i])).collect()
}

// How wide a room of ours is to be, how much of that its lows are to be
// and the pitch they are under, for its sides to have the share of it that
// was read at each pitch.
fn breadth(sided: &[Sided]) -> Room {
    let plain = Room::default();
    if sided.len() < LEAST_READ {
        return plain;
    }
    // Half of all there is is in the sides where the two have nothing in
    // common.
    let shared = |hz: f64, under: f64, lows: f64| {
        let over = (hz / under).powi(2);
        0.5 * ((over + lows) / (1.0 + over)).powi(2)
    };
    let nearest = |(under, lows): (f64, f64)| {
        let pairs = sided
            .iter()
            .map(|one| (shared(one.hz as f64, under, lows), one.share as f64));
        let (both, own) = pairs
            .clone()
            .fold((0.0, 0.0), |(a, b), (x, y)| (a + x * y, b + x * x));
        let much = (both / own.max(1e-12)).clamp(0.0, 1.0);
        let off: f64 = pairs.map(|(x, y)| (y - much * x).powi(2)).sum();
        let wide = much.sqrt();
        let room = Room {
            wide: if wide > WHOLE { 1.0 } else { wide } as f32,
            lows: lows as f32,
            lows_under: if lows < 1.0 {
                under as f32
            } else {
                plain.lows_under
            },
            ..plain
        };
        (off, room)
    };
    let alike = nearest((300.0, 1.0));
    let (least, most) = (LOWS_UNDER.0 as f64, LOWS_UNDER.1 as f64);
    let best = (0..)
        .map(|k| least * 2f64.powf(k as f64 / 6.0))
        .take_while(|under| *under <= most)
        .flat_map(|under| (0..20).map(move |k| (under, 0.05 * k as f64)))
        .map(nearest)
        .min_by(|a, b| a.0.total_cmp(&b.0));
    match best {
        Some(best) if best.0 < (WORTH_NARROW.0 * alike.0).min(alike.0 - WORTH_NARROW.1) => best.1,
        _ => alike.1,
    }
}

// The first moments of a room: when it begins after the first arrival,
// in seconds, and how its power is shared out after that, in dB.
const MOMENTS: [f64; 8] = [0.0, 0.01, 0.02, 0.04, 0.08, 0.16, 0.3, 0.5];
#[derive(Debug, Clone, Copy)]
struct First {
    begins: f64,
    shares: [[f64; MOMENTS.len() - 1]; PARTS],
    // How smooth it is by then: few echoes or many.
    dense: [f64; 3],
}

impl First {
    fn of(sides: &[Vec<f32>; 2], rate: f64, lead: f64) -> Option<Self> {
        let lead = (lead * rate) as usize;
        let len = sides[0].len();
        let power = |i: usize| (sides[0][i] as f64).powi(2) + (sides[1][i] as f64).powi(2);
        let short = ((0.002 * rate) as usize).max(1);
        let level: Vec<f64> = (lead..len.min(lead + (0.6 * rate) as usize))
            .step_by(short)
            .map(|i| (i..(i + short).min(len)).map(power).sum())
            .collect();
        let most = level.iter().copied().fold(0.0, f64::max);
        let begins = lead + level.iter().position(|p| *p > 0.01 * most)? * short;
        let at = |secs: f64| (begins + (secs * rate) as usize).min(len);
        // At each pitch by itself: a boomy recording's first moments would
        // otherwise be those of its lows and no others.
        let shares = PARTS_HZ.map(|hz| {
            let mut sums = [0.0; MOMENTS.len() - 1];
            for side in sides {
                let mut band = Svf::new(rate as f32);
                band.set(hz, PARTS_Q);
                let mut i = lead;
                for (sum, until) in sums.iter_mut().zip(&MOMENTS[1..]) {
                    for x in &side[i.min(at(*until))..at(*until)] {
                        let out = band.next(*x).band as f64;
                        if i >= begins {
                            *sum += out * out;
                        }
                        i += 1;
                    }
                }
            }
            let whole: f64 = sums.iter().sum();
            sums.map(|some| db(some / whole.max(1e-30) + 1e-4))
        });
        let dense = [0.0, 0.03, 0.06].map(|from| {
            let some = &sides[0][at(from)..at(from + 0.03)];
            let spread = (some.iter().map(|x| (*x as f64).powi(2)).sum::<f64>()
                / some.len().max(1) as f64)
                .sqrt();
            let out = some.iter().filter(|x| (x.abs() as f64) > spread).count();
            out as f64 / some.len().max(1) as f64 / 0.3173
        });
        Some(Self {
            begins: begins as f64 / rate,
            shares,
            dense,
        })
    }

    fn off(&self, other: &Self) -> f64 {
        let (ours, theirs) = (self.shares.iter(), other.shares.iter());
        let shares = ours.flatten().zip(theirs.flatten());
        let shares: f64 = shares.map(|(a, b)| (a - b).powi(2)).sum();
        let dense = self.dense.iter().zip(&other.dense);
        let dense: f64 = dense.map(|(a, b)| (a - b).powi(2)).sum();
        shares / (PARTS * self.shares[0].len()) as f64 + 20.0 * dense
    }
}

// How much later than the highest of `ACROSS_HZ` each of them comes, in
// milliseconds.
fn across(heard: &Heard) -> [f64; ACROSS_HZ.len()] {
    let at = ACROSS_HZ.map(|hz| {
        let Band { power, step } = heard.band(hz);
        let some = &power[..power.len().min((ACROSS_S / step) as usize)];
        let most = some.iter().copied().fold(0.0, f64::max);
        let come = some.iter().position(|p| *p >= COME * most);
        1000.0 * step * come.unwrap_or(0) as f64
    });
    at.map(|ms| ms - at[at.len() - 1])
}

// Whether they come highest first, as they do across steel.
fn is_in_order(across: &[f64]) -> bool {
    let mut least = f64::MAX;
    // The lowest rings into itself, and may come sooner than it should.
    across[1..].iter().all(|ms| {
        least = least.min(*ms);
        ms - least <= OUT_OF_ORDER_MS
    })
}

// `room` made of steel instead, with when it begins, if that is a good
// deal nearer to what was recorded: by its first moments, and by when
// each pitch comes.
fn steel(theirs: &Heard, first: &First, room: &Room, rate: f32) -> Option<(Room, f64)> {
    let want = across(theirs);
    if want[1] < OUT_OF_ORDER_MS {
        return None;
    }
    let worth = match is_in_order(&want) {
        true => WORTH_STEEL,
        false => WORTH_ANY_ORDER,
    };
    let off = |room: &Room| {
        let ring = rung(room, rate, 0.75);
        let begins = First::of(&ring, rate as f64, 0.0)?;
        let got = across(&Heard::of([&ring[0], &ring[1]], rate as f64, false)?);
        let late = got.iter().zip(&want).map(|(a, b)| (a - b).powi(2));
        let late = late.sum::<f64>() / want.len() as f64;
        Some((first.off(&begins) + late, begins.begins))
    };
    // With walls of its own a room can be made to begin as nearly anything
    // does, steel among it. So a plate is held to what the room comes to
    // without them, and has to be a quarter nearer than the room with them.
    let clean = off(room)?.0;
    let bare = match room.shape {
        Some(_) => {
            off(&Room {
                shape: None,
                ..*room
            })?
            .0
        }
        None => clean,
    };
    let plates = PLATES.iter().filter_map(|size| {
        let plate = Room {
            style: Style::Plate,
            size: *size as f32,
            distance: 1.0,
            shape: None,
            ..*room
        };
        let (off, begins) = off(&plate)?;
        Some((off, plate, begins))
    });
    let (least, plate, begins) = plates.min_by(|a, b| a.0.total_cmp(&b.0))?;
    (least < worth * bare && least < WORTH_STEEL_OVER_WALLS * clean).then_some((plate, begins))
}

// What our own room gives back for a click.
fn rung(room: &Room, rate: f32, secs: f32) -> [Vec<f32>; 2] {
    let mut reverb = Reverb::new(rate);
    reverb.set(room);
    reverb.reset();
    let (left, right) = (0..(rate * secs) as usize)
        .map(|i| {
            let click = if i == 0 { 1.0 } else { 0.0 };
            reverb.next(click, click)
        })
        .unzip();
    [left, right]
}

// The room with these points, set to ring for them.
fn with(room: &Room, points: &[(f64, f64)]) -> Room {
    let points: Vec<Point> = points
        .iter()
        .map(|(hz, secs)| {
            let secs = secs.clamp(SECONDS.0, SECONDS.1);
            Point::at(*hz as f32, secs as f32)
        })
        .collect();
    Room {
        decay: Decay::of(&points),
        ..*room
    }
}

// How far the times a room really gives are from those that were read.
fn times_out(room: &Room, rate: f32, read: &[(f64, f64)]) -> f64 {
    let mut reverb = Reverb::new(rate);
    reverb.set(room);
    let off = read.iter().map(|(hz, secs)| {
        let got = reverb.time_at(*hz as f32) as f64;
        (got / secs.clamp(SECONDS.0, SECONDS.1)).ln().abs()
    });
    off.sum::<f64>() / read.len() as f64
}

/// A room that rings like `sound`, an impulse response as its left and
/// right (the same twice for one side alone) at `rate`, its decay drawn
/// with up to `points`.
pub fn likeness(sound: [&[f32]; 2], rate: f32, points: usize) -> Result<Likeness, Unlike> {
    likeness_while(sound, rate, points, || true)
}

/// The same, for as long as `wanted` says so: it is asked every few
/// hundredths of a second.
pub fn likeness_while(
    sound: [&[f32]; 2],
    rate: f32,
    points: usize,
    wanted: impl Fn() -> bool,
) -> Result<Likeness, Unlike> {
    let sane = sound[0].len() == sound[1].len()
        && (RATES.0..=RATES.1).contains(&rate)
        && sound.iter().all(|side| side.iter().all(|x| x.is_finite()));
    if !sane {
        return Err(Unlike::Nothing);
    }
    let theirs = Heard::of(sound, rate as f64, true).ok_or(Unlike::Nothing)?;
    let falls = theirs.falls(&wanted).ok_or(Unlike::Stopped)?;
    let read: Vec<(f64, f64)> = falls
        .iter()
        .filter_map(|(hz, fall)| Some((*hz, fall.secs?)))
        .collect();
    if read.len() < LEAST_READ {
        return Err(Unlike::NotARoom);
    }
    let first = First::of(&theirs.sides, rate as f64, ARRIVAL_S).ok_or(Unlike::NotARoom)?;
    let asked = drawn(&read, points);
    let mut sided = Vec::new();
    for hz in pitches(rate as f64) {
        if !wanted() {
            return Err(Unlike::Stopped);
        }
        let share = theirs.sided(hz).map(|share| Sided {
            hz: hz as f32,
            share: share as f32,
        });
        sided.extend(share);
    }
    let plain = with(&breadth(&sided), &asked);

    // A room that rings for two seconds is about ours at its own size,
    // and one that rings for less is smaller. It counts for little where
    // the first moments say otherwise.
    let middle = read
        .iter()
        .filter(|(hz, _)| (250.0..=2000.0).contains(hz))
        .map(|(_, secs)| secs.ln());
    let n = middle.clone().count().max(1) as f64;
    let usual = (0.5 * (middle.sum::<f64>() / n).exp())
        .sqrt()
        .clamp(SIZE.0 as f64, SIZE.1 as f64);
    // A long ring in a very small room of ours has few pitches to be
    // made of, however near its first moments are.
    let least = (0.5 * usual).max(SIZE.0 as f64);

    // Every size with every distance, and then closer round the best.
    let sized = |size: f64, distance: f64| Room {
        size: size.clamp(least, SIZE.1 as f64) as f32,
        distance: distance.clamp(0.0, 1.0) as f32,
        ..plain
    };
    let try_one = |room: Room| {
        if !wanted() {
            return None;
        }
        let ours = First::of(&rung(&room, rate, 0.75), rate as f64, 0.0)?;
        let out = times_out(&room, rate, &read);
        let unlikely = (room.size as f64 / usual).log2().powi(2);
        // A room that begins too soon can be made to wait, and one that
        // begins too late cannot be hurried.
        let late = (100.0 * (ours.begins - first.begins)).max(0.0).powi(2);
        let off = first.off(&ours) + 200.0 * out * out + UNUSUAL * unlikely + late;
        Some((off, room, ours.begins))
    };
    let better = |a: Option<(f64, Room, f64)>, b: Option<(f64, Room, f64)>| match (a, b) {
        (Some(a), Some(b)) => Some(if b.0 < a.0 { b } else { a }),
        (a, b) => a.or(b),
    };
    let mut best = None;
    for k in 0..7 {
        for far in [0.25, 0.5, 0.75, 1.0] {
            best = better(best, try_one(sized(0.25 * 2f64.powf(k as f64 / 2.0), far)));
        }
    }
    for (wide, far) in [(1.19, 0.125), (1.09, 0.06), (1.045, 0.03)] {
        let (size, distance) = match &best {
            Some((_, room, _)) => (room.size as f64, room.distance as f64),
            None => break,
        };
        for (size, distance) in [
            (size * wide, distance),
            (size / wide, distance),
            (size, distance + far),
            (size, distance - far),
        ] {
            best = better(best, try_one(sized(size, distance)));
        }
    }
    if !wanted() {
        return Err(Unlike::Stopped);
    }
    let best = best.ok_or(Unlike::NotARoom)?;
    // Our room takes a while to begin, and a real one's walls answer at
    // once: a plan is taken where it brings the whole nearer.
    let mut distances = vec![best.1.distance, 1.0];
    distances.dedup();
    let mut walled = None;
    for shape in Shape::ALL {
        let mut this = None;
        for walls in WALLS {
            for distance in &distances {
                this = better(
                    this,
                    try_one(Room {
                        shape: Some(shape),
                        walls,
                        distance: *distance,
                        ..best.1
                    }),
                );
            }
        }
        // The size was chosen for a room with no plan, and where its walls
        // are says more of it than how it gathers: a plan that is right at
        // another size is no better here than one that is wrong.
        if let Some((_, room, _)) = this {
            for by in SIZES_TOO {
                let size = (room.size * by).clamp(least as f32, SIZE.1);
                this = better(this, try_one(Room { size, ..room }));
            }
        }
        walled = better(walled, this);
    }
    // And it may be a little more or less, as its walls may be than what
    // was tried.
    for (wide, loud, far) in [(1.09, 1.36, 0.18), (1.045, 1.18, 0.09), (1.02, 1.08, 0.04)] {
        let Some((_, room, _)) = walled else { break };
        for size in [room.size * wide, room.size / wide] {
            let size = size.clamp(least as f32, SIZE.1);
            walled = better(walled, try_one(Room { size, ..room }));
        }
        let Some((_, room, _)) = walled else { break };
        for walls in [room.walls * loud, room.walls / loud] {
            let walls = walls.clamp(WALLS_ARE.0, WALLS_ARE.1);
            walled = better(walled, try_one(Room { walls, ..room }));
        }
        let Some((_, room, _)) = walled else { break };
        for distance in [room.distance + far, room.distance - far] {
            let distance = distance.clamp(0.0, 1.0);
            walled = better(walled, try_one(Room { distance, ..room }));
        }
    }
    // With its walls a room's size is nearer, and its echoes are walls.
    let size = walled.as_ref().unwrap_or(&best).1.size;
    let (_, room, begins) = match walled {
        Some(walled) if walled.0 < best.0 - WORTH_WALLS => walled,
        _ => best,
    };
    if !wanted() {
        return Err(Unlike::Stopped);
    }
    let (mut room, begins) = steel(&theirs, &first, &room, rate).unwrap_or((room, begins));

    // Listen to ours as the recording was listened to, and mend what is
    // out by what it came to.
    let longest = asked.iter().fold(0.0f64, |most, (_, secs)| most.max(*secs));
    let secs = (0.8 * longest).clamp(0.6, LONGEST_S as f64) as f32;
    let mut points = asked.clone();
    let mut found = None;
    for turn in 0..3 {
        let heard = rung(&room, rate, secs);
        let ours = Heard::of([&heard[0], &heard[1]], rate as f64, false).ok_or(Unlike::Nothing)?;
        let ours = ours.falls(&wanted).ok_or(Unlike::Stopped)?;
        let both = falls
            .iter()
            .zip(&ours)
            .filter_map(|((hz, a), (_, b))| Some((*hz, (a.secs? / b.secs?).ln())));
        let both: Vec<(f64, f64)> = both.collect();
        let out = both.iter().map(|(_, off)| off.abs()).sum::<f64>() / both.len().max(1) as f64;
        if found.as_ref().is_none_or(|(least, _, _)| out < *least) {
            found = Some((out, room, ours));
        }
        if turn == 2 || out < 0.01 {
            break;
        }
        mend(&mut points, &both);
        room = with(&room, &points);
    }
    let (out, room, ours) = found.ok_or(Unlike::NotARoom)?;
    let loudest = |falls: &[(f64, Fall)]| falls.iter().fold(0.0, |most, (_, f)| f.energy.max(most));
    let (most, ours_most) = (loudest(&falls), loudest(&ours));
    let loud = falls.iter().zip(&ours).map(|((hz, a), (_, b))| Loud {
        hz: *hz as f32,
        // A band's energy is over its width, which grows with its pitch.
        theirs: db(a.energy / most).max(-120.0) as f32,
        ours: db(b.energy / ours_most).max(-120.0) as f32,
    });
    let apart_ms = 1000.0 * (first.begins - begins);
    let base = Room {
        distance: 1.0,
        size: size.min(LARGEST),
        ..best.1
    };
    let echoed = echoed(&theirs, &falls, &asked, &base, &wanted)?;
    Ok(Likeness {
        room,
        predelay_ms: apart_ms.clamp(0.0, PREDELAY_MS as f64) as f32,
        late_ms: (-apart_ms).max(0.0) as f32,
        rung: falls
            .iter()
            .map(|(hz, fall)| Rung {
                hz: *hz as f32,
                secs: fall.secs.map(|secs| secs as f32),
            })
            .collect(),
        sided,
        loud: loud.collect(),
        out: out as f32,
        echoed,
    })
}

// Where the room that follows a recording's echoes is held to be as loud
// as it was there: from here, in seconds after the first arrival, over
// this share of the time the pitch takes to fall 60 dB.
const FOLLOWS_S: f64 = 0.15;
const FOLLOWS_FOR: f64 = 0.35;
// How finely the gathering of a room is followed, in seconds, and over
// how many of those either side ours is evened and theirs, whose echoes
// have gaps between them.
const GATHER_S: f64 = 0.002;
const GATHER_OVER: (usize, usize) = (3, 10);
// The pitches it is followed at.
const GATHER_HZ: (f64, f64) = (200.0, 8000.0);
// The echoes are let go of once less than this share of them is left,
// and whatever is left is gone over this long at the very end.
const LET_GO: f64 = 0.02;
const AT_THE_END_S: f64 = 0.03;
// Times this near on average are not tried a third time.
const AS_NEAR: f64 = 0.06;
// The largest our room is to follow echoes: larger, and it is still
// gathering when the last of them has to go.
const LARGEST: f32 = 1.2;

// How much of a pitch there is where the room is to follow, over the
// noise that the last of it is taken for.
fn follows(band: &Band, secs: f64, until: f64) -> f64 {
    let n = band.power.len();
    let last = &band.power[n - (n / 10).max(1)..];
    let noise = last.iter().sum::<f64>() / last.len() as f64;
    let at = |secs: f64| ((secs / band.step) as usize).min(n);
    let some = &band.power[at(FOLLOWS_S)..at(until.min(FOLLOWS_S + FOLLOWS_FOR * secs))];
    let whole: f64 = some.iter().map(|p| p - noise).sum();
    whole.max(0.0) * band.step
}

// How loud a room is moment by moment against the fall it settles to,
// taken back to its start: about one from when it has. Its pitches
// together, each evened.
fn settling(heard: &Heard, times: &[(f64, f64)]) -> Vec<f64> {
    let moments = (ECHOES_LONGEST_S as f64 / GATHER_S) as usize;
    let mut sum = vec![0.0; moments];
    let mut count = 0.0;
    let end = heard.len as f64 / heard.rate;
    for (hz, secs) in times {
        if !(GATHER_HZ.0..=GATHER_HZ.1).contains(hz) {
            continue;
        }
        let band = heard.band(*hz);
        let falls = 6.0 * std::f64::consts::LN_10 / secs;
        let until = end.min(FOLLOWS_S + FOLLOWS_FOR * secs);
        let whole = ((-falls * FOLLOWS_S).exp() - (-falls * until).exp()) / falls;
        let first = follows(&band, *secs, end) / whole;
        if first <= 0.0 {
            continue;
        }
        count += 1.0;
        for (k, sum) in sum.iter_mut().enumerate() {
            let at = k as f64 * GATHER_S;
            let i = ((at / band.step) as usize).min(band.power.len() - 1);
            *sum += band.power[i] / first * (falls * at).exp();
        }
    }
    sum.iter().map(|sum| sum / f64::max(count, 1.0)).collect()
}

// `of` evened over `many` moments either side.
fn evened(of: &[f64], many: usize) -> Vec<f64> {
    (0..of.len())
        .map(|k| {
            let near = &of[k.saturating_sub(many)..(k + many + 1).min(of.len())];
            near.iter().sum::<f64>() / near.len() as f64
        })
        .collect()
}

// How much of theirs ours stands for by each moment, 0 to 1 and never
// less than a moment before. As much as ours has gathered, and where
// theirs is louder yet than the fall it settles to, less.
fn gathered(ours: &[f64], theirs: &[f64]) -> Vec<f64> {
    let mut most = 0.0f64;
    evened(ours, GATHER_OVER.0)
        .iter()
        .zip(evened(theirs, GATHER_OVER.1))
        .map(|(ours, theirs)| {
            most = most.max((ours / theirs.max(1.0)).min(1.0));
            most
        })
        .collect()
}

// The first of `theirs` as it is kept: `gain` times as loud, without the
// sound itself, and with as much of its power let go of as our room has
// gathered by then.
fn cut(theirs: &Heard, gathered: &[f64], gain: f64) -> [Vec<f32>; 2] {
    let ends = gathered
        .iter()
        .position(|g| 1.0 - g < LET_GO)
        .unwrap_or(gathered.len()) as f64
        * GATHER_S;
    let last = ends.min(theirs.len as f64 / theirs.rate);
    let eased = |along: f64| {
        let along = along.clamp(0.0, 1.0);
        along * along * (3.0 - 2.0 * along)
    };
    let kept = |secs: f64| {
        let at = secs / GATHER_S;
        let k = (at as usize).min(gathered.len() - 1);
        let next = gathered[(k + 1).min(gathered.len() - 1)];
        let gathered = gathered[k] + (next - gathered[k]) * (at - k as f64).min(1.0);
        let begun = eased(secs / ARRIVAL_S - 0.5);
        begun * (1.0 - gathered).max(0.0).sqrt() * eased((last - secs) / AT_THE_END_S)
    };
    let between = Between::new(theirs.rate / ECHOES_RATE as f64);
    let many = ((last * ECHOES_RATE as f64) as usize).max(2);
    theirs.sides.each_ref().map(|side| {
        let short: Vec<f32> = side
            .iter()
            .take(((last + 0.01) * theirs.rate) as usize + 64)
            .enumerate()
            .map(|(i, x)| (*x as f64 * gain * kept(i as f64 / theirs.rate)) as f32)
            .collect();
        (0..many).map(|n| between.at(&short, n)).collect()
    })
}

// What a room of ours gives back for a click with these first echoes.
fn rung_after(room: &Room, echoes: &FirstEchoes, rate: f32, secs: f32) -> [Vec<f32>; 2] {
    let mut reverb = Reverb::new(rate).with_echoes();
    reverb.set(room);
    reverb.set_echoes(Some(echoes));
    reverb.reset();
    let (left, right) = (0..(rate * secs) as usize)
        .map(|i| {
            let click = if i == 0 { 1.0 } else { 0.0 };
            reverb.next(click, click)
        })
        .unzip();
    [left, right]
}

// The recording's own first echoes, and `base` made to follow them: as
// loud at every pitch as what followed them there, and ringing as long.
fn echoed(
    theirs: &Heard,
    falls: &[(f64, Fall)],
    asked: &[(f64, f64)],
    base: &Room,
    wanted: &impl Fn() -> bool,
) -> Result<Echoed, Unlike> {
    let rate = theirs.rate as f32;
    let times: Vec<(f64, f64)> = falls
        .iter()
        .filter_map(|(hz, fall)| Some((*hz, fall.secs?)))
        .collect();
    let longest = times.iter().fold(0.0f64, |most, (_, secs)| most.max(*secs));
    let secs = (0.8 * longest).clamp(0.6, LONGEST_S as f64);
    let end = secs.min(0.9 * theirs.len as f64 / theirs.rate);
    let loud: Vec<f64> = times
        .iter()
        .map(|(hz, secs)| follows(&theirs.band(*hz), *secs, end))
        .collect();
    let their_settling = settling(theirs, &times);
    let mut points = asked.to_vec();
    let mut tone = [0.0f32; TONES];
    let mut found: Option<Echoed> = None;
    for turn in 0..3 {
        if !wanted() {
            return Err(Unlike::Stopped);
        }
        let room = with(base, &points);
        // Our room by itself, with the tone it has so far.
        let hear = |tone: &[f32; TONES]| {
            let silent = FirstEchoes::new([vec![0.0; 2], vec![0.0; 2]], *tone)?;
            let [left, right] = rung_after(&room, &silent, rate, secs as f32);
            Heard::from([&left, &right], 0, theirs.rate, false)
        };
        let ours = hear(&tone).ok_or(Unlike::NotARoom)?;
        // How much louder theirs is at each pitch where ours follows.
        let louder: Vec<(f64, f64)> = times
            .iter()
            .zip(&loud)
            .filter(|(_, loud)| **loud > 0.0)
            .map(|((hz, secs), loud)| (*hz, db(*loud) - db(follows(&ours.band(*hz), *secs, end))))
            .collect();
        let near = |hz: f64| {
            // Those within half an octave, or the nearest there is.
            let away = |at: f64| (at / hz).log2().abs();
            let least = louder
                .iter()
                .map(|(at, _)| away(*at))
                .fold(f64::MAX, f64::min);
            let some = louder.iter().filter(|(at, _)| away(*at) <= least.max(0.4));
            let (sum, n) = some.fold((0.0, 0.0), |(sum, n), (_, db)| (sum + db, n + 1.0));
            sum / f64::max(n, 1.0)
        };
        let off: [f64; TONES] = std::array::from_fn(|k| near(tone_hz(k) as f64));
        // Down where a small room has few pitches of its own, one alone
        // is a chance.
        let off: [f64; TONES] = std::array::from_fn(|k| match k {
            0..3 => 0.5 * off[k] + 0.25 * (off[k.max(1) - 1] + off[k + 1]),
            _ => off[k],
        });
        // Ours is as loud as it ever is, and the echoes are what is
        // turned up or down to go with it.
        let middle = off[2..7].iter().sum::<f64>() / 5.0;
        for (tone, off) in tone.iter_mut().zip(off) {
            *tone += (off - middle) as f32;
        }
        let gain = 10f64.powf(-middle / 20.0);
        let gathered = gathered(&settling(&ours, &times), &their_settling);
        let sides = cut(theirs, &gathered, gain);
        let echoes = FirstEchoes::new(sides, tone).ok_or(Unlike::NotARoom)?;
        let [left, right] = rung_after(&room, &echoes, rate, secs as f32);
        let both = Heard::from([&left, &right], 0, theirs.rate, false).ok_or(Unlike::NotARoom)?;
        let both = both.falls(wanted).ok_or(Unlike::Stopped)?;
        let apart: Vec<(f64, f64)> = falls
            .iter()
            .zip(&both)
            .filter_map(|((hz, a), (_, b))| Some((*hz, (a.secs? / b.secs?).ln())))
            .collect();
        let out = apart.iter().map(|(_, off)| off.abs()).sum::<f64>() / apart.len().max(1) as f64;
        // The first is by a tone that has not been listened to yet.
        if turn == 1 || found.as_ref().is_none_or(|found| out < found.out as f64) {
            found = Some(Echoed {
                echoes,
                room,
                out: out as f32,
            });
        }
        if turn == 1 && out < AS_NEAR {
            break;
        }
        mend(&mut points, &apart);
    }
    found.ok_or(Unlike::NotARoom)
}

// Each point's time put right by how far out the pitches within half an
// octave of it came.
fn mend(points: &mut [(f64, f64)], apart: &[(f64, f64)]) {
    for (hz, secs) in points {
        let near = apart.iter().filter(|(at, _)| (at / *hz).log2().abs() < 0.5);
        let (sum, n) = near.fold((0.0, 0.0), |(sum, n), (_, off)| (sum + off, n + 1.0));
        *secs *= (sum / f64::max(n, 1.0)).clamp(-0.5, 0.5).exp();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const RATE: f32 = 48_000.0;

    // Numbers that look like chance and are the same every time.
    struct Chance(u64);

    impl Chance {
        fn next(&mut self) -> f64 {
            self.0 ^= self.0 << 13;
            self.0 ^= self.0 >> 7;
            self.0 ^= self.0 << 17;
            (self.0 >> 11) as f64 / (1u64 << 53) as f64
        }

        fn noise(&mut self) -> f64 {
            let (a, b) = (self.next().max(1e-12), self.next());
            (-2.0 * a.ln()).sqrt() * (std::f64::consts::TAU * b).cos()
        }
    }

    // A room that is not one of ours: noise in ten bands an octave wide,
    // each falling at its own pace from `times` (63 Hz and up, by
    // octaves), a click before it and `under` dB of noise beneath.
    fn made(times: &[f64; 9], secs: f64, gap_ms: f64, under: f64, rate: f32) -> [Vec<f32>; 2] {
        let mut chance = Chance(0x1234_5678_9abc_def1);
        let len = (secs * rate as f64) as usize;
        let gap = (gap_ms * 0.001 * rate as f64) as usize;
        [0, 1].map(|_| {
            let mut out = vec![0.0f64; len];
            let size = len.next_power_of_two();
            let plan = Fft::new(size);
            let mut re: Vec<f64> = (0..size).map(|_| chance.noise()).collect();
            let mut im = vec![0.0f64; size];
            plan.run(&mut re, &mut im, false);
            for (k, t60) in times.iter().enumerate() {
                let hz = 63.0 * 2f64.powi(k as i32);
                let (mut br, mut bi) = (vec![0.0f64; size], vec![0.0f64; size]);
                for i in 1..size / 2 {
                    let away = (i as f64 * rate as f64 / size as f64 / hz).log2();
                    // Each fades into the next, and the ends hold.
                    let away = match k {
                        0 => away.max(0.0),
                        8 => away.min(0.0),
                        _ => away,
                    };
                    if away.abs() < 1.0 {
                        let much = (0.5 * std::f64::consts::PI * away).cos();
                        (br[i], bi[i]) = (re[i] * much, im[i] * much);
                    }
                }
                plan.run(&mut br, &mut bi, true);
                for i in 0..len - gap {
                    let fall = 10f64.powf(-3.0 * i as f64 / rate as f64 / t60);
                    out[i + gap] += 0.05 * 2.0 * br[i] / size as f64 * fall;
                }
            }
            out[0] += 1.0;
            let under = 10f64.powf(under / 20.0);
            out.iter()
                .map(|x| (x + under * chance.noise()) as f32)
                .collect()
        })
    }

    const HALL: [f64; 9] = [2.8, 2.5, 2.3, 2.1, 2.0, 1.8, 1.4, 1.0, 0.7];
    const SMALL: [f64; 9] = [0.6, 0.5, 0.45, 0.4, 0.4, 0.38, 0.35, 0.3, 0.25];
    const CELLAR: [f64; 9] = [1.2, 2.4, 3.0, 2.0, 1.2, 0.9, 0.7, 0.5, 0.4];

    // A box of a room, worked out from where each of its echoes seems to
    // come from, wall behind wall: real echoes that thicken as a room's
    // do, and none of ours. `keeps` is what a wall gives back in ten
    // bands from 63 Hz up. Two ears a hand's breadth apart.
    fn boxed(size: [f64; 3], keeps: [f64; 9], secs: f64) -> [Vec<f32>; 2] {
        let rate = RATE as f64;
        let len = (secs * rate) as usize;
        let from = [0.31, 0.42, 0.37].map(|x: f64| x);
        let ear = |k: usize| [0.68 + 0.1 / size[0] * (k as f64 - 0.5), 0.61, 0.45];
        let far = 343.0 * secs;
        let fft = len.next_power_of_two();
        let plan = Fft::new(fft);
        [0, 1].map(|side| {
            let mut bands = vec![vec![0.0f64; fft]; 9];
            let ear = ear(side);
            // One way along each length: how far, and off how many walls.
            let along: [Vec<(f64, i32)>; 3] = std::array::from_fn(|d| {
                let most = (far / size[d] / 2.0) as i32 + 1;
                (-most..=most)
                    .flat_map(|n| {
                        [1.0, -1.0].map(|way| {
                            let x = 2.0 * n as f64 * size[d] + way * from[d] * size[d];
                            let walls = if way > 0.0 {
                                2 * n.abs()
                            } else {
                                (2 * n - 1).abs()
                            };
                            (x - ear[d] * size[d], walls)
                        })
                    })
                    .collect()
            });
            for (x, a) in &along[0] {
                for (y, b) in &along[1] {
                    let flat = x * x + y * y;
                    if flat > far * far {
                        continue;
                    }
                    for (z, c) in &along[2] {
                        let away = (flat + z * z).sqrt();
                        let at = away / 343.0 * rate;
                        let i = at as usize;
                        if i + 1 >= len {
                            continue;
                        }
                        let part = at - i as f64;
                        for (band, keeps) in bands.iter_mut().zip(keeps) {
                            let gain = keeps.powi(a + b + c) / away;
                            band[i] += gain * (1.0 - part);
                            band[i + 1] += gain * part;
                        }
                    }
                }
            }
            let mut out = vec![0.0f32; len];
            for (k, mut re) in bands.into_iter().enumerate() {
                let hz = 63.0 * 2f64.powi(k as i32);
                let mut im = vec![0.0; fft];
                plan.run(&mut re, &mut im, false);
                for i in 0..fft {
                    let bin = i.min(fft - i) as f64;
                    let away = (bin.max(0.1) * rate / fft as f64 / hz).log2();
                    let away = match k {
                        0 => away.max(0.0),
                        8 => away.min(0.0),
                        _ => away,
                    };
                    let much = (0.5 * std::f64::consts::PI * away.clamp(-1.0, 1.0))
                        .cos()
                        .powi(2);
                    (re[i], im[i]) = (re[i] * much, im[i] * much);
                }
                plan.run(&mut re, &mut im, true);
                for (out, x) in out.iter_mut().zip(re) {
                    *out += (x / fft as f64) as f32;
                }
            }
            out
        })
    }

    const STONE: [f64; 9] = [0.97, 0.97, 0.965, 0.96, 0.955, 0.95, 0.94, 0.91, 0.86];
    const OFFICE: [f64; 9] = [0.9, 0.88, 0.86, 0.85, 0.84, 0.83, 0.81, 0.78, 0.7];

    // How far one is from the other in how loud it is, moment by moment
    // and octave by octave, in dB: over the first `secs`.
    fn unlike(theirs: &Heard, ours: &Heard, secs: f64) -> (f64, Vec<f64>) {
        let edges: Vec<f64> = (0..)
            .map(|k| 0.005 + 0.015 * k as f64)
            .take_while(|t| *t < secs)
            .collect();
        let levels = |heard: &Heard| -> Vec<Vec<f64>> {
            [125.0, 250.0, 500.0, 1000.0, 2000.0, 4000.0, 8000.0]
                .iter()
                .map(|hz| {
                    let band = heard.band(*hz);
                    let at = |t: f64| ((t / band.step) as usize).min(band.power.len());
                    edges
                        .windows(2)
                        .map(|two| {
                            db(band.power[at(two[0])..at(two[1])].iter().sum::<f64>() * band.step)
                        })
                        .collect()
                })
                .collect()
        };
        let (a, b) = (levels(theirs), levels(ours));
        // As loud as each other in each octave all in all: that is for
        // an equaliser and the Mix to say.
        let apart: Vec<Vec<f64>> = a
            .iter()
            .zip(&b)
            .map(|(a, b)| {
                let apart = a.iter().zip(b).map(|(a, b)| a - b);
                let mean = apart.clone().sum::<f64>() / a.len() as f64;
                apart.map(|x| x - mean).collect()
            })
            .collect();
        let all = apart.iter().flatten();
        let off = (all.clone().map(|x| x * x).sum::<f64>() / all.count() as f64).sqrt();
        let by_moment = (0..edges.len() - 1)
            .map(|k| apart.iter().map(|octave| octave[k]).sum::<f64>() / apart.len() as f64)
            .collect();
        (off, by_moment)
    }

    #[test]
    fn a_rooms_own_echoes_bring_it_nearer_than_settings_alone() {
        // Moment by moment for the first four tenths of a second.
        // Settings alone were 18 dB out in the stone room and 7 in the
        // office before walls were tried as quiet as a real room's are, and
        // 3.9 in the stone room before ours scattered: each time the echoes
        // have had less to make up.
        for (name, sound, most, by, alone_most) in [
            ("stone", boxed([9.3, 6.1, 3.7], STONE, 1.2), 2.9, 0.85, 4.4),
            (
                "office",
                boxed([5.2, 4.1, 2.6], OFFICE, 0.6),
                3.7,
                0.95,
                4.4,
            ),
        ] {
            let like = likened(&sound).unwrap();
            let from = arrival(&[&sound[0], &sound[1]]).unwrap();
            let heard = |[l, r]: &[Vec<f32>; 2], from, skip| {
                Heard::from([l, r], from, RATE as f64, skip).unwrap()
            };
            let theirs = heard(&sound, from, true);
            let Echoed { echoes, room, out } = &like.echoed;
            let ours = heard(&rung_after(room, echoes, RATE, 1.0), 0, false);
            let (alone, _) = unlike(&theirs, &heard(&settled(&like), 0, false), 0.4);
            let (off, moments) = unlike(&theirs, &ours, 0.4);
            println!("{name}: {off:.2} from {alone:.2}");
            assert!(off < most && off < by * alone, "{name}: {off} from {alone}");
            assert!(alone < alone_most, "{name}: {alone} by settings alone");
            // No dip and no bump where the one gives way to the other.
            let furthest = moments.iter().fold(0.0f64, |a, x| a.max(x.abs()));
            assert!(furthest < 4.5, "{name}: {moments:.1?}");
            assert!(*out < 0.13, "{name}: times {out} out");
        }
    }

    #[test]
    fn the_first_echoes_are_the_recordings_own_and_the_sound_itself_is_not() {
        let sound = boxed([9.3, 6.1, 3.7], STONE, 1.2);
        let echoes = likened(&sound).unwrap().echoed.echoes;
        let from = arrival(&[&sound[0], &sound[1]]).unwrap();
        for (kept, side) in echoes.sides().iter().zip(&sound) {
            let theirs = &side[from..];
            assert!(kept[..60].iter().all(|x| x.abs() < 1e-6));
            // Over the first hundredths, before ours has begun, it is
            // theirs at one loudness and nothing else.
            let some = 200..960;
            let (mut both, mut own) = (0.0f64, 0.0f64);
            for i in some.clone() {
                both += (kept[i] * theirs[i]) as f64;
                own += (theirs[i] as f64).powi(2);
            }
            let gain = both / own;
            let off = some.map(|i| (kept[i] as f64 - gain * theirs[i] as f64).powi(2));
            assert!(off.sum::<f64>() < 0.001 * gain * gain * own, "{gain}");
            // And it ends in nothing.
            assert!(
                kept.iter()
                    .rev()
                    .take(20)
                    .all(|x| x.abs() < 1e-3 * gain as f32)
            );
        }
        assert_ne!(echoes.sides()[0], echoes.sides()[1]);
    }

    #[test]
    fn the_echoes_are_the_same_whatever_rate_they_were_recorded_at() {
        let rung = made(&SMALL, 0.8, 12.0, -90.0, RATE);
        let echoes = |rate: f32| {
            let step = (RATE / rate) as f64;
            let between = Between::new(step);
            let sound = rung.each_ref().map(|side| {
                (0..(0.8 * rate) as usize)
                    .map(|n| between.at(side, n) / step.min(1.0) as f32)
                    .collect::<Vec<f32>>()
            });
            let like = likeness([&sound[0], &sound[1]], rate, 5).unwrap();
            like.echoed.echoes
        };
        let want = echoes(RATE);
        for rate in [44_100.0, 96_000.0] {
            let got = echoes(rate);
            // By their loudness in the first thirty milliseconds.
            let level = |echoes: &FirstEchoes| {
                let some = &echoes.sides()[0][200..1440];
                10.0 * some.iter().map(|x| x * x).sum::<f32>().log10()
            };
            assert!((level(&got) - level(&want)).abs() < 1.5, "{rate}");
        }
    }

    #[test]
    #[ignore = "says how near each way comes"]
    fn how_near_the_echoes_bring_it() {
        type Made = fn() -> [Vec<f32>; 2];
        let rooms: [(&str, Made); 5] = [
            ("stone", || boxed([9.3, 6.1, 3.7], STONE, 1.6)),
            ("office", || boxed([5.2, 4.1, 2.6], OFFICE, 0.6)),
            ("chapel", || boxed([19.0, 11.0, 8.0], STONE, 2.5)),
            ("made hall", || made(&HALL, 4.0, 12.0, -80.0, RATE)),
            ("made small", || made(&SMALL, 1.2, 5.0, -80.0, RATE)),
        ];
        std::thread::scope(|scope| {
            for (name, room) in rooms {
                scope.spawn(move || how_near(name, &room()));
            }
        });
    }

    fn how_near(name: &str, sound: &[Vec<f32>; 2]) {
        let at = std::time::Instant::now();
        let like = likened(sound).unwrap();
        let took = at.elapsed();
        let from = arrival(&[&sound[0], &sound[1]]).unwrap();
        let theirs = Heard::from([&sound[0], &sound[1]], from, RATE as f64, true).unwrap();
        let hear = |[l, r]: [Vec<f32>; 2]| Heard::from([&l, &r], 0, RATE as f64, false).unwrap();
        let ours = hear(rung_after(
            &like.echoed.room,
            &like.echoed.echoes,
            RATE,
            1.0,
        ));
        let (a, _) = unlike(&theirs, &hear(settled(&like)), 0.4);
        let (b, by) = unlike(&theirs, &ours, 0.4);
        println!(
            "{name}: settings {a:.1} dB off, times {:.3}; echoes {b:.1} dB, times {:.3}; {:.0} ms of them, size {:.2}, tone {:.1?}, {took:?}\n   {by:.1?}",
            like.out,
            like.echoed.out,
            like.echoed.echoes.sides()[0].len() as f32 / 48.0,
            like.echoed.room.size,
            like.echoed.echoes.tone(),
        );
    }

    // What the settings alone give back, for a second.
    fn settled(like: &Likeness) -> [Vec<f32>; 2] {
        let mut reverb = Reverb::new(RATE);
        reverb.set(&like.room);
        reverb.set_predelay(like.predelay_ms);
        reverb.reset();
        let (left, right) = (0..RATE as usize)
            .map(|i| {
                let click = if i == 0 { 1.0 } else { 0.0 };
                reverb.next(click, click)
            })
            .unzip();
        [left, right]
    }

    fn time_near(times: &[f64; 9], hz: f64) -> f64 {
        let at = (hz / 63.0).log2().clamp(0.0, 8.0);
        let k = (at as usize).min(7);
        let along = at - k as f64;
        times[k].powf(1.0 - along) * times[k + 1].powf(along)
    }

    fn likened(sound: &[Vec<f32>; 2]) -> Result<Likeness, Unlike> {
        likeness([&sound[0], &sound[1]], RATE, 5)
    }

    #[test]
    fn how_long_a_recorded_room_rings_is_read_at_every_pitch() {
        // With as much noise under it as a quiet recording has and as a
        // poor one has.
        for (name, times, secs) in [
            ("hall", HALL, 4.0),
            ("small", SMALL, 1.2),
            ("cellar", CELLAR, 4.0),
        ] {
            for under in [-120.0, -80.0, -60.0] {
                let sound = made(&times, secs, 12.0, under, RATE);
                let heard = Heard::of([&sound[0], &sound[1]], RATE as f64, true).unwrap();
                let (mut off, mut unread) = (Vec::new(), 0);
                for (hz, fall) in heard
                    .falls(&|| true)
                    .unwrap()
                    .iter()
                    .filter(|(hz, _)| *hz > 100.0)
                {
                    let Some(got) = fall.secs else {
                        unread += 1;
                        continue;
                    };
                    // Each octave of this room fades into the next, so
                    // a pitch has the times of those beside it as well.
                    let near = |away: f64| time_near(&times, hz * 2f64.powf(away));
                    let (a, b) = (near(-1.0 / 3.0), near(1.0 / 3.0));
                    let want = got.clamp(a.min(b), a.max(b));
                    off.push((got / near(0.0)).ln().abs());
                    // One ring of a narrow band is a few dozen chances
                    // and no more: how near its slope can be read.
                    // Over a poor recording's noise there is a third of
                    // the fall to read it from.
                    let less = if under > -70.0 { 3f64.sqrt() } else { 1.0 };
                    let chance = less / (0.5 * hz * want).sqrt();
                    assert!(
                        (got / want).ln().abs() < 0.12 + chance,
                        "{name}, {under} dB, {hz:.0} Hz: {got:.2} s for {want:.2}"
                    );
                }
                // A pitch that sinks at once into a poor recording's
                // noise is said to be unread, and not guessed at.
                let most = if under > -70.0 { 3 } else { 0 };
                assert!(unread <= most, "{name}, {under} dB: {unread} unread");
                let mean = off.iter().sum::<f64>() / off.len() as f64;
                // The cellar's times are two to one an octave apart, so
                // its own are less sure.
                let sure = under < -70.0 && name != "cellar";
                let most = if sure { 0.07 } else { 0.1 };
                assert!(mean < most, "{name}, {under} dB: {mean:.3} out on average");
            }
        }
    }

    #[test]
    fn what_dies_away_behind_a_room_is_not_taken_for_the_room() {
        // Real recordings have it: rumble that settles, or a hiss that
        // fades. It is as straight a fall as any, and a long one, some
        // 30 dB under the room all in all.
        let (short, long) = ([0.3; 9], [5.0; 9]);
        let low = [5.0, 5.0, 0.3, 0.3, 0.3, 0.3, 0.3, 0.3, 0.3];
        for (name, times, behind, under) in [
            ("a small room", short, long, 44.0),
            ("one nearer to it", short, long, 40.0),
            ("a rumble alone", short, low, 40.0),
        ] {
            let mut sound = made(&times, 4.0, 5.0, -120.0, RATE);
            let more = made(&behind, 4.0, 5.0, -120.0, RATE);
            let by = 10f32.powf(-under / 20.0);
            for (x, y) in sound.iter_mut().flatten().zip(more.iter().flatten()) {
                *x += by * y;
            }
            let theirs = Heard::of([&sound[0], &sound[1]], RATE as f64, true).unwrap();
            let falls = theirs.falls(&|| true).unwrap();
            let read = falls.iter().filter_map(|(hz, fall)| Some((hz, fall.secs?)));
            assert!(read.clone().count() > 20, "{name}: {falls:?}");
            for (hz, secs) in read {
                assert!((0.2..0.7).contains(&secs), "{name}: {secs} s at {hz}");
            }
        }
    }

    #[test]
    fn our_room_is_set_to_ring_for_as_long_as_theirs() {
        for (name, times, secs) in [
            ("hall", HALL, 4.0),
            ("small", SMALL, 1.2),
            ("cellar", CELLAR, 4.0),
        ] {
            let like = likened(&made(&times, secs, 12.0, -80.0, RATE)).unwrap();
            assert!(like.out < 0.08, "{name}: {:.3} out", like.out);
            // A long ring in our very smallest room has few pitches to
            // be made of: a hall is not put in one.
            let least = if name == "hall" { 0.5 } else { 0.25 };
            assert!(like.room.size >= least, "{name}: {}", like.room.size);
            // It begins about when theirs does: 12 ms after the sound.
            assert!(like.late_ms < 6.0, "{name}: {} ms late", like.late_ms);
            // And by the room's own account of itself, not this file's.
            let mut reverb = Reverb::new(RATE);
            reverb.set(&like.room);
            for hz in [125.0, 250.0, 500.0, 1000.0, 2000.0, 4000.0, 8000.0] {
                let (got, want) = (reverb.time_at(hz) as f64, time_near(&times, hz as f64));
                assert!(
                    (got / want).ln().abs() < 0.25,
                    "{name}, {hz} Hz: {got:.2} s for {want:.2}"
                );
            }
        }
    }

    #[test]
    fn a_room_of_our_own_is_found_again() {
        for (size, distance, predelay) in [
            (0.5, 1.0, 0.0),
            (1.0, 1.0, 40.0),
            (1.0, 0.5, 0.0),
            (1.6, 0.75, 20.0),
        ] {
            let room = Room {
                size,
                distance,
                ..Room::default()
            };
            let late = (predelay * 0.001 * RATE) as usize;
            let sound = rung(&room, RATE, 3.0).map(|side| {
                let mut all = vec![0.0; late];
                all.extend(side);
                all[0] = 1.0;
                all
            });
            let like = likened(&sound).unwrap();
            let what = format!("{size} {distance} {predelay}: {like:?}");
            assert!((like.room.size / size).ln().abs() < 0.2, "size, {what}");
            assert!(
                (like.room.distance - distance).abs() < 0.15,
                "distance, {what}"
            );
            assert!(
                (like.predelay_ms - predelay).abs() < 6.0,
                "predelay, {what}"
            );
            assert!(like.out < 0.05, "times, {what}");
            assert_eq!(like.room.shape, None, "walls, {what}");
        }
    }

    // `sound` as it is after `far` metres of steel half a millimetre
    // thick: each pitch as late as a wave of it takes.
    fn after_steel(sound: &[Vec<f32>; 2], far: f64) -> [Vec<f32>; 2] {
        let size = (sound[0].len() + 48_000).next_power_of_two();
        let plan = Fft::new(size);
        sound.each_ref().map(|side| {
            let mut re: Vec<f64> = side.iter().map(|x| *x as f64).collect();
            re.resize(size, 0.0);
            let mut im = vec![0.0; size];
            plan.run(&mut re, &mut im, false);
            for k in 0..size {
                let up = k.min(size - k) as f64;
                let turn =
                    far * (std::f64::consts::TAU * up * RATE as f64 / size as f64 / 0.764).sqrt();
                let turn = if k > size / 2 { turn } else { -turn };
                let (a, b) = (re[k], im[k]);
                (re[k], im[k]) = (
                    a * turn.cos() - b * turn.sin(),
                    a * turn.sin() + b * turn.cos(),
                );
            }
            plan.run(&mut re, &mut im, true);
            re[..side.len()]
                .iter()
                .map(|x| (*x / size as f64) as f32)
                .collect()
        })
    }

    #[test]
    fn what_has_been_across_steel_is_taken_for_a_plate_and_nothing_else_is() {
        let bare = made(&HALL, 3.0, 0.0, -90.0, RATE);
        for (name, sound, want) in [
            ("bare", bare.clone(), Style::Clean),
            // As far as holds 250 Hz back 8 ms, which an EMT 140 does.
            ("across steel", after_steel(&bare, 1.2), Style::Plate),
            ("a box", boxed([5.0, 7.0, 3.0], [0.9; 9], 1.5), Style::Clean),
        ] {
            let like = likened(&sound).unwrap();
            assert_eq!(like.room.style, want, "{name}: {:?}", like.room);
            assert!(like.out < 0.08, "{name}: {}", like.out);
        }
        // And a plate of our own, at any size.
        for size in [0.35, 0.7] {
            let room = Room {
                style: Style::Plate,
                size,
                distance: 1.0,
                ..Room::default()
            };
            let like = likened(&rung(&room, RATE, 3.0)).unwrap();
            assert_eq!(like.room.style, Style::Plate, "{size}: {:?}", like.room);
            assert_eq!(like.room.shape, None);
        }
    }

    #[test]
    fn a_room_as_narrow_as_one_of_ours_is_found_to_be() {
        for (wide, lows, lows_under) in [
            (1.0, 1.0, 300.0),
            (1.0, 0.0, 250.0),
            (1.0, 0.0, 900.0),
            (1.0, 0.4, 900.0),
            (0.6, 1.0, 300.0),
        ] {
            let room = Room {
                wide,
                lows,
                lows_under,
                ..Room::default()
            };
            let [l, r] = rung(&room, RATE, 3.0);
            let like = likeness([&l, &r], RATE, 5).unwrap().room;
            let off = (like.wide - wide).abs();
            assert!(off < 0.12, "{wide}: {}", like.wide);
            let off = (like.lows - lows).abs();
            assert!(off < 0.21, "{lows} of {wide}: {}", like.lows);
            let off = (like.lows_under / lows_under).log2().abs();
            assert!(off < 0.6, "{lows_under}: {}", like.lows_under);
        }
    }

    #[test]
    fn how_wide_a_recording_is_goes_by_its_two_sides_and_not_by_how_loud_they_are() {
        // Two sides with nothing in common, and then one side twice.
        let sides = made(&HALL, 3.0, 4.0, -90.0, RATE);
        let like = likeness([&sides[0], &sides[1]], RATE, 5).unwrap();
        assert_eq!((like.room.wide, like.room.lows), (1.0, 1.0));
        for Sided { hz, share } in &like.sided {
            assert!((share - 0.5).abs() < 0.2, "{share} at {hz} Hz");
        }
        let like = likeness([&sides[0], &sides[0]], RATE, 5).unwrap();
        assert!(like.room.wide < 0.01, "{}", like.room.wide);
        assert_eq!(like.echoed.room.wide, like.room.wide);
    }

    #[test]
    fn two_ears_near_each_other_hear_a_room_narrow_in_its_lows_and_so_is_ours() {
        let sides = boxed([9.0, 7.0, 3.4], STONE, 1.6);
        let like = likeness([&sides[0], &sides[1]], RATE, 5).unwrap();
        let Room {
            lows,
            lows_under: under,
            ..
        } = like.room;
        assert!(lows < 0.3, "{lows}");
        assert!((200.0..=2000.0).contains(&under), "under {under} Hz");
        let heard = rung(&like.room, RATE, 1.6);
        let ours = Heard::of([&heard[0], &heard[1]], RATE as f64, false).unwrap();
        for one in like.sided.iter().filter(|one| one.hz < 0.35 * under) {
            let ours = ours.sided(one.hz as f64).unwrap();
            assert!(ours < 0.12 && one.share < 0.2, "{one:?}, ours {ours}");
        }
    }

    #[test]
    fn a_room_with_walls_of_our_own_is_found_at_its_own_size() {
        // By the plan alone every one of these came out at the size a room
        // that rings as long usually has, a sixth out, and with each plan
        // tried at that size alone some were twice or half as large.
        let mut out = 0.0;
        for (shape, size) in [Shape::Box, Shape::Long, Shape::Fan]
            .into_iter()
            .flat_map(|shape| [(shape, 0.6f32), (shape, 0.85)])
        {
            let room = Room {
                size,
                shape: Some(shape),
                walls: 0.5,
                decay: [1.2; 5].into(),
                ..Room::default()
            };
            let mut sound = rung(&room, RATE, 2.0);
            sound.iter_mut().for_each(|side| side[0] = 1.0);
            let like = likened(&sound).unwrap();
            println!("{shape:?} at {size}: {:.2}", like.room.size);
            assert!(like.room.shape.is_some(), "{shape:?} at {size}: {like:?}");
            out += (like.room.size / size).ln().abs() / 6.0;
        }
        assert!(out < 0.06, "{out}");
    }

    // A room of ours with walls, as a recording of it would be.
    fn walled(walls: f32) -> [Vec<f32>; 2] {
        let room = Room {
            size: 0.6,
            distance: 1.0,
            shape: Some(Shape::Long),
            walls,
            ..with(
                &Room::default(),
                &[(125.0, 1.6), (1000.0, 1.2), (8000.0, 0.6)],
            )
        };
        let mut sound = rung(&room, RATE, 2.0);
        sound.iter_mut().for_each(|side| side[0] = 1.0);
        sound
    }

    #[test]
    fn a_boomy_recording_of_a_room_is_the_same_room() {
        let plain = walled(0.25);
        // Everything under about 250 Hz 18 dB up, as a close wall or a big
        // loudspeaker has it.
        let boomy = plain.clone().map(|side| {
            let (mut low, ease) = (0.0, 1.0 - (-std::f32::consts::TAU * 250.0 / RATE).exp());
            side.iter()
                .map(|x| {
                    low += ease * (x - low);
                    x + 7.0 * low
                })
                .collect::<Vec<f32>>()
        });
        let [a, b] = [&plain, &boomy].map(|sound| {
            let first = First::of(sound, RATE as f64, ARRIVAL_S).unwrap();
            first.shares.into_iter().flatten().collect::<Vec<f64>>()
        });
        let apart = a.iter().zip(&b).map(|(a, b)| (a - b).powi(2)).sum::<f64>();
        let apart = (apart / a.len() as f64).sqrt();
        println!("first moments {apart:.2} dB apart");
        assert!(apart < 1.0, "first moments {apart} dB apart");
        let (plain, boomy) = (likened(&plain).unwrap().room, likened(&boomy).unwrap().room);
        assert!(plain.shape.is_some() && boomy.shape.is_some());
        for (what, a, b) in [
            ("size", plain.size, boomy.size),
            ("walls", plain.walls, boomy.walls),
        ] {
            println!("{what}: {a:.3} and {b:.3}");
            assert!((a / b).ln().abs() < 0.15, "{what}: {a} and {b}");
        }
    }

    #[test]
    fn walls_that_are_hardly_heard_are_found_and_are_no_louder_than_they_were() {
        for walls in [0.1f32, 0.2] {
            let got = likened(&walled(walls)).unwrap().room;
            println!("walls {walls}: {got:?}");
            assert!(got.shape.is_some(), "{walls}: {got:?}");
            assert!((got.walls / walls).ln().abs() < 0.4, "{walls}: {got:?}");
        }
    }

    #[test]
    fn a_later_room_is_later_and_no_other_way_unlike() {
        let [near, far] =
            [60.0, 110.0].map(|gap| likened(&made(&HALL, 4.0, gap, -90.0, RATE)).unwrap());
        let later = far.predelay_ms - near.predelay_ms;
        assert!((45.0..=55.0).contains(&later), "{later}: {near:?} {far:?}");
        assert!((far.room.size / near.room.size).ln().abs() < 0.35);
    }

    #[test]
    fn how_loud_each_pitch_is_comes_with_it() {
        // The same room with its top turned down is that much down there.
        let sound = made(&HALL, 4.0, 12.0, -100.0, RATE);
        let dull = sound.each_ref().map(|side| {
            let mut low = 0.0;
            let turn = crate::pole(1000.0 / (std::f32::consts::TAU * 2000.0), RATE);
            side.iter()
                .map(|x| {
                    low += (1.0 - turn) * (x - low);
                    low
                })
                .collect::<Vec<f32>>()
        });
        let [plain, dull] = [&sound, &dull].map(|sound| likened(sound).unwrap());
        let apart = |hz: f32| {
            let at = |like: &Likeness| {
                let near = |a: &&Loud, b: &&Loud| (a.hz - hz).abs().total_cmp(&(b.hz - hz).abs());
                like.loud.iter().min_by(near).unwrap().theirs
            };
            at(&dull) - at(&plain)
        };
        let tilt = apart(8000.0) - apart(250.0);
        assert!((-14.0..=-10.0).contains(&tilt), "{tilt}");
        assert!(
            dull.loud
                .iter()
                .all(|l| l.ours.is_finite() && l.theirs.is_finite())
        );
    }

    #[test]
    fn what_is_no_room_is_not_taken_for_one() {
        let len = (3.0 * RATE) as usize;
        let mut chance = Chance(99);
        let hiss: Vec<f32> = (0..len).map(|_| 0.1 * chance.noise() as f32).collect();
        // A sweep up in three seconds, as one is recorded before it is
        // made into an impulse response.
        let sweep: Vec<f32> = (0..len)
            .map(|i| {
                let along = i as f64 / len as f64;
                let turns = 20.0 * 3.0 / 1000f64.ln() * (1000f64.powf(along) - 1.0);
                (std::f64::consts::TAU * turns).sin() as f32
            })
            .collect();
        // Eight beats, each dying away.
        let beat: Vec<f32> = (0..len)
            .map(|i| {
                let since = (i % (len / 8)) as f64 / RATE as f64;
                (chance.noise() * 10f64.powf(-3.0 * since / 0.3)) as f32
            })
            .collect();
        for (what, sound) in [("hiss", &hiss), ("a sweep", &sweep), ("beats", &beat)] {
            assert_eq!(
                likeness([sound, sound], RATE, 5),
                Err(Unlike::NotARoom),
                "{what}"
            );
        }
        let nothing = vec![0.0; len];
        let broken = vec![f32::NAN; len];
        for (what, sound, rate) in [
            ("silence", &nothing[..], RATE),
            ("nothing", &[], RATE),
            ("a click alone", &[1.0, 0.0, 0.0], RATE),
            ("not numbers", &broken[..], RATE),
            ("too low a rate", &hiss[..], 8_000.0),
        ] {
            assert_eq!(
                likeness([sound, sound], rate, 5),
                Err(Unlike::Nothing),
                "{what}"
            );
        }
    }

    #[test]
    fn told_to_stop_it_stops_wherever_it_was() {
        let sound = made(&SMALL, 1.2, 12.0, -80.0, RATE);
        // Before a pitch is read, among the rooms tried, and at the last.
        let asked = std::cell::Cell::new(0);
        let whole = likeness_while([&sound[0], &sound[1]], RATE, 5, || {
            asked.set(asked.get() + 1);
            true
        });
        assert!(whole.is_ok());
        let all = asked.get();
        for at in [0, 20, 60, all / 2, all - 1] {
            asked.set(0);
            let stopped = likeness_while([&sound[0], &sound[1]], RATE, 5, || {
                asked.set(asked.get() + 1);
                asked.get() <= at
            });
            assert_eq!(stopped, Err(Unlike::Stopped), "at {at} of {all}");
            assert!(asked.get() <= at + 80, "at {at}: asked {}", asked.get());
        }
    }

    #[test]
    fn at_another_rate_it_is_the_same_room() {
        for rate in [44_100.0, 96_000.0] {
            let sound = made(&HALL, 4.0, 12.0, -90.0, rate);
            let like = likeness([&sound[0], &sound[1]], rate, 5).unwrap();
            assert!(like.out < 0.08, "{rate}: {}", like.out);
        }
    }

    #[test]
    #[ignore = "says how long it takes"]
    fn how_long_it_takes() {
        for (times, secs) in [(SMALL, 1.2), (HALL, 4.0), (HALL, 12.0)] {
            let sound = made(&times, secs, 12.0, -80.0, RATE);
            let at = std::time::Instant::now();
            let like = likened(&sound).unwrap();
            println!("{secs} s: {:?}, {:.3} out", at.elapsed(), like.out);
            let Room {
                size,
                distance,
                shape,
                walls,
                ..
            } = like.room;
            println!(
                "size {size} distance {distance} predelay {} late {} {shape:?} {walls}",
                like.predelay_ms, like.late_ms
            );
        }
    }

    #[test]
    fn a_line_is_drawn_with_as_many_points_as_asked() {
        let read: Vec<(f64, f64)> = pitches(48_000.0)
            .into_iter()
            .map(|hz| (hz, time_near(&CELLAR, hz)))
            .collect();
        let mut last = f64::INFINITY;
        for count in [1, 2, 3, 5, 10] {
            let points = drawn(&read, count);
            assert_eq!(points.len(), count);
            assert!(points.windows(2).all(|two| two[0].0 < two[1].0));
            let out = times_out(&with(&Room::default(), &points), RATE, &read);
            assert!(out <= last + 0.02, "{count}: {out} after {last}");
            last = out;
        }
        assert!(last < 0.05, "{last}");
    }
}
