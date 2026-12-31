//! Bands that turn only what stands out: a frame at a time, each pitch
//! in the band goes by its own level and not by the band's as a whole, so
//! a ringing note is turned down and what lies either side of it is left.
//! `Eq` runs a band whose level is followed as one gain over its whole
//! curve; one with `EqDynamic::stands` it leaves as it was set, and gives
//! to this, which comes after it.
//!
//! It is made on `TwoLengths`: long frames under a border, where notes
//! stand close together, and short ones over it, where things are quick.
//! That is what makes it late, and only while a plugin has such a band.

use super::finds::{Finds, NOWHERE};
use super::{EQ_GAIN, EqBand, MOST_EQ_BANDS, Place, analog_db};
use crate::{Frames, Length, Spectra, TwoLengths};

// The two lengths, in ms, and where they part, in Hz: at 48 kHz a bin is
// 12 Hz wide under it and 47 over, a third of a semitone and as much at
// the border.
const LENGTHS_MS: (f32, f32) = (85.0, 21.0);

/// How finely the bands that go by what stands out take the sound apart.
/// Finer, and notes nearer one another are told apart, later and more
/// slowly.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum EqResolution {
    /// Half as long: for hits, and for less latency.
    Quick,
    #[default]
    Even,
    /// Twice as long: for notes that stand close, and hold.
    Fine,
}

impl EqResolution {
    /// From a setting's place in `kit::EQ_RESOLUTIONS`.
    pub fn of(which: usize) -> Self {
        [Self::Quick, Self::Even, Self::Fine][which.min(2)]
    }

    fn lengths_ms(self) -> (f32, f32) {
        let times = match self {
            Self::Quick => 0.5,
            Self::Even => 1.0,
            Self::Fine => 2.0,
        };
        (times * LENGTHS_MS.0, times * LENGTHS_MS.1)
    }
}
const BORDER: f32 = 1000.0;
// How far either side of a pitch is what it stands out from, as a ratio:
// half an octave.
const ROUND: f64 = std::f64::consts::SQRT_2;
// How many dB over that a pitch has to be before any of it is taken, and
// where it counts as standing out whole. Noise in one frame has peaks as
// much as ten dB over its middle, and a note stands twenty and more.
const STANDS: (f64, f64) = (10.0, 16.0);
// How many bins the top of a steady tone is wide, in the window the
// frames have: what is turned is turned that far either side.
const TOP: usize = 2;
// Where a band would turn a pitch by less than this at most, in dB, it is
// not looked at.
const LEAST_DB: f32 = 0.05;
// And the least that what is round it is, in bins.
const LEAST_ROUND: usize = 8;
const SILENT: f64 = 1e-14;
// A pitch with less of the sound than this in a length is left to the
// other.
const LEAST_SHARE: f64 = 0.02;
// From a natural logarithm of a power to dB, and three times one.
const IN_DB: f64 = 10.0 / std::f64::consts::LN_10;
const THREE_DB: f64 = 4.771_212_547;

// What the sound as a whole is read over, in ms.
const WHOLE_MS: f64 = 100.0;

// What a band asks for, once it does: how it was set, and its place in
// each lane's columns.
#[derive(Debug, Clone, Copy)]
struct Asks {
    band: EqBand,
    on: bool,
    // How much of its columns is worked out for the band as it is now,
    // and whether it has moved again since that was begun.
    done: usize,
    again: bool,
    // For one that finds its own threshold: where that is.
    finds: Finds,
}

impl Asks {
    // 1 for one that goes by the key.
    fn keyed(&self) -> usize {
        self.band.dynamic.is_some_and(|set| set.keyed) as usize
    }

    fn found(&self) -> bool {
        self.on && self.band.dynamic.is_some_and(|set| set.finds)
    }
}

// How many pitches of a moved band are worked out for each sample: the
// whole of one in some 7 ms, and nothing any buffer notices.
const A_SAMPLE: usize = 2;

// What a band has in it when it has nothing, in dB, and what is taken
// for that.
const NOTHING: f32 = f32::NEG_INFINITY;
const HEARD_LEAST: f32 = -100.0;

// How far up a line of 3 dB an octave a pitch is, in dB.
fn up_the_line(hz: f64) -> f32 {
    (3.0 * hz.max(1.0).log2()) as f32
}

// The key, taken apart as the sound is and beside it: its frames end where
// the sound's do and are of the same moment, so a band that goes by it
// turns the sound as the key sounds. Whole in both lengths, since only its
// levels are read. Nothing is worked out while no band asks.
struct Overheard {
    // It waits as long as the sound does to get to each length.
    ring: [Vec<f32>; 2],
    at: usize,
    waits: [usize; 2],
    lanes: [Frames; 2],
    on: bool,
}

impl Overheard {
    fn new(two: &TwoLengths) -> Self {
        let waits = [Length::Long, Length::Short].map(|length| two.waits(length));
        let size = (waits[0].max(waits[1]) + 1).next_power_of_two();
        Self {
            ring: std::array::from_fn(|_| vec![0.0; size]),
            at: 0,
            waits,
            lanes: [Length::Long, Length::Short]
                .map(|length| Frames::listening_to_two(two.frames(length).size())),
            on: false,
        }
    }

    fn reset(&mut self) {
        self.ring.iter_mut().for_each(|ring| ring.fill(0.0));
        self.lanes.iter_mut().for_each(Frames::reset);
        self.at = 0;
    }

    #[inline]
    fn next(&mut self, key: (f32, f32), on: bool, mut heard: impl FnMut(usize, Spectra)) {
        let mask = self.ring[0].len() - 1;
        (self.ring[0][self.at], self.ring[1][self.at]) = key;
        for (n, frames) in self.lanes.iter_mut().enumerate() {
            let from = (self.at + self.ring[0].len() - self.waits[n]) & mask;
            let (left, right) = (self.ring[0][from], self.ring[1][from]);
            frames.listen_to_two(left, right, on, |spectra| heard(n, spectra));
        }
        self.at = (self.at + 1) & mask;
    }
}

// One length of frame, and what each band has done in it.
struct Lane {
    // The bins that are this lane's to look at, from the bottom.
    bins: usize,
    // How many Hz from one to the next.
    wide: f64,
    // For each, the first and one past the last of what is round it.
    round: Vec<(usize, usize)>,
    // What makes the power in three bins come to a tone's own, in dB, with what
    // the parting of the two lengths took from it put back.
    scale: Vec<f64>,
    // The same for the key, which was not parted, and the lowest and one
    // past the highest bin that the sound has anything in here.
    whole: Vec<f64>,
    has: (usize, usize),
    // The key's spectra, left and then right, for the frame in hand.
    key: [Vec<f64>; 4],
    // From one frame to the next, in ms.
    step_ms: f64,
    // How far each band has turned each bin, 0 to 1, and by how many dB
    // it turns it there at most. A band after another.
    depth: Vec<f32>,
    range: Vec<f32>,
    // How much of a turn is left one bin further from what stands out, by
    // band: from the bin under each to it, or back.
    falls: Vec<f32>,
    // How far each bin is up a line of 3 dB an octave.
    lean: Vec<f32>,
    // The most any bin is turned now, by band, in dB.
    moved: [f32; MOST_EQ_BANDS],
    // The loudest pitch each band has in it, in dB as its threshold is.
    heard: [f32; MOST_EQ_BANDS],
    power: Vec<f64>,
    // The same as levels, summed from the bottom: how loud it is round a
    // bin is two of them. Levels and not powers, so that another note near
    // by is a few bins among many and does not hide this one.
    sums: Vec<f64>,
    // How loud each bin is, in dB, and how far it stands out, 0 to 1: the
    // same for every band on a part, so worked out once for each part.
    level: Vec<f32>,
    out: Vec<f32>,
    // What each bin asks for, what it is to be turned by with those near
    // it that ask, and where in the columns each band does anything at all.
    wants: Vec<f32>,
    turned: Vec<f32>,
    spread: Vec<f32>,
    reach: [(usize, usize); MOST_EQ_BANDS],
    // What each part of the sound is turned by, in dB, bin by bin.
    turns: [Vec<f32>; 5],
    // The band whose doing alone is heard, and what it turns each bin by of
    // that.
    alone: Option<usize>,
    does: Vec<f32>,
}

const PLACES: [Place; 5] = [
    Place::Stereo,
    Place::Left,
    Place::Right,
    Place::Mid,
    Place::Side,
];

impl Lane {
    fn new(rate: f64, two: &TwoLengths, length: Length) -> Self {
        let size = two.frames(length).size();
        let wide = rate / size as f64;
        // Past an octave over the border there is nothing in the long.
        let bins = match length {
            Length::Long => ((2.0 * BORDER as f64 / wide) as usize).min(size / 2 + 1),
            Length::Short => size / 2 + 1,
        };
        let round = (0..bins)
            .map(|k| {
                let far = |to: f64| (k as f64 * to).round() as usize;
                let from = far(1.0 / ROUND).min(k.saturating_sub(LEAST_ROUND));
                (from, far(ROUND).max(k + LEAST_ROUND).min(bins - 1) + 1)
            })
            .collect();
        let shares: Vec<f64> = (0..bins)
            .map(|k| two.share(length, k as f64 * wide).abs())
            .collect();
        let whole_scale = 10.0 * (8.0 / (size as f64 * size as f64)).log10();
        let scale = shares
            .iter()
            .map(|share| whole_scale - 20.0 * share.max(0.25).log10())
            .collect();
        let has = |share: &f64| *share > LEAST_SHARE;
        let has = (
            shares.iter().position(has).unwrap_or(0),
            shares.iter().rposition(has).map_or(bins, |k| k + 1),
        );
        Self {
            bins,
            wide,
            round,
            scale,
            whole: vec![whole_scale; bins],
            has,
            key: std::array::from_fn(|_| vec![0.0; bins]),
            step_ms: 1000.0 * two.frames(length).step() as f64 / rate,
            depth: vec![0.0; bins * MOST_EQ_BANDS],
            range: vec![0.0; bins * MOST_EQ_BANDS],
            falls: vec![0.0; bins * MOST_EQ_BANDS],
            lean: (0..bins).map(|k| up_the_line(k as f64 * wide)).collect(),
            moved: [0.0; MOST_EQ_BANDS],
            heard: [NOTHING; MOST_EQ_BANDS],
            power: vec![0.0; bins],
            sums: vec![0.0; bins + 1],
            level: vec![0.0; bins],
            out: vec![0.0; bins],
            wants: vec![0.0; bins],
            turned: vec![0.0; bins],
            spread: vec![0.0; bins],
            reach: [(0, 0); MOST_EQ_BANDS],
            turns: std::array::from_fn(|_| vec![0.0; bins]),
            alone: None,
            does: vec![0.0; bins],
        }
    }

    // By how much band `n` turns each pitch at the end of its range: what
    // it would do set there, less what it does as it is set.
    fn ranged(&mut self, n: usize, band: &EqBand, bins: std::ops::Range<usize>) {
        let far = band.dynamic.map_or(0.0, |d| d.range_db);
        let still = EqBand {
            dynamic: None,
            ..*band
        };
        let moved = EqBand {
            gain_db: (band.gain_db + far).clamp(-EQ_GAIN, EQ_GAIN),
            ..still
        };
        let spread = band.dynamic.map_or(0.0, |d| d.spread) as f64;
        for k in bins {
            self.falls[n * self.bins + k] = match spread > 0.0 && k > 1 {
                true => (1.0 - 1.0 / k as f64).powf(1.0 / spread) as f32,
                false => 0.0,
            };
            let hz = (k as f64 * self.wide).max(1.0);
            let by = (analog_db(&moved, hz) - analog_db(&still, hz)) as f32;
            let was = std::mem::replace(&mut self.range[n * self.bins + k], by);
            if by.abs() >= LEAST_DB || was.abs() >= LEAST_DB {
                let reach = &mut self.reach[n];
                *reach = match reach.0 == reach.1 {
                    true => (k, k + 1),
                    false => (reach.0.min(k), reach.1.max(k + 1)),
                };
            }
        }
    }

    // Where band `n` does anything, once all of it is worked out: only as
    // far as it now reaches, and nothing left behind where it was.
    fn gather(&mut self, n: usize) {
        let column = n * self.bins..(n + 1) * self.bins;
        let acts = |by: &f32| by.abs() >= LEAST_DB;
        let range = &self.range[column.clone()];
        let first = range.iter().position(acts).unwrap_or(0);
        let last = range.iter().rposition(acts).map_or(first, |k| k + 1);
        self.reach[n] = (first, last);
        let depth = &mut self.depth[column];
        depth[..first].fill(0.0);
        depth[last..].fill(0.0);
    }

    // Keeps the key's spectra until the sound's of the same moment come,
    // which is on the same sample.
    fn overhear(&mut self, spectra: Spectra) {
        let ((ar, ai), (br, bi)) = (spectra.first, spectra.second);
        for (kept, came) in self.key.iter_mut().zip([ar, ai, br, bi]) {
            kept.copy_from_slice(&came[..self.bins]);
        }
    }

    // `whole` is how loud the sound is as a whole, and then the key.
    fn change(&mut self, asks: &[Asks; MOST_EQ_BANDS], whole: [f64; 2], spectra: Spectra) {
        let ((ar, ai), (br, bi)) = (spectra.first, spectra.second);
        self.turns.iter_mut().for_each(|t| t.fill(0.0));
        self.does.fill(0.0);
        let mut used = [false; 5];
        for (p, place) in PLACES.into_iter().enumerate() {
            for (keyed, whole) in whole.into_iter().enumerate() {
                let on = |ask: &Asks| ask.on && ask.band.place == place && ask.keyed() == keyed;
                if !asks.iter().any(on) {
                    continue;
                }
                used[p] = true;
                match keyed {
                    0 => self.measure(place, (ar, ai), (br, bi)),
                    _ => self.measure_key(place),
                }
                for (n, ask) in asks.iter().enumerate().filter(|(_, ask)| on(ask)) {
                    self.band(n, p, ask, whole);
                }
            }
        }
        // What one does by itself is the sound with it less the sound
        // without it, whatever the others do to both.
        let its = self.alone.map(|n| {
            let place = asks[n].band.place;
            PLACES.iter().position(|one| *one == place).unwrap_or(0)
        });
        if let Some(its) = its {
            for k in 0..self.bins {
                let less = |less: f32| {
                    let mut by = self.turns.each_ref().map(|turns| turns[k]);
                    by[its] -= less;
                    turned(by, (ar[k], ai[k]), (br[k], bi[k]))
                };
                let (with, without) = (less(0.0), less(self.does[k]));
                (ar[k], ai[k]) = (with.0.0 - without.0.0, with.0.1 - without.0.1);
                (br[k], bi[k]) = (with.1.0 - without.1.0, with.1.1 - without.1.1);
            }
            // The rest of a length is none of what a band does.
            for rest in [ar, ai, br, bi] {
                rest[self.bins..].fill(0.0);
            }
        } else if used.contains(&true) {
            for k in 0..self.bins {
                let by = self.turns.each_ref().map(|turns| turns[k]);
                ((ar[k], ai[k]), (br[k], bi[k])) = turned(by, (ar[k], ai[k]), (br[k], bi[k]));
            }
        }
    }

    // The power at each bin of one part of the sound, and its sums.
    fn measure(&mut self, place: Place, (ar, ai): (&[f64], &[f64]), (br, bi): (&[f64], &[f64])) {
        for k in 0..self.bins {
            let of = |re: f64, im: f64| re * re + im * im;
            self.power[k] = match place {
                Place::Stereo => of(ar[k], ai[k]).max(of(br[k], bi[k])),
                Place::Left => of(ar[k], ai[k]),
                Place::Right => of(br[k], bi[k]),
                Place::Mid => 0.25 * of(ar[k] + br[k], ai[k] + bi[k]),
                Place::Side => 0.25 * of(ar[k] - br[k], ai[k] - bi[k]),
            };
            self.sums[k + 1] = self.sums[k] + self.power[k].max(SILENT).ln();
        }
        self.weigh();
    }

    // The same of the key, whole where the sound was parted: a pitch the
    // sound has nothing of in this length is not looked at.
    fn measure_key(&mut self, place: Place) {
        let key = std::mem::take(&mut self.key);
        let scale = std::mem::take(&mut self.scale);
        self.scale = std::mem::take(&mut self.whole);
        let [ar, ai, br, bi] = &key;
        self.measure(place, (ar, ai), (br, bi));
        self.whole = std::mem::replace(&mut self.scale, scale);
        self.key = key;
        let (from, to) = self.has;
        for k in (0..from).chain(to..self.bins) {
            (self.level[k], self.out[k]) = (NOTHING, 0.0);
        }
    }

    // How loud each bin is and how far it stands out, from its powers.
    fn weigh(&mut self) {
        for k in 0..self.bins {
            let near = k.saturating_sub(1)..(k + 2).min(self.bins);
            let here = self.power[near].iter().sum::<f64>().max(SILENT).ln();
            self.level[k] = (IN_DB * here + self.scale[k]) as f32;
            let (from, to) = self.round[k];
            let (low, high) = (k.saturating_sub(TOP), (k + TOP + 1).min(self.bins));
            let others = (to - from).saturating_sub(high - low).max(1);
            let sum = |from: usize, to: usize| self.sums[to] - self.sums[from];
            let round = (sum(from, to) - sum(low, high)) / others as f64;
            // Three bins of what is round it against the three here.
            let out = IN_DB * (here - round) - THREE_DB;
            self.out[k] = ((out - STANDS.0) / (STANDS.1 - STANDS.0)).clamp(0.0, 1.0) as f32;
        }
    }

    // How far band `n` is to turn each bin of what was measured, moved
    // towards at its own pace, and added to what its part is turned by.
    fn band(&mut self, n: usize, p: usize, ask: &Asks, whole: f64) {
        let band = &ask.band;
        let Some(mut set) = band.dynamic else { return };
        if set.finds {
            // It goes by what is loud, so nowhere is out of reach.
            set.threshold_db = ask.finds.at().unwrap_or(NOWHERE) as f32;
        }
        let bins = self.bins;
        let threshold = set.threshold_db as f64 + if set.relative { whole } else { 0.0 };
        // As far as its level is past the threshold, and as far as it
        // stands out. A bin either side of the band is looked at with it,
        // since the whole top of a tone goes together.
        let (first, last) = self.reach[n];
        let looked = first.saturating_sub(TOP)..(last + TOP).min(bins);
        let reach = 1.0 / set.reach_db.max(0.1);
        let threshold = threshold as f32;
        // As its threshold has it, which with a lean is as loud as it
        // would be at the band's own pitch.
        let from = up_the_line(band.hz as f64);
        let much = f32::from(set.lean);
        let heard = |(level, lean): (&f32, &f32)| level + (lean - from) * much;
        // Each of what follows goes along whole slices, which is four at a
        // time where the machine can: with every band across everything it
        // is most of what a frame costs, and a frame is one block's.
        let sound = self.level[looked.clone()]
            .iter()
            .zip(&self.lean[looked.clone()]);
        let out = &self.out[looked.clone()];
        for ((want, at), out) in self.wants[looked.clone()].iter_mut().zip(sound).zip(out) {
            *want = ((heard(at) - threshold) * reach).clamp(0.0, 1.0) * out;
        }
        let pace = |ms: f32| 1.0 - (-self.step_ms / ms.max(0.1) as f64).exp();
        let (up, down) = (pace(set.attack_ms) as f32, pace(set.release_ms) as f32);
        widest(&self.wants[looked], first, &mut self.turned[first..last]);
        // Falling away from the peak of each, once up and once down: the
        // deepest of what reaches a pitch is what it has.
        if set.spread > 0.0 && first < last {
            let falls = &self.falls[n * bins + first..n * bins + last];
            let wants = &self.wants[first..last];
            let spread = &mut self.spread[first..last];
            // The level either side of each, with nothing past the ends.
            let levels = &self.level[first..last];
            let before = if first > 0 {
                self.level[first - 1]
            } else {
                NOTHING
            };
            let after = self.level.get(last).copied().unwrap_or(NOTHING);
            let peak = |was: f32, is: f32, next: f32| is >= next && is > was;
            let ends = last - first - 1;
            for (k, by) in spread
                .iter_mut()
                .enumerate()
                .skip(1)
                .take(ends.saturating_sub(1))
            {
                let is = peak(levels[k - 1], levels[k], levels[k + 1]);
                *by = if is { wants[k] } else { 0.0 };
            }
            for k in [0, ends] {
                let was = if k > 0 { levels[k - 1] } else { before };
                let next = if k < ends { levels[k + 1] } else { after };
                let lowest = first + k == 0 && levels[k] >= next;
                let is = lowest || peak(was, levels[k], next);
                spread[k] = if is { wants[k] } else { 0.0 };
            }
            let mut held = 0.0f32;
            for (by, falls) in spread.iter_mut().zip(falls) {
                held = by.max(held * falls);
                *by = held;
            }
            let mut held = 0.0f32;
            for (by, falls) in spread.iter_mut().zip(falls).rev() {
                held = by.max(held);
                *by = held;
                held *= falls;
            }
            for (turned, spread) in self.turned[first..last].iter_mut().zip(&*spread) {
                *turned = turned.max(*spread);
            }
        }
        let depth = &mut self.depth[n * bins + first..n * bins + last];
        let range = &self.range[n * bins + first..n * bins + last];
        let (wants, turns) = (&self.turned[first..last], &mut self.turns[p][first..last]);
        for (((depth, want), range), turn) in depth.iter_mut().zip(wants).zip(range).zip(turns) {
            *depth += (want - *depth) * if want > depth { up } else { down };
            *turn += *depth * range;
        }
        if self.alone == Some(n) {
            let does = self.does[first..last].iter_mut();
            for ((does, depth), range) in does.zip(&*depth).zip(range) {
                *does = *depth * range;
            }
        }
        // The furthest either way: a shelf with a width turns some of it
        // the other way.
        let turned = || depth.iter().zip(range).map(|(depth, range)| depth * range);
        let (over, under) = (
            greatest(turned(), 0.0),
            greatest(turned().map(|db| -db), 0.0),
        );
        self.moved[n] = if under > over { -under } else { over };
        let loudest = greatest(
            self.level[first..last]
                .iter()
                .zip(&self.lean[first..last])
                .map(heard),
            NOTHING,
        );
        let against = if set.relative { whole as f32 } else { 0.0 };
        self.heard[n] = match loudest > HEARD_LEAST {
            true => loudest - against,
            false => NOTHING,
        };
    }
}

type Bin = (f64, f64);

// One bin of the left and the right, with each part of the sound turned by
// so many dB: both, the left, the right, the middle and the sides.
#[inline]
fn turned(by: [f32; 5], (ar, ai): Bin, (br, bi): Bin) -> (Bin, Bin) {
    let gain = |p: usize| match by[p] {
        0.0 => 1.0,
        db => (db as f64 * std::f64::consts::LN_10 / 20.0).exp(),
    };
    let (left, right) = (gain(0) * gain(1), gain(0) * gain(2));
    let (mid, side) = (gain(3), gain(4));
    // Half the sum and half the difference, each turned, and put together
    // again.
    let (same, cross) = (0.5 * (mid + side), 0.5 * (mid - side));
    let both = |a: f64, b: f64| {
        let (l, r) = (a * left, b * right);
        (same * l + cross * r, cross * l + same * r)
    };
    let ((ar, br), (ai, bi)) = (both(ar, br), both(ai, bi));
    ((ar, ai), (br, bi))
}

// The greatest of `all` and `least`, eight side by side: one after another
// each would wait for the last.
fn greatest(all: impl Iterator<Item = f32>, least: f32) -> f32 {
    let mut most = [least; 8];
    for (k, one) in all.enumerate() {
        let at = &mut most[k % 8];
        *at = if one > *at { one } else { *at };
    }
    most.into_iter().fold(least, f32::max)
}

// Each of `out`, the first of them `first`, as the greatest of what is
// wanted `TOP` either side of it. `wants` begins as far under it as there
// is anything, and ends as far over.
fn widest(wants: &[f32], first: usize, out: &mut [f32]) {
    let under = first.min(TOP);
    let whole = (TOP - under)..(wants.len() - under).saturating_sub(TOP).min(out.len());
    let greater = |a: f32, b: f32| if b > a { b } else { a };
    for (k, most) in out
        .iter_mut()
        .enumerate()
        .filter(|(k, _)| !whole.contains(k))
    {
        let at = k + under;
        let near = at.saturating_sub(TOP)..(at + TOP + 1).min(wants.len());
        *most = wants[near].iter().fold(0.0, |a, b| greater(a, *b));
    }
    if whole.is_empty() {
        return;
    }
    let from = &wants[whole.start + under - TOP..];
    for (most, near) in out[whole].iter_mut().zip(from.windows(2 * TOP + 1)) {
        let sides = greater(greater(near[0], near[1]), greater(near[3], near[4]));
        *most = greater(sides, near[2]);
    }
}

/// The bands of an equaliser that turn only what stands out in them, run
/// after `Eq`, which has left them as they were set.
pub struct EqStands {
    two: TwoLengths,
    long: Lane,
    short: Lane,
    key: Overheard,
    asks: Box<[Asks; MOST_EQ_BANDS]>,
    // How loud the sound is as a whole, and the key.
    whole: [f64; 2],
    quick: f64,
    // Whether any band has moved and is still being worked out.
    moving: bool,
}

impl EqStands {
    /// Allocates.
    pub fn new(rate: f32) -> Self {
        Self::at(rate, EqResolution::default())
    }

    /// At a resolution, which is what it is late by. Allocates.
    pub fn at(rate: f32, resolution: EqResolution) -> Self {
        let two = TwoLengths::new(rate, resolution.lengths_ms(), BORDER);
        Self {
            long: Lane::new(rate as f64, &two, Length::Long),
            short: Lane::new(rate as f64, &two, Length::Short),
            key: Overheard::new(&two),
            two,
            asks: Box::new(
                [Asks {
                    band: EqBand::default(),
                    on: false,
                    done: 0,
                    again: false,
                    finds: Finds::new(rate as f64),
                }; MOST_EQ_BANDS],
            ),
            whole: [0.0; 2],
            quick: 1.0 - (-1000.0 / (WHOLE_MS * rate as f64)).exp(),
            moving: false,
        }
    }

    /// How late the sound comes out, in samples, whether or not a band
    /// asks for anything.
    pub fn latency(&self) -> usize {
        self.two.delay()
    }

    pub fn reset(&mut self) {
        self.two.reset();
        self.key.reset();
        self.whole = [0.0; 2];
        for lane in [&mut self.long, &mut self.short] {
            lane.depth.fill(0.0);
            lane.moved = [0.0; MOST_EQ_BANDS];
            lane.heard = [NOTHING; MOST_EQ_BANDS];
        }
        self.asks.iter_mut().for_each(|ask| ask.finds.forget());
    }

    /// Band `index`, as it is given to `Eq`. One that does not go by what
    /// stands out is nothing here.
    pub fn set(&mut self, index: usize, band: &EqBand) {
        let Some(ask) = self.asks.get_mut(index) else {
            return;
        };
        let on = band.on && band.stands();
        if !on && !ask.on || on && ask.on && ask.band == *band {
            return;
        }
        // One moved while its last move is still being worked out is seen
        // to the end and gone over again, or a band moved every block
        // would never have its top looked at.
        let all = self.long.bins + self.short.bins;
        let midway = on && ask.on && ask.done < all;
        let came = on != ask.on;
        let mut finds = ask.finds;
        let hears = |band: &EqBand| band.dynamic.map(|set| (set.keyed, set.relative, set.finds));
        if came || hears(&ask.band) != hears(band) {
            finds.forget();
        }
        *ask = Asks {
            finds,
            band: *band,
            on,
            done: if midway { ask.done } else { 0 },
            again: midway,
        };
        self.moving = true;
        if came {
            for lane in [&mut self.long, &mut self.short] {
                let column = index * lane.bins..(index + 1) * lane.bins;
                lane.depth[column.clone()].fill(0.0);
                lane.range[column].fill(0.0);
                lane.reach[index] = (0, 0);
                lane.moved[index] = 0.0;
            }
        }
    }

    /// Every band as it is set, now and not over the next few samples:
    /// for when the sound has not begun.
    pub fn settle(&mut self) {
        while self.moving {
            self.work_out(usize::MAX);
        }
    }

    // Up to `most` pitches more of the first band that has moved.
    fn work_out(&mut self, most: usize) {
        let (long, short) = (self.long.bins, self.short.bins);
        let all = long + short;
        let waits = |ask: &Asks| ask.on && ask.done < all;
        let Some(n) = self.asks.iter().position(waits) else {
            self.moving = false;
            return;
        };
        let ask = &mut self.asks[n];
        let (from, to) = (ask.done, ask.done.saturating_add(most).min(all));
        self.long.ranged(n, &ask.band, from.min(long)..to.min(long));
        self.short
            .ranged(n, &ask.band, from.max(long) - long..to.max(long) - long);
        ask.done = to;
        if to == all {
            if std::mem::take(&mut ask.again) {
                ask.done = 0;
            } else {
                self.long.gather(n);
                self.short.gather(n);
            }
        }
    }

    /// Has only what band `index` takes from what stands out in it come out,
    /// or adds to it: the sound with it less the sound without it, whatever
    /// the others do, as `Eq::hear_how` gives of the rest. `None` for the
    /// sound itself. It begins and ends over a frame, so it can be called at
    /// any time, and for a band that is no part of this it is silence.
    pub fn hear_change(&mut self, index: Option<usize>) {
        let index = index.filter(|index| *index < MOST_EQ_BANDS);
        (self.long.alone, self.short.alone) = (index, index);
    }

    /// How far band `index` turns the pitch it turns most, in dB.
    pub fn moved_db(&self, index: usize) -> f32 {
        let of = |lane: &Lane| lane.moved.get(index).copied().unwrap_or(0.0);
        let (long, short) = (of(&self.long), of(&self.short));
        if long.abs() > short.abs() {
            long
        } else {
            short
        }
    }

    /// How loud the loudest pitch band `index` has in it is, in dB as its
    /// threshold is (`Eq::heard_db`), whether or not it stands out.
    pub fn heard_db(&self, index: usize) -> Option<f32> {
        let ask = self.asks.get(index)?;
        let heard = self.long.heard[index].max(self.short.heard[index]);
        (ask.on && heard > NOTHING).then_some(heard)
    }

    /// Where the threshold of one that finds its own is (`Eq::threshold_db`).
    pub fn threshold_db(&self, index: usize) -> Option<f32> {
        let ask = self.asks.get(index).filter(|ask| ask.found())?;
        ask.finds.at().map(|db| db as f32)
    }

    #[inline]
    pub fn next(&mut self, left: f32, right: f32) -> (f32, f32) {
        self.next_keyed(left, right, 0.0, 0.0)
    }

    /// The same with a key, the sound that bands set to `keyed` go by in
    /// place of this one.
    #[inline]
    pub fn next_keyed(
        &mut self,
        left: f32,
        right: f32,
        key_left: f32,
        key_right: f32,
    ) -> (f32, f32) {
        if self.moving {
            self.work_out(A_SAMPLE);
        }
        for (whole, (l, r)) in self
            .whole
            .iter_mut()
            .zip([(left, right), (key_left, key_right)])
        {
            let power = (l * l).max(r * r) as f64;
            *whole += (power - *whole) * self.quick;
        }
        let whole = self
            .whole
            .map(|whole| 10.0 * (2.0 * whole).max(SILENT).log10());
        let Self {
            two,
            key,
            long,
            short,
            asks,
            ..
        } = self;
        for (n, ask) in asks.iter_mut().enumerate().filter(|(_, ask)| ask.found()) {
            let heard = long.heard[n].max(short.heard[n]);
            let reach = ask.band.dynamic.map_or(1.0, |set| set.reach_db as f64);
            let heard = (heard > NOTHING).then_some(heard as f64);
            ask.finds.next(heard, reach.max(0.1), false);
        }
        let keyed = asks.iter().any(|ask| ask.on && ask.keyed() == 1);
        // What was heard when one last asked is long over.
        if keyed && !std::mem::replace(&mut key.on, keyed) {
            for lane in [&mut *long, &mut *short] {
                lane.key.iter_mut().for_each(|part| part.fill(0.0));
            }
        }
        key.on = keyed;
        key.next((key_left, key_right), keyed, |n, spectra| match n {
            0 => long.overhear(spectra),
            _ => short.overhear(spectra),
        });
        let (left, right) = two.next(left, right, &mut |length, spectra| match length {
            Length::Long => long.change(asks, whole, spectra),
            Length::Short => short.change(asks, whole, spectra),
        });
        (left as f32, right as f32)
    }
}

#[cfg(test)]
mod tests {
    use super::super::{EqDynamic, Shape};
    use super::*;

    const RATE: f32 = 48_000.0;

    // A bell over a good part of the middle, taking 12 dB from what
    // stands out in it.
    fn bell(hz: f32) -> EqBand {
        EqBand {
            on: true,
            hz,
            q: 0.7,
            dynamic: Some(EqDynamic {
                threshold_db: -50.0,
                range_db: -12.0,
                reach_db: 6.0,
                attack_ms: 5.0,
                release_ms: 100.0,
                stands: true,
                ..EqDynamic::default()
            }),
            ..EqBand::default()
        }
    }

    fn noise(n: usize) -> impl Iterator<Item = f32> {
        let mut x = 0x9e37_79b9u32;
        (0..n).map(move |_| {
            x ^= x << 13;
            x ^= x >> 17;
            x ^= x << 5;
            x as f32 / u32::MAX as f32 * 2.0 - 1.0
        })
    }

    fn tone(hz: f32, size: f32, n: usize) -> Vec<f32> {
        let turn = std::f64::consts::TAU * hz as f64 / RATE as f64;
        (0..n)
            .map(|i| size * (i as f64 * turn).sin() as f32)
            .collect()
    }

    // How loud `x` is at `hz`, over its last half.
    fn at(x: &[f32], hz: f32) -> f32 {
        let from = x.len() / 2;
        let n = (x.len() - from) as f64;
        let turn = std::f64::consts::TAU * hz as f64 / RATE as f64;
        let (re, im) = x[from..]
            .iter()
            .enumerate()
            .fold((0.0, 0.0), |(re, im), (i, x)| {
                let window = 1.0 - (std::f64::consts::TAU * i as f64 / n).cos();
                let (sin, cos) = (i as f64 * turn).sin_cos();
                (re + *x as f64 * window * cos, im + *x as f64 * window * sin)
            });
        20.0 * (2.0 * re.hypot(im) / n).max(1e-9).log10() as f32
    }

    fn rms_db(x: &[f32]) -> f32 {
        let from = x.len() / 2;
        10.0 * (x[from..].iter().map(|x| x * x).sum::<f32>() / (x.len() - from) as f32).log10()
    }

    fn through(bands: &[EqBand], sound: &[f32]) -> (Vec<f32>, EqStands) {
        let mut stands = EqStands::new(RATE);
        bands.iter().enumerate().for_each(|(n, b)| stands.set(n, b));
        stands.settle();
        (
            sound.iter().map(|x| stands.next(*x, *x).0).collect(),
            stands,
        )
    }

    const EACH: [EqResolution; 3] = [EqResolution::Quick, EqResolution::Even, EqResolution::Fine];

    // What comes of a sound at a resolution, put back in its place, and how
    // late it was.
    fn at_each(resolution: EqResolution, bands: &[EqBand], sound: &[f32]) -> (Vec<f32>, usize) {
        let mut stands = EqStands::at(RATE, resolution);
        bands.iter().enumerate().for_each(|(n, b)| stands.set(n, b));
        stands.settle();
        let late = stands.latency();
        let rest = std::iter::repeat_n(&0.0, late);
        let out: Vec<f32> = sound
            .iter()
            .chain(rest)
            .map(|x| stands.next(*x, *x).0)
            .collect();
        (out[late..].to_vec(), late)
    }

    #[test]
    fn finer_tells_closer_notes_apart_and_quicker_is_sooner() {
        // A note 20 dB under one that is turned and under the threshold
        // itself, so many semitones off: how much it goes down with it.
        let beside = |each, hz: f32, semitones: f32| {
            let other = hz * 2f32.powf(semitones / 12.0);
            let sound: Vec<f32> = tone(hz, 0.2, 144_000)
                .iter()
                .zip(&tone(other, 0.02, 144_000))
                .map(|(a, b)| a + b)
                .collect();
            let mut band = bell(hz);
            band.dynamic.as_mut().unwrap().threshold_db = -30.0;
            let (out, _) = at_each(each, &[band], &sound);
            assert!(at(&out, hz) - at(&sound, hz) < -11.0, "{each:?}, {hz} Hz");
            at(&out, other) - at(&sound, other)
        };
        // And how much is taken of one that is over in 20 ms.
        let short = |each, hz: f32| {
            let mut sound = vec![0.0f32; 96_000];
            for (i, x) in tone(hz, 0.2, 960).into_iter().enumerate() {
                sound[48_000 + i] = x * (i.min(960 - i) as f32 / 96.0).min(1.0);
            }
            let (out, _) = at_each(each, &[bell(hz)], &sound);
            let sum = |x: &[f32]| x.iter().map(|x| x * x).sum::<f32>();
            10.0 * (sum(&out) / sum(&sound)).log10()
        };
        // How near a note may stand and be left, at each, low down, in the
        // middle and up in the short frames.
        for (each, late_ms, apart, takes) in [
            (EqResolution::Quick, 45.0..55.0, [6.75, 3.5, 3.5], -9.5),
            (EqResolution::Even, 90.0..100.0, [3.5, 2.0, 2.0], -7.0),
            (EqResolution::Fine, 180.0..190.0, [2.0, 1.25, 1.25], -4.0),
        ] {
            let (_, late) = at_each(each, &[], &[]);
            let late = late as f32 / 48.0;
            assert!(late_ms.contains(&late), "{each:?} is {late} ms late");
            let lower = EqStands::at(44_100.0, each).latency();
            println!("EQ stands out, {each:?}: {late:.1} ms, at 44.1 kHz {lower} samples");
            for (hz, apart) in [220.0, 440.0, 1760.0].into_iter().zip(apart) {
                let left = beside(each, hz, apart);
                assert!(left > -1.5, "{each:?}, {apart} from {hz} Hz: {left} dB");
                // Half as far off, it goes with it.
                let with = beside(each, hz, apart * 0.5);
                assert!(with < -3.0, "{each:?}, near {hz} Hz: {with} dB");
            }
            let took = short(each, 220.0);
            assert!(took < takes, "{each:?} takes {took} dB of a short note");
        }
    }

    #[test]
    fn with_no_band_that_goes_by_what_stands_out_the_sound_is_only_later() {
        let sound: Vec<f32> = noise(48_000).map(|x| x * 0.3).collect();
        let plain = EqBand {
            dynamic: None,
            ..bell(1000.0)
        };
        let (out, stands) = through(&[plain], &sound);
        let late = stands.latency();
        for i in 24_000..48_000 {
            assert!((out[i] - sound[i - late]).abs() < 1e-5);
        }
        println!("EQ stands out: {late} samples late at {RATE}");
    }

    #[test]
    fn what_stands_out_is_turned_down_and_what_is_round_it_is_not() {
        // A note in hiss, in the long frames, at the border and in the
        // short, 30 dB over the hiss in a third of an octave.
        for hz in [300.0f32, 1000.0, 3000.0] {
            let hiss: Vec<f32> = noise(96_000).map(|x| x * 0.02).collect();
            let sound: Vec<f32> = tone(hz, 0.2, 96_000)
                .iter()
                .zip(&hiss)
                .map(|(a, b)| a + b)
                .collect();
            let (out, stands) = through(&[bell(hz)], &sound);
            let took = at(&out, hz) - at(&sound, hz);
            println!(
                "EQ stands out, {hz} Hz: {took:.2} dB, moved {:.2}",
                stands.moved_db(0)
            );
            assert!((took + 12.0).abs() < 0.7, "{hz} Hz: {took} dB");
            // The hiss with it is as loud as it was: what is left once the
            // note is taken away from both.
            let (alone, _) = through(&[bell(hz)], &hiss);
            let lost = rms_db(&alone) - rms_db(&hiss);
            assert!(lost.abs() < 0.3, "{hz} Hz: the hiss by {lost} dB");
        }
    }

    #[test]
    fn what_a_band_takes_is_heard_alone_and_is_what_is_missing() {
        // Two notes, each with a band of its own, and noise under both. What
        // the first takes is its own note and nothing of the other's.
        let n = RATE as usize * 2;
        let (one, two) = (tone(500.0, 0.25, n), tone(3000.0, 0.25, n));
        let hiss: Vec<f32> = noise(n).map(|x| x * 0.01).collect();
        let sound: Vec<f32> = (0..n).map(|i| one[i] + two[i] + hiss[i]).collect();
        // Narrow, so that neither reaches the other's note.
        let bands = [500.0, 3000.0].map(|hz| EqBand { q: 6.0, ..bell(hz) });
        let play = |bands: &[EqBand], alone: Option<usize>| -> Vec<f32> {
            let mut stands = EqStands::new(RATE);
            bands.iter().enumerate().for_each(|(n, b)| stands.set(n, b));
            stands.settle();
            stands.hear_change(alone);
            sound.iter().map(|x| stands.next(*x, *x).0).collect()
        };
        let taken = play(&bands, Some(0));
        // Twelve dB down is three quarters of it gone.
        let level = at(&taken, 500.0) - at(&one, 500.0);
        assert!((level - 20.0 * 0.749f32.log10()).abs() < 1.0, "{level}");
        assert!(at(&taken, 3000.0) - at(&two, 3000.0) < -50.0);
        // To the sample it is the sound with it less the sound without.
        let (with, without) = (
            play(&bands, None),
            play(&[EqBand::default(), bands[1]], None),
        );
        let off = (0..n)
            .map(|i| (taken[i] - (with[i] - without[i])).abs())
            .fold(0.0, f32::max);
        assert!(off < 1e-5, "{off}");
        // One that is not here takes nothing.
        assert!(play(&bands, Some(5)).iter().all(|x| x.abs() < 1e-9));
    }

    #[test]
    fn hearing_what_a_band_takes_begins_and_ends_with_no_step() {
        let sound = tone(500.0, 0.25, RATE as usize * 2);
        let mut stands = EqStands::new(RATE);
        stands.set(0, &bell(500.0));
        stands.settle();
        let mut out = Vec::new();
        for (i, x) in sound.iter().enumerate() {
            stands.hear_change((i / 20_000 % 2 == 1).then_some(0));
            out.push(stands.next(*x, *x).0);
        }
        // No sample is further from the last than the note itself goes.
        let most = std::f32::consts::TAU * 500.0 / RATE * 0.25;
        let step = out
            .windows(2)
            .map(|w| (w[1] - w[0]).abs())
            .fold(0.0, f32::max);
        assert!(step < 1.2 * most, "{step} against {most}");
    }

    #[test]
    fn what_is_round_what_stands_out_goes_with_it_as_far_as_is_asked() {
        // A loud note, and quieter ones at half an octave, an octave and
        // two from it that do not stand out by themselves: none of them
        // is loud enough. By how much each goes down, under the border and
        // over it.
        let wide = |hz: f32, spread: f32| {
            let mut band = EqBand { q: 0.2, ..bell(hz) };
            if let Some(set) = &mut band.dynamic {
                (set.threshold_db, set.spread) = (-30.0, spread);
            }
            band
        };
        for hz in [200.0f32, 3000.0] {
            let far = [0.0f32, 0.5, 1.0, 2.0].map(|by| hz * by.exp2());
            let mut sound = tone(hz, 0.3, 96_000);
            for hz in &far[1..] {
                let quiet = tone(*hz, 0.004, 96_000);
                sound.iter_mut().zip(quiet).for_each(|(a, b)| *a += b);
            }
            let took = |spread: f32| {
                let (out, _) = through(&[wide(hz, spread)], &sound);
                far.map(|hz| at(&out, hz) - at(&sound, hz))
            };
            let set = wide(hz, 0.0);
            // What the band itself is there, at the end of its range.
            let most = far.map(|hz| {
                analog_db(
                    &EqBand {
                        gain_db: -12.0,
                        dynamic: None,
                        ..set
                    },
                    hz as f64,
                ) as f32
            });
            for spread in [0.0f32, 0.5, 1.0] {
                let is = took(spread);
                let want = [0.0f32, 0.5, 1.0, 2.0].map(|by| match spread > 0.0 {
                    true => (-by / spread).exp2(),
                    false => f32::from(by == 0.0),
                });
                println!("EQ stands out, {hz} Hz, spread {spread}: {is:.1?}");
                for k in 0..4 {
                    let off = is[k] - want[k] * most[k];
                    assert!(off.abs() < 0.8, "{hz}, {spread}, {k}: {is:?}");
                }
            }
        }
    }

    // What comes out with a key beside it.
    fn keyed_through(bands: &[EqBand], sound: &[f32], key: &[f32]) -> Vec<f32> {
        let mut stands = EqStands::new(RATE);
        for (n, band) in bands.iter().enumerate() {
            stands.set(n, band);
        }
        stands.settle();
        let late = stands.latency();
        let padded = |x: &[f32]| {
            x.iter()
                .copied()
                .chain(std::iter::repeat_n(0.0, late))
                .collect::<Vec<_>>()
        };
        let out: Vec<f32> = padded(sound)
            .iter()
            .zip(padded(key))
            .map(|(x, k)| stands.next_keyed(*x, *x, k, k).0)
            .collect();
        out[late..].to_vec()
    }

    #[test]
    fn a_band_can_turn_the_sound_where_the_key_stands_out() {
        // A chord in the key, and noise in the sound that has none of it:
        // the noise goes down at the chord's pitches, under the border and
        // over it, and is left between them. Without one it is all left.
        let sound: Vec<f32> = noise(192_000).map(|x| x * 0.1).collect();
        let notes = [300.0f32, 900.0, 3000.0];
        let mut chord = vec![0.0f32; sound.len()];
        for hz in notes {
            let one = tone(hz, 0.1, sound.len());
            chord.iter_mut().zip(one).for_each(|(a, b)| *a += b);
        }
        let quiet = vec![0.0f32; sound.len()];
        let mut band = EqBand {
            q: 0.1,
            ..bell(1000.0)
        };
        if let Some(set) = &mut band.dynamic {
            set.keyed = true;
        }
        let took = |key: &[f32], hz: f32| {
            let out = keyed_through(&[band], &sound, key);
            // Noise is measured over a bin or so of the frame, by many
            // pitches close together.
            let near = |x: &[f32]| {
                (-4..=4)
                    .map(|n| 10f32.powf(at(x, hz + n as f32) / 10.0))
                    .sum::<f32>()
                    .log10()
                    * 10.0
            };
            near(&out) - near(&sound)
        };
        for hz in notes {
            let (with, without) = (took(&chord, hz), took(&quiet, hz));
            println!("EQ stands out by the key, {hz} Hz: {with:.1} dB, {without:.2} in silence");
            assert!(with < -6.0, "{hz}: {with}");
            assert!(without.abs() < 0.05, "{hz}: {without}");
        }
        for hz in [550.0, 1700.0] {
            let with = took(&chord, hz);
            assert!(with.abs() < 0.3, "between, {hz}: {with}");
        }
        // And what the sound itself has is no business of such a band.
        let out = keyed_through(&[band], &chord, &quiet);
        assert!((at(&out, 900.0) - at(&chord, 900.0)).abs() < 0.05);
    }

    #[test]
    fn a_key_that_is_the_sound_turns_it_as_if_there_were_none() {
        let sound: Vec<f32> = tone(700.0, 0.2, 96_000)
            .iter()
            .zip(tone(2500.0, 0.2, 96_000))
            .zip(noise(96_000))
            .map(|((a, b), n)| a + b + 0.01 * n)
            .collect();
        let mut band = EqBand {
            q: 0.1,
            ..bell(1300.0)
        };
        let (alone, _) = through(&[band], &sound);
        if let Some(set) = &mut band.dynamic {
            set.keyed = true;
        }
        let keyed = keyed_through(&[band], &sound, &sound);
        for hz in [700.0, 2500.0] {
            let (a, b) = (at(&alone, hz), at(&keyed, hz));
            println!("EQ stands out, {hz} Hz by itself {a:.2} dB, by itself as a key {b:.2}");
            assert!((a - b).abs() < 0.2, "{hz}: {a} and {b}");
        }
    }

    #[test]
    fn a_threshold_that_leans_is_reached_sooner_by_what_is_higher() {
        // Three notes as loud as each other, two octaves apart, the middle
        // one on the band and half way up its reach of 24 dB. Level, all
        // ask for a half of its range. Leaning, two octaves are 6 dB, so
        // the low one asks for a quarter and the high for three.
        let notes = [500.0f32, 2000.0, 8000.0];
        let mut sound = vec![0.0f32; 96_000];
        for hz in notes {
            let one = tone(hz, 0.1, 96_000);
            sound.iter_mut().zip(one).for_each(|(a, b)| *a += b);
        }
        for (lean, want) in [(false, [0.5f32, 0.5, 0.5]), (true, [0.25, 0.5, 0.75])] {
            let mut band = EqBand {
                q: 0.1,
                ..bell(2000.0)
            };
            if let Some(set) = &mut band.dynamic {
                (set.threshold_db, set.reach_db, set.lean) = (-32.0, 24.0, lean);
            }
            let (out, _) = through(&[band], &sound);
            for (hz, want) in notes.into_iter().zip(want) {
                let most = analog_db(
                    &EqBand {
                        gain_db: -12.0,
                        dynamic: None,
                        ..band
                    },
                    hz as f64,
                ) as f32;
                let took = at(&out, hz) - at(&sound, hz);
                println!("EQ stands out, lean {lean}, {hz} Hz: {took:.2} dB");
                assert!((took - want * most).abs() < 0.4, "{lean}, {hz}: {took}");
            }
        }
    }

    #[test]
    fn spread_far_two_notes_have_the_deeper_of_the_two_between_them() {
        let sound: Vec<f32> = tone(400.0, 0.3, 96_000)
            .iter()
            .zip(tone(1600.0, 0.3, 96_000))
            .zip(tone(800.0, 0.002, 96_000))
            .map(|((a, b), c)| a + b + c)
            .collect();
        let mut band = EqBand {
            q: 0.1,
            ..bell(800.0)
        };
        if let Some(set) = &mut band.dynamic {
            (set.threshold_db, set.spread) = (-30.0, 1.0);
        }
        let (out, _) = through(&[band], &sound);
        let took = at(&out, 800.0) - at(&sound, 800.0);
        assert!((took + 6.0).abs() < 0.8, "{took}");
    }

    #[test]
    fn a_band_says_how_loud_the_loudest_pitch_in_it_is() {
        // Under the border, over it, and a louder one out of the band.
        for hz in [300.0f32, 3000.0] {
            let note = tone(hz, 0.1, 96_000);
            let far = tone(hz * 8.0, 0.5, 96_000);
            let sound: Vec<f32> = note.iter().zip(&far).map(|(a, b)| a + b).collect();
            let narrow = EqBand { q: 4.0, ..bell(hz) };
            let (_, stands) = through(&[narrow], &sound);
            let said = stands.heard_db(0).unwrap();
            assert!((said + 20.0).abs() < 1.0, "{hz} Hz: {said}");
            assert_eq!(stands.heard_db(1), None);
        }
        let (_, silent) = through(&[bell(300.0)], &[0.0; 24_000]);
        assert_eq!(silent.heard_db(0), None);
    }

    #[test]
    fn a_threshold_that_finds_itself_takes_as_much_from_a_quiet_take_as_a_loud_one() {
        // A note 24 dB louder for a tenth of each second, over a quiet
        // noise: the same take 20 dB down has as much taken from it.
        let take = |db: f32| -> Vec<f32> {
            let size = 10f32.powf(db / 20.0);
            let note = tone(1500.0, 0.3, 12 * 48_000);
            note.iter()
                .enumerate()
                .map(|(i, x)| x * size * if i % 48_000 < 4800 { 1.0 } else { 0.06 })
                .collect()
        };
        for hz in [1500.0f32, 1800.0] {
            let most = |db: f32| {
                let mut band = bell(hz);
                if let Some(set) = &mut band.dynamic {
                    (set.finds, set.reach_db, set.attack_ms) = (true, 10.0, 2.0);
                    set.threshold_db = 0.0;
                }
                let mut stands = EqStands::new(RATE);
                stands.set(0, &band);
                stands.settle();
                assert_eq!(stands.threshold_db(0), None);
                let mut most = 0.0f32;
                for (i, x) in take(db).into_iter().enumerate() {
                    stands.next(x, x);
                    if i > 8 * 48_000 {
                        most = most.min(stands.moved_db(0));
                    }
                }
                (most, stands.threshold_db(0).unwrap())
            };
            let ((loud, at), (quiet, lower)) = (most(0.0), most(-20.0));
            assert!(loud < -3.0, "{hz}: {loud}");
            assert!((loud - quiet).abs() < 0.3, "{hz}: {loud}, {quiet}");
            assert!((at - 20.0 - lower).abs() < 0.5, "{hz}: {at}, {lower}");
        }
    }

    #[test]
    fn a_note_under_the_threshold_is_let_be() {
        let quiet = tone(700.0, 0.002, 96_000);
        let (out, _) = through(&[bell(700.0)], &quiet);
        assert!((at(&out, 700.0) - at(&quiet, 700.0)).abs() < 0.05);
    }

    #[test]
    fn only_the_part_of_the_sound_a_band_works_on_is_turned() {
        // A note on the left in the middle's band goes by the middle; one
        // on the left alone in the right's band is let be.
        let note = tone(600.0, 0.2, 96_000);
        let cases = [
            (Place::Left, (-12.0, 0.0)),
            (Place::Right, (0.0, 0.0)),
            (Place::Stereo, (-12.0, 0.0)),
        ];
        for (place, (left, _)) in cases {
            let mut stands = EqStands::new(RATE);
            stands.set(
                0,
                &EqBand {
                    place,
                    ..bell(600.0)
                },
            );
            stands.settle();
            let out: Vec<(f32, f32)> = note.iter().map(|x| stands.next(*x, 0.0)).collect();
            let l: Vec<f32> = out.iter().map(|o| o.0).collect();
            let took = at(&l, 600.0) - at(&note, 600.0);
            assert!((took - left).abs() < 0.7, "{place:?}: {took} dB");
            assert!(out.iter().all(|o| o.1.abs() < 1e-6), "{place:?}");
        }
        // The same on both sides is all middle, and none of it is sides.
        for (place, want) in [(Place::Mid, -12.0), (Place::Side, 0.0)] {
            let (out, _) = through(
                &[EqBand {
                    place,
                    ..bell(600.0)
                }],
                &note,
            );
            let took = at(&out, 600.0) - at(&note, 600.0);
            assert!((took - want).abs() < 0.7, "{place:?}: {took} dB");
        }
    }

    #[test]
    fn of_two_notes_only_the_one_in_the_band_is_turned() {
        let mut sound = tone(500.0, 0.2, 96_000);
        sound
            .iter_mut()
            .zip(tone(6000.0, 0.2, 96_000))
            .for_each(|(a, b)| *a += b);
        let narrow = EqBand {
            q: 4.0,
            ..bell(6000.0)
        };
        let (out, _) = through(&[narrow], &sound);
        assert!((at(&out, 500.0) - at(&sound, 500.0)).abs() < 0.1);
        assert!((at(&out, 6000.0) - at(&sound, 6000.0) + 12.0).abs() < 0.7);
    }

    #[test]
    fn loud_noise_with_nothing_standing_out_of_it_is_let_be() {
        // Far over the threshold at every pitch, where a band that goes by
        // its level as a whole would take all it may.
        let hiss: Vec<f32> = noise(192_000).map(|x| x * 0.5).collect();
        for hz in [150.0f32, 1000.0, 6000.0] {
            let mut wide = EqBand { q: 0.3, ..bell(hz) };
            if let Some(set) = &mut wide.dynamic {
                set.threshold_db = -70.0;
            }
            let (out, _) = through(&[wide], &hiss);
            let late = 4592;
            // What was changed, against the sound: a level alone would not
            // tell a few pitches turned from none.
            let from = 96_000;
            let (mut off, mut all) = (0.0f64, 0.0f64);
            for i in from..hiss.len() {
                off += (out[i] - hiss[i - late]).powi(2) as f64;
                all += hiss[i - late].powi(2) as f64;
            }
            let lost = rms_db(&out) - rms_db(&hiss);
            let changed = 10.0 * (off / all).log10();
            println!("EQ stands out, noise round {hz} Hz: {lost:.2} dB, changed {changed:.1} dB");
            assert!(
                lost.abs() < 0.3 && changed < -15.0,
                "{hz} Hz: {lost} dB, {changed}"
            );
        }
    }

    #[test]
    fn notes_side_by_side_do_not_hide_one_another() {
        // Two a few semitones apart, each as loud: low down, where the
        // frames have few bins between them, and high up.
        for (one, other) in [(200.0f32, 252.0f32), (300.0, 357.0), (2000.0, 2378.0)] {
            let mut sound = tone(one, 0.2, 96_000);
            sound
                .iter_mut()
                .zip(tone(other, 0.2, 96_000).iter().zip(noise(96_000)))
                .for_each(|(a, (b, hiss))| *a += b + 0.002 * hiss);
            let wide = EqBand {
                q: 0.4,
                ..bell(one)
            };
            let (out, _) = through(&[wide], &sound);
            for hz in [one, other] {
                let took = at(&out, hz) - at(&sound, hz);
                println!("EQ stands out, {one} with {other}: {took:.2} dB at {hz}");
                assert!(took < -8.0, "{one} with {other}: {took} dB at {hz}");
            }
        }
    }

    #[test]
    fn a_note_that_slides_is_followed() {
        // An octave a second, and a note sung with a wide wobble.
        let turn = std::f64::consts::TAU / RATE as f64;
        type Pitch = fn(f64) -> f64;
        let slides: [(&str, Pitch); 2] = [
            ("slide", |t| 700.0 * 2f64.powf(t)),
            ("wobble", |t| {
                1500.0 * 2f64.powf(0.5 / 12.0 * (std::f64::consts::TAU * 5.5 * t).sin())
            }),
        ];
        for (what, hz) in slides {
            let mut phase = 0.0;
            let sound: Vec<f32> = (0..96_000)
                .map(|i| {
                    phase += turn * hz(i as f64 / RATE as f64);
                    0.2 * phase.sin() as f32
                })
                .collect();
            let wide = EqBand {
                q: 0.2,
                ..bell(1500.0)
            };
            let (out, _) = through(&[wide], &sound);
            let took = rms_db(&out) - rms_db(&sound);
            println!("EQ stands out, a {what}: {took:.2} dB");
            assert!(took < -8.0, "{what}: {took} dB");
        }
    }

    #[test]
    fn a_band_moved_every_block_still_works_and_arrives_where_it_is_put() {
        let note = tone(5000.0, 0.2, 96_000);
        let mut stands = EqStands::new(RATE);
        let mut out = Vec::new();
        for (i, block) in note.chunks(64).enumerate() {
            // To and fro about the note, and then left on it.
            let hz = if i < 1000 {
                4900.0 + (i % 9) as f32 * 25.0
            } else {
                5000.0
            };
            stands.set(0, &bell(hz));
            out.extend(block.iter().map(|x| stands.next(*x, *x).0));
        }
        let moving = at(&out[32_000..62_000], 5000.0) - at(&note, 5000.0);
        assert!((moving + 12.0).abs() < 1.0, "{moving} dB as it moves");
        let at_rest = at(&out[70_000..], 5000.0) - at(&note, 5000.0);
        assert!((at_rest + 12.0).abs() < 0.3, "{at_rest} dB");
    }

    #[test]
    fn the_greatest_and_the_widest_are_what_one_at_a_time_has() {
        // However few there are, and wherever a band ends.
        let all: Vec<f32> = noise(40).map(|x| x.abs()).collect();
        for first in 0..5usize {
            for last in first..24 {
                for bins in last..last + 4 {
                    let looked = first.saturating_sub(TOP)..(last + TOP).min(bins);
                    let mut out = vec![9.0; last - first];
                    widest(&all[looked], first, &mut out);
                    for (k, most) in (first..last).zip(&out) {
                        let near = k.saturating_sub(TOP)..(k + TOP + 1).min(bins);
                        let want = all[near].iter().fold(0.0, |a: f32, b| a.max(*b));
                        assert_eq!(*most, want, "{first} to {last} of {bins}, at {k}");
                    }
                    let want = all[first..last].iter().fold(0.1, |a: f32, b| a.max(*b));
                    assert_eq!(greatest(all[first..last].iter().copied(), 0.1), want);
                }
            }
        }
    }

    // Not a check: what it costs, and the longest it holds a block of 64
    // up. `DAP_MEASURE=1 cargo test --release -p kit-dsp what_going_by -- --ignored --nocapture`
    #[test]
    #[ignore]
    fn what_going_by_what_stands_out_costs() {
        if std::env::var_os("DAP_MEASURE").is_none() {
            return;
        }
        let sound: Vec<f32> = noise(480_000).map(|x| x * 0.3).collect();
        let wide = |hz: f32, spread: f32, keyed: bool| {
            let mut band = bell(hz);
            if let Some(set) = &mut band.dynamic {
                (set.spread, set.keyed) = (spread, keyed);
            }
            band
        };
        for (rate, each) in [48_000.0f32, 96_000.0]
            .into_iter()
            .flat_map(|rate| EACH.map(|each| (rate, each)))
        {
            println!("{rate}, {each:?}");
            for (count, moves, spread, keyed) in [
                (1, false, 0.0, false),
                (1, false, 0.0, true),
                (1, false, 1.0, false),
                (4, false, 0.0, false),
                (24, false, 0.0, false),
                (24, false, 1.0, false),
                (24, false, 1.0, true),
                (4, true, 0.0, false),
                (4, true, 1.0, false),
            ] {
                let mut stands = EqStands::at(rate, each);
                (0..count)
                    .for_each(|n| stands.set(n, &wide(100.0 * (n + 1) as f32, spread, keyed)));
                stands.settle();
                let (mut took, mut sum) = (Vec::new(), 0.0);
                for (i, block) in sound.chunks(64).enumerate() {
                    let began = std::time::Instant::now();
                    if moves {
                        (0..count).for_each(|n| {
                            stands.set(n, &wide(100.0 * n as f32 + i as f32, spread, keyed))
                        });
                    }
                    sum += block
                        .iter()
                        .map(|x| stands.next_keyed(*x, -*x, *x, *x).0)
                        .sum::<f32>();
                    took.push(began.elapsed().as_secs_f64());
                }
                // The longest but the worst thousandth, which is the machine's.
                let all: f64 = took.iter().sum();
                took.sort_by(f64::total_cmp);
                let worst = took[took.len() * 999 / 1000];
                let percent = |of: f64, seconds: f64| 100.0 * of / seconds;
                println!(
                    "EQ stands out, {count} bands, moved {moves}, spread {spread}, by the key {keyed}: {:.2}% of a core, a block of 64 {:.0}% of its time at most ({sum:.1})",
                    percent(all, sound.len() as f64 / rate as f64),
                    percent(worst, 64.0 / rate as f64)
                );
            }
        }
    }

    #[test]
    fn every_band_at_any_setting_leaves_a_sound_that_is_finite() {
        let mut dice = noise(100_000);
        let mut roll =
            move |lo: f32, hi: f32| lo + (hi - lo) * (0.5 + 0.5 * dice.next().unwrap_or(0.0));
        for rate in [44_100.0, 88_200.0, 96_000.0, 192_000.0] {
            let mut stands = EqStands::new(rate);
            // The page says 100 ms whatever the rate (`EQ_STANDS_MS`).
            let ms = 1000.0 * stands.latency() as f32 / rate;
            println!("EQ stands out: {ms:.1} ms late at {rate}");
            assert!((85.0..110.0).contains(&ms), "{ms} ms at {rate}");
            for (i, x) in noise(60_000).enumerate() {
                if i % 2000 == 0 {
                    for n in 0..MOST_EQ_BANDS {
                        let shape = [Shape::Bell, Shape::LowShelf, Shape::HighShelf, Shape::Tilt]
                            [roll(0.0, 3.99) as usize];
                        let mut band = EqBand {
                            shape,
                            gain_db: roll(-30.0, 30.0),
                            q: roll(0.1, 40.0),
                            place: PLACES[roll(0.0, 4.99) as usize],
                            ..bell(roll(10.0, 30_000.0))
                        };
                        if let Some(set) = &mut band.dynamic {
                            set.range_db = roll(-30.0, 0.0);
                            set.threshold_db = roll(-80.0, 12.0);
                            set.relative = roll(0.0, 1.0) > 0.5;
                            set.spread = roll(-0.5, 2.0).max(0.0);
                            set.lean = roll(0.0, 1.0) > 0.5;
                            set.keyed = roll(0.0, 1.0) > 0.5;
                        }
                        stands.set(n, &band);
                    }
                }
                let (l, r) = stands.next(x, -x);
                assert!(l.is_finite() && r.is_finite() && l.abs() < 100.0);
            }
        }
    }
}
