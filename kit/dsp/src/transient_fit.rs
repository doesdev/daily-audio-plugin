//! A key fitted to the sound it is in.
//!
//! The drums sent to a side input are not the drums in the mix. On
//! the way there they were turned down, toned, squeezed with the
//! bass and squeezed again with everything else. So the key's own
//! strikes, taken from the mix as they are, leave the mix's strikes
//! behind and put the key's in upside down.
//!
//! But the key is still in there, and what happened to it on the way
//! is, over a second or so, very nearly a filter: so much louder or
//! softer at each pitch, and turned so far. That filter is found the
//! way an echo canceller finds a room: whatever of the sound goes
//! with the key, moment for moment, is the key; whatever does not is
//! everything else, however loud. It is found band by band, in the
//! split's own bands, as a few taps of the key's band a little apart,
//! by least squares over the time gone by, forgetting slowly.
//!
//! Several keys are fitted together, since a kick and the bass note
//! under it start together and each would otherwise be taken for
//! some of the other. Nobody has to say which key is the drums: each
//! is found where it is, and a key that is not in the sound at all
//! is fitted to nothing.

/// How many keys can be fitted at once.
pub const TRANSIENT_KEYS: usize = 2;

const KEYS: usize = TRANSIENT_KEYS;

// How long the sums remember: seven tenths of a second. Shorter was
// tried on a finished mix and followed the squeezing no better;
// longer was no worse, and slower to find a key that has just been
// plugged in.
const REMEMBERS_S: f64 = 0.7;

// What is added to each tap's own strength before the sums are
// solved, as a share of the mean: where two taps say the same thing,
// or a key says nothing, the answer is small and not wild.
const SURE: f64 = 1e-3;
const NOTHING: f64 = 1e-30;

// The fewest samples between one adding to the sums and the next.
const SELDOM: usize = 4;

// How many addings to the sums for each tap before the taps are
// used whole.
const FEW: f64 = 4.0;

// One band of every key is solved every so many samples, in turn, so
// no sample carries more than one band's solving.
const TURN: usize = 32;

// The most taps a band may have for one key.
const MOST_TAPS: usize = 16;

// How long the lowest band's taps reach back, in seconds. It is the
// widest band for what is in it: a kick and a bass note an octave
// apart are both in it, and a tap or two cannot turn one up and the
// other down.
const REACH_S: f64 = 0.016;

#[derive(Debug, Clone)]
struct Band {
    // Taps for each key, and how many samples apart.
    taps: usize,
    apart: usize,
    // How many samples between one adding to the sums and the next,
    // and how much the sums forget each time.
    every: usize,
    forgets: f64,
    // Each key's band on each side, kept back as far as the taps
    // reach: a ring.
    kept: [[Vec<f64>; 2]; KEYS],
    at: usize,
    // The taps' strengths with each other, the upper half of a
    // square laid in a row, and with the sound.
    sums: Vec<f64>,
    with: Vec<f64>,
    // The taps in use, and room to solve in.
    fit: Vec<f64>,
    room: Vec<f64>,
    seen: Vec<f64>,
    // How each key as fitted has gone with the sound since, and how
    // strong it was: the one over the other is how far the fit has
    // been borne out by sound it had not yet seen.
    borne: [f64; KEYS],
    made: [f64; KEYS],
    // How strong the keys have been at each adding to the sums, and
    // the sum of the squares of that: the one squared over the other
    // is how many addings the sums are really over, which for a key
    // that strikes now and then is few.
    strong: f64,
    counted: f64,
    // How far the taps are used for that: not at all while the sums
    // are over fewer addings than a few times the taps.
    enough: f64,
}

impl Band {
    fn new(taps: usize, apart: usize, rate: f64) -> Self {
        let m = KEYS * taps;
        // A few times in each turn of the band's top, and never
        // every sample: the sums are over most of a second, and
        // gain nothing by being added to more often than that.
        let every = (apart / 4).max(SELDOM);
        let ring = (taps - 1) * apart + 1;
        Self {
            taps,
            apart,
            every,
            forgets: (every as f64 / (REMEMBERS_S * rate)).min(1.0),
            kept: std::array::from_fn(|_| [vec![0.0; ring], vec![0.0; ring]]),
            at: 0,
            sums: vec![0.0; m * m],
            with: vec![0.0; m],
            fit: vec![0.0; m],
            room: vec![0.0; m * m],
            seen: vec![0.0; m],
            borne: [0.0; KEYS],
            made: [0.0; KEYS],
            strong: 0.0,
            counted: 0.0,
            enough: 0.0,
        }
    }

    fn reset(&mut self) {
        for key in &mut self.kept {
            for side in key {
                side.fill(0.0);
            }
        }
        self.at = 0;
        self.sums.fill(0.0);
        self.with.fill(0.0);
        self.fit.fill(0.0);
        self.borne = [0.0; KEYS];
        self.made = [0.0; KEYS];
        (self.strong, self.counted, self.enough) = (0.0, 0.0, 0.0);
    }

    // One sample: each key's band on each side in, and the sound's
    // band on each side; each key's band as it sits in the sound
    // out.
    #[inline(always)]
    fn next(&mut self, keys: &[[f64; 2]; KEYS], sound: [f64; 2], now: usize) -> [[f64; 2]; KEYS] {
        let ring = self.kept[0][0].len();
        for (kept, key) in self.kept.iter_mut().zip(keys) {
            kept[0][self.at] = key[0];
            kept[1][self.at] = key[1];
        }
        let m = KEYS * self.taps;
        let mut fitted = [[0.0; 2]; KEYS];
        let adds = now.is_multiple_of(self.every);
        for side in 0..2 {
            // The taps, newest first, for each key in turn.
            let mut back = self.at;
            for tap in 0..self.taps {
                for (key, fitted) in fitted.iter_mut().enumerate() {
                    let x = self.kept[key][side][back];
                    self.seen[key * self.taps + tap] = x;
                    fitted[side] += self.fit[key * self.taps + tap] * x;
                }
                back = if back >= self.apart {
                    back - self.apart
                } else {
                    back + ring - self.apart
                };
            }
            if adds {
                // The first side lets the sums fade; the second adds
                // to them.
                let fade = if side == 0 { self.forgets } else { 0.0 };
                if side == 0 {
                    let now: f64 = self.seen.iter().map(|x| x * x).sum();
                    self.strong += now - fade * self.strong;
                    self.counted += now * now - fade * (2.0 - fade) * self.counted;
                }
                for i in 0..m {
                    let x = self.seen[i];
                    self.with[i] += x * sound[side] - fade * self.with[i];
                    for j in i..m {
                        let sum = &mut self.sums[i * m + j];
                        *sum += x * self.seen[j] - fade * *sum;
                    }
                }
            }
        }
        self.at = if self.at + 1 == ring { 0 } else { self.at + 1 };
        // Taps fitted to the hits gone by will fit a key that is
        // not in the sound at all, a little, by chance; and a key
        // squeezed harder at one hit than the last is fitted for
        // the last. The taps in use were worked out before this
        // sample came, so how the fitted key goes with the sound
        // now is news: where it goes with it wholly the fit is
        // used whole, and where it goes with nothing, not at all.
        // That is the gain that would best have made the sound of
        // the fitted key, on sound the fit had not seen.
        for (key, fitted) in fitted.iter_mut().enumerate() {
            fitted[0] *= self.enough;
            fitted[1] *= self.enough;
            let rate = self.forgets / self.every as f64;
            for side in 0..2 {
                let fade = if side == 0 { rate } else { 0.0 };
                self.borne[key] += fitted[side] * sound[side] - fade * self.borne[key];
                self.made[key] += fitted[side] * fitted[side] - fade * self.made[key];
            }
            let trust = (self.borne[key] / (self.made[key] + NOTHING)).clamp(0.0, 1.0);
            fitted[0] *= trust;
            fitted[1] *= trust;
        }
        fitted
    }

    // The taps that would best have made the sound's band of the
    // keys', over the time remembered: the sums solved, by halves
    // (Cholesky), in the room kept for it.
    fn solve(&mut self) {
        let m = KEYS * self.taps;
        // As many taps fit as many addings of anything. So the taps
        // are not used while the sums are over no more addings than
        // there are taps, and wholly from FEW times as many.
        let over = self.strong * self.strong / (self.counted + NOTHING);
        self.enough = ((over / m as f64 - 1.0) / (FEW - 1.0)).clamp(0.0, 1.0);
        let mut mean = 0.0;
        for i in 0..m {
            mean += self.sums[i * m + i];
        }
        let load = SURE * mean / m as f64 + NOTHING;
        // room = L, where L L' = sums + load.
        for i in 0..m {
            for j in 0..=i {
                let mut sum = self.sums[j * m + i] + if i == j { load } else { 0.0 };
                for k in 0..j {
                    sum -= self.room[i * m + k] * self.room[j * m + k];
                }
                self.room[i * m + j] = if i == j {
                    sum.max(NOTHING).sqrt()
                } else {
                    sum / self.room[j * m + j]
                };
            }
        }
        // L y = with, then L' fit = y.
        for i in 0..m {
            let mut sum = self.with[i];
            for k in 0..i {
                sum -= self.room[i * m + k] * self.fit[k];
            }
            self.fit[i] = sum / self.room[i * m + i];
        }
        for i in (0..m).rev() {
            let mut sum = self.fit[i];
            for k in i + 1..m {
                sum -= self.room[k * m + i] * self.fit[k];
            }
            self.fit[i] = sum / self.room[i * m + i];
        }
    }
}

/// Keys fitted to a sound, band by band.
#[derive(Debug, Clone)]
pub(crate) struct Fit {
    bands: Vec<Band>,
    now: usize,
}

impl Fit {
    /// For bands whose tops are at these pitches, from the top band
    /// down, at this rate.
    pub(crate) fn new(rate: f64, tops: &[f64]) -> Self {
        let bands = tops
            .iter()
            .enumerate()
            .map(|(band, top)| {
                // Half a turn of the band's top apart: taps nearer
                // than that say the same thing twice.
                let apart = ((rate / (2.0 * top.min(rate / 2.0))).round() as usize).max(1);
                let mut taps = if *top < 250.0 {
                    8
                } else if *top < 700.0 {
                    4
                } else {
                    2
                };
                if band + 1 == tops.len() {
                    taps = taps.max((REACH_S * rate / apart as f64) as usize);
                }
                Band::new(taps.min(MOST_TAPS), apart, rate)
            })
            .collect();
        Self { bands, now: 0 }
    }

    pub(crate) fn reset(&mut self) {
        for band in &mut self.bands {
            band.reset();
        }
        self.now = 0;
    }

    /// One band's sample: see `Band::next`. Call for every band,
    /// then `turn` once.
    #[inline(always)]
    pub(crate) fn next(
        &mut self,
        band: usize,
        keys: &[[f64; 2]; KEYS],
        sound: [f64; 2],
    ) -> [[f64; 2]; KEYS] {
        self.bands[band].next(keys, sound, self.now)
    }

    /// The sample is done: one band, in its turn, has its taps
    /// worked out again.
    #[inline(always)]
    pub(crate) fn turn(&mut self) {
        if self.now.is_multiple_of(TURN) {
            let band = (self.now / TURN) % self.bands.len();
            self.bands[band].solve();
        }
        self.now += 1;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::transient::made::*;

    const RATE: f64 = 48_000.0;

    fn db(ratio: f64) -> f64 {
        10.0 * ratio.max(1e-30).log10()
    }

    // One band, the whole sound in it: the keys as given, the sound
    // as given, and each key as fitted.
    fn fitted(keys: [&[f32]; KEYS], sound: &[f32], top: f64) -> [Vec<f64>; KEYS] {
        let mut made = Fit::new(RATE, &[top]);
        let mut out = [Vec::new(), Vec::new()];
        for i in 0..sound.len() {
            let now = std::array::from_fn(|key| [keys[key][i] as f64; 2]);
            let got = made.next(0, &now, [sound[i] as f64; 2]);
            made.turn();
            for key in 0..KEYS {
                out[key].push(got[key][0]);
            }
        }
        out
    }

    fn off(fitted: &[f64], truth: &[f64], from: usize) -> f64 {
        let (mut over, mut under) = (0.0, 0.0);
        for i in from..truth.len() {
            over += (fitted[i] - truth[i]).powi(2);
            under += truth[i].powi(2);
        }
        db(over / under)
    }

    fn noise(seed: u64, n: usize) -> Vec<f32> {
        let mut noise = Noise(seed);
        (0..n).map(|_| 0.3 * noise.next()).collect()
    }

    #[test]
    fn a_key_made_softer_and_later_and_buried_in_noise_is_found_as_it_sits() {
        let n = 144_000;
        let key = sine(90.0, 0.5, n);
        let other = noise(3, n);
        // A third as loud and 40 samples late, under noise 10 dB
        // over it.
        let within: Vec<f64> = (0..n)
            .map(|i| {
                if i >= 40 {
                    0.3 * key[i - 40] as f64
                } else {
                    0.0
                }
            })
            .collect();
        let sound: Vec<f32> = (0..n)
            .map(|i| (within[i] + other[i] as f64) as f32)
            .collect();
        let silent = vec![0.0f32; n];
        let got = fitted([&key, &silent], &sound, 200.0);
        let left = off(&got[0], &within, 96_000);
        assert!(
            left <= -20.0,
            "{left} dB of the key in the sound is not accounted for"
        );
    }

    #[test]
    fn two_keys_that_play_together_are_each_found_and_not_taken_for_each_other() {
        let n = 144_000;
        // A low note and a note a fifth over it, both in one band,
        // one turned down and one turned up on the way in.
        let (first, second) = (sine(60.0, 0.4, n), sine(90.0, 0.4, n));
        let other = noise(4, n);
        let in_first: Vec<f64> = first.iter().map(|x| 0.25 * *x as f64).collect();
        let in_second: Vec<f64> = second.iter().map(|x| 1.5 * *x as f64).collect();
        let sound: Vec<f32> = (0..n)
            .map(|i| (in_first[i] + in_second[i] + 0.3 * other[i] as f64) as f32)
            .collect();
        let got = fitted([&first, &second], &sound, 200.0);
        for (name, got, truth) in [
            ("first", &got[0], &in_first),
            ("second", &got[1], &in_second),
        ] {
            let left = off(got, truth, 96_000);
            assert!(
                left <= -20.0,
                "the {name}: {left} dB of it is not accounted for"
            );
        }
    }

    #[test]
    fn a_key_that_is_not_in_the_sound_is_fitted_to_next_to_nothing() {
        let n = 144_000;
        let key = noise(5, n);
        let sound = noise(6, n);
        let silent = vec![0.0f32; n];
        let got = fitted([&key, &silent], &sound, 200.0);
        let (mut made, mut there) = (0.0, 0.0);
        for i in 96_000..n {
            made += got[0][i].powi(2);
            there += (sound[i] as f64).powi(2);
        }
        let came = db(made / there);
        assert!(
            came <= -20.0,
            "{came} dB of the sound was made of a key that is not in it"
        );
    }

    #[test]
    fn a_silent_key_is_fitted_to_silence_and_the_same_fit_forty_decibels_down() {
        let n = 96_000;
        let key = sine(90.0, 0.5, n);
        let sound: Vec<f32> = key.iter().map(|x| 0.5 * x).collect();
        let silent = vec![0.0f32; n];
        let got = fitted([&silent, &silent], &sound, 200.0);
        assert!(got[0].iter().all(|x| *x == 0.0));
        let loud = fitted([&key, &silent], &sound, 200.0);
        let quiet_key: Vec<f32> = key.iter().map(|x| 0.01 * x).collect();
        let quiet_sound: Vec<f32> = sound.iter().map(|x| 0.01 * x).collect();
        let quiet = fitted([&quiet_key, &silent], &quiet_sound, 200.0);
        let scaled: Vec<f64> = quiet[0].iter().map(|x| 100.0 * x).collect();
        let apart = off(&scaled, &loud[0], 48_000);
        assert!(apart <= -60.0, "{apart} dB apart");
    }
}
