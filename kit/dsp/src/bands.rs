//! A mix set band by band (`docs/multiband.md`).
//!
//! A mix is the dry sound plus some of what was changed. So for a mix
//! by band the dry sound is never split: only the difference between
//! wet and dry is, and each band of it is weighed. Since the bands'
//! filters and their weights are all linear, the whole of that is one
//! filter on the difference, however many bands there are:
//!
//! ```text
//! out = dry + G(wet - dry),    G = sum of mix[b] * H[b]
//! ```
//!
//! The bands' filters add up to exactly one by construction, so:
//!
//! - every band at nought gives back the dry sound, sample for sample;
//! - every band at the same mix is the plain mix, and then nothing is
//!   filtered at all and it costs a multiply;
//! - no setting ever lifts the difference above what was set.
//!
//! `G` has no turn of phase, so what it passes of the difference adds
//! to the dry sound exactly as a plain mix would, and for that it is
//! late by `LATENCY_MS`: the dry sound is made to wait as long. A way
//! with no lateness was built and measured and is not here: a filter
//! with the same gain and its phase turned leaves the dry sound in
//! where the mix says it should be gone (`docs/multiband.md`).
//!
//! Everything is allocated in `new`. A change of border or mix is
//! worked out by `tend` and crossed to.

use crate::dot;

/// The most bands a mix can be cut into.
pub const MOST_BANDS: usize = 6;
/// How late the linear way is, and how long its filter reaches either
/// way: at this a border is 60 dB down within 60 Hz of where it is put.
pub const LATENCY_MS: f32 = 20.0;
/// No band is narrower than this: under it a band does not reach the
/// mix it was given (98.6% at 100 Hz, all of it by 170 Hz).
pub const NARROWEST_HZ: f32 = 100.0;
/// The lowest a border goes.
pub const LOWEST_HZ: f32 = 40.0;
/// How many signals one `Bands` filters: a left and a right, or a
/// middle and a side.
pub const LANES: usize = 2;

// The Kaiser window's shape for 80 dB.
const BETA: f64 = 7.857;
// The crossing from one filter to the next: this many steps, one
// every `STRIDE` samples.
const STEPS: usize = 64;
const STRIDE: usize = 32;
/// What a mix by band is set to.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BandMix {
    /// How many bands: one is the plain mix.
    pub count: usize,
    /// Where each band ends and the next begins, low to high, in Hz.
    /// Only the first `count - 1` are read.
    pub borders: [f32; MOST_BANDS - 1],
    /// Each band's mix, from 0 to 1. Only the first `count` are read.
    pub mixes: [f32; MOST_BANDS],
}

impl BandMix {
    /// One band at `mix`: the plain mix.
    pub fn plain(mix: f32) -> Self {
        Self {
            count: 1,
            borders: [0.0; MOST_BANDS - 1],
            mixes: [mix; MOST_BANDS],
        }
    }

    // The same with every band the same mix: nothing to filter.
    fn flat(&self) -> Option<f32> {
        let first = self.mixes[0];
        self.mixes[..self.count.clamp(1, MOST_BANDS)]
            .iter()
            .all(|m| *m == first)
            .then_some(first)
    }

    // Borders in order, no band narrower than it may be, none outside
    // what the rate can carry; mixes from nought to one.
    fn kept(mut self, rate: f32) -> Self {
        self.count = self.count.clamp(1, MOST_BANDS);
        let top = (rate * 0.45).min(20_000.0);
        let mut floor = LOWEST_HZ;
        for k in 0..self.count - 1 {
            let room = (self.count - 2 - k) as f32 * NARROWEST_HZ;
            let at = self.borders[k].clamp(floor, (top - room).max(floor));
            self.borders[k] = at;
            floor = at + NARROWEST_HZ;
        }
        self.mixes.iter_mut().for_each(|m| *m = m.clamp(0.0, 1.0));
        self
    }
}

// One signal's memory: the difference kept twice over, so the latest
// `taps` are side by side for the sum, and the dry sound to be made
// as late as the filter is.
struct Lane {
    diff: Vec<f32>,
    dry: Vec<f32>,
    at: usize,
}

pub struct Bands {
    rate: f32,
    // The filter's length, a count of eights, and the linear way's
    // lateness.
    taps: usize,
    half: usize,
    window: Vec<f64>,
    // The filter in use, newest sample's tap last, and the one being
    // crossed to.
    now: Vec<f32>,
    next: Vec<f32>,
    steps_left: usize,
    until_step: usize,
    // What `now` (or, while crossing, `next`) was made for, and what
    // was asked for last.
    made: BandMix,
    asked: BandMix,
    // The mix when nothing needs filtering.
    flat: Option<f32>,
    // Where a filter is worked out before it is crossed to.
    work: Vec<f64>,
    lanes: [Lane; LANES],
}

impl Bands {
    pub fn new(rate: f32) -> Self {
        let half = (LATENCY_MS * 0.001 * rate).round() as usize;
        let taps = (2 * half + 1).next_multiple_of(8);
        let window = (0..2 * half + 1)
            .map(|n| {
                let x = n as f64 / half as f64 - 1.0;
                bessel(BETA * (1.0 - x * x).max(0.0).sqrt()) / bessel(BETA)
            })
            .collect();
        let lane = || Lane {
            diff: vec![0.0; 2 * taps],
            dry: vec![0.0; taps],
            at: 0,
        };
        let plain = BandMix::plain(1.0);
        Self {
            rate,
            taps,
            half,
            window,
            now: vec![0.0; taps],
            next: vec![0.0; taps],
            steps_left: 0,
            until_step: 0,
            made: plain,
            asked: plain,
            flat: Some(1.0),
            work: vec![0.0; 2 * half + 1],
            lanes: [lane(), lane()],
        }
    }

    /// How late what comes out is, in samples, always: the plugin
    /// tells its host this and makes whatever else it has wait as long.
    pub fn delay(&self) -> usize {
        self.half
    }

    /// Forgets the sound, not the settings.
    pub fn reset(&mut self) {
        for lane in &mut self.lanes {
            lane.diff.fill(0.0);
            lane.dry.fill(0.0);
        }
    }

    /// Sets it at once, with nothing crossed: for `prepare`, and for a
    /// test that wants the filter and not the way to it.
    pub fn start(&mut self, to: BandMix) {
        let to = to.kept(self.rate);
        self.asked = to;
        self.design(to);
        self.take(to, false);
    }

    /// Once a block, with what is asked for: notices a change, works
    /// out the filter for it and begins the crossing. One change is
    /// crossed to before the next is looked at, so a border being
    /// dragged is followed about fifteen times a second. Never
    /// allocates.
    pub fn tend(&mut self, to: BandMix) {
        self.asked = to.kept(self.rate);
        if self.steps_left == 0 && self.asked != self.made {
            let to = self.asked;
            self.design(to);
            self.take(to, true);
        }
    }

    /// One frame of one signal: the dry sound and the wet, and what
    /// comes out, `delay()` samples late.
    #[inline]
    pub fn next(&mut self, lane: usize, dry: f32, wet: f32) -> f32 {
        if lane == 0 {
            self.cross();
        }
        let (taps, late) = (self.taps, self.half);
        let lane = &mut self.lanes[lane];
        let at = lane.at;
        let diff = wet - dry;
        lane.diff[at] = diff;
        lane.diff[at + taps] = diff;
        lane.dry[at] = dry;
        let then = (at + taps - late) % taps;
        let was = lane.dry[then];
        lane.at = (at + 1) % taps;
        match self.flat {
            // Nothing to filter: the plain mix, as late as the filter
            // would have been.
            Some(mix) => was + lane.diff[then] * mix,
            None => was + dot(&self.now, &lane.diff[at + 1..at + 1 + taps]),
        }
    }

    // Moves the filter in use a step toward the one being crossed to.
    #[inline]
    fn cross(&mut self) {
        if self.steps_left == 0 {
            return;
        }
        if self.until_step > 0 {
            self.until_step -= 1;
            return;
        }
        self.until_step = STRIDE - 1;
        let by = 1.0 / self.steps_left as f32;
        for (now, next) in self.now.iter_mut().zip(&self.next) {
            *now += (*next - *now) * by;
        }
        self.steps_left -= 1;
        if self.steps_left == 0 {
            self.flat = self.made.flat();
        }
    }

    // The filter for `to`, into `work`, oldest tap first: the top
    // band's mix at the middle, and for each border a low-pass weighed
    // by the step in mix across it. Nothing where every band is alike.
    fn design(&mut self, to: BandMix) {
        let (half, len) = (self.half, 2 * self.half + 1);
        self.work.fill(0.0);
        self.work[half] = to.mixes[to.count - 1] as f64;
        for k in 0..to.count - 1 {
            let step = (to.mixes[k] - to.mixes[k + 1]) as f64;
            if step == 0.0 {
                continue;
            }
            let turn = std::f64::consts::TAU * to.borders[k] as f64 / self.rate as f64;
            let window = &self.window;
            let tap = |n: usize| {
                let t = n as f64 - half as f64;
                let sinc = match n == half {
                    true => turn / std::f64::consts::PI,
                    false => (turn * t).sin() / (std::f64::consts::PI * t),
                };
                sinc * window[n]
            };
            // Scaled to pass the lowest note whole.
            let whole: f64 = (0..len).map(tap).sum();
            for n in 0..len {
                self.work[n] += step * tap(n) / whole;
            }
        }
    }

    // The filter that has been worked out becomes the one crossed to,
    // or with `cross` false the one in use at once.
    fn take(&mut self, to: BandMix, cross: bool) {
        // Leaving the plain mix, the filter in use is that mix alone.
        if let (true, Some(mix)) = (cross, self.flat) {
            self.now.fill(0.0);
            self.now[self.taps - 1 - self.half] = mix;
            self.flat = None;
        }
        self.next.fill(0.0);
        for n in 0..2 * self.half + 1 {
            // Tap `n` is for the sample `n` back: the newest is last.
            self.next[self.taps - 1 - n] = self.work[n] as f32;
        }
        self.made = to;
        if cross {
            self.steps_left = STEPS;
            self.until_step = 0;
        } else {
            self.now.copy_from_slice(&self.next);
            self.steps_left = 0;
            self.flat = to.flat();
        }
    }
}

// The modified Bessel function of the first kind, order nought, for
// the window.
fn bessel(x: f64) -> f64 {
    let mut term = 1.0;
    let mut sum = 1.0;
    for k in 1..40 {
        term *= (x / (2.0 * k as f64)).powi(2);
        sum += term;
    }
    sum
}

#[cfg(test)]
mod tests {
    use super::*;

    const RATE: f32 = 48_000.0;

    fn four(mixes: [f32; 4]) -> BandMix {
        BandMix {
            count: 4,
            borders: [120.0, 800.0, 5000.0, 0.0, 0.0],
            mixes: [mixes[0], mixes[1], mixes[2], mixes[3], 0.0, 0.0],
        }
    }

    fn tone(hz: f32, i: usize) -> f32 {
        (std::f32::consts::TAU * hz * i as f32 / RATE).sin()
    }

    // How loud a tone at `hz` comes out when the wet sound is silence:
    // one less the mix there.
    fn kept_at(bands: &mut Bands, hz: f32) -> f32 {
        bands.reset();
        let n = 24_000;
        (0..n).fold(0.0f32, |top, i| {
            let out = bands.next(0, tone(hz, i), 0.0);
            if i > n / 2 { top.max(out.abs()) } else { top }
        })
    }

    #[test]
    fn every_band_at_nought_is_the_dry_sound_to_the_sample() {
        let mut bands = Bands::new(RATE);
        bands.start(four([0.0; 4]));
        let late = bands.delay();
        assert_eq!(late, 960);
        let dry: Vec<f32> = (0..4000).map(|i| tone(310.0, i) * 0.7).collect();
        let out: Vec<f32> = dry.iter().map(|d| bands.next(0, *d, d * d - 0.3)).collect();
        assert_eq!(out[late..], dry[..dry.len() - late]);
    }

    #[test]
    fn every_band_alike_is_the_plain_mix() {
        let mut bands = Bands::new(RATE);
        bands.start(four([0.37; 4]));
        let late = bands.delay();
        let dry: Vec<f32> = (0..4000).map(|i| tone(310.0, i) * 0.7).collect();
        let wet: Vec<f32> = dry.iter().map(|d| (d * 3.0).tanh()).collect();
        for i in 0..dry.len() {
            let out = bands.next(0, dry[i], wet[i]);
            if i >= late {
                let want = dry[i - late] + (wet[i - late] - dry[i - late]) * 0.37;
                assert!((out - want).abs() < 1e-6, "{i}: {out} for {want}");
            }
        }
    }

    #[test]
    fn each_band_holds_the_mix_it_was_given() {
        let cases: [[f32; 4]; 3] = [
            [1.0, 0.0, 1.0, 0.0],
            [0.2, 1.0, 0.6, 0.0],
            [1.0, 0.5, 1.0, 1.0],
        ];
        for mixes in cases {
            let mut bands = Bands::new(RATE);
            bands.start(four(mixes));
            for (hz, mix) in [45.0, 400.0, 2500.0, 12_000.0].into_iter().zip(mixes) {
                // With the wet sound silent, what is left of the dry
                // is one less the mix: gone, where the mix is whole.
                let kept = kept_at(&mut bands, hz);
                assert!(
                    (kept - (1.0 - mix)).abs() < 0.002,
                    "{mixes:?}, {hz} Hz: {kept}"
                );
            }
        }
    }

    #[test]
    fn a_sound_the_plugin_did_not_change_comes_out_as_it_went_in() {
        // Wet and dry alike, bands as unlike as they can be: there is
        // no difference to filter, so no border can be heard.
        let mut bands = Bands::new(RATE);
        bands.start(four([1.0, 0.0, 1.0, 0.0]));
        let late = bands.delay();
        for hz in [60.0, 120.0, 800.0, 5000.0] {
            bands.reset();
            let out: Vec<f32> = (0..6000)
                .map(|i| bands.next(0, tone(hz, i), tone(hz, i)))
                .collect();
            let off = (late..6000).fold(0.0f32, |off, i| {
                off.max((out[i] - tone(hz, i - late)).abs())
            });
            assert_eq!(off, 0.0, "{hz} Hz");
        }
    }

    #[test]
    fn no_setting_lifts_what_was_changed_above_what_was_set() {
        // The whole of the filter's gain, by its taps: with every
        // band at one or under, what it passes is never much over one.
        let mut bands = Bands::new(RATE);
        bands.start(four([1.0, 0.0, 1.0, 0.0]));
        for hz in [30.0, 100.0, 125.0, 700.0, 850.0, 4800.0, 5300.0, 15_000.0] {
            // The wet sound alone: what comes out is the mix there.
            bands.reset();
            let top = (0..24_000).fold(0.0f32, |top, i| {
                let out = bands.next(0, 0.0, tone(hz, i));
                if i > 12_000 { top.max(out.abs()) } else { top }
            });
            assert!(top < 1.002, "{hz} Hz: {top}");
        }
    }

    #[test]
    fn a_change_is_crossed_to_with_no_jump() {
        let mut bands = Bands::new(RATE);
        bands.start(BandMix::plain(1.0));
        let to = four([1.0, 0.0, 1.0, 0.0]);
        // A steady tone in the band that is to be turned off, dry
        // silence: it must fade, with no jump on the way.
        let (mut last, mut jump, mut end) = (0.0f32, 0.0f32, 0.0f32);
        for block in 0..100 {
            bands.tend(to);
            for i in 0..64 {
                let out = bands.next(0, 0.0, tone(400.0, block * 64 + i));
                jump = jump.max((out - last).abs());
                last = out;
                if block >= 90 {
                    end = end.max(out.abs());
                }
            }
        }
        // A 400 Hz tone at full scale moves 0.052 a sample.
        assert!(jump < 0.06, "a jump of {jump}");
        assert!(end < 0.002, "still {end} of it");
        // And back to one band it is the plain mix again, filtering
        // nothing.
        for _ in 0..100 {
            bands.tend(BandMix::plain(1.0));
            (0..64).for_each(|_| {
                bands.next(0, 0.0, 0.5);
            });
        }
        assert_eq!(bands.flat, Some(1.0));
        assert_eq!(bands.next(0, 0.0, 0.5), 0.5);
    }

    #[test]
    fn borders_are_kept_in_order_and_no_band_too_narrow() {
        let wild = BandMix {
            count: 4,
            borders: [5000.0, 10.0, 30_000.0, 0.0, 0.0],
            mixes: [2.0, -1.0, 0.5, 0.5, 0.0, 0.0],
        }
        .kept(RATE);
        assert_eq!(wild.borders[..3], [5000.0, 5100.0, 20_000.0]);
        assert_eq!(wild.mixes[..4], [1.0, 0.0, 0.5, 0.5]);
        // Borders asked for past the top still leave each band its room.
        let high = BandMix {
            count: 3,
            borders: [30_000.0, 30_000.0, 0.0, 0.0, 0.0],
            mixes: [0.0; 6],
        }
        .kept(RATE);
        assert_eq!(high.borders[..2], [19_900.0, 20_000.0]);
    }

    #[test]
    fn the_two_lanes_keep_their_own_sound() {
        let mut bands = Bands::new(RATE);
        bands.start(four([1.0, 0.0, 1.0, 0.0]));
        let late = bands.delay();
        let out: Vec<(f32, f32)> = (0..3000)
            .map(|i| {
                (
                    bands.next(0, tone(400.0, i), tone(400.0, i)),
                    bands.next(1, 0.25, 0.25),
                )
            })
            .collect();
        // Wet and dry alike: the dry sound, whatever the bands.
        assert!((out[2999].0 - tone(400.0, 2999 - late)).abs() < 1e-6);
        assert_eq!(out[2999].1, 0.25);
    }

    // What it costs, for `docs/multiband.md`: run with
    // `cargo test --release -p kit-dsp bands::tests::cost -- --ignored --nocapture`.
    #[test]
    #[ignore]
    fn cost() {
        for rate in [48_000.0f32, 96_000.0, 192_000.0] {
            for (name, mix) in [
                ("one band", BandMix::plain(0.5)),
                ("four bands", four([1.0, 0.0, 1.0, 0.0])),
            ] {
                let mut bands = Bands::new(rate);
                bands.start(mix);
                let n = rate as usize;
                let began = std::time::Instant::now();
                let mut sum = 0.0f32;
                for i in 0..n {
                    let x = tone(400.0, i);
                    sum += bands.next(0, x, x * 0.5) + bands.next(1, -x, x * 0.25);
                }
                let took = began.elapsed().as_secs_f64();
                println!(
                    "{rate} Hz, {name}, two signals: {:.2}% of a core ({sum})",
                    took * 100.0
                );
            }
            let mut bands = Bands::new(rate);
            let began = std::time::Instant::now();
            (0..100).for_each(|i| bands.start(four([1.0, 0.0, i as f32 * 0.01, 0.0])));
            println!(
                "{rate} Hz, working a filter out: {:.0} us",
                began.elapsed().as_secs_f64() * 1e4
            );
        }
    }
}
