//! A threshold that goes on finding itself (`EqDynamic::finds`).
//!
//! It is the rule a press of the button goes by, kept up: the loudest
//! twentieth of what the band hears moves it all of its range, and what is
//! usual moves it not at all. What it heard is kept as how often each level
//! came, a dB at a time, and is slowly forgotten, so that a verse gives way
//! to a chorus and a gap between them to neither.

// The levels told apart, a dB each, from the lowest.
const LOWEST: f64 = -100.0;
const LEVELS: usize = 124;
// The loudest in each of these is one more that is counted.
const TELLS_A_SECOND: f64 = 30.0;
// Over how much sound what was heard is forgotten, to a third. The loudest
// twentieth is so noticed in a quarter of a second when a sound gets
// louder, and let go of in three times this when it gets quieter.
const KEPT_S: f64 = 5.0;
// Half a second of sound before it moves anything.
const LEAST: u32 = 15;
// The threshold goes where it is found to be over about this.
const GLIDE_S: f64 = 0.3;
const EDGE: f64 = 0.05;
// Past anything that could be heard.
pub(super) const NOWHERE: f64 = 1000.0;

#[derive(Debug, Clone, Copy)]
pub(super) struct Finds {
    often: [f32; LEVELS],
    all: f32,
    keep: f32,
    counted: u32,
    loudest: Option<f64>,
    every: u32,
    left: u32,
    glide: f64,
    to: f64,
    at: Option<f64>,
}

impl Finds {
    /// `rate` is how many times a second it is asked.
    pub(super) fn new(rate: f64) -> Self {
        let every = (rate / TELLS_A_SECOND).round().max(1.0) as u32;
        Self {
            often: [0.0; LEVELS],
            all: 0.0,
            keep: (-1.0 / (TELLS_A_SECOND * KEPT_S)).exp() as f32,
            counted: 0,
            loudest: None,
            every,
            left: every,
            glide: 1.0 - (-1.0 / (GLIDE_S * rate)).exp(),
            to: 0.0,
            at: None,
        }
    }

    pub(super) fn forget(&mut self) {
        self.often = [0.0; LEVELS];
        (self.all, self.counted) = (0.0, 0);
        (self.loudest, self.at) = (None, None);
        self.left = self.every;
    }

    /// Where it is, if it has heard enough to say.
    pub(super) fn at(&self) -> Option<f64> {
        self.at
    }

    /// What the band hears now, or `None` for nothing, and where the
    /// threshold is: out of reach until there has been enough to hear.
    #[inline(always)]
    pub(super) fn next(&mut self, level: Option<f64>, reach: f64, below: bool) -> f64 {
        if let Some(level) = level {
            self.loudest = Some(self.loudest.map_or(level, |was| was.max(level)));
        }
        self.left -= 1;
        if self.left == 0 {
            self.left = self.every;
            if let Some(level) = self.loudest.take() {
                self.count(level, reach, below);
            }
        }
        match &mut self.at {
            Some(at) => {
                *at += self.glide * (self.to - *at);
                *at
            }
            None if below => -NOWHERE,
            None => NOWHERE,
        }
    }

    // One more level heard. It counts between the two it is between, so
    // that one held is found where it is and not to the nearest dB.
    fn count(&mut self, level: f64, reach: f64, below: bool) {
        self.often.iter_mut().for_each(|often| *often *= self.keep);
        self.all = self.all * self.keep + 1.0;
        let at = (level - LOWEST).clamp(0.0, (LEVELS - 2) as f64);
        let (low, over) = (at as usize, at.fract() as f32);
        self.often[low] += 1.0 - over;
        self.often[low + 1] += over;
        self.counted = (self.counted + 1).min(LEAST);
        if self.counted < LEAST {
            return;
        }
        let usual = self.under(0.5);
        self.to = match below {
            true => usual.min(self.under(EDGE) + reach),
            false => usual.max(self.under(1.0 - EDGE) - reach),
        };
        self.at.get_or_insert(self.to);
    }

    // The level that this much of what was heard is under.
    fn under(&self, part: f64) -> f64 {
        let want = part as f32 * self.all;
        let mut sum = 0.0;
        for (k, often) in self.often.iter().enumerate() {
            if sum + often >= want && *often > 0.0 {
                // Spread half a dB either side of where it is counted.
                let into = ((want - sum) / often).clamp(0.0, 1.0) as f64;
                return LOWEST + k as f64 + into - 0.5;
            }
            sum += often;
        }
        LOWEST + (LEVELS - 1) as f64
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const RATE: f64 = 1200.0;

    // It after hearing these levels, each for a thirtieth of a second.
    fn after(levels: impl IntoIterator<Item = Option<f64>>, reach: f64, below: bool) -> Finds {
        let mut finds = Finds::new(RATE);
        for level in levels {
            for _ in 0..40 {
                finds.next(level, reach, below);
            }
        }
        finds
    }

    // A hundred levels evenly from -50 to -20 in no order, over and over.
    fn spread(turns: usize) -> impl Iterator<Item = Option<f64>> + Clone {
        (0..100 * turns).map(|i| Some(-50.0 + 30.0 * ((i * 37) % 100) as f64 / 99.0))
    }

    #[test]
    fn the_loudest_of_it_moves_a_band_all_the_way_and_what_is_usual_not_at_all() {
        // The loudest twentieth is over -21.5 and the usual is -35.
        let cases = [
            (6.0, false, -27.5),
            (30.0, false, -35.0),
            (6.0, true, -42.5),
            (30.0, true, -35.0),
        ];
        for (reach, below, want) in cases {
            let at = after(spread(6), reach, below).at().unwrap();
            assert!((at - want).abs() < 1.0, "{reach} {below}: {at}");
        }
    }

    #[test]
    fn a_level_that_never_changes_is_the_threshold_and_moves_nothing() {
        for level in [-60.0, -31.4, -3.7] {
            let at = after(vec![Some(level); 90], 12.0, false).at().unwrap();
            assert!((at - level).abs() < 0.6, "{level}: {at}");
        }
    }

    #[test]
    fn it_moves_nothing_until_there_is_enough_to_go_by() {
        for below in [false, true] {
            let mut short = after(vec![Some(-20.0); 14], 6.0, below);
            assert_eq!(short.at(), None);
            let nowhere = short.next(Some(-20.0), 6.0, below);
            assert!(if below {
                nowhere < -200.0
            } else {
                nowhere > 200.0
            });
            assert!(after(vec![Some(-20.0); 15], 6.0, below).at().is_some());
        }
    }

    #[test]
    fn silence_leaves_it_where_it_was_and_another_sound_does_not() {
        let mut finds = after(spread(6), 6.0, false);
        let was = finds.at().unwrap();
        for _ in 0..(60.0 * RATE) as usize {
            finds.next(None, 6.0, false);
        }
        assert!((finds.at().unwrap() - was).abs() < 0.5);
        // The same 20 dB down is a quiet bar for two seconds, and is what
        // there is by twenty. Back up, it is as it was in five.
        for (down, secs, want) in [(20.0, 2, 0.0), (20.0, 18, -20.0), (0.0, 5, 0.0)] {
            for level in spread(1).cycle().take(30 * secs) {
                for _ in 0..40 {
                    finds.next(level.map(|db| db - down), 6.0, false);
                }
            }
            let by = finds.at().unwrap() - was;
            assert!((by - want).abs() < 2.0, "{down} down for {secs}: {by}");
        }
    }

    #[test]
    fn it_glides_and_never_jumps() {
        let mut finds = after(spread(6), 6.0, false);
        let mut was = finds.at().unwrap();
        for i in 0..(20.0 * RATE) as usize {
            let level = if i % 700 < 90 { -3.0 } else { -70.0 };
            let at = finds.next(Some(level), 6.0, false);
            // No more than a dB in ten thousandths of a second or so.
            assert!((at - was).abs() < 0.2, "{was} to {at}");
            was = at;
        }
    }
}
