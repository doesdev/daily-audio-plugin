//! What makes a room thicker, done to the sound on its way in: its
//! level evened, so that the quiet end of a phrase feeds the room
//! nearly as much as its start, and the evened sound bent a little, so
//! that what rings is fuller than what was played.
//!
//! The level comes first, so the bend is as strong on a quiet take as
//! on a loud one. A sound about as loud as a track is mixed at comes
//! out as loud as it went in, however thick.
//!
//! It adds no echoes: the kit's room is dense already.

use crate::{Bend, Filters, Need, Oversampled, Smooth, pole};

/// The level that is left as it is, in dB under full scale, as a mean
/// over some tens of milliseconds.
pub const EVEN_AT_DB: f32 = -18.0;
/// How far the level is turned up or down at the most, in dB.
pub const EVENS_DB: f32 = 12.0;
// At the thickest, how much of its distance from `EVEN_AT_DB` a level
// keeps.
const KEEPS: f32 = 0.5;
// How far up the bend's curve a full scale reaches at the thickest. A
// note at the level left alone then has its third harmonic 26 dB down.
const BENDS: f32 = 5.0;
// How fast the level is followed up and down, and the setting, in ms.
const UP_MS: f32 = 3.0;
const DOWN_MS: f32 = 160.0;
// Caught sooner than it is let go, a steady sound is read this much over
// its mean, in dB.
const OVER_DB: f32 = 3.0;
const EASE_MS: f32 = 30.0;
// Toward this, -60 dB as a power, and under it there is less and less to
// turn up: hiss is left where it is, and a sound that comes out of a
// silence does not meet the gain the silence had.
const HUSHED: f32 = 1e-6;

// A curve that gives a small sound back as it is: nothing in it
// remembers, so a change of rate is nothing to it.
#[derive(Clone, Copy)]
struct Curve;

impl Bend for Curve {
    fn retune(&mut self, _rate: f32) {}
}

// `by` is how far up the curve a full scale reaches.
#[inline]
fn bent(x: f32, by: f32) -> f32 {
    match by > 1e-3 {
        true => (x * by).tanh() / by,
        false => x,
    }
}

/// Thickens a sound in stereo, both sides by one level.
pub struct Thicken {
    // One a side. Each is twenty kilobytes, too much to be moved about on
    // a stack with whatever holds it.
    lanes: Box<[Oversampled<Curve>]>,
    needs: [Need; 2],
    amount: Smooth,
    want: f32,
    // The mean square of the louder side.
    level: f32,
    up: f32,
    down: f32,
}

impl Thicken {
    /// Works out its filters, so never on the audio thread.
    pub fn new(rate: f32, filters: impl Into<Filters>) -> Self {
        let filters = filters.into();
        Self {
            lanes: (0..2)
                .map(|_| Oversampled::new(rate, filters, Curve))
                .collect(),
            needs: [Need::new(rate); 2],
            amount: Smooth::new(0.0, EASE_MS, rate),
            want: 0.0,
            level: 0.0,
            up: pole(UP_MS, rate),
            down: pole(DOWN_MS, rate),
        }
    }

    /// How many samples late it is, however thick, nought included.
    pub fn delay(&self) -> usize {
        self.lanes[0].delay()
    }

    /// How thick, 0 to 1. At nought the sound is as it came.
    pub fn set(&mut self, amount: f32) {
        self.want = amount.clamp(0.0, 1.0);
    }

    /// The same, there at once and not eased to.
    pub fn start(&mut self, amount: f32) {
        self.set(amount);
        self.amount.snap(self.want);
    }

    pub fn reset(&mut self) {
        self.lanes.iter_mut().for_each(|lane| lane.reset(|_| {}));
        self.needs.iter_mut().for_each(Need::reset);
        self.amount.snap(self.want);
        self.level = 0.0;
    }

    // What a level is turned by for how thick it is: nothing at
    // `EVEN_AT_DB`, and toward it from either side.
    #[inline]
    fn evens(&self, amount: f32) -> f32 {
        let db = 10.0 * (self.level + 1e-12).log10() - OVER_DB;
        let most = EVENS_DB * amount;
        let by = (EVEN_AT_DB - db) * (1.0 - KEEPS) * amount;
        let there = self.level / (self.level + HUSHED);
        10f32.powf(there * by.clamp(-most, most) / 20.0)
    }

    /// One sample of each side, `delay` late. `rate` is the oversampling
    /// as a power of two, or none to have it find its own.
    #[inline]
    pub fn next(&mut self, left: f32, right: f32, rate: Option<usize>) -> (f32, f32) {
        let amount = self.amount.next(self.want);
        let power = (left * left).max(right * right);
        let pole = match power > self.level {
            true => self.up,
            false => self.down,
        };
        self.level = power + (self.level - power) * pole;
        if amount == 0.0 {
            let [l, r] = [left, right];
            return (
                self.lanes[0].next(l, 0.0, 0, |_, x, by| bent(x, by)),
                self.lanes[1].next(r, 0.0, 0, |_, x, by| bent(x, by)),
            );
        }
        let gain = self.evens(amount);
        let by = BENDS * amount;
        let mut out = [left * gain, right * gain];
        for ((x, lane), need) in out
            .iter_mut()
            .zip(self.lanes.iter_mut())
            .zip(&mut self.needs)
        {
            let log2 = match rate {
                Some(log2) => log2,
                None => need.next(*x, x.abs() * by),
            };
            *x = lane.next(*x, by, log2, |_, x, by| bent(x, by));
        }
        // What the bend takes from a sound at the level left alone.
        let back = 1.0 + GIVES * amount * amount;
        (out[0] * back, out[1] * back)
    }
}

// How much louder it is made for what the bend took, at the thickest.
const GIVES: f32 = 0.16;

#[cfg(test)]
mod tests {
    use super::*;
    use std::f32::consts::TAU;

    const RATE: f32 = 48_000.0;

    fn sine(hz: f32, peak: f32, n: usize) -> Vec<f32> {
        (0..n)
            .map(|i| peak * (TAU * (hz as f64 * i as f64 / RATE as f64).fract() as f32).sin())
            .collect()
    }

    fn hiss(rms: f32, n: usize) -> Vec<f32> {
        let mut seed = 0x2545_f491u32;
        (0..n)
            .map(|_| {
                seed ^= seed << 13;
                seed ^= seed >> 17;
                seed ^= seed << 5;
                rms * 3f32.sqrt() * (seed as f32 / u32::MAX as f32 * 2.0 - 1.0)
            })
            .collect()
    }

    fn rms_db(x: &[f32]) -> f32 {
        let sum: f64 = x.iter().map(|s| (*s as f64).powi(2)).sum();
        10.0 * (sum / x.len() as f64).max(1e-20).log10() as f32
    }

    fn through(amount: f32, x: &[f32], rate: Option<usize>) -> Vec<f32> {
        let mut thick = Thicken::new(RATE, Filters::Soon);
        thick.start(amount);
        x.iter().map(|x| thick.next(*x, *x, rate).0).collect()
    }

    // How loud `x` is at `hz`, in dB, as the peak of a sine there.
    fn at(x: &[f32], hz: f32) -> f32 {
        let n = x.len() as f64;
        let (mut re, mut im) = (0.0f64, 0.0f64);
        for (i, x) in x.iter().enumerate() {
            let window = 0.5 - 0.5 * (std::f64::consts::TAU * i as f64 / n).cos();
            let turn = std::f64::consts::TAU * (hz as f64 * i as f64 / RATE as f64).fract();
            re += *x as f64 * window * turn.cos();
            im += *x as f64 * window * turn.sin();
        }
        (20.0 * ((re * re + im * im).sqrt() * 4.0 / n).max(1e-12).log10()) as f32
    }

    #[test]
    fn at_nought_the_sound_is_as_it_came_to_the_bit_and_late_by_what_it_says() {
        let x = hiss(0.3, 20_000);
        for filters in [Filters::of(false, true), Filters::of(true, true)] {
            let mut thick = Thicken::new(RATE, filters);
            let late = thick.delay();
            let out: Vec<_> = x.iter().map(|x| thick.next(*x, -x, None)).collect();
            for (i, (left, right)) in out.iter().enumerate().skip(late) {
                assert_eq!((*left, *right), (x[i - late], -x[i - late]), "{i}");
            }
        }
    }

    #[test]
    fn a_quiet_sound_and_a_loud_one_come_nearer_the_thicker_it_is() {
        let apart = |amount: f32| {
            let level = |db: f32| {
                let x = hiss(10f32.powf(db / 20.0), 48_000);
                rms_db(&through(amount, &x, None)[24_000..])
            };
            level(-12.0) - level(-36.0)
        };
        let all: Vec<_> = [0.0, 0.25, 0.5, 0.75, 1.0].map(apart).into();
        assert!((all[0] - 24.0).abs() < 0.1, "{all:?}");
        assert!(all.windows(2).all(|w| w[1] < w[0] - 1.0), "{all:?}");
        assert!((9.0..14.0).contains(&all[4]), "{all:?}");
    }

    #[test]
    fn a_sound_as_loud_as_a_track_is_mixed_at_stays_as_loud() {
        let loud = 10f32.powf(EVEN_AT_DB / 20.0);
        let sounds = [
            ("a hiss", hiss(loud, 48_000)),
            ("a low note", sine(110.0, loud * 2f32.sqrt(), 48_000)),
            ("a high one", sine(2_000.0, loud * 2f32.sqrt(), 48_000)),
        ];
        for (name, x) in &sounds {
            for amount in [0.25, 0.5, 0.75, 1.0] {
                let moved = rms_db(&through(amount, x, None)[24_000..]) - rms_db(&x[24_000..]);
                assert!(moved.abs() < 0.5, "{name} at {amount}: {moved} dB");
            }
        }
    }

    // With the gain a silence had, the first of a note would be 12 dB up.
    #[test]
    fn a_note_out_of_a_silence_begins_about_as_loud_as_it_goes_on() {
        let mut x = vec![0.0; 24_000];
        x.extend(sine(440.0, 10f32.powf((EVEN_AT_DB + 3.0) / 20.0), 24_000));
        let out = through(1.0, &x, None);
        let first = rms_db(&out[24_005..24_005 + 480]);
        let later = rms_db(&out[40_000..]);
        assert!((first - later).abs() < 3.0, "{first} and then {later}");
    }

    #[test]
    fn it_bends_a_quiet_note_about_as_much_as_a_loud_one_and_more_the_thicker() {
        let third = |amount: f32, db: f32| {
            let x = sine(300.0, 10f32.powf(db / 20.0), 72_000);
            let out = through(amount, &x, None);
            at(&out[24_000..], 900.0) - at(&out[24_000..], 300.0)
        };
        let full = third(1.0, -15.0);
        assert!((-30.0..-22.0).contains(&full), "{full}");
        assert!(third(0.5, -15.0) < full - 6.0);
        // Twelve dB either way is half that after the level, and a third
        // harmonic goes by the square of it.
        for db in [-27.0, -3.0] {
            let there = third(1.0, db);
            assert!((there - full).abs() < 13.0, "{db}: {there} where {full}");
        }
    }

    #[test]
    fn it_is_small_enough_to_be_moved_about() {
        assert!(size_of::<Thicken>() < 512, "{}", size_of::<Thicken>());
    }

    #[test]
    fn hiss_is_left_where_it_is_and_a_quiet_sound_goes_up_no_further_than_it_says() {
        let moved = |db: f32| {
            let x = hiss(10f32.powf(db / 20.0), 48_000);
            rms_db(&through(1.0, &x, None)[24_000..]) - rms_db(&x[24_000..])
        };
        assert!(moved(-80.0) < 2.0, "{}", moved(-80.0));
        for db in [-70.0, -60.0, -50.0, -40.0] {
            assert!(moved(db) < EVENS_DB + 1.5, "{db}: {}", moved(db));
        }
        assert!(
            through(1.0, &vec![0.0; 9_600], None)
                .iter()
                .all(|x| *x == 0.0)
        );
    }

    // 5 kHz bent makes 15, 25, 35 kHz: the last two fold to 23 and 13.
    #[test]
    fn left_to_find_its_own_rate_nothing_folds_back_that_would_be_heard() {
        let x = sine(5_000.0, 0.5, 48_000);
        let folds = |rate| {
            let out = through(1.0, &x, rate);
            at(&out[24_000..], 13_000.0) - at(&out[24_000..], 5_000.0)
        };
        let (plain, own) = (folds(Some(0)), folds(None));
        assert!(plain > -60.0, "there is something to fold: {plain}");
        assert!(own < -90.0, "{own}");
    }

    #[test]
    fn it_is_turned_while_a_low_note_sounds_with_no_click() {
        let x = sine(60.0, 0.3, 96_000);
        let over = |moves: bool| {
            let mut thick = Thicken::new(RATE, Filters::Soon);
            thick.start(0.5);
            let out: Vec<f32> = x
                .iter()
                .enumerate()
                .map(|(i, x)| {
                    if moves && i % 4_800 == 0 {
                        thick.set([0.0, 1.0][i / 4_800 % 2]);
                    }
                    thick.next(*x, *x, None).0
                })
                .collect();
            // What is left once each sample is taken from a line through
            // those beside it, three times over: a click and no note.
            let mut rough = out[9_600..].to_vec();
            for _ in 0..3 {
                rough = rough
                    .windows(3)
                    .map(|w| w[1] - 0.5 * (w[0] + w[2]))
                    .collect();
            }
            rough.iter().fold(0.0f32, |a, b| a.max(b.abs()))
        };
        let (still, moved) = (over(false), over(true));
        assert!(moved < still + 2e-5, "{moved} where {still} is its own");
    }

    // `cargo test --release -p kit-dsp what_thickening_costs -- --ignored
    // --nocapture`
    #[test]
    #[ignore = "a measurement, not a check"]
    fn what_thickening_costs() {
        for rate in [48_000.0f32, 96_000.0] {
            let n = rate as usize * 4;
            let x = hiss(0.12, n);
            for (name, amount, log2) in [
                ("at nought", 0.0, None),
                ("half, Auto", 0.5, None),
                ("full, Auto", 1.0, None),
                ("full, 16x", 1.0, Some(4)),
            ] {
                let mut thick = Thicken::new(rate, false);
                thick.start(amount);
                let began = std::time::Instant::now();
                let mut sum = 0.0;
                for x in &x {
                    sum += thick.next(*x, -x, log2).0;
                }
                let took = began.elapsed().as_secs_f64();
                std::hint::black_box(sum);
                println!("{rate} {name}: {:.2}% of a core", 100.0 * took / 4.0);
            }
        }
    }
}
