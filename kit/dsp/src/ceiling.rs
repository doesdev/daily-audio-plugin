//! A ceiling the sound never passes (`docs/limiter.md`, "How the
//! ceiling is held").
//!
//! Each sample wants a gain: the most that keeps it under the
//! ceiling, and with true peak on, whatever the wave reaches between
//! it and its neighbours as well. The gain used is the least wanted
//! anywhere in the next `look` samples, then a running mean of that,
//! then a running mean of the mean, the two as long together as the
//! lookahead and two over (Hämäläinen, 2002). Every number in both
//! means for a sample was taken over a stretch that holds that sample,
//! and a mean of numbers at or under a mark is at or under it: so the
//! gain never stands over what any sample wants, falls over the whole
//! lookahead before a peak and rises as fast after it, and nothing
//! overshoots. Both sides take the one gain, so the picture between
//! them does not move, unless they are let part (`Ceiling::set_link`):
//! then each has its own, which never stands over what that side wants,
//! so it holds the same way. A last clamp is counted, and the tests fail if
//! it ever acts.
//!
//! True peak. What the wave does between the samples is read on a
//! copy filled in eight times over, through a filter that passes
//! everything to 96% of the way to the top of the rate, with a
//! parabola through the highest three points. Sound nearer the top
//! than that cannot be read by any filter of a length worth having:
//! noise clipped to its sign read 0.85 dB short with 128 taps to a
//! point, and 0.57 with 256. So with true peak on, what lies there is
//! taken off first, by a filter that passes all to 92% of the way and
//! is 100 dB down from 96% (20.3 and 21.2 kHz at 44.1 kHz; at double
//! rates and over, from 20 to 24 kHz, which needs a reading an eighth as
//! long), and the
//! ceiling is held 0.01 dB under what was set, for what the reading
//! can still miss (0.003 dB at most, measured). The standard meter's
//! own short reading (`Loudness::true_peak`) is taken beside it, since
//! a filter that short reads sound near the top higher than it is (a
//! sweep to the top of the rate 0.08 dB over), and a ceiling a meter
//! shows passed is passed for whoever reads it. So is the reading of
//! the filter the standard itself prints, which is higher still: 0.21
//! dB on a held tone, 0.27 on noise. The top taken off also keeps
//! anything the moving gain adds from folding: it has 4% of the band
//! to spread into. The delay is the two filters' and the lookahead,
//! told by `delay`.
//!
//! Everything is allocated in `new`; `next` only does arithmetic.

use crate::bands::bessel;
use crate::dot;
use crate::loudness::{TAPS as STANDARD_TAPS, standard_fills};

/// Left under the ceiling with true peak on, in dB, for what the
/// reading between the samples can still miss.
pub const CEILING_MARGIN_DB: f32 = 0.01;

// Points read between each two samples with true peak on.
const POINTS: usize = 8;
// The reading's taps for each point, and the filter that takes off the
// top: how far it reaches either side and where it cuts, as a share of
// the way to the top of the rate. At ordinary rates the top is taken
// off from 92% of the way up, which is 20.3 kHz at 44.1. At double rates
// and over, everything from 22 kHz is: nobody hears it, what is left is
// a quarter of the band or less, and a reading of a sound that narrow
// needs a sixteenth of the taps (`Design::at`).
const READ_TAPS: usize = 128;
const READ_TAPS_DOUBLE: usize = 16;
const TOP_HALF: usize = 160;
const TOP_CUT: f64 = 0.94;
const DOUBLE_RATES: f32 = 64_000.0;
const DOUBLE_CUT_HZ: f64 = 22_000.0;
const DOUBLE_WIDTH_HZ: f64 = 4_000.0;
// The most a reading's window is, halved.
const MOST_HALF: usize = READ_TAPS / 2;

// The sizes of the two filters at a rate.
#[derive(Clone, Copy)]
struct Design {
    top_half: usize,
    top_cut: f64,
    read_taps: usize,
}

impl Design {
    // The design of the plain rates, at any rate: for a render.
    fn finest() -> Self {
        Self {
            top_half: TOP_HALF,
            top_cut: TOP_CUT,
            read_taps: READ_TAPS,
        }
    }

    fn at(rate: f32) -> Self {
        if rate <= DOUBLE_RATES {
            return Self {
                top_half: TOP_HALF,
                top_cut: TOP_CUT,
                read_taps: READ_TAPS,
            };
        }
        // As long as a Kaiser window needs for 100 dB over the width,
        // in eights so it sums by eights.
        let taps = (100.0 - 8.0) / (2.285 * std::f64::consts::TAU * DOUBLE_WIDTH_HZ / rate as f64);
        Self {
            top_half: ((taps / 2.0).ceil() as usize).div_ceil(8) * 8,
            top_cut: DOUBLE_CUT_HZ / (rate as f64 / 2.0),
            read_taps: READ_TAPS_DOUBLE,
        }
    }
}
// Kaiser windows: 100 dB for the top's filter, 80 for the reading.
const TOP_BETA: f64 = 10.06;
const READ_BETA: f64 = 8.0;
// With true peak off, the ceiling is held this little under what was
// set, so no rounding on the way out can put a sample over it.
const ROUNDING: f64 = 1e-9;

// The latest samples of one signal, kept twice over so the last `len`
// are always side by side, oldest first.
#[derive(Clone)]
struct Kept {
    buf: Vec<f32>,
    at: usize,
}

impl Kept {
    fn new(len: usize) -> Self {
        Self {
            buf: vec![0.0; 2 * len],
            at: 0,
        }
    }

    #[inline]
    fn push(&mut self, x: f32) {
        let len = self.buf.len() / 2;
        self.buf[self.at] = x;
        self.buf[self.at + len] = x;
        self.at = if self.at + 1 == len { 0 } else { self.at + 1 };
    }

    #[inline]
    fn recent(&self) -> &[f32] {
        let len = self.buf.len() / 2;
        &self.buf[self.at..self.at + len]
    }

    fn clear(&mut self) {
        self.buf.fill(0.0);
        self.at = 0;
    }
}

// A running mean of the last `len` numbers, in doubles and summed
// again from scratch each time round so it cannot drift.
#[derive(Clone)]
struct Mean {
    ring: Vec<f64>,
    at: usize,
    sum: f64,
}

impl Mean {
    fn new(len: usize) -> Self {
        Self {
            ring: vec![1.0; len],
            at: 0,
            sum: len as f64,
        }
    }

    #[inline]
    fn next(&mut self, x: f64) -> f64 {
        self.sum += x - self.ring[self.at];
        self.ring[self.at] = x;
        self.at += 1;
        if self.at == self.ring.len() {
            self.at = 0;
            self.sum = self.ring.iter().sum();
        }
        self.sum / self.ring.len() as f64
    }

    fn clear(&mut self) {
        self.ring.fill(1.0);
        (self.at, self.sum) = (0, self.ring.len() as f64);
    }

    fn take(&mut self, from: &Self) {
        self.ring.copy_from_slice(&from.ring);
        (self.at, self.sum) = (from.at, from.sum);
    }
}

// The least of the last `len` numbers, by a queue that holds only
// those that could still be the least: what it costs does not grow
// with the length.
#[derive(Clone)]
struct Least {
    ring: Vec<(u64, f64)>,
    head: usize,
    count: usize,
    len: u64,
    seen: u64,
}

impl Least {
    fn new(len: usize) -> Self {
        Self {
            ring: vec![(0, 1.0); len],
            head: 0,
            count: 0,
            len: len as u64,
            seen: 0,
        }
    }

    #[inline]
    fn next(&mut self, x: f64) -> f64 {
        let size = self.ring.len();
        // The front leaves once it would be older than the window,
        // before the newest comes in, so there is always room.
        if self.count > 0 && self.seen - self.ring[self.head].0 >= self.len {
            self.head = if self.head + 1 == size {
                0
            } else {
                self.head + 1
            };
            self.count -= 1;
        }
        // Those at the back that are no less than the newest can never
        // be the least again.
        while self.count > 0 {
            let back = (self.head + self.count - 1) % size;
            if self.ring[back].1 < x {
                break;
            }
            self.count -= 1;
        }
        self.ring[(self.head + self.count) % size] = (self.seen, x);
        self.count += 1;
        self.seen += 1;
        self.ring[self.head].1
    }

    fn clear(&mut self) {
        (self.head, self.count, self.seen) = (0, 0, 0);
    }

    fn take(&mut self, from: &Self) {
        self.ring.copy_from_slice(&from.ring);
        (self.head, self.count, self.seen) = (from.head, from.count, from.seen);
    }
}

// How long the slow gain takes to come back when no release is told,
// and over how long what is being taken on the whole is counted, in ms.
const SLOW_BACK_MS: f32 = 10.0;
// A bass has to be held through each of its waves, or the gain draws
// them: this much slower where the sound is little else than one. That
// costs level on everything else, so it comes in only as what is under
// `BASS_HZ` goes from the first of these shares of the sound's power to
// the second, over `BASS_MS`.
const BASS_BACK_MS: f32 = 60.0;
const BASS_HZ: f64 = 220.0;
const BASS_SHARES: [f64; 2] = [0.85, 0.97];
const BASS_MS: f32 = 50.0;
const WHOLE_MS: f32 = 100.0;
// The quick gain has this share of the lookahead, and the slow one what
// is left of it. But a gain with fewer samples to turn in than this
// reaches into the top of the band, where what it adds is read wrong
// between the samples: so of a short lookahead the quick one has up to
// half, and where half is not enough there is no room for two gains.
const QUICK_LOOK: usize = 3;
const FEW: usize = 32;
/// Left under the ceiling besides `CEILING_MARGIN_DB` where one gain has
/// so few samples, or the quick one of two no more than that: at half a
/// millisecond the hardest noise went 0.005 dB over without it, and a
/// square wave held by two gains at one and a half went 0.006.
const FEW_MARGIN_DB: f32 = 0.01;
// How fast the gain goes over from one way to the other, in ms.
const GOES_OVER_MS: f32 = 5.0;

// A gain this near to none is none, as a logarithm: 180 dB under.
const NOTHING: f64 = 1e-9;

/// How the gain comes back up after it has been held down
/// (`docs/limiter.md`, "Release"). With none set it comes back as fast
/// as it fell, over the lookahead. With one there are two gains: a
/// slow one that sinks towards what is wanted over `after_ms` and
/// comes back over `slow_ms`, and the one used, which falls at once
/// and comes back over `fast_ms` as far as the slow one stands, then
/// with it. A strike hardly moves the slow gain, so it is let go at
/// once; a loud stretch takes it down, and is let go slowly, not
/// pumped by every wave of its bass. Each time is the time to cover
/// all but 1/e of the way. `after_ms` far longer than anything played
/// leaves the fast speed alone; `fast_ms` the same as `slow_ms` leaves
/// one speed.
///
/// With `follows` there is one gain and its pace follows the sound,
/// anywhere from `fast_ms` to `slow_ms`: by how much of what is taken
/// now has been taken on the whole over the last `after_ms`. A lone peak
/// is nearly all of its own and is let go at once; one on top of a loud
/// stretch is let go at once as far as the stretch, and slowly from
/// there; a bass that takes the gain down at every turn is soon held
/// between its turns. `Release::FOLLOWS` is the kit's own.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Release {
    pub fast_ms: f32,
    pub slow_ms: f32,
    pub after_ms: f32,
    pub follows: bool,
}

impl Release {
    /// The kit's own release that follows the sound
    /// (`docs/limiter.md`, "A release that follows the sound", which
    /// has what it was chosen by).
    pub const FOLLOWS: Self = Self {
        fast_ms: 3.0,
        slow_ms: 200.0,
        after_ms: 800.0,
        follows: true,
    };
}

// A release as `next` uses it: the share of the way taken each sample
// by the gain coming back fast, by the slow gain coming back, and by
// the slow gain sinking.
#[derive(Clone, Copy)]
struct Back {
    fast: f64,
    slow: f64,
    sink: f64,
    // For one that follows the sound: a sample as a share of the fast
    // time, and how many times as long the slow one is, as a logarithm.
    follows: Option<[f64; 2]>,
}

// Two gains this near are one: 120 dB under the sound.
const ALIKE: f64 = 1e-6;

// How many samples a pace that follows the sound is worked out for at a
// time: a third of a millisecond, in which it cannot have gone far.
const PACE_EVERY: u32 = 16;

// Nearer than this to what is wanted is there: a part in a thousand
// million, which is nothing heard, and without it a gain coming back
// to one would get nearer for ever and never arrive.
const ARRIVED: f64 = 1e-9;

// What turns the gain each sample wants into the one it gets: for both
// sides together, or for one.
#[derive(Clone)]
struct Ride {
    least: Least,
    first: Mean,
    second: Mean,
    // With a release: the gain it holds, and its slow gain, or for one
    // that follows the sound what has been taken on the whole.
    held: f64,
    slow: f64,
    // The pace of one that follows, and how long until it is next
    // worked out.
    pace: f64,
    due: u32,
}

impl Ride {
    fn new(look: usize) -> Self {
        let first = look / 2 + 1;
        Self {
            least: Least::new(look + 1),
            first: Mean::new(first),
            second: Mean::new(look + 2 - first),
            held: 1.0,
            slow: 1.0,
            pace: 1.0,
            due: 0,
        }
    }

    fn clear(&mut self) {
        self.least.clear();
        self.first.clear();
        self.second.clear();
        self.start(1.0);
    }

    // The release starts from where the gain is.
    fn start(&mut self, gain: f64) {
        (self.held, self.slow) = (gain, gain);
        (self.pace, self.due) = (1.0, 0);
    }

    // As `from` stands, with nothing allocated.
    fn take(&mut self, from: &Self) {
        self.least.take(&from.least);
        self.first.take(&from.first);
        self.second.take(&from.second);
        (self.held, self.slow) = (from.held, from.slow);
        (self.pace, self.due) = (from.pace, from.due);
    }

    #[inline]
    fn next(&mut self, back: Option<Back>, want: f64) -> f64 {
        let gain = self.smoothed(want);
        self.let_go(back, gain)
    }

    // The gain the lookahead gives, which falls over all of it and
    // rises as fast.
    #[inline]
    fn smoothed(&mut self, want: f64) -> f64 {
        self.second.next(self.first.next(self.least.next(want)))
    }

    #[inline]
    fn let_go(&mut self, back: Option<Back>, gain: f64) -> f64 {
        match back {
            None => gain,
            Some(back) => match back.follows {
                None => self.released(back, gain),
                Some(paces) => self.following(back, paces, gain),
            },
        }
    }

    // The gain with a release: down at once to what the lookahead
    // gives, and back up no faster than the release, never past what
    // the lookahead gives. It comes back fast towards the slow gain,
    // and no slower than the slow gain itself comes back, so once the
    // two meet they rise together.
    #[inline]
    fn released(&mut self, back: Back, wanted: f64) -> f64 {
        self.slow += match wanted < self.slow {
            true => (wanted - self.slow) * back.sink,
            false => (1.0 - self.slow) * back.slow,
        };
        if wanted <= self.held {
            self.held = wanted;
            return wanted;
        }
        let fast = self.held + (self.slow - self.held) * back.fast;
        let slow = self.held + (1.0 - self.held) * back.slow;
        self.rise(fast.max(slow), wanted)
    }

    // And with one that follows the sound. What has been taken on the
    // whole is a running mean of what this gain itself took, so a bass
    // that keeps it down between its turns slows it further, until it
    // is held.
    #[inline]
    fn following(&mut self, back: Back, [step, longer]: [f64; 2], wanted: f64) -> f64 {
        self.slow += (self.held - self.slow) * back.sink;
        if self.due == 0 {
            self.due = PACE_EVERY;
            let share = (1.0 - self.slow) / (1.0 - self.held).max(ARRIVED);
            let slower = (longer * share.clamp(0.0, 1.0)).exp();
            self.pace = 1.0 - (-step / slower).exp();
        }
        self.due -= 1;
        if wanted <= self.held {
            self.held = wanted;
            return wanted;
        }
        self.rise(self.held + (1.0 - self.held) * self.pace, wanted)
    }

    #[inline]
    fn rise(&mut self, up: f64, wanted: f64) -> f64 {
        self.held = match up >= wanted - ARRIVED {
            true => wanted,
            false => up,
        };
        self.held
    }
}

// How far a sound is a bass and nothing else, 0 to 1.
#[derive(Clone)]
struct Bassy {
    // Two poles at `BASS_HZ`: b0, a1, a2, and what each side has in it.
    low: [f64; 3],
    kept: [[f64; 2]; 2],
    // And how far what it has just let through stands from nought.
    reach: [f64; 2],
    pace: f64,
    under: f64,
    all: f64,
}

impl Bassy {
    fn new(rate: f32) -> Self {
        let turn = std::f64::consts::TAU * BASS_HZ / rate as f64;
        let (cos, alpha) = (turn.cos(), turn.sin() * std::f64::consts::FRAC_1_SQRT_2);
        let a0 = 1.0 + alpha;
        Self {
            low: [(1.0 - cos) / 2.0 / a0, -2.0 * cos / a0, (1.0 - alpha) / a0],
            kept: [[0.0; 2]; 2],
            pace: 1.0 - (-1.0 / (BASS_MS as f64 * 0.001 * rate as f64)).exp(),
            reach: [0.0; 2],
            under: 0.0,
            all: 0.0,
        }
    }

    fn clear(&mut self) {
        (self.kept, self.under, self.all) = ([[0.0; 2]; 2], 0.0, 0.0);
        self.reach = [0.0; 2];
    }

    #[inline]
    fn next(&mut self, sound: [f32; 2]) -> f64 {
        let [b0, a1, a2] = self.low;
        // Never quite nought, so that silence is not worked out in
        // numbers too small to be worked with fast.
        let (mut under, mut all) = (1e-24, 1e-12);
        let sides = self.kept.iter_mut().zip(&mut self.reach);
        for (x, (kept, reach)) in sound.into_iter().zip(sides) {
            let x = x as f64 + 1e-20;
            let low = b0 * x + kept[0];
            *kept = [2.0 * b0 * x - a1 * low + kept[1], b0 * x - a2 * low];
            *reach = low.abs();
            under += low * low;
            all += x * x;
        }
        self.under += (under - self.under) * self.pace;
        self.all += (all - self.all) * self.pace;
        let [from, to] = BASS_SHARES;
        ((self.under / self.all - from) / (to - from)).clamp(0.0, 1.0)
    }
}

// The slow gain of two, for one side.
#[derive(Clone)]
struct Slow {
    ride: Ride,
    // The same for the bass by itself, and the least that has been over
    // for `WHOLE_MS`.
    bass: Ride,
    least: Least,
    // What is being taken, let go slowly, and what has been on the
    // whole, both as logarithms.
    taken: f64,
    whole: f64,
}

impl Slow {
    fn new(rate: f32, look: usize) -> Self {
        let long = (WHOLE_MS * 0.001 * rate) as usize;
        Self {
            ride: Ride::new(look),
            bass: Ride::new(look),
            least: Least::new(long.max(1)),
            taken: 0.0,
            whole: 0.0,
        }
    }

    fn clear(&mut self) {
        self.ride.clear();
        self.bass.clear();
        self.least.clear();
        (self.taken, self.whole) = (0.0, 0.0);
    }

    // What the `bass` by itself asks for, or what has been over without
    // a break, or as much of `want` as has been taken on the whole,
    // whichever is most. So what is held is this gain's, and the quick
    // one does not bend it, and a hit on top is the quick one's: what is
    // under a hit is not turned down for longer than it lasts. Where there
    // is little but bass (`held`), never less than has been taken on the
    // whole: between one wave and the next it stays where it is.
    #[inline]
    fn next(&mut self, back: Back, paces: [f64; 3], held: f64, [want, bass]: [f64; 2]) -> f64 {
        let now = -self.ride.smoothed(want).ln();
        let least = self.least.next(now);
        // The bass by itself comes a little after the peaks it makes, so
        // what it asks for is remembered whole and only then cut to `now`.
        let low = (-self.bass.smoothed(bass).ln()).max(least);
        let [whole, own, slow] = paces;
        let slowly = own + (slow - own) * held;
        self.whole += (self.taken - self.whole) * whole;
        // Not on for ever towards a nought it never reaches, in numbers
        // too small to be worked with fast.
        if self.whole < NOTHING {
            self.whole = 0.0;
        }
        self.taken = match low > self.taken {
            true => low,
            false if self.taken < NOTHING => low,
            false => self.taken + (low - self.taken) * slowly,
        };
        let share = low.max(self.whole).min(now).max(self.whole * held);
        self.ride.let_go(Some(back), (-share).exp())
    }
}

// Two gains in a row (`Ceiling::set_two`): the slow one first, and then
// a quick one that is worked out from what the slow one leaves over, so
// what holds the ceiling is the quick one, by the same construction as
// one gain alone.
#[derive(Clone)]
struct Pair {
    slows: [Slow; 2],
    quicks: [Ride; 2],
    // What each side reaches, waiting for its slow gain; and the slow
    // gain, waiting for the quick one.
    highs: [Vec<f32>; 2],
    high_at: usize,
    leads: [Vec<f64>; 2],
    lead_at: usize,
    bassy: Bassy,
    // How the slow gain comes back when nothing is told, and the paces
    // of what is taken on the whole and of its coming back, by itself
    // and under a bass.
    own: Back,
    paces: [f64; 3],
}

impl Pair {
    fn new(rate: f32, look: usize) -> Self {
        let quick = (look / QUICK_LOOK).max(FEW.min(look / 2)).max(1);
        let slow = look - quick;
        let share = |ms: f32| 1.0 - (-1.0 / (ms as f64 * 0.001 * rate as f64)).exp();
        let back = share(SLOW_BACK_MS);
        Self {
            slows: [Slow::new(rate, slow), Slow::new(rate, slow)],
            quicks: [Ride::new(quick), Ride::new(quick)],
            highs: [vec![0.0; slow], vec![0.0; slow]],
            high_at: 0,
            leads: [vec![1.0; quick], vec![1.0; quick]],
            lead_at: 0,
            own: Back {
                fast: back,
                slow: back,
                sink: back,
                follows: None,
            },
            bassy: Bassy::new(rate),
            paces: [share(WHOLE_MS), back, share(BASS_BACK_MS)],
        }
    }

    fn clear(&mut self) {
        self.slows.iter_mut().for_each(Slow::clear);
        self.bassy.clear();
        self.quicks.iter_mut().for_each(Ride::clear);
        self.highs.iter_mut().for_each(|h| h.fill(0.0));
        self.leads.iter_mut().for_each(|l| l.fill(1.0));
        (self.high_at, self.lead_at) = (0, 0);
    }

    #[inline]
    fn next(
        &mut self,
        sound: [f32; 2],
        highest: [f32; 2],
        target: f64,
        links: [f64; 2],
        back: Option<Back>,
    ) -> [f64; 2] {
        let back = back.unwrap_or(self.own);
        let held = self.bassy.next(sound);
        let wants = linked(highest.map(|high| wanted(target, high as f64)), links[0]);
        let basses = linked(
            self.bassy.reach.map(|reach| wanted(target, reach)),
            links[0],
        );
        let (high_at, lead_at) = (self.high_at, self.lead_at);
        let mut slow = [1.0f64; 2];
        let mut own = [1.0f64; 2];
        for side in 0..2 {
            slow[side] = self.slows[side].next(back, self.paces, held, [wants[side], basses[side]]);
            let high = std::mem::replace(&mut self.highs[side][high_at], highest[side]);
            own[side] = wanted(target, high as f64 * slow[side]);
        }
        let wants = linked(own, links[1]);
        let mut gains = [1.0f64; 2];
        for side in 0..2 {
            let quick = self.quicks[side].smoothed(wants[side]);
            let lead = std::mem::replace(&mut self.leads[side][lead_at], slow[side]);
            gains[side] = lead * quick;
        }
        let round = |at: usize, len: usize| if at + 1 == len { 0 } else { at + 1 };
        self.high_at = round(high_at, self.highs[0].len());
        self.lead_at = round(lead_at, self.leads[0].len());
        gains
    }
}

// The gain that keeps `highest` at `target`.
#[inline]
fn wanted(target: f64, highest: f64) -> f64 {
    match highest > target {
        true => target / highest,
        false => 1.0,
    }
}

// What each side wants, brought `link` of the way, in decibels, to what
// the two together want: never more than it wants for itself.
#[inline]
fn linked(own: [f64; 2], link: f64) -> [f64; 2] {
    let least = own[0].min(own[1]);
    own.map(|own| match own > least {
        true if link >= 1.0 => least,
        true if link <= 0.0 => own,
        true => own * (least / own).powf(link),
        false => own,
    })
}

#[derive(Clone)]
pub struct Ceiling {
    rate: f32,
    look: usize,
    true_peak: bool,
    target: f64,
    // The filter that takes off the top, and each side's latest.
    // Folded: the filter is the same either side of its middle, so each
    // tap is summed once with the two samples it meets added first.
    design: Design,
    top: Vec<f32>,
    top_middle: f32,
    tops: [Kept; 2],
    folded: Vec<f32>,
    // The reading: for each point between two samples but the first,
    // its taps, oldest sample's first; each side's latest after the
    // top's filter; the last point of the stretch before; and the
    // highest of the stretch before, of each side.
    read: Vec<f32>,
    // The short readings a meter takes: this kit's own past its first
    // point, and the four the standard prints. Each is as good as two,
    // itself and the one that reads the same taps backwards.
    short: Vec<Short>,
    reads: [Kept; 2],
    last_point: [f32; 2],
    last_stretch: [f32; 2],
    // The sound, waiting for its gain.
    waiting: [Vec<f32>; 2],
    wait_at: usize,
    // Both sides' gain, or the left's while they are apart and the
    // right's own.
    rides: [Ride; 2],
    // How far the sides are held together, 1 for one gain; whether each
    // is worked out for itself; and how long they have been asked to be
    // together since.
    link: f64,
    apart: bool,
    together: usize,
    // Two gains in place of one, how far the quick one of them holds the
    // sides together, and for a while after it is asked for or put away:
    // for how many samples yet both ways are worked out, and whether the
    // gain is still on its way over.
    pair: Pair,
    two: bool,
    strikes: f64,
    both: usize,
    going_over: bool,
    begun: bool,
    over: f64,
    now: [f64; 2],
    gains: [f32; 2],
    clamped: u32,
    ceiling: f32,
    back: Option<Back>,
}

impl Ceiling {
    /// A ceiling at full scale that looks `look_ms` ahead, holding the
    /// true peak or the samples. Allocates.
    pub fn new(rate: f32, look_ms: f32, true_peak: bool) -> Self {
        Self::designed(rate, look_ms, true_peak, Design::at(rate))
    }

    /// For a render, which has no hurry: at 88.2 kHz and over the
    /// design of the plain rates, the top taken off over 92% of the way
    /// up and not over 22 kHz, each point between the samples read with
    /// 128 taps and not 16. Later, and dearer, for it.
    pub fn finest(rate: f32, look_ms: f32, true_peak: bool) -> Self {
        Self::designed(rate, look_ms, true_peak, Design::finest())
    }

    fn designed(rate: f32, look_ms: f32, true_peak: bool, design: Design) -> Self {
        let look = ((look_ms * 0.001 * rate).round() as usize).max(2);
        let waits = look.max(1);
        let mut ceiling = Self {
            rate,
            look,
            true_peak,
            target: 1.0,
            design,
            top: top_taps(design),
            top_middle: top_middle(design),
            tops: [
                Kept::new(2 * design.top_half + 1),
                Kept::new(2 * design.top_half + 1),
            ],
            folded: vec![0.0; design.top_half],
            read: read_taps(design),
            short: short_readings(rate),
            reads: [Kept::new(design.read_taps), Kept::new(design.read_taps)],
            last_point: [0.0; 2],
            last_stretch: [0.0; 2],
            waiting: [vec![0.0; waits], vec![0.0; waits]],
            wait_at: 0,
            rides: [Ride::new(look), Ride::new(look)],
            link: 1.0,
            apart: false,
            together: 0,
            pair: Pair::new(rate, look),
            two: false,
            strikes: 1.0,
            both: 0,
            going_over: false,
            begun: false,
            over: 1.0 - (-1.0 / (GOES_OVER_MS as f64 * 0.001 * rate as f64)).exp(),
            now: [1.0; 2],
            gains: [1.0; 2],
            clamped: 0,
            ceiling: 1.0,
            back: None,
        };
        ceiling.set_ceiling(1.0);
        ceiling
    }

    /// The ceiling, as a gain: 1 is full scale. Held for every sample
    /// that arrives from now on.
    pub fn set_ceiling(&mut self, linear: f32) {
        self.ceiling = linear;
        self.target = match self.true_peak {
            true => {
                let few = match self.look < QUICK_LOOK * FEW {
                    true => FEW_MARGIN_DB,
                    false => 0.0,
                };
                linear as f64 * 10f64.powf(-(CEILING_MARGIN_DB + few) as f64 / 20.0)
            }
            false => linear as f64 * (1.0 - ROUNDING),
        };
    }

    /// How the gain comes back, or `None` for as fast as it fell,
    /// which is how a ceiling starts. Never louder for it: the gain
    /// with a release is at or under the gain without at every sample,
    /// so the ceiling holds as it did, and the delay is the same.
    pub fn set_release(&mut self, release: Option<Release>) {
        let share = |ms: f32| match ms > 0.0 {
            true => 1.0 - (-1.0 / (ms as f64 * 0.001 * self.rate as f64)).exp(),
            false => 1.0,
        };
        self.back = release.map(|r| Back {
            fast: share(r.fast_ms),
            slow: share(r.slow_ms),
            sink: share(r.after_ms),
            follows: r.follows.then(|| {
                let fast = r.fast_ms.max(0.1);
                [
                    1.0 / (fast as f64 * 0.001 * self.rate as f64),
                    (r.slow_ms.max(fast) as f64 / fast as f64).ln(),
                ]
            }),
        });
        for (ride, gain) in self.rides.iter_mut().zip(self.gains) {
            ride.start(gain as f64);
        }
        for slow in &mut self.pair.slows {
            let gain = slow.ride.held;
            slow.ride.start(gain);
        }
    }

    /// Two gains in place of one, which is how a ceiling starts. A slow
    /// one takes what the bass is over by itself, and all of what has
    /// been over for a tenth of a second, and looks over two thirds of
    /// the lookahead; a quick one takes the rest over the last third.
    /// What stands under a strike is then turned down only while it
    /// lands, and what is loud all the time is left to the slow one. That comes back over 10 ms, or 60 under a sound that is
    /// a bass and little else, which it is held steady through
    /// (`docs/limiter.md`, "Two gains"). `set_link` is then how
    /// the slow one holds the sides, `set_strikes` the quick one, and
    /// `set_release` how the slow one comes back. The delay is the same and it can be moved as it plays: the
    /// ceiling holds all the while. A lookahead under 64 samples, a
    /// millisecond and a half, has no room for two and stays with one.
    pub fn set_two(&mut self, two: bool) {
        let two = two && self.look >= 2 * FEW;
        if two == self.two {
            return;
        }
        self.two = two;
        // Asked back before the last change was done: both ways are
        // worked out already, and both are finished as they were.
        if self.both > 0 {
            return;
        }
        match two {
            true => self.pair.clear(),
            false => {
                self.rides.iter_mut().for_each(Ride::clear);
                (self.apart, self.together) = (self.link < 1.0, 0);
            }
        }
        if !self.begun {
            return;
        }
        // By then nothing in the new way is from before it was asked for.
        self.both = 3 * self.look + 8;
        self.going_over = true;
    }

    /// With two gains, how far the quick one holds the sides together,
    /// as `set_link` has it: 1 as it starts.
    pub fn set_strikes(&mut self, amount: f32) {
        self.strikes = f64::from(amount.clamp(0.0, 1.0));
    }

    /// How far the two sides are held together, from 1, one gain for
    /// both, which is how a ceiling starts, to 0, each its own. Between
    /// them the side that wants less taken gives that much of what the
    /// other wants, in decibels. No side is ever given more than it
    /// wants, so the ceiling holds at any of them, and it can be moved
    /// as it plays. Apart, a peak on one side pulls the picture towards
    /// the other for as long as it is held; together, it turns both down.
    pub fn set_link(&mut self, amount: f32) {
        let amount = f64::from(amount.clamp(0.0, 1.0));
        if amount == self.link {
            return;
        }
        self.link = amount;
        if self.link < 1.0 && !self.apart {
            let [both, right] = &mut self.rides;
            right.take(both);
            self.apart = true;
        }
        self.together = 0;
    }

    /// How late what comes out is, in samples, always: the plugin
    /// tells its host this and makes whatever it mixes with wait as
    /// long.
    pub fn delay(&self) -> usize {
        match self.true_peak {
            true => self.design.top_half + self.design.read_taps / 2 + self.look,
            false => self.look,
        }
    }

    /// Forgets the sound, not the settings.
    pub fn reset(&mut self) {
        self.tops.iter_mut().for_each(Kept::clear);
        self.reads.iter_mut().for_each(Kept::clear);
        (self.last_point, self.last_stretch) = ([0.0; 2], [0.0; 2]);
        self.waiting.iter_mut().for_each(|w| w.fill(0.0));
        self.wait_at = 0;
        self.rides.iter_mut().for_each(Ride::clear);
        self.apart = self.link < 1.0;
        self.pair.clear();
        (self.both, self.going_over, self.now) = (0, false, [1.0; 2]);
        self.begun = false;
        (self.gains, self.clamped) = ([1.0; 2], 0);
    }

    /// The gain on what last came out: 1 is none. With the sides apart,
    /// the lower of the two.
    pub fn gain(&self) -> f32 {
        self.gains[0].min(self.gains[1])
    }

    /// The left's gain and the right's.
    pub fn gains(&self) -> [f32; 2] {
        self.gains
    }

    /// How many samples the last clamp has caught since the start.
    /// Nought, always, or the ceiling has a fault.
    pub fn clamped(&self) -> u32 {
        self.clamped
    }

    /// One sample of each side in, and one of each out, `delay()`
    /// samples late.
    #[inline]
    pub fn next(&mut self, left: f32, right: f32) -> (f32, f32) {
        let finite = |x: f32| if x.is_finite() { x } else { 0.0 };
        let (left, right) = (finite(left), finite(right));
        let (now, highest) = match self.true_peak {
            true => self.read_between(left, right),
            false => ([left, right], [left.abs(), right.abs()]),
        };
        self.begun = true;
        let gains = match self.going_over {
            true => self.go_over(now, highest),
            false if self.two => self.in_two(now, highest),
            false => self.in_one(highest),
        };
        let at = self.wait_at;
        let sound = [self.waiting[0][at], self.waiting[1][at]];
        (self.waiting[0][at], self.waiting[1][at]) = (now[0], now[1]);
        self.wait_at = if at + 1 == self.waiting[0].len() {
            0
        } else {
            at + 1
        };
        self.now = gains;
        self.gains = gains.map(|gain| gain as f32);
        let ceiling = self.ceiling;
        let mut out = [0.0f32; 2];
        for ((o, s), gain) in out.iter_mut().zip(sound).zip(gains) {
            let v = (s as f64 * gain) as f32;
            *o = match v.abs() > ceiling {
                true => {
                    self.clamped += 1;
                    v.clamp(-ceiling, ceiling)
                }
                false => v,
            };
        }
        (out[0], out[1])
    }

    #[inline]
    fn in_one(&mut self, highest: [f32; 2]) -> [f64; 2] {
        match self.apart {
            false => {
                let want = wanted(self.target, highest[0].max(highest[1]) as f64);
                [self.rides[0].next(self.back, want); 2]
            }
            true => self.each(highest),
        }
    }

    #[inline]
    fn in_two(&mut self, sound: [f32; 2], highest: [f32; 2]) -> [f64; 2] {
        let links = [self.link, self.strikes];
        self.pair
            .next(sound, highest, self.target, links, self.back)
    }

    // From one way to the other. The way it was holds what is already
    // inside, so until the new one has seen all it is to hold the lower
    // of the two is used; and the gain never jumps up, but goes.
    fn go_over(&mut self, sound: [f32; 2], highest: [f32; 2]) -> [f64; 2] {
        let mut there = self.both == 0;
        let to = match self.both > 0 {
            true => {
                self.both -= 1;
                let (one, two) = (self.in_one(highest), self.in_two(sound, highest));
                [one[0].min(two[0]), one[1].min(two[1])]
            }
            false if self.two => self.in_two(sound, highest),
            false => self.in_one(highest),
        };
        for side in 0..2 {
            let from = self.now[side];
            let near = to[side] - from < ALIKE;
            self.now[side] = match near {
                true => to[side],
                false => from + (to[side] - from) * self.over,
            };
            there &= near;
        }
        self.going_over = !there;
        self.now
    }

    // Each side's gain: what it wants, brought `link` of the way to what
    // the two together want. Asked to be together again they are worked
    // out apart until nothing of the time apart is left in either, and
    // then as one.
    #[inline]
    fn each(&mut self, highest: [f32; 2]) -> [f64; 2] {
        let link = self.link;
        let wants = linked(highest.map(|high| wanted(self.target, high as f64)), link);
        let back = self.back;
        let [left, right] = &mut self.rides;
        let gains = [left.next(back, wants[0]), right.next(back, wants[1])];
        if link >= 1.0 {
            self.together += 1;
            // By then they want the same, so all that is left is how far
            // each has come back: the right goes over to the left's the
            // first time the two are at one place.
            let near = (gains[0] - gains[1]).abs() < ALIKE;
            self.apart = !(near && self.together > 2 * self.look + 4);
        }
        gains
    }

    // The top taken off each side, and the highest its wave reaches
    // either side of the sample half the reading's length back, which
    // is the one returned.
    #[inline]
    fn read_between(&mut self, left: f32, right: f32) -> ([f32; 2], [f32; 2]) {
        let mut now = [0.0f32; 2];
        let mut either = [0.0f32; 2];
        let (taps, top) = (self.design.read_taps, self.design.top_half);
        let half = taps / 2;
        for (side, x) in [left, right].into_iter().enumerate() {
            self.tops[side].push(x);
            let kept = self.tops[side].recent();
            for (n, f) in self.folded.iter_mut().enumerate() {
                *f = kept[n] + kept[2 * top - n];
            }
            let s = dot(&self.top, &self.folded) + self.top_middle * kept[top];
            self.reads[side].push(s);
            let recent = self.reads[side].recent();
            // The point `p` eighths past the sample and the one `8 - p`
            // eighths past it read the same taps in the opposite order:
            // so each pair is one sum over what is the same about the
            // two ends of the window and one over what differs.
            let (mut same, mut differ) = ([0.0f32; MOST_HALF], [0.0f32; MOST_HALF]);
            for q in 0..half {
                let (a, b) = (recent[q], recent[taps - 1 - q]);
                (same[q], differ[q]) = (a + b, a - b);
            }
            let (same, differ) = (&same[..half], &differ[..half]);
            let mut points = [0.0f32; POINTS];
            points[0] = recent[half - 1];
            let mut taps = self.read.chunks_exact(half);
            for p in 1..POINTS / 2 {
                let (even, odd) = (taps.next().unwrap_or(&[]), taps.next().unwrap_or(&[]));
                let (e, o) = (dot(even, same), dot(odd, differ));
                (points[p], points[POINTS - p]) = (e + o, e - o);
            }
            points[POINTS / 2] = dot(taps.next().unwrap_or(&[]), same);
            let after = recent[half];
            let mut stretch = highest(&points, self.last_point[side], after);
            // And as the standard's meters read the same stretch.
            let from = half - SHORT_HALF;
            for short in &self.short {
                stretch = stretch.max(short.highest(&same[from..], &differ[from..]));
            }
            self.last_point[side] = points[POINTS - 1];
            now[side] = points[0];
            either[side] = self.last_stretch[side].max(stretch);
            self.last_stretch[side] = stretch;
        }
        (now, either)
    }
}

// The filter the standard prints for its meter (ITU-R BS.1770-5, annex
// 2), four points to a sample, newest sample's tap first. The other
// two points are these two read backwards.
const PRINTED: [[f32; STANDARD_TAPS]; 2] = [
    [
        0.001_708_984_4,
        0.010_986_328,
        -0.019_653_32,
        0.033_203_125,
        -0.059_448_242,
        0.137_329_1,
        0.972_167_97,
        -0.102_294_92,
        0.047_607_42,
        -0.026_611_328,
        0.014_892_578,
        -0.008_300_781,
    ],
    [
        -0.029_174_805,
        0.029_296_875,
        -0.051_757_813,
        0.089_111_33,
        -0.166_503_9,
        0.465_087_9,
        0.779_785_16,
        -0.200_317_38,
        0.101_562_5,
        -0.058_227_54,
        0.033_081_055,
        -0.018_920_898,
    ],
];

const SHORT_HALF: usize = STANDARD_TAPS / 2;

// A short reading's taps, as what they have the same at both ends of
// the window and what they have opposite.
#[derive(Clone, Copy)]
struct Short {
    even: [f32; SHORT_HALF],
    odd: [f32; SHORT_HALF],
}

impl Short {
    fn new(taps: &[f32; STANDARD_TAPS]) -> Self {
        let end = |q: usize| taps[STANDARD_TAPS - 1 - q];
        Self {
            even: std::array::from_fn(|q| 0.5 * (taps[q] + end(q))),
            odd: std::array::from_fn(|q| 0.5 * (taps[q] - end(q))),
        }
    }

    // The higher of the reading and the one with its taps backwards:
    // one is the two sums added, the other the one less the other.
    #[inline]
    fn highest(&self, same: &[f32], differ: &[f32]) -> f32 {
        let (mut even, mut odd) = (0.0f32, 0.0f32);
        for q in 0..SHORT_HALF {
            even += self.even[q] * same[q];
            odd += self.odd[q] * differ[q];
        }
        even.abs() + odd.abs()
    }
}

// Our own points as far as the middle, since those past it are the same
// ones backwards, and the two that are printed.
fn short_readings(rate: f32) -> Vec<Short> {
    let own = standard_fills(rate);
    let middle = own.len() / 2;
    own[1..]
        .iter()
        .take(middle)
        .chain(&PRINTED)
        .map(Short::new)
        .collect()
}

// The highest of a stretch from a sample to the next: the highest of
// its points, raised to the top of a parabola through it and its two
// neighbours. `before` is the last point of the stretch before and
// `after` the next sample.
#[inline]
fn highest(points: &[f32; POINTS], before: f32, after: f32) -> f32 {
    let (at, most) = points
        .iter()
        .enumerate()
        .fold((0, 0.0f32), |(at, most), (p, v)| match v.abs() > most {
            true => (p, v.abs()),
            false => (at, most),
        });
    let a = if at == 0 { before } else { points[at - 1] }.abs();
    let c = if at == POINTS - 1 {
        after
    } else {
        points[at + 1]
    }
    .abs();
    let bend = a - 2.0 * most + c;
    if bend < 0.0 {
        let off = 0.5 * (a - c) / bend;
        if off.abs() < 1.0 {
            return most - 0.25 * (a - c) * off;
        }
    }
    most
}

// The filter that takes off the top: its taps from the far end to the
// one next to the middle, and the middle's own.
fn top_raw(design: Design) -> Vec<f64> {
    let (half, cut) = (design.top_half, design.top_cut);
    let raw: Vec<f64> = (0..=2 * half)
        .map(|k| {
            let n = k as f64 - half as f64;
            let x = n / half as f64;
            let window = bessel(TOP_BETA * (1.0 - x * x).max(0.0).sqrt()) / bessel(TOP_BETA);
            cut * sinc(cut * n) * window
        })
        .collect();
    let sum: f64 = raw.iter().sum();
    raw.into_iter().map(|h| h / sum).collect()
}

fn top_taps(design: Design) -> Vec<f32> {
    top_raw(design)[..design.top_half]
        .iter()
        .map(|&h| h as f32)
        .collect()
}

fn top_middle(design: Design) -> f32 {
    top_raw(design)[design.top_half] as f32
}

// For each point `p` eighths past a sample, the taps of a reading
// `taps` long, oldest sample's first. The sample read past is
// `taps / 2` back, so its tap is `sinc(p / 8)`.
fn point_taps(p: usize, taps: usize) -> Vec<f64> {
    let reach = (POINTS * taps / 2) as f64;
    let raw: Vec<f64> = (0..taps)
        .map(|q| {
            let tau = (POINTS * (taps / 2 - 1)) as f64 - (POINTS * q) as f64 + p as f64;
            let x = tau / reach;
            let window = bessel(READ_BETA * (1.0 - x * x).max(0.0).sqrt()) / bessel(READ_BETA);
            sinc(tau / POINTS as f64) * window
        })
        .collect();
    // Each point reads a steady level as itself.
    let sum: f64 = raw.iter().sum();
    raw.into_iter().map(|h| h / sum).collect()
}

// The point `8 - p` eighths past reads the taps of point `p` backwards.
// So for each `p` under the middle, what its taps have the same at both
// ends of the window and what they have opposite, each half as long;
// and for the middle point, whose taps are the same both ways, the
// first alone.
fn read_taps(design: Design) -> Vec<f32> {
    let length = design.read_taps;
    let half = length / 2;
    let mut taps = Vec::with_capacity(POINTS / 2 * length);
    for p in 1..=POINTS / 2 {
        let c = point_taps(p, length);
        let end = |q: usize| c[length - 1 - q];
        taps.extend((0..half).map(|q| (0.5 * (c[q] + end(q))) as f32));
        if p < POINTS / 2 {
            taps.extend((0..half).map(|q| (0.5 * (c[q] - end(q))) as f32));
        }
    }
    taps
}

fn sinc(x: f64) -> f64 {
    match x == 0.0 {
        true => 1.0,
        false => (std::f64::consts::PI * x).sin() / (std::f64::consts::PI * x),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::bands::Fft;
    use crate::{Dither, DitherShape, Loudness};
    use std::f64::consts::{PI, TAU};

    const RATES: [f32; 3] = [44_100.0, 48_000.0, 96_000.0];
    // Every made sound is this long, silence after it included, so the
    // finest meter is one transform.
    const LONG: usize = 1 << 14;

    fn db(x: f64) -> f64 {
        20.0 * x.log10()
    }

    // A sound that starts and stops over 5 ms, so the edges are not
    // what is measured.
    fn faded(mut x: Vec<f64>, rate: f32) -> Vec<f64> {
        let edge = (0.005 * rate) as usize;
        let n = x.len();
        for i in 0..edge.min(n / 2) {
            let w = 0.5 - 0.5 * (PI * i as f64 / edge as f64).cos();
            x[i] *= w;
            x[n - 1 - i] *= w;
        }
        x
    }

    // The same for little: a generator of numbers that is the same on
    // every machine.
    fn noise(seed: u64) -> impl FnMut() -> f64 {
        let mut s = seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1;
        move || {
            s ^= s << 13;
            s ^= s >> 7;
            s ^= s << 17;
            (s >> 11) as f64 / (1u64 << 53) as f64 * 2.0 - 1.0
        }
    }

    // Sounds made to defeat a ceiling: their samples and their true
    // peaks disagree, or there is nothing but peaks. Each is mono,
    // played on both sides, `LONG / 2` samples and then silence.
    fn defeating(rate: f32) -> Vec<(&'static str, Vec<f64>)> {
        let n = LONG / 2;
        let t = |i: usize| i as f64 / rate as f64;
        let tone = |part: f64, phase: f64| -> Vec<f64> {
            (0..n)
                .map(|i| (PI * 2.0 * part * i as f64 + phase).sin())
                .collect()
        };
        let mut rng = noise(3);
        // Signs that add up between two samples: 6.6 dB over them.
        let built: Vec<f64> = (0..n)
            .map(|i| {
                let k = (i % 64) as f64 - 31.5;
                match k.abs() < 4.0 {
                    true => (PI * k).sin().signum() * k.signum(),
                    false => 0.0,
                }
            })
            .collect();
        let made_mix: Vec<f64> = (0..n)
            .map(|i| {
                let beat = (t(i) * 4.0).fract() / 4.0;
                let kick = (TAU * 55.0 * beat).sin() * (-beat * 30.0).exp();
                let bass = 0.5 * (TAU * 41.2 * t(i)).sin();
                let hats = 0.2 * rng() * (-((t(i) * 8.0).fract()) * 40.0).exp();
                let keys = 0.2 * ((TAU * 440.0 * t(i)).sin() + (TAU * 659.3 * t(i)).sin());
                kick + bass + hats + keys
            })
            .collect();
        let peak = made_mix.iter().fold(0.0f64, |m, x| m.max(x.abs()));
        let mut rng = noise(7);
        vec![
            ("a quarter of the rate at 45 degrees", tone(0.25, PI / 4.0)),
            (
                "a sixth of the rate at 90 degrees",
                tone(1.0 / 6.0, PI / 2.0),
            ),
            (
                "an eighth of the rate at 67 degrees",
                tone(0.125, 67.0 / 180.0 * PI),
            ),
            ("signs built to add up between the samples", built),
            (
                "a square wave",
                (0..n)
                    .map(|i| (TAU * 997.0 * t(i)).sin().signum())
                    .collect(),
            ),
            (
                "noise clipped to nothing but its sign",
                (0..n).map(|_| rng().signum()).collect(),
            ),
            (
                "a sweep to the top of the rate",
                (0..n)
                    .scan(0.0, |angle, i| {
                        let hz = 20.0 * (0.49 * rate as f64 / 20.0).powf(i as f64 / n as f64);
                        *angle += TAU * hz / rate as f64;
                        Some(angle.sin())
                    })
                    .collect(),
            ),
            (
                "a mix driven 24 dB",
                made_mix.iter().map(|x| x / peak * 15.85).collect(),
            ),
        ]
        .into_iter()
        .map(|(name, x)| (name, faded(x, rate)))
        .collect()
    }

    // What comes out of a ceiling fed `x` on both sides, long enough
    // that all of it has come out.
    fn through(ceiling: &mut Ceiling, x: &[f64]) -> Vec<(f32, f32)> {
        let late = ceiling.delay();
        (0..x.len() + late + 64)
            .map(|i| {
                let v = x.get(i).copied().unwrap_or(0.0) as f32;
                ceiling.next(v, v)
            })
            .skip(late)
            .collect()
    }

    // The highest the wave reaches, between the samples as well as at
    // them, filled in 32 times over by the whole of its transform:
    // what a reconstruction with no limit on its length makes of it.
    // A meter far finer than any that plays.
    fn finest_peak(x: &[f32]) -> f64 {
        let n = x.len().next_power_of_two().max(2 * LONG);
        let up = 32 * n;
        let mut re = vec![0.0f64; up];
        let mut im = vec![0.0f64; up];
        let short = Fft::new(n);
        for (i, v) in x.iter().enumerate() {
            re[i] = *v as f64;
        }
        short.run(&mut re[..n], &mut im[..n], false);
        // Spread the lower half to the bottom of the long transform and
        // the upper half to its top; the one at the middle is split.
        let half = n / 2;
        for k in (half + 1..n).rev() {
            re[up - n + k] = re[k];
            im[up - n + k] = im[k];
            re[k] = 0.0;
            im[k] = 0.0;
        }
        re[half] *= 0.5;
        im[half] *= 0.5;
        re[up - half] = re[half];
        im[up - half] = -im[half];
        Fft::new(up).run(&mut re, &mut im, true);
        re.iter().fold(0.0f64, |m, v| m.max(v.abs())) / n as f64
    }

    #[test]
    fn the_finest_meter_reads_a_tone_between_its_samples() {
        // A tone at a quarter of the rate whose samples are each 3 dB
        // under its peak, and one at a sixth whose samples touch it.
        let rate = 48_000.0;
        for (part, phase, peak) in [(0.25, PI / 4.0, 1.0), (1.0 / 6.0, PI / 2.0, 1.0)] {
            let x: Vec<f32> = faded(
                (0..LONG / 2)
                    .map(|i| (TAU * part * i as f64 + phase).sin())
                    .collect(),
                rate,
            )
            .into_iter()
            .map(|v| v as f32)
            .collect();
            let samples = x.iter().fold(0.0f32, |m, v| m.max(v.abs()));
            let read = finest_peak(&x);
            assert!((read - peak).abs() < 1e-4, "read {read} for {peak}");
            assert!(read >= samples as f64 - 1e-6);
        }
    }

    #[test]
    fn nothing_between_the_samples_passes_the_ceiling_on_a_meter_far_finer_than_the_standard() {
        for rate in RATES {
            for (name, x) in defeating(rate) {
                for look in [3.0, 0.5] {
                    let mut ceiling = Ceiling::new(rate, look, true);
                    let c = 10f32.powf(-1.0 / 20.0);
                    ceiling.set_ceiling(c);
                    let out = through(&mut ceiling, &x);
                    let mut standard = Loudness::new(rate);
                    out.iter().for_each(|&(l, r)| standard.next(l, r));
                    for side in [0, 1] {
                        let wave: Vec<f32> = out.iter().map(|&(l, r)| [l, r][side]).collect();
                        let finest = db(finest_peak(&wave));
                        assert!(
                            finest <= -1.0,
                            "{name} at {rate} Hz: {finest:.4} dB on the finest meter"
                        );
                    }
                    assert!(
                        standard.true_peak() <= -1.0,
                        "{name} at {rate} Hz: {:.4} dB on the standard meter",
                        standard.true_peak()
                    );
                    assert_eq!(ceiling.clamped(), 0, "{name} at {rate} Hz");
                }
            }
        }
    }

    // The highest the standard's own printed filter reads a wave.
    fn as_printed(x: &[f32]) -> f64 {
        let back = PRINTED.map(|mut taps| {
            taps.reverse();
            taps
        });
        let taps = [PRINTED[0], PRINTED[1], back[0], back[1]];
        x.windows(STANDARD_TAPS)
            .flat_map(|near| {
                taps.iter().map(move |taps| {
                    let v: f64 = taps
                        .iter()
                        .zip(near)
                        .map(|(t, x)| *t as f64 * *x as f64)
                        .sum();
                    v.abs()
                })
            })
            .fold(0.0, f64::max)
    }

    // A meter built to the letter of the standard uses the filter it
    // prints, which reads tones near the top, and noise, higher than
    // they are. Whoever is judged by one is over if it says so.
    #[test]
    fn nothing_passes_the_ceiling_on_a_meter_built_on_the_standards_printed_filter() {
        for rate in RATES {
            let n = LONG / 2;
            let mut rng = noise(5);
            let mut sounds = defeating(rate);
            sounds.push(("white noise", (0..n).map(|_| 4.0 * rng()).collect()));
            for hz in [997.0, 4_800.0, 8_000.0, 12_010.0, 14_400.0, 18_010.0] {
                let turn = TAU * hz / rate as f64;
                sounds.push((
                    "a tone",
                    (0..n)
                        .map(|i| 2.0 * (turn * i as f64 + 0.3).sin())
                        .collect(),
                ));
            }
            let quick = Release {
                fast_ms: 5.0,
                slow_ms: 60.0,
                after_ms: 40.0,
                follows: false,
            };
            for (name, x) in &sounds {
                for finest in [false, true] {
                    for release in [None, Some(quick), Some(Release::FOLLOWS)] {
                        let mut ceiling = match finest {
                            true => Ceiling::finest(rate, 3.0, true),
                            false => Ceiling::new(rate, 3.0, true),
                        };
                        ceiling.set_ceiling(10f32.powf(-1.0 / 20.0));
                        ceiling.set_release(release);
                        let out = through(&mut ceiling, x);
                        let left: Vec<f32> = out.iter().map(|&(l, _)| l).collect();
                        let read = db(as_printed(&left));
                        assert!(
                            read <= -1.0,
                            "{name} at {rate} Hz, finest {finest}, {release:?}: {read:.4} dB"
                        );
                    }
                }
            }
        }
    }

    // A master dithered after the ceiling, with the ceiling set lower
    // by the dither's headroom, still holds: no sample can be carried
    // past it, and between the samples the finest meter finds none
    // over either, at the shortest word length and the strongest shape,
    // where the hiss reaches furthest. At full scale too, once, where
    // the last word of the file is the top.
    #[test]
    fn dithered_after_it_with_the_dithers_headroom_taken_off_the_ceiling_still_holds() {
        for rate in RATES {
            for (name, x) in defeating(rate) {
                let tops: &[f32] = if rate == 48_000.0 {
                    &[-1.0, 0.0]
                } else {
                    &[-1.0]
                };
                for &ceiling_db in tops {
                    let c = 10f32.powf(ceiling_db / 20.0);
                    let mut dither = Dither::new(rate);
                    dither.set(Some(16), DitherShape::Strong);
                    let mut ceiling = Ceiling::new(rate, 3.0, true);
                    ceiling.set_ceiling(c - dither.headroom());
                    let out: Vec<(f32, f32)> = through(&mut ceiling, &x)
                        .into_iter()
                        .map(|(l, r)| dither.next(l, r))
                        .collect();
                    for side in [0, 1] {
                        let wave: Vec<f32> = out.iter().map(|&(l, r)| [l, r][side]).collect();
                        let most = wave.iter().fold(0.0f32, |m, v| m.max(v.abs()));
                        assert!(most <= c, "{name} at {rate} Hz, {ceiling_db} dB: {most}");
                        let finest = db(finest_peak(&wave));
                        assert!(
                            finest <= ceiling_db as f64,
                            "{name} at {rate} Hz, {ceiling_db} dB: {finest:.4} dB on the finest meter"
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn no_sample_passes_the_ceiling_and_the_last_clamp_never_acts() {
        for rate in RATES {
            for ceiling_db in [0.0f32, -1.0, -6.02] {
                let c = 10f32.powf(ceiling_db / 20.0);
                let mut sounds = defeating(rate);
                sounds.push(("a lone sample at 20", {
                    let mut x = vec![0.0; LONG / 4];
                    x[300] = 20.0;
                    x
                }));
                sounds.push(("a step to full scale and over", vec![1.7; LONG / 4]));
                for (name, x) in sounds {
                    let mut ceiling = Ceiling::new(rate, 3.0, false);
                    ceiling.set_ceiling(c);
                    let out = through(&mut ceiling, &x);
                    let most = out
                        .iter()
                        .fold(0.0f32, |m, &(l, r)| m.max(l.abs()).max(r.abs()));
                    assert!(most <= c, "{name} at {rate} Hz: {most} over {c}");
                    assert_eq!(ceiling.clamped(), 0, "{name} at {rate} Hz");
                }
            }
        }
    }

    #[test]
    fn under_the_ceiling_it_gives_back_the_sound_late_and_untouched() {
        for rate in RATES {
            // Tones to 19 kHz, 6 dB under it.
            let x: Vec<f64> = faded(
                (0..LONG / 2)
                    .map(|i| {
                        [50.0, 2400.0, 10_000.0, 15_000.0, 19_000.0]
                            .iter()
                            .map(|hz| (TAU * hz * i as f64 / rate as f64).sin() * 0.1)
                            .sum::<f64>()
                    })
                    .collect(),
                rate,
            );
            let edge = (0.005 * rate) as usize + Ceiling::new(rate, 3.0, true).delay();
            // With true peak off, the very samples.
            let mut ceiling = Ceiling::new(rate, 3.0, false);
            ceiling.set_ceiling(1.0);
            let out = through(&mut ceiling, &x);
            for (i, &(l, r)) in out.iter().enumerate() {
                let want = x.get(i).copied().unwrap_or(0.0) as f32;
                assert_eq!((l, r), (want, want), "at {i}, {rate} Hz");
            }
            // With it on, what lies above 92% of the way to the top, or
            // above 22 kHz at double rates, is taken off, and under it
            // the sound is itself to 100 dB: away from the fades, which
            // spread a little up there.
            let mut ceiling = Ceiling::new(rate, 3.0, true);
            ceiling.set_ceiling(1.0);
            let out = through(&mut ceiling, &x);
            let worst = (edge..x.len() - edge)
                .map(|i| (out[i].0 as f64 - x[i]).abs())
                .fold(0.0f64, f64::max);
            assert!(
                db(worst / 0.5) < -100.0,
                "{rate} Hz: {:.1} dB",
                db(worst / 0.5)
            );
            assert_eq!(ceiling.gain(), 1.0);
        }
    }

    // A render has no hurry: at double rates the finest ceiling has
    // the design it has at the plain rates, the top taken off over
    // 92% of the way up and not over 22 kHz, each point read with
    // 128 taps and not 16. It holds the same, keeps a tone at 30 kHz
    // that playing takes off, and is as late as it says.
    #[test]
    fn the_finest_ceiling_at_double_rates_holds_the_same_and_keeps_the_top() {
        for rate in [96_000.0f32, 192_000.0] {
            for (name, x) in defeating(rate) {
                let mut ceiling = Ceiling::finest(rate, 3.0, true);
                let c = 10f32.powf(-1.0 / 20.0);
                ceiling.set_ceiling(c);
                let out = through(&mut ceiling, &x);
                let mut standard = Loudness::new(rate);
                out.iter().for_each(|&(l, r)| standard.next(l, r));
                let wave: Vec<f32> = out.iter().map(|&(l, _)| l).collect();
                let finest = db(finest_peak(&wave));
                assert!(finest <= -1.0, "{name} at {rate} Hz: {finest:.4} dB");
                assert!(standard.true_peak() <= -1.0, "{name} at {rate} Hz");
                assert_eq!(ceiling.clamped(), 0, "{name} at {rate} Hz");
            }
            let x: Vec<f64> = faded(
                (0..LONG / 2)
                    .map(|i| {
                        [50.0, 10_000.0, 19_000.0, 30_000.0]
                            .iter()
                            .map(|hz| (TAU * hz * i as f64 / rate as f64).sin() * 0.1)
                            .sum::<f64>()
                    })
                    .collect(),
                rate,
            );
            let worst = |mut ceiling: Ceiling| {
                ceiling.set_ceiling(1.0);
                let edge = (0.005 * rate) as usize + ceiling.delay();
                let out = through(&mut ceiling, &x);
                (edge..x.len() - edge)
                    .map(|i| (out[i].0 as f64 - x[i]).abs())
                    .fold(0.0f64, f64::max)
            };
            let (finest, playing) = (
                worst(Ceiling::finest(rate, 3.0, true)),
                worst(Ceiling::new(rate, 3.0, true)),
            );
            assert!(
                db(finest / 0.4) < -100.0,
                "{rate} Hz: {:.1} dB",
                db(finest / 0.4)
            );
            assert!(db(playing / 0.4) > -20.0, "playing takes 30 kHz off");
            let mut ceiling = Ceiling::finest(rate, 3.0, true);
            let mut x = vec![0.0f64; 4 * ceiling.delay() + 1000];
            x[500] = 0.25;
            let late = ceiling.delay();
            let out: Vec<f32> = x.iter().map(|&v| ceiling.next(v as f32, 0.0).0).collect();
            let at = (0..out.len())
                .max_by(|&a, &b| out[a].abs().total_cmp(&out[b].abs()))
                .unwrap();
            assert_eq!(at, 500 + late, "{rate} Hz");
        }
    }

    #[test]
    fn the_delay_it_tells_is_the_delay_it_has() {
        for rate in [44_100.0, 48_000.0, 96_000.0, 192_000.0] {
            for look_ms in [0.5f32, 3.0, 10.0] {
                for true_peak in [false, true] {
                    let mut ceiling = Ceiling::new(rate, look_ms, true_peak);
                    let mut x = vec![0.0f64; 4 * ceiling.delay() + 1000];
                    x[500] = 0.25;
                    let late = ceiling.delay();
                    let out: Vec<f32> = x.iter().map(|&v| ceiling.next(v as f32, 0.0).0).collect();
                    let at = (0..out.len())
                        .max_by(|&a, &b| out[a].abs().total_cmp(&out[b].abs()))
                        .unwrap();
                    assert_eq!(at, 500 + late, "{rate} Hz, {look_ms} ms, {true_peak}");
                    assert!(late >= (look_ms * 0.001 * rate) as usize);
                }
            }
        }
    }

    #[test]
    fn a_lone_peak_is_met_by_a_gain_that_falls_over_the_lookahead_and_rises_as_fast() {
        let rate = 48_000.0;
        let mut ceiling = Ceiling::new(rate, 3.0, false);
        ceiling.set_ceiling(1.0);
        let look = (0.003 * rate) as usize;
        let mut x = vec![0.25f64; 2000];
        x[1000] = 2.0;
        let late = ceiling.delay();
        let gains: Vec<f32> = (0..x.len() + late)
            .map(|i| {
                ceiling.next(x.get(i).copied().unwrap_or(0.0) as f32, 0.0);
                ceiling.gain()
            })
            .skip(late)
            .collect();
        // Untouched until the lookahead before it, and as soon after.
        assert!(gains[..1000 - look].iter().all(|&g| g == 1.0));
        assert!(gains[1000 + look + 2..].iter().all(|&g| g == 1.0));
        // Falling all the way to it, and rising all the way after.
        assert!(gains[1000 - look..=1000].windows(2).all(|w| w[1] <= w[0]));
        assert!(
            gains[1000..1000 + look + 2]
                .windows(2)
                .all(|w| w[1] >= w[0])
        );
        // At it, what it needs and no less than a part in a million.
        assert!((gains[1000] - 0.5).abs() < 1e-6, "{}", gains[1000]);
    }

    // Two releases worth having, one made of extremes, and the one that
    // follows the sound.
    const RELEASES: [Release; 4] = [
        Release {
            fast_ms: 2.0,
            slow_ms: 60.0,
            after_ms: 15.0,
            follows: false,
        },
        Release {
            fast_ms: 5.0,
            slow_ms: 60.0,
            after_ms: 30.0,
            follows: false,
        },
        Release {
            fast_ms: 0.0,
            slow_ms: 1000.0,
            after_ms: 0.0,
            follows: false,
        },
        Release::FOLLOWS,
    ];

    // The gain on each sample that comes out of a ceiling by the
    // sample fed `x`, with a release or none.
    fn gains(rate: f32, release: Option<Release>, x: &[f64]) -> Vec<f32> {
        let mut ceiling = Ceiling::new(rate, 3.0, false);
        ceiling.set_release(release);
        let late = ceiling.delay();
        (0..x.len() + late)
            .map(|i| {
                let v = x.get(i).copied().unwrap_or(0.0) as f32;
                ceiling.next(v, v);
                ceiling.gain()
            })
            .skip(late)
            .collect()
    }

    // How long after `from` the gain is three quarters of the way back
    // from half to one, in decibels, in milliseconds.
    fn back_in(gains: &[f32], from: usize, rate: f32) -> f32 {
        let home = 10f32.powf(-1.505 / 20.0);
        let n = gains[from..].iter().position(|&g| g >= home);
        n.map_or(f32::INFINITY, |n| n as f32 / rate * 1000.0)
    }

    #[test]
    fn with_a_release_nothing_between_the_samples_passes_the_ceiling_either() {
        for rate in RATES {
            for release in RELEASES {
                for (name, x) in defeating(rate) {
                    let mut ceiling = Ceiling::new(rate, 3.0, true);
                    ceiling.set_release(Some(release));
                    ceiling.set_ceiling(10f32.powf(-1.0 / 20.0));
                    let out = through(&mut ceiling, &x);
                    let mut standard = Loudness::new(rate);
                    out.iter().for_each(|&(l, r)| standard.next(l, r));
                    let wave: Vec<f32> = out.iter().map(|&(l, _)| l).collect();
                    let finest = db(finest_peak(&wave));
                    assert!(
                        finest <= -1.0,
                        "{name} at {rate} Hz, {release:?}: {finest:.4} dB on the finest meter"
                    );
                    assert!(
                        standard.true_peak() <= -1.0,
                        "{name} at {rate} Hz, {release:?}: {:.4} dB on the standard meter",
                        standard.true_peak()
                    );
                    assert_eq!(ceiling.clamped(), 0, "{name} at {rate} Hz, {release:?}");
                }
            }
        }
    }

    #[test]
    fn with_a_release_the_gain_is_never_over_the_gain_without_and_differs_from_it() {
        for rate in RATES {
            for release in RELEASES {
                for (name, x) in defeating(rate) {
                    let plain = gains(rate, None, &x);
                    let released = gains(rate, Some(release), &x);
                    assert!(
                        plain.iter().zip(&released).all(|(p, r)| r <= p),
                        "{name} at {rate} Hz, {release:?}"
                    );
                    // The mix is over the ceiling and under it in turn,
                    // so a release has something to do there.
                    if name == "a mix driven 24 dB" {
                        assert!(plain != released, "{rate} Hz, {release:?} did nothing");
                    }
                }
            }
        }
    }

    #[test]
    fn a_ceiling_told_no_release_is_the_ceiling_as_it_was_to_the_last_bit() {
        let rate = 48_000.0;
        for (name, x) in defeating(rate) {
            let mut plain = Ceiling::new(rate, 3.0, true);
            let mut told = Ceiling::new(rate, 3.0, true);
            told.set_release(Some(RELEASES[0]));
            told.set_release(None);
            let same = through(&mut plain, &x)
                .iter()
                .zip(through(&mut told, &x))
                .all(|(a, b)| a.0.to_bits() == b.0.to_bits() && a.1.to_bits() == b.1.to_bits());
            assert!(same, "{name}");
        }
    }

    #[test]
    fn a_strike_is_let_go_at_the_fast_speed_and_a_loud_stretch_at_the_slow() {
        let rate = 48_000.0;
        let at = 24_000;
        // One sample at twice the ceiling in a quiet sound.
        let mut strike = vec![0.25f64; 48_000];
        strike[at] = 2.0;
        // Half a second at twice the ceiling, then quiet.
        let mut stretch = vec![0.25f64; 96_000];
        stretch[..at].fill(2.0);
        // Three quarters of the way back from half is 1.15 times the
        // release: 69 ms of the slow. The fast is quicker than the
        // lookahead lets the gain rise at all, so the strike is back as
        // the lookahead allows. The strike does take the slow gain a
        // little way down in passing, under a decibel here, and that
        // last part comes back slowly.
        for (release, short, long) in [
            (RELEASES[0], 0.0..4.0, 66.0..72.0),
            (RELEASES[1], 0.0..8.0, 66.0..72.0),
        ] {
            let struck = back_in(&gains(rate, Some(release), &strike), at, rate);
            let held = back_in(&gains(rate, Some(release), &stretch), at, rate);
            assert!(
                short.contains(&struck),
                "the strike was back in {struck} ms"
            );
            assert!(long.contains(&held), "the stretch was back in {held} ms");
        }
        // And with none, both are back within the lookahead.
        let plain = back_in(&gains(rate, None, &stretch), at, rate);
        assert!(plain <= 3.1, "{plain} ms");
    }

    #[test]
    fn strikes_a_quarter_of_a_second_apart_are_each_let_go_fast() {
        let rate = 48_000.0;
        let apart = 12_000;
        let mut x = vec![0.25f64; 20 * apart];
        (1..20).for_each(|n| x[n * apart] = 2.0);
        let g = gains(rate, Some(RELEASES[0]), &x);
        for n in 1..20 {
            let back = back_in(&g, n * apart, rate);
            assert!(
                (0.0..4.0).contains(&back),
                "strike {n} was back in {back} ms"
            );
        }
    }

    #[test]
    fn a_release_with_one_speed_or_a_slow_gain_that_never_sinks_comes_back_at_that_speed() {
        let rate = 48_000.0;
        let at = 24_000;
        let mut stretch = vec![0.25f64; 96_000];
        stretch[..at].fill(2.0);
        let one = |fast_ms, slow_ms, after_ms| {
            let release = Release {
                fast_ms,
                slow_ms,
                after_ms,
                follows: false,
            };
            back_in(&gains(rate, Some(release), &stretch), at, rate)
        };
        // 1.15 times the release, as above.
        let both = one(10.0, 10.0, 15.0);
        let never = one(10.0, 60.0, 1e9);
        assert!((11.0..12.5).contains(&both), "{both} ms");
        assert!((11.0..12.5).contains(&never), "{never} ms");
    }

    #[test]
    fn with_a_release_the_gain_comes_all_the_way_back_to_one_and_reset_forgets_it() {
        let rate = 48_000.0;
        let mut stretch = vec![0.25f64; 96_000];
        stretch[..4800].fill(2.0);
        let g = gains(rate, Some(RELEASES[0]), &stretch);
        assert_eq!(*g.last().unwrap_or(&0.0), 1.0);
        let mut ceiling = Ceiling::new(rate, 3.0, false);
        ceiling.set_release(Some(RELEASES[0]));
        (0..4800).for_each(|_| {
            ceiling.next(2.0, 2.0);
        });
        assert!(ceiling.gain() < 0.51);
        ceiling.reset();
        ceiling.next(0.25, 0.25);
        assert_eq!(ceiling.gain(), 1.0);
    }

    #[test]
    fn both_sides_take_the_one_gain_so_the_picture_does_not_move() {
        let rate = 48_000.0;
        let mut ceiling = Ceiling::new(rate, 3.0, false);
        ceiling.set_ceiling(1.0);
        let late = ceiling.delay();
        let x: Vec<f64> = faded(
            (0..LONG / 2)
                .map(|i| 3.0 * (TAU * 60.0 * i as f64 / rate as f64).sin())
                .collect(),
            rate,
        );
        for i in 0..x.len() + late {
            let v = x.get(i).copied().unwrap_or(0.0) as f32;
            let (l, r) = ceiling.next(v, 0.1 * v);
            assert!(
                (r - 0.1 * l).abs() <= 1e-6 * l.abs().max(1e-6),
                "at {i}: {l} {r}"
            );
        }
    }

    // Milliseconds from `from` until the gain is within `db` of one.
    fn home_in(gains: &[f32], from: usize, rate: f32, db: f32) -> f32 {
        let home = 10f32.powf(-db / 20.0);
        let n = gains[from..].iter().position(|&g| g >= home);
        n.map_or(f32::INFINITY, |n| n as f32 / rate * 1000.0)
    }

    #[test]
    fn a_release_that_follows_lets_a_lone_peak_go_and_holds_on_after_a_loud_stretch() {
        for rate in RATES {
            let ms = |ms: f64| (ms * 0.001 * rate as f64) as usize;
            let at = ms(1000.0);
            let quiet = vec![0.25f64; ms(3000.0)];
            let mut strike = quiet.clone();
            strike[at] = 2.0;
            let mut stretch = quiet.clone();
            stretch[..at].fill(2.0);
            // One twice as high again on top of a stretch that goes on.
            let mut both = vec![2.0f64; ms(3000.0)];
            both[at] = 4.0;
            let ride = |x: &[f64]| gains(rate, Some(Release::FOLLOWS), x);
            let lone = home_in(&ride(&strike), at, rate, 1.0);
            let long = home_in(&ride(&stretch), at, rate, 1.0);
            assert!(lone < 20.0, "{rate}: a lone peak is held {lone} ms");
            assert!(
                (250.0..600.0).contains(&long),
                "{rate}: a stretch {long} ms"
            );
            // Back to within a decibel of where the stretch has it.
            let over = home_in(&ride(&both), at, rate, 7.02);
            assert!(over < 25.0, "{rate}: a peak on a stretch is held {over} ms");
        }
    }

    // A bass that takes the gain down at every half turn is bent by a
    // gain that comes back between them.
    #[test]
    fn a_release_that_follows_leaves_a_held_bass_as_clean_as_a_slow_one() {
        let rate = 48_000.0;
        let bent = |release: Option<Release>, hz: f64| {
            let n = 96_000;
            let x: Vec<f64> = (0..2 * n)
                .map(|i| 2.0 * (TAU * hz * i as f64 / rate as f64).sin())
                .collect();
            let mut ceiling = Ceiling::new(rate, 3.0, false);
            ceiling.set_release(release);
            let out = through(&mut ceiling, &x);
            let level = |k: f64| {
                let sum = out[n..2 * n - 960].iter().enumerate();
                let (s, c) = sum.fold((0.0, 0.0), |(s, c), (i, v)| {
                    let a = TAU * hz * k * (n + i) as f64 / rate as f64;
                    (s + v.0 as f64 * a.sin(), c + v.0 as f64 * a.cos())
                });
                s * s + c * c
            };
            let rest: f64 = (2..=9).map(|k| level(k as f64)).sum();
            10.0 * (rest / level(1.0)).log10()
        };
        for hz in [40.0, 60.0, 100.0] {
            let none = bent(None, hz);
            let follows = bent(Some(Release::FOLLOWS), hz);
            let slow = Release {
                fast_ms: Release::FOLLOWS.slow_ms,
                follows: false,
                ..Release::FOLLOWS
            };
            let slow = bent(Some(slow), hz);
            assert!(
                follows < slow + 2.0 && follows < none - 9.0,
                "{hz} Hz: {follows:.1} dB of it bent, {slow:.1} let go slowly, {none:.1} with no release"
            );
        }
    }

    // One sound on the left and another on the right, each made to
    // defeat a ceiling.
    fn through_both(ceiling: &mut Ceiling, left: &[f64], right: &[f64]) -> Vec<[f32; 2]> {
        let late = ceiling.delay();
        (0..left.len().max(right.len()) + late + 64)
            .map(|i| {
                let at = |x: &[f64]| x.get(i).copied().unwrap_or(0.0) as f32;
                let (l, r) = ceiling.next(at(left), at(right));
                [l, r]
            })
            .skip(late)
            .collect()
    }

    #[test]
    fn however_far_the_sides_part_nothing_passes_the_ceiling_on_either() {
        let top = 10f32.powf(-1.0 / 20.0);
        for rate in RATES {
            let sounds = defeating(rate);
            for (i, (name, left)) in sounds.iter().enumerate() {
                let right = &sounds[(i + 3) % sounds.len()].1;
                for link in [0.0, 0.5, 0.9] {
                    for release in [None, Some(Release::FOLLOWS)] {
                        let mut ceiling = Ceiling::new(rate, 3.0, true);
                        ceiling.set_ceiling(top);
                        ceiling.set_release(release);
                        ceiling.set_link(link);
                        let out = through_both(&mut ceiling, left, right);
                        let mut standard = Loudness::new(rate);
                        out.iter().for_each(|&[l, r]| standard.next(l, r));
                        for side in [0, 1] {
                            let wave: Vec<f32> = out.iter().map(|both| both[side]).collect();
                            let finest = db(finest_peak(&wave)).max(db(as_printed(&wave)));
                            assert!(
                                finest <= -1.0,
                                "{name} at {rate} Hz, linked {link}, {release:?}, side {side}: {finest:.4} dB"
                            );
                        }
                        assert!(standard.true_peak() <= -1.0, "{name}, linked {link}");
                        assert_eq!(ceiling.clamped(), 0, "{name}, linked {link}");
                    }
                }
            }
        }
    }

    #[test]
    fn the_sides_part_by_the_amount_they_are_let() {
        // 12 dB over on the left and 0.5 of full scale on the right.
        let rate = 48_000.0;
        for (link, want) in [(1.0, -12.04), (0.75, -9.03), (0.5, -6.02), (0.0, 0.0)] {
            let mut ceiling = Ceiling::new(rate, 3.0, false);
            ceiling.set_link(link);
            (0..4800).for_each(|_| {
                ceiling.next(4.0, 0.5);
            });
            let [left, right] = ceiling.gains().map(|gain| db(gain as f64));
            assert!((left + 12.04).abs() < 0.01, "linked {link}: left {left:.2}");
            assert!(
                (right - want).abs() < 0.01,
                "linked {link}: right {right:.2}"
            );
            assert_eq!(ceiling.gain(), ceiling.gains()[0]);
        }
    }

    #[test]
    fn let_part_and_held_together_again_it_is_the_ceiling_it_was_and_makes_no_step() {
        let rate = 48_000.0;
        let turn = TAU * 80.0 / rate as f64;
        let sound = |i: usize| (3.0 * (turn * i as f64).sin()) as f32;
        for release in [None, Some(Release::FOLLOWS)] {
            let mut never = Ceiling::new(rate, 3.0, false);
            let mut parted = Ceiling::new(rate, 3.0, false);
            never.set_release(release);
            parted.set_release(release);
            let mut last = [0.0f32; 2];
            let mut steepest = 0.0f32;
            for i in 0..192_000 {
                match i {
                    20_000 => parted.set_link(0.3),
                    40_000 => parted.set_link(0.0),
                    60_000 => parted.set_link(1.0),
                    _ => {}
                }
                let (l, r) = parted.next(sound(i), 0.2 * sound(i));
                never.next(sound(i), 0.2 * sound(i));
                if i > 1000 {
                    let step = (l - last[0]).abs().max((r - last[1]).abs());
                    steepest = steepest.max(step);
                }
                last = [l, r];
                if i < 20_000 {
                    assert_eq!(parted.gains(), never.gains());
                }
            }
            // The left at full scale turns 80 times a second, and the
            // gain moves too: over any one sample little more than that.
            assert!(steepest < 0.035, "{release:?}: a step of {steepest}");
            assert!(!parted.apart, "{release:?}: still worked out apart");
            let [a, b] = [parted.gain(), never.gain()];
            assert!((a - b).abs() < 1e-6, "{release:?}: {a} for {b}");
        }
    }

    // Two gains as the plugins open them.
    fn in_two(rate: f32, look: f32, true_peak: bool) -> Ceiling {
        let mut ceiling = Ceiling::new(rate, look, true_peak);
        ceiling.set_two(true);
        ceiling.set_strikes(0.5);
        ceiling.reset();
        ceiling
    }

    #[test]
    fn with_two_gains_nothing_passes_the_ceiling_on_either_side_on_any_meter() {
        let top = 10f32.powf(-1.0 / 20.0);
        for rate in RATES {
            let sounds = defeating(rate);
            for (i, (name, left)) in sounds.iter().enumerate() {
                let right = &sounds[(i + 3) % sounds.len()].1;
                for (look, links, release) in [
                    (4.5, [1.0, 0.5], None),
                    (3.0, [1.0, 0.0], Some(Release::FOLLOWS)),
                    (2.0, [1.0, 0.5], None),
                    (1.5, [0.4, 0.0], None),
                    (0.5, [0.4, 0.0], None),
                    (10.0, [0.0, 1.0], None),
                ] {
                    let mut ceiling = in_two(rate, look, true);
                    ceiling.set_ceiling(top);
                    ceiling.set_release(release);
                    ceiling.set_link(links[0]);
                    ceiling.set_strikes(links[1]);
                    let out = through_both(&mut ceiling, left, right);
                    let said = format!("{name} at {rate} Hz, {look} ms, {links:?}, {release:?}");
                    let mut standard = Loudness::new(rate);
                    out.iter().for_each(|&[l, r]| standard.next(l, r));
                    for side in [0, 1] {
                        let wave: Vec<f32> = out.iter().map(|both| both[side]).collect();
                        let finest = db(finest_peak(&wave)).max(db(as_printed(&wave)));
                        assert!(finest <= -1.0, "{said}, side {side}: {finest:.4} dB");
                    }
                    assert!(standard.true_peak() <= -1.0, "{said}");
                    assert_eq!(ceiling.clamped(), 0, "{said}");
                }
            }
        }
    }

    #[test]
    fn two_gains_are_as_late_as_one_and_leave_what_is_under_the_ceiling_alone() {
        for look in [0.1, 0.5, 2.0, 3.0, 4.5, 10.0] {
            for true_peak in [false, true] {
                let mut two = in_two(48_000.0, look, true_peak);
                let mut one = Ceiling::new(48_000.0, look, true_peak);
                assert_eq!(two.delay(), one.delay());
                let mut rng = noise(11);
                for i in 0..20_000 {
                    let (l, r) = (0.4 * rng() as f32, 0.4 * rng() as f32);
                    assert_eq!(two.next(l, r), one.next(l, r), "{look} ms, at {i}");
                }
            }
        }
    }

    // What a held bass has added to it 6 dB over, as dB of the bass.
    fn bends(mut ceiling: Ceiling, hz: f64) -> f64 {
        let n = 48_000;
        let turn = TAU * hz / 48_000.0;
        let x: Vec<f64> = (0..2 * n).map(|i| 2.0 * (turn * i as f64).sin()).collect();
        let out = through(&mut ceiling, &x);
        let level = |k: f64| {
            let sum = out[n..2 * n - 4800].iter().enumerate();
            let (s, c) = sum.fold((0.0, 0.0), |(s, c), (i, v)| {
                let a = turn * k * (n + i) as f64;
                (s + v.0 as f64 * a.sin(), c + v.0 as f64 * a.cos())
            });
            s * s + c * c
        };
        let rest: f64 = (2..=15).map(|k| level(k as f64)).sum();
        10.0 * (rest / level(1.0)).log10()
    }

    #[test]
    fn two_gains_bend_a_held_bass_less_than_one() {
        for (hz, least) in [(30.0, 12.0), (40.0, 15.0), (60.0, 12.0)] {
            let one = bends(Ceiling::new(48_000.0, 2.0, false), hz);
            let two = bends(in_two(48_000.0, 2.0, false), hz);
            assert!(
                two < one - least,
                "{hz} Hz: {two:.1} dB added by two, {one:.1} by one"
            );
        }
    }

    // A strike over a held tone that is itself under the ceiling: how
    // long the tone is turned down for it.
    #[test]
    fn what_stands_under_a_strike_is_turned_down_for_less_with_two_gains() {
        let rate = 48_000.0;
        // Half of it for a third as long, and half let go over 50 ms: so
        // the deep part of it is over sooner. How long it is 4 dB down.
        let deep = |mut ceiling: Ceiling| {
            (0..24_000)
                .filter(|i| {
                    let strike = if (9_600..9_640).contains(i) { 2.0 } else { 0.5 };
                    ceiling.next(strike, strike);
                    ceiling.gain() < 0.63
                })
                .count()
        };
        let (two, one) = (
            deep(in_two(rate, 2.0, false)),
            deep(Ceiling::new(rate, 2.0, false)),
        );
        assert!(
            two * 3 <= one * 2,
            "{two} samples with two gains, {one} with one"
        );
    }

    // A hit on a held bass that is itself under the ceiling: how long the
    // bass is turned down with it, by more than a decibel. The slow gain
    // took half of every hit once, and a bass line under drums went down
    // with each of them and came back after it.
    #[test]
    fn a_hit_turns_the_bass_under_it_down_only_while_it_lands() {
        let rate = 48_000.0;
        let turn = TAU * 60.0 / rate as f64;
        let mut ceiling = in_two(rate, 2.0, false);
        let down = (0..96_000)
            .filter(|i| {
                let bass = 0.6 * (turn * *i as f64).sin();
                let t = (i % 12_000) as f64 / rate as f64;
                let hit = 2.0 * (-t / 0.002).exp() * (TAU * 2_000.0 * t).sin();
                ceiling.next((bass + hit) as f32, (bass + hit) as f32);
                *i >= 48_000 && ceiling.gain() < 0.89
            })
            .count();
        let each = down as f32 / 4.0 / 48.0;
        println!("{each:.1} ms at each hit");
        assert!(each < 7.0, "{each:.1} ms at each hit");
    }

    #[test]
    fn what_is_over_all_the_time_is_left_to_the_slow_gain() {
        let mut ceiling = in_two(48_000.0, 2.0, false);
        let turn = TAU * 1000.0 / 48_000.0;
        let mut quick = [0.0f64; 2];
        for i in 0..48_000 {
            let x = (2.0 * (turn * i as f64).sin()) as f32;
            ceiling.next(x, x);
            let slow = ceiling.pair.leads[0][ceiling.pair.lead_at];
            let left = 20.0 * (f64::from(ceiling.gain()) / slow).log10();
            quick[usize::from(i >= 24_000)] = quick[usize::from(i >= 24_000)].min(left);
        }
        assert!(quick[0] < -2.5, "at first the quick gain has it: {quick:?}");
        assert!(quick[1] > -0.1, "and then next to nothing: {quick:?}");
    }

    #[test]
    fn a_strike_on_one_side_moves_the_picture_only_as_far_as_strikes_are_let_part() {
        let apart = |link: f32, strikes: f32| {
            let mut ceiling = in_two(48_000.0, 2.0, false);
            ceiling.set_link(link);
            ceiling.set_strikes(strikes);
            (0..9_600)
                .map(|i| {
                    ceiling.next(if i == 4_800 { 4.0 } else { 0.1 }, 0.1);
                    let [l, r] = ceiling.gains();
                    (20.0 * (r / l).log10()).abs()
                })
                .fold(0.0f32, f32::max)
        };
        assert_eq!(apart(1.0, 1.0), 0.0);
        // 12 dB over, and no bass in it: the quick gain has all of it.
        for (strikes, most) in [(0.5, 6.0), (0.0, 12.0)] {
            let read = apart(1.0, strikes);
            assert!((read - most).abs() < 0.3, "{strikes}: {read} dB for {most}");
        }
        assert!(apart(0.0, 0.0) > 11.5);
    }

    #[test]
    fn from_one_gain_to_two_and_back_while_it_plays_the_ceiling_holds_and_makes_no_step() {
        let rate = 48_000.0;
        let turn = TAU * 80.0 / rate as f64;
        // Turned over again before the change is done, too.
        let turns = [
            9_000, 20_000, 31_000, 31_100, 31_150, 45_000, 60_000, 60_300,
        ];
        for release in [None, Some(Release::FOLLOWS)] {
            let mut ceiling = Ceiling::new(rate, 2.0, false);
            ceiling.set_release(release);
            ceiling.set_strikes(0.3);
            let (mut two, mut last, mut steepest) = (false, [0.0f32; 2], 0.0f32);
            for i in 0..96_000 {
                if turns.contains(&i) {
                    two = !two;
                    ceiling.set_two(two);
                }
                let x = (3.0 * (turn * i as f64).sin()) as f32;
                let (l, r) = ceiling.next(x, 0.2 * x);
                assert!(l.abs() <= 1.0 && r.abs() <= 1.0, "at {i}");
                if i > 1000 {
                    steepest = steepest.max((l - last[0]).abs()).max((r - last[1]).abs());
                }
                last = [l, r];
            }
            assert_eq!(ceiling.clamped(), 0);
            assert!(steepest < 0.035, "{release:?}: a step of {steepest}");
            assert!(!ceiling.going_over, "{release:?}: never got there");
        }
    }

    #[test]
    fn a_lower_ceiling_is_held_for_all_that_arrives_after_it_is_set() {
        let rate = 48_000.0;
        let mut ceiling = Ceiling::new(rate, 3.0, false);
        ceiling.set_ceiling(1.0);
        let late = ceiling.delay();
        let x: Vec<f64> = (0..LONG / 2)
            .map(|i| 1.5 * (TAU * 100.0 * i as f64 / rate as f64).sin())
            .collect();
        for i in 0..x.len() + late {
            if i == 3000 {
                ceiling.set_ceiling(0.5);
            }
            let v = x.get(i).copied().unwrap_or(0.0) as f32;
            let (l, _) = ceiling.next(v, v);
            let arrived = i as i64 - late as i64;
            let held = if arrived >= 3000 { 0.5 } else { 1.0 };
            assert!(l.abs() <= held, "at {arrived}: {l}");
        }
    }

    #[test]
    fn silence_stays_silent_and_a_number_that_is_not_one_goes_no_further() {
        for true_peak in [false, true] {
            let rate = 48_000.0;
            let mut ceiling = Ceiling::new(rate, 3.0, true_peak);
            let late = ceiling.delay();
            for _ in 0..4 * late + 100 {
                assert_eq!(ceiling.next(0.0, 0.0), (0.0, 0.0));
            }
            let x: Vec<f32> = (0..20 * late + 4000)
                .map(|i| match i {
                    1000 => f32::NAN,
                    1001 => f32::INFINITY,
                    1002 => f32::NEG_INFINITY,
                    _ => 0.5 * (i as f32 * 0.01).sin(),
                })
                .collect();
            let out: Vec<(f32, f32)> = x.iter().map(|&v| ceiling.next(v, v)).collect();
            assert!(out.iter().all(|(l, r)| l.is_finite() && r.is_finite()));
            // Once what was not a number has passed, the sound again,
            // untouched with true peak off.
            if !true_peak {
                for i in 1003 + 2 * late..x.len() {
                    assert_eq!(out[i].0, x[i - late], "at {i}");
                }
            }
            assert_eq!(ceiling.gain(), 1.0);
        }
    }
}
