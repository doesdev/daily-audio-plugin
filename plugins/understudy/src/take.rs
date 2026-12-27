//! The take: the last time round as it was heard where it was as
//! usual, a sample for each place, and the sums the page does too.

use kit_dsp::FLOOR_DB;

/// The longest round a take is kept for, in seconds: four bars at 60
/// beats a minute. A longer round is not stood in for.
pub const LONGEST_S: f32 = 16.0;
/// How far past Missing a moment falls before the whole of the
/// stand-in plays, in dB.
pub const SPREAD_DB: f32 = 3.0;

/// How much of the stand-in plays for a moment `under` dB under its
/// habit, with Missing at `missing`: none until it is that far under,
/// all of it `SPREAD_DB` further, and smoothly between.
pub fn stand_share(under: f32, missing: f32) -> f32 {
    let t = ((under - missing) / SPREAD_DB).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// One time round, kept a sample a place.
pub struct Take {
    kept: Vec<[f32; 2]>,
}

impl Take {
    pub fn new(rate: f32) -> Self {
        Self {
            kept: vec![[0.0; 2]; (LONGEST_S * rate).ceil() as usize + 1],
        }
    }

    /// Where a moment `at` of the way round a round of `samples` is
    /// kept, if a round that long can be. Rounded, not cut down: the
    /// same place in two rounds can come a hair either side of a whole
    /// sample, and cut down they would be a sample apart.
    pub fn place(&self, at: f64, samples: f64) -> Option<usize> {
        (samples.is_finite() && samples >= 1.0 && samples < self.kept.len() as f64).then(|| {
            let whole = samples.round().max(1.0) as usize;
            ((at * samples).round() as usize) % whole
        })
    }

    pub fn keep(&mut self, place: usize, sound: [f32; 2]) {
        self.kept[place] = sound;
    }

    pub fn played(&self, place: usize) -> [f32; 2] {
        self.kept[place]
    }
}

/// A level for the picture, in dB, from a peak.
pub fn level_db(peak: f32) -> f32 {
    (20.0 * peak.max(1e-9).log10()).max(FLOOR_DB)
}
