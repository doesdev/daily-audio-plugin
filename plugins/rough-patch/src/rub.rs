//! How rough a sound is, as an ear hears it.
//!
//! Two pure tones close in pitch beat; a little further apart the
//! beating is too fast to follow and is heard as roughness, and further
//! still, past the ear's band there, the two are smooth again. Plomp and
//! Levelt measured that curve (1965), and Sethares fitted it with two
//! exponentials whose spacing scales with the lower pitch (1993). A
//! sound's roughness is that curve summed over every pair of its
//! partials, each weighed by both their sizes.
//!
//! Here the sum is taken against the sound's power, so that how loud
//! the sound is plays no part, and counted in WORSTs: two pure tones
//! as loud as each other at the spacing where they rub most read one.

use kit_dsp::{Frames, Halved};

/// The most partials a frame is read by: the loudest, which carry
/// nearly all of a chord's roughness.
pub const MOST_PARTIALS: usize = 24;

// Sethares' fit of Plomp and Levelt's curve.
const B1: f64 = 3.5;
const B2: f64 = 5.75;
const S1: f64 = 0.0207;
const S2: f64 = 18.96;
const DSTAR: f64 = 0.24;

/// The roughness of two pure tones as loud as each other at the
/// spacing where they rub most, against their power: a reading of one.
/// The curve's top is at `ln(B2 / B1) / (B2 - B1)` of its own spacing.
pub const WORST: f64 = 0.090_387_26;

// The frame read, in ms: long enough to part two notes a semitone
// apart above about 150 Hz.
const FRAME_MS: f32 = 170.0;
// Partials over this are left out: past it roughness is the hiss of
// cymbals and breath, and the ear's band is wide enough that it would
// read every bright sound as rough.
const HIGHEST_HZ: f64 = 6_000.0;
// A partial this far under the loudest is left out, in amplitude.
const FLOOR: f64 = 0.01;
// Nothing quieter than this is a partial at all, in amplitude: about
// -90 dB.
const SILENCE: f64 = 3e-5;
// A peak within this many bins of one louder by `SIDELOBE` or more is
// that one's window showing and not a partial of its own.
const NEIGHBOURS: f64 = 6.0;
const SIDELOBE: f64 = 8.0;

/// How rough two pure tones at `f1` and `f2` Hz, of amplitudes `a1`
/// and `a2`, are together.
pub fn pair(f1: f64, a1: f64, f2: f64, a2: f64) -> f64 {
    let (low, apart) = (f1.min(f2), (f2 - f1).abs());
    let s = DSTAR / (S1 * low + S2);
    a1 * a2 * ((-B1 * s * apart).exp() - (-B2 * s * apart).exp())
}

/// How rough a set of partials, each a pitch in Hz and an amplitude,
/// is, against its power, in WORSTs.
pub fn roughness(partials: &[(f64, f64)]) -> f64 {
    let power: f64 = partials.iter().map(|(_, a)| a * a).sum();
    if power <= 0.0 {
        return 0.0;
    }
    let pairs: f64 = partials
        .iter()
        .enumerate()
        .flat_map(|(i, &(f1, a1))| {
            partials[i + 1..]
                .iter()
                .map(move |&(f2, a2)| pair(f1, a1, f2, a2))
        })
        .sum();
    pairs / power / WORST
}

// The sound is halved in rate while what is left stays over this, in
// Hz: nothing above `HIGHEST_HZ` is read, so a frame at a high rate
// would only pay for more of what is thrown away.
const LOWEST_RATE: f32 = 20_000.0;
// Halvings enough for a host's 768 kHz.
const MOST_HALVINGS: usize = 6;

/// Reads a sound a frame at a time: its partials, and how rough they
/// are together.
pub struct Ear {
    // The sound brought down toward 24 kHz: each halving and the
    // sample it holds until a second comes.
    downs: [Halved; MOST_HALVINGS],
    held: [Option<f32>; MOST_HALVINGS],
    halvings: usize,
    frames: Frames,
    rate: f64,
    // Each bin's size, and the peaks found among them as (bin, size):
    // made once, so a frame allocates nothing.
    sizes: Vec<f64>,
    peaks: Vec<(f64, f64)>,
    partials: [(f64, f64); MOST_PARTIALS],
    count: usize,
    reading: f64,
}

impl Ear {
    /// Allocates.
    pub fn new(rate: f32) -> Self {
        let halvings = (0..MOST_HALVINGS)
            .take_while(|n| rate / 2f32.powi(*n as i32 + 1) >= LOWEST_RATE)
            .count();
        let inner = rate / 2f32.powi(halvings as i32);
        let frames = Frames::new(Frames::size_for(inner, FRAME_MS));
        let bins = frames.size() / 2 + 1;
        Self {
            downs: [Halved::new(); MOST_HALVINGS],
            held: [None; MOST_HALVINGS],
            halvings,
            frames,
            rate: inner as f64,
            sizes: vec![0.0; bins],
            peaks: Vec::with_capacity(bins / 2 + 1),
            partials: [(0.0, 0.0); MOST_PARTIALS],
            count: 0,
            reading: 0.0,
        }
    }

    /// How far back the middle of the frame last read lies, in samples:
    /// what the sound is held back by so the reading lies over it.
    pub fn late(&self) -> usize {
        (self.frames.size() / 2) << self.halvings
    }

    pub fn reset(&mut self) {
        self.downs.iter_mut().for_each(Halved::reset);
        self.held = [None; MOST_HALVINGS];
        self.frames.reset();
        self.count = 0;
        self.reading = 0.0;
    }

    /// The partials of the frame last read, loudest first, as a pitch
    /// in Hz and an amplitude.
    pub fn partials(&self) -> &[(f64, f64)] {
        &self.partials[..self.count]
    }

    /// One sample in, and the latest reading out, in WORSTs.
    #[inline]
    pub fn next(&mut self, x: f32) -> f64 {
        // Down a halving at a time: a stage passes a sample on for
        // every second it is given.
        let mut x = x;
        for n in 0..self.halvings {
            match self.held[n].take() {
                None => {
                    self.held[n] = Some(x);
                    return self.reading;
                }
                Some(first) => x = self.downs[n].down(first, x),
            }
        }
        let Self {
            frames,
            rate,
            sizes,
            peaks,
            partials,
            count,
            reading,
            ..
        } = self;
        let size = frames.size() as f64;
        frames.next(x, 0.0, |spectra| {
            let (re, im) = spectra.first;
            // The window is the root of a Hann, whose sum is the
            // frame's length over a half of pi: so a tone of amplitude
            // one stands at that over two.
            let scale = std::f64::consts::PI / size;
            // Only as high as a partial is looked for, and one bin over.
            let top = (((HIGHEST_HZ * size / *rate) as usize) + 2).min(sizes.len());
            for (k, s) in sizes.iter_mut().enumerate().take(top) {
                *s = (re[k] * re[k] + im[k] * im[k]).sqrt() * scale;
            }
            *count = find(sizes, peaks, partials, *rate / size);
            *reading = roughness(&partials[..*count]);
        });
        *reading
    }
}

// Finds the partials among `sizes`, `hz` a bin apart, and puts the
// loudest in `into`: how many there are.
fn find(
    sizes: &[f64],
    peaks: &mut Vec<(f64, f64)>,
    into: &mut [(f64, f64); MOST_PARTIALS],
    hz: f64,
) -> usize {
    let top = ((HIGHEST_HZ / hz) as usize).min(sizes.len() - 2);
    let loudest = sizes[1..=top].iter().fold(0.0f64, |m, s| m.max(*s));
    if loudest < SILENCE {
        return 0;
    }
    let floor = (loudest * FLOOR).max(SILENCE);
    peaks.clear();
    for k in 2..top {
        let (l, c, r) = (sizes[k - 1], sizes[k], sizes[k + 1]);
        if c < floor || c <= l || c < r {
            continue;
        }
        // Where the top of the peak lies between the bins, from the
        // parabola through the three in dB, and how tall it is there.
        let (l, c, r) = (l.max(1e-30).ln(), c.ln(), r.max(1e-30).ln());
        let bend = l - 2.0 * c + r;
        let off = match bend < 0.0 {
            true => (0.5 * (l - r) / bend).clamp(-0.5, 0.5),
            false => 0.0,
        };
        let tall = (c - 0.25 * (l - r) * off).exp();
        peaks.push((k as f64 + off, tall));
    }
    // A peak beside a far louder one is the window's skirt of that one.
    // The peaks are in order of pitch, so only those near are looked
    // at; one found to be a skirt is marked by its sign and still
    // counts as loud for those beside it.
    for i in 0..peaks.len() {
        let (bin, tall) = (peaks[i].0, peaks[i].1.abs());
        let near = |&(other, louder): &(f64, f64)| {
            (other - bin).abs() <= NEIGHBOURS && louder.abs() >= tall * SIDELOBE
        };
        let before = peaks[..i]
            .iter()
            .rev()
            .take_while(|(other, _)| bin - other <= NEIGHBOURS)
            .any(near);
        let after = peaks[i + 1..]
            .iter()
            .take_while(|(other, _)| other - bin <= NEIGHBOURS)
            .any(near);
        if before || after {
            peaks[i].1 = -tall;
        }
    }
    let mut kept = 0;
    for i in 0..peaks.len() {
        if peaks[i].1 > 0.0 {
            peaks[kept] = peaks[i];
            kept += 1;
        }
    }
    peaks.truncate(kept);
    // The loudest, loudest first: only those are put in order.
    let count = peaks.len().min(MOST_PARTIALS);
    if peaks.len() > count {
        peaks.select_nth_unstable_by(count, |a, b| b.1.total_cmp(&a.1));
    }
    peaks[..count].sort_unstable_by(|a, b| b.1.total_cmp(&a.1));
    for (to, &(bin, tall)) in into.iter_mut().zip(peaks.iter()) {
        *to = (bin * hz, tall);
    }
    count
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn worst_is_the_top_of_the_curve() {
        let s = DSTAR / (S1 * 440.0 + S2);
        let at = (B2 / B1).ln() / (B2 - B1) / s;
        let top = pair(440.0, 1.0, 440.0 + at, 1.0) / 2.0;

        assert!((top - WORST).abs() < 1e-6, "the top is {top}");
    }
}
