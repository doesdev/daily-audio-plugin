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
//!
//! It can also be read a band at a time (`roughness_by_band`): each
//! pair of partials is counted in the band its lower partial lies in,
//! since the curve's spacing is set by the lower pitch, and each band's
//! sum is taken against the power of its own partials. A chord that
//! lies wholly in one band reads there as it does whole, and the other
//! bands read nought, however loud it is. Rough Patch reads it whole
//! and Sore Spot a band at a time.

use crate::{Frames, Halved, PartialShape, find_partials};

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
// What counts as a partial: one a hundredth of the loudest in
// amplitude or more, and nothing under about -90 dB; a peak within
// six bins of one eight times louder is that one's window showing.
const PARTIAL: PartialShape = PartialShape {
    highest_hz: HIGHEST_HZ,
    floor: 0.01,
    silence: 3e-5,
    neighbours: 6.0,
    sidelobe: 8.0,
};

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

/// How many bands roughness is read in.
pub const RUB_BANDS: usize = 3;

/// The band a pitch in Hz lies in, for borders in Hz.
pub fn band_of(hz: f64, borders: [f64; 2]) -> usize {
    (hz >= borders[0]) as usize + (hz >= borders[1]) as usize
}

/// How rough a set of partials is in each of three bands parted at
/// `borders` Hz, in WORSTs: each pair counted in the band of its lower
/// partial, each band against the power of the partials in it. A band
/// with no partials reads nought.
pub fn roughness_by_band(partials: &[(f64, f64)], borders: [f64; 2]) -> [f64; RUB_BANDS] {
    let mut power = [0.0f64; RUB_BANDS];
    let mut pairs = [0.0f64; RUB_BANDS];
    for (i, &(f1, a1)) in partials.iter().enumerate() {
        power[band_of(f1, borders)] += a1 * a1;
        for &(f2, a2) in &partials[i + 1..] {
            pairs[band_of(f1.min(f2), borders)] += pair(f1, a1, f2, a2);
        }
    }
    std::array::from_fn(|b| match power[b] > 0.0 {
        true => pairs[b] / power[b] / WORST,
        false => 0.0,
    })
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
    // Where the bands are parted, in Hz, and each band's reading.
    borders: [f64; 2],
    banded: [f64; RUB_BANDS],
}

impl Ear {
    /// Allocates.
    pub fn new(rate: f32) -> Self {
        let halvings = (0..MOST_HALVINGS)
            .take_while(|n| rate / 2f32.powi(*n as i32 + 1) >= LOWEST_RATE)
            .count();
        let inner = rate / 2f32.powi(halvings as i32);
        let frames = Frames::listening(Frames::size_for(inner, FRAME_MS), halvings);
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
            borders: [250.0, 3500.0],
            banded: [0.0; RUB_BANDS],
        }
    }

    /// Where the bands of `banded` are parted, in Hz: taken from the
    /// next frame.
    pub fn set_borders(&mut self, borders: [f32; 2]) {
        self.borders = borders.map(f64::from);
    }

    /// The reading of the frame last read, a band at a time, in WORSTs.
    pub fn banded(&self) -> [f64; RUB_BANDS] {
        self.banded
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
        self.banded = [0.0; RUB_BANDS];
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
            borders,
            banded,
            ..
        } = self;
        let size = frames.size() as f64;
        frames.listen(x, |spectra| {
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
            *count = find_partials(sizes, peaks, partials, *rate / size, &PARTIAL);
            *reading = roughness(&partials[..*count]);
            *banded = roughness_by_band(&partials[..*count], *borders);
        });
        *reading
    }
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

    const BORDERS: [f64; 2] = [250.0, 3500.0];

    fn near(a: f64, b: f64) -> bool {
        (a - b).abs() <= 1e-9 * a.abs().max(b.abs()).max(1.0)
    }

    #[test]
    fn a_chord_within_one_band_reads_there_as_it_does_whole_and_nought_elsewhere() {
        let cases: [(&[(f64, f64)], usize); 3] = [
            (&[(110.0, 1.0), (116.5, 0.8), (165.0, 0.5)], 0),
            (&[(440.0, 1.0), (466.2, 1.0), (523.3, 0.6)], 1),
            (&[(4000.0, 0.3), (4200.0, 0.3)], 2),
        ];
        for (chord, band) in cases {
            let read = roughness_by_band(chord, BORDERS);
            let whole = roughness(chord);
            assert!(whole > 0.1, "the chord in band {band} is rough: {whole}");
            for (b, r) in read.iter().enumerate() {
                match b == band {
                    true => assert!(near(*r, whole), "band {b} reads {r}, whole {whole}"),
                    false => assert_eq!(*r, 0.0, "band {b} reads {r}"),
                }
            }
        }
    }

    #[test]
    fn a_pair_across_a_border_is_counted_in_the_band_of_its_lower_partial() {
        let read = roughness_by_band(&[(240.0, 1.0), (262.0, 1.0)], BORDERS);
        assert!(read[0] > 0.0 && read[1] == 0.0, "{read:?}");
        assert_eq!(band_of(250.0, BORDERS), 1);
        assert_eq!(band_of(249.9, BORDERS), 0);
        assert_eq!(band_of(3500.0, BORDERS), 2);
    }

    #[test]
    fn a_quiet_band_that_rubs_is_not_hidden_by_a_loud_one_that_does_not() {
        let rub = [(1000.0, 0.01), (1060.0, 0.01)];
        let alone = roughness(&rub);
        let beside = [(100.0, 1.0), (1000.0, 0.01), (1060.0, 0.01)];
        let read = roughness_by_band(&beside, BORDERS);
        assert!(near(read[1], alone), "{} against {alone}", read[1]);
        assert!(
            roughness(&beside) < alone / 1000.0,
            "whole, it is all but lost"
        );
        assert!(
            read[0] < 1e-12,
            "a tone a decade off rubs with nothing: {}",
            read[0]
        );
    }

    #[test]
    fn how_loud_the_sound_is_plays_no_part_in_any_band() {
        let chord = [
            (110.0, 1.0),
            (117.0, 0.7),
            (800.0, 0.5),
            (850.0, 0.5),
            (4000.0, 0.2),
        ];
        let quiet = chord.map(|(f, a)| (f, a * 0.001));
        let (a, b) = (
            roughness_by_band(&chord, BORDERS),
            roughness_by_band(&quiet, BORDERS),
        );
        for band in 0..RUB_BANDS {
            assert!(
                near(a[band], b[band]),
                "band {band}: {} and {}",
                a[band],
                b[band]
            );
        }
    }

    #[test]
    fn the_ear_hears_a_whole_tone_low_down_in_the_low_band_and_a_lone_tone_up_high_as_smooth() {
        let rate = 48_000.0f32;
        let mut ear = Ear::new(rate);
        ear.set_borders([250.0, 3500.0]);
        let tone = |hz: f64, n: usize| (std::f64::consts::TAU * hz * n as f64 / rate as f64).sin();
        for n in 0..rate as usize {
            // A semitone this low is closer than the frame parts: a whole
            // tone is not, and is as rough there.
            let x = 0.3 * (tone(110.0, n) + tone(123.5, n)) + 0.3 * tone(2000.0, n);
            ear.next(x as f32);
        }
        let read = ear.banded();
        assert!(read[0] > 0.5, "the whole tone reads {}", read[0]);
        assert!(read[1] < 0.02, "the lone tone reads {}", read[1]);
        assert_eq!(read[2], 0.0);
    }

    #[test]
    fn the_ear_reads_whole_what_it_read_before_it_read_by_band() {
        // Rough Patch's reading did not move when the bands were added.
        let chord = [(220.0, 1.0), (233.1, 1.0), (330.0, 0.5)];
        let by_hand = (pair(220.0, 1.0, 233.1, 1.0)
            + pair(220.0, 1.0, 330.0, 0.5)
            + pair(233.1, 1.0, 330.0, 0.5))
            / 2.25
            / WORST;
        assert!(near(roughness(&chord), by_hand));
    }
}
