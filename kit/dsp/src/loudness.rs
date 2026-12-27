//! Loudness as a broadcaster measures it (ITU-R BS.1770, EBU R 128):
//! how loud a sound is to an ear, not how high its samples reach.
//!
//! The sound is weighted the way a head and an ear weight it (a shelf
//! that lifts the top, a high-pass that drops the deep bass: "K
//! weighting"), squared and averaged. Three averages are kept:
//! momentary, over the last 400 ms; short term, over the last three
//! seconds; and integrated, over everything since the last reset,
//! with the quiet stretches gated out so a pause does not pull a
//! programme's figure down. With them, the loudness range (EBU Tech
//! 3342: how far the short term figure moves, its quietest tenth and
//! loudest twentieth left out) and the true peak (how high the wave
//! reaches between the samples, found by filling it in four to one).
//!
//! All in LUFS, where 0 is a full-scale tone's worth and -23 is
//! where European broadcast sits. Held to the EBU's own test signals
//! (Tech 3341, 3342) in the tests below. Nothing allocates after
//! `new`.

use std::f64::consts::PI;

/// The loudness of nothing at all.
pub const SILENT: f32 = f32::NEG_INFINITY;
// Where the standard's absolute gate sits, and the least that is
// counted at all.
const FLOOR: f64 = -70.0;
// The top of what is counted apart: louder goes in the top bin.
const CEILING: f64 = 5.0;
// Ten bins to a loudness unit, as the gates need no finer.
const BINS: usize = ((CEILING - FLOOR) * 10.0) as usize + 1;
// A tenth of a second: the step every average moves by.
const STEPS_A_SECOND: f32 = 10.0;
// Momentary is four steps, short term thirty.
const MOMENT: usize = 4;
const SHORT: usize = 30;
// The standard's offset, which makes a full-scale 1 kHz tone on one
// side read -3.01.
const OFFSET: f64 = -0.691;
// How far under the ungated figure the second gate sits, for the
// integrated figure and for the range.
const GATE: f64 = 10.0;
const RANGE_GATE: f64 = 20.0;
// The taps of each of the filters that fill a wave in between its
// samples for the true peak.
pub(crate) const TAPS: usize = 12;

fn lufs(energy: f64) -> f64 {
    OFFSET + 10.0 * energy.max(1e-30).log10()
}

fn bin_of(loudness: f64) -> Option<usize> {
    (loudness >= FLOOR).then(|| (((loudness - FLOOR) * 10.0) as usize).min(BINS - 1))
}

// The loudness at the middle of a bin.
fn at_bin(bin: usize) -> f64 {
    FLOOR + (bin as f64 + 0.5) / 10.0
}

// One second-order filter, its memory in doubles.
#[derive(Debug, Clone, Copy, Default)]
pub(crate) struct Stage {
    b: [f64; 3],
    a: [f64; 2],
    z: [f64; 2],
}

impl Stage {
    pub(crate) fn clear(&mut self) {
        self.z = [0.0; 2];
    }

    #[inline]
    pub(crate) fn next(&mut self, x: f64) -> f64 {
        let y = self.b[0] * x + self.z[0];
        self.z[0] = self.b[1] * x - self.a[0] * y + self.z[1];
        self.z[1] = self.b[2] * x - self.a[1] * y;
        y
    }
}

// The two stages of K weighting at `rate`, from the standard's own
// shelf and high-pass, which it gives at 48 kHz alone: the same two
// analogue filters brought to any rate.
pub(crate) fn weighting(rate: f64) -> [Stage; 2] {
    let (f0, gain_db, q) = (1681.974450955533, 3.999843853973347, 0.7071752369554196);
    let k = (PI * f0 / rate).tan();
    let vh = 10f64.powf(gain_db / 20.0);
    let vb = vh.powf(0.4996667741545416);
    let a0 = 1.0 + k / q + k * k;
    let shelf = Stage {
        b: [
            (vh + vb * k / q + k * k) / a0,
            2.0 * (k * k - vh) / a0,
            (vh - vb * k / q + k * k) / a0,
        ],
        a: [2.0 * (k * k - 1.0) / a0, (1.0 - k / q + k * k) / a0],
        z: [0.0; 2],
    };
    let (f0, q) = (38.13547087602444, 0.5003270373238773);
    let k = (PI * f0 / rate).tan();
    let a0 = 1.0 + k / q + k * k;
    let high = Stage {
        b: [1.0, -2.0, 1.0],
        a: [2.0 * (k * k - 1.0) / a0, (1.0 - k / q + k * k) / a0],
        z: [0.0; 2],
    };
    [shelf, high]
}

// How many points to a sample the standard reading fills in at a
// rate: four at ordinary rates, two at double rates, and at four times
// the rate the samples are near enough.
fn points_at(rate: f32) -> usize {
    match rate {
        r if r < 80_000.0 => 4,
        r if r < 160_000.0 => 2,
        _ => 1,
    }
}

// The standard reading's filters at a rate, for whatever else holds
// a peak to what this meter reads.
pub(crate) fn standard_fills(rate: f32) -> Vec<[f32; TAPS]> {
    fills(points_at(rate))
}

// The filters that fill a wave in: for each point between two
// samples, a short windowed sinc that says what the wave was there.
// The first is the sample itself.
fn fills(points: usize) -> Vec<[f32; TAPS]> {
    (0..points)
        .map(|point| {
            let between = point as f64 / points as f64;
            let middle = (TAPS / 2 - 1) as f64 + between;
            let mut taps = [0.0f64; TAPS];
            for (k, tap) in taps.iter_mut().enumerate() {
                let t = k as f64 - middle;
                let sinc = if t.abs() < 1e-9 {
                    1.0
                } else {
                    (PI * t).sin() / (PI * t)
                };
                let window = 0.5 + 0.5 * (PI * t / (TAPS / 2) as f64).cos();
                *tap = if t.abs() >= (TAPS / 2) as f64 {
                    0.0
                } else {
                    sinc * window
                };
            }
            // A steady level comes out as itself.
            let sum: f64 = taps.iter().sum();
            taps.map(|tap| (tap / sum) as f32)
        })
        .collect()
}

/// Loudness, loudness range and true peak of a left and a right.
#[derive(Debug, Clone)]
pub struct Loudness {
    weights: [[Stage; 2]; 2],
    // Samples to a step, how far into this one, and its sum so far.
    step: usize,
    into: usize,
    sum: f64,
    // The last thirty steps' mean squares, and how many there have been.
    steps: [f64; SHORT],
    at: usize,
    seen: usize,
    // Every 400 ms block since the reset, by its loudness: how many
    // fell in each bin and their energy together. And every three
    // second stretch, counted the same way, for the range.
    blocks: Box<[(u32, f64)]>,
    stretches: Box<[u32]>,
    // For the true peak: the filters, each side's last samples, where
    // the newest is, and the highest the filled-in wave has reached.
    fills: Vec<[f32; TAPS]>,
    // Each sample is kept twice, a filter's length apart, so the last
    // samples are always side by side and no read wraps round.
    recent: [[f32; 2 * TAPS]; 2],
    newest: usize,
    peak: f32,
    // The integrated figure and the range, worked out when a step ends,
    // which is the only time either can change: a plugin may ask for
    // them every block, and each is a walk over every bin.
    integrated: f32,
    range: f32,
}

impl Loudness {
    pub fn new(rate: f32) -> Self {
        let points = points_at(rate);
        Self {
            weights: [weighting(rate as f64); 2],
            step: ((rate / STEPS_A_SECOND).round() as usize).max(1),
            into: 0,
            sum: 0.0,
            steps: [0.0; SHORT],
            at: 0,
            seen: 0,
            blocks: vec![(0, 0.0); BINS].into_boxed_slice(),
            stretches: vec![0; BINS].into_boxed_slice(),
            fills: fills(points),
            recent: [[0.0; 2 * TAPS]; 2],
            newest: 0,
            peak: 0.0,
            integrated: SILENT,
            range: 0.0,
        }
    }

    /// Forgets everything: the integrated figure, the range and the
    /// true peak start again.
    pub fn reset(&mut self) {
        self.weights
            .iter_mut()
            .flatten()
            .for_each(|stage| stage.z = [0.0; 2]);
        (self.into, self.sum, self.at, self.seen) = (0, 0.0, 0, 0);
        self.steps = [0.0; SHORT];
        self.blocks.iter_mut().for_each(|bin| *bin = (0, 0.0));
        self.stretches.iter_mut().for_each(|bin| *bin = 0);
        self.recent = [[0.0; 2 * TAPS]; 2];
        self.peak = 0.0;
        (self.integrated, self.range) = (SILENT, 0.0);
    }

    // The mean square of the last `count` steps, or of as many as
    // there have been.
    fn mean(&self, count: usize) -> Option<f64> {
        let have = self.seen.min(count);
        (have > 0).then(|| {
            (1..=have)
                .map(|back| self.steps[(self.at + SHORT - back) % SHORT])
                .sum::<f64>()
                / have as f64
        })
    }

    /// One sample of each side.
    #[inline]
    pub fn next(&mut self, left: f32, right: f32) {
        // The true peak: the wave filled in between this sample and
        // the ones before it.
        self.newest = (self.newest + 1) % TAPS;
        for (side, x) in [left, right].into_iter().enumerate() {
            let recent = &mut self.recent[side];
            recent[self.newest] = x;
            recent[self.newest + TAPS] = x;
            // Oldest first, as the filters are laid out.
            let last = &recent[self.newest + 1..self.newest + 1 + TAPS];
            for taps in &self.fills {
                let filled: f32 = taps.iter().zip(last).map(|(tap, x)| tap * x).sum();
                self.peak = self.peak.max(filled.abs());
            }
        }
        // The loudness: weighted, squared, summed over both sides.
        for (side, x) in [left, right].into_iter().enumerate() {
            let [shelf, high] = &mut self.weights[side];
            let weighted = high.next(shelf.next(x as f64));
            self.sum += weighted * weighted;
        }
        self.into += 1;
        if self.into < self.step {
            return;
        }
        self.steps[self.at] = self.sum / self.step as f64;
        self.at = (self.at + 1) % SHORT;
        self.seen += 1;
        (self.into, self.sum) = (0, 0.0);
        // A 400 ms block ends every step once there have been four,
        // and a three second stretch once there have been thirty.
        if self.seen >= MOMENT {
            let energy = self.mean(MOMENT).unwrap_or(0.0);
            if let Some(bin) = bin_of(lufs(energy)) {
                self.blocks[bin].0 += 1;
                self.blocks[bin].1 += energy;
            }
        }
        if self.seen >= SHORT
            && let Some(bin) = bin_of(lufs(self.mean(SHORT).unwrap_or(0.0)))
        {
            self.stretches[bin] += 1;
        }
        self.integrated = self.integrated_now();
        self.range = self.range_now();
    }

    fn said(energy: Option<f64>) -> f32 {
        match energy {
            Some(energy) if energy > 1e-12 => lufs(energy) as f32,
            _ => SILENT,
        }
    }

    /// Over the last 400 ms, in LUFS.
    pub fn momentary(&self) -> f32 {
        Self::said(self.mean(MOMENT))
    }

    /// Over the last three seconds, in LUFS.
    pub fn short_term(&self) -> f32 {
        Self::said(self.mean(SHORT))
    }

    /// Over everything since the reset, in LUFS, with what is quiet
    /// gated out: first whatever is under -70, then whatever is more
    /// than 10 under the figure that leaves.
    pub fn integrated(&self) -> f32 {
        self.integrated
    }

    /// How far the short term figure has moved, in loudness units:
    /// from the level it was over nine tenths of the time to the
    /// level it was over one twentieth of it, of the stretches no
    /// more than 20 under their average.
    pub fn range(&self) -> f32 {
        self.range
    }

    fn integrated_now(&self) -> f32 {
        let over = |from: usize| {
            let (count, energy) = self.blocks[from..]
                .iter()
                .fold((0u64, 0.0), |(n, e), (count, energy)| {
                    (n + *count as u64, e + energy)
                });
            (count > 0).then(|| energy / count as f64)
        };
        let Some(ungated) = over(0) else {
            return SILENT;
        };
        let gate = lufs(ungated) - GATE;
        let from = (0..BINS).find(|bin| at_bin(*bin) >= gate).unwrap_or(0);
        Self::said(over(from))
    }

    fn range_now(&self) -> f32 {
        let total: u64 = self.stretches.iter().map(|n| *n as u64).sum();
        if total == 0 {
            return 0.0;
        }
        // The average of the stretches' energies, each at its bin.
        let energy: f64 = self
            .stretches
            .iter()
            .enumerate()
            .map(|(bin, n)| *n as f64 * 10f64.powf((at_bin(bin) - OFFSET) / 10.0))
            .sum::<f64>()
            / total as f64;
        let gate = lufs(energy) - RANGE_GATE;
        let from = (0..BINS).find(|bin| at_bin(*bin) >= gate).unwrap_or(0);
        let kept: u64 = self.stretches[from..].iter().map(|n| *n as u64).sum();
        if kept == 0 {
            return 0.0;
        }
        let level_at = |share: f64| {
            let want = (share * (kept - 1) as f64).round() as u64;
            let mut passed = 0u64;
            (from..BINS)
                .find(|bin| {
                    passed += self.stretches[*bin] as u64;
                    passed > want
                })
                .map_or(at_bin(BINS - 1), at_bin)
        };
        (level_at(0.95) - level_at(0.10)) as f32
    }

    /// The highest the wave has reached since the reset, between the
    /// samples as well as at them, in dB against full scale.
    pub fn true_peak(&self) -> f32 {
        match self.peak > 0.0 {
            true => 20.0 * self.peak.log10(),
            false => SILENT,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // A tone on both sides: `(seconds, dB against full scale)` after
    // one another, at 1 kHz.
    fn fed(rate: f32, parts: &[(f32, f32)]) -> Loudness {
        let mut loudness = Loudness::new(rate);
        let mut i = 0usize;
        for (seconds, db) in parts {
            let gain = 10f32.powf(db / 20.0);
            for _ in 0..(seconds * rate) as usize {
                let x = gain * (std::f32::consts::TAU * 1000.0 * i as f32 / rate).sin();
                loudness.next(x, x);
                i += 1;
            }
        }
        loudness
    }

    #[test]
    fn a_tone_on_both_sides_reads_its_own_level() {
        // EBU Tech 3341, cases 1 and 2: a 1 kHz tone at -23 and at
        // -33 against full scale reads -23.0 and -33.0 on all three,
        // within a tenth. At three sample rates: the weighting is the
        // same filter at each.
        for rate in [44_100.0, 48_000.0, 96_000.0] {
            for level in [-23.0, -33.0] {
                let loudness = fed(rate, &[(20.0, level)]);
                for (name, got) in [
                    ("momentary", loudness.momentary()),
                    ("short term", loudness.short_term()),
                    ("integrated", loudness.integrated()),
                ] {
                    assert!(
                        (got - level).abs() < 0.1,
                        "{rate} Hz, a tone at {level}: {name} read {got}"
                    );
                }
            }
        }
    }

    #[test]
    fn quiet_stretches_are_gated_out_of_the_integrated_figure() {
        // Tech 3341, cases 3 to 5. Quiet before and after a programme
        // at -23 does not pull its figure down, and a programme that
        // moves between -26 and -20 comes to -23.
        let cases: [(&str, &[(f32, f32)]); 3] = [
            ("case 3", &[(10.0, -36.0), (60.0, -23.0), (10.0, -36.0)]),
            (
                "case 4",
                &[
                    (10.0, -72.0),
                    (10.0, -36.0),
                    (60.0, -23.0),
                    (10.0, -36.0),
                    (10.0, -72.0),
                ],
            ),
            ("case 5", &[(20.0, -26.0), (20.1, -20.0), (20.0, -26.0)]),
        ];
        for (name, parts) in cases {
            let got = fed(48_000.0, parts).integrated();
            assert!((got + 23.0).abs() < 0.1, "{name}: integrated read {got}");
        }
    }

    #[test]
    fn the_range_is_how_far_the_loudness_moved() {
        // Tech 3342, cases 1 to 3: twenty seconds at one level and
        // twenty at another is a range of their difference, within one.
        for (low, high, want) in [
            (-30.0, -20.0, 10.0),
            (-20.0, -15.0, 5.0),
            (-40.0, -20.0, 20.0),
        ] {
            let got = fed(48_000.0, &[(20.0, high), (20.0, low)]).range();
            assert!(
                (got - want).abs() < 1.0,
                "{high} then {low}: a range of {got}"
            );
        }
        // One level throughout is no range at all.
        assert!(fed(48_000.0, &[(20.0, -23.0)]).range() < 0.2);
    }

    // Kept twice so no read wraps round, the history reads to the bit
    // as a ring read the long way round does.
    // Worked out when each step ends, the integrated figure and the
    // range are what a walk over the bins would give, read at any
    // sample, and a reset forgets them.
    #[test]
    fn the_integrated_figure_and_the_range_read_at_any_sample_are_those_worked_out_afresh() {
        let mut meter = Loudness::new(48_000.0);
        for i in 0..48_000 * 12 {
            // A tone that steps louder each second and quieter after six.
            let level = 0.02 * (1 + (i / 48_000) % 6) as f32;
            let x = level * (i as f32 * 0.0654).sin();
            meter.next(x, x * 0.5);
            if i % 97 == 0 {
                assert_eq!(
                    meter.integrated().to_bits(),
                    meter.integrated_now().to_bits()
                );
                assert_eq!(meter.range().to_bits(), meter.range_now().to_bits());
            }
        }
        assert!(meter.range() > 3.0);
        meter.reset();
        assert_eq!((meter.integrated(), meter.range()), (SILENT, 0.0));
    }

    #[test]
    fn the_true_peak_reads_the_same_to_the_bit_as_a_ring_read_the_long_way_round() {
        for rate in [44_100.0, 96_000.0, 192_000.0] {
            let mut meter = Loudness::new(rate);
            let fills = fills(points_at(rate));
            let mut ring = [[0.0f32; TAPS]; 2];
            let (mut newest, mut peak) = (0, 0.0f32);
            let mut seed = 99u32;
            for i in 0..20_000 {
                seed ^= seed << 13;
                seed ^= seed >> 17;
                seed ^= seed << 5;
                let x = seed as f32 / u32::MAX as f32 - 0.5;
                let y = (i as f32 * 0.37).sin() * 0.8;
                meter.next(x, y);
                newest = (newest + 1) % TAPS;
                for (side, v) in [x, y].into_iter().enumerate() {
                    ring[side][newest] = v;
                    for taps in &fills {
                        let filled: f32 = taps
                            .iter()
                            .enumerate()
                            .map(|(k, tap)| tap * ring[side][(newest + 1 + k) % TAPS])
                            .sum();
                        peak = peak.max(filled.abs());
                    }
                }
                assert_eq!(meter.peak, peak, "{rate}: sample {i}");
            }
        }
    }

    #[test]
    fn the_true_peak_is_found_between_the_samples() {
        // A tone at a quarter of the rate, an eighth of a turn off the
        // samples, never has a sample at its top: they all fall 3 dB
        // under it. The true peak finds the top (Tech 3341, case 15,
        // within +0.2 and -0.4).
        for rate in [44_100.0f32, 48_000.0] {
            let mut loudness = Loudness::new(rate);
            let mut highest = 0.0f32;
            for i in 0..(rate as usize) {
                // Four samples to a turn, so only where in the turn matters.
                let turn = std::f32::consts::TAU * ((i % 4) as f32 / 4.0 + 0.125);
                let x = 0.5 * turn.sin();
                highest = highest.max(x.abs());
                loudness.next(x, x);
            }
            let samples = 20.0 * highest.log10();
            let got = loudness.true_peak();
            assert!((samples + 9.03).abs() < 0.05, "the samples reach {samples}");
            assert!(
                (-6.4..=-5.8).contains(&got),
                "{rate} Hz: a tone at -6.0 read a true peak of {got}"
            );
        }
        // And a wave whose top is on a sample reads that sample.
        let mut loudness = Loudness::new(48_000.0);
        (0..4800).for_each(|i| {
            let x = if i == 2400 { 0.25 } else { 0.0 };
            loudness.next(x, 0.0);
        });
        assert!((loudness.true_peak() + 12.04).abs() < 0.05);
    }

    #[test]
    fn silence_is_silent_and_a_reset_forgets() {
        let mut loudness = Loudness::new(48_000.0);
        assert_eq!(loudness.integrated(), SILENT);
        (0..48_000).for_each(|_| loudness.next(0.0, 0.0));
        assert_eq!(loudness.momentary(), SILENT);
        assert_eq!(loudness.integrated(), SILENT);
        assert_eq!(loudness.true_peak(), SILENT);
        let mut loud = fed(48_000.0, &[(5.0, -10.0)]);
        assert!((loud.integrated() + 10.0).abs() < 0.1);
        loud.reset();
        assert_eq!(loud.integrated(), SILENT);
        assert_eq!(loud.range(), 0.0);
        assert_eq!(loud.true_peak(), SILENT);
    }

    #[test]
    fn one_side_alone_reads_three_under_both() {
        // The two sides' powers are added: a tone on one side alone is
        // half the power of the same on both, 3.01 under.
        let mut loudness = Loudness::new(48_000.0);
        for i in 0..48_000 * 5 {
            let x = 0.1 * (std::f32::consts::TAU * 1000.0 * i as f32 / 48_000.0).sin();
            loudness.next(x, 0.0);
        }
        assert!(
            (loudness.integrated() + 23.01).abs() < 0.1,
            "{}",
            loudness.integrated()
        );
    }

    #[test]
    fn deep_bass_counts_for_less_and_the_top_for_more() {
        // The weighting: against a 1 kHz tone at the same level, one
        // at 30 Hz reads well under and one at 8 kHz a little over.
        let read = |hz: f32| {
            let mut loudness = Loudness::new(48_000.0);
            for i in 0..48_000 * 3 {
                let x = 0.1 * (std::f32::consts::TAU * hz * i as f32 / 48_000.0).sin();
                loudness.next(x, x);
            }
            loudness.short_term()
        };
        let (bass, middle, top) = (read(30.0), read(1000.0), read(8000.0));
        assert!(bass < middle - 4.0, "30 Hz {bass}, 1 kHz {middle}");
        assert!(
            top > middle + 2.0 && top < middle + 4.5,
            "8 kHz {top}, 1 kHz {middle}"
        );
    }
}
