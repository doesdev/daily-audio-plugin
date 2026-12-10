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
// The fit's inner loop takes the two keys' taps side by side.
const _: () = assert!(KEYS == 2);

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
    // reach: a ring, each place holding every key's two sides side by
    // side, so a tap is one place read.
    kept: Vec<[[f64; 2]; KEYS]>,
    at: usize,
    // How many samples until the sums are next added to, and how much
    // what a fit has borne forgets each sample.
    due: usize,
    slowly: f64,
    // The taps' strengths with each other, the upper half of a
    // square laid in a row, and with the sound.
    sums: Vec<f64>,
    with: Vec<f64>,
    // The taps in use, and room to solve in.
    fit: Vec<f64>,
    room: Vec<f64>,
    // What each tap saw at the last adding: the first side's, then
    // the second's.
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
            kept: vec![[[0.0; 2]; KEYS]; ring],
            at: 0,
            due: 0,
            slowly: (every as f64 / (REMEMBERS_S * rate)).min(1.0) / every as f64,
            sums: vec![0.0; m * m],
            with: vec![0.0; m],
            fit: vec![0.0; m],
            room: vec![0.0; m * m],
            seen: vec![0.0; 2 * m],
            borne: [0.0; KEYS],
            made: [0.0; KEYS],
            strong: 0.0,
            counted: 0.0,
            enough: 0.0,
        }
    }

    fn reset(&mut self) {
        self.kept.fill([[0.0; 2]; KEYS]);
        self.at = 0;
        self.due = 0;
        self.sums.fill(0.0);
        self.with.fill(0.0);
        self.fit.fill(0.0);
        self.borne = [0.0; KEYS];
        self.made = [0.0; KEYS];
        (self.strong, self.counted, self.enough) = (0.0, 0.0, 0.0);
    }

    // One sample: each key's band on each side in, and the sound's
    // band on each side; each key's band as it sits in the sound
    // out. It is called once for every sample since the last reset,
    // which is how it knows when the sums are due.
    #[inline(always)]
    fn next(&mut self, keys: &[[f64; 2]; KEYS], sound: [f64; 2]) -> [[f64; 2]; KEYS] {
        let ring = self.kept.len();
        let (taps, apart) = (self.taps, self.apart);
        self.kept[self.at] = *keys;
        // The taps, newest first: each key's on each side summed in
        // that order, all four at once from the one place.
        let mut fitted = [[0.0; 2]; KEYS];
        let (first, second) = self.fit.split_at(taps);
        let mut back = self.at;
        for (a, b) in first.iter().zip(second) {
            let heard = &self.kept[back];
            fitted[0][0] += a * heard[0][0];
            fitted[0][1] += a * heard[0][1];
            fitted[1][0] += b * heard[1][0];
            fitted[1][1] += b * heard[1][1];
            back = if back >= apart {
                back - apart
            } else {
                back + ring - apart
            };
        }
        let adds = self.due == 0;
        self.due = if self.due + 1 == self.every {
            0
        } else {
            self.due + 1
        };
        if adds {
            self.add(sound);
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
            for side in 0..2 {
                let fade = if side == 0 { self.slowly } else { 0.0 };
                self.borne[key] += fitted[side] * sound[side] - fade * self.borne[key];
                self.made[key] += fitted[side] * fitted[side] - fade * self.made[key];
            }
            let trust = (self.borne[key] / (self.made[key] + NOTHING)).clamp(0.0, 1.0);
            fitted[0] *= trust;
            fitted[1] *= trust;
        }
        fitted
    }

    // The sums are added to: what each tap saw now, with each other
    // tap and with the sound, on each side. The first side lets the
    // sums fade and the second adds to them, each sum taking both in
    // one visit, in that order.
    fn add(&mut self, sound: [f64; 2]) {
        let ring = self.kept.len();
        let (taps, apart) = (self.taps, self.apart);
        let m = KEYS * taps;
        let (first, second) = self.seen.split_at_mut(m);
        {
            // Each key's taps on each side, newest first.
            let (first_a, first_b) = first.split_at_mut(taps);
            let (second_a, second_b) = second.split_at_mut(taps);
            let firsts = first_a.iter_mut().zip(first_b);
            let seconds = second_a.iter_mut().zip(second_b);
            let mut back = self.at;
            for ((a, b), (c, d)) in firsts.zip(seconds) {
                let heard = &self.kept[back];
                (*a, *b) = (heard[0][0], heard[1][0]);
                (*c, *d) = (heard[0][1], heard[1][1]);
                back = if back >= apart {
                    back - apart
                } else {
                    back + ring - apart
                };
            }
        }
        let (first, second) = (&*first, &*second);
        let fade = self.forgets;
        // Nothing fades on the second side: written as it is done, a
        // sum less none of itself, so the last bit is as it was when
        // each side had a visit of its own.
        let none = 0.0;
        let now: f64 = first.iter().map(|x| x * x).sum();
        self.strong += now - fade * self.strong;
        self.counted += now * now - fade * (2.0 - fade) * self.counted;
        // A row of the square for each tap, from its own place on.
        let rows = self.sums.chunks_exact_mut(m).zip(&mut self.with);
        let (mut ys, mut ws) = (first, second);
        for (row, with) in rows {
            let (x, z) = (ys[0], ws[0]);
            *with += x * sound[0] - fade * *with;
            *with += z * sound[1] - none * *with;
            let from = m - ys.len();
            for ((sum, y), w) in row[from..].iter_mut().zip(ys).zip(ws) {
                *sum += x * y - fade * *sum;
                *sum += z * w - none * *sum;
            }
            (ys, ws) = (&ys[1..], &ws[1..]);
        }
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
        self.bands[band].next(keys, sound)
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

// How far either way a key's lag is looked for, in seconds: a
// hundredth, which is more than a host's buffer at any rate worth
// working at and far more than the taps reach.
const LAG_S: f64 = 0.01;

// How many lags are added to at each sample, in turn.
const LAGS_A_SAMPLE: usize = 32;

// How long the lags' sums remember, in seconds. A lag does not
// move, and each lag sees one sample in thirty: two seconds of
// hits four a second, 10 dB under noise, stand clear where half a
// second of them did not.
const LAG_REMEMBERS_S: f64 = 2.0;

// A lag is believed when the sum there stands this far over the
// sums everywhere (as power), and this far over the best sum more
// than a few samples away from it. A hit says exactly when it is;
// a held bass note says the same thing at every turn of itself,
// and is not believed.
const LAG_STANDS: f64 = 50.0;
const LAG_ALONE: f64 = 1.5;
const LAG_NEAR: usize = 4;

// And when it has been the same at every look for this long, in
// seconds; a look comes once the lags have all been added to again.
// Nothing is believed in the first second, while the sums are over
// too little to say anything.
const LAG_SETTLES_S: f64 = 0.5;
const LAG_WARMS_S: f64 = 1.0;

// Once a lag is settled, or four seconds have gone by with none,
// fewer lags are added to at each sample: enough to notice that the
// lag has moved, which then gets the whole of the work again.
const LAGS_AT_REST: usize = 4;
const LAG_BUSY_S: f64 = 4.0;

/// How far ahead of the sound a key arrives, or behind it.
///
/// A host does not always line a side input up with the main one,
/// and the fit's taps reach a sample or two in the high bands,
/// where a hit's edge is. So the key and the sound are laid over
/// each other at every lag a hundredth of a second either way, a
/// few lags a sample in turn, each made sharp first by taking the
/// sample before from each sample, which leaves the edges and
/// drops the low notes that would smear the answer over a turn of
/// themselves.
#[derive(Debug, Clone)]
pub(crate) struct Lag {
    most: usize,
    // The sound and the key, sharpened, as far back as twice the
    // most: rings, on each side. The key's runs backward and twice
    // over, so the lags taken in turn at a sample are side by side
    // in it, newest first, and a processor can take four at once.
    sound: [Vec<f64>; 2],
    key: [Vec<f64>; 2],
    last: [[f64; 2]; 2],
    at: usize,
    // How the sound goes with the key at each lag, from the key
    // `most` late to the key `most` early, and which is next.
    sums: Vec<f64>,
    turn: usize,
    forgets: f64,
    // What the last looks said, how many in a row, and what is
    // settled on.
    said: Option<isize>,
    times: u32,
    found: isize,
    settles: u32,
    // How many samples it has heard, how many it waits before it
    // believes anything, and until when it works at full pace.
    age: usize,
    warms: usize,
    busy: usize,
    busy_for: usize,
}

impl Lag {
    pub(crate) fn new(rate: f64) -> Self {
        let most = ((LAG_S * rate) as usize).max(8);
        let ring = 2 * most + 1;
        let looks = rate * LAGS_A_SAMPLE as f64 / ring as f64;
        Self {
            most,
            sound: [vec![0.0; ring], vec![0.0; ring]],
            key: [vec![0.0; 2 * ring], vec![0.0; 2 * ring]],
            last: [[0.0; 2]; 2],
            at: 0,
            sums: vec![0.0; ring],
            turn: 0,
            forgets: (1.0 / (LAG_REMEMBERS_S * looks)).min(1.0),
            said: None,
            times: 0,
            found: 0,
            settles: (LAG_SETTLES_S * looks) as u32,
            age: 0,
            warms: (LAG_WARMS_S * rate) as usize,
            busy: (LAG_BUSY_S * rate) as usize,
            busy_for: (LAG_BUSY_S * rate) as usize,
        }
    }

    pub(crate) fn reset(&mut self) {
        for ring in self.sound.iter_mut().chain(&mut self.key) {
            ring.fill(0.0);
        }
        self.last = [[0.0; 2]; 2];
        self.at = 0;
        self.sums.fill(0.0);
        self.turn = 0;
        (self.said, self.times, self.found) = (None, 0, 0);
        (self.age, self.busy) = (0, self.busy_for);
    }

    /// How many samples ahead of the sound the key is: under
    /// nothing, behind it. Nothing until one is believed.
    pub(crate) fn found(&self) -> isize {
        self.found
    }

    /// As far as is looked, either way.
    pub(crate) fn most(&self) -> usize {
        self.most
    }

    /// One sample of the sound and of the key, both sides. True
    /// when what is found has just changed.
    #[inline(always)]
    pub(crate) fn next(&mut self, sound: [f64; 2], key: [f64; 2]) -> bool {
        let ring = self.sums.len();
        // Where the key now goes, running backward: the key `turn`
        // samples back is `turn` on from it.
        let back = ring - 1 - self.at;
        for side in 0..2 {
            self.sound[side][self.at] = sound[side] - self.last[0][side];
            let sharp = key[side] - self.last[1][side];
            self.key[side][back] = sharp;
            self.key[side][back + ring] = sharp;
        }
        self.last = [sound, key];
        // The sound `most` back, against the key from now to twice
        // that far back: the key `most` late to `most` early.
        let of_sound = if self.at >= self.most {
            self.at - self.most
        } else {
            self.at + ring - self.most
        };
        let mut looked = false;
        self.age += 1;
        let lags = if self.age < self.busy {
            LAGS_A_SAMPLE
        } else {
            LAGS_AT_REST
        };
        let (heard, forgets) = (
            [self.sound[0][of_sound], self.sound[1][of_sound]],
            self.forgets,
        );
        let mut left = lags;
        while left > 0 {
            // As many as come before the sums wrap round, abreast.
            let n = left.min(ring - self.turn);
            let from = back + self.turn;
            let keys = self.key[0][from..from + n]
                .iter()
                .zip(&self.key[1][from..from + n]);
            for (sum, (first, second)) in self.sums[self.turn..self.turn + n].iter_mut().zip(keys) {
                let goes = heard[0] * first + heard[1] * second;
                *sum += goes - forgets * *sum;
            }
            self.turn += n;
            if self.turn == ring {
                self.turn = 0;
                looked = true;
            }
            left -= n;
        }
        self.at = if self.at + 1 == ring { 0 } else { self.at + 1 };
        looked && self.look()
    }

    // Every lag has been added to again: is one of them the lag?
    fn look(&mut self) -> bool {
        // The strongest, the first of any that tie, and its strength
        // kept beside it so no sum is read twice.
        let (mut best, mut top, mut all) = (0usize, self.sums[0].abs(), 0.0f64);
        for (i, sum) in self.sums.iter().enumerate() {
            all += sum * sum;
            let strong = sum.abs();
            if strong > top {
                (best, top) = (i, strong);
            }
        }
        let mean = all / self.sums.len() as f64;
        // It must stand over the sums everywhere, which most rounds it
        // does not; only then is the best more than a few lags away,
        // either side of it, looked for.
        let stands = self.age >= self.warms && top * top > LAG_STANDS * mean && mean > 0.0;
        let believed = stands && {
            let most = |sums: &[f64]| sums.iter().fold(0.0f64, |most, sum| most.max(sum.abs()));
            let next = most(&self.sums[..best.saturating_sub(LAG_NEAR)])
                .max(most(self.sums.get(best + LAG_NEAR + 1..).unwrap_or(&[])));
            top > LAG_ALONE * next
        };
        // At `turn` the key is that many samples back against the
        // sound `most` back: early by the difference.
        let says = believed.then_some(best as isize - self.most as isize);
        // A sample either side of what is settled is the same lag:
        // the taps reach that far, and a lag of half a sample would
        // otherwise be found first one way and then the other.
        let says = match says {
            Some(lag) if self.found != 0 && lag.abs_diff(self.found) <= 1 => Some(self.found),
            says => says,
        };
        if says.is_some_and(|lag| lag != self.found) {
            self.busy = self.age + self.busy_for;
        }
        if says.is_some() && says == self.said {
            self.times = self.times.saturating_add(1);
        } else {
            (self.said, self.times) = (says, 0);
        }
        match says {
            Some(lag) if self.times >= self.settles && lag != self.found => {
                self.found = lag;
                true
            }
            _ => false,
        }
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

    // The lag found for a key that is in the sound `early` samples
    // ahead of where the sound has it (behind, under nothing), at a
    // third of its level, under noise.
    fn lag_of(key: &[f32], early: isize, turned_over: bool) -> isize {
        let n = key.len();
        let other = noise(8, n);
        let mut made = Lag::new(RATE);
        for i in 0..n {
            let at = i as isize - early;
            let within = if at >= 0 && (at as usize) < n {
                key[at as usize] as f64
            } else {
                0.0
            };
            let level = if turned_over { -0.3 } else { 0.3 };
            let sound = level * within + 0.5 * other[i] as f64;
            made.next([sound; 2], [key[i] as f64; 2]);
        }
        made.found()
    }

    // Short bursts of noise, four a second: hits.
    fn hits(n: usize) -> Vec<f32> {
        let mut noise = Noise(21);
        (0..n)
            .map(|i| {
                let t = (i % 12_000) as f64 / RATE;
                (0.8 * (-t / 0.01).exp()) as f32 * noise.next()
            })
            .collect()
    }

    // A band's sample as it was first written, a side, a tap and a
    // key at a time with each key's sides in rings of their own: what
    // the band's quicker loop is held to, to the last bit.
    struct Plainly {
        kept: [[Vec<f64>; 2]; KEYS],
        at: usize,
        sums: Vec<f64>,
        with: Vec<f64>,
        seen: Vec<f64>,
        borne: [f64; KEYS],
        made: [f64; KEYS],
        strong: f64,
        counted: f64,
    }

    impl Plainly {
        fn like(band: &Band) -> Self {
            let m = KEYS * band.taps;
            let ring = (band.taps - 1) * band.apart + 1;
            Self {
                kept: std::array::from_fn(|_| [vec![0.0; ring], vec![0.0; ring]]),
                at: 0,
                sums: vec![0.0; m * m],
                with: vec![0.0; m],
                seen: vec![0.0; m],
                borne: [0.0; KEYS],
                made: [0.0; KEYS],
                strong: 0.0,
                counted: 0.0,
            }
        }

        fn next(
            &mut self,
            band: &Band,
            keys: &[[f64; 2]; KEYS],
            sound: [f64; 2],
            now: usize,
        ) -> [[f64; 2]; KEYS] {
            let (taps, apart) = (band.taps, band.apart);
            let ring = self.kept[0][0].len();
            for (kept, key) in self.kept.iter_mut().zip(keys) {
                kept[0][self.at] = key[0];
                kept[1][self.at] = key[1];
            }
            let m = KEYS * taps;
            let mut fitted = [[0.0; 2]; KEYS];
            let adds = now.is_multiple_of(band.every);
            for side in 0..2 {
                let mut back = self.at;
                for tap in 0..taps {
                    for (key, fitted) in fitted.iter_mut().enumerate() {
                        let x = self.kept[key][side][back];
                        if adds {
                            self.seen[key * taps + tap] = x;
                        }
                        fitted[side] += band.fit[key * taps + tap] * x;
                    }
                    back = if back >= apart {
                        back - apart
                    } else {
                        back + ring - apart
                    };
                }
                if adds {
                    let fade = if side == 0 { band.forgets } else { 0.0 };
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
            for (key, fitted) in fitted.iter_mut().enumerate() {
                fitted[0] *= band.enough;
                fitted[1] *= band.enough;
                let rate = band.forgets / band.every as f64;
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
    }

    // Each row: taps, and how far apart they are.
    #[test]
    fn a_band_taken_a_tap_at_a_time_is_the_band_as_first_written_to_the_last_bit() {
        for (taps, apart) in [(2, 1), (2, 3), (4, 7), (8, 16), (16, 40), (5, 24)] {
            let mut band = Band::new(taps, apart, 44_100.0);
            let mut plainly = Plainly::like(&band);
            let key = [noise(3, 30_000), noise(5, 30_000)];
            let other = noise(7, 30_000);
            let bits = |x: [[f64; 2]; KEYS]| x.map(|k| k.map(f64::to_bits));
            for now in 0..30_000 {
                // Two keys, each a little apart on its sides, in a
                // sound that is one of them later, and something else.
                let keys = [
                    [key[0][now] as f64, 0.7 * key[0][now] as f64],
                    [key[1][now] as f64, -0.4 * key[1][now] as f64],
                ];
                let was = key[0][now.saturating_sub(apart)] as f64;
                let sound = [0.5 * was + 0.3 * other[now] as f64, 0.4 * was];
                let wanted = plainly.next(&band, &keys, sound, now);
                let got = band.next(&keys, sound);
                assert_eq!(
                    bits(got),
                    bits(wanted),
                    "{taps} taps {apart} apart, sample {now}"
                );
                if now % 61 == 0 {
                    band.solve();
                }
            }
            let same =
                |a: &[f64], b: &[f64]| a.iter().zip(b).all(|(x, y)| x.to_bits() == y.to_bits());
            assert!(same(&band.sums, &plainly.sums) && same(&band.with, &plainly.with));
            assert_eq!(band.strong.to_bits(), plainly.strong.to_bits());
            assert_eq!(band.counted.to_bits(), plainly.counted.to_bits());
            assert!(band.fit.iter().any(|t| *t != 0.0) && band.enough > 0.0);
        }
    }

    #[test]
    fn a_key_that_arrives_early_or_late_is_found_to_the_sample() {
        let key = hits(240_000);
        for early in [0isize, 1, 37, 400, -1, -23, -300] {
            assert_eq!(
                lag_of(&key, early, false),
                early,
                "a key {early} samples early"
            );
        }
        // And turned over, as a bus sometimes is.
        assert_eq!(lag_of(&key, 37, true), 37);
    }

    // The lags taken one at a time, as they were before they were
    // taken abreast: the same sums to the last bit is the test.
    fn one_at_a_time(lag: &mut Lag, key_ring: &mut [Vec<f64>; 2], sound: [f64; 2], key: [f64; 2]) {
        let ring = lag.sums.len();
        for side in 0..2 {
            lag.sound[side][lag.at] = sound[side] - lag.last[0][side];
            key_ring[side][lag.at] = key[side] - lag.last[1][side];
        }
        lag.last = [sound, key];
        let of_sound = (lag.at + ring - lag.most) % ring;
        lag.age += 1;
        let lags = if lag.age < lag.busy {
            LAGS_A_SAMPLE
        } else {
            LAGS_AT_REST
        };
        let mut looked = false;
        for _ in 0..lags {
            let of_key = (lag.at + ring - lag.turn) % ring;
            let goes = lag.sound[0][of_sound] * key_ring[0][of_key]
                + lag.sound[1][of_sound] * key_ring[1][of_key];
            lag.sums[lag.turn] += goes - lag.forgets * lag.sums[lag.turn];
            lag.turn += 1;
            if lag.turn == ring {
                lag.turn = 0;
                looked = true;
            }
        }
        lag.at = (lag.at + 1) % ring;
        if looked {
            lag.look();
        }
    }

    #[test]
    fn the_lags_taken_abreast_are_the_lags_taken_one_at_a_time_to_the_last_bit() {
        let n = 6 * RATE as usize;
        let one = hit(5, 3000.0, 20.0, 0.5, 4_000);
        let places: Vec<(&[f32], usize)> = (0..40).map(|k| (&one[..], 2_000 + k * 7_001)).collect();
        let hits = mixed(&places, n);
        let mut seed = 7u64;
        let mut noise = move || {
            seed = seed.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1);
            (seed >> 11) as f64 / (1u64 << 53) as f64 - 0.5
        };
        let (mut abreast, mut alone) = (Lag::new(RATE), Lag::new(RATE));
        let ring = alone.sums.len();
        let mut key_ring = [vec![0.0; ring], vec![0.0; ring]];
        for i in 0..n {
            let key = hits.get(i + 13).copied().unwrap_or(0.0) as f64;
            let sound = [
                hits[i] as f64 + 0.02 * noise(),
                0.5 * hits[i] as f64 + 0.02 * noise(),
            ];
            abreast.next(sound, [key, -key]);
            one_at_a_time(&mut alone, &mut key_ring, sound, [key, -key]);
            if i % 997 == 0 {
                assert!(abreast.sums == alone.sums, "the sums part at sample {i}");
            }
            // And what each look said, and how many times running.
            assert_eq!(
                (abreast.said, abreast.times, abreast.found, abreast.busy),
                (alone.said, alone.times, alone.found, alone.busy),
                "sample {i}"
            );
        }
        assert!(abreast.sums == alone.sums);
        assert_eq!(abreast.found(), alone.found());
        assert_eq!(abreast.found(), 13);
    }

    #[test]
    fn a_held_bass_note_and_a_key_that_is_not_there_say_nothing_of_a_lag() {
        // A note says the same thing at every turn of itself.
        let note = sine(55.0, 0.5, 240_000);
        assert_eq!(lag_of(&note, 37, false), 0);
        // Hits that are not in the sound at all.
        let key = hits(240_000);
        let other = noise(9, 240_000);
        let mut made = Lag::new(RATE);
        for i in 0..key.len() {
            made.next([other[i] as f64; 2], [key[i] as f64; 2]);
        }
        assert_eq!(made.found(), 0);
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
