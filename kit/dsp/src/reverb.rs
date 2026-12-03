//! Reverberation: the sound of a room after the sound has stopped. A
//! base good enough that a plugin's own twist is what is heard, and
//! not the network (`docs/reverb.md` is why it is built this way).
//!
//! Two parts, sixteen channels wide throughout:
//!
//! - A diffuser: four steps, each a different delay on every channel,
//!   a shuffle with some channels turned over, and a Hadamard mix
//!   that spreads every echo over all sixteen. One echo in is 65,536
//!   out, with no feedback and so no ring of its own, which a row of
//!   allpass filters has.
//! - A loop: sixteen delay lines of unlike lengths fed back through a
//!   Householder mix, which loses nothing. All the decay is in one
//!   filter on each line, whose loss in decibels is in proportion to
//!   that line's length, so every line dies away at the same rate
//!   and the time to fall 60 dB can be set, by pitch, in seconds.
//!
//! A few of the loop's lines can wander in length, slowly and each at
//! its own pace, which keeps any one pitch from standing out in a
//! long tail. Frozen, the loop loses nothing and takes nothing in.
//!
//! What comes out is the room alone, with nothing of the sound that
//! went in: the plugin mixes the two. The filters' memory is in
//! doubles (`docs/quality.md`, "Doubles"). Nothing allocates after
//! `new`.

use crate::oversample::{Half, PLAYING_DB, Taps, design};
use std::f64::consts::PI;

/// How many channels the diffuser and the loop are wide.
const N: usize = 16;
const STEPS: usize = 4;
// The longest delay of each diffuser step at a size of one, in
// seconds: each twice the last, so the echoes of one step fall
// between those of the next.
const STEP_SECS: [f32; STEPS] = [0.012, 0.024, 0.048, 0.096];
// The loop's lines at a size of one, shortest and longest.
const LOOP_SECS: (f32, f32) = (0.070, 0.160);
/// The smallest and largest room.
pub const SIZE: (f32, f32) = (0.25, 2.0);
/// How many pitches the decay is set at, and which: two octaves apart
/// from the bottom of the bass to the top of hearing.
pub const BANDS: usize = 5;
pub const DECAY_AT: [f32; BANDS] = [63.0, 250.0, 1000.0, 4000.0, 16_000.0];
// Above this rate a room runs at half the host's rate, or at a
// quarter above twice it, between two of the oversampler's half-band
// filters: nothing a room adds over 24 kHz is heard, and run at the
// host's own 96 kHz its work was twice what it is at 48, which is a
// tenth of a core.
const HIGHEST_OWN_RATE: f32 = 64_000.0;
const MOST_HALVINGS: usize = 2;
// A line's length moves this share of the way to where it is wanted
// each sample: a change of size is a glide and not a click.
const GLIDE: f32 = 0.0005;
// Every fourth line of the loop wanders, by up to this many
// milliseconds each way, at paces from this many hertz.
const WANDERERS: usize = N / 4;
const WANDER_MS: f32 = 0.6;
const WANDER_HZ: f32 = 0.31;

/// How a room is set. Put to `Reverb::set` as often as once a block.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Room {
    /// The room's size, `SIZE.0` to `SIZE.1`: every delay in it is
    /// this many times its length at one.
    pub size: f32,
    /// The five pitches the decay is set at, in Hz, lowest first:
    /// `DECAY_AT` unless moved. Each is kept an octave or more over
    /// the one before, the lowest at 20 Hz or over and the highest
    /// under what the rate can carry.
    pub at: [f32; BANDS],
    /// Seconds to fall 60 dB at each of `at`, lowest first, and
    /// between them a smooth line through the five. Neighbours more
    /// than about four to one apart are met less closely.
    pub decay: [f32; BANDS],
    /// How far the wandering lines wander, 0 to 1.
    pub wander: f32,
    /// Holds what is in the loop for as long as it is set, and lets
    /// nothing more in.
    pub frozen: bool,
}

impl Default for Room {
    fn default() -> Self {
        Self {
            size: 1.0,
            at: DECAY_AT,
            decay: [2.4, 2.2, 2.0, 1.5, 0.8],
            wander: 0.5,
            frozen: false,
        }
    }
}

// Sixteen delay lines whose lengths can glide and be read between
// samples, kept as one: a sample of each side by side, so a write is
// sixteen neighbours and not sixteen places, which is most of what a
// room costs.
#[derive(Debug, Clone)]
struct Bank {
    buf: Vec<f32>,
    // How many samples of each line there is room for, less one.
    mask: usize,
    at: usize,
    // How many samples have been written since the bank was last
    // cleared: anything further back reads as nought. Clearing marks
    // it empty instead of emptying it, which for a room's seconds of
    // memory would take longer than a small buffer lasts.
    fresh: usize,
    len: [f32; N],
    want: [f32; N],
    // The lengths as whole numbers, for when they are at rest.
    whole: [usize; N],
    // Whether any length is on its way to where it is wanted.
    moving: bool,
}

impl Bank {
    fn new(longest: usize) -> Self {
        let room = longest.next_power_of_two().max(8);
        Self {
            buf: vec![0.0; room * N],
            mask: room - 1,
            at: 0,
            fresh: 0,
            len: [1.0; N],
            want: [1.0; N],
            whole: [1; N],
            moving: false,
        }
    }

    fn clear(&mut self) {
        self.fresh = 0;
        self.len = self.want;
        self.whole = self.want.map(|want| want as usize);
        self.moving = false;
    }

    // Where each line is wanted from here on.
    fn ask(&mut self, want: [f32; N]) {
        self.want = want;
        self.moving = self.len != self.want;
        self.whole = self.want.map(|want| want as usize);
    }

    // The sample of line `i` written `back` writes before the last,
    // or nought if that was before the bank was cleared.
    #[inline]
    fn tap(&self, i: usize, back: usize) -> f32 {
        match back < self.fresh {
            true => self.buf[((self.at + self.mask + 1 - back) & self.mask) * N + i],
            false => 0.0,
        }
    }

    // What went into line `i` `back` samples ago. On a whole number
    // it is that sample as it was; between two, a curve through four.
    #[inline]
    fn read(&self, i: usize, back: f32) -> f32 {
        let whole = back as usize;
        let part = back - whole as f32;
        if part == 0.0 {
            return self.tap(i, whole);
        }
        // A curve through the sample before `whole` and the three
        // from it on.
        let (y0, y1, y2, y3) = (
            self.tap(i, whole.saturating_sub(1)),
            self.tap(i, whole),
            self.tap(i, whole + 1),
            self.tap(i, whole + 2),
        );
        let c1 = 0.5 * (y2 - y0);
        let c2 = y0 - 2.5 * y1 + 2.0 * y2 - 0.5 * y3;
        let c3 = 0.5 * (y3 - y0) + 1.5 * (y1 - y2);
        ((c3 * part + c2) * part + c1) * part + y1
    }

    // Every length a step nearer to where it is wanted; once one is
    // there it is exactly there, and its reads are whole again. With
    // none on its way there is nothing to do, which is nearly always.
    #[inline]
    fn glide(&mut self) {
        if !self.moving {
            return;
        }
        let mut moving = false;
        for (len, want) in self.len.iter_mut().zip(self.want) {
            let gap = want - *len;
            *len = match gap.abs() < 0.01 {
                true => want,
                false => *len + gap * GLIDE,
            };
            moving |= *len != want;
        }
        self.moving = moving;
    }

    // What went into every line its own length ago, less `less`
    // samples. With the lengths at rest and the bank full, which is
    // nearly always, that is sixteen plain loads.
    #[inline]
    fn read_all(&self, less: usize) -> [f32; N] {
        if self.moving || self.fresh <= self.mask {
            return std::array::from_fn(|i| self.read(i, self.len[i] - less as f32));
        }
        let from = self.at + self.mask + 1 + less;
        std::array::from_fn(|i| self.buf[((from - self.whole[i]) & self.mask) * N + i])
    }

    #[inline]
    fn write(&mut self, x: &[f32; N]) {
        self.at = (self.at + 1) & self.mask;
        self.buf[self.at * N..self.at * N + N].copy_from_slice(x);
        self.fresh = (self.fresh + 1).min(self.mask + 1);
    }
}

// The loss of one line: a gain, which is the middle band's, and four
// filters for the bands either side of it, a shelf at each end and a
// bell at each of the two between. Second order, memory in doubles.
const FILTERS: usize = BANDS - 1;
// The lowest a pitch is put, and the highest as a share of the rate.
const LOWEST_HZ: f64 = 20.0;
const HIGHEST_OF_RATE: f64 = 0.4;

// The five pitches as asked, put where they can be met: each a number,
// an octave or more over the one before, the lowest at `LOWEST_HZ` or
// over and the highest under what the rate can carry. Each is given
// room for those over it, so the five always fit.
fn placed(at: [f32; BANDS], rate: f32) -> [f64; BANDS] {
    let top = rate as f64 * HIGHEST_OF_RATE;
    let mut hz = [0.0; BANDS];
    for k in 0..BANDS {
        let asked = match at[k].is_finite() {
            true => at[k] as f64,
            false => DECAY_AT[k] as f64,
        };
        let floor = match k {
            0 => LOWEST_HZ,
            _ => hz[k - 1] * 2.0,
        };
        let over = (BANDS - 1 - k) as i32;
        hz[k] = asked.clamp(floor, top / 2f64.powi(over));
    }
    hz
}

// Where a room's five pitches are, as its filters need them: each as
// an angle, the two shelves' corners, and how sharp the two bells are.
#[derive(Debug, Clone, Copy)]
struct Places {
    turns: [f64; BANDS],
    corners: (f64, f64),
    sharp: [f64; 2],
}

impl Places {
    fn new(hz: &[f64; BANDS], rate: f32) -> Self {
        let turn = |hz: f64| 2.0 * PI * hz / rate as f64;
        // A bell is as wide as half the way between its neighbours,
        // so that neighbours meet halfway; two octaves, with the five
        // where they are by default.
        let sharp = |k: usize| {
            let wide = 2f64.powf((hz[k + 1] / hz[k - 1]).log2() * 0.5);
            wide.sqrt() / (wide - 1.0)
        };
        Self {
            turns: hz.map(turn),
            // A shelf's corner is halfway, as a ratio, to the next
            // pitch in.
            corners: (
                turn((hz[0] * hz[1]).sqrt()),
                turn((hz[3] * hz[4]).sqrt()).min(2.6),
            ),
            sharp: [sharp(1), sharp(3)],
        }
    }
}
// How many times a line's five gains are tried and put right.
const TRIES: usize = 6;
// How near the five pitches are to be before the trying stops, as a
// share of the fall asked.
const NEAR: f64 = 0.003;

#[derive(Debug, Clone, Copy, Default)]
struct Loss {
    gain: f64,
    filters: [[f64; 5]; FILTERS],
    z: [[f64; 2]; FILTERS],
}

// A shelf of `gain` (as a ratio) below or above `turn` (the corner as
// a share of the rate, times two pi), as steep as a shelf goes
// without a bump.
fn shelf(gain: f64, turn: f64, high: bool) -> [f64; 5] {
    let a = gain.sqrt();
    let (sin, cos) = turn.sin_cos();
    let alpha = sin / 2.0 * 2f64.sqrt();
    let root = 2.0 * a.sqrt() * alpha;
    // The low shelf's numbers; the high shelf's are the same with
    // the sign of every cosine turned.
    let c = if high { -cos } else { cos };
    let b0 = a * ((a + 1.0) - (a - 1.0) * c + root);
    let b1 = 2.0 * a * ((a - 1.0) - (a + 1.0) * c);
    let b2 = a * ((a + 1.0) - (a - 1.0) * c - root);
    let a0 = (a + 1.0) + (a - 1.0) * c + root;
    let a1 = -2.0 * ((a - 1.0) + (a + 1.0) * c);
    let a2 = (a + 1.0) + (a - 1.0) * c - root;
    let odd = if high { -1.0 } else { 1.0 };
    [b0 / a0, odd * b1 / a0, b2 / a0, odd * a1 / a0, a2 / a0]
}

// A bell of `gain` at `turn`, as sharp as `sharp` (its pitch over its
// width).
fn bell(gain: f64, turn: f64, sharp: f64) -> [f64; 5] {
    let a = gain.sqrt();
    let (sin, cos) = turn.sin_cos();
    let alpha = sin / (2.0 * sharp);
    let a0 = 1.0 + alpha / a;
    [
        (1.0 + alpha * a) / a0,
        -2.0 * cos / a0,
        (1.0 - alpha * a) / a0,
        -2.0 * cos / a0,
        (1.0 - alpha / a) / a0,
    ]
}

// How many dB a filter gives at `turn`.
fn filter_db(c: &[f64; 5], turn: f64) -> f64 {
    let (re1, im1) = (turn.cos(), -turn.sin());
    let (re2, im2) = ((2.0 * turn).cos(), -(2.0 * turn).sin());
    let top = (c[0] + c[1] * re1 + c[2] * re2, c[1] * im1 + c[2] * im2);
    let under = (1.0 + c[3] * re1 + c[4] * re2, c[3] * im1 + c[4] * im2);
    10.0 * ((top.0 * top.0 + top.1 * top.1) / (under.0 * under.0 + under.1 * under.1)).log10()
}

// The four filters for these gains in dB: the low shelf, the two
// bells and the high shelf.
fn filters(db: &[f64; BANDS], at: &Places) -> [[f64; 5]; FILTERS] {
    let ratio = |db: f64| 10f64.powf(db / 20.0);
    [
        shelf(ratio(db[0]), at.corners.0, false),
        bell(ratio(db[1]), at.turns[1], at.sharp[0]),
        bell(ratio(db[3]), at.turns[3], at.sharp[1]),
        shelf(ratio(db[4]), at.corners.1, true),
    ]
}

// What is given at each band's pitch for each dB asked of each band:
// a filter gives a little at its neighbours' pitches as well as its
// own. Row by pitch, column by band; the middle band's column is the
// gain, which is the same at every pitch.
type Shares = [[f64; BANDS]; BANDS];

fn shares(at: &Places) -> Shares {
    let mut out = [[0.0; BANDS]; BANDS];
    for band in 0..BANDS {
        let mut probe = [0.0; BANDS];
        probe[band] = -1.0;
        let made = filters(&probe, at);
        for (pitch, row) in out.iter_mut().enumerate() {
            row[band] = match band {
                2 => 1.0,
                0 | 1 => -filter_db(&made[band], at.turns[pitch]),
                _ => -filter_db(&made[band - 1], at.turns[pitch]),
            };
        }
    }
    out
}

// The five gains that, through `shares`, come to `want`: five sums in
// five unknowns, by elimination.
fn solve(shares: &Shares, want: [f64; BANDS]) -> [f64; BANDS] {
    let mut m = [[0.0; BANDS + 1]; BANDS];
    for (row, (share, want)) in m.iter_mut().zip(shares.iter().zip(want)) {
        row[..BANDS].copy_from_slice(share);
        row[BANDS] = want;
    }
    for col in 0..BANDS {
        let pivot = (col..BANDS)
            .max_by(|a, b| m[*a][col].abs().total_cmp(&m[*b][col].abs()))
            .unwrap_or(col);
        m.swap(col, pivot);
        let lead = m[col][col];
        if lead.abs() < 1e-12 {
            continue;
        }
        for row in 0..BANDS {
            if row != col {
                let by = m[row][col] / lead;
                let lead_row = m[col];
                for (cell, lead) in m[row].iter_mut().zip(lead_row).skip(col) {
                    *cell -= by * lead;
                }
            }
        }
    }
    std::array::from_fn(|k| match m[k][k].abs() < 1e-12 {
        true => 0.0,
        false => m[k][BANDS] / m[k][k],
    })
}

impl Loss {
    // How many dB the line gives each time round, at `turn`.
    #[cfg(test)]
    fn db_of(&self, turn: f64) -> f64 {
        let filtered: f64 = self.filters.iter().map(|c| filter_db(c, turn)).sum();
        20.0 * self.gain.log10() + filtered
    }

    // The middle band's gain is the line's own; the outer four are
    // asked for what they give over it.
    fn put(&mut self, db: &[f64; BANDS], at: &Places) {
        self.gain = 10f64.powf(db[2] / 20.0);
        self.filters = filters(db, at);
    }

    // The line's loss each time round, to be `want` dB at the five
    // pitches. A filter's reach into its neighbours is not in
    // proportion to its gain once the gain is large, as a long
    // line's is, so the five gains are found by trying: each try
    // measures what share of its gain each filter really gives at
    // each pitch, as it stands, and solves again with those.
    fn set(&mut self, want: [f64; BANDS], at: &Places, small: &Shares) {
        let mut db = solve(small, want);
        // The nearest try so far, and how near: a room that asks a
        // line for more than its filters can give (a fall much
        // shorter than the line is long, beside a long one) is never
        // met, and the tries then wander. The nearest is kept.
        let mut best = (f64::MAX, db);
        for _ in 0..TRIES {
            self.put(&db, at);
            let mut shares = *small;
            let mut worst = 0.0f64;
            for (pitch, row) in shares.iter_mut().enumerate() {
                let mut given = db[2];
                for (filter, band) in [0, 1, 3, 4].into_iter().enumerate() {
                    let gives = filter_db(&self.filters[filter], at.turns[pitch]);
                    given += gives;
                    // A small gain is in proportion, and dividing by
                    // one says nothing. A filter asked for more than it
                    // can give may give nothing at all at a pitch (minus
                    // infinity in dB), which says nothing either.
                    if db[band].abs() > 3.0 && gives.is_finite() {
                        row[band] = gives / db[band];
                    }
                }
                // A try that is not a number anywhere is as far off as
                // can be: `max` alone would pass over it, and keep it
                // as the nearest.
                let off = (given / want[pitch] - 1.0).abs();
                worst = match off.is_finite() {
                    true => worst.max(off),
                    false => f64::INFINITY,
                };
            }
            if worst < best.0 && db.iter().all(|d| d.is_finite()) {
                best = (worst, db);
            }
            // Near enough: an ordinary room is there in a try or two.
            if worst < NEAR {
                return;
            }
            // Half way to the new answer: the whole way overshoots
            // and the tries swing either side of it.
            let next = solve(&shares, want);
            (0..BANDS).for_each(|k| db[k] = 0.5 * (db[k] + next[k]));
        }
        // If no try came out a number, the line falls as asked in the
        // middle at every pitch: a room, if not the one asked for.
        let mut db = match best.0.is_finite() {
            true => best.1,
            false => [want[2]; BANDS],
        };
        self.put(&db, at);
        // The nearest try meets the five pitches as nearly as it can,
        // but between them it may lose less than any pitch asked, or
        // nothing, and a line that loses nothing rings for ever and
        // one that gains grows without end. A shelf or a bell never
        // gives more than the larger of its own gain and nothing, so
        // the line as a whole never gives more than its middle gain
        // and every filter's boost together. Where that could come to
        // nothing or more, the whole line is turned down until it
        // comes to the least loss asked; where it cannot, the try is
        // left as it is, which is every room that can be met.
        let least = want.iter().fold(f64::MIN, |a, b| a.max(*b));
        let boosts: f64 = [0, 1, 3, 4].iter().map(|&band| db[band].max(0.0)).sum();
        if db[2] + boosts >= 0.0 {
            db[2] -= db[2] + boosts - least;
            self.put(&db, at);
        }
    }

    #[inline]
    fn next(&mut self, x: f32) -> f32 {
        let mut x = x as f64 * self.gain;
        for (c, z) in self.filters.iter().zip(&mut self.z) {
            let y = c[0] * x + z[0];
            z[0] = c[1] * x - c[3] * y + z[1];
            z[1] = c[2] * x - c[4] * y;
            x = y;
        }
        x as f32
    }
}

// A mix that spreads each channel evenly over all, and loses nothing.
#[inline]
fn hadamard(x: &mut [f32; N]) {
    let mut span = 1;
    while span < N {
        let mut i = 0;
        while i < N {
            for j in i..i + span {
                let (a, b) = (x[j], x[j + span]);
                x[j] = a + b;
                x[j + span] = a - b;
            }
            i += 2 * span;
        }
        span *= 2;
    }
    x.iter_mut().for_each(|v| *v *= 0.25);
}

// A mix that sends each channel mostly back to itself and a little
// to all, and loses nothing: enough to share the sound round the
// loop without locking its lines together.
#[inline]
fn householder(x: &mut [f32; N]) {
    let sum: f32 = x.iter().sum::<f32>() * (2.0 / N as f32);
    x.iter_mut().for_each(|v| *v -= sum);
}

// Numbers that look scattered and are the same every time.
struct Scatter(u32);

impl Scatter {
    fn next(&mut self) -> f32 {
        self.0 = self.0.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        (self.0 >> 8) as f32 / (1 << 24) as f32
    }
}

struct Step {
    lines: Bank,
    // Each channel's delay at a size of one, in samples.
    secs: [f32; N],
    from: [usize; N],
    turned: [f32; N],
}

pub struct Reverb {
    // The rate the room itself runs at: the host's, or a half or a
    // quarter of it (`HIGHEST_OWN_RATE`).
    rate: f32,
    halvings: usize,
    taps: [Taps; MOST_HALVINGS],
    // For each side, a half-band for each halving on the way down to
    // the room's rate and on the way back up, the host's samples
    // gathered until there are enough for one of the room's, and
    // the room's last brought back up, given out one at a time.
    down: [[Half; MOST_HALVINGS]; 2],
    up: [[Half; MOST_HALVINGS]; 2],
    gathered: [[f32; 1 << MOST_HALVINGS]; 2],
    given: [[f32; 1 << MOST_HALVINGS]; 2],
    at: usize,
    steps: Vec<Step>,
    lines: Bank,
    secs: [f32; N],
    losses: [Loss; N],
    // Where each wandering line is in its wander, and its pace.
    turn: [f32; WANDERERS],
    pace: [f32; WANDERERS],
    // What each wandering line's allpass last gave.
    passed: [f32; WANDERERS],
    wander: f32,
    frozen: bool,
    set: Option<Room>,
}

impl Reverb {
    pub fn new(host_rate: f32) -> Self {
        let mut halvings = 0;
        let mut rate = host_rate;
        while rate > HIGHEST_OWN_RATE && halvings < MOST_HALVINGS {
            rate *= 0.5;
            halvings += 1;
        }
        let mut scatter = Scatter(0x5eed_1234);
        let room = |secs: f32| (secs * SIZE.1 * rate) as usize + 8;
        let steps = STEP_SECS
            .iter()
            .map(|longest| {
                // Each channel's delay falls in its own sixteenth of
                // the step, so none are bunched, and which channel
                // gets which is scattered.
                let mut order: [usize; N] = std::array::from_fn(|i| i);
                for i in (1..N).rev() {
                    order.swap(i, (scatter.next() * (i + 1) as f32) as usize);
                }
                let secs = std::array::from_fn(|i| {
                    longest * (order[i] as f32 + scatter.next()) / N as f32
                });
                let mut from: [usize; N] = std::array::from_fn(|i| i);
                for i in (1..N).rev() {
                    from.swap(i, (scatter.next() * (i + 1) as f32) as usize);
                }
                Step {
                    lines: Bank::new(room(*longest)),
                    secs,
                    from,
                    turned: std::array::from_fn(|_| match scatter.next() < 0.5 {
                        true => -1.0,
                        false => 1.0,
                    }),
                }
            })
            .collect();
        // The loop's lines step evenly, as a ratio, from the shortest
        // to the longest, each nudged so no two are a simple ratio.
        let secs = std::array::from_fn(|i| {
            let along = (i as f32 + 0.6 * (scatter.next() - 0.5)) / (N - 1) as f32;
            LOOP_SECS.0 * (LOOP_SECS.1 / LOOP_SECS.0).powf(along.clamp(0.0, 1.0))
        });
        let mut reverb = Self {
            rate,
            halvings,
            taps: std::array::from_fn(|stage| design(stage, PLAYING_DB)),
            down: [[Half::new(); MOST_HALVINGS]; 2],
            up: [[Half::new(); MOST_HALVINGS]; 2],
            gathered: [[0.0; 1 << MOST_HALVINGS]; 2],
            given: [[0.0; 1 << MOST_HALVINGS]; 2],
            at: 0,
            steps,
            lines: Bank::new(room(LOOP_SECS.1)),
            secs,
            losses: [Loss::default(); N],
            turn: std::array::from_fn(|i| i as f32 / WANDERERS as f32),
            pace: std::array::from_fn(|i| WANDER_HZ * 1.37f32.powi(i as i32) / rate),
            passed: [0.0; WANDERERS],
            wander: 0.0,
            frozen: false,
            set: None,
        };
        reverb.set(&Room::default());
        reverb.reset();
        reverb
    }

    /// Silence, with every length where it is wanted. Quick: what is
    /// in the lines is marked as gone, not cleared.
    pub fn reset(&mut self) {
        self.turn = std::array::from_fn(|i| i as f32 / WANDERERS as f32);
        self.passed = [0.0; WANDERERS];
        self.down = [[Half::new(); MOST_HALVINGS]; 2];
        self.up = [[Half::new(); MOST_HALVINGS]; 2];
        self.gathered = [[0.0; 1 << MOST_HALVINGS]; 2];
        self.given = [[0.0; 1 << MOST_HALVINGS]; 2];
        self.at = 0;
        self.steps
            .iter_mut()
            .map(|step| &mut step.lines)
            .chain([&mut self.lines])
            .for_each(Bank::clear);
        self.losses
            .iter_mut()
            .for_each(|loss| loss.z = [[0.0; 2]; FILTERS]);
    }

    /// The room as it is to be from here on. A change of size glides.
    pub fn set(&mut self, room: &Room) {
        if self.set.as_ref() == Some(room) {
            return;
        }
        self.set = Some(*room);
        let size = room.size.clamp(SIZE.0, SIZE.1);
        for step in &mut self.steps {
            let rate = self.rate;
            step.lines
                .ask(step.secs.map(|secs| (secs * size * rate).round().max(1.0)));
        }
        (self.wander, self.frozen) = (room.wander.clamp(0.0, 1.0), room.frozen);
        let at = Places::new(&placed(room.at, self.rate), self.rate);
        let shares = shares(&at);
        let rate = self.rate;
        self.lines
            .ask(self.secs.map(|secs| (secs * size * rate).round().max(4.0)));
        for i in 0..N {
            // A line loses, each time round, 60 dB times the share
            // its length is of the time asked: so every line falls
            // at the one rate.
            let secs = (self.lines.want[i] / self.rate) as f64;
            let want = room
                .decay
                .map(|decay| -60.0 * secs / (decay as f64).max(0.05));
            self.losses[i].set(want, &at, &shares);
        }
    }

    /// One sample of the sound in; one of the room out, and nothing
    /// of the sound itself.
    #[inline]
    pub fn next(&mut self, left: f32, right: f32) -> (f32, f32) {
        if self.halvings == 0 {
            return self.room(left, right);
        }
        let n = 1 << self.halvings;
        let at = self.at;
        self.gathered[0][at] = left;
        self.gathered[1][at] = right;
        let out = (self.given[0][at], self.given[1][at]);
        self.at += 1;
        if self.at == n {
            self.at = 0;
            let (taps, halvings) = (&self.taps, self.halvings);
            let [l, r] = std::array::from_fn(|ch| {
                fall(&mut self.down[ch], taps, halvings, &self.gathered[ch])
            });
            let (l, r) = self.room(l, r);
            for (ch, y) in [l, r].into_iter().enumerate() {
                rise(
                    &mut self.up[ch],
                    &self.taps,
                    self.halvings,
                    y,
                    &mut self.given[ch],
                );
            }
        }
        out
    }

    // One sample of the room at its own rate.
    #[inline]
    fn room(&mut self, left: f32, right: f32) -> (f32, f32) {
        // The sound goes into every channel, left and right by turns.
        let (left, right) = match self.frozen {
            true => (0.0, 0.0),
            false => (left, right),
        };
        let mut x: [f32; N] = std::array::from_fn(|i| if i % 2 == 0 { left } else { right });
        for step in &mut self.steps {
            step.lines.write(&x);
            step.lines.glide();
            let y = step.lines.read_all(0);
            x = std::array::from_fn(|i| y[step.from[i]] * step.turned[i]);
            hadamard(&mut x);
        }
        // Round the loop: what each line gave a length ago, less its
        // loss, mixed, and back in with the diffused sound.
        self.lines.glide();
        let mut back = self.lines.read_all(1);
        if self.wander > 0.0 {
            // The wandering lines are read a little further back, by
            // an amount that swings slowly. The swing is two arcs for
            // a sine: near enough for a wander, and no sine to work
            // out four times a sample. Between two samples the line
            // is read through an allpass, which delays by a part of
            // a sample and loses nothing at any pitch: a curve drawn
            // through the samples dulls the top a little each time
            // round, which over a long tail is a faster fall up there
            // than was asked, and a frozen room that fades.
            let reach = self.wander * WANDER_MS * 0.001 * self.rate;
            for k in 0..WANDERERS {
                let i = k * (N / WANDERERS);
                self.turn[k] += self.pace[k];
                self.turn[k] -= self.turn[k].floor();
                let x = 2.0 * self.turn[k] - 1.0;
                let swing = -4.0 * x * (1.0 - x.abs());
                let back_by = self.lines.len[i] - 1.0 + (1.0 + swing) * reach;
                // A whole number of samples and a part from a half to
                // one and a half, where the allpass is at its best.
                let whole = (back_by - 0.5) as usize;
                let part = back_by - whole as f32;
                let eta = (1.0 - part) / (1.0 + part);
                let (newer, older) = (self.lines.tap(i, whole), self.lines.tap(i, whole + 1));
                let out = eta * (newer - self.passed[k]) + older;
                self.passed[k] = out;
                back[i] = out;
            }
        }
        if !self.frozen {
            for (heard, loss) in back.iter_mut().zip(&mut self.losses) {
                *heard = loss.next(*heard);
            }
        }
        let (mut out_l, mut out_r) = (0.0, 0.0);
        for (i, v) in back.iter().enumerate() {
            let sign = if (i / 2) % 2 == 0 { 1.0 } else { -1.0 };
            match i % 2 {
                0 => out_l += v * sign,
                _ => out_r += v * sign,
            }
        }
        householder(&mut back);
        let fed: [f32; N] = std::array::from_fn(|i| x[i] + back[i]);
        self.lines.write(&fed);
        // What comes out is the loop's lines, half to each side. The
        // diffused sound reaches them at once, so the room starts as
        // the diffuser's spread and carries on as the loop.
        let level = (2.0 / N as f32).sqrt();
        (out_l * level, out_r * level)
    }
}

// The host's samples down to one at the room's rate: a half-band a
// halving, the one nearest the host's rate first.
#[inline]
fn fall(
    halves: &mut [Half; MOST_HALVINGS],
    taps: &[Taps; MOST_HALVINGS],
    halvings: usize,
    x: &[f32],
) -> f32 {
    match halvings {
        1 => halves[0].fall(&taps[0], x[0], x[1]),
        _ => {
            let a = halves[1].fall(&taps[1], x[0], x[1]);
            let b = halves[1].fall(&taps[1], x[2], x[3]);
            halves[0].fall(&taps[0], a, b)
        }
    }
}

// One of the room's samples back up to as many as it stands for at
// the host's rate.
#[inline]
fn rise(
    halves: &mut [Half; MOST_HALVINGS],
    taps: &[Taps; MOST_HALVINGS],
    halvings: usize,
    y: f32,
    into: &mut [f32; 1 << MOST_HALVINGS],
) {
    let (a, b) = halves[0].rise(&taps[0], y);
    match halvings {
        1 => (into[0], into[1]) = (a, b),
        _ => {
            (into[0], into[1]) = halves[1].rise(&taps[1], a);
            (into[2], into[3]) = halves[1].rise(&taps[1], b);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const RATE: f32 = 48_000.0;

    // What a room gives back for a click on both sides.
    fn rung(rate: f32, room: &Room, secs: f32) -> (Vec<f32>, Vec<f32>) {
        let mut reverb = Reverb::new(rate);
        reverb.set(room);
        reverb.reset();
        (0..(rate * secs) as usize)
            .map(|i| {
                reverb.next(
                    if i == 0 { 1.0 } else { 0.0 },
                    if i == 0 { 1.0 } else { 0.0 },
                )
            })
            .unzip()
    }

    // How strong a sound is round one pitch, moment by moment: about
    // an octave of it. Wide, so that it holds enough of the room's
    // own pitches to fall smoothly, and rings for next to no time.
    fn band(sound: &[f32], rate: f32, hz: f32) -> Vec<f64> {
        let mut filters = [crate::Svf::new(rate); 4];
        filters.iter_mut().for_each(|f| f.set(hz, 1.0));
        sound
            .iter()
            .map(|x| (filters.iter_mut().fold(*x, |x, f| f.next(x).band) as f64).powi(2))
            .collect()
    }

    // Seconds to fall 60 dB, by Schroeder's way: the energy still to
    // come at each moment, and the slope of its fall from 5 to 35 dB
    // under where it starts.
    fn t60(power: &[f64], rate: f32) -> f32 {
        let mut left = 0.0f64;
        let to_come: Vec<f64> = power
            .iter()
            .rev()
            .map(|p| {
                left += p;
                left
            })
            .collect();
        let db = |i: usize| 10.0 * (to_come[power.len() - 1 - i] / left).log10();
        let at = |under: f64| {
            (0..power.len())
                .find(|i| db(*i) <= -under)
                .unwrap_or(power.len() - 1)
        };
        let (from, to) = (at(5.0), at(35.0));
        (to - from) as f32 / rate * 2.0
    }

    // How like noise a stretch is: the share of its samples further
    // from nought than its own spread, against what noise has (Abel
    // and Huang, 2006). Under 0.3 is echoes, over 0.7 is smooth.
    fn density(stretch: &[f32]) -> f32 {
        let spread = (stretch.iter().map(|x| x * x).sum::<f32>() / stretch.len() as f32).sqrt();
        let outside = stretch.iter().filter(|x| x.abs() > spread).count() as f32;
        outside / stretch.len() as f32 / 0.3173
    }

    // Rooms with unlike times, none more than four to one from its
    // neighbour: a hall, one time for all, a dark one, a bright one
    // with a boomy bottom, and a zigzag.
    const ROOMS: [[f32; BANDS]; 5] = [
        [2.4, 2.2, 2.0, 1.5, 0.8],
        [1.0, 1.0, 1.0, 1.0, 1.0],
        [4.0, 3.0, 1.5, 0.6, 0.3],
        [5.0, 1.6, 1.2, 1.4, 1.2],
        [1.0, 2.5, 0.9, 2.2, 0.8],
    ];

    fn turn(hz: f64, rate: f32) -> f64 {
        std::f64::consts::TAU * hz.min(rate as f64 * 0.4) / rate as f64
    }

    #[test]
    fn every_line_falls_at_the_rate_asked_at_the_five_pitches() {
        // The loop loses nothing but what its lines' filters take, so
        // the room falls as they do: each line's loss a second, at
        // each of the five pitches, is the time asked there to within
        // a fiftieth, at every rate.
        for rate in [44_100.0, 48_000.0, 96_000.0, 192_000.0] {
            for (k, decay) in ROOMS.into_iter().enumerate() {
                // The unlike rooms at up to an ordinary size: a
                // large room's lines are longer than their shortest
                // times, which no filter of this kind can meet.
                let sizes: &[f32] = if k < 2 {
                    &[0.25, 1.0, 2.0]
                } else {
                    &[0.25, 0.7]
                };
                for &size in sizes {
                    let mut reverb = Reverb::new(rate);
                    reverb.set(&Room {
                        decay,
                        size,
                        ..Room::default()
                    });
                    // The lines run at the room's own rate, which
                    // above 64 kHz is a half or a quarter of the
                    // host's.
                    let own = reverb.rate;
                    for (want, loss) in reverb.lines.want.iter().zip(&reverb.losses) {
                        let secs = (want / own) as f64;
                        for (hz, want) in DECAY_AT.iter().zip(decay) {
                            let got = -60.0 * secs / loss.db_of(turn(*hz as f64, own));
                            assert!(
                                (got / want as f64 - 1.0).abs() < 0.02,
                                "{rate}, {decay:?}, size {size}: {got} s at {hz} Hz"
                            );
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn between_the_five_the_time_runs_smoothly_from_one_to_the_next() {
        // Between two of the five pitches the time is between their
        // two times, give or take a tenth: no bump or dip of the
        // filters' own. Measured on a line of middling length.
        for decay in ROOMS {
            let mut reverb = Reverb::new(RATE);
            reverb.set(&Room {
                decay,
                ..Room::default()
            });
            let loss = &reverb.losses[8];
            let secs = (reverb.lines.want[8] / RATE) as f64;
            for band in 0..BANDS - 1 {
                let (lo, hi) = (
                    decay[band].min(decay[band + 1]),
                    decay[band].max(decay[band + 1]),
                );
                for step in 1..8 {
                    let hz = DECAY_AT[band] as f64 * 4f64.powf(step as f64 / 8.0);
                    let got = -60.0 * secs / loss.db_of(turn(hz, RATE));
                    assert!(
                        got > lo as f64 * 0.9 && got < hi as f64 * 1.1,
                        "{decay:?} at {hz:.0} Hz: {got} s, between {lo} and {hi}"
                    );
                }
            }
        }
    }

    #[test]
    fn between_the_five_every_line_still_falls_at_one_rate() {
        // What makes a room ring is one line holding a pitch longer
        // than the rest. At every pitch from 30 Hz to 18 kHz the
        // fastest and the slowest of the sixteen are within a
        // twentieth of each other, about what an ear can tell, for a
        // hall or one time for all, and within a twelfth for rooms
        // whose times are as unlike as these others.
        for (k, decay) in ROOMS.into_iter().enumerate() {
            let within = if k < 2 { 0.95 } else { 0.92 };
            let mut reverb = Reverb::new(RATE);
            reverb.set(&Room {
                decay,
                ..Room::default()
            });
            for step in 0..=60 {
                let hz = 30.0 * 600f64.powf(step as f64 / 60.0);
                let rates: Vec<f64> = reverb
                    .lines
                    .want
                    .iter()
                    .zip(&reverb.losses)
                    .map(|(want, loss)| loss.db_of(turn(hz, RATE)) / *want as f64)
                    .collect();
                let (least, most) = rates
                    .iter()
                    .fold((f64::MAX, f64::MIN), |(a, b), r| (a.min(*r), b.max(*r)));
                assert!(
                    most / least > within,
                    "{decay:?} at {hz:.0} Hz: {least} to {most}"
                );
            }
        }
    }

    #[test]
    fn the_room_as_heard_falls_in_the_time_asked() {
        // The same, measured from what comes out: an octave round
        // each pitch, both sides. One time for every pitch is met
        // within a twentieth. With unlike times an octave takes in
        // pitches that fall faster and slower than its middle, so the
        // measure itself is only good to a sixth or so.
        let rooms = [(ROOMS[1], 0.05), (ROOMS[0], 0.17), (ROOMS[2], 0.17)];
        for rate in [44_100.0, 48_000.0, 96_000.0] {
            for (decay, within) in rooms {
                let room = Room {
                    decay,
                    wander: 0.0,
                    ..Room::default()
                };
                let longest = decay.iter().fold(0.0f32, |a, b| a.max(*b));
                let (left, right) = rung(rate, &room, longest * 1.6);
                for (hz, want) in DECAY_AT.iter().zip(decay).take(4) {
                    let got = (t60(&band(&left, rate, *hz), rate)
                        + t60(&band(&right, rate, *hz), rate))
                        / 2.0;
                    assert!(
                        (got / want - 1.0).abs() < within,
                        "{rate}, {decay:?}: {got} s at {hz} Hz, asked {want}"
                    );
                }
            }
        }
    }

    #[test]
    fn the_time_holds_at_every_size_and_with_the_lines_wandering() {
        for (size, wander) in [(0.25, 0.0), (0.5, 1.0), (1.0, 1.0), (2.0, 0.0), (2.0, 1.0)] {
            let room = Room {
                size,
                wander,
                decay: [2.0; BANDS],
                ..Room::default()
            };
            let (left, _) = rung(RATE, &room, 3.5);
            let got = t60(&band(&left, RATE, 1000.0), RATE);
            assert!(
                (got / 2.0 - 1.0).abs() < 0.05,
                "size {size}, wander {wander}: {got}"
            );
        }
    }

    #[test]
    fn the_room_is_smooth_within_a_tenth_of_a_second_and_stays_so() {
        // Stretches of 20 ms. A room of echoes reads under 0.3.
        for size in [0.25, 1.0, 2.0] {
            let room = Room {
                size,
                ..Room::default()
            };
            let (left, _) = rung(RATE, &room, 1.0);
            let hop = (RATE * 0.02) as usize;
            let smooth = |from_ms: f32| {
                let from = (RATE * from_ms / 1000.0) as usize;
                left[from..]
                    .chunks_exact(hop)
                    .map(density)
                    .fold(f32::MAX, f32::min)
            };
            let by = 100.0 * size.max(0.5);
            assert!(smooth(by) > 0.7, "size {size}: {} from {by} ms", smooth(by));
        }
    }

    #[test]
    fn no_pitch_outlasts_the_rest() {
        // With one decay for every pitch, the room late on has the
        // colour it had early: in thirds of an octave, the late part
        // against the early part is the same fall everywhere, to
        // within a few dB. A ring is a band that falls less.
        let room = Room {
            decay: [2.0; BANDS],
            ..Room::default()
        };
        for wander in [0.0, 0.5] {
            let (left, _) = rung(RATE, &Room { wander, ..room }, 2.2);
            let n = RATE as usize;
            let falls: Vec<f32> = (0..24)
                .map(|k| {
                    let heard = band(&left, RATE, 100.0 * 2f32.powf(k as f32 / 3.6));
                    let power = |from: usize| -> f64 { heard[from..from + n / 2].iter().sum() };
                    (10.0 * (power(n * 3 / 2) / power(n / 4)).log10()) as f32
                })
                .collect();
            let mean = falls.iter().sum::<f32>() / falls.len() as f32;
            let off = falls.iter().map(|f| (f - mean).abs()).fold(0.0, f32::max);
            // 1.25 s at 2 s to 60 dB is 37.5 dB.
            assert!((mean + 37.5).abs() < 2.5, "wander {wander}: fell {mean} dB");
            assert!(
                off < 3.0,
                "wander {wander}: a band is {off} dB off: {falls:?}"
            );
        }
    }

    #[test]
    fn the_two_sides_of_the_room_are_not_alike() {
        let (left, right) = rung(RATE, &Room::default(), 1.5);
        let from = (RATE * 0.1) as usize;
        let dot = |a: &[f32], b: &[f32]| {
            a[from..]
                .iter()
                .zip(&b[from..])
                .map(|(x, y)| x * y)
                .sum::<f32>()
        };
        let alike = dot(&left, &right) / (dot(&left, &left) * dot(&right, &right)).sqrt();
        assert!(alike.abs() < 0.1, "{alike}");
        // And as loud as each other, within a dB.
        let balance = 10.0 * (dot(&left, &left) / dot(&right, &right)).log10();
        assert!(balance.abs() < 1.0, "{balance} dB");
    }

    #[test]
    fn frozen_the_room_loses_nothing_and_takes_nothing_in() {
        let mut reverb = Reverb::new(RATE);
        let mut room = Room {
            wander: 0.0,
            ..Room::default()
        };
        reverb.set(&room);
        let mut scatter = Scatter(7);
        for _ in 0..(RATE * 0.5) as usize {
            let x = scatter.next() - 0.5;
            reverb.next(x, -x);
        }
        room.frozen = true;
        reverb.set(&room);
        let mut power = |secs: f32, loud: f32| {
            (0..(RATE * secs) as usize)
                .map(|_| {
                    let (l, r) = reverb.next(loud, loud);
                    (l * l + r * r) as f64
                })
                .sum::<f64>()
                / (RATE * secs) as f64
        };
        // A loud sound put in while it is frozen changes nothing.
        let first = power(2.0, 0.0);
        let _ = power(26.0, 1.0);
        let last = power(2.0, 0.0);
        let change = 10.0 * (last / first).log10();
        assert!(
            first > 1e-6 && change.abs() < 0.2,
            "{change} dB after half a minute"
        );
    }

    #[test]
    fn a_change_of_size_is_a_glide_with_no_click() {
        let mut reverb = Reverb::new(RATE);
        let mut room = Room::default();
        let mut biggest = 0.0f32;
        let mut last = 0.0f32;
        for i in 0..(RATE * 2.0) as usize {
            if i == RATE as usize {
                room.size = 1.7;
                reverb.set(&room);
            }
            let x = (i as f32 * 0.02).sin() * 0.25;
            let (l, _) = reverb.next(x, x);
            assert!(l.is_finite());
            if i > RATE as usize - 100 {
                biggest = biggest.max((l - last).abs());
            }
            last = l;
        }
        assert!(biggest < 0.2, "a step of {biggest}");
    }

    #[test]
    fn silence_in_is_silence_out_and_the_longest_room_does_not_grow() {
        let mut reverb = Reverb::new(RATE);
        assert_eq!(reverb.next(0.0, 0.0), (0.0, 0.0));
        reverb.set(&Room {
            decay: [60.0; BANDS],
            size: 2.0,
            wander: 1.0,
            ..Room::default()
        });
        let mut scatter = Scatter(3);
        let mut loudest = 0.0f32;
        for _ in 0..(RATE * 20.0) as usize {
            let x = scatter.next() - 0.5;
            let (l, r) = reverb.next(x, x);
            loudest = loudest.max(l.abs()).max(r.abs());
        }
        assert!(loudest.is_finite() && loudest < 40.0, "{loudest}");
    }

    #[test]
    fn above_64_khz_the_room_runs_at_half_the_rate_and_sounds_the_same() {
        // Measured from what comes out, as above: at 88.2 and 96 kHz
        // (a half) and 192 kHz (a quarter) the room falls in the time
        // asked at each pitch, its level is that at the rate it runs
        // at within a decibel, it starts at most a millisecond and a
        // half later than it does there (the filters' own delay, heard
        // as a touch more pre-delay), and next to nothing comes out
        // over 34 kHz.
        let room = Room {
            decay: ROOMS[1],
            wander: 0.0,
            ..Room::default()
        };
        // How much of the room is round 1 kHz. A click has as much
        // there at any rate once counted per second; a click at a
        // high rate carries more over 24 kHz as well, which the room
        // does not.
        let level =
            |x: &[f32], rate: f32| (band(x, rate, 1000.0).iter().sum::<f64>() * rate as f64).sqrt();
        // When the first twentieth of its energy has come out.
        let onset = |x: &[f32], rate: f32| {
            let all: f32 = x.iter().map(|s| s * s).sum();
            let mut so_far = 0.0;
            x.iter()
                .position(|s| {
                    so_far += s * s;
                    so_far > all * 0.05
                })
                .unwrap_or(0) as f32
                / rate
        };
        for (rate, own) in [
            (88_200.0, 44_100.0),
            (96_000.0, 48_000.0),
            (192_000.0, 48_000.0),
        ] {
            let (plain, _) = rung(own, &room, 1.6);
            let plain_level = level(&plain, own);
            let (left, right) = rung(rate, &room, 1.6);
            for (hz, want) in DECAY_AT.iter().zip(room.decay).take(4) {
                let got = (t60(&band(&left, rate, *hz), rate)
                    + t60(&band(&right, rate, *hz), rate))
                    / 2.0;
                assert!(
                    (got / want - 1.0).abs() < 0.05,
                    "{rate}: {got} s at {hz} Hz, asked {want}"
                );
            }
            let db = 20.0 * (level(&left, rate) / plain_level).log10();
            assert!(db.abs() < 1.0, "{rate}: {db} dB from {own}");
            let late = onset(&left, rate) - onset(&plain, own);
            assert!(
                (0.0..0.0015).contains(&late),
                "{rate}: starts {late} s later"
            );
            // Over 34 kHz, through eight high-passes: what is left of
            // the click's own top, which the room never carries.
            let mut highs = [crate::Svf::new(rate); 8];
            highs.iter_mut().for_each(|f| f.set(34_000.0, 0.707));
            let high: f64 = left
                .iter()
                .map(|x| (highs.iter_mut().fold(*x, |x, f| f.next(x).high) as f64).powi(2))
                .sum();
            let all: f64 = left.iter().map(|s| (*s as f64).powi(2)).sum();
            let over = 10.0 * (high / all).log10();
            assert!(over < -60.0, "{rate}: {over} dB over 34 kHz");
        }
    }

    #[test]
    fn a_reset_is_quick_and_what_was_in_the_room_is_gone() {
        // A reset marks the lines empty and does not clear them, so
        // it takes microseconds where clearing a large room took a
        // third of a millisecond at 96 kHz, longer than a small
        // buffer lasts. After it the room is silent, and a click
        // rings exactly as in a new room.
        for rate in [48_000.0, 96_000.0] {
            let room = Room {
                size: 2.0,
                ..Room::default()
            };
            let mut used = Reverb::new(rate);
            used.set(&room);
            let mut scatter = Scatter(7);
            for _ in 0..(rate * 3.0) as usize {
                let x = scatter.next() - 0.5;
                used.next(x, -x);
            }
            let mut took: Vec<std::time::Duration> = (0..9)
                .map(|_| {
                    let at = std::time::Instant::now();
                    used.reset();
                    at.elapsed()
                })
                .collect();
            took.sort();
            assert!(
                took[4] < std::time::Duration::from_micros(40),
                "{rate}: a reset took {:?}",
                took[4]
            );
            let mut fresh = Reverb::new(rate);
            fresh.set(&room);
            fresh.reset();
            for i in 0..(rate * 2.0) as usize {
                let x = if i == 1000 { 1.0 } else { 0.0 };
                let (a, b) = (used.next(x, x), fresh.next(x, x));
                assert!(
                    (a.0 - b.0).abs() < 1e-6 && (a.1 - b.1).abs() < 1e-6,
                    "{rate}: sample {i}, {a:?} against a new room's {b:?}"
                );
            }
        }
    }

    #[test]
    fn a_room_asked_for_what_it_cannot_give_is_still_a_room() {
        // The far corners: the largest and smallest rooms, the top
        // asked to fall in a twentieth of a second beside the bass in
        // a minute, and the other way about. What cannot be met is
        // met as nearly as it can be, and every line's loss, and all
        // that comes out, is a number that does not grow.
        let corners = [
            [0.23, 0.21, 0.2, 0.09, 0.04],
            [60.0, 30.0, 10.0, 0.5, 0.05],
            [0.05, 0.5, 10.0, 30.0, 60.0],
            [0.05; BANDS],
            [60.0; BANDS],
            [60.0, 0.05, 60.0, 0.05, 60.0],
        ];
        for rate in [44_100.0, 48_000.0, 96_000.0] {
            for decay in corners {
                for size in [SIZE.0, 1.0, SIZE.1] {
                    let mut reverb = Reverb::new(rate);
                    reverb.set(&Room {
                        size,
                        decay,
                        ..Room::default()
                    });
                    for loss in &reverb.losses {
                        let all = std::iter::once(loss.gain)
                            .chain(loss.filters.iter().flatten().copied());
                        assert!(
                            all.into_iter().all(f64::is_finite),
                            "{rate}, size {size}, {decay:?}: a loss that is not a number"
                        );
                    }
                    let mut scatter = Scatter(11);
                    let mut loudest = 0.0f32;
                    for _ in 0..(rate * 2.0) as usize {
                        let x = scatter.next() - 0.5;
                        let (l, r) = reverb.next(x, -x);
                        loudest = loudest.max(l.abs()).max(r.abs());
                    }
                    assert!(
                        loudest.is_finite() && loudest < 40.0,
                        "{rate}, size {size}, {decay:?}: {loudest}"
                    );
                }
            }
        }
    }

    #[test]
    fn the_five_pitches_can_be_moved_and_every_line_still_falls_as_asked() {
        // Each row: where the five are put, and the times asked there.
        let cases: [([f32; BANDS], [f32; BANDS]); 5] = [
            (
                [40.0, 160.0, 640.0, 2500.0, 10_000.0],
                [2.4, 2.2, 2.0, 1.5, 0.8],
            ),
            (
                [100.0, 400.0, 1500.0, 5000.0, 12_000.0],
                [3.0, 2.0, 2.5, 1.2, 0.6],
            ),
            // Unevenly apart: close at the bottom, wide at the top.
            (
                [80.0, 200.0, 800.0, 3000.0, 12_000.0],
                [1.2, 1.6, 2.0, 1.4, 0.7],
            ),
            // As close as they go, an octave each.
            (
                [250.0, 500.0, 1000.0, 2000.0, 4000.0],
                [2.0, 1.8, 1.6, 1.4, 1.2],
            ),
            (
                [30.0, 300.0, 600.0, 6000.0, 12_000.0],
                [4.0, 3.0, 2.5, 1.5, 1.0],
            ),
        ];
        for rate in [44_100.0, 48_000.0, 96_000.0] {
            for (at, decay) in cases {
                for size in [0.25, 1.0] {
                    let mut reverb = Reverb::new(rate);
                    reverb.set(&Room {
                        at,
                        decay,
                        size,
                        ..Room::default()
                    });
                    let own = reverb.rate;
                    for (want, loss) in reverb.lines.want.iter().zip(&reverb.losses) {
                        let secs = (want / own) as f64;
                        for (hz, want) in at.iter().zip(decay) {
                            let got = -60.0 * secs / loss.db_of(turn(*hz as f64, own));
                            assert!(
                                (got / want as f64 - 1.0).abs() < 0.02,
                                "{rate}, {at:?}, size {size}: {got} s at {hz} Hz for {want}"
                            );
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn moved_pitches_leave_no_pitch_between_them_outside_its_neighbours() {
        // With the five moved, the time between two of them is still
        // between their two times, give or take a twentieth.
        let at: [f32; BANDS] = [80.0, 200.0, 800.0, 3000.0, 12_000.0];
        let decay: [f32; BANDS] = [1.2, 1.6, 2.0, 1.4, 0.7];
        let mut reverb = Reverb::new(RATE);
        reverb.set(&Room {
            at,
            decay,
            ..Room::default()
        });
        for (want, loss) in reverb.lines.want.iter().zip(&reverb.losses) {
            let secs = (want / RATE) as f64;
            for k in 0..BANDS - 1 {
                let (low, high) = (decay[k].min(decay[k + 1]), decay[k].max(decay[k + 1]));
                for step in 1..8 {
                    let hz: f32 = at[k] * (at[k + 1] / at[k]).powf(step as f32 / 8.0);
                    let got = -60.0 * secs / loss.db_of(turn(hz as f64, RATE));
                    assert!(
                        got > low as f64 * 0.95 && got < high as f64 * 1.05,
                        "{got} s at {hz} Hz, between {low} and {high}"
                    );
                }
            }
        }
    }

    #[test]
    fn pitches_put_too_close_or_out_of_order_are_moved_apart() {
        for rate in [44_100.0f32, 48_000.0, 32_000.5] {
            let cases: [[f32; BANDS]; 4] = [
                [1000.0, 500.0, 250.0, 125.0, 63.0],
                [1000.0; BANDS],
                [5.0, 6.0, 40_000.0, 50_000.0, f32::NAN],
                [f32::NAN, f32::INFINITY, -3.0, 0.0, 1.0],
            ];
            for at in cases {
                let hz = placed(at, rate);
                assert!(hz[0] >= 20.0 && hz[BANDS - 1] <= rate as f64 * 0.4 + 1e-6);
                for k in 1..BANDS {
                    assert!(hz[k] >= hz[k - 1] * 2.0 - 1e-9, "{at:?} at {rate}: {hz:?}");
                }
                // And the room so set is a room: it rings and dies.
                let (l, _) = rung(
                    rate,
                    &Room {
                        at,
                        ..Room::default()
                    },
                    6.0,
                );
                let n = (rate * 0.5) as usize;
                let power = |part: &[f32]| part.iter().map(|x| (x * x) as f64).sum::<f64>();
                let (first, last) = (power(&l[..n]), power(&l[l.len() - n..]));
                assert!(
                    first > 1e-6 && last < first * 1e-4,
                    "{at:?}: {first} {last}"
                );
            }
            // The five as they are by default are left where they are
            // wherever the rate can carry them.
            if rate >= 44_100.0 {
                let hz = placed(DECAY_AT, rate);
                for (got, want) in hz.iter().zip(DECAY_AT) {
                    assert_eq!(*got, want as f64);
                }
            }
        }
    }

    #[test]
    fn frozen_with_the_lines_wandering_the_room_still_loses_nothing() {
        // A line read between two samples along a drawn curve loses a
        // little of its top each time round, and a frozen room that
        // wanders fades. Read through an allpass it does not.
        let mut reverb = Reverb::new(RATE);
        let mut room = Room {
            wander: 1.0,
            ..Room::default()
        };
        reverb.set(&room);
        let mut scatter = Scatter(7);
        for _ in 0..(RATE * 0.5) as usize {
            let x = scatter.next() - 0.5;
            reverb.next(x, -x);
        }
        room.frozen = true;
        reverb.set(&room);
        let mut power = |secs: f32| {
            (0..(RATE * secs) as usize)
                .map(|_| {
                    let (l, r) = reverb.next(0.0, 0.0);
                    (l * l + r * r) as f64
                })
                .sum::<f64>()
                / (RATE * secs) as f64
        };
        let first = power(4.0);
        let _ = power(52.0);
        let last = power(4.0);
        let change = 10.0 * (last / first).log10();
        assert!(
            first > 1e-6 && change.abs() < 0.5,
            "{change} dB after a minute"
        );
    }
}
