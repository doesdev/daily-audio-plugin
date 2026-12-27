//! The ways a split can part the sound. Each gives up to `LANES`
//! stereo sounds that add back to the one that came in, as late as it
//! says: with nothing in the lanes, nothing has been done.

use crate::plan::LANES;
use kit_dsp::{BandMix, Bands, MOST_BANDS, TransientSplit, encode};

// How long telling a hit from what follows may take: what the split was
// measured at (`docs/transients.md`).
const HITS_MS: f32 = 5.0;

/// How a split parts the sound.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Kind {
    /// Two bands or more, lowest first, by where each ends in Hz.
    Pitch {
        bands: usize,
        ends: [f32; LANES - 1],
    },
    /// The middle, then the sides.
    MidSide,
    /// The starts of notes, then what follows.
    Hits,
}

enum How {
    // The low-pass at each border, and what of the sound is under it.
    Pitch(Vec<Bands>),
    MidSide,
    Hits(Box<TransientSplit>),
}

pub struct Parter {
    kind: Kind,
    how: How,
}

// All of what is under `hz`, and none of what is over.
fn under(hz: f32) -> BandMix {
    let mut mix = BandMix::plain(0.0);
    mix.count = 2;
    mix.borders[0] = hz;
    mix.mixes[0] = 1.0;
    mix
}

impl Kind {
    /// How many lanes it gives.
    pub fn lanes(&self) -> usize {
        match self {
            Self::Pitch { bands, .. } => (*bands).clamp(2, LANES),
            Self::MidSide | Self::Hits => 2,
        }
    }

    // What the bands of a split by pitch would need as a mix by band,
    // which knows how long a filter keeps them apart. That has not as
    // many bands as there may be lanes, so it is asked of as many at a
    // time as it has: the narrowest is among some of them.
    fn latency_ms(&self) -> u32 {
        let Self::Pitch { ends, .. } = self else {
            return 0;
        };
        let ends = &ends[..self.lanes() - 1];
        let some = ends.windows(ends.len().min(MOST_BANDS - 1));
        let long = some.map(|ends| {
            let mut mix = BandMix::plain(1.0);
            mix.count = ends.len() + 1;
            mix.borders[..ends.len()].copy_from_slice(ends);
            mix.latency_ms()
        });
        long.max().unwrap_or(0)
    }

    /// Whether a parter made for this can be turned to `other` as it
    /// plays, being no later for it.
    pub fn turns_to(&self, other: &Self) -> bool {
        std::mem::discriminant(self) == std::mem::discriminant(other)
            && self.lanes() == other.lanes()
            && self.latency_ms() == other.latency_ms()
    }
}

impl Parter {
    /// Allocates, and is not quick.
    pub fn new(rate: f32, kind: Kind) -> Self {
        let how = match kind {
            Kind::Pitch { ends, .. } => {
                let ms = kind.latency_ms();
                let borders = ends[..kind.lanes() - 1].iter().map(|hz| {
                    let mut bands = Bands::new(rate, ms);
                    bands.start(under(*hz));
                    bands
                });
                How::Pitch(borders.collect())
            }
            Kind::MidSide => How::MidSide,
            Kind::Hits => How::Hits(Box::new(TransientSplit::new(rate, HITS_MS))),
        };
        Self { kind, how }
    }

    pub fn kind(&self) -> Kind {
        self.kind
    }

    /// How late every lane is, in samples.
    pub fn late(&self) -> usize {
        match &self.how {
            How::Pitch(borders) => borders[0].delay(),
            How::MidSide => 0,
            How::Hits(split) => split.latency(),
        }
    }

    /// Moves the borders, where `kind` is one this can be turned to.
    /// They get there over the next few blocks.
    pub fn turn(&mut self, kind: Kind) {
        if self.kind.turns_to(&kind) {
            self.kind = kind;
        }
    }

    /// Parts `sound` into the first `n` samples of each lane.
    pub fn part(&mut self, sound: [&[f32]; 2], into: &mut [[Vec<f32>; 2]; LANES], n: usize) {
        match &mut self.how {
            How::Pitch(borders) => {
                if let Kind::Pitch { ends, .. } = self.kind {
                    for (bands, hz) in borders.iter_mut().zip(ends) {
                        bands.tend(under(hz));
                    }
                }
                let last = borders.len();
                for i in 0..n {
                    for (ch, sound) in sound.iter().enumerate() {
                        let x = sound[i];
                        // Each lane is what is under its end and not
                        // under the one before, so what they add up to
                        // is the sound whatever the filters are.
                        let whole = borders[0].wait(ch, x);
                        let mut below = 0.0;
                        for (k, bands) in borders.iter_mut().enumerate() {
                            let up_to = bands.next(ch, 0.0, x);
                            into[k][ch][i] = up_to - below;
                            below = up_to;
                        }
                        into[last][ch][i] = whole - below;
                    }
                }
            }
            How::MidSide => {
                for i in 0..n {
                    let (mid, side) = encode(sound[0][i], sound[1][i]);
                    let [middle, sides, ..] = into;
                    (middle[0][i], middle[1][i]) = (mid, mid);
                    (sides[0][i], sides[1][i]) = (side, -side);
                }
            }
            How::Hits(split) => {
                for i in 0..n {
                    let parts = split.next(sound[0][i], sound[1][i]);
                    let [hits, rest, ..] = into;
                    (hits[0][i], hits[1][i]) = parts.strikes.into();
                    (rest[0][i], rest[1][i]) = parts.rest.into();
                }
            }
        }
    }
}
