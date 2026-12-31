//! The two levels a plugin is worked by, how hard the sound goes in and
//! how loud it comes out, eased together so that one taken up as far as
//! the other is taken down leaves the sound as loud all the way there.
//!
//! Eased each in gain, they do not: one rises evenly from 1 to 16 while
//! the other falls evenly from 1 to a sixteenth, and half way the two
//! make 4.5 between them. They are eased in decibels here, where what
//! one gains the other loses. They start where they are first told and
//! not at a default, since nothing has been heard yet to ease from. And
//! the level going out waits as long as the sound is late, so that it
//! meets the sound it was set with.

use crate::pole;

/// How near counts as there, in dB: a step of 0.0001 in gain.
const ARRIVED_DB: f32 = 0.001;

// The same sum as `kit::level::db_to_gain`, so that a level at rest is
// what a plugin that works it out for itself has, to the last bit.
fn gain_of(db: f32) -> f32 {
    10f32.powf(db / 20.0)
}

#[derive(Debug, Clone, Copy)]
struct Level {
    db: f32,
    gain: f32,
}

impl Level {
    fn at(db: f32) -> Self {
        Self {
            db,
            gain: gain_of(db),
        }
    }

    // One sample nearer `target`, and whether it moved.
    #[inline]
    fn next(&mut self, target: f32, pole: f32) -> bool {
        if self.db == target {
            return false;
        }
        let next = target + (self.db - target) * pole;
        *self = Self::at(match (next - target).abs() < ARRIVED_DB {
            true => target,
            false => next,
        });
        true
    }
}

/// See the top of this file. A plugin makes one in `prepare` and asks
/// it for the two gains once a sample.
#[derive(Debug, Clone)]
pub struct LevelPair {
    input: Level,
    output: Level,
    pole: f32,
    // The output's gain for each sample still inside the plugin.
    inside: Box<[f32]>,
    at: usize,
    // Samples until everything in `inside` is the same again.
    moving: usize,
    told: bool,
}

impl LevelPair {
    /// Eases over `ms`. `late` is how many samples the sound takes from
    /// where the first gain is put on it to where the second is.
    /// Allocates.
    pub fn new(ms: f32, rate: f32, late: usize) -> Self {
        Self {
            input: Level::at(0.0),
            output: Level::at(0.0),
            pole: pole(ms, rate),
            inside: vec![1.0; late].into(),
            at: 0,
            moving: 0,
            told: false,
        }
    }

    /// Nothing has been heard: the next levels told are where it
    /// starts, with no easing.
    pub fn reset(&mut self) {
        self.told = false;
    }

    /// The gains for the sound going in and the sound coming out at
    /// this sample, for an input and an output set in dB. At rest it
    /// costs two comparisons.
    #[inline]
    pub fn next(&mut self, input: f32, output: f32) -> (f32, f32) {
        let still = self.moving == 0 && self.input.db == input && self.output.db == output;
        match self.told && still {
            true => (self.input.gain, self.output.gain),
            false => self.moved(input, output),
        }
    }

    fn moved(&mut self, input: f32, output: f32) -> (f32, f32) {
        if !std::mem::replace(&mut self.told, true) {
            (self.input, self.output) = (Level::at(input), Level::at(output));
            self.inside.fill(self.output.gain);
            self.moving = 0;
            return (self.input.gain, self.output.gain);
        }
        self.input.next(input, self.pole);
        self.moving = match self.output.next(output, self.pole) {
            true => self.inside.len(),
            false => self.moving.saturating_sub(1),
        };
        let Some(slot) = self.inside.get_mut(self.at) else {
            return (self.input.gain, self.output.gain);
        };
        let out = std::mem::replace(slot, self.output.gain);
        self.at = (self.at + 1) % self.inside.len();
        (self.input.gain, out)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const RATE: f32 = 48_000.0;

    // What a steady sound of 1 comes out at, through a plugin `late`
    // samples late that does nothing else, for each sample of `told`.
    fn through(pair: &mut LevelPair, late: usize, told: &[(f32, f32)]) -> Vec<f32> {
        let mut pushed = std::collections::VecDeque::from(vec![None; late]);
        told.iter()
            .map(|&(input, output)| {
                let (gain_in, out) = pair.next(input, output);
                pushed.push_back(Some(gain_in));
                pushed.pop_front().flatten().map_or(1.0, |x| x * out)
            })
            .collect()
    }

    #[test]
    fn one_up_as_far_as_the_other_goes_down_is_as_loud_all_the_way() {
        for late in [0, 1, 65, 1000] {
            for far in [24.0, -24.0, 3.0] {
                let mut told = vec![(0.0, 0.0); 100];
                told.extend(vec![(far, -far); 24_000]);
                let mut pair = LevelPair::new(20.0, RATE, late);
                for (i, x) in through(&mut pair, late, &told).iter().enumerate() {
                    assert!((x - 1.0).abs() < 1e-3, "{far} dB, {late} late, {i}: {x}");
                }
            }
        }
    }

    #[test]
    fn it_starts_where_it_is_first_told_and_so_again_after_a_reset() {
        let mut pair = LevelPair::new(20.0, RATE, 40);
        for (input, output) in [(12.0, -6.0), (-3.0, 24.0)] {
            pair.reset();
            for i in 0..200 {
                let want = (gain_of(input), gain_of(output));
                assert_eq!(pair.next(input, output), want, "{i}");
            }
        }
    }

    #[test]
    fn it_arrives_exactly_and_steps_no_further_than_an_ear_can_tell() {
        let mut pair = LevelPair::new(20.0, RATE, 65);
        pair.next(0.0, 0.0);
        let mut last = (1.0f32, 1.0f32);
        for i in 0..24_000 {
            let now = pair.next(-24.0, 6.0);
            for (was, is) in [(last.0, now.0), (last.1, now.1)] {
                // 0.03 dB: the most a step of 24 dB over 20 ms takes.
                assert!((is / was).ln().abs() < 0.0031, "{i}: {was} to {is}");
            }
            last = now;
        }

        assert_eq!(last, (gain_of(-24.0), gain_of(6.0)));
        assert_eq!(pair.moving, 0);
    }

    #[test]
    fn the_level_going_out_waits_as_long_as_the_sound_is_late() {
        let late = 100;
        let mut pair = LevelPair::new(0.0, RATE, late);
        pair.next(0.0, 0.0);
        let outs: Vec<f32> = (0..200).map(|_| pair.next(0.0, -6.0).1).collect();

        assert_eq!(outs.iter().position(|x| *x < 1.0), Some(late));
        assert_eq!(outs[199], gain_of(-6.0));
    }
}
