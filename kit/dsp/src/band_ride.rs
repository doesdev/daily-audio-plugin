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
//! What comes out is the sound late by the bands' filters, which are
//! `delay()` samples long either way, plus `1 - dry` of what the gains
//! changed: worked out as the change and not as three bands summed,
//! so with nothing over its mark the sound comes back to the sample.
//!
//! The filters are summed by the kit's mix by band (`Bands::shaped`).
//! A border moved while playing is worked out afresh and crossed to
//! over 20 ms: `tend` once a block carries that on. Everything is
//! allocated in `new`.

use crate::bands::Fft;
use crate::{Bands, Follower};

/// How many bands are ridden.
pub const RIDE_BANDS: usize = 3;

// The bands' filters reach this far either way.
const LATENCY_MS: u32 = 20;
// Past its border the shape falls as a filter of this order would,
// with no turn of phase: 6 dB an octave each.
const ORDER: i32 = 4;
// The filters are worked out on a transform this long, in seconds: long
// enough that what folds round it from the lowest border is gone.
const WORKED_OVER: f32 = 0.08;
// No border is lower.
const LOWEST_BORDER_HZ: f32 = 40.0;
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
    /// How far a band over its mark is brought back towards it: 0 not
    /// at all, 1 all the way, 0.75 three quarters of the way in dB.
    pub how_far: f32,
    /// How much of the sound goes round the bands untouched.
    pub dry: f32,
}

impl Default for RideShape {
    fn default() -> Self {
        Self {
            borders: [250.0, 3500.0],
            marks: [1.0; RIDE_BANDS],
            attack_ms: 0.3,
            release_ms: 120.0,
            how_far: 0.75,
            dry: 0.15,
        }
    }
}

#[derive(Clone)]
pub struct BandRide {
    rate: f32,
    shape: RideShape,
    // The low-passes at the two borders, each on both sides.
    lows: [Bands; 2],
    // The borders they were made for, and what is waiting to be
    // worked out while the last change is still being crossed to.
    made: [f32; 2],
    // Where a low-pass is worked out, by transform.
    fft: Fft,
    re: Vec<f64>,
    im: Vec<f64>,
    window: Vec<f64>,
    followers: [Follower; RIDE_BANDS],
    gains: [f32; RIDE_BANDS],
    #[cfg(test)]
    last: [f32; RIDE_BANDS],
}

impl BandRide {
    /// Allocates.
    pub fn new(rate: f32, shape: &RideShape) -> Self {
        let size = ((WORKED_OVER * rate) as usize).next_power_of_two();
        let half = (LATENCY_MS as f32 * 0.001 * rate).round() as usize;
        let mut ride = Self {
            rate,
            shape: *shape,
            lows: [
                Bands::shaped(rate, LATENCY_MS, |n| (n == 0) as u8 as f64),
                Bands::shaped(rate, LATENCY_MS, |n| (n == 0) as u8 as f64),
            ],
            made: [0.0; 2],
            fft: Fft::new(size),
            re: vec![0.0; size],
            im: vec![0.0; size],
            window: (0..=half)
                .map(|n| {
                    let x = n as f64 / half as f64;
                    match x < WHOLE {
                        true => 1.0,
                        false => {
                            0.5 + 0.5 * (std::f64::consts::PI * (x - WHOLE) / (1.0 - WHOLE)).cos()
                        }
                    }
                })
                .collect(),
            followers: [Follower::new(shape.attack_ms, shape.release_ms, rate); RIDE_BANDS],
            gains: [1.0; RIDE_BANDS],
            #[cfg(test)]
            last: [0.0; RIDE_BANDS],
        };
        for which in 0..2 {
            let border = ride.border(which);
            ride.work_out(border);
            let (re, window) = (&ride.re, &ride.window);
            ride.lows[which] = Bands::shaped(rate, LATENCY_MS, |n| re[n] * window[n]);
            ride.made[which] = border;
        }
        ride
    }

    /// Takes a new shape. Speeds, marks and how far at once; a border
    /// moved is crossed to over the next blocks (`tend`).
    pub fn set(&mut self, shape: &RideShape) {
        if shape.attack_ms != self.shape.attack_ms || shape.release_ms != self.shape.release_ms {
            self.followers
                .iter_mut()
                .for_each(|f| f.retune(shape.attack_ms, shape.release_ms, self.rate));
        }
        self.shape = *shape;
        self.tend_borders();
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
        self.followers.iter_mut().for_each(Follower::reset);
        self.gains = [1.0; RIDE_BANDS];
    }

    /// The gain on each band, low first: 1 is none.
    pub fn gain(&self, band: usize) -> f32 {
        self.gains[band]
    }

    /// One sample of each side in, and one of each out, `delay()`
    /// samples late.
    #[inline]
    pub fn next(&mut self, left: f32, right: f32) -> (f32, f32) {
        let [first, second] = &mut self.lows;
        // Each side late, and its low-passes at the two borders.
        let late = [first.wait(0, left), first.wait(1, right)];
        let under_first = [first.next(0, 0.0, left), first.next(1, 0.0, right)];
        let under_second = [second.next(0, 0.0, left), second.next(1, 0.0, right)];
        let shape = &self.shape;
        let mut gains = [1.0f32; RIDE_BANDS];
        for (band, gain) in gains.iter_mut().enumerate() {
            let side = |s: usize| match band {
                0 => under_first[s],
                1 => under_second[s] - under_first[s],
                _ => late[s] - under_second[s],
            };
            #[cfg(test)]
            {
                self.last[band] = side(0);
            }
            let level = self.followers[band].next(side(0).abs().max(side(1).abs()));
            let mark = shape.marks[band];
            if level > mark {
                *gain = (mark / level).powf(shape.how_far);
            }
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
    // the top of the rate.
    fn border(&self, which: usize) -> f32 {
        self.shape.borders[which].clamp(LOWEST_BORDER_HZ, 0.45 * self.rate)
    }

    // Starts working out a low-pass whose border has moved, if the one
    // before has been crossed to.
    fn tend_borders(&mut self) {
        for which in 0..2 {
            let border = self.border(which);
            if border == self.made[which] {
                continue;
            }
            self.work_out(border);
            let (re, window) = (&self.re, &self.window);
            if self.lows[which].reshape(|n| re[n] * window[n]) {
                self.made[which] = border;
            }
        }
    }

    // The low-pass at `hz`, its taps from the middle out at the start
    // of `re`: the gentle shape with no turn of phase, back from the
    // transform, made to pass a steady level whole once windowed.
    fn work_out(&mut self, hz: f32) {
        let size = self.re.len();
        let step = self.rate as f64 / size as f64;
        for k in 0..=size / 2 {
            let gain = 1.0 / (1.0 + (k as f64 * step / hz as f64).powi(2 * ORDER)).sqrt();
            self.re[k] = gain;
            if k > 0 && k < size / 2 {
                self.re[size - k] = gain;
            }
        }
        self.im.fill(0.0);
        self.fft.run(&mut self.re, &mut self.im, true);
        let half = self.window.len() - 1;
        let whole: f64 = (0..=half)
            .map(|n| self.re[n] * self.window[n] * if n == 0 { 1.0 } else { 2.0 })
            .sum();
        for n in 0..=half {
            self.re[n] /= whole;
        }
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
    fn with_nothing_over_its_mark_the_bands_give_back_the_sound_late_to_the_sample() {
        for dry in [0.0, 0.15, 1.0] {
            let shape = RideShape { dry, ..untouched() };
            let mut ride = BandRide::new(RATE, &shape);
            let x = sum(
                &sum(&tone(55.0, 0.4, 9600), &tone(1000.0, 0.3, 9600)),
                &tone(9000.0, 0.2, 9600),
            );
            let out = through(&mut ride, &x);
            assert_eq!(out, x, "dry {dry}");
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
}
