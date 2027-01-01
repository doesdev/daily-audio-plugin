//! Three bands, each with a gain that rides its own level
//! (`docs/limiter.md`, "The owner's ear on a limiter").
//!
//! The sound is cut where Kraftur cuts it on the owner's masters, at
//! 250 Hz and 3.5 kHz unless told otherwise, by the gentle shape he
//! heard: each border 3 dB down and 24 dB an octave past it, with no
//! turn of phase. The low band is a low-pass at the first border, the
//! middle the low-pass at the second less the first, and the top the
//! sound less the second, so the three sum to the sound to the sample.
//! Each band has a follower that reads its level, rising in
//! `attack_ms` and falling in `release_ms`, and a gain that brings it
//! back towards its mark by `how_far` of the way in decibels, a
//! compressor of ratio `1 / (1 - how_far)` with no knee and nothing
//! under its mark touched. Both sides take each band's one gain, so
//! the picture between them does not move.
//!
//! Hold gives each band back its place in the balance, slowly: each
//! band's power coming in and after its gain are followed over a few
//! seconds (`HOLD_S`), and the band is raised by `hold` of the
//! difference, in dB. Ridden, the band driven hardest sits lower in the
//! balance, which on the owner's mix the ear took as the top coming
//! forward; held all the way, each band sits where it came in, on the
//! whole, and the peaks it was ridden down for are left to what
//! follows. `lean` reads where each band sits against the whole now,
//! against where it sat coming in, for a picture. This is Vickers's
//! spectral balance compensation for multiband compressors (AES 129,
//! 2010), whose patent, US 8,634,578, lapsed for an unpaid fee on 21
//! January 2026, as its divisional US 9,673,770 did on 6 June 2025
//! (`docs/limiter.md`, "What is not taken, and why").
//!
//! What comes out is the sound late by the bands' filters, which are
//! `delay()` samples long either way, plus `1 - dry` of what the gains
//! changed: worked out as the change and not as three bands summed,
//! so with nothing over its mark the sound comes back to the sample.
//!
//! The filters are summed by the kit's mix by band (`Bands::shaped`):
//! the low-pass at the first border 20 ms either way, and the one at
//! the second, which is never under 1 kHz and whose shape falls away in
//! a fraction of that, 5 ms, then made to wait the rest.
//! A border moved while playing is worked out afresh and crossed to
//! over 20 ms: `tend` once a block carries that on. Everything is
//! allocated in `new`.

use crate::bands::Fft;
use crate::{Bands, Delay, Follower};

/// How many bands are ridden.
pub const RIDE_BANDS: usize = 3;

// The bands' filters reach this far either way: the low-pass at the
// first border all of it, and the one at the second, whose shape falls
// away sooner, a quarter, then made to wait the rest.
const LATENCY_MS: u32 = 20;
const SECOND_MS: u32 = 5;
// Past its border the shape falls as a filter of this order would,
// with no turn of phase: 6 dB an octave each.
const ORDER: i32 = 4;
// The filters are worked out on a transform this long, in seconds: long
// enough that what folds round it from the lowest border is gone.
const WORKED_OVER: f32 = 0.08;
// No border is lower; and the second is no lower than this, where its
// shorter filter still holds the shape.
const LOWEST_BORDER_HZ: f32 = 40.0;
const LOWEST_SECOND_HZ: f32 = 1000.0;
/// Over how long a band's place in the balance is read, for Hold and
/// the lean, in seconds.
pub const HOLD_S: f32 = 3.0;
// How many steps of working out a moved border are done in one go: a
// step is one point of the shape, one step of the transform or one
// tap, about as much work as the kit's band filters cut in one go.
const WORK_PART: usize = 4096;
// Hold gives a band back no more than this, as a gain.
const MOST_GIVEN: f32 = 4.0;
// The filters are left whole for this share of their reach and eased
// to nothing over the rest: a window that tapers from the middle
// smears the border by tens of hertz, and the shape falls away fast
// enough that only its far end needs it. At 120 Hz the shape is then
// within 0.05 dB wherever a band holds a tenth of the sound.
const WHOLE: f64 = 0.8;

/// How the bands are ridden.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RideShape {
    /// Where the low band meets the middle, and the middle the top.
    pub borders: [f32; 2],
    /// The level over which each band's gain rides it down: 1 is
    /// full scale.
    pub marks: [f32; RIDE_BANDS],
    /// How soon a band's gain follows it down, and up.
    pub attack_ms: f32,
    pub release_ms: f32,
    /// How many times as long each band takes over both as is said
    /// there: 1 as long.
    pub paces: [f32; RIDE_BANDS],
    /// How far the bands keep together: 0 each goes down by its own,
    /// 1 all go down with the one that goes furthest, so that no
    /// moment changes its tone. Over a while the balance can still move:
    /// a hat that falls with the kick goes down with it, and what sounds
    /// between the kicks does not.
    pub together: f32,
    /// How far a band over its mark is brought back towards it: 0 not
    /// at all, 1 all the way, 0.75 three quarters of the way in dB.
    pub how_far: f32,
    /// How much of the sound goes round the bands untouched.
    pub dry: f32,
    /// How much of its place in the balance each band is given back,
    /// over a few seconds: 0 none, so the bands ridden hardest sit
    /// lower, 1 all of it.
    pub hold: f32,
}

impl Default for RideShape {
    fn default() -> Self {
        Self {
            borders: [250.0, 3500.0],
            marks: [1.0; RIDE_BANDS],
            attack_ms: 0.3,
            release_ms: 120.0,
            paces: [1.0; RIDE_BANDS],
            together: 0.0,
            how_far: 0.75,
            dry: 0.15,
            hold: 0.0,
        }
    }
}

#[derive(Clone)]
pub struct BandRide {
    rate: f32,
    shape: RideShape,
    // The low-passes at the two borders, each on both sides.
    lows: [Bands; 2],
    // The borders they were made for; a moved border being worked out,
    // a part each block; and which was last, so that two moving at
    // once take turns.
    made: [f32; 2],
    working: Option<Working>,
    last_worked: usize,
    // Where a low-pass is worked out, by transform.
    fft: Fft,
    re: Vec<f64>,
    im: Vec<f64>,
    windows: [Vec<f64>; 2],
    // The second low-pass on each side, made to wait as long as the first.
    catch_up: [Delay; 2],
    followers: [Follower; RIDE_BANDS],
    gains: [f32; RIDE_BANDS],
    // Each band's power over the last few seconds, both sides: as it
    // came in, after its gain, and after what Hold gave it; and how
    // fast they follow.
    heard: [f64; RIDE_BANDS],
    ridden: [f64; RIDE_BANDS],
    given: [f64; RIDE_BANDS],
    slow: f64,
    // Each band's highest coming in and going on, and each band as it
    // went on in the last frame.
    peaks: [[f32; 2]; RIDE_BANDS],
    last_bands: [[f32; 2]; RIDE_BANDS],
    #[cfg(test)]
    last: [f32; RIDE_BANDS],
    // The steps of working out a border the last go took.
    #[cfg(test)]
    steps: usize,
}

// What `parted` gives: the sound late, what is under each border, and
// the bands.
type Parted = ([f32; 2], [[f32; 2]; 2], [[f32; 2]; RIDE_BANDS]);

// A moved border being worked out: which low-pass, for what border,
// and how many steps are done, counting the shape's points, then the
// transform's steps, then making it pass a steady level whole, then
// handing it over.
#[derive(Clone, Copy)]
struct Working {
    which: usize,
    hz: f32,
    at: usize,
}

// Where the powers start: alike, so nothing is given or leant before
// there is sound.
const QUIET_POWER: f64 = 1e-30;

impl BandRide {
    /// Allocates.
    pub fn new(rate: f32, shape: &RideShape) -> Self {
        let size = ((WORKED_OVER * rate) as usize).next_power_of_two();
        let half = |ms: u32| (ms as f32 * 0.001 * rate).round() as usize;
        let window = |half: usize| -> Vec<f64> {
            (0..=half)
                .map(|n| {
                    let x = n as f64 / half as f64;
                    match x < WHOLE {
                        true => 1.0,
                        false => {
                            0.5 + 0.5 * (std::f64::consts::PI * (x - WHOLE) / (1.0 - WHOLE)).cos()
                        }
                    }
                })
                .collect()
        };
        let mut ride = Self {
            rate,
            shape: *shape,
            lows: [
                Bands::shaped(rate, LATENCY_MS, |n| (n == 0) as u8 as f64),
                Bands::shaped(rate, SECOND_MS, |n| (n == 0) as u8 as f64),
            ],
            made: [0.0; 2],
            working: None,
            last_worked: 1,
            fft: Fft::new(size),
            re: vec![0.0; size],
            im: vec![0.0; size],
            windows: [window(half(LATENCY_MS)), window(half(SECOND_MS))],
            catch_up: std::array::from_fn(|_| Delay::new(half(LATENCY_MS) - half(SECOND_MS) + 1)),
            followers: shape
                .paces
                .map(|pace| Follower::new(shape.attack_ms * pace, shape.release_ms * pace, rate)),
            gains: [1.0; RIDE_BANDS],
            heard: [QUIET_POWER; RIDE_BANDS],
            ridden: [QUIET_POWER; RIDE_BANDS],
            given: [QUIET_POWER; RIDE_BANDS],
            slow: (-1.0 / (HOLD_S as f64 * rate as f64)).exp(),
            peaks: [[0.0; 2]; RIDE_BANDS],
            last_bands: [[0.0; 2]; RIDE_BANDS],
            #[cfg(test)]
            last: [0.0; RIDE_BANDS],
            #[cfg(test)]
            steps: 0,
        };
        for (which, ms) in [LATENCY_MS, SECOND_MS].into_iter().enumerate() {
            let border = ride.border(which);
            ride.work_out(border, which);
            let (re, window) = (&ride.re, &ride.windows[which]);
            ride.lows[which] = Bands::shaped(rate, ms, |n| re[n] * window[n]);
            ride.made[which] = border;
        }
        ride
    }

    /// Takes a new shape. Speeds, marks and how far at once; a border
    /// moved is worked out and crossed to over the next blocks
    /// (`tend`).
    pub fn set(&mut self, shape: &RideShape) {
        let times = |of: &RideShape| {
            of.paces
                .map(|pace| [of.attack_ms * pace, of.release_ms * pace])
        };
        let were = times(&self.shape);
        for (n, [attack, release]) in times(shape).into_iter().enumerate() {
            if were[n] != [attack, release] {
                self.followers[n].retune(attack, release, self.rate);
            }
        }
        self.shape = *shape;
    }

    /// Once a block: carries on the crossing to a moved border.
    pub fn tend(&mut self) {
        self.lows.iter_mut().for_each(Bands::shape_on);
        self.tend_borders();
    }

    /// How late what comes out is, in samples, always.
    pub fn delay(&self) -> usize {
        self.lows[0].delay()
    }

    /// Forgets the sound, not the settings.
    pub fn reset(&mut self) {
        self.lows.iter_mut().for_each(Bands::reset);
        self.catch_up.iter_mut().for_each(Delay::reset);
        self.followers.iter_mut().for_each(Follower::reset);
        self.gains = [1.0; RIDE_BANDS];
        self.heard = [QUIET_POWER; RIDE_BANDS];
        self.ridden = [QUIET_POWER; RIDE_BANDS];
        self.given = [QUIET_POWER; RIDE_BANDS];
        self.peaks = [[0.0; 2]; RIDE_BANDS];
        self.last_bands = [[0.0; 2]; RIDE_BANDS];
    }

    /// The gain on each band, low first: 1 is none.
    pub fn gain(&self, band: usize) -> f32 {
        self.gains[band]
    }

    /// Where each band sits in the balance now against where it sat
    /// coming in, over the last few seconds, in dB: below nought it is
    /// lower against the whole than it was.
    pub fn lean(&self, band: usize) -> f32 {
        let all_heard: f64 = self.heard.iter().sum();
        let all_given: f64 = self.given.iter().sum();
        let own = self.given[band] / self.heard[band];
        (10.0 * (own / (all_given / all_heard)).log10()) as f32
    }

    /// Each band's highest, coming in and going on, both sides, since
    /// this was last asked.
    pub fn band_peaks(&mut self) -> [[f32; 2]; RIDE_BANDS] {
        std::mem::replace(&mut self.peaks, [[0.0; 2]; RIDE_BANDS])
    }

    /// Each band as it went on in the last frame, left and right, before
    /// any share goes round it dry: for hearing one band alone.
    pub fn bands(&self) -> [[f32; 2]; RIDE_BANDS] {
        self.last_bands
    }

    /// The bands alone: one sample of each side in, and out comes the
    /// sound late and each band of it, `delay()` samples late, with
    /// nothing followed and no gain worked out. For a plugin that only
    /// wants the sound parted, which is what `next` gives it at a
    /// `how_far`, a `hold` and a `dry` of nought, to the bit.
    #[inline]
    pub fn part(&mut self, left: f32, right: f32) -> ([f32; 2], [[f32; 2]; RIDE_BANDS]) {
        let (late, _, bands) = self.parted(left, right);
        (late, bands)
    }

    // The sound late, what is under each border, and the bands.
    #[inline]
    fn parted(&mut self, left: f32, right: f32) -> Parted {
        let [first, second] = &mut self.lows;
        // Each side late, and its low-passes at the two borders.
        let late = [first.wait(0, left), first.wait(1, right)];
        let under_first = [first.next(0, 0.0, left), first.next(1, 0.0, right)];
        // The second low-pass is shorter, so it waits to be as late.
        let extra = (first.delay() - second.delay()) as f32 + 1.0;
        let mut under_second = [0.0f32; 2];
        for (side, x) in [left, right].into_iter().enumerate() {
            self.catch_up[side].write(second.next(side, 0.0, x));
            under_second[side] = self.catch_up[side].read(extra);
        }
        let bands = [
            under_first,
            [0, 1].map(|s| under_second[s] - under_first[s]),
            [0, 1].map(|s| late[s] - under_second[s]),
        ];
        (late, [under_first, under_second], bands)
    }

    /// One sample of each side in, and one of each out, `delay()`
    /// samples late.
    #[inline]
    pub fn next(&mut self, left: f32, right: f32) -> (f32, f32) {
        let (late, [under_first, under_second], bands) = self.parted(left, right);
        let shape = &self.shape;
        #[cfg(test)]
        {
            self.last = bands.map(|[l, _]| l);
        }
        let mut gains = [1.0f32; RIDE_BANDS];
        for (band, gain) in gains.iter_mut().enumerate() {
            let [l, r] = bands[band];
            let level = self.followers[band].next(l.abs().max(r.abs()));
            let mark = shape.marks[band];
            if level > mark {
                *gain = (mark / level).powf(shape.how_far);
            }
        }
        // Each goes this much of the way, in dB, to the one furthest down.
        let furthest = gains.iter().fold(1.0f32, |m, g| m.min(*g));
        if shape.together > 0.0 && furthest < 1.0 {
            for gain in &mut gains {
                *gain *= (furthest / *gain).powf(shape.together);
            }
        }
        for (band, gain) in gains.iter_mut().enumerate() {
            let [l, r] = bands[band];
            // Its power coming in and after the gain, and what Hold
            // gives it back: worked out so that a gain of one is given
            // nothing, to the bit.
            let power = l as f64 * l as f64 + r as f64 * r as f64;
            let (slow, fast) = (self.slow, 1.0 - self.slow);
            let ridden = (*gain * *gain) as f64 * power;
            self.heard[band] = slow * self.heard[band] + fast * power;
            self.ridden[band] = slow * self.ridden[band] + fast * ridden;
            if shape.hold > 0.0 {
                let given = (self.heard[band] / self.ridden[band]) as f32;
                *gain *= given.powf(0.5 * shape.hold).min(MOST_GIVEN);
            }
            let went = [*gain * l, *gain * r];
            self.given[band] = slow * self.given[band]
                + fast * (went[0] as f64 * went[0] as f64 + went[1] as f64 * went[1] as f64);
            let peaks = &mut self.peaks[band];
            peaks[0] = peaks[0].max(l.abs()).max(r.abs());
            peaks[1] = peaks[1].max(went[0].abs()).max(went[1].abs());
            self.last_bands[band] = went;
        }
        self.gains = gains;
        // The change, worked out so that gains of one change nothing:
        // the top's gain on all of it, the middle's less the top's on
        // what is under the second border, and the low's less the
        // middle's on what is under the first.
        let wet = 1.0 - shape.dry;
        let [low, middle, top] = gains;
        let out = |s: usize| {
            late[s]
                + wet
                    * ((top - 1.0) * late[s]
                        + (middle - top) * under_second[s]
                        + (low - middle) * under_first[s])
        };
        (out(0), out(1))
    }

    // A border as the shape has it, kept above the lowest and under
    // the top of the rate. At a rate too low for the lowest, the top
    // wins: there is nothing over it to keep apart.
    fn border(&self, which: usize) -> f32 {
        let lowest = [LOWEST_BORDER_HZ, LOWEST_SECOND_HZ][which];
        self.shape.borders[which].max(lowest).min(0.45 * self.rate)
    }

    // Works on a low-pass whose border has moved, a part at a time so
    // that no one block pays for the whole transform, and hands it
    // over once the one before has been crossed to.
    fn tend_borders(&mut self) {
        #[cfg(test)]
        {
            self.steps = 0;
        }
        // A border moved back to where it was needs nothing.
        if let Some(w) = self.working
            && self.border(w.which) == self.made[w.which]
        {
            self.working = None;
        }
        if self.working.is_none() {
            let first = self.last_worked ^ 1;
            let moved = [first, first ^ 1]
                .into_iter()
                .find(|&which| self.border(which) != self.made[which]);
            let Some(which) = moved else {
                return;
            };
            let hz = self.border(which);
            self.working = Some(Working { which, hz, at: 0 });
            self.last_worked = which;
        }
        let Some(mut w) = self.working else {
            return;
        };
        let (points, steps) = (self.re.len() / 2 + 1, self.fft.steps());
        let done = if w.at < points {
            let to = (w.at + WORK_PART).min(points);
            self.respond(w.hz, w.at, to);
            to - w.at
        } else if w.at < points + steps {
            let (from, to) = (w.at - points, (w.at - points + WORK_PART).min(steps));
            self.fft.part(&mut self.re, &mut self.im, true, from, to);
            to - from
        } else if w.at == points + steps {
            self.make_whole(w.which);
            1
        } else {
            let (re, window) = (&self.re, &self.windows[w.which]);
            if self.lows[w.which].reshape(|n| re[n] * window[n]) {
                self.made[w.which] = w.hz;
                self.working = None;
            }
            #[cfg(test)]
            {
                self.steps = window.len();
            }
            return;
        };
        #[cfg(test)]
        {
            self.steps = match w.at == points + steps {
                true => self.windows[w.which].len(),
                false => done,
            };
        }
        w.at += done;
        self.working = Some(w);
    }

    // The low-pass at `hz`, its taps from the middle out at the start
    // of `re`: the gentle shape with no turn of phase, back from the
    // transform, made to pass a steady level whole once windowed. All
    // at once, for before the sound starts.
    fn work_out(&mut self, hz: f32, which: usize) {
        self.respond(hz, 0, self.re.len() / 2 + 1);
        self.fft.run(&mut self.re, &mut self.im, true);
        self.make_whole(which);
    }

    // Points `from` to `to` of the gentle shape at `hz`, from the
    // bottom to the middle of the transform, mirrored above it.
    fn respond(&mut self, hz: f32, from: usize, to: usize) {
        let size = self.re.len();
        let step = self.rate as f64 / size as f64;
        for k in from..to {
            let gain = 1.0 / (1.0 + (k as f64 * step / hz as f64).powi(2 * ORDER)).sqrt();
            self.re[k] = gain;
            self.im[k] = 0.0;
            if k > 0 && k < size / 2 {
                self.re[size - k] = gain;
                self.im[size - k] = 0.0;
            }
        }
    }

    // The taps back from the transform, made to pass a steady level
    // whole once windowed.
    fn make_whole(&mut self, which: usize) {
        let window = &self.windows[which];
        let half = window.len() - 1;
        let whole: f64 = (0..=half)
            .map(|n| self.re[n] * window[n] * if n == 0 { 1.0 } else { 2.0 })
            .sum();
        self.re[..=half].iter_mut().for_each(|tap| *tap /= whole);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::f64::consts::TAU;

    const RATE: f32 = 48_000.0;

    fn tone(hz: f64, level: f64, n: usize) -> Vec<f32> {
        (0..n)
            .map(|i| (level * (TAU * hz * i as f64 / RATE as f64).sin()) as f32)
            .collect()
    }

    fn sum(a: &[f32], b: &[f32]) -> Vec<f32> {
        a.iter().zip(b).map(|(x, y)| x + y).collect()
    }

    // How strong the tone at `hz` is in `x` from `from` to `to`, by its
    // own sine and cosine over whole turns.
    fn level_of(x: &[f32], hz: f64, from: usize, to: usize) -> f64 {
        let turn = RATE as f64 / hz;
        let n = (((to - from) as f64 / turn).floor() * turn) as usize;
        let (mut s, mut c) = (0.0, 0.0);
        for (i, v) in x[from..from + n].iter().enumerate() {
            let a = TAU * hz * (from + i) as f64 / RATE as f64;
            s += *v as f64 * a.sin();
            c += *v as f64 * a.cos();
        }
        2.0 * (s * s + c * c).sqrt() / n as f64
    }

    fn db(x: f64) -> f64 {
        20.0 * x.log10()
    }

    fn untouched() -> RideShape {
        RideShape {
            marks: [100.0; RIDE_BANDS],
            ..RideShape::default()
        }
    }

    // What comes out for `x` on both sides, `delay()` samples late
    // taken off, with `each` called before every sample.
    fn through_with(
        ride: &mut BandRide,
        x: &[f32],
        right: f32,
        mut each: impl FnMut(&mut BandRide, usize),
    ) -> Vec<(f32, f32)> {
        let late = ride.delay();
        (0..x.len() + late)
            .map(|i| {
                each(ride, i);
                if i % 64 == 0 {
                    ride.tend();
                }
                let v = x.get(i).copied().unwrap_or(0.0);
                ride.next(v, right * v)
            })
            .skip(late)
            .collect()
    }

    fn through(ride: &mut BandRide, x: &[f32]) -> Vec<f32> {
        through_with(ride, x, 1.0, |_, _| {})
            .into_iter()
            .map(|(l, _)| l)
            .collect()
    }

    #[test]
    fn parted_alone_the_bands_are_what_they_are_with_nothing_ridden() {
        let mut shape = RideShape {
            how_far: 0.0,
            dry: 0.0,
            ..RideShape::default()
        };
        let (mut rides, mut parts) = (
            BandRide::new(48_000.0, &shape),
            BandRide::new(48_000.0, &shape),
        );
        for i in 0..48_000usize {
            if i % 64 == 0 {
                // A border on the move, as a hand on it does.
                shape.borders[0] = 250.0 + (i / 8000) as f32 * 40.0;
                for ride in [&mut rides, &mut parts] {
                    ride.set(&shape);
                    ride.tend();
                }
            }
            // Over full scale as well, where a gain would be worked out.
            let x = [0.031f32, 0.47].map(|w| 1.6 * (i as f32 * w).sin());
            let whole = rides.next(x[0], x[1]);
            let (late, bands) = parts.part(x[0], x[1]);
            assert_eq!(late, [whole.0, whole.1], "the whole at {i}");
            assert_eq!(bands, rides.bands(), "the bands at {i}");
        }
    }

    #[test]
    fn with_nothing_over_its_mark_the_bands_give_back_the_sound_late_to_the_sample() {
        for (dry, hold) in [(0.0, 0.0), (0.15, 0.0), (1.0, 0.0), (0.15, 1.0)] {
            let shape = RideShape {
                dry,
                hold,
                ..untouched()
            };
            let mut ride = BandRide::new(RATE, &shape);
            let x = sum(
                &sum(&tone(55.0, 0.4, 9600), &tone(1000.0, 0.3, 9600)),
                &tone(9000.0, 0.2, 9600),
            );
            let out = through(&mut ride, &x);
            assert_eq!(out, x, "dry {dry}, hold {hold}");
            assert!(ride.delay() > 0);
        }
    }

    #[test]
    fn the_delay_it_tells_is_the_delay_it_has() {
        for rate in [44_100.0, 48_000.0, 96_000.0] {
            let mut ride = BandRide::new(rate, &untouched());
            let late = ride.delay();
            let mut x = vec![0.0f32; 3 * late + 100];
            x[50] = 0.5;
            let out: Vec<f32> = x.iter().map(|&v| ride.next(v, v).0).collect();
            assert_eq!(out[50 + late], 0.5, "{rate} Hz");
            assert_eq!(late, (0.02 * rate).round() as usize);
        }
    }

    #[test]
    fn each_band_holds_what_its_borders_say() {
        // A band's share of a tone is the gentle shape the owner heard
        // (24 dB an octave past its border, 3 dB down at it), within
        // 0.05 dB wherever the band holds more than a tenth of it.
        let low = |hz: f64, border: f64| 1.0 / (1.0 + (hz / border).powi(8)).sqrt();
        for borders in [[250.0, 3500.0], [120.0, 1000.0], [400.0, 8000.0]] {
            let shape = RideShape {
                borders,
                ..untouched()
            };
            for hz in [
                40.0, 100.0, 200.0, 250.0, 300.0, 600.0, 1000.0, 2500.0, 3500.0, 5000.0, 12_000.0,
            ] {
                let mut ride = BandRide::new(RATE, &shape);
                let late = ride.delay();
                let x = tone(hz, 0.5, 4 * 4800);
                let mut bands = vec![Vec::new(); RIDE_BANDS];
                for i in 0..x.len() + late {
                    ride.next(x.get(i).copied().unwrap_or(0.0), 0.0);
                    if i >= late {
                        bands.iter_mut().zip(ride.last).for_each(|(b, v)| b.push(v));
                    }
                }
                let (b0, b1) = (borders[0] as f64, borders[1] as f64);
                let want = [low(hz, b0), low(hz, b1) - low(hz, b0), 1.0 - low(hz, b1)];
                for (band, want) in want.into_iter().enumerate() {
                    let got = level_of(&bands[band], hz, 4800, x.len() - late) / 0.5;
                    if want > 0.1 {
                        assert!(
                            (db(got) - db(want)).abs() < 0.05,
                            "{borders:?}, {hz} Hz, band {band}: {:.3} dB for {:.3}",
                            db(got),
                            db(want)
                        );
                    } else {
                        assert!(
                            (got - want).abs() < 0.005,
                            "{borders:?}, {hz} Hz, band {band}: {got} for {want}"
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn a_band_over_its_mark_is_brought_back_by_its_share_and_the_others_are_left_alone() {
        // 12 dB over the low band's mark, three quarters of the way
        // back is 9 dB; the follower's ripple on a slow wave takes a
        // little of that back.
        let shape = RideShape {
            marks: [0.5, 0.5, 0.5],
            dry: 0.0,
            ..RideShape::default()
        };
        let mut ride = BandRide::new(RATE, &shape);
        let x = sum(&tone(60.0, 2.0, 48_000), &tone(1000.0, 0.3, 48_000));
        let out = through(&mut ride, &x);
        let to = x.len() - ride.delay();
        let low = db(level_of(&out, 60.0, 24_000, to) / 2.0);
        let mid = db(level_of(&out, 1000.0, 24_000, to) / 0.3);
        assert!((-9.0..-8.4).contains(&low), "the low band: {low:.2} dB");
        assert!(mid.abs() < 0.05, "the middle: {mid:.3} dB");
        assert!(ride.gain(0) < 0.4 && ride.gain(1) == 1.0 && ride.gain(2) == 1.0);
    }

    #[test]
    fn a_band_falls_within_its_attack_and_comes_back_within_its_release() {
        let shape = RideShape {
            marks: [0.5, 0.5, 0.5],
            ..RideShape::default()
        };
        let mut ride = BandRide::new(RATE, &shape);
        let ms = |t: f64| (t * 0.001 * RATE as f64) as usize;
        // In the top band, whose border is high enough that its own
        // filter rises in a fraction of the attack, at a pitch whose
        // samples land on its peaks.
        let x: Vec<f32> = tone(12_000.0, 1.0, ms(600.0))
            .into_iter()
            .enumerate()
            .map(|(i, v)| match i {
                i if (ms(100.0)..ms(300.0)).contains(&i) => 2.0 * v,
                _ => 0.1 * v,
            })
            .collect();
        let mut gains = Vec::new();
        through_with(&mut ride, &x, 1.0, |ride, _| gains.push(ride.gain(2)));
        let late = ride.delay();
        let at = |t: f64| gains[ms(t) + late];
        assert_eq!(at(99.0), 1.0);
        // Down within 2 ms to near its whole depth, 4:1 on 12 dB over.
        let steady = at(290.0);
        assert!(
            (db(steady as f64) + 9.0).abs() < 0.3,
            "steady {}",
            db(steady as f64)
        );
        assert!(
            db((at(102.0) / steady) as f64) < 0.3,
            "at 2 ms {}",
            db((at(102.0) / steady) as f64)
        );
        // Back over 120 ms: from 2 to its mark of 0.5 is 166 ms.
        assert!(at(300.0 + 150.0) < 1.0, "at 150 ms {}", at(450.0));
        assert_eq!(at(300.0 + 185.0), 1.0, "at 185 ms");
    }

    #[test]
    fn a_band_has_a_pace_of_its_own_and_the_others_keep_theirs() {
        // All three driven 12 dB over, and let go after 300 ms.
        let ms = |t: f64| (t * 0.001 * RATE as f64) as usize;
        let all = [100.0, 1_000.0, 12_000.0]
            .map(|hz| tone(hz, 1.0, ms(900.0)))
            .into_iter()
            .reduce(|a, b| sum(&a, &b))
            .unwrap();
        let x: Vec<f32> = all
            .iter()
            .enumerate()
            .map(|(i, v)| if i < ms(300.0) { 2.0 * v } else { 0.1 * v })
            .collect();
        // How long after it is let go each band takes to come back.
        let back = |paces: [f32; RIDE_BANDS]| {
            let shape = RideShape {
                marks: [0.5; RIDE_BANDS],
                paces,
                ..RideShape::default()
            };
            let mut ride = BandRide::new(RATE, &shape);
            let mut gains = Vec::new();
            through_with(&mut ride, &x, 1.0, |ride, _| {
                gains.push([0, 1, 2].map(|b| ride.gain(b)))
            });
            let from = ms(300.0) + ride.delay();
            [0, 1, 2].map(|band| {
                let at = gains[from..].iter().position(|g| g[band] == 1.0);
                at.expect("it comes back") as f64 * 1000.0 / RATE as f64
            })
        };
        let (alike, apart) = (back([1.0; RIDE_BANDS]), back([3.0, 1.0, 0.5]));
        let ratios = [0, 1, 2].map(|b| apart[b] / alike[b]);
        for (got, want) in ratios.into_iter().zip([3.0, 1.0, 0.5]) {
            assert!((got / want - 1.0).abs() < 0.12, "{ratios:?}");
        }
        assert_eq!(apart[1], alike[1], "the middle is as it was");
    }

    #[test]
    fn kept_together_the_bands_go_down_with_the_one_furthest_down() {
        // The low one 12 dB over its mark, and the others under theirs.
        let x = sum(
            &sum(&tone(100.0, 2.0, 48_000), &tone(1_000.0, 0.2, 48_000)),
            &tone(12_000.0, 0.2, 48_000),
        );
        let gains = |together: f32| {
            let shape = RideShape {
                marks: [0.5; RIDE_BANDS],
                together,
                ..RideShape::default()
            };
            let mut ride = BandRide::new(RATE, &shape);
            through_with(&mut ride, &x, 1.0, |_, _| {});
            // Still sounding: the last of it is the delay's own silence.
            let mut last = [0.0; RIDE_BANDS];
            through_with(&mut ride, &x, 1.0, |ride, i| {
                if i == 40_000 {
                    last = [0, 1, 2].map(|b| db(ride.gain(b) as f64));
                }
            });
            last
        };
        for (together, share) in [(0.0, 0.0), (0.5, 0.5), (1.0, 1.0)] {
            let [low, middle, top] = gains(together);
            assert!((low + 9.0).abs() < 0.4, "the low band's own: {low}");
            for other in [middle, top] {
                assert!(
                    (other - share * low).abs() < 0.05,
                    "{together}: {other} of {low}"
                );
            }
        }
    }

    #[test]
    fn both_sides_are_ridden_by_one_gain_so_the_picture_does_not_move() {
        let shape = RideShape {
            marks: [0.3, 0.3, 0.3],
            ..RideShape::default()
        };
        let mut ride = BandRide::new(RATE, &shape);
        let x = sum(&tone(80.0, 1.0, 24_000), &tone(2000.0, 0.8, 24_000));
        let out = through_with(&mut ride, &x, 0.25, |_, _| {});
        for (i, (l, r)) in out.iter().enumerate() {
            assert!((r - 0.25 * l).abs() <= 2e-6, "at {i}: {l} {r}");
        }
    }

    #[test]
    fn a_border_moved_while_playing_is_crossed_to_without_a_click() {
        // A tone that the move takes from the middle band into the low
        // one, which is ridden harder.
        let mut shape = RideShape {
            marks: [0.25, 1.0, 1.0],
            ..RideShape::default()
        };
        let mut ride = BandRide::new(RATE, &shape);
        let x = tone(320.0, 0.9, 48_000);
        let out = through_with(&mut ride, &x, 1.0, |ride, i| {
            if i == 24_000 {
                shape.borders[0] = 500.0;
                ride.set(&shape);
            }
        });
        let step = |range: std::ops::Range<usize>| {
            range
                .map(|i| (out[i + 1].0 - out[i].0).abs())
                .fold(0.0f32, f32::max)
        };
        let before = step(12_000..23_000);
        let across = step(23_000..30_000);
        assert!(across <= 1.05 * before, "{across} against {before}");
        // And it did move: the tone is ridden down after.
        let left: Vec<f32> = out.iter().map(|o| o.0).collect();
        assert!(level_of(&left, 320.0, 40_000, x.len() - ride.delay()) < 0.6);
    }

    #[test]
    fn a_moved_border_is_worked_out_a_part_at_a_time_so_no_block_pays_for_all_of_it() {
        // Nothing over its mark, so each band is what its filters make.
        let before = RideShape {
            marks: [8.0; 3],
            ..RideShape::default()
        };
        let after = RideShape {
            borders: [500.0, 3500.0],
            ..before
        };
        let mut moved = BandRide::new(RATE, &before);
        let mut fresh = BandRide::new(RATE, &after);
        moved.set(&after);
        let x = sum(&tone(320.0, 0.6, 48_000), &tone(2000.0, 0.3, 48_000));
        let (mut most, mut gone) = (moved.steps, 0);
        for (i, v) in x.iter().enumerate() {
            if i % 16 == 0 {
                moved.tend();
                fresh.tend();
                most = most.max(moved.steps);
                gone += (moved.steps > 0) as usize;
            }
            moved.next(*v, 0.5 * v);
            fresh.next(*v, 0.5 * v);
            // Long after, the border has arrived, and the bands are
            // those of one made with it from the start, to the bit.
            if i >= 40_000 {
                assert_eq!(moved.bands(), fresh.bands(), "at {i}");
            }
        }
        assert!(most <= WORK_PART, "one go took {most} steps");
        assert!(gone > 2, "the work was done in {gone} goes");
        assert_eq!(moved.made[0], 500.0);
    }

    #[test]
    fn at_any_rate_a_host_may_ask_for_it_makes_sound_and_nothing_else() {
        // From a rate too low for any border to stand where it is set,
        // to far over the usual: nothing stops it, and what comes out
        // is a number.
        for rate in [1000.0f32, 1234.5678, 8000.0, 22_050.0, 384_000.0, 768_000.0] {
            let mut ride = BandRide::new(rate, &RideShape::default());
            let mut shape = RideShape {
                borders: [1000.0, 12_000.0],
                hold: 1.0,
                ..RideShape::default()
            };
            let n = rate as usize / 4;
            for i in 0..n {
                if i == 100 || i == n / 2 {
                    ride.set(&shape);
                    shape.borders = [40.0, 1000.0];
                }
                if i % 64 == 0 {
                    ride.tend();
                }
                let v = 2.0 * (i as f32 * 0.3).sin();
                let (l, r) = ride.next(v, -v);
                assert!(l.is_finite() && r.is_finite(), "{rate} Hz at {i}");
            }
        }
    }

    #[test]
    fn held_a_band_is_given_back_its_place_in_the_balance_over_a_few_seconds() {
        // The low band 12 dB over its mark is ridden 9 dB down; held all
        // the way it comes back to where it was on the whole, held half
        // way to half as far down in dB. The middle is left alone.
        for (hold, want) in [(0.0f32, -8.7), (0.5, -4.35), (1.0, 0.0)] {
            let shape = RideShape {
                marks: [0.5, 0.5, 0.5],
                dry: 0.0,
                hold,
                ..RideShape::default()
            };
            let mut ride = BandRide::new(RATE, &shape);
            let n = 20 * RATE as usize;
            let x = sum(&tone(60.0, 2.0, n), &tone(1000.0, 0.3, n));
            let out = through(&mut ride, &x);
            let to = x.len() - ride.delay();
            let low = db(level_of(&out, 60.0, to - 48_000, to) / 2.0);
            let mid = db(level_of(&out, 1000.0, to - 48_000, to) / 0.3);
            assert!(
                (low - want).abs() < 0.4,
                "hold {hold}: the low band {low:.2} dB"
            );
            assert!(mid.abs() < 0.05, "hold {hold}: the middle {mid:.3} dB");
        }
    }

    #[test]
    fn the_lean_of_each_band_is_read_against_the_whole() {
        // Ridden 9 dB, the low band sits lower in the balance and the
        // middle higher; since the low band is most of the whole, the
        // whole falls nearly as far, so the low band leans a little
        // and the middle a lot. Held, each sits where it was.
        for (hold, leans) in [(0.0f32, true), (1.0, false)] {
            let shape = RideShape {
                marks: [0.5, 0.5, 0.5],
                dry: 0.0,
                hold,
                ..RideShape::default()
            };
            let mut ride = BandRide::new(RATE, &shape);
            let n = 20 * RATE as usize;
            let x = sum(&tone(60.0, 2.0, n), &tone(1000.0, 0.3, n));
            let late = ride.delay();
            through(&mut ride, &x[..n - 2 * late]);
            let (low, mid) = (ride.lean(0), ride.lean(1));
            if leans {
                assert!(
                    (-1.5..-0.3).contains(&low) && mid > 6.0,
                    "{low:.2} {mid:.2}"
                );
            } else {
                assert!(low.abs() < 0.2 && mid.abs() < 0.2, "{low:.2} {mid:.2}");
            }
        }
    }

    #[test]
    fn each_band_is_told_as_it_came_in_and_as_it_went_on() {
        let shape = RideShape {
            marks: [0.5, 0.5, 0.5],
            dry: 0.0,
            ..RideShape::default()
        };
        let mut ride = BandRide::new(RATE, &shape);
        let x = sum(&tone(60.0, 2.0, 48_000), &tone(1000.0, 0.3, 48_000));
        let late = ride.delay();
        let mut worst = 0.0f32;
        for (i, &v) in x.iter().enumerate() {
            let (l, _) = ride.next(v, v);
            // With nothing dry, the bands as told add up to what goes out.
            let told: f32 = ride.bands().iter().map(|b| b[0]).sum();
            worst = worst.max((told - l).abs());
            if i == 24_000 {
                ride.band_peaks();
            }
        }
        assert!(worst < 1e-5, "{worst}");
        let peaks = ride.band_peaks();
        assert!((peaks[0][0] - 2.0).abs() < 0.02, "{:?}", peaks[0]);
        assert!(
            (db((peaks[0][1] / peaks[0][0]) as f64) + 9.0).abs() < 0.5,
            "{:?}",
            peaks[0]
        );
        assert!(
            (peaks[1][0] - 0.3).abs() < 0.01 && peaks[1][0] == peaks[1][1],
            "{:?}",
            peaks[1]
        );
        assert!(late > 0);
    }
}
