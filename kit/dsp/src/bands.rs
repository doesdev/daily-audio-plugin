//! A mix set band by band (`docs/multiband.md`).
//!
//! A mix is the dry sound plus some of what was changed. So for a mix
//! by band the dry sound is never split: only the difference between
//! wet and dry is, and each band of it is weighed. Since the bands'
//! filters and their weights are all linear, the whole of that is one
//! filter on the difference, however many bands there are:
//!
//! ```text
//! out = dry + G(wet - dry),    G = sum of mix[b] * H[b]
//! ```
//!
//! The bands' filters add up to exactly one by construction, so:
//!
//! - every band at nought gives back the dry sound, sample for sample;
//! - every band at the same mix is the plain mix, and then nothing is
//!   filtered at all and it costs a multiply;
//! - no setting ever lifts the difference above what was set.
//!
//! `G` has no turn of phase, so what it passes of the difference adds
//! to the dry sound exactly as a plain mix would, and for that it has
//! latency: the dry sound is made to wait as long. How much follows
//! the bands (`BandMix::latency_ms`): wide bands high up need a short
//! filter and narrow ones low down a long one. Made with none, it has
//! no such filter and tells the bands apart another way, which turns
//! the phase of the dry sound as well (`split`).
//!
//! The filter's length is fixed when it is made, since a plugin's
//! latency is (`Plugin::settle`). Everything is allocated in `new`. A
//! change of border or mix is worked out by `tend` and crossed to:
//! the old filter and the new both run for a moment and what comes
//! out fades from the one to the other, sample by sample.
//!
//! The sum is done in pieces. The first `block` taps are summed
//! directly, so nothing is added to the latency; the rest are summed a
//! block at a time by transform, each piece of the filter against the
//! block of sound it reaches. The pieces are of more than one size:
//! small ones for the taps nearest the head, whose sum is wanted at
//! once, and ones eight times as large for the taps further off,
//! whose sum is not wanted for two of their blocks and is done a part
//! at a time meanwhile. That is what makes forty milliseconds of
//! filter cost some tens of sums a sample and not thousands. The
//! transforms are worked in doubles, so the sum is the filter to what
//! a sample can hold.

use crate::split::Split;
use crate::{Smooth, dot};

/// The most bands a mix can be cut into.
pub const MOST_BANDS: usize = 6;
/// No band is narrower than this.
pub const NARROWEST_HZ: f32 = 50.0;
/// The lowest a border goes.
pub const LOWEST_HZ: f32 = 25.0;
/// How many signals one `Bands` filters: a left and a right, or a
/// middle and a side.
pub const LANES: usize = 2;
/// How many other things can be made to wait as long (`Bands::wait`).
pub const WAITS: usize = 4;
/// The latencies a mix by band can have, in milliseconds.
pub const LATENCIES_MS: [u32; 4] = [5, 10, 20, 40];

// A filter `ms` long either way finishes a border within this many Hz
// over `ms`: at 20 ms a band 100 Hz wide reaches 98.6% of its mix.
const REACH: f32 = 2000.0;
// The Kaiser window's shape for 80 dB.
pub(crate) const BETA: f64 = 7.857;
// The fade from one filter to the next.
const FADE_MS: f32 = 20.0;
// How much of a filter is cut in one go of the working-out: this many
// transforms of the size the smallest pieces once were.
const CUT_AT_ONCE: usize = 8;
// The head is about this small a part of a second and never shorter
// than this, and the smallest pieces with it: 64 samples to 96 kHz and
// 128 above, which is what was cheapest when it was measured
// (`docs/multiband.md`).
const BLOCKS_A_SECOND: f32 = 1500.0;
const SMALLEST_BLOCK: usize = 64;
// Each size of piece is this many times the one before. Four and
// sixteen were measured too, and both cost more.
const GROW: usize = 8;

// What the transforms are worked in.
type Bin = f64;

/// What a mix by band is set to.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BandMix {
    /// How many bands: one is the plain mix.
    pub count: usize,
    /// Where each band ends and the next begins, low to high, in Hz.
    /// Only the first `count - 1` are read.
    pub borders: [f32; MOST_BANDS - 1],
    /// Each band's mix, from 0 to 1. Only the first `count` are read.
    pub mixes: [f32; MOST_BANDS],
    /// Whether the bands are to be told apart with no latency, at the
    /// price of a turn of phase round each border (`split`), and not by a
    /// filter that hears ahead.
    pub at_once: bool,
}

impl BandMix {
    /// One band at `mix`: the plain mix.
    pub fn plain(mix: f32) -> Self {
        Self {
            count: 1,
            borders: [0.0; MOST_BANDS - 1],
            mixes: [mix; MOST_BANDS],
            at_once: false,
        }
    }

    /// The latency these bands need, in milliseconds: none for one
    /// band or for bands told apart at once, and otherwise the shortest filter that still finishes
    /// the narrowest of them. The lowest band counts as twice as wide
    /// as its border is high, since it reaches as far below nought.
    pub fn latency_ms(&self) -> u32 {
        let kept = self.kept(96_000.0);
        if kept.count < 2 || kept.at_once {
            return 0;
        }
        let borders = &kept.borders[..kept.count - 1];
        let narrowest = borders
            .windows(2)
            .map(|pair| pair[1] - pair[0])
            .fold(2.0 * borders[0], f32::min);
        LATENCIES_MS
            .into_iter()
            .find(|ms| REACH / *ms as f32 <= narrowest)
            .unwrap_or(LATENCIES_MS[LATENCIES_MS.len() - 1])
    }

    /// From a plugin's settings, each in its own terms as `at` gives
    /// them: `mix` is which is the plain Mix, in percent, and `first`
    /// which is `kit::band_count`, with the five borders and the six
    /// bands' mixes after it in order. One band is the plain Mix.
    pub fn read(at: impl Fn(usize) -> f32, mix: usize, first: usize) -> Self {
        let count = (at(first).round() as usize).clamp(1, MOST_BANDS);
        match count {
            1 => Self::plain(at(mix) / 100.0),
            _ => Self {
                count,
                borders: std::array::from_fn(|k| at(first + 1 + k)),
                mixes: std::array::from_fn(|k| at(first + MOST_BANDS + k) / 100.0),
                at_once: false,
            },
        }
    }

    // The same with every band the same mix: nothing to filter.
    pub(crate) fn flat(&self) -> Option<f32> {
        let first = self.mixes[0];
        self.mixes[..self.count.clamp(1, MOST_BANDS)]
            .iter()
            .all(|m| *m == first)
            .then_some(first)
    }

    /// Borders in order, no band narrower than it may be, none outside
    /// what the rate can carry; mixes from nought to one. The sheet
    /// keeps to the same (`bandsKept` in the page).
    pub fn kept(mut self, rate: f32) -> Self {
        self.count = self.count.clamp(1, MOST_BANDS);
        let top = (rate * 0.45).min(20_000.0);
        let mut floor = LOWEST_HZ;
        for k in 0..self.count - 1 {
            let room = (self.count - 2 - k) as f32 * NARROWEST_HZ;
            let at = self.borders[k].clamp(floor, (top - room).max(floor));
            self.borders[k] = at;
            floor = at + NARROWEST_HZ;
        }
        self.mixes.iter_mut().for_each(|m| *m = m.clamp(0.0, 1.0));
        self
    }

    /// The edges of band `n`, counted from one, for it to be heard
    /// alone: `None` where there is no such band, or only one.
    pub fn part(&self, n: usize, rate: f32) -> Option<crate::Part> {
        let kept = self.kept(rate);
        (kept.count > 1 && (1..=kept.count).contains(&n)).then(|| {
            [
                if n > 1 { kept.borders[n - 2] } else { 0.0 },
                if n < kept.count {
                    kept.borders[n - 1]
                } else {
                    f32::INFINITY
                },
            ]
        })
    }
}

// Where the working-out of a filter has got to. It is done a little
// each block, so no block pays for the whole of it.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Job {
    Idle,
    // A filter of the caller's own is being given, a part at a time.
    Given,
    // The low-pass of this border is next to be added.
    Border(usize),
    // The filter is whole; this piece of it is next to be cut, counted
    // through every size of piece in turn.
    Cut(usize),
}

// Where the crossing from one filter to the next has got to.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Cross {
    Rest,
    // The next filter is cut and its sums are being made ready beside
    // the ones in use: the longest pieces have this many blocks of
    // their own to finish before both are known for every sample.
    Warm(usize),
    // Both are known: the fade begins with the next frame.
    Due,
    // How far across, from 0 to 1.
    Fade(f32),
}

// Whether the processor does four doubles at once. It is asked once and
// remembered by the standard library, so this is a load and a test.
#[inline]
pub(crate) fn wide() -> bool {
    #[cfg(target_arch = "x86_64")]
    return std::arch::is_x86_feature_detected!("avx2");
    #[cfg(not(target_arch = "x86_64"))]
    false
}

// A run of sums made twice over from one text: once for any processor, two
// doubles at a time, and once for one that does four. Nothing is fused or
// put in another order, so both give the same to the last bit, and a sound
// is the same whatever it was rendered on. The first argument is which.
macro_rules! abreast {
    ($(#[$doc:meta])* fn $name:ident($($arg:ident: $of:ty),* $(,)?) $(-> $out:ty)? $body:block) => {
        $(#[$doc])*
        #[inline]
        fn $name(wide: bool, $($arg: $of),*) $(-> $out)? {
            #[inline(always)]
            fn same($($arg: $of),*) $(-> $out)? $body
            #[cfg(target_arch = "x86_64")]
            #[target_feature(enable = "avx2")]
            fn four($($arg: $of),*) $(-> $out)? {
                same($($arg),*)
            }
            #[cfg(target_arch = "x86_64")]
            if wide {
                // SAFETY: `wide` is only true where the processor says it
                // has these instructions.
                return unsafe { four($($arg),*) };
            }
            let _ = wide;
            same($($arg),*)
        }
    };
}
pub(crate) use abreast;

/// A Fourier transform of one size, a power of two of at least four,
/// its turns worked out once and laid out in the order they are used,
/// so each pass reads them side by side. Neither way divides: there
/// and back is `size` times what was given.
#[derive(Clone)]
pub struct Fft {
    size: usize,
    cos: Vec<Bin>,
    sin: Vec<Bin>,
    swaps: Vec<(u32, u32)>,
}

impl Fft {
    pub fn new(size: usize) -> Self {
        let (mut cos, mut sin) = (Vec::with_capacity(size), Vec::with_capacity(size));
        let mut half = 1;
        while half < size {
            for k in 0..half {
                let (s, c) = (std::f64::consts::PI * k as f64 / half as f64).sin_cos();
                cos.push(c as Bin);
                sin.push(s as Bin);
            }
            half *= 2;
        }
        let bits = size.trailing_zeros();
        let swaps = (0..size)
            .filter_map(|i| {
                let j = i.reverse_bits() >> (usize::BITS - bits);
                (j > i).then_some((i as u32, j as u32))
            })
            .collect();
        Self {
            size,
            cos,
            sin,
            swaps,
        }
    }

    // How many steps the whole of it is, for `part`: the swaps,
    // the first two passes as one, and every pass after.
    pub(crate) fn steps(&self) -> usize {
        let passes = (self.size.trailing_zeros() as usize).saturating_sub(2);
        self.swaps.len() + self.size / 4 + passes * (self.size / 2)
    }

    // Steps `from` to `to` of the same transform as `run`, so that a
    // long one can be done a part at a time and no one block of
    // sound pays for the whole of it. Every step from nought to
    // `steps()`, in order, is `run`, to the last bit.
    pub(crate) fn part(&self, re: &mut [Bin], im: &mut [Bin], back: bool, from: usize, to: usize) {
        part_of(wide(), self, re, im, back, from, to);
    }

    // In place, unscaled; `back` is the way home.
    pub fn run(&self, re: &mut [Bin], im: &mut [Bin], back: bool) {
        whole_of(wide(), self, re, im, back);
    }
}

abreast! {
    fn part_of(fft: &Fft, re: &mut [Bin], im: &mut [Bin], back: bool, from: usize, to: usize) {
        let (swaps, quads, pass) = (fft.swaps.len(), fft.size / 4, fft.size / 2);
        let sign: Bin = if back { 1.0 } else { -1.0 };
        let mut i = from;
        while i < to {
            if i < swaps {
                let end = to.min(swaps);
                for &(a, b) in &fft.swaps[i..end] {
                    re.swap(a as usize, b as usize);
                    im.swap(a as usize, b as usize);
                }
                i = end;
            } else if i < swaps + quads {
                let end = to.min(swaps + quads);
                for q in i - swaps..end - swaps {
                    let (re, im) = (&mut re[4 * q..4 * q + 4], &mut im[4 * q..4 * q + 4]);
                    let (ar, ai, br, bi) =
                        (re[0] + re[1], im[0] + im[1], re[0] - re[1], im[0] - im[1]);
                    let (cr, ci, dr, di) =
                        (re[2] + re[3], im[2] + im[3], re[2] - re[3], im[2] - im[3]);
                    let (xr, xi) = (-di * sign, dr * sign);
                    (re[0], im[0], re[2], im[2]) = (ar + cr, ai + ci, ar - cr, ai - ci);
                    (re[1], im[1], re[3], im[3]) = (br + xr, bi + xi, br - xr, bi - xi);
                }
                i = end;
            } else {
                let at = i - swaps - quads;
                let half = 4usize << (at / pass);
                let (cos, sin) = (
                    &fft.cos[half - 1..2 * half - 1],
                    &fft.sin[half - 1..2 * half - 1],
                );
                let mut within = at % pass;
                let until = (within + (to - i)).min(pass);
                i += until - within;
                while within < until {
                    let base = (within / half) * 2 * half;
                    let first = within % half;
                    let last = (first + (until - within)).min(half);
                    for k in first..last {
                        let (a, b) = (base + k, base + half + k);
                        let sin = sin[k] * sign;
                        let (x, y) = (re[b] * cos[k] - im[b] * sin, re[b] * sin + im[b] * cos[k]);
                        (re[b], im[b]) = (re[a] - x, im[a] - y);
                        (re[a], im[a]) = (re[a] + x, im[a] + y);
                    }
                    within += last - first;
                }
            }
        }
    }
}

abreast! {
    fn whole_of(fft: &Fft, re: &mut [Bin], im: &mut [Bin], back: bool) {
        let (re, im) = (&mut re[..fft.size], &mut im[..fft.size]);
        for &(i, j) in &fft.swaps {
            re.swap(i as usize, j as usize);
            im.swap(i as usize, j as usize);
        }
        let sign: Bin = if back { 1.0 } else { -1.0 };
        // The first two passes have no turn worth a multiply.
        for (re, im) in re.chunks_exact_mut(4).zip(im.chunks_exact_mut(4)) {
            let (ar, ai, br, bi) = (re[0] + re[1], im[0] + im[1], re[0] - re[1], im[0] - im[1]);
            let (cr, ci, dr, di) = (re[2] + re[3], im[2] + im[3], re[2] - re[3], im[2] - im[3]);
            let (xr, xi) = (-di * sign, dr * sign);
            (re[0], im[0], re[2], im[2]) = (ar + cr, ai + ci, ar - cr, ai - ci);
            (re[1], im[1], re[3], im[3]) = (br + xr, bi + xi, br - xr, bi - xi);
        }
        // The passes after go two at a time: each sample is fetched
        // and stored once for both, which is a quarter less time for
        // the same sums in the same order, so the same to the last
        // bit as a pass at a time (`part` still takes them singly).
        let turn = |c: Bin, s: Bin, r: Bin, i: Bin| (r * c - i * s, r * s + i * c);
        let mut half = 4;
        while half * 2 < fft.size {
            let (c1, s1) = (
                &fft.cos[half - 1..2 * half - 1],
                &fft.sin[half - 1..2 * half - 1],
            );
            let (c2, s2) = (
                &fft.cos[2 * half - 1..4 * half - 1],
                &fft.sin[2 * half - 1..4 * half - 1],
            );
            for (re, im) in re
                .chunks_exact_mut(4 * half)
                .zip(im.chunks_exact_mut(4 * half))
            {
                let (r01, r23) = re.split_at_mut(2 * half);
                let (r0, r1) = r01.split_at_mut(half);
                let (r2, r3) = r23.split_at_mut(half);
                let (i01, i23) = im.split_at_mut(2 * half);
                let (i0, i1) = i01.split_at_mut(half);
                let (i2, i3) = i23.split_at_mut(half);
                for k in 0..half {
                    // The first of the two: 0 with 1, and 2 with 3.
                    let (c, s) = (c1[k], s1[k] * sign);
                    let (x, y) = turn(c, s, r1[k], i1[k]);
                    let (ar, ai, br, bi) = (r0[k] + x, i0[k] + y, r0[k] - x, i0[k] - y);
                    let (x, y) = turn(c, s, r3[k], i3[k]);
                    let (cr, ci, dr, di) = (r2[k] + x, i2[k] + y, r2[k] - x, i2[k] - y);
                    // The second: 0 with 2, and 1 with 3 half a block on.
                    let (x, y) = turn(c2[k], s2[k] * sign, cr, ci);
                    (r0[k], i0[k], r2[k], i2[k]) = (ar + x, ai + y, ar - x, ai - y);
                    let (x, y) = turn(c2[k + half], s2[k + half] * sign, dr, di);
                    (r1[k], i1[k], r3[k], i3[k]) = (br + x, bi + y, br - x, bi - y);
                }
            }
            half *= 4;
        }
        // And one alone, if there is an odd one left.
        if half < fft.size {
            let cos = &fft.cos[half - 1..2 * half - 1];
            let sin = &fft.sin[half - 1..2 * half - 1];
            let (ra, rb) = re.split_at_mut(half);
            let (ia, ib) = im.split_at_mut(half);
            for k in 0..half {
                let (x, y) = turn(cos[k], sin[k] * sign, rb[k], ib[k]);
                (rb[k], ib[k]) = (ra[k] - x, ia[k] - y);
                (ra[k], ia[k]) = (ra[k] + x, ia[k] + y);
            }
        }
    }
}

// The transform of `2 * size` real samples, by one of `size` complex:
// the even samples go in as the real parts and the odd as the
// imaginary, and the two are told apart after. Half the work of
// transforming them as they stand.
#[derive(Clone)]
struct Real {
    size: usize,
    fft: Fft,
    cos: Vec<Bin>,
    sin: Vec<Bin>,
}

impl Real {
    fn new(size: usize) -> Self {
        let turn = |k: usize| (std::f64::consts::PI * k as f64 / size as f64).sin_cos();
        Self {
            size,
            fft: Fft::new(size),
            cos: (0..size / 2).map(|k| turn(k).1 as Bin).collect(),
            sin: (0..size / 2).map(|k| turn(k).0 as Bin).collect(),
        }
    }

    // In: sample `2n` at `re[n]` and `2n + 1` at `im[n]`. Out: the
    // lower half of the transform and its middle, `size + 1` of them.
    fn forth(&self, re: &mut [Bin], im: &mut [Bin]) {
        self.fft.run(re, im, false);
        self.untangle(re, im, 0, self.size / 2 + 1);
    }

    // What follows the transform on the way forth: the even samples'
    // transform and the odd's told apart, pair `from` to pair `to`
    // of `size / 2 + 1`. Each pair is its own, so they can be done a
    // few at a time.
    fn untangle(&self, re: &mut [Bin], im: &mut [Bin], from: usize, to: usize) {
        let half = self.size / 2;
        if from == 0 && to > 0 {
            let size = self.size;
            (re[size], im[size]) = (re[0] - im[0], 0.0);
            (re[0], im[0]) = (re[0] + im[0], 0.0);
        }
        if to > half {
            im[half] = -im[half];
        }
        told_apart(wide(), self, re, im, from.max(1), to.min(half));
    }

    // The way home, unscaled: `size` times the samples, laid out as
    // they went in.
    fn back(&self, re: &mut [Bin], im: &mut [Bin]) {
        self.tangle(re, im, 0, self.size / 2 + 1);
        self.fft.run(re, im, true);
    }

    // What comes before the transform on the way home, pair `from`
    // to pair `to` of `size / 2 + 1`.
    fn tangle(&self, re: &mut [Bin], im: &mut [Bin], from: usize, to: usize) {
        let half = self.size / 2;
        if from == 0 && to > 0 {
            let (first, last) = (re[0], re[self.size]);
            (re[0], im[0]) = ((first + last) * 0.5, (first - last) * 0.5);
        }
        if to > half {
            im[half] = -im[half];
        }
        put_together(wide(), self, re, im, from.max(1), to.min(half));
    }
}

// Pairs `from` to `to` of a transform's pitches and those as far from its
// other end, side by side: the second of each goes backwards.
#[inline(always)]
fn both_ends(of: &mut [Bin], size: usize, from: usize, to: usize) -> (&mut [Bin], &mut [Bin]) {
    let (low, high) = of[..=size].split_at_mut(size / 2 + 1);
    let end = high.len();
    // Pitch `size - k` is `k` from the last of the high ones.
    (&mut low[from..to], &mut high[end - to..end - from])
}

abreast! {
    // The even samples' transform, and the odd's turned to where they
    // stand, from the one both were in.
    fn told_apart(real: &Real, re: &mut [Bin], im: &mut [Bin], from: usize, to: usize) {
        if from >= to {
            return;
        }
        let (re, re_far) = both_ends(re, real.size, from, to);
        let (im, im_far) = both_ends(im, real.size, from, to);
        let len = to - from;
        let (cos, sin) = (&real.cos[from..to], &real.sin[from..to]);
        let (re, re_far) = (&mut re[..len], &mut re_far[..len]);
        let (im, im_far) = (&mut im[..len], &mut im_far[..len]);
        for k in 0..len {
            let j = len - 1 - k;
            let (a, b, c, d) = (re[k], im[k], re_far[j], im_far[j]);
            let (er, ei) = ((a + c) * 0.5, (b - d) * 0.5);
            let (or, oi) = ((b + d) * 0.5, (c - a) * 0.5);
            let (cos, sin) = (cos[k], sin[k]);
            let (xr, xi) = (or * cos + oi * sin, oi * cos - or * sin);
            (re[k], im[k]) = (er + xr, ei + xi);
            (re_far[j], im_far[j]) = (er - xr, xi - ei);
        }
    }
}

abreast! {
    // The other way.
    fn put_together(real: &Real, re: &mut [Bin], im: &mut [Bin], from: usize, to: usize) {
        if from >= to {
            return;
        }
        let (re, re_far) = both_ends(re, real.size, from, to);
        let (im, im_far) = both_ends(im, real.size, from, to);
        let len = to - from;
        let (cos, sin) = (&real.cos[from..to], &real.sin[from..to]);
        let (re, re_far) = (&mut re[..len], &mut re_far[..len]);
        let (im, im_far) = (&mut im[..len], &mut im_far[..len]);
        for k in 0..len {
            let j = len - 1 - k;
            let (p, q, r, s) = (re[k], im[k], re_far[j], im_far[j]);
            let (er, ei) = ((p + r) * 0.5, (q - s) * 0.5);
            let (u, v) = ((p - r) * 0.5, (q + s) * 0.5);
            let (cos, sin) = (cos[k], sin[k]);
            let (or, oi) = (u * cos - v * sin, u * sin + v * cos);
            (re[k], im[k]) = (er - oi, ei + or);
            (re_far[j], im_far[j]) = (er + oi, or - ei);
        }
    }
}

abreast! {
    // A piece of a filter times the block it reaches, onto a sum.
    fn weigh_piece(to: (&mut [Bin], &mut [Bin]), taps: (&[Bin], &[Bin]), seen: (&[Bin], &[Bin])) {
        let len = to.0.len();
        let (sr, si) = (&mut to.0[..len], &mut to.1[..len]);
        let (gr, gi) = (&taps.0[..len], &taps.1[..len]);
        let (xr, xi) = (&seen.0[..len], &seen.1[..len]);
        for k in 0..len {
            sr[k] += gr[k] * xr[k] - gi[k] * xi[k];
            si[k] += gr[k] * xi[k] + gi[k] * xr[k];
        }
    }
}

// The pieces of one size: the filter's taps from `from` on are summed
// `size` at a time by transform. The smallest pieces begin where the
// head ends and their sum is done the moment a block is full. Larger
// ones begin two of their blocks in, which leaves a whole block's time
// to do their sum in: it is done in three goes, on blocks of the
// smallest size `stride` apart, so no one block pays for a long
// transform and no two sizes fall due together.
#[derive(Clone)]
struct Tier {
    size: usize,
    from: usize,
    pieces: usize,
    stride: usize,
    fft: Real,
    // How much of a sum is done each block of the smallest size, for
    // a size too large to be done in three goes: nought for the
    // sizes that are.
    quota: usize,
}

// Pieces over this size have their sums done a little every block
// of the smallest size and not in three goes: a transform this long
// in one go is a tenth of a millisecond, which is most of a small
// buffer. No latency the Mix by band offers has a piece so large,
// so nothing that shipped before this is summed any differently.
const THREE_GOES: usize = 1024;

// How many steps a spread sum is, both filters wanted, by kind: the
// setting down of its two blocks (8), its transform forth, the telling
// apart, the keeping; then for each
// filter the clearing, the weighing, the way home and the handing
// over.
fn spread_len(tier: &Tier, kind: usize) -> usize {
    let (size, bins) = (tier.size, tier.size + 1);
    match kind {
        0 | 6 => tier.fft.fft.steps(),
        1 | 5 => size / 2 + 1,
        2 | 3 => bins,
        4 => tier.pieces * bins,
        8 => size,
        _ => size / 2,
    }
}

// The kind of step `phase` is, and which filter it is for.
fn spread_kind(phase: usize) -> (usize, usize) {
    match phase {
        0 => (8, 0),
        1..SPREAD_OWN => (phase - 1, 0),
        _ => (3 + (phase - SPREAD_OWN) % 5, (phase - SPREAD_OWN) / 5),
    }
}
const SPREAD_END: usize = 14;
// The phases before this are what one beside another does not do itself.
const SPREAD_OWN: usize = 4;

// A filter, cut up for the sum: its first `block` taps as they are,
// newest sample's tap last, and for each size of piece every piece as
// its transform, the lower half and the middle of it.
#[derive(Clone)]
struct Taps {
    head: Vec<f32>,
    re: Vec<Vec<Bin>>,
    im: Vec<Vec<Bin>>,
}

impl Taps {
    fn new(block: usize, tiers: &[Tier]) -> Self {
        let room = |tier: &Tier| vec![0.0; tier.pieces * (tier.size + 1)];
        Self {
            head: vec![0.0; block],
            re: tiers.iter().map(room).collect(),
            im: tiers.iter().map(room).collect(),
        }
    }
}

// What one size of piece adds, for one of the two filters: to each
// sample of the block being played, and of the block to come.
#[derive(Clone)]
struct Sum {
    tail: Vec<f32>,
    coming: Vec<f32>,
    re: Vec<Bin>,
    im: Vec<Bin>,
}

// The next go at a sum.
#[derive(Clone, Copy, PartialEq)]
enum Step {
    Rest,
    Forth,
    Weigh,
    Back,
}

// The transforms of the latest blocks, newest at `at`.
#[derive(Clone)]
struct Seen {
    re: Vec<Bin>,
    im: Vec<Bin>,
    at: usize,
}

// One signal's memory for one size of piece.
#[derive(Clone)]
struct Reach {
    // The block before and the block being filled. Of a size whose sums
    // are spread there are three, filled in turn, since the two before are
    // still being set down as the next fills: to move a block of 32768 up
    // on the one sample was most of a small buffer.
    blocks: Vec<f32>,
    third: usize,
    fill: usize,
    seen: Seen,
    // The two blocks being transformed.
    re: Vec<Bin>,
    im: Vec<Bin>,
    sums: [Sum; 2],
    step: Step,
    // Which of the two filters this sum is being done for.
    wants: [bool; 2],
    turns: usize,
    // Where a sum that is spread has got to: which step, and how far
    // into it.
    at: (usize, usize),
}

// One signal's memory.
#[derive(Clone)]
struct Lane {
    // The dry sound and the difference, to be read as late as the
    // filter is.
    dry: Vec<f32>,
    old: Vec<f32>,
    at: usize,
    // The latest `block` of the difference, kept twice over so they
    // are side by side for the head's sum.
    near: Vec<f32>,
    near_at: usize,
    // How far into a block of the smallest size.
    fill: usize,
    reach: Vec<Reach>,
}

#[derive(Clone)]
pub struct Bands {
    rate: f32,
    // The latency, in samples: half the filter's length. Nought is no
    // filter at all: the plain mix, and bands told apart by `split`.
    half: usize,
    // The head's length, which is the smallest pieces' size.
    block: usize,
    tiers: Vec<Tier>,
    window: Vec<f64>,
    // Where a filter is worked out, oldest tap first, and a border's
    // low-pass on its way there.
    work: Vec<f64>,
    low: Vec<f64>,
    // Two filters: the one in use is `taps[cur]`, and the other is
    // where the next is cut and what is crossed to.
    taps: [Taps; 2],
    cur: usize,
    cross: Cross,
    // What is crossed to, when it is a plain mix and not a filter.
    to_flat: Option<f32>,
    fade_by: f32,
    cut_at_once: usize,
    // Where the cutting of a piece too large for one go has got to.
    cut_at: (usize, usize),
    // Which piece is next of a filter in use while it is given, from
    // one, with the head at nought.
    along: usize,
    // What is in use (or, while crossing, what is crossed to) was
    // made for this, and this is being worked out.
    made: BandMix,
    job: Job,
    doing: BandMix,
    // The mix when nothing needs filtering, eased so a moving Mix
    // does not step.
    flat: Option<f32>,
    split: Box<Split>,
    ease: Smooth,
    level: f32,
    re: Vec<Bin>,
    im: Vec<Bin>,
    lanes: [Lane; LANES],
    // How far into its blocks it starts.
    off: usize,
    // What is not mixed and must wait as long as what is.
    waits: [Vec<f32>; WAITS],
    wait_at: [usize; WAITS],
}

impl Bands {
    /// A mix by band with `ms` of latency: one of `LATENCIES_MS`, or
    /// nought, which is what one band needs and bands told apart with a
    /// turn of phase.
    /// Allocates.
    pub fn new(rate: f32, ms: u32) -> Self {
        let block = ((rate / BLOCKS_A_SECOND) as usize)
            .next_power_of_two()
            .max(SMALLEST_BLOCK);
        Self::with_head(rate, ms, block)
    }

    // The same with a head of the caller's choosing, so a test can
    // have more sizes of piece than any latency here needs.
    fn with_head(rate: f32, ms: u32, block: usize) -> Self {
        let half = (ms as f32 * 0.001 * rate).round() as usize;
        let len = 2 * half + 1;
        let tiers = tiers(block, len);
        let window = (0..len)
            .map(|n| {
                let x = n as f64 / half.max(1) as f64 - 1.0;
                bessel(BETA * (1.0 - x * x).max(0.0).sqrt()) / bessel(BETA)
            })
            .collect();
        let sum = |tier: &Tier| Sum {
            tail: vec![0.0; tier.size],
            coming: vec![0.0; tier.size],
            re: vec![0.0; 2 * tier.size],
            im: vec![0.0; 2 * tier.size],
        };
        let reach = |tier: &Tier| Reach {
            blocks: vec![0.0; if tier.quota > 0 { 3 } else { 2 } * tier.size],
            third: 0,
            fill: 0,
            seen: Seen {
                re: vec![0.0; tier.pieces * (tier.size + 1)],
                im: vec![0.0; tier.pieces * (tier.size + 1)],
                at: 0,
            },
            re: vec![0.0; 2 * tier.size],
            im: vec![0.0; 2 * tier.size],
            sums: [sum(tier), sum(tier)],
            step: Step::Rest,
            wants: [false; 2],
            turns: 0,
            at: (SPREAD_END, 0),
        };
        let lane = || Lane {
            dry: vec![0.0; half.max(1)],
            old: vec![0.0; half.max(1)],
            at: 0,
            near: vec![0.0; 2 * block],
            near_at: 0,
            fill: 0,
            reach: tiers.iter().map(reach).collect(),
        };
        let plain = BandMix::plain(1.0);
        let largest = tiers.last().map_or(block, |tier| tier.size);
        Self {
            rate,
            half,
            block,
            window,
            work: vec![0.0; len],
            low: vec![0.0; len],
            taps: [Taps::new(block, &tiers), Taps::new(block, &tiers)],
            cur: 0,
            cross: Cross::Rest,
            to_flat: None,
            fade_by: 1.0 / (FADE_MS * 0.001 * rate),
            cut_at_once: CUT_AT_ONCE * 2 * (rate / 750.0) as usize,
            cut_at: (0, 0),
            along: 0,
            made: plain,
            job: Job::Idle,
            doing: plain,
            flat: Some(1.0),
            split: Box::new(Split::new(rate)),
            ease: Smooth::new(1.0, 20.0, rate),
            level: 1.0,
            re: vec![0.0; 2 * largest],
            im: vec![0.0; 2 * largest],
            lanes: [lane(), lane()],
            off: 0,
            tiers,
            waits: std::array::from_fn(|_| vec![0.0; half.max(1)]),
            wait_at: [0; WAITS],
        }
    }

    /// The same engine with a filter of the caller's own in place of
    /// bands: `out = dry + G(wet - dry)`, where `G` is the filter whose
    /// tap `n` samples either side of its middle is `tap(n)`. For a
    /// filter with no turn of phase that is too long to sum directly,
    /// which is what this sums cheaply. `tend` is not for it;
    /// `reshape` gives it another filter. Allocates.
    pub fn shaped(rate: f32, ms: u32, tap: impl Fn(usize) -> f64) -> Self {
        let mut bands = Self::new(rate, ms);
        // Never the plain mix: two bands that are not alike stand for
        // "a filter is in use".
        let mut stand_in = BandMix::plain(1.0);
        stand_in.count = 2;
        stand_in.mixes[1] = 0.0;
        bands.made = stand_in;
        bands.flat = None;
        bands.fill_work(tap);
        bands.cut_whole(bands.cur);
        bands
    }

    /// Another filter, made as `shaped` makes one, for the same sound as
    /// one made so: it keeps none of the sound and turns none of it into
    /// pitches, and goes by what the first has of both. Give the first
    /// each sample by `next`, with nothing for the dry sound, and then ask
    /// this one for its own by `next_beside`. The two start together:
    /// `reset_with` whenever the first is reset. Allocates.
    pub fn shaped_beside(rate: f32, ms: u32, tap: impl Fn(usize) -> f64) -> Self {
        let mut bands = Self::shaped(rate, ms, tap);
        for lane in &mut bands.lanes {
            (lane.dry, lane.old, lane.near) = (Vec::new(), Vec::new(), Vec::new());
            for reach in &mut lane.reach {
                (reach.blocks, reach.re, reach.im) = (Vec::new(), Vec::new(), Vec::new());
                (reach.seen.re, reach.seen.im) = (Vec::new(), Vec::new());
            }
        }
        bands
    }

    /// Another filter for one made by `shaped`, crossed to over the
    /// next blocks. Passed over while the last is still being crossed
    /// to: ask again. Never allocates.
    pub fn reshape(&mut self, tap: impl Fn(usize) -> f64) -> bool {
        if self.job != Job::Idle || self.cross != Cross::Rest {
            return false;
        }
        self.fill_work(tap);
        self.doing = self.made;
        (self.job, self.cut_at) = (Job::Cut(0), (0, 0));
        true
    }

    /// Another filter for one made by `shaped`, in use at once and
    /// whole: for before the sound starts. Whatever was being
    /// crossed to is dropped. Never allocates, and is not for the
    /// middle of a sound, where it would step.
    pub fn shape_now(&mut self, tap: impl Fn(usize) -> f64) {
        self.fill_work(tap);
        self.cut_whole(self.cur);
        (self.job, self.cross) = (Job::Idle, Cross::Rest);
    }

    /// The same as `reshape` for a filter too long to hand over in
    /// one go: `reshape_open`, then `reshape_fill` with every tap
    /// from the middle out, in as many parts as wanted, then
    /// `reshape_close`. False from `reshape_open` is "ask again".
    pub fn reshape_open(&mut self) -> bool {
        if self.job != Job::Idle || self.cross != Cross::Rest {
            return false;
        }
        self.job = Job::Given;
        true
    }

    /// Taps `from` on, counted from the filter's middle.
    pub fn reshape_fill(&mut self, from: usize, taps: &[f64]) {
        let half = self.half;
        for (n, value) in taps.iter().enumerate().map(|(i, v)| (from + i, *v)) {
            if n <= half {
                self.work[half - n] = value;
                self.work[half + n] = value;
            }
        }
    }

    /// The same for a filter that is not alike either side of its
    /// middle: tap `from` on, each by how many samples late it is, so
    /// with nothing for the dry sound what comes out is `wet` through
    /// them and no later. There is room for `reach` of them.
    pub fn reshape_fill_late(&mut self, from: usize, taps: &[f32]) {
        let into = self.work.iter_mut().skip(from);
        for (to, tap) in into.zip(taps) {
            *to = *tap as f64;
        }
    }

    /// The same in doubles.
    pub fn reshape_fill_whole(&mut self, from: usize, taps: &[f64]) {
        let into = self.work.iter_mut().skip(from);
        into.zip(taps).for_each(|(to, tap)| *to = *tap);
    }

    /// `shape_now` for a filter that is not alike either side of its
    /// middle: tap `n` is that many samples late, and there are `reach`.
    pub fn shape_whole(&mut self, tap: impl Fn(usize) -> f64) {
        let every = self.work.iter_mut().enumerate();
        every.for_each(|(n, to)| *to = tap(n));
        self.cut_whole(self.cur);
        (self.job, self.cross) = (Job::Idle, Cross::Rest);
    }

    /// Begins a filter that is in use from here on and is still being
    /// given: for before the sound starts, when tap `n` has nothing to
    /// be of until `n` samples in. `reshape_along` has how soon each is
    /// wanted. Whatever was in use or being crossed to is let go of.
    pub fn reshape_early(&mut self) {
        (self.job, self.cross) = (Job::Given, Cross::Rest);
        (self.along, self.cut_at) = (0, (0, 0));
    }

    /// The next of it, a little at a time, of the `given` taps there are
    /// so far. With `smallest` of them before the first sample, and then
    /// as many again every quarter of as many samples, each piece is
    /// there before it is wanted, half a block on or not. True once it
    /// is whole.
    pub fn reshape_along(&mut self, given: usize) -> bool {
        let (into, len) = (self.cur, self.reach());
        if self.along == 0 {
            cut_head(&self.work, &mut self.taps[into]);
            self.along = 1;
        }
        let (mut at, mut cut) = (0, 0);
        for (n, tier) in self.tiers.iter().enumerate() {
            for piece in 0..tier.pieces {
                at += 1;
                if at < self.along {
                    continue;
                }
                let end = (tier.from + (piece + 1) * tier.size).min(len);
                if given < end || cut >= self.cut_at_once {
                    return false;
                }
                let which = (n, tier, piece);
                let (taps, re, im) = (&mut self.taps[into], &mut self.re, &mut self.im);
                if tier.quota > 0 {
                    if cut > 0
                        || !cut_part(
                            &self.work,
                            taps,
                            which,
                            (re, im),
                            &mut self.cut_at,
                            CUT_PART,
                        )
                    {
                        return false;
                    }
                    cut = self.cut_at_once;
                } else {
                    cut_piece(&self.work, taps, which, re, im);
                    cut += 2 * tier.size;
                }
                self.along = at + 1;
            }
        }
        self.job = Job::Idle;
        true
    }

    /// Nothing at all in use from here on: for before the sound starts.
    pub fn reshape_to_none(&mut self) {
        (self.job, self.cross) = (Job::Idle, Cross::Rest);
        let taps = &mut self.taps[self.cur];
        taps.head.fill(0.0);
        for bins in taps.re.iter_mut().chain(&mut taps.im) {
            bins.fill(0.0);
        }
    }

    /// How many samples the smallest piece of a filter is.
    pub fn smallest(&self) -> usize {
        self.block
    }

    /// How many taps there are, the first of them no samples late.
    pub fn reach(&self) -> usize {
        2 * self.half + 1
    }

    /// Whether the last filter it was given is the one in use, with
    /// nothing of the one before it left.
    pub fn has_landed(&self) -> bool {
        self.job == Job::Idle && self.cross == Cross::Rest
    }

    pub fn reshape_close(&mut self) {
        if self.job == Job::Given {
            self.doing = self.made;
            (self.job, self.cut_at) = (Job::Cut(0), (0, 0));
        }
    }

    /// Carries on with a filter `reshape` began. Once a block.
    pub fn shape_on(&mut self) {
        if self.job != Job::Idle {
            self.work_on();
        }
    }

    fn fill_work(&mut self, tap: impl Fn(usize) -> f64) {
        let half = self.half;
        for n in 0..=half {
            let value = tap(half - n);
            self.work[n] = value;
            self.work[2 * half - n] = value;
        }
    }

    // Cuts the whole of the filter worked out into one of the two.
    fn cut_whole(&mut self, into: usize) {
        cut_head(&self.work, &mut self.taps[into]);
        for (n, tier) in self.tiers.iter().enumerate() {
            for piece in 0..tier.pieces {
                cut_piece(
                    &self.work,
                    &mut self.taps[into],
                    (n, tier, piece),
                    &mut self.re,
                    &mut self.im,
                );
            }
        }
    }

    /// The latency, in samples, always: the plugin tells its host this
    /// and makes whatever else it has wait as long.
    pub fn delay(&self) -> usize {
        self.half
    }

    /// For the `n`th of several run side by side: starts it part way into
    /// its blocks, so that their long sums do not all fall due on one
    /// sample. What it sums is the same. Before the sound.
    pub fn stagger(&mut self, n: usize) {
        let largest = self.largest();
        // Steps of the golden ratio round the largest block, which keep
        // any number of them apart in every size of block.
        let along = (n as f64 * 0.618_033_988_749_895).fract();
        self.off = (along * largest as f64) as usize;
        self.reset();
    }

    fn largest(&self) -> usize {
        self.tiers.last().map_or(self.block, |tier| tier.size)
    }

    // How far into its largest block it is.
    fn along(&self) -> usize {
        let lane = &self.lanes[0];
        lane.fill + lane.reach.last().map_or(0, |reach| reach.fill)
    }

    /// `reset`, for one that starts while `first`, the 0th it is staggered
    /// from, has been running: it is as far from that as if it always had.
    pub fn reset_beside(&mut self, first: &Bands) {
        self.reset_to((self.off + first.along()) % self.largest());
    }

    /// `reset`, for one made by `shaped_beside`: it is where `first`, just
    /// reset or not, has got to.
    pub fn reset_with(&mut self, first: &Bands) {
        self.reset_to(first.along());
    }

    /// Forgets the sound, not the settings.
    pub fn reset(&mut self) {
        self.reset_to(self.off);
    }

    fn reset_to(&mut self, along: usize) {
        let fill = along % self.block;
        for lane in &mut self.lanes {
            for kept in [&mut lane.dry, &mut lane.old, &mut lane.near] {
                kept.fill(0.0);
            }
            lane.fill = fill;
            for (tier, reach) in self.tiers.iter().zip(&mut lane.reach) {
                reach.blocks.fill(0.0);
                reach.seen.re.fill(0.0);
                reach.seen.im.fill(0.0);
                // The smallest size counts by `lane.fill`.
                reach.fill = (along - fill) % tier.size;
                reach.step = Step::Rest;
                reach.at = (SPREAD_END, 0);
                for sum in &mut reach.sums {
                    sum.tail.fill(0.0);
                    sum.coming.fill(0.0);
                }
            }
        }
        self.waits.iter_mut().for_each(|wait| wait.fill(0.0));
        self.split.reset();
    }

    /// Whatever else the plugin has that is not mixed here, made to
    /// wait as long as what is: the half it leaves alone, or what the
    /// level going out is matched to. Each such thing has its own
    /// `slot`, under `WAITS`.
    #[inline]
    pub fn wait(&mut self, slot: usize, x: f32) -> f32 {
        if self.half == 0 {
            return x;
        }
        let at = self.wait_at[slot];
        // Wrapped by a compare: a remainder costs more than the rest
        // of this put together.
        self.wait_at[slot] = if at + 1 == self.half { 0 } else { at + 1 };
        std::mem::replace(&mut self.waits[slot][at], x)
    }

    /// Sets it at once, with nothing crossed or eased: for `prepare`,
    /// and for a test that wants the filter and not the way to it.
    /// What the pieces past the head would add from sound already in
    /// it is forgotten, so it is for before the sound, or after
    /// `reset`.
    pub fn start(&mut self, to: BandMix) {
        let to = to.kept(self.rate);
        self.cross = Cross::Rest;
        self.to_flat = None;
        self.flat = to.flat().or((self.half == 0).then_some(0.0));
        if self.half == 0 {
            self.split.start(&to);
        }
        let level = self.flat.unwrap_or(0.0);
        self.ease.snap(level);
        self.level = level;
        if self.half > 0 {
            self.begin(to);
            while self.job != Job::Idle {
                self.work_on();
            }
            // Worked out into the other of the two: that is the one
            // in use from here.
            self.cur ^= 1;
            self.cross = Cross::Rest;
        }
        self.made = to;
        for reach in self.lanes.iter_mut().flat_map(|lane| &mut lane.reach) {
            reach.wants = [true; 2];
            for sum in &mut reach.sums {
                sum.tail.fill(0.0);
                sum.coming.fill(0.0);
            }
        }
    }

    /// Once a block, with what is asked for: notices a change and
    /// works out the filter for it, a little each block, then crosses
    /// to it. One change is crossed to before the next is looked at,
    /// so a border being dragged is followed some ten or twenty times
    /// a second. Never allocates.
    pub fn tend(&mut self, to: BandMix) {
        if self.job != Job::Idle {
            return self.work_on();
        }
        let to = to.kept(self.rate);
        if to == self.made || self.cross != Cross::Rest {
            return;
        }
        if self.half == 0 {
            return self.tend_at_once(to);
        }
        match (self.flat, to.flat()) {
            // From one plain mix to another there is nothing to work
            // out: the easing does it.
            (Some(_), Some(mix)) => {
                self.flat = Some(mix);
                self.made = to;
            }
            // Nor from a filter to a plain mix: it is faded to.
            (None, Some(mix)) => {
                self.to_flat = Some(mix);
                self.cross = Cross::Due;
                self.made = to;
            }
            _ => self.begin(to),
        }
    }

    // With no filter to work out: the bands are eased to, or faded to where
    // there are more of them or fewer.
    fn tend_at_once(&mut self, to: BandMix) {
        let was_plain = self.split.is_plain();
        if !self.split.tend(&to) {
            return;
        }
        if let Some(mix) = to.flat() {
            self.flat = Some(mix);
            if !was_plain {
                self.ease.snap(mix);
            }
        }
        self.made = to;
    }

    fn begin(&mut self, to: BandMix) {
        self.doing = to;
        self.work.fill(0.0);
        self.work[self.half] = to.mixes[to.count - 1] as f64;
        self.job = Job::Border(0);
    }

    // One go at the filter being worked out: a border's low-pass, or
    // a few pieces cut, and at the last the crossing is begun.
    fn work_on(&mut self) {
        let to = self.doing;
        match self.job {
            Job::Idle | Job::Given => {}
            Job::Border(from) => {
                // The next border with a step in mix across it.
                let next = (from..to.count - 1).find(|k| to.mixes[*k] != to.mixes[k + 1]);
                match next {
                    Some(k) => {
                        self.add_border(to.borders[k], (to.mixes[k] - to.mixes[k + 1]) as f64);
                        self.job = Job::Border(k + 1);
                    }
                    None => self.job = Job::Cut(0),
                }
            }
            Job::Cut(from) => {
                let into = self.cur ^ 1;
                if from == 0 {
                    cut_head(&self.work, &mut self.taps[into]);
                }
                // Every size's pieces, one after another, until this
                // go has transformed as much as it may.
                let mut done = 0;
                let mut at = 0;
                let mut cut = 0;
                'tiers: for (n, tier) in self.tiers.iter().enumerate() {
                    for piece in 0..tier.pieces {
                        if at >= from && tier.quota > 0 {
                            // A piece too large to cut in one go is
                            // cut a part at a time, alone in its go.
                            if cut > 0 {
                                break 'tiers;
                            }
                            let whole = cut_part(
                                &self.work,
                                &mut self.taps[into],
                                (n, tier, piece),
                                (&mut self.re, &mut self.im),
                                &mut self.cut_at,
                                CUT_PART,
                            );
                            if whole {
                                done = at + 1;
                            }
                            break 'tiers;
                        }
                        if at >= from {
                            if cut >= self.cut_at_once {
                                break 'tiers;
                            }
                            cut_piece(
                                &self.work,
                                &mut self.taps[into],
                                (n, tier, piece),
                                &mut self.re,
                                &mut self.im,
                            );
                            cut += 2 * tier.size;
                            done = at + 1;
                        }
                        at += 1;
                    }
                }
                let all: usize = self.tiers.iter().map(|tier| tier.pieces).sum();
                self.job = match done.max(from) >= all {
                    true => self.cross_to(to),
                    false => Job::Cut(done.max(from)),
                };
            }
        }
    }

    // The filter worked out is whole and cut: its sums are made ready
    // beside the ones in use, and then it is faded to.
    fn cross_to(&mut self, to: BandMix) -> Job {
        self.made = to;
        self.to_flat = None;
        self.cross = Cross::Warm(2);
        Job::Idle
    }

    // Which of the two filters' sums are wanted now: the one in use,
    // unless that is a plain mix, and the other while it is being
    // made ready or faded to.
    fn wants(&self) -> [bool; 2] {
        let mut wants = [false; 2];
        wants[self.cur] = self.flat.is_none();
        wants[self.cur ^ 1] = self.cross != Cross::Rest && self.to_flat.is_none();
        wants
    }

    // The fade is over: what was crossed to is what is in use.
    fn land(&mut self) {
        match self.to_flat.take() {
            Some(mix) => {
                self.flat = Some(mix);
                self.ease.snap(mix);
                self.level = mix;
            }
            None => {
                self.cur ^= 1;
                self.flat = None;
            }
        }
        self.cross = Cross::Rest;
    }

    /// One frame of one signal: the dry sound and the wet, and what
    /// comes out, `delay()` samples late. Lane 0 goes first.
    #[inline]
    pub fn next(&mut self, lane: usize, dry: f32, wet: f32) -> f32 {
        if lane == 0 {
            if let Some(mix) = self.flat {
                self.level = self.ease.next(mix);
            }
            self.fade_on();
            if !self.split.is_plain() {
                self.split.step();
            }
        }
        let diff = wet - dry;
        if self.half == 0 {
            let plain = dry + diff * self.level;
            return match self.split.is_plain() {
                true => plain,
                false => self.split.next(lane, dry, diff, plain),
            };
        }
        let block = self.block;
        let it = &mut self.lanes[lane];
        // The oldest kept was written as long ago as the filter is
        // late: read it, then write over it.
        let (was, was_diff) = (it.dry[it.at], it.old[it.at]);
        it.dry[it.at] = dry;
        it.old[it.at] = diff;
        it.at = if it.at + 1 == self.half { 0 } else { it.at + 1 };
        let near = it.near_at;
        it.near[near] = diff;
        it.near[near + block] = diff;
        it.near_at = (near + 1) & (block - 1);
        it.reach[0].blocks[block + it.fill] = diff;
        let (fill, level) = (it.fill, self.level);
        let near = &it.near[near + 1..near + 1 + block];
        let reach = &it.reach;
        // What one of the two filters makes of the difference: its
        // head summed here, and what each size of piece adds.
        let filtered = |which: usize, taps: &Taps| {
            reach.iter().fold(dot(&taps.head, near), |sum, reach| {
                sum + reach.sums[which].tail[reach.fill + fill]
            })
        };
        let now = match self.flat {
            // Nothing to filter: the plain mix, as late as the filter
            // would have been.
            Some(_) => was_diff * level,
            None => filtered(self.cur, &self.taps[self.cur]),
        };
        let out = match self.cross {
            Cross::Fade(t) => {
                let next = match self.to_flat {
                    Some(mix) => was_diff * mix,
                    None => filtered(self.cur ^ 1, &self.taps[self.cur ^ 1]),
                };
                was + now + (next - now) * t
            }
            _ => was + now,
        };
        it.fill += 1;
        if it.fill == block {
            self.turn(lane, None);
        } else if it.fill == (1 + 2 * lane) * block / 4 {
            // The large pieces' sums are done away from the end of
            // a block, where the small ones' are, and each signal's
            // at its own time: a quarter of the way through for the
            // first and three quarters for the second.
            self.spread_on(lane, None);
        }
        out
    }

    // One frame more of a crossing, if there is one.
    #[inline]
    fn fade_on(&mut self) {
        match self.cross {
            Cross::Due => self.cross = Cross::Fade(0.0),
            Cross::Fade(t) if t + self.fade_by >= 1.0 => self.land(),
            Cross::Fade(t) => self.cross = Cross::Fade(t + self.fade_by),
            _ => {}
        }
    }

    /// One frame of what this filter, made by `shaped_beside`, makes of
    /// the sound `first` was just given for the same `lane`, `delay()`
    /// samples late.
    #[inline]
    pub fn next_beside(&mut self, first: &Bands, lane: usize) -> f32 {
        if lane == 0 {
            self.fade_on();
        }
        let block = self.block;
        let (it, of) = (&mut self.lanes[lane], &first.lanes[lane]);
        // Its latest is written, and it has moved on from there.
        let from = (of.near_at + block - 1) & (block - 1);
        let near = &of.near[from + 1..from + 1 + block];
        let (fill, reach) = (it.fill, &it.reach);
        let filtered = |which: usize| {
            reach
                .iter()
                .fold(dot(&self.taps[which].head, near), |sum, reach| {
                    sum + reach.sums[which].tail[reach.fill + fill]
                })
        };
        let now = filtered(self.cur);
        let out = match self.cross {
            Cross::Fade(t) => now + (filtered(self.cur ^ 1) - now) * t,
            _ => now,
        };
        it.fill += 1;
        if it.fill == block {
            self.turn(lane, Some(of));
        } else if it.fill == (1 + 2 * lane) * block / 4 {
            self.spread_on(lane, Some(of));
        }
        out
    }

    // A block of the smallest size is full. Its transform is kept and
    // what the smallest pieces add to the next block is summed; the
    // block is handed on to the larger sizes, and whichever of them
    // has a go at its sum due takes it.
    //
    // For one beside another, `of` is that one's memory of the signal: it
    // has taken this block already, and its transforms are these.
    fn turn(&mut self, lane: usize, of: Option<&Lane>) {
        let wants = self.wants();
        let block = self.block;
        let it = &mut self.lanes[lane];
        it.fill = 0;
        let (first, rest) = it.reach.split_first_mut().expect("one size at least");
        for (tier, reach) in self.tiers[1..].iter().zip(rest.iter_mut()) {
            if of.is_none() {
                let at = match tier.quota {
                    0 => tier.size,
                    _ => reach.third * tier.size,
                } + reach.fill;
                reach.blocks[at..at + block].copy_from_slice(&first.blocks[block..]);
            }
            reach.fill += block;
        }
        let tier = &self.tiers[0];
        if of.is_none() {
            take(first, tier);
            forth(first, tier);
        }
        for (which, wanted) in wants.into_iter().enumerate() {
            if wanted {
                let seen = of.map_or(&first.seen, |of| &of.reach[0].seen);
                let sum = &mut first.sums[which];
                weigh(seen, sum, tier, &self.taps[which], 0);
                back(&mut first.sums[which], tier, true);
            }
        }
        let mut full = self.tiers.len() == 1;
        for (n, (tier, reach)) in self.tiers.iter().zip(it.reach.iter_mut()).enumerate() {
            if n == 0 {
                continue;
            }
            let of = of.map(|of| &of.reach[n]);
            full = reach.fill == tier.size;
            if full && tier.quota > 0 {
                // Never left undone: it is done by three quarters of
                // the way, and this is for the case that cannot be.
                spread(reach, of, tier, &self.taps, n, usize::MAX);
            }
            if full {
                // What was summed for the block now beginning is
                // ready, and the block now full is next to be summed.
                for sum in &mut reach.sums {
                    std::mem::swap(&mut sum.tail, &mut sum.coming);
                }
                if tier.quota > 0 {
                    reach.third = (reach.third + 1) % 3;
                } else if of.is_none() {
                    take(reach, tier);
                }
                reach.fill = 0;
                reach.step = Step::Forth;
                reach.wants = wants;
                reach.turns = 0;
                reach.at = (0, 0);
            }
            if tier.quota > 0 {
                continue;
            }
            if reach.step == Step::Rest {
                continue;
            }
            if reach.turns % tier.stride == tier.stride - 1 {
                match reach.step {
                    Step::Rest => {}
                    Step::Forth => {
                        if of.is_none() {
                            forth(reach, tier);
                        }
                        reach.step = Step::Weigh;
                    }
                    Step::Weigh => {
                        for (which, wanted) in reach.wants.into_iter().enumerate() {
                            if wanted {
                                let seen = of.map_or(&reach.seen, |of| &of.seen);
                                let sum = &mut reach.sums[which];
                                weigh(seen, sum, tier, &self.taps[which], n);
                            }
                        }
                        reach.step = Step::Back;
                    }
                    Step::Back => {
                        for (which, wanted) in reach.wants.into_iter().enumerate() {
                            if wanted {
                                back(&mut reach.sums[which], tier, false);
                            }
                        }
                        reach.step = Step::Rest;
                    }
                }
            }
            reach.turns += 1;
        }
        // `full` is now whether the largest size's block was.
        if lane == 0
            && full
            && let Cross::Warm(left) = self.cross
        {
            self.cross = match left {
                0 | 1 => Cross::Due,
                _ => Cross::Warm(left - 1),
            };
        }
    }

    // A block's worth more of the sums that are spread.
    fn spread_on(&mut self, lane: usize, of: Option<&Lane>) {
        let reaches = self.lanes[lane].reach.iter_mut();
        for (n, (tier, reach)) in self.tiers.iter().zip(reaches).enumerate() {
            let of = of.map(|of| &of.reach[n]);
            // One beside another waits until that has the block's
            // transform, which is the first of what it does.
            if tier.quota > 0 && of.is_none_or(|of| of.at.0 >= SPREAD_OWN) {
                spread(reach, of, tier, &self.taps, n, tier.quota);
            }
        }
    }

    // Adds to `work`, oldest tap first, the low-pass of the border at
    // `hz`, weighed by the step in mix across it. With the top band's
    // mix at the middle, the borders' low-passes are the whole filter.
    fn add_border(&mut self, hz: f32, step: f64) {
        let (half, len) = (self.half, 2 * self.half + 1);
        let turn = std::f64::consts::TAU * hz as f64 / self.rate as f64;
        // Alike either side of the middle, so half is worked out.
        for n in 0..half {
            let t = (half - n) as f64;
            self.low[n] = (turn * t).sin() / (std::f64::consts::PI * t) * self.window[n];
        }
        self.low[half] = turn / std::f64::consts::PI;
        // Scaled to pass the lowest note whole.
        let whole = 2.0 * self.low[..half].iter().sum::<f64>() + self.low[half];
        let by = step / whole;
        for n in 0..=half {
            self.work[n] += by * self.low[n];
        }
        for n in half + 1..len {
            self.work[n] += by * self.low[len - 1 - n];
        }
    }
}

// The sizes of piece a filter `len` long is summed in, after a head
// of `block` taps: each size `GROW` times the one before, and each
// taking over two of its own blocks in.
fn tiers(block: usize, len: usize) -> Vec<Tier> {
    let mut tiers = Vec::new();
    let (mut size, mut from, mut stride) = (block, block, 1);
    loop {
        let larger = size * GROW;
        let until = len.min(2 * larger);
        let mut tier = Tier {
            size,
            from,
            pieces: until.saturating_sub(from).div_ceil(size).max(1),
            stride,
            fft: Real::new(size),
            quota: 0,
        };
        if size > THREE_GOES {
            // All of it within three quarters of the blocks there
            // are before it is wanted.
            let all: usize = (0..SPREAD_END)
                .map(|phase| spread_len(&tier, spread_kind(phase).0))
                .sum();
            tier.quota = all.div_ceil((3 * (size / block) / 4).max(1));
        }
        tiers.push(tier);
        if until >= len {
            return tiers;
        }
        stride = if tiers.len() == 1 { 1 } else { stride * GROW };
        (size, from) = (larger, until);
    }
}

// The two blocks a signal has for one size, set down to be
// transformed, and the later of them moved up to be the earlier.
fn take(reach: &mut Reach, tier: &Tier) {
    let pairs = reach.blocks.chunks_exact(2);
    for ((re, im), pair) in reach.re.iter_mut().zip(&mut reach.im).zip(pairs) {
        (*re, *im) = (pair[0] as Bin, pair[1] as Bin);
    }
    reach.blocks.copy_within(tier.size.., 0);
}

// The transform of the two blocks taken, kept as the newest seen.
fn forth(reach: &mut Reach, tier: &Tier) {
    tier.fft.forth(&mut reach.re, &mut reach.im);
    let bins = tier.size + 1;
    let seen = &mut reach.seen;
    seen.at = (seen.at + 1) % tier.pieces;
    let at = seen.at * bins;
    seen.re[at..at + bins].copy_from_slice(&reach.re[..bins]);
    seen.im[at..at + bins].copy_from_slice(&reach.im[..bins]);
}

// As much as `most` steps more of a sum that is spread: the same
// sums as `forth`, `weigh` and `back` do in three goes, in the same
// order, a little at a time. True once it is all done. For one beside
// another, `of` is that one's memory, whose transforms these are.
fn spread(
    reach: &mut Reach,
    of: Option<&Reach>,
    tier: &Tier,
    taps: &[Taps; 2],
    n: usize,
    most: usize,
) -> bool {
    let (size, bins, pieces) = (tier.size, tier.size + 1, tier.pieces);
    let mut left = most;
    loop {
        let (phase, pos) = reach.at;
        if phase >= SPREAD_END {
            return true;
        }
        let (kind, which) = spread_kind(phase);
        let len = match phase < SPREAD_OWN {
            true if of.is_some() => 0,
            false if !reach.wants[which] => 0,
            _ => spread_len(tier, kind),
        };
        if pos >= len {
            reach.at = (phase + 1, 0);
            continue;
        }
        if left == 0 {
            return false;
        }
        let to = pos + left.min(len - pos);
        match kind {
            // The two blocks before the one being filled, the earlier first.
            8 => {
                let half = size / 2;
                let from = |third: usize| (reach.third + third) % 3 * size;
                let (earlier, later) = (from(1), from(2));
                for (first, last, block) in [(0, half, earlier), (half, size, later)] {
                    let (a, b) = (pos.max(first), to.min(last));
                    if a >= b {
                        continue;
                    }
                    let pairs = &reach.blocks[block + 2 * (a - first)..block + 2 * (b - first)];
                    let parts = reach.re[a..b].iter_mut().zip(&mut reach.im[a..b]);
                    for ((re, im), pair) in parts.zip(pairs.chunks_exact(2)) {
                        (*re, *im) = (pair[0] as Bin, pair[1] as Bin);
                    }
                }
            }
            0 => tier
                .fft
                .fft
                .part(&mut reach.re, &mut reach.im, false, pos, to),
            1 => tier.fft.untangle(&mut reach.re, &mut reach.im, pos, to),
            2 => {
                let seen = &mut reach.seen;
                if pos == 0 {
                    seen.at = (seen.at + 1) % pieces;
                }
                let at = seen.at * bins;
                seen.re[at + pos..at + to].copy_from_slice(&reach.re[pos..to]);
                seen.im[at + pos..at + to].copy_from_slice(&reach.im[pos..to]);
            }
            3 => {
                let sum = &mut reach.sums[which];
                sum.re[pos..to].fill(0.0);
                sum.im[pos..to].fill(0.0);
            }
            4 => {
                let sum = &mut reach.sums[which];
                let from = of.map_or(&reach.seen, |of| &of.seen);
                let mut i = pos;
                while i < to {
                    let (piece, first) = (i / bins, i % bins);
                    let last = (first + (to - i)).min(bins);
                    let seen = ((from.at + pieces - piece) % pieces) * bins;
                    let at = piece * bins;
                    let (gr, gi) = (
                        &taps[which].re[n][at..at + bins],
                        &taps[which].im[n][at..at + bins],
                    );
                    let (xr, xi) = (&from.re[seen..seen + bins], &from.im[seen..seen + bins]);
                    weigh_piece(
                        wide(),
                        (&mut sum.re[first..last], &mut sum.im[first..last]),
                        (&gr[first..last], &gi[first..last]),
                        (&xr[first..last], &xi[first..last]),
                    );
                    i += last - first;
                }
            }
            5 => {
                let sum = &mut reach.sums[which];
                tier.fft.tangle(&mut sum.re, &mut sum.im, pos, to);
            }
            6 => {
                let sum = &mut reach.sums[which];
                tier.fft.fft.part(&mut sum.re, &mut sum.im, true, pos, to);
            }
            _ => {
                let sum = &mut reach.sums[which];
                let (half, scale) = (size / 2, 1.0 / size as Bin);
                for j in pos..to {
                    sum.coming[2 * j] = (sum.re[half + j] * scale) as f32;
                    sum.coming[2 * j + 1] = (sum.im[half + j] * scale) as f32;
                }
            }
        }
        left -= to - pos;
        reach.at = (phase, to);
    }
}

// Every piece of one filter times the block it reaches, added up.
fn weigh(seen: &Seen, sum: &mut Sum, tier: &Tier, taps: &Taps, n: usize) {
    let (bins, pieces, from, wide) = (tier.size + 1, tier.pieces, seen, wide());
    let (sr, si) = (&mut sum.re[..bins], &mut sum.im[..bins]);
    sr.fill(0.0);
    si.fill(0.0);
    for piece in 0..pieces {
        // Piece `piece` of the filter meets the block that many back.
        let seen = ((from.at + pieces - piece) % pieces) * bins;
        let at = piece * bins;
        let (gr, gi) = (&taps.re[n][at..at + bins], &taps.im[n][at..at + bins]);
        let (xr, xi) = (&from.re[seen..seen + bins], &from.im[seen..seen + bins]);
        weigh_piece(wide, (&mut *sr, &mut *si), (gr, gi), (xr, xi));
    }
}

// The sum brought home: what these pieces add to each sample of a
// block, the one beginning now or the one after.
fn back(sum: &mut Sum, tier: &Tier, now: bool) {
    tier.fft.back(&mut sum.re, &mut sum.im);
    let (half, scale) = (tier.size / 2, 1.0 / tier.size as Bin);
    let into = if now { &mut sum.tail } else { &mut sum.coming };
    // The later of the two blocks: its even samples are the real
    // parts' upper half, and its odd the imaginary's.
    let pairs = sum.re[half..tier.size].iter().zip(&sum.im[half..tier.size]);
    for (to, (even, odd)) in into.chunks_exact_mut(2).zip(pairs) {
        (to[0], to[1]) = ((*even * scale) as f32, (*odd * scale) as f32);
    }
}

// How many steps of cutting a large piece are done in one go.
const CUT_PART: usize = 4096;

// As much as `most` steps more of cutting one piece too large to cut
// in one go: the same as `cut_piece`, a part at a time. True once
// the piece is cut.
fn cut_part(
    work: &[f64],
    into: &mut Taps,
    (n, tier, piece): (usize, &Tier, usize),
    (re, im): (&mut [Bin], &mut [Bin]),
    at: &mut (usize, usize),
    most: usize,
) -> bool {
    let (size, bins) = (tier.size, tier.size + 1);
    let tap = |i: usize| {
        work.get(tier.from + piece * size + i)
            .copied()
            .unwrap_or(0.0) as Bin
    };
    let mut left = most;
    loop {
        let (phase, pos) = *at;
        let len = match phase {
            0 => size,
            1 => tier.fft.fft.steps(),
            2 => size / 2 + 1,
            3 => bins,
            _ => {
                *at = (0, 0);
                return true;
            }
        };
        if pos >= len {
            *at = (phase + 1, 0);
            continue;
        }
        if left == 0 {
            return false;
        }
        let to = pos + left.min(len - pos);
        match phase {
            0 => {
                for i in pos..to {
                    (re[i], im[i]) = match i < size / 2 {
                        true => (tap(2 * i), tap(2 * i + 1)),
                        false => (0.0, 0.0),
                    };
                }
            }
            1 => tier.fft.fft.part(re, im, false, pos, to),
            2 => tier.fft.untangle(re, im, pos, to),
            _ => {
                let start = piece * bins;
                into.re[n][start + pos..start + to].copy_from_slice(&re[pos..to]);
                into.im[n][start + pos..start + to].copy_from_slice(&im[pos..to]);
            }
        }
        left -= to - pos;
        *at = (phase, to);
    }
}

// The head of a filter given oldest tap first: its first `block` taps.
// Tap `n` is for the sample `n` back, so the newest is last.
fn cut_head(work: &[f64], into: &mut Taps) {
    let block = into.head.len();
    for n in 0..block {
        into.head[block - 1 - n] = work.get(n).copied().unwrap_or(0.0) as f32;
    }
}

// One piece of a filter past its head, as its transform.
fn cut_piece(
    work: &[f64],
    into: &mut Taps,
    (n, tier, piece): (usize, &Tier, usize),
    re: &mut [Bin],
    im: &mut [Bin],
) {
    let (size, bins) = (tier.size, tier.size + 1);
    // The piece and then as much of nothing, even taps and odd apart.
    let tap = |i: usize| {
        work.get(tier.from + piece * size + i)
            .copied()
            .unwrap_or(0.0) as Bin
    };
    for n in 0..size / 2 {
        (re[n], im[n]) = (tap(2 * n), tap(2 * n + 1));
    }
    re[size / 2..size].fill(0.0);
    im[size / 2..size].fill(0.0);
    tier.fft.forth(re, im);
    into.re[n][piece * bins..(piece + 1) * bins].copy_from_slice(&re[..bins]);
    into.im[n][piece * bins..(piece + 1) * bins].copy_from_slice(&im[..bins]);
}

// The modified Bessel function of the first kind, order nought, for
// the window.
pub(crate) fn bessel(x: f64) -> f64 {
    let mut term = 1.0;
    let mut sum = 1.0;
    for k in 1..40 {
        term *= (x / (2.0 * k as f64)).powi(2);
        sum += term;
    }
    sum
}

#[cfg(test)]
mod tests {
    use super::*;

    const RATE: f32 = 48_000.0;

    // One of the sums, by whether it is done four at a time.
    #[cfg(target_arch = "x86_64")]
    type Way<'a> = dyn Fn(bool, &mut [Bin], &mut [Bin]) + 'a;

    // The sums as any processor does them and as one that does four at once,
    // on the same numbers: the same to the last bit, so a sound is too.
    #[test]
    #[cfg(target_arch = "x86_64")]
    fn four_at_once_is_the_same_to_the_last_bit() {
        if !wide() {
            println!("this processor does two at once: nothing to hold it to");
            return;
        }
        let noise = |seed: u64, len: usize| {
            let mut at = seed;
            (0..len)
                .map(|_| {
                    at = at.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1);
                    (at >> 11) as Bin / (1u64 << 52) as Bin - 1.0
                })
                .collect::<Vec<Bin>>()
        };
        let bits = |x: &[Bin]| x.iter().map(|x| x.to_bits()).collect::<Vec<_>>();
        for size in [4usize, 8, 16, 32, 64, 256, 512, 2048, 4096] {
            let (fft, real) = (Fft::new(size), Real::new(size));
            let (re, im) = (
                noise(size as u64, size + 1),
                noise(7 + size as u64, size + 1),
            );
            let same = |what: &str, go: &Way| {
                let [plain, wide] = [false, true].map(|wide| {
                    let (mut re, mut im) = (re.clone(), im.clone());
                    go(wide, &mut re, &mut im);
                    (bits(&re), bits(&im))
                });
                assert!(plain == wide, "{what} of {size}");
            };
            for back in [false, true] {
                same("the whole", &|wide, re, im| {
                    whole_of(wide, &fft, re, im, back)
                });
                same("a part at a time", &|wide, re, im| {
                    let steps = fft.steps();
                    (0..steps)
                        .step_by(7)
                        .for_each(|k| part_of(wide, &fft, re, im, back, k, (k + 7).min(steps)));
                });
            }
            for (from, to) in [(1, size / 2), (1, 2), (size / 4, size / 2)] {
                same("told apart", &|wide, re, im| {
                    told_apart(wide, &real, re, im, from, to)
                });
                same("put together", &|wide, re, im| {
                    put_together(wide, &real, re, im, from, to)
                });
            }
            let taps = (noise(11, size + 1), noise(12, size + 1));
            let seen = (noise(13, size + 1), noise(14, size + 1));
            same("weighed", &|wide, re, im| {
                weigh_piece(wide, (re, im), (&taps.0, &taps.1), (&seen.0, &seen.1))
            });
        }
    }

    fn four(mixes: [f32; 4]) -> BandMix {
        BandMix {
            count: 4,
            borders: [120.0, 800.0, 5000.0, 0.0, 0.0],
            mixes: [mixes[0], mixes[1], mixes[2], mixes[3], 0.0, 0.0],
            at_once: false,
        }
    }

    fn tone(hz: f32, i: usize) -> f32 {
        (std::f32::consts::TAU * hz * i as f32 / RATE).sin()
    }

    // How loud a tone at `hz` comes out when the wet sound is silence:
    // one less the mix there.
    fn kept_at(bands: &mut Bands, hz: f32) -> f32 {
        bands.reset();
        let n = 24_000;
        (0..n).fold(0.0f32, |top, i| {
            let out = bands.next(0, tone(hz, i), 0.0);
            if i > n / 2 { top.max(out.abs()) } else { top }
        })
    }

    #[test]
    fn every_band_at_nought_is_the_dry_sound_to_the_sample() {
        let mut bands = Bands::new(RATE, 20);
        bands.start(four([0.0; 4]));
        let late = bands.delay();
        assert_eq!(late, 960);
        let dry: Vec<f32> = (0..4000).map(|i| tone(310.0, i) * 0.7).collect();
        let out: Vec<f32> = dry.iter().map(|d| bands.next(0, *d, d * d - 0.3)).collect();
        assert_eq!(out[late..], dry[..dry.len() - late]);
    }

    #[test]
    fn every_band_alike_is_the_plain_mix() {
        let mut bands = Bands::new(RATE, 20);
        bands.start(four([0.37; 4]));
        let late = bands.delay();
        let dry: Vec<f32> = (0..4000).map(|i| tone(310.0, i) * 0.7).collect();
        let wet: Vec<f32> = dry.iter().map(|d| (d * 3.0).tanh()).collect();
        for i in 0..dry.len() {
            let out = bands.next(0, dry[i], wet[i]);
            if i >= late {
                let want = dry[i - late] + (wet[i - late] - dry[i - late]) * 0.37;
                assert!((out - want).abs() < 1e-6, "{i}: {out} for {want}");
            }
        }
    }

    #[test]
    fn each_band_holds_the_mix_it_was_given() {
        let cases: [[f32; 4]; 3] = [
            [1.0, 0.0, 1.0, 0.0],
            [0.2, 1.0, 0.6, 0.0],
            [1.0, 0.5, 1.0, 1.0],
        ];
        for mixes in cases {
            let mut bands = Bands::new(RATE, 20);
            bands.start(four(mixes));
            for (hz, mix) in [45.0, 400.0, 2500.0, 12_000.0].into_iter().zip(mixes) {
                // With the wet sound silent, what is left of the dry
                // is one less the mix: gone, where the mix is whole.
                let kept = kept_at(&mut bands, hz);
                assert!(
                    (kept - (1.0 - mix)).abs() < 0.002,
                    "{mixes:?}, {hz} Hz: {kept}"
                );
            }
        }
    }

    #[test]
    fn a_sound_the_plugin_did_not_change_comes_out_as_it_went_in() {
        // Wet and dry alike, bands as unlike as they can be: there is
        // no difference to filter, so no border can be heard.
        let mut bands = Bands::new(RATE, 20);
        bands.start(four([1.0, 0.0, 1.0, 0.0]));
        let late = bands.delay();
        for hz in [60.0, 120.0, 800.0, 5000.0] {
            bands.reset();
            let out: Vec<f32> = (0..6000)
                .map(|i| bands.next(0, tone(hz, i), tone(hz, i)))
                .collect();
            let off = (late..6000).fold(0.0f32, |off, i| {
                off.max((out[i] - tone(hz, i - late)).abs())
            });
            assert_eq!(off, 0.0, "{hz} Hz");
        }
    }

    #[test]
    fn no_setting_lifts_what_was_changed_above_what_was_set() {
        // The whole of the filter's gain, by its taps: with every
        // band at one or under, what it passes is never much over one.
        let mut bands = Bands::new(RATE, 20);
        bands.start(four([1.0, 0.0, 1.0, 0.0]));
        for hz in [30.0, 100.0, 125.0, 700.0, 850.0, 4800.0, 5300.0, 15_000.0] {
            // The wet sound alone: what comes out is the mix there.
            bands.reset();
            let top = (0..24_000).fold(0.0f32, |top, i| {
                let out = bands.next(0, 0.0, tone(hz, i));
                if i > 12_000 { top.max(out.abs()) } else { top }
            });
            assert!(top < 1.002, "{hz} Hz: {top}");
        }
    }

    #[test]
    fn a_change_is_crossed_to_with_no_jump() {
        let mut bands = Bands::new(RATE, 20);
        bands.start(BandMix::plain(1.0));
        let to = four([1.0, 0.0, 1.0, 0.0]);
        // A steady tone in the band that is to be turned off, dry
        // silence: it must fade, with no jump on the way.
        let (mut last, mut jump, mut end) = (0.0f32, 0.0f32, 0.0f32);
        for block in 0..100 {
            bands.tend(to);
            for i in 0..64 {
                let out = bands.next(0, 0.0, tone(400.0, block * 64 + i));
                jump = jump.max((out - last).abs());
                last = out;
                if block >= 90 {
                    end = end.max(out.abs());
                }
            }
        }
        // A 400 Hz tone at full scale moves 0.052 a sample.
        assert!(jump < 0.06, "a jump of {jump}");
        assert!(end < 0.002, "still {end} of it");
        // And back to one band it is the plain mix again, filtering
        // nothing.
        for _ in 0..100 {
            bands.tend(BandMix::plain(1.0));
            (0..64).for_each(|_| {
                bands.next(0, 0.0, 0.5);
            });
        }
        assert_eq!(bands.flat, Some(1.0));
        assert_eq!(bands.next(0, 0.0, 0.5), 0.5);
    }

    #[test]
    fn borders_are_kept_in_order_and_no_band_too_narrow() {
        let wild = BandMix {
            count: 4,
            borders: [5000.0, 10.0, 30_000.0, 0.0, 0.0],
            mixes: [2.0, -1.0, 0.5, 0.5, 0.0, 0.0],
            at_once: false,
        }
        .kept(RATE);
        assert_eq!(wild.borders[..3], [5000.0, 5050.0, 20_000.0]);
        assert_eq!(wild.mixes[..4], [1.0, 0.0, 0.5, 0.5]);
        // Borders asked for past the top still leave each band its room.
        let high = BandMix {
            count: 3,
            borders: [30_000.0, 30_000.0, 0.0, 0.0, 0.0],
            mixes: [0.0; 6],
            at_once: false,
        }
        .kept(RATE);
        assert_eq!(high.borders[..2], [19_950.0, 20_000.0]);
    }

    #[test]
    fn the_two_lanes_keep_their_own_sound() {
        let mut bands = Bands::new(RATE, 20);
        bands.start(four([1.0, 0.0, 1.0, 0.0]));
        let late = bands.delay();
        let out: Vec<(f32, f32)> = (0..3000)
            .map(|i| {
                (
                    bands.next(0, tone(400.0, i), tone(400.0, i)),
                    bands.next(1, 0.25, 0.25),
                )
            })
            .collect();
        // Wet and dry alike: the dry sound, whatever the bands.
        assert!((out[2999].0 - tone(400.0, 2999 - late)).abs() < 1e-6);
        assert_eq!(out[2999].1, 0.25);
    }

    #[test]
    fn the_sum_in_pieces_is_the_filter_tap_for_tap() {
        // One sample of difference in: what comes out is the filter
        // itself, head and every piece of every size in its place, to
        // what a sample can hold. The transforms are worked in
        // doubles for this: in singles it was right to 2e-6 and no
        // nearer.
        // The last has a head so short that there are three sizes.
        let heads = [
            (44_100.0, None),
            (RATE, None),
            (192_000.0, None),
            (RATE, Some(16)),
        ];
        for (rate, head) in heads {
            for ms in LATENCIES_MS {
                let mut bands = match head {
                    Some(head) => Bands::with_head(rate, ms, head),
                    None => Bands::new(rate, ms),
                };
                bands.start(four([0.2, 1.0, 0.6, 0.0]));
                let taps = bands.work.clone();
                // Not on a block's edge, so the pieces must line up.
                for _ in 0..37 {
                    bands.next(0, 0.0, 0.0);
                }
                let out: Vec<f32> = (0..taps.len() + 64)
                    .map(|i| bands.next(0, 0.0, if i == 0 { 1.0 } else { 0.0 }))
                    .collect();
                for (n, tap) in taps.iter().enumerate() {
                    assert!(
                        (out[n] as f64 - tap).abs() < 2e-8,
                        "{rate} Hz, {ms} ms, tap {n}: {} for {tap}",
                        out[n]
                    );
                }
                assert!(
                    out[taps.len()..].iter().all(|x| x.abs() < 2e-8),
                    "{rate} Hz, {ms} ms: it rings on"
                );
            }
        }
    }

    #[test]
    fn started_part_way_into_its_blocks_it_is_the_same_filter() {
        for ms in [40, 85, 340] {
            let mut taps = Vec::new();
            for n in 0..6 {
                let tap = |i: usize| if i < 900 { 1.0 / (i + 1) as f64 } else { 0.0 };
                let mut bands = Bands::shaped(RATE, ms, tap);
                bands.stagger(n);
                let out: Vec<[f32; 2]> = (0..2 * bands.delay() + 2000)
                    .map(|i| {
                        let x = if i == 0 { 1.0 } else { 0.0 };
                        [bands.next(0, 0.0, x), bands.next(1, 0.0, -x)]
                    })
                    .collect();
                if n == 0 {
                    taps = out.clone();
                    assert!((taps[bands.delay()][0] - 1.0).abs() < 1e-6);
                }
                for (i, (is, want)) in out.iter().zip(&taps).enumerate() {
                    let off = (is[0] - want[0]).abs().max((is[1] - want[1]).abs());
                    assert!(off < 1e-7, "{ms} ms, the {n}th, sample {i}: {off}");
                }
            }
        }
    }

    #[test]
    fn one_beside_another_is_the_filter_it_would_be_alone() {
        // To the bit, both signals, through a change of filter and with
        // sums of every size, some of them spread.
        let noise = |i: usize| ((i * 7919 + i * i * 31) % 2003) as f32 / 1001.5 - 1.0;
        for (rate, ms) in [(48_000.0, 85), (96_000.0, 340)] {
            let wide = |by: f64| move |n: usize| by * (-(n as f64) / 900.0).exp();
            let mut first = Bands::shaped(rate, ms, wide(0.001));
            let mut alone = Bands::shaped(rate, ms, wide(0.002));
            let mut beside = Bands::shaped_beside(rate, ms, wide(0.002));
            first.stagger(3);
            alone.stagger(3);
            beside.reset_with(&first);
            let len = 5 * first.delay();
            let mut loudest = 0.0f32;
            for i in 0..len {
                if i == len / 3 {
                    assert!(alone.reshape(wide(-0.003)) && beside.reshape(wide(-0.003)));
                }
                if i % 512 == 0 {
                    alone.shape_on();
                    beside.shape_on();
                }
                for lane in 0..2 {
                    let x = noise(i + lane * 977);
                    first.next(lane, 0.0, x);
                    let (a, b) = (alone.next(lane, 0.0, x), beside.next_beside(&first, lane));
                    assert_eq!(a.to_bits(), b.to_bits(), "{rate}, {lane}, {i}: {a} {b}");
                    loudest = loudest.max(a.abs());
                }
            }
            assert!(alone.has_landed() && loudest > 0.01, "{loudest}");
            // Put back in step while the first runs on, it is the same
            // again as soon as what it left out has gone by.
            for i in 0..len {
                if i == 777 {
                    beside.reset_with(&first);
                }
                for lane in 0..2 {
                    let x = noise(i + 31 + lane * 977);
                    first.next(lane, 0.0, x);
                    let (a, b) = (alone.next(lane, 0.0, x), beside.next_beside(&first, lane));
                    if i > 777 + 3 * first.delay() {
                        assert_eq!(a.to_bits(), b.to_bits(), "{rate}, {lane}, {i}: {a} {b}");
                    }
                }
            }
        }
    }

    #[test]
    fn one_that_starts_late_keeps_its_distance_from_the_first() {
        for ms in [40, 85, 680] {
            let all = || {
                [0, 1, 2, 3].map(|n| {
                    let mut bands = Bands::shaped(RATE, ms, |_| 0.0);
                    bands.stagger(n);
                    bands
                })
            };
            let (mut running, mut late) = (all(), all());
            let places = |all: &[Bands; 4]| [0, 1, 2, 3].map(|n: usize| all[n].along());
            let apart = places(&running);
            for (n, along) in apart.iter().enumerate() {
                assert!(!apart[..n].contains(along), "{ms} ms: {apart:?}");
            }
            for _ in 0..12_345 {
                for bands in running.iter_mut().chain(late.first_mut()) {
                    bands.next(0, 0.0, 0.0);
                    bands.next(1, 0.0, 0.0);
                }
            }
            let (first, rest) = late.split_first_mut().expect("four");
            for bands in rest {
                bands.reset_beside(first);
            }
            assert_eq!(places(&late), places(&running), "{ms} ms");
        }
    }

    #[test]
    fn a_transform_done_a_part_at_a_time_is_the_transform_to_the_last_bit() {
        for size in [64usize, 512, 4096] {
            let fft = Fft::new(size);
            let wave = |i: usize| (((i * 7919) % 1013) as Bin / 506.5) - 1.0;
            for back in [false, true] {
                let (mut re, mut im): (Vec<Bin>, Vec<Bin>) = (
                    (0..size).map(wave).collect(),
                    (0..size).map(|i| wave(i + 17)).collect(),
                );
                let (mut pr, mut pi) = (re.clone(), im.clone());
                fft.run(&mut re, &mut im, back);
                // In ragged parts, some of them nothing.
                let mut at = 0;
                let mut step = 1;
                while at < fft.steps() {
                    let to = (at + step).min(fft.steps());
                    fft.part(&mut pr, &mut pi, back, at, to);
                    fft.part(&mut pr, &mut pi, back, to, to);
                    at = to;
                    step = (step * 5 + 3) % 977 + 1;
                }
                assert!(re == pr && im == pi, "{size}, back {back}");
            }
        }
    }

    #[test]
    fn a_filter_too_long_for_three_goes_is_summed_a_little_a_block_and_tap_for_tap() {
        // 170 and 340 ms have pieces of 4096, which are not summed
        // in three goes but a little every 64 samples. One sample
        // in: what comes out is the filter, to what a sample holds;
        // and a filter crossed to, cut a part at a time, likewise.
        // 1.5 s has pieces of 32768 too.
        for (rate, ms) in [(RATE, 170), (RATE, 340), (96_000.0, 170), (RATE, 1500)] {
            let shape = |n: usize| {
                0.3 / (1.0 + 0.01 * n as f64) * if n.is_multiple_of(3) { 1.0 } else { -0.5 }
            };
            let mut bands = Bands::shaped(rate, ms, shape);
            assert!(bands.tiers.iter().any(|tier| tier.quota > 0), "{ms} ms");
            let check = |bands: &mut Bands, shape: &dyn Fn(usize) -> f64, said: &str| {
                let half = bands.delay();
                for _ in 0..37 {
                    bands.next(0, 0.0, 0.0);
                }
                let out: Vec<f32> = (0..2 * half + 200)
                    .map(|i| bands.next(0, 0.0, if i == 0 { 1.0 } else { 0.0 }))
                    .collect();
                for (n, got) in out.iter().enumerate().take(2 * half + 1) {
                    let want = shape(n.abs_diff(half));
                    assert!(
                        (*got as f64 - want).abs() < 2e-8,
                        "{rate} Hz, {ms} ms, {said}, tap {n}: {got} for {want}"
                    );
                }
                assert!(
                    out[2 * half + 1..].iter().all(|x| x.abs() < 2e-8),
                    "{said}: rings on"
                );
            };
            check(&mut bands, &shape, "as made");
            let other = |n: usize| {
                if n < 2000 {
                    0.001 * (n % 7) as f64
                } else {
                    0.0
                }
            };
            assert!(bands.reshape(other));
            for _ in 0..4000 * (1 + ms as usize / 500) {
                bands.shape_on();
                for _ in 0..64 {
                    bands.next(0, 0.0, 0.0);
                }
            }
            check(&mut bands, &other, "crossed to");
            // And handed over a part at a time.
            let third: Vec<f64> = (0..=bands.delay()).map(|n| shape(n) * 0.5).collect();
            assert!(bands.reshape_open());
            assert!(!bands.reshape(other), "it is busy");
            for (i, part) in third.chunks(1000).enumerate() {
                bands.reshape_fill(1000 * i, part);
            }
            bands.reshape_close();
            for _ in 0..4000 * (1 + ms as usize / 500) {
                bands.shape_on();
                for _ in 0..64 {
                    bands.next(0, 0.0, 0.0);
                }
            }
            check(&mut bands, &|n| shape(n) * 0.5, "given in parts");
        }
    }

    #[test]
    fn no_latency_the_mix_offers_is_summed_any_differently() {
        // The pieces of every latency the Mix by band has, at every
        // rate, are small enough for three goes: so nothing that
        // shipped before the long filters is touched by them.
        for rate in [44_100.0, 48_000.0, 88_200.0, 96_000.0, 176_400.0, 192_000.0] {
            for ms in LATENCIES_MS {
                let bands = Bands::new(rate, ms);
                assert!(
                    bands.tiers.iter().all(|tier| tier.quota == 0),
                    "{rate}, {ms}"
                );
            }
        }
    }

    #[test]
    fn a_long_filter_is_summed_in_pieces_of_more_than_one_size() {
        // (rate, milliseconds, the head if not its own, the sizes):
        // each eight times the last, each taking over two of its own
        // blocks in, and between them every tap past the head.
        let cases: [(f32, u32, Option<usize>, &[usize]); 5] = [
            (48_000.0, 5, None, &[64]),
            (48_000.0, 40, None, &[64, 512]),
            (96_000.0, 20, None, &[64, 512]),
            (192_000.0, 40, None, &[128, 1024]),
            (48_000.0, 40, Some(16), &[16, 128, 1024]),
        ];
        for (rate, ms, head, sizes) in cases {
            let bands = match head {
                Some(head) => Bands::with_head(rate, ms, head),
                None => Bands::new(rate, ms),
            };
            let got: Vec<usize> = bands.tiers.iter().map(|tier| tier.size).collect();
            assert_eq!(got, sizes, "{rate} Hz, {ms} ms");
            let mut from = bands.block;
            for (n, tier) in bands.tiers.iter().enumerate() {
                assert_eq!(tier.from, from, "{rate} Hz, {ms} ms, size {n}");
                assert!(n == 0 || tier.from >= 2 * tier.size);
                from += tier.pieces * tier.size;
            }
            assert!(from > 2 * bands.half, "{rate} Hz, {ms} ms: taps left out");
        }
    }

    #[test]
    fn from_one_filter_to_another_it_fades_and_never_steps() {
        // A steady tone in a band whose mix goes from whole to a
        // quarter, dry silence: what comes out is the tone at the mix
        // there. Each turn of the tone is no louder than the one
        // before, none is outside the two mixes, and there is no jump.
        for (ms, head) in [(5, 64), (40, 64), (40, 16)] {
            let mut bands = Bands::with_head(RATE, ms, head);
            bands.start(four([1.0, 1.0, 0.0, 0.0]));
            let to = four([1.0, 0.25, 0.0, 0.0]);
            let mut out = Vec::new();
            for block in 0..400 {
                if block >= 100 {
                    bands.tend(to);
                }
                out.extend((0..64).map(|i| bands.next(0, 0.0, tone(400.0, block * 64 + i))));
            }
            // A turn of 400 Hz is 120 samples.
            let turns: Vec<f32> = out[100 * 64..]
                .as_chunks::<120>()
                .0
                .iter()
                .map(|turn| turn.iter().fold(0.0f32, |top, x| top.max(x.abs())))
                .collect();
            assert!(
                (turns[0] - 1.0).abs() < 0.002,
                "{ms} ms: began at {}",
                turns[0]
            );
            let last = turns[turns.len() - 1];
            assert!((last - 0.25).abs() < 0.002, "{ms} ms: came to {last}");
            for pair in turns.windows(2) {
                assert!(pair[1] <= pair[0] + 1e-4, "{ms} ms: {pair:?} rose");
            }
            let jump = out[100 * 64..]
                .windows(2)
                .fold(0.0f32, |jump, pair| jump.max((pair[1] - pair[0]).abs()));
            // A 400 Hz tone at full scale moves 0.052 a sample.
            assert!(jump < 0.053, "{ms} ms: a jump of {jump}");
        }
    }

    #[test]
    fn a_filter_of_the_callers_own_is_summed_as_given_and_crossed_to() {
        // A three-tap smoother, then nothing at all.
        let smooth = |n: usize| match n {
            0 => 0.5,
            1 => 0.25,
            _ => 0.0,
        };
        let mut bands = Bands::shaped(RATE, 5, smooth);
        let late = bands.delay();
        let out: Vec<f32> = (0..600)
            .map(|i| bands.next(0, 0.0, if i == 100 { 1.0 } else { 0.0 }))
            .collect();
        for (got, want) in out[100 + late - 1..100 + late + 2]
            .iter()
            .zip([0.25, 0.5, 0.25])
        {
            assert!((got - want).abs() < 1e-6, "{got} for {want}");
        }
        assert!(out.iter().map(|x| x.abs()).sum::<f32>() < 1.0 + 1e-5);
        // Reshaped to nothing, it fades to the dry sound alone.
        assert!(bands.reshape(|_| 0.0));
        let mut last = 1.0f32;
        for _ in 0..200 {
            bands.shape_on();
            for _ in 0..64 {
                last = bands.next(0, 0.25, 1.0);
            }
        }
        assert_eq!(last, 0.25);
    }

    #[test]
    fn a_filter_given_whole_is_in_use_at_once() {
        let mut bands = Bands::shaped(RATE, 5, |_| 0.0);
        bands.shape_now(|n| if n == 0 { 0.5 } else { 0.0 });
        let late = bands.delay();
        let out: Vec<f32> = (0..late + 4)
            .map(|i| bands.next(0, 0.0, if i == 0 { 1.0 } else { 0.0 }))
            .collect();
        assert!((out[late] - 0.5).abs() < 1e-6, "{}", out[late]);
        assert!(out[..late].iter().all(|x| x.abs() < 1e-6));
    }

    #[test]
    fn what_is_not_mixed_waits_as_long_as_what_is() {
        let mut bands = Bands::new(RATE, 5);
        bands.start(four([1.0, 0.0, 1.0, 0.0]));
        let out: Vec<f32> = (0..500).map(|i| bands.wait(2, i as f32)).collect();
        assert_eq!(
            out[bands.delay()..],
            (0..500 - bands.delay())
                .map(|i| i as f32)
                .collect::<Vec<_>>()
        );
        // With no latency nothing waits.
        let mut none = Bands::new(RATE, 0);
        assert_eq!(none.wait(0, 0.5), 0.5);
    }

    #[test]
    fn a_plugins_settings_are_read_as_bands_or_as_the_plain_mix() {
        // Mix, then the count, five borders and six mixes.
        let mut settings = [
            40.0, 1.0, 100.0, 500.0, 2000.0, 6000.0, 12_000.0, 10.0, 20.0, 30.0, 40.0, 50.0, 60.0,
        ];
        let read = |s: &[f32; 13]| BandMix::read(|i| s[i], 0, 1);
        assert_eq!(read(&settings), BandMix::plain(0.4));
        settings[1] = 3.0;
        let three = read(&settings);
        assert_eq!(three.count, 3);
        assert_eq!(three.borders[..2], [100.0, 500.0]);
        assert_eq!(three.mixes[..3], [0.1, 0.2, 0.3]);
        assert_eq!(three.latency_ms(), 10);
    }

    #[test]
    fn the_latency_follows_the_narrowest_band() {
        let with = |borders: &[f32]| {
            let mut mix = BandMix::plain(1.0);
            mix.count = borders.len() + 1;
            mix.borders[..borders.len()].copy_from_slice(borders);
            mix.latency_ms()
        };
        // One band is the plain mix, and has none.
        assert_eq!(with(&[]), 0);
        // (borders, milliseconds): the lowest band counts for twice
        // its border, the others for their width.
        let cases: [(&[f32], u32); 8] = [
            (&[1000.0], 5),
            (&[200.0], 5),
            (&[199.0], 10),
            (&[100.0, 1000.0], 10),
            (&[1000.0, 1200.0, 5000.0], 10),
            (&[90.0, 190.0], 20),
            (&[50.0], 20),
            (&[30.0, 80.0], 40),
        ];
        for (borders, ms) in cases {
            assert_eq!(with(borders), ms, "{borders:?}");
        }
    }

    #[test]
    fn at_every_latency_the_narrowest_band_it_allows_holds_its_mix() {
        for ms in LATENCIES_MS {
            // As narrow as this latency is chosen for, set low down
            // where it is hardest, between two bands at nought.
            let width = REACH / ms as f32;
            let low = width.max(60.0);
            let mix = BandMix {
                count: 3,
                borders: [low, low + width, 0.0, 0.0, 0.0],
                mixes: [0.0, 1.0, 0.0, 0.0, 0.0, 0.0],
                at_once: false,
            };
            assert!(mix.latency_ms() <= ms, "{ms} ms is not enough for itself");
            let mut bands = Bands::new(RATE, ms);
            bands.start(mix);
            assert_eq!(bands.delay(), (ms as f32 * 0.001 * RATE) as usize);
            let kept = kept_at(&mut bands, low + width / 2.0);
            assert!(
                kept < 0.02,
                "{ms} ms: {kept} of the dry sound left at the middle"
            );
        }
    }

    #[test]
    fn with_no_latency_it_is_the_plain_mix_eased() {
        let mut bands = Bands::new(RATE, 0);
        bands.start(BandMix::plain(0.25));
        assert_eq!(bands.delay(), 0);
        assert_eq!(bands.next(0, 1.0, 0.0), 0.75);
        // A moving mix is eased, not stepped.
        bands.tend(BandMix::plain(1.0));
        let first = bands.next(0, 1.0, 0.0);
        assert!(first < 0.75 && first > 0.7, "{first}");
        let last = (0..9600).fold(0.0, |_, _| bands.next(0, 1.0, 0.0));
        assert_eq!(last, 0.0);
        // Bands asked of it before it has been given the latency for
        // them are told apart all the same, with their phase turned: a
        // tone in a band at the whole of its mix is gone.
        bands.start(four([1.0, 0.0, 1.0, 0.0]));
        assert!(kept_at(&mut bands, 30.0) < 0.01);
        assert!(kept_at(&mut bands, 310.0) > 0.95);
    }

    // What it costs, for `docs/multiband.md`: run with
    // `cargo test --release -p kit-dsp bands::tests::cost -- --ignored --nocapture`.
    #[test]
    #[ignore]
    fn cost() {
        for rate in [48_000.0f32, 96_000.0, 192_000.0] {
            for ms in [0, 5, 20, 40] {
                for (name, mix) in [
                    ("one band", BandMix::plain(0.5)),
                    ("four bands", four([1.0, 0.0, 1.0, 0.0])),
                ] {
                    let mut bands = Bands::new(rate, ms);
                    bands.start(mix);
                    let n = rate as usize;
                    let sound: Vec<f32> = (0..n).map(|i| tone(400.0, i)).collect();
                    // The best of three goes, and the dearest 64
                    // frames in it: a machine shared with others
                    // makes any one go a poor witness.
                    let (mut took, mut dearest) = (f64::MAX, f64::MAX);
                    let mut sum = 0.0f32;
                    for _ in 0..3 {
                        let began = std::time::Instant::now();
                        let mut worst = 0.0f64;
                        for chunk in sound.chunks(64) {
                            let at = std::time::Instant::now();
                            for x in chunk {
                                sum += bands.next(0, *x, x * 0.5) + bands.next(1, -x, x * 0.25);
                            }
                            worst = worst.max(at.elapsed().as_secs_f64() * 1e6);
                        }
                        took = took.min(began.elapsed().as_secs_f64() * 100.0);
                        dearest = dearest.min(worst);
                    }
                    println!(
                        "{rate} Hz, {ms} ms, {name}, two signals: {took:.2}% of a core, the dearest 64 frames {dearest:.0} us ({sum})"
                    );
                }
            }
            let mut bands = Bands::new(rate, 40);
            bands.start(BandMix::plain(1.0));
            let mut mix = BandMix::plain(1.0);
            mix.count = 6;
            mix.borders = [100.0, 300.0, 1000.0, 3000.0, 9000.0];
            mix.mixes = [1.0, 0.0, 1.0, 0.0, 1.0, 0.0];
            let (mut worst, mut calls) = (0.0f64, 0);
            bands.tend(mix);
            while bands.job != Job::Idle {
                let began = std::time::Instant::now();
                bands.tend(mix);
                worst = worst.max(began.elapsed().as_secs_f64() * 1e6);
                calls += 1;
            }
            let sizes: Vec<usize> = bands.tiers.iter().map(|tier| tier.size).collect();
            println!(
                "{rate} Hz, 40 ms, six bands worked out in {calls} blocks, the dearest {worst:.0} us; a head of {} and pieces of {sizes:?}",
                bands.block
            );
        }
    }
}
