//! What the music itself tells: gain and phase by pitch, loudness, the
//! level out for the level in, how late, and the wave.

use kit_dsp::Loudness;
use kit_probe::{Against, Curve, Late, POINTS, find_late};
use std::collections::VecDeque;

/// How much of the sound is kept, for a capture.
pub const KEPT_SECONDS: f64 = 10.0;
const MOST_KEPT: usize = 1 << 20;
/// How many levels are kept, one every hundredth of a second.
pub const LEVELS: usize = 600;
/// How many frames of the wave are shown.
pub const WAVE: usize = 1024;
/// Under this there is no sound to speak of, in dB.
pub const QUIET_DB: f32 = -90.0;
// How much sound the lateness is looked for in.
const LATE_OVER: usize = 32_768;

/// Middle and sides of a left and a right.
pub fn halved([l, r]: [f32; 2]) -> [f32; 2] {
    [(l + r) * 0.5, (l - r) * 0.5]
}

fn db(power: f64) -> f32 {
    (10.0 * power.max(1e-20).log10()) as f32
}

pub struct Live {
    pub rate: f64,
    middle_and_sides: bool,
    against: Against,
    loud: Box<[Loudness; 2]>,
    /// The last of it, newest last: in left and right, then out.
    pub kept: VecDeque<[f32; 4]>,
    /// How many frames there have been in all.
    pub count: u64,
    /// The level going in and coming out, a hundredth of a second each,
    /// and how many of them there is room for.
    pub levels: VecDeque<[f32; 2]>,
    most_levels: usize,
    sums: [f64; 2],
    into: usize,
    since_late: usize,
    /// How late it was last heard to be.
    pub late: Option<Late>,
    /// How many times something that is no number came out.
    pub no_number: u64,
    /// While a test is played out loud: all there has been since.
    pub recorded: Option<Vec<[f32; 4]>>,
    // Whether all of the sound is there, and it is as loud as the whole
    // of it is.
    all_there: bool,
    /// Where the wave is looked at, in place of its newest.
    pub wave_from: Option<usize>,
}

impl Live {
    pub fn new(rate: f64, seconds: f64, middle_and_sides: bool) -> Self {
        let loudness = || Loudness::new(rate as f32);
        Self {
            rate,
            middle_and_sides,
            against: Against::new(rate, seconds),
            loud: Box::new([loudness(), loudness()]),
            kept: VecDeque::new(),
            count: 0,
            levels: VecDeque::with_capacity(LEVELS),
            most_levels: LEVELS,
            sums: [0.0; 2],
            into: 0,
            since_late: 0,
            late: None,
            no_number: 0,
            recorded: None,
            all_there: false,
            wave_from: None,
        }
    }

    /// For a sound that is `seconds` long and is all there: read from
    /// end to end, and not the newer the more.
    pub fn whole(rate: f64, seconds: f64, middle_and_sides: bool) -> Self {
        Self {
            most_levels: (seconds * 100.0).ceil() as usize + 1,
            all_there: true,
            ..Self::new(rate, 1000.0 * seconds.max(0.1), middle_and_sides)
        }
    }

    pub fn look_back(&mut self, seconds: f64) {
        self.against.look_back(seconds);
    }

    /// Reads the two halves from now on, or left and right.
    pub fn halves(&mut self, middle_and_sides: bool) {
        if self.middle_and_sides != middle_and_sides {
            self.middle_and_sides = middle_and_sides;
            self.against.reset();
        }
    }

    /// Whether it reads middle and sides.
    pub fn by_halves(&self) -> bool {
        self.middle_and_sides
    }

    /// The two ends are no longer lined up as they were.
    pub fn starts_again(&mut self) {
        self.against.reset();
    }

    /// Counts loudness and peaks from now.
    pub fn recount(&mut self) {
        self.loud.iter_mut().for_each(Loudness::reset);
        self.no_number = 0;
    }

    pub fn feed(&mut self, frames: &[[f32; 4]]) {
        let step = (self.rate / 100.0).max(1.0) as usize;
        for frame in frames {
            if frame.iter().any(|x| !x.is_finite()) {
                self.no_number += 1;
            }
            let [a, b, c, d] = frame.map(|x| if x.is_finite() { x } else { 0.0 });
            let (before, after) = ([a, b], [c, d]);
            self.loud[0].next(a, b);
            self.loud[1].next(c, d);
            match self.middle_and_sides {
                true => self.against.next(halved(before), halved(after)),
                false => self.against.next(before, after),
            }
            for (sum, [l, r]) in self.sums.iter_mut().zip([before, after]) {
                *sum += 0.5 * (l as f64 * l as f64 + r as f64 * r as f64);
            }
            self.into += 1;
            if self.into >= step {
                if self.levels.len() >= self.most_levels {
                    self.levels.pop_front();
                }
                // As a sine's peak, which is how the settings of a
                // compressor are most often marked.
                let level = |sum: f64| db(2.0 * sum / self.into as f64);
                self.levels.push_back(self.sums.map(level));
                (self.sums, self.into) = ([0.0; 2], 0);
            }
            self.kept.push_back([a, b, c, d]);
        }
        self.count += frames.len() as u64;
        self.since_late += frames.len();
        let most = ((self.rate * KEPT_SECONDS) as usize).min(MOST_KEPT);
        let over = self.kept.len().saturating_sub(most);
        self.kept.drain(..over);
        if let Some(recorded) = &mut self.recorded {
            recorded.extend_from_slice(frames);
        }
    }

    /// Looks for how late it is, once in a while: `Some` when it has,
    /// and has found it.
    pub fn listen_for_late(&mut self, most: usize) -> Option<Late> {
        let enough = self.kept.len() >= LATE_OVER && self.since_late >= self.rate as usize / 2;
        if !enough {
            return None;
        }
        self.since_late = 0;
        let last = self.kept.range(self.kept.len() - LATE_OVER..);
        // Not the plain sum, in which one side can undo the other.
        let [before, after]: [Vec<f32>; 2] =
            [0, 2].map(|k| last.clone().map(|f| f[k] + 0.6 * f[k + 1]).collect());
        self.late = find_late(&before, &after, most);
        self.late
    }

    /// What is done to each pitch, on both sides or both halves.
    pub fn curves(&self) -> [Curve; 2] {
        self.against.read(0.0)
    }

    /// Whether there is enough yet for the curves to mean anything.
    pub fn told(&self) -> bool {
        self.against.pieces() >= 2.0
    }

    /// Loudness in and out, in LUFS: of the last three seconds, or of
    /// all of a sound that is all there.
    pub fn loudness(&self) -> [f32; 2] {
        self.loud.each_ref().map(|loud| match self.all_there {
            true => loud.integrated(),
            false => loud.short_term(),
        })
    }

    /// The highest the wave has reached in and out, in dB.
    pub fn true_peaks(&self) -> [f32; 2] {
        [self.loud[0].true_peak(), self.loud[1].true_peak()]
    }

    /// Whether anything has gone in lately.
    pub fn heard(&self) -> bool {
        let last = self.levels.iter().rev().take(100);
        last.into_iter().any(|[before, _]| *before > QUIET_DB)
    }

    /// The newest stretch of the wave that starts where it rises
    /// through nought, so that it stands still: one side or half, in
    /// and out.
    pub fn wave(&self) -> [Vec<f32>; 2] {
        let of = |f: &[f32; 4]| match self.middle_and_sides {
            true => [halved([f[0], f[1]])[0], halved([f[2], f[3]])[0]],
            false => [f[0], f[2]],
        };
        let Some(newest) = self.kept.len().checked_sub(WAVE) else {
            return [Vec::new(), Vec::new()];
        };
        let newest = self.wave_from.map_or(newest, |from| from.min(newest));
        let first = newest.saturating_sub(WAVE * 2).max(1);
        let from = (first..=newest)
            .rev()
            .find(|i| of(&self.kept[i - 1])[0] <= 0.0 && of(&self.kept[*i])[0] > 0.0)
            .unwrap_or(newest);
        let wave = self.kept.range(from..from + WAVE);
        [0, 1].map(|k| wave.clone().map(|f| of(f)[k]).collect())
    }

    /// The gain of both sides together, for one line of it.
    pub fn gain(&self) -> Vec<f32> {
        let [a, b] = self.curves();
        (0..POINTS)
            .map(|k| match (a.sure[k] > 0.5, b.sure[k] > 0.5) {
                (true, false) => a.gain_db[k],
                (false, true) => b.gain_db[k],
                _ => 0.5 * (a.gain_db[k] + b.gain_db[k]),
            })
            .collect()
    }
}
