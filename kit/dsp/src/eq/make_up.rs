//! How much louder or quieter a set of bands makes a sound, worked out
//! from the bands and not from the sound: what an equaliser's own gain is
//! turned by so that a band moved is heard as tone and not as louder.
//! `Match` measures what went by, and is right for that sound and late by
//! as long as it listens. This is right at once and for no sound in
//! particular: for one as loud at each pitch as music is on average, heard
//! as loudness is measured (ITU-R BS.1770). Told how one sound differs from
//! that (`goes_by`), it is right at once and for that sound.

use super::{EqBand, MOST_EQ_BANDS, Place, analog_db};
use crate::Smooth;

const AT: usize = 30;
// How much each third of an octave from 25 Hz to 20 kHz counts: what music
// has there, as much in each up to 100 Hz and 1.5 dB less an octave from
// there, by BS.1770's weighting. They come to one. The page has the same
// (`MAKE_UP` in `kit/ui/kit.js`).
const COUNTS: [f64; AT] = [
    0.0071, 0.0129, 0.0213, 0.0315, 0.0424, 0.0524, 0.0606, 0.0597, 0.0567, 0.0527, 0.0482, 0.0437,
    0.0395, 0.0357, 0.0325, 0.0302, 0.0294, 0.0305, 0.0334, 0.0358, 0.0359, 0.0340, 0.0311, 0.0280,
    0.0250, 0.0223, 0.0198, 0.0178, 0.0158, 0.0141,
];
// How much of the power of a record is in what its two sides share. The
// rest is what differs between them.
const MIDDLE: f64 = 0.8;
/// How many octaves a sound is told in, each three of those thirds.
pub const MAKE_UP_OCTAVES: usize = AT / 3;

/// The gain that makes up for a set of bands. Made once: `set` neither
/// allocates nor works out anything for a band that has not moved.
#[derive(Debug, Clone)]
pub struct EqMakeUp {
    bands: [EqBand; MOST_EQ_BANDS],
    // What each does at each of the pitches, in dB.
    does: Box<[[f32; AT]; MOST_EQ_BANDS]>,
    // The sound it is for: how many dB more of it there is in each octave
    // than music has, and how much of that is in what its sides share.
    more: [f32; MAKE_UP_OCTAVES],
    middle: [f32; MAKE_UP_OCTAVES],
    db: f32,
    stale: bool,
}

impl Default for EqMakeUp {
    fn default() -> Self {
        Self {
            bands: [EqBand::default(); MOST_EQ_BANDS],
            does: Box::new([[0.0; AT]; MOST_EQ_BANDS]),
            more: [0.0; MAKE_UP_OCTAVES],
            middle: [MIDDLE as f32; MAKE_UP_OCTAVES],
            db: 0.0,
            stale: false,
        }
    }
}

impl EqMakeUp {
    /// Band `index` as it is now set. A band that follows the level counts
    /// as it is set, and not as it has moved: turning that back up would
    /// undo it.
    pub fn set(&mut self, index: usize, band: &EqBand) {
        let Some(kept) = self.bands.get_mut(index) else {
            return;
        };
        if kept == band {
            return;
        }
        (*kept, self.stale) = (*band, true);
        let held = band.held(192_000.0);
        for (k, does) in self.does[index].iter_mut().enumerate() {
            let hz = 1000.0 * 2f64.powf((k as f64 - 16.0) / 3.0);
            *does = match band.on {
                true => analog_db(&held, hz) as f32,
                false => 0.0,
            };
        }
    }

    /// The sound it is to be right for: in each octave from the one round
    /// 31 Hz, how many dB more there is of it than music has on average,
    /// and how much of its power is in what its two sides share, 0 to 1.
    /// Only how the octaves stand to each other counts. Until it is told,
    /// and with nothing and 0.8 in each, it is that average.
    pub fn goes_by(&mut self, more: [f32; MAKE_UP_OCTAVES], middle: [f32; MAKE_UP_OCTAVES]) {
        if (self.more, self.middle) != (more, middle) {
            (self.more, self.middle, self.stale) = (more, middle, true);
        }
    }

    /// What to turn the sound by, in dB: the other way from how much
    /// louder the bands make it, and no more than 30 either way.
    pub fn db(&mut self) -> f32 {
        if self.stale {
            (self.stale, self.db) = (false, self.worked_out());
        }
        self.db
    }

    fn worked_out(&self) -> f32 {
        let there: [f64; MAKE_UP_OCTAVES] = self.more.map(|db| 10f64.powf(db as f64 / 10.0));
        let all: f64 = (0..AT).map(|k| COUNTS[k] * there[k / 3]).sum();
        let louder: f64 = (0..AT)
            .map(|k| {
                let on = |place: Place| {
                    let db: f64 = self
                        .bands
                        .iter()
                        .zip(self.does.iter())
                        .filter(|(band, _)| band.on && band.place == place)
                        .map(|(_, does)| does[k] as f64)
                        .sum();
                    10f64.powf(db / 10.0)
                };
                let sides = 0.5 * (on(Place::Left) + on(Place::Right));
                let middle = (self.middle[k / 3] as f64).clamp(0.0, 1.0);
                let halves = middle * on(Place::Mid) + (1.0 - middle) * on(Place::Side);
                COUNTS[k] * there[k / 3] / all * on(Place::Stereo) * sides * halves
            })
            .sum();
        (-10.0 * louder.max(1e-12).log10()).clamp(-30.0, 30.0) as f32
    }
}

/// That gain as a plugin with an equaliser among other things plays it: eased
/// as it moves, and one while it is off.
#[derive(Debug, Clone)]
pub struct EqAutoGain {
    makes: EqMakeUp,
    to: f32,
    eased: Smooth,
}

impl EqAutoGain {
    pub fn new(rate: f32) -> Self {
        Self {
            makes: EqMakeUp::default(),
            to: 1.0,
            eased: Smooth::new(1.0, EASE_MS, rate),
        }
    }

    /// Band `index` as it is now set, as `EqMakeUp::set` takes it.
    pub fn set(&mut self, index: usize, band: &EqBand) {
        self.makes.set(index, band);
    }

    /// Whether it is on, once a block and after the bands.
    pub fn turn(&mut self, on: bool) {
        self.to = match on {
            true => 10f32.powf(self.makes.db() / 20.0),
            false => 1.0,
        };
    }

    /// There at once, for a start.
    pub fn settle(&mut self) {
        self.eased.snap(self.to);
    }

    /// What to turn the next sample by.
    #[inline]
    pub fn gain(&mut self) -> f32 {
        self.eased.next(self.to)
    }
}
const EASE_MS: f32 = 20.0;

#[cfg(test)]
mod tests {
    use super::super::{EQ_WALL, Shape};
    use super::*;

    #[test]
    fn an_auto_gain_is_eased_to_what_the_bands_ask_and_is_nothing_off() {
        let band = EqBand {
            on: true,
            gain_db: 12.0,
            hz: 1000.0,
            ..EqBand::default()
        };
        let mut makes = EqMakeUp::default();
        makes.set(0, &band);
        let to = 10f32.powf(makes.db() / 20.0);
        assert!(to < 0.9, "{to}");
        let mut gain = EqAutoGain::new(48_000.0);
        gain.set(0, &band);
        gain.turn(false);
        assert_eq!(gain.gain(), 1.0);
        gain.turn(true);
        let mut was = 1.0;
        for _ in 0..12_000 {
            let is = gain.gain();
            assert!(is <= was && was - is < 0.001, "{was} to {is}");
            was = is;
        }
        assert!((was - to).abs() < 1e-4, "{was}, not {to}");
        // From a start it is there.
        let mut gain = EqAutoGain::new(48_000.0);
        gain.set(0, &band);
        gain.turn(true);
        gain.settle();
        assert_eq!(gain.gain(), to);
    }

    fn band(shape: Shape, hz: f32, gain_db: f32, q: f32, place: Place) -> EqBand {
        EqBand {
            on: true,
            shape,
            hz,
            gain_db,
            q,
            place,
            ..EqBand::default()
        }
    }

    fn made_up(bands: &[EqBand]) -> f32 {
        let mut gain = EqMakeUp::default();
        for (n, band) in bands.iter().enumerate() {
            gain.set(n, band);
        }
        gain.db()
    }

    #[test]
    fn the_gain_that_makes_up_for_bands_is_the_one_the_page_says() {
        // The same bands and figures as the page's own test
        // (kit/ui/test.js).
        let both = Place::Stereo;
        let cases: [(&[EqBand], f32); 6] = [
            (&[], 0.0),
            (&[band(Shape::Bell, 1000.0, 6.0, 1.0, both)], -1.3947),
            (&[band(Shape::LowShelf, 200.0, -6.0, 0.71, both)], 1.5630),
            (
                &[
                    band(Shape::HighShelf, 4000.0, 9.0, 0.71, both),
                    band(Shape::Bell, 300.0, 4.0, 0.7, Place::Mid),
                ],
                -3.4566,
            ),
            (
                &[band(Shape::Bell, 1000.0, 12.0, 0.5, Place::Side)],
                -1.7897,
            ),
            (
                &[EqBand {
                    slope: EQ_WALL,
                    ..band(Shape::LowCut, 500.0, 0.0, 0.71, both)
                }],
                3.4303,
            ),
        ];
        let got: Vec<f32> = cases.iter().map(|(bands, _)| made_up(bands)).collect();
        for ((_, want), got) in cases.iter().zip(&got) {
            assert!((want - got).abs() < 0.01, "{got:?}");
        }
    }

    #[test]
    fn the_same_turned_up_everywhere_is_turned_down_by_as_much() {
        // A shelf under everything lifts all of it.
        let lift = band(Shape::HighShelf, 10.0, 5.0, 0.71, Place::Stereo);
        assert!((made_up(&[lift]) + 5.0).abs() < 0.05);
        // On one side alone that is less, and one that is off nothing.
        let left = EqBand {
            place: Place::Left,
            ..lift
        };
        let power: f32 = 0.5 * (10f32.powf(0.5) + 1.0);
        assert!((made_up(&[left]) + 10.0 * power.log10()).abs() < 0.05);
        assert!(made_up(&[EqBand { on: false, ..lift }]).abs() < 1e-6);
    }

    #[test]
    fn told_the_sound_it_is_on_it_is_right_for_that_one() {
        // The same as the page's own test: all in the octave round 63 Hz
        // but for a trace, and on the sides alone round 4 kHz.
        let mut more = [-60.0; MAKE_UP_OCTAVES];
        let mut middle = [1.0; MAKE_UP_OCTAVES];
        (more[1], more[7], middle[7]) = (0.0, 0.0, 0.0);
        let cases = [
            (
                band(Shape::LowShelf, 500.0, 6.0, 0.71, Place::Stereo),
                -4.3378,
            ),
            (
                band(Shape::HighShelf, 500.0, 6.0, 0.71, Place::Stereo),
                -3.5496,
            ),
            (
                band(Shape::HighShelf, 500.0, 6.0, 0.71, Place::Side),
                -3.5490,
            ),
            (
                band(Shape::HighShelf, 500.0, 6.0, 0.71, Place::Mid),
                -0.0014,
            ),
        ];
        let got = cases.map(|(band, _)| {
            let mut gain = EqMakeUp::default();
            gain.set(0, &band);
            gain.goes_by(more, middle);
            gain.db()
        });
        for ((_, want), got_one) in cases.iter().zip(got) {
            assert!((got_one - want).abs() < 0.01, "{got:?}");
        }
    }

    #[test]
    fn told_of_music_or_of_it_louder_it_is_as_it_was() {
        let lift = band(Shape::Bell, 1000.0, 6.0, 1.0, Place::Stereo);
        let was = made_up(&[lift]);
        for by in [0.0, 12.0, -20.0] {
            let mut gain = EqMakeUp::default();
            gain.set(0, &lift);
            gain.goes_by([by; MAKE_UP_OCTAVES], [0.8; MAKE_UP_OCTAVES]);
            assert!((gain.db() - was).abs() < 1e-4, "{by}");
        }
    }

    #[test]
    fn a_band_put_back_takes_its_gain_with_it() {
        let mut gain = EqMakeUp::default();
        let one = band(Shape::Bell, 500.0, 9.0, 0.7, Place::Stereo);
        gain.set(3, &one);
        assert!(gain.db() < -1.0);
        gain.set(
            3,
            &EqBand {
                gain_db: 0.0,
                ..one
            },
        );
        assert!(gain.db().abs() < 1e-6);
        // Past the last there is nothing to set.
        gain.set(MOST_EQ_BANDS, &one);
        assert!(gain.db().abs() < 1e-6);
    }
}
