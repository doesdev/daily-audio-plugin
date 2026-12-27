//! How the loudness of a song went, from where the count began to now,
//! in a fixed number of slots however long that is: a picture of the
//! whole, for a meter that is read when the song is over.
//!
//! It is told ten times a second. A slot starts as a tenth of a second,
//! and each time the slots run out every two become one, so an hour and
//! a half is slots of twelve seconds or so. What a slot keeps is how low
//! and how high the short term loudness went in it and the loudest
//! moment, so nothing short is lost by being folded. Nothing allocates
//! after `new`.

use crate::SILENT;

/// How many slots there are at the most. Folded, half of them.
pub const SLOTS: usize = 512;
/// How many times a second it is told.
pub const COURSE_RATE: usize = 10;

/// A stretch of a song: how low and how high its short term loudness
/// went, and the loudest moment in it, in LUFS.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Stretch {
    pub low: f32,
    pub high: f32,
    pub moment: f32,
}

impl Stretch {
    fn with(self, other: Self) -> Self {
        Self {
            low: self.low.min(other.low),
            high: self.high.max(other.high),
            moment: self.moment.max(other.moment),
        }
    }
}

const NONE: Stretch = Stretch {
    low: SILENT,
    high: SILENT,
    moment: SILENT,
};

#[derive(Debug, Clone)]
pub struct Course {
    slots: Box<[Stretch; SLOTS]>,
    // How many slots are whole, how many tellings a whole one has, and
    // how many the one being filled has.
    whole: usize,
    each: usize,
    into: usize,
}

impl Default for Course {
    fn default() -> Self {
        Self {
            slots: Box::new([NONE; SLOTS]),
            whole: 0,
            each: 1,
            into: 0,
        }
    }
}

impl Course {
    /// The short term loudness and the momentary, a tenth of a second
    /// after the last.
    pub fn hear(&mut self, short: f32, moment: f32) {
        let now = Stretch {
            low: short,
            high: short,
            moment,
        };
        let slot = &mut self.slots[self.whole];
        *slot = match self.into {
            0 => now,
            _ => slot.with(now),
        };
        self.into += 1;
        if self.into < self.each {
            return;
        }
        (self.whole, self.into) = (self.whole + 1, 0);
        if self.whole < SLOTS {
            return;
        }
        for at in 0..SLOTS / 2 {
            self.slots[at] = self.slots[2 * at].with(self.slots[2 * at + 1]);
        }
        (self.whole, self.each) = (SLOTS / 2, self.each * 2);
    }

    /// Every stretch so far, the first first. The last may be shorter
    /// than the rest.
    pub fn all(&self) -> &[Stretch] {
        &self.slots[..self.whole + usize::from(self.into > 0)]
    }

    /// How many seconds each stretch is.
    pub fn each(&self) -> f32 {
        self.each as f32 / COURSE_RATE as f32
    }

    /// How many seconds it has been told of.
    pub fn seconds(&self) -> f32 {
        (self.whole * self.each + self.into) as f32 / COURSE_RATE as f32
    }

    /// Forgets it all.
    pub fn reset(&mut self) {
        (self.whole, self.each, self.into) = (0, 1, 0);
    }

    /// Is what `other` is, with nothing allocated.
    pub fn copy_from(&mut self, other: &Self) {
        *self.slots = *other.slots;
        (self.whole, self.each, self.into) = (other.whole, other.each, other.into);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_song_of_any_length_is_there_whole() {
        for tellings in [1, 7, 511, 512, 513, 5_000, 72_000] {
            let mut course = Course::default();
            for i in 0..tellings {
                // Louder all along, with one loud moment near the start.
                let short = -40.0 + 30.0 * i as f32 / tellings as f32;
                course.hear(short, if i == 3 { -1.0 } else { short });
            }
            let all = course.all();
            assert!(all.len() <= SLOTS, "{tellings}");
            assert!(tellings < 512 || all.len() >= SLOTS / 2, "{tellings}");
            let long = tellings as f32 / 10.0;
            assert!((course.seconds() - long).abs() < 0.01, "{tellings}");
            // End to end, in order, and each as long as it says.
            assert_eq!(all[0].low, -40.0);
            assert!(all.windows(2).all(|two| two[0].high < two[1].low));
            let spans = (all.len() as f32 - 1.0) * course.each();
            assert!(spans < long && long <= spans + course.each() + 0.01);
            // The one loud moment is not lost by being folded.
            let loudest = all.iter().map(|s| s.moment).fold(SILENT, f32::max);
            assert!(tellings < 4 || loudest == -1.0, "{tellings}: {loudest}");
        }
    }

    #[test]
    fn a_silence_in_a_stretch_is_seen_and_a_reset_forgets() {
        let mut course = Course::default();
        for i in 0..1024 {
            let short = if i == 500 { SILENT } else { -20.0 };
            course.hear(short, short);
        }
        assert_eq!(course.all().iter().filter(|s| s.low == SILENT).count(), 1);
        assert!(course.all().iter().all(|s| s.high == -20.0));

        let mut copy = Course::default();
        copy.copy_from(&course);
        assert_eq!(copy.all(), course.all());
        assert_eq!(copy.each(), course.each());
        course.reset();
        assert!(course.all().is_empty());
        course.hear(-9.0, -8.0);
        assert_eq!((course.all().len(), course.each()), (1, 0.1));
        assert_eq!(copy.all().len(), 256);
    }
}
