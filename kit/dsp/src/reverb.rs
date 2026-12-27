//! Reverberation: the sound of a room after the sound has stopped. A
//! base good enough that a plugin's own twist is what is heard, and
//! not the network (`docs/reverb.md` is why it is built this way).
//!
//! Two parts, eight channels wide throughout:
//!
//! - A diffuser: five steps, each a different delay on every channel,
//!   a shuffle with some channels turned over, and a Hadamard mix
//!   that spreads every echo over all eight. One echo in is 32,768
//!   out, with no feedback and so no ring of its own, which a row of
//!   allpass filters has.
//! - A loop: eight delay lines of unlike lengths fed back through a
//!   mix that scatters, which loses nothing: a Householder mix, then
//!   one more step like the diffuser's, a different delay on every
//!   channel and a Hadamard mix. With that step in it the loop is as
//!   even as one of sixteen lines and a plain mix, for under two
//!   thirds of the work. All the decay is in one filter on each
//!   line, whose loss in decibels is in proportion to the time once
//!   round, so every line dies away at the same rate and the time to
//!   fall 60 dB can be set, by pitch, in seconds.
//!
//! A few of the loop's lines can wander in length, slowly and each at
//! its own pace, which keeps any one pitch from standing out in a
//! long tail. Frozen, the loop loses nothing and takes nothing in.
//!
//! Before both, a predelay (`Reverb::set_predelay`) holds the sound
//! back for as long as it is asked to, none unless it is.
//!
//! What comes out is the room alone, with nothing of the sound that
//! went in: the plugin mixes the two. The filters' memory is in
//! doubles (`docs/quality.md`, "Doubles"). Nothing allocates after
//! `new`.

use crate::oversample::{Half, PLAYING_DB, Taps, design};
use std::f64::consts::PI;

/// How many channels the diffuser and the loop are wide.
const N: usize = 8;
const STEPS: usize = 5;
// The longest delay of each diffuser step at a size of one, in
// seconds: each twice the last, so the echoes of one step fall
// between those of the next.
const STEP_SECS: [f32; STEPS] = [0.006, 0.012, 0.024, 0.048, 0.096];
// The longest delay of the step inside the loop. Long enough that
// the loop with it holds most of the echoes a second that sixteen
// lines did, and short enough against the lines that every way round
// the loop still takes near enough the same time: at a quarter
// longer the room as heard fell a twentieth slower in the bass than
// it was asked to, and at twice this a tenth.
const SCATTER_SECS: f32 = 0.08;
// The loop's lines at a size of one, shortest and longest.
const LOOP_SECS: (f32, f32) = (0.058, 0.120);
/// The smallest and largest room.
pub const SIZE: (f32, f32) = (0.25, 2.0);
/// The longest predelay, in milliseconds.
pub const PREDELAY_MS: f32 = 250.0;
/// How many pitches the decay is set at unless a plugin says
/// otherwise, and which: two octaves apart from the bottom of the
/// bass to the top of hearing.
pub const BANDS: usize = 5;
pub const DECAY_AT: [f32; BANDS] = [63.0, 250.0, 1000.0, 4000.0, 16_000.0];
/// The most points a decay can be set at.
pub const MOST: usize = 10;
/// The narrowest and widest a point can be, in octaves.
pub const WIDE: (f32, f32) = (0.25, 4.0);

/// One point of a room's decay: the seconds to fall 60 dB at a pitch.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Point {
    /// Where, in Hz.
    pub hz: f32,
    /// Seconds to fall 60 dB there.
    pub secs: f32,
    /// How wide the point reaches, in octaves, `WIDE.0` to `WIDE.1`;
    /// nought for a little over half the way between its neighbours,
    /// so that the fall between is near a straight line from one to
    /// the next. The lowest and highest points reach to the ends
    /// unless they are given a width.
    pub wide: f32,
}

/// A room's decay by pitch: one to `MOST` points, lowest first, and
/// between them near a straight line, over pitch, in how fast it
/// falls. Each is kept a third of an octave or more over the one
/// before, the lowest at 20 Hz or over
/// and the highest under what the rate can carry. Neighbours whose
/// times are more than about four to one apart are met less closely.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Decay {
    points: [Point; MOST],
    count: usize,
}

impl Decay {
    /// These points, the first `MOST` of them. None at all is two
    /// seconds at every pitch.
    pub fn of(points: &[Point]) -> Self {
        let mut all = [Point {
            hz: 1000.0,
            secs: 2.0,
            wide: 0.0,
        }; MOST];
        let count = points.len().clamp(1, MOST);
        all.iter_mut()
            .zip(points)
            .for_each(|(to, from)| *to = *from);
        Self { points: all, count }
    }

    /// Points given as Hz and seconds, each as wide as its neighbours
    /// make it.
    pub fn at(points: &[(f32, f32)]) -> Self {
        let mut all = [Point {
            hz: 1000.0,
            secs: 2.0,
            wide: 0.0,
        }; MOST];
        let count = points.len().min(MOST);
        for (to, (hz, secs)) in all.iter_mut().zip(points) {
            (to.hz, to.secs) = (*hz, *secs);
        }
        Self::of(&all[..count])
    }

    /// The points as they were given.
    pub fn points(&self) -> &[Point] {
        &self.points[..self.count]
    }
}

/// Seconds at each of `DECAY_AT`: what a room's decay is unless a
/// plugin draws its own.
impl From<[f32; BANDS]> for Decay {
    fn from(secs: [f32; BANDS]) -> Self {
        let points: [(f32, f32); BANDS] = std::array::from_fn(|k| (DECAY_AT[k], secs[k]));
        Self::at(&points)
    }
}

impl Default for Decay {
    fn default() -> Self {
        [2.4, 2.2, 2.0, 1.5, 0.8].into()
    }
}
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
    /// The seconds to fall 60 dB, by pitch. Five times at
    /// `DECAY_AT` with `[..].into()`, or up to `MOST` points of a
    /// plugin's own with `Decay::at` or `Decay::of`.
    pub decay: Decay,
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
            decay: Decay::default(),
            wander: 0.5,
            frozen: false,
        }
    }
}

// Eight delay lines whose lengths can glide and be read between
// samples, kept as one: a sample of each side by side, so a write is
// eight neighbours and not eight places, which is most of what a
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
    // nearly always, that is eight plain loads.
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

// The loss of one line: a gain and a filter for every point, a shelf
// at each end and a bell at each between. Second order, memory in
// doubles.
const FILTERS: usize = MOST;
// What is solved for: every filter's gain and, last, the line's own.
const KNOBS: usize = FILTERS + 1;
// The pitches a line's loss is fitted at: the points themselves and
// three between each two, where it is held to the straight line from
// one to the other. Before them the two ends of all pitch, which are
// fitted to nothing and only looked at: a shelf goes on past its
// point.
const BETWEEN: usize = 4;
const ENDS: usize = 2;
const ROWS: usize = ENDS + (MOST - 1) * BETWEEN + 1;
// How much more being right at a point counts than between two. As it
// is, the points are met within two in a hundred and the stretches
// between within five.
const AT_A_POINT: f64 = 4.0;
// The least a line that is met may lose, against the least it was
// asked to: near all of it from the lowest point to the highest, and a
// quarter past them, where a gentle shelf goes on the way it was going.
const LEAST: f64 = 0.75;
const LEAST_PAST: f64 = 0.25;
// Keeps the gains small where two sets of them would do as well: one
// more is solved for than there are points.
const SMALL: f64 = 1e-5;
// How many times a line's gains are tried and put right.
const TRIES: usize = 6;
// How near what the filters give is to be to what they were taken to
// give, before the trying stops, as a share of the fall asked.
const NEAR: f64 = 0.004;
// How far off a line is, all in all, when it is taken as one that
// cannot be met, where an ordinary room's is a hundredth; and how much
// further such a line is turned down than what was seen of it asks
// for, as a share of the most it was to lose.
const UNMET: f64 = 0.5;
const OVER: f64 = 0.01;
// The lowest a pitch is put, and the highest as a share of the rate.
const LOWEST_HZ: f64 = 20.0;
// The most any one filter of a line is asked to cut or lift, in dB.
// A room that wants more (a tenth of a second beside thirty, in the
// largest room) is not met there, and it was never going to be: but a
// filter lifting two hundred dB, set while the line is full of sound,
// turns what it remembers into something that is not a number.
const MOST_DB: f64 = 60.0;
// How close two points may be: a third of an octave, 2^(1/3).
const APART: f64 = 1.259_921_049_894_873_2;
// How far a bell reaches, against half the way between its
// neighbours, when it is given no width of its own; how far in toward
// the next point a shelf's corner is, as a share of the way; and how
// gentle a shelf is (one is as gentle as two real poles). The three
// were looked for together, over rooms that slope, go up and down
// and stand up in the middle, for the least stray from a straight
// line between points two octaves, one, a half and a third apart.
const REACH: f64 = 1.25;
const CORNER: f64 = 0.48;
const GENTLE: f64 = 0.9;
const HIGHEST_OF_RATE: f64 = 0.4;

// A decay's pitches, put where they can be met: each a number, a
// third of an octave or more over the one before, the lowest at
// `LOWEST_HZ` or over and the highest under what the rate can carry.
// Each is given room for those over it, so they always fit.
fn placed(decay: &Decay, rate: f32) -> [f64; MOST] {
    let top = rate as f64 * HIGHEST_OF_RATE;
    let mut hz = [0.0; MOST];
    for (k, point) in decay.points().iter().enumerate() {
        let asked = match point.hz.is_finite() {
            true => point.hz as f64,
            false => LOWEST_HZ,
        };
        let floor = match k {
            0 => LOWEST_HZ,
            _ => hz[k - 1] * APART,
        };
        let over = (decay.count - 1 - k) as i32;
        // At a rate too low to hold them all, or by a hair of
        // rounding, the room left over can come out under the floor:
        // the floor wins, and `clamp` is never asked for the
        // impossible, which it answers by stopping the plugin.
        let ceiling = (top / APART.powi(over)).max(floor);
        hz[k] = asked.clamp(floor, ceiling);
    }
    hz
}

// What a point's filter is, from where it stands and what it was
// asked to be.
#[derive(Debug, Clone, Copy)]
enum Filter {
    Low { turn: f64 },
    High { turn: f64 },
    Bell { turn: f64, sharp: f64 },
}

impl Filter {
    fn made(self, db: f64) -> [f64; 5] {
        let ratio = 10f64.powf(db.clamp(-MOST_DB, MOST_DB) / 20.0);
        match self {
            Self::Low { turn } => shelf(ratio, turn, false),
            Self::High { turn } => shelf(ratio, turn, true),
            Self::Bell { turn, sharp } => bell(ratio, turn, sharp),
        }
    }
}

// A pitch the loss is fitted at: which point is at or under it, how
// far it is on from there to the next, and how much it counts.
#[derive(Debug, Clone, Copy, Default)]
struct Row {
    under: usize,
    along: f64,
    counts: f64,
    // The square of the sine of half its angle: what a filter's gain
    // there is worked out from.
    phi: f64,
}

// Where a room's points are, as its filters need them.
#[derive(Debug, Clone, Copy)]
struct Places {
    count: usize,
    filters: [Filter; FILTERS],
    rows: [Row; ROWS],
}

impl Places {
    fn new(decay: &Decay, rate: f32) -> Self {
        let hz = placed(decay, rate);
        let count = decay.count;
        let last = count - 1;
        let turn = |hz: f64| 2.0 * PI * hz / rate as f64;
        let toward = |from: f64, to: f64| turn(from * (to / from).powf(CORNER)).min(2.6);
        let own = |k: usize| {
            let wide = decay.points[k].wide;
            (wide.is_finite() && wide > 0.0).then(|| wide.clamp(WIDE.0, WIDE.1) as f64)
        };
        let filters = std::array::from_fn(|k| {
            // A bell is as wide as it is told to be, or a little
            // over half the way between its neighbours (`REACH`). An
            // end with no width of its own reaches on as a shelf.
            let octaves = match own(k) {
                Some(own) => own,
                None if k == 0 => {
                    return Filter::Low {
                        turn: toward(hz[0], hz[1.min(last)]),
                    };
                }
                None if k >= last => {
                    return Filter::High {
                        turn: toward(hz[last], hz[last.saturating_sub(1)]),
                    };
                }
                None => (hz[k + 1] / hz[k - 1]).log2() * 0.5 * REACH,
            };
            let wide = 2f64.powf(octaves);
            Filter::Bell {
                turn: turn(hz[k]),
                sharp: wide.sqrt() / (wide - 1.0),
            }
        });
        let rows = std::array::from_fn(|r| {
            if r < ENDS {
                return Row {
                    under: r * last,
                    phi: r as f64,
                    ..Row::default()
                };
            }
            let (under, step) = ((r - ENDS) / BETWEEN, (r - ENDS) % BETWEEN);
            if under > last || (under == last && step > 0) {
                return Row::default();
            }
            let along = step as f64 / BETWEEN as f64;
            let next = (under + 1).min(last);
            let at = turn(hz[under] * (hz[next] / hz[under]).powf(along));
            Row {
                under,
                along,
                // Beside a point with a width of its own the line
                // goes as that width takes it.
                counts: match step {
                    0 => AT_A_POINT,
                    _ if own(under).or(own(next)).is_some() => 0.0,
                    _ => 1.0,
                },
                phi: (at * 0.5).sin().powi(2),
            }
        });
        Self {
            count,
            filters,
            rows,
        }
    }

    fn rows(&self) -> &[Row] {
        &self.rows[..ENDS + (self.count - 1) * BETWEEN + 1]
    }

    // What a line is to lose at a row, from what it is to lose at
    // each point: a straight line over pitch from one to the next.
    fn want(&self, row: &Row, at_points: &[f64; MOST]) -> f64 {
        let next = (row.under + 1).min(self.count - 1);
        at_points[row.under] * (1.0 - row.along) + at_points[next] * row.along
    }
}

#[derive(Debug, Clone, Copy)]
struct Loss {
    gain: f64,
    used: usize,
    z: [[f64; 2]; FILTERS],
    filters: [[f64; 5]; FILTERS],
}

impl Default for Loss {
    fn default() -> Self {
        Self {
            gain: 1.0,
            used: 0,
            filters: [[1.0, 0.0, 0.0, 0.0, 0.0]; FILTERS],
            z: [[0.0; 2]; FILTERS],
        }
    }
}

// A shelf of `gain` (as a ratio) below or above `turn` (the corner as
// a share of the rate, times two pi).
fn shelf(gain: f64, turn: f64, high: bool) -> [f64; 5] {
    let a = gain.sqrt();
    let (sin, cos) = turn.sin_cos();
    let root = 2.0 * a.sqrt() * sin * GENTLE;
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

// How many dB a filter gives where the square of the sine of half the
// angle is `phi`: a form that keeps its figures at the lowest pitches,
// and asks for no sine.
fn filter_db(c: &[f64; 5], phi: f64) -> f64 {
    let power = |a: f64, b: f64, c: f64| {
        let sum = a + b + c;
        sum * sum - 4.0 * phi * (a * b + 4.0 * a * c + b * c) + 16.0 * phi * phi * a * c
    };
    10.0 * (power(c[0], c[1], c[2]) / power(1.0, c[3], c[4])).log10()
}

// What each filter gives at each row for each dB asked of it. The
// line's own gain is the same at every pitch and is not kept here.
type Shares = [[f64; FILTERS]; ROWS];

fn shares(at: &Places) -> Shares {
    let mut out = [[0.0; FILTERS]; ROWS];
    for (k, filter) in at.filters[..at.count].iter().enumerate() {
        let made = filter.made(-1.0);
        for (row, out) in at.rows().iter().zip(&mut out) {
            out[k] = -filter_db(&made, row.phi);
        }
    }
    out
}

// The gains that, through `shares`, come nearest to `want` at every
// row at once, as shares of what is wanted there: least squares, by
// elimination. The last is the line's own.
fn solve(shares: &Shares, want: &[f64; MOST], at: &Places) -> [f64; KNOBS] {
    let n = at.count;
    let knobs = n + 1;
    let mut m = [[0.0f64; KNOBS + 1]; KNOBS];
    for (row, share) in at.rows().iter().zip(shares) {
        if row.counts == 0.0 {
            continue;
        }
        let per = row.counts / at.want(row, want);
        let mut line = [0.0; KNOBS + 1];
        (0..n).for_each(|k| line[k] = share[k] * per);
        line[n] = per;
        for i in 0..knobs {
            for j in i..knobs {
                m[i][j] += line[i] * line[j];
            }
            m[i][KNOBS] += line[i] * row.counts;
        }
    }
    for i in 0..knobs {
        for j in 0..i {
            m[i][j] = m[j][i];
        }
    }
    let small = SMALL * m[n][n];
    (0..n).for_each(|i| m[i][i] += small);
    for col in 0..knobs {
        let row = m[col];
        for under in m.iter_mut().take(knobs).skip(col + 1) {
            let by = under[col] / row[col];
            for (cell, lead) in under.iter_mut().zip(row).skip(col) {
                *cell -= by * lead;
            }
        }
    }
    let mut out = [0.0; KNOBS];
    for k in (0..knobs).rev() {
        let known: f64 = (k + 1..knobs).map(|j| m[k][j] * out[j]).sum();
        out[k] = (m[k][KNOBS] - known) / m[k][k];
    }
    // The line's own gain is kept at the end whatever the count.
    out.swap(n, KNOBS - 1);
    out
}

// How a try came out.
struct Tried {
    // How far what the filters give is from what they were taken to
    // give, at the worst, as a share of what is wanted.
    astray: f64,
    // How far it is from what is wanted, all in all.
    off: f64,
    // The least the line loses at any pitch from the first point to
    // the last, and at any past them.
    least: f64,
    past: f64,
}

impl Loss {
    // How many dB the line gives each time round, at `turn`.
    #[cfg(test)]
    fn db_of(&self, turn: f64) -> f64 {
        let phi = (turn * 0.5).sin().powi(2);
        let filtered: f64 = self.filters[..self.used]
            .iter()
            .map(|c| filter_db(c, phi))
            .sum();
        20.0 * self.gain.log10() + filtered
    }

    fn put(&mut self, db: &[f64; KNOBS], at: &Places) {
        self.gain = 10f64.powf(db[KNOBS - 1] / 20.0);
        let mut new = [[1.0, 0.0, 0.0, 0.0, 0.0]; FILTERS];
        for ((new, filter), db) in new.iter_mut().zip(&at.filters).zip(db).take(at.count) {
            *new = filter.made(*db);
        }
        // What the filters remember was shaped by what they were,
        // and each by the ones before it. Set far from that (four
        // times either way is 12 dB) while the line is full of
        // sound, what they remember would come out as a bang many
        // times the size of anything that went in. They forget, all
        // of them: a small step in the tail in place of a bang. A
        // setting that glides never moves a filter so far at once.
        let far = |(old, new): (&[f64; 5], &[f64; 5])| !(0.25..=4.0).contains(&(new[0] / old[0]));
        if self.filters.iter().zip(&new).any(far) {
            self.z = [[0.0; 2]; FILTERS];
        }
        self.filters = new;
        // With a point more or fewer every filter is another's, and
        // what one remembers is nothing to the next.
        if self.used != at.count {
            self.used = at.count;
            self.z = [[0.0; 2]; FILTERS];
        }
    }

    // What the filters as they stand really give, against what
    // `shares` said they would, and the shares put right by it.
    fn tried(
        &self,
        db: &[f64; KNOBS],
        want: &[f64; MOST],
        at: &Places,
        shares: &mut Shares,
    ) -> Tried {
        let mut out = Tried {
            astray: 0.0,
            off: 0.0,
            least: f64::MIN,
            past: f64::MIN,
        };
        for (r, (row, share)) in at.rows().iter().zip(shares).enumerate() {
            let own = db[KNOBS - 1];
            let (mut given, mut meant) = (own, own);
            for k in 0..at.count {
                let gives = filter_db(&self.filters[k], row.phi);
                given += gives;
                meant += share[k] * db[k];
                // Dividing by a hair says nothing, and a filter
                // asked for more than it can give may give nothing
                // at all at a pitch, which says nothing either.
                if db[k].abs() > 0.1 && gives.is_finite() {
                    share[k] = gives / db[k];
                }
            }
            let wanted = at.want(row, want);
            let astray = ((given - meant) / wanted).abs();
            // A try that is not a number anywhere is as far off as
            // can be: `max` alone would pass over it.
            out.astray = match astray.is_finite() {
                true => out.astray.max(astray),
                false => f64::INFINITY,
            };
            out.off += ((given / wanted - 1.0) * row.counts).powi(2);
            let least = if r < ENDS {
                &mut out.past
            } else {
                &mut out.least
            };
            *least = least.max(given);
        }
        if !out.off.is_finite() || !out.astray.is_finite() {
            out.off = f64::INFINITY;
        }
        out
    }

    // The line's loss each time round, to be `want` dB at each point
    // and near a straight line between. `first` is the gains to
    // begin from, and `known` what the filters were found to give at
    // gains about like them: a filter's reach into its neighbours is
    // not in proportion to its gain once the gain is large, as a long
    // line's is, so each try measures what they really give and
    // solves again with that. Gives back where it ended.
    fn set(
        &mut self,
        want: &[f64; MOST],
        at: &Places,
        first: &[f64; KNOBS],
        known: &Shares,
    ) -> ([f64; KNOBS], Shares) {
        let mut db = *first;
        let mut shares = *known;
        // The nearest try so far: a room that asks a line for more
        // than its filters can give (a fall much shorter than the
        // line is long, beside a long one) is never met, and the
        // tries then wander. The nearest is kept.
        let mut best = (f64::INFINITY, db, 0.0, 0.0);
        for go in 0..TRIES {
            self.put(&db, at);
            let tried = self.tried(&db, want, at, &mut shares);
            if tried.off < best.0 && db.iter().all(|d| d.is_finite()) {
                best = (tried.off, db, tried.least, tried.past);
            }
            if tried.astray < NEAR {
                break;
            }
            // The whole way to the new answer at first, and then half:
            // where the gains are large the whole way overshoots and
            // the tries swing either side of it.
            let next = solve(&shares, want, at);
            let step = if go == 0 { 1.0 } else { 0.5 };
            db.iter_mut()
                .zip(next)
                .for_each(|(db, next)| *db += step * (next - *db));
        }
        // If no try came out a number, the line falls as asked in the
        // middle at every pitch: a room, if not the one asked for.
        let asked = &want[..at.count];
        let shortest = asked.iter().fold(f64::MIN, |a, b| a.max(*b));
        let (off, mut db, least, past) = match best.0.is_finite() {
            true => best,
            false => {
                let mut flat = [0.0; KNOBS];
                flat[KNOBS - 1] = want[at.count / 2];
                (0.0, flat, flat[KNOBS - 1], flat[KNOBS - 1])
            }
        };
        // The nearest try meets the points as nearly as it can, but
        // between them or past the last it may lose less than any
        // pitch asked, or nothing, and a line that loses nothing
        // rings for ever and one that gains grows without end. Where
        // it comes near that anywhere, the whole line is turned down
        // until it loses the least that was asked and a little over,
        // since what is looked at is a pitch here and there. A room
        // that can be met never comes near.
        let near = least > LEAST * shortest || past > LEAST_PAST * shortest;
        if near || off > UNMET {
            let deepest = asked.iter().fold(0.0f64, |a, b| a.min(*b));
            db[KNOBS - 1] += (shortest - least.max(past)).min(0.0) + OVER * deepest;
        }
        self.put(&db, at);
        (db, shares)
    }

    #[inline]
    fn next(&mut self, x: f32) -> f32 {
        let x = x as f64 * self.gain;
        // Five points, which is most rooms, is five filters known
        // beforehand, which a compiler lays out flat; any other
        // number is counted as it goes.
        let y = match self.used {
            5 => through::<5>(&self.filters, &mut self.z, x),
            used => self.filters[..used]
                .iter()
                .zip(&mut self.z)
                .fold(x, |x, (c, z)| step(c, z, x)),
        };
        // A line never hands on what is not a number, or is beyond
        // any sound: it forgets and gives silence, once, where
        // otherwise the whole room would be lost for good.
        if y.abs() < 1e6 {
            return y as f32;
        }
        self.z = [[0.0; 2]; FILTERS];
        0.0
    }
}

#[inline(always)]
fn step(c: &[f64; 5], z: &mut [f64; 2], x: f64) -> f64 {
    let y = c[0] * x + z[0];
    z[0] = c[1] * x - c[3] * y + z[1];
    z[1] = c[2] * x - c[4] * y;
    y
}

#[inline(always)]
fn through<const K: usize>(
    filters: &[[f64; 5]; FILTERS],
    z: &mut [[f64; 2]; FILTERS],
    x: f64,
) -> f64 {
    (0..K).fold(x, |x, k| step(&filters[k], &mut z[k], x))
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
    // One over the root of the width, so nothing is gained or lost.
    x.iter_mut()
        .for_each(|v| *v *= std::f32::consts::FRAC_1_SQRT_2 * 0.5);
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

// How long a moved predelay takes to get where it was sent. Short
// enough to be there as a hand stops, long enough that the fade
// between the two places is heard as neither a click nor a flutter.
const MOVE_MS: f32 = 30.0;

/// What holds the sound back before the room (`Reverb::set_predelay`),
/// for a plugin with something of its own between the two. Moved, it
/// makes neither a click nor a bend of pitch, and it is exact to the
/// sample.
//
// Both sides side by side,
// at the host's own rate, so that a predelay is a whole number of the
// host's samples whatever rate the room runs at.
//
// Moved, it is read at the place it was and at the place it is sent,
// and fades from the one to the other. A read that slid from one to
// the other would bend the pitch of all that was in it on the way,
// and one that jumped would click. Sent somewhere else before it is
// there, it finishes the fade it is in and then goes to wherever it
// was sent last.
pub struct Predelay {
    line: Vec<[f32; 2]>,
    // How many samples there is room for, less one.
    mask: usize,
    at: usize,
    // How many samples have been written since a reset: anything
    // older reads as nought (see `Bank`).
    fresh: usize,
    rate: f32,
    // In samples: where it is read, where it is fading to, and where
    // it was last asked to be.
    from: usize,
    to: usize,
    asked: usize,
    // How far the fade has come, 0 to 1, and how much of it a sample is.
    along: f32,
    pace: f32,
}

impl Predelay {
    pub fn new(rate: f32) -> Self {
        let room = (samples(PREDELAY_MS, rate) + 1).next_power_of_two();
        Self {
            line: vec![[0.0; 2]; room],
            mask: room - 1,
            at: 0,
            fresh: 0,
            rate,
            from: 0,
            to: 0,
            asked: 0,
            along: 0.0,
            pace: 1000.0 / (MOVE_MS * rate),
        }
    }

    /// For how long, in milliseconds, up to `PREDELAY_MS`.
    pub fn ask(&mut self, ms: f32) {
        let ms = match ms.is_nan() {
            true => 0.0,
            false => ms.clamp(0.0, PREDELAY_MS),
        };
        self.asked = samples(ms, self.rate);
        // With nothing in it yet there is nothing to fade from.
        if self.fresh == 0 {
            self.land();
        }
    }

    // At once where it was last asked to be.
    fn land(&mut self) {
        (self.from, self.to, self.along) = (self.asked, self.asked, 0.0);
    }

    pub fn reset(&mut self) {
        self.fresh = 0;
        self.land();
    }

    #[inline]
    fn tap(&self, back: usize) -> [f32; 2] {
        match back < self.fresh {
            true => self.line[self.at.wrapping_sub(back) & self.mask],
            false => [0.0; 2],
        }
    }

    /// A sample in and the one from a predelay ago out. `shut` is a
    /// frozen room: what comes in then is not kept, or the last of it
    /// would come out into the room once that is let go.
    #[inline]
    pub fn next(&mut self, left: f32, right: f32, shut: bool) -> (f32, f32) {
        self.at = (self.at + 1) & self.mask;
        self.line[self.at] = match shut {
            true => [0.0; 2],
            false => [left, right],
        };
        self.fresh = (self.fresh + 1).min(self.mask + 1);
        if self.from == self.to {
            if self.asked == self.to {
                // With no predelay the sound goes on as it came,
                // frozen or not: the room itself shuts it out.
                if self.to == 0 {
                    return (left, right);
                }
                let [left, right] = self.tap(self.to);
                return (left, right);
            }
            (self.to, self.along) = (self.asked, 0.0);
        }
        self.along += self.pace;
        let new = self.tap(self.to);
        if self.along >= 1.0 {
            self.from = self.to;
            return (new[0], new[1]);
        }
        let share = self.along * self.along * (3.0 - 2.0 * self.along);
        let old = self.tap(self.from);
        let [left, right] = std::array::from_fn(|ch| old[ch] + (new[ch] - old[ch]) * share);
        (left, right)
    }
}

// The nearest whole number of samples to `ms` at `rate`.
fn samples(ms: f32, rate: f32) -> usize {
    (ms as f64 * 0.001 * rate as f64).round() as usize
}

pub struct Reverb {
    predelay: Predelay,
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
    // The step inside the loop.
    scatter: Step,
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
    /// A room for playing: above 64 kHz it runs at a half or a quarter
    /// of the host's rate (`HIGHEST_OWN_RATE`).
    pub fn new(host_rate: f32) -> Self {
        Self::halving(host_rate, MOST_HALVINGS)
    }

    /// A room for a render, which has no hurry: it runs at the host's
    /// own rate however high, with nothing over 24 kHz left out and no
    /// filters to wait for.
    pub fn whole(host_rate: f32) -> Self {
        Self::halving(host_rate, 0)
    }

    fn halving(host_rate: f32, most: usize) -> Self {
        let mut halvings = 0;
        let mut rate = host_rate;
        while rate > HIGHEST_OWN_RATE && halvings < most {
            rate *= 0.5;
            halvings += 1;
        }
        let mut scatter = Scatter(0x5eed_1234);
        let room = |secs: f32| (secs * SIZE.1 * rate) as usize + 8;
        let mut step = |longest: &f32| {
            // Each channel's delay falls in its own eighth of
            // the step, so none are bunched, and which channel
            // gets which is scattered.
            let mut order: [usize; N] = std::array::from_fn(|i| i);
            for i in (1..N).rev() {
                order.swap(i, (scatter.next() * (i + 1) as f32) as usize);
            }
            let secs =
                std::array::from_fn(|i| longest * (order[i] as f32 + scatter.next()) / N as f32);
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
        };
        let steps = STEP_SECS.iter().map(&mut step).collect();
        let within = step(&SCATTER_SECS);
        // The loop's lines step evenly, as a ratio, from the shortest
        // to the longest, each nudged so no two are a simple ratio.
        let secs = std::array::from_fn(|i| {
            let along = (i as f32 + 0.6 * (scatter.next() - 0.5)) / (N - 1) as f32;
            LOOP_SECS.0 * (LOOP_SECS.1 / LOOP_SECS.0).powf(along.clamp(0.0, 1.0))
        });
        let mut reverb = Self {
            predelay: Predelay::new(host_rate),
            rate,
            halvings,
            taps: std::array::from_fn(|stage| design(stage, PLAYING_DB)),
            down: [[Half::new(); MOST_HALVINGS]; 2],
            up: [[Half::new(); MOST_HALVINGS]; 2],
            gathered: [[0.0; 1 << MOST_HALVINGS]; 2],
            given: [[0.0; 1 << MOST_HALVINGS]; 2],
            at: 0,
            steps,
            scatter: within,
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

    /// Silence, with every length and the predelay where they are
    /// wanted. Quick: what is
    /// in the lines is marked as gone, not cleared.
    pub fn reset(&mut self) {
        self.predelay.reset();
        self.turn = std::array::from_fn(|i| i as f32 / WANDERERS as f32);
        self.passed = [0.0; WANDERERS];
        self.down = [[Half::new(); MOST_HALVINGS]; 2];
        self.up = [[Half::new(); MOST_HALVINGS]; 2];
        self.gathered = [[0.0; 1 << MOST_HALVINGS]; 2];
        self.given = [[0.0; 1 << MOST_HALVINGS]; 2];
        self.at = 0;
        self.steps
            .iter_mut()
            .chain([&mut self.scatter])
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
        for step in self.steps.iter_mut().chain([&mut self.scatter]) {
            let rate = self.rate;
            step.lines
                .ask(step.secs.map(|secs| (secs * size * rate).round().max(1.0)));
        }
        (self.wander, self.frozen) = (room.wander.clamp(0.0, 1.0), room.frozen);
        let at = Places::new(&room.decay, self.rate);
        let rate = self.rate;
        self.lines
            .ask(self.secs.map(|secs| (secs * size * rate).round().max(4.0)));
        // A line loses, each time round, 60 dB times the share the
        // time once round is of the time asked: so every line falls
        // at the one rate.
        let rounds = self.rounds().map(|round| (round / self.rate) as f64);
        let want = |secs: f64| {
            room.decay
                .points
                .map(|point| -60.0 * secs / (point.secs as f64).max(0.05))
        };
        // The lines are alike but for their length, so the gains are
        // found for the middle one and each other begins from those
        // in proportion, which is all but there.
        let small = shares(&at);
        let begun = solve(&small, &want(rounds[N / 2]), &at);
        let (found, known) = self.losses[N / 2].set(&want(rounds[N / 2]), &at, &begun, &small);
        for i in (0..N).filter(|i| *i != N / 2) {
            let first = found.map(|db| db * rounds[i] / rounds[N / 2]);
            self.losses[i].set(&want(rounds[i]), &at, &first, &known);
        }
    }

    // How many samples once round the loop is by each line: the line
    // itself and the step that scatters, which is a different delay
    // on each channel and is taken at its middle, since what goes
    // round goes by every channel of it in turn.
    fn rounds(&self) -> [f32; N] {
        let scatter = self.scatter.lines.want.iter().sum::<f32>() / N as f32;
        self.lines.want.map(|line| line + scatter)
    }

    /// How long the room waits before it begins, in milliseconds, 0 to
    /// `PREDELAY_MS`: the nearest whole sample at the host's rate. At
    /// nought the room is as it is with none, to the last bit. It may
    /// be moved as often as once a block, whatever is sounding: it
    /// fades to the new place, with no click and no bend of pitch.
    /// Apart from `Room` because moving it costs nothing, where
    /// setting a room works out its filters.
    pub fn set_predelay(&mut self, ms: f32) {
        self.predelay.ask(ms);
    }

    /// One sample of the sound in; one of the room out, and nothing
    /// of the sound itself.
    #[inline]
    pub fn next(&mut self, left: f32, right: f32) -> (f32, f32) {
        let (left, right) = self.predelay.next(left, right, self.frozen);
        self.begun(left, right)
    }

    // The room from where the sound reaches it, after the predelay.
    #[inline]
    fn begun(&mut self, left: f32, right: f32) -> (f32, f32) {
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
        // The mix that scatters: each channel mostly back to itself,
        // then one step like the diffuser's, so what goes round is
        // spread in time as well as across the lines.
        householder(&mut back);
        self.scatter.lines.write(&back);
        self.scatter.lines.glide();
        let y = self.scatter.lines.read_all(0);
        back = std::array::from_fn(|i| y[self.scatter.from[i]] * self.scatter.turned[i]);
        hadamard(&mut back);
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
        rung_in(Reverb::new(rate), rate, room, secs)
    }

    fn rung_in(mut reverb: Reverb, rate: f32, room: &Room, secs: f32) -> (Vec<f32>, Vec<f32>) {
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

    fn both(at: [f32; BANDS], secs: [f32; BANDS]) -> [(f32, f32); BANDS] {
        std::array::from_fn(|k| (at[k], secs[k]))
    }

    // The time every line of a room set to `points` gives at `hz`,
    // the least and the most of the eight.
    fn times(rate: f32, size: f32, points: &[Point], hz: f32) -> (f64, f64) {
        let mut reverb = Reverb::new(rate);
        reverb.set(&Room {
            decay: Decay::of(points),
            size,
            ..Room::default()
        });
        let own = reverb.rate;
        reverb
            .rounds()
            .iter()
            .zip(&reverb.losses)
            .map(|(want, loss)| -60.0 * (want / own) as f64 / loss.db_of(turn(hz as f64, own)))
            .fold((f64::MAX, f64::MIN), |(lo, hi), t| (lo.min(t), hi.max(t)))
    }

    fn point(hz: f32, secs: f32) -> Point {
        Point {
            hz,
            secs,
            wide: 0.0,
        }
    }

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
                        decay: decay.into(),
                        size,
                        ..Room::default()
                    });
                    // The lines run at the room's own rate, which
                    // above 64 kHz is a half or a quarter of the
                    // host's.
                    let own = reverb.rate;
                    for (want, loss) in reverb.rounds().iter().zip(&reverb.losses) {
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
                decay: decay.into(),
                ..Room::default()
            });
            let loss = &reverb.losses[N / 2];
            let secs = (reverb.rounds()[N / 2] / RATE) as f64;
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
        // fastest and the slowest of the eight are within a
        // twentieth of each other, about what an ear can tell, for a
        // hall or one time for all, and within a twelfth for rooms
        // whose times are as unlike as these others.
        for (k, decay) in ROOMS.into_iter().enumerate() {
            let within = if k < 2 { 0.95 } else { 0.92 };
            let mut reverb = Reverb::new(RATE);
            reverb.set(&Room {
                decay: decay.into(),
                ..Room::default()
            });
            for step in 0..=60 {
                let hz = 30.0 * 600f64.powf(step as f64 / 60.0);
                let rates: Vec<f64> = reverb
                    .rounds()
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
                    decay: decay.into(),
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
                decay: [2.0; BANDS].into(),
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
            decay: [2.0; BANDS].into(),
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
            decay: [60.0; BANDS].into(),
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
            decay: ROOMS[1].into(),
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
            for (hz, want) in DECAY_AT.iter().zip(ROOMS[1]).take(4) {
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
    fn rendering_the_room_runs_at_the_hosts_own_rate_and_sounds_the_same() {
        // A render has no hurry: at 88.2, 96 and 192 kHz the room is
        // run at the host's own rate, and falls in the time asked at
        // each pitch, as loud as at the rate it runs at when playing
        // within a decibel, and starts sooner than when playing, with
        // no filters to wait for.
        let room = Room {
            decay: ROOMS[1].into(),
            wander: 0.0,
            ..Room::default()
        };
        let level =
            |x: &[f32], rate: f32| (band(x, rate, 1000.0).iter().sum::<f64>() * rate as f64).sqrt();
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
            let (left, right) = rung_in(Reverb::whole(rate), rate, &room, 1.6);
            for (hz, want) in DECAY_AT.iter().zip(ROOMS[1]).take(4) {
                let got = (t60(&band(&left, rate, *hz), rate)
                    + t60(&band(&right, rate, *hz), rate))
                    / 2.0;
                assert!(
                    (got / want - 1.0).abs() < 0.05,
                    "{rate}: {got} s at {hz} Hz, asked {want}"
                );
            }
            let db = 20.0 * (level(&left, rate) / level(&plain, own)).log10();
            assert!(db.abs() < 1.0, "{rate}: {db} dB from {own}");
            // Within a millisecond of the room at its own rate, which
            // is built in samples of that rate, and never later than
            // the same room halved, which waits for its filters.
            let late = onset(&left, rate) - onset(&plain, own);
            let (halved, _) = rung(rate, &room, 1.6);
            let halved_late = onset(&halved, rate) - onset(&plain, own);
            assert!(
                late.abs() < 0.001 && late < halved_late,
                "{rate}: starts {late} s later, halved {halved_late}"
            );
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
                        decay: decay.into(),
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
                        decay: Decay::at(&both(at, decay)),
                        size,
                        ..Room::default()
                    });
                    let own = reverb.rate;
                    for (want, loss) in reverb.rounds().iter().zip(&reverb.losses) {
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
            decay: Decay::at(&both(at, decay)),
            ..Room::default()
        });
        for (want, loss) in reverb.rounds().iter().zip(&reverb.losses) {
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
                let hz = placed(&Decay::at(&both(at, [2.0; BANDS])), rate);
                assert!(hz[0] >= 20.0 && hz[BANDS - 1] <= rate as f64 * 0.4 + 1e-6);
                for k in 1..BANDS {
                    assert!(
                        hz[k] >= hz[k - 1] * APART - 1e-9,
                        "{at:?} at {rate}: {hz:?}"
                    );
                }
                // And the room so set is a room: it rings and dies.
                let (l, _) = rung(
                    rate,
                    &Room {
                        decay: Decay::at(&both(at, [2.0; BANDS])),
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
                let hz = placed(&Decay::default(), rate);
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

    #[test]
    fn ten_points_an_octave_apart_are_each_met_by_every_line() {
        // The accurate designs' graphic equaliser: ten, an octave
        // apart. Three shapes: a hall's slope, a bumpy one, and one
        // that is long in the middle.
        let shapes: [[f32; MOST]; 3] = [
            [2.6, 2.5, 2.4, 2.3, 2.2, 2.0, 1.8, 1.5, 1.1, 0.8],
            [2.0, 2.4, 1.8, 2.2, 1.7, 2.1, 1.6, 1.9, 1.4, 1.2],
            [1.0, 1.2, 1.5, 2.0, 2.6, 3.0, 2.4, 1.8, 1.2, 0.9],
        ];
        for rate in [44_100.0, 48_000.0, 96_000.0] {
            for shape in shapes {
                let points: [Point; MOST] =
                    std::array::from_fn(|k| point(31.5 * 2f32.powi(k as i32), shape[k]));
                for size in [0.25, 1.0] {
                    for at in points {
                        let (least, most) = times(rate, size, &points, at.hz);
                        let want = at.secs as f64;
                        assert!(
                            (least / want - 1.0).abs() < 0.02 && (most / want - 1.0).abs() < 0.02,
                            "{rate}, size {size}, {shape:?}: {least} to {most} s at {} Hz",
                            at.hz
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn any_number_of_points_from_one_to_ten_is_met() {
        for count in 1..=MOST {
            // Spread evenly, as a ratio, from 30 Hz to 15 kHz (which is
            // ten an octave apart, as close as they go), the
            // times falling from three seconds to one.
            let points: Vec<Point> = (0..count)
                .map(|k| {
                    let along = k as f32 / (count.max(2) - 1) as f32;
                    point(30.0 * 512f32.powf(along), 3.0 - 2.0 * along)
                })
                .collect();
            for at in &points {
                let (least, most) = times(RATE, 1.0, &points, at.hz);
                let want = at.secs as f64;
                assert!(
                    (least / want - 1.0).abs() < 0.02 && (most / want - 1.0).abs() < 0.02,
                    "{count} points: {least} to {most} s at {} Hz",
                    at.hz
                );
            }
        }
        // One point is one time at every pitch.
        for hz in [30.0, 300.0, 3000.0, 15_000.0] {
            let (least, most) = times(RATE, 1.0, &[point(1000.0, 1.7)], hz);
            assert!((least - 1.7).abs() < 0.01 && (most - 1.7).abs() < 0.01);
        }
        // None at all, or more than ten, is still a room.
        assert_eq!(Decay::of(&[]).points().len(), 1);
        assert_eq!(Decay::of(&[point(100.0, 1.0); 14]).points().len(), MOST);
    }

    #[test]
    fn a_point_with_a_width_of_its_own_reaches_as_far_as_it_is_wide() {
        // Two seconds at every point but 250 Hz, which is one. Narrow,
        // the dip is over half an octave away; wide, it is not.
        let with = |wide: f32| -> [Point; BANDS] {
            std::array::from_fn(|k| Point {
                hz: DECAY_AT[k],
                secs: if k == 1 { 1.0 } else { 2.0 },
                wide: if k == 1 { wide } else { 0.0 },
            })
        };
        let beside = 250.0 * 2f32.powf(0.5);
        let mut last = 0.0;
        for wide in [4.0, 2.0, 1.0, 0.5] {
            let points = with(wide);
            // Whatever the width, the five are met.
            for at in points {
                let (least, most) = times(RATE, 1.0, &points, at.hz);
                let want = at.secs as f64;
                assert!(
                    (least / want - 1.0).abs() < 0.02 && (most / want - 1.0).abs() < 0.02,
                    "{wide} octaves wide: {least} to {most} s at {} Hz",
                    at.hz
                );
            }
            // The narrower, the nearer two seconds half an octave off.
            let (least, _) = times(RATE, 1.0, &points, beside);
            assert!(
                least > last + 0.05,
                "{wide} octaves: {least} s after {last}"
            );
            last = least;
        }
        // Half an octave wide is a quarter either side to half its
        // depth, so half an octave off about a fifth of it is left.
        assert!(
            last > 1.6,
            "half an octave wide, half an octave off: {last} s"
        );
        // No width given is the width its neighbours set: 63 Hz to
        // 1 kHz is a hair under four octaves, half of that is two,
        // and a quarter over that is what the bell is given.
        // Given that width outright the line is no longer held to a
        // straight one beside the point, which here is a hundredth.
        let (follows, _) = times(RATE, 1.0, &with(0.0), beside);
        let set = (1000f32 / 63.0).log2() * 0.5 * REACH as f32;
        let (same, _) = times(RATE, 1.0, &with(set), beside);
        assert!((follows / same - 1.0).abs() < 0.02, "{follows} and {same}");
    }

    const SHAPES: [[f32; MOST]; 3] = [
        [2.6, 2.5, 2.4, 2.3, 2.2, 2.0, 1.8, 1.5, 1.1, 0.8],
        [2.0, 2.4, 1.8, 2.2, 1.7, 2.1, 1.6, 1.9, 1.4, 1.2],
        [1.0, 1.2, 1.5, 2.0, 2.6, 3.0, 2.4, 1.8, 1.2, 0.9],
    ];

    #[test]
    fn points_half_an_octave_apart_are_each_met_by_every_line() {
        for rate in [44_100.0, 48_000.0, 96_000.0] {
            for shape in SHAPES {
                let points: [Point; MOST] =
                    std::array::from_fn(|k| point(200.0 * 2f32.powf(k as f32 / 2.0), shape[k]));
                for size in [0.25, 1.0, 2.0] {
                    for at in points {
                        let (least, most) = times(rate, size, &points, at.hz);
                        let want = at.secs as f64;
                        assert!(
                            (least / want - 1.0).abs() < 0.02 && (most / want - 1.0).abs() < 0.02,
                            "{rate}, size {size}, {shape:?}: {least} to {most} s at {} Hz",
                            at.hz
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn between_two_points_the_fall_keeps_near_a_straight_line() {
        // The rate of fall (one over the time) between two points,
        // against a straight line over pitch from one to the other:
        // the furthest any line strays, as a share. The closer the
        // points are drawn, the nearer the line is kept.
        let strays = |points: &[Point]| {
            let mut worst = 0.0f64;
            for pair in points.windows(2) {
                for step in 1..16 {
                    let along = step as f64 / 16.0;
                    let hz =
                        pair[0].hz as f64 * (pair[1].hz as f64 / pair[0].hz as f64).powf(along);
                    let want =
                        1.0 / ((1.0 - along) / pair[0].secs as f64 + along / pair[1].secs as f64);
                    let (least, most) = times(RATE, 1.0, points, hz as f32);
                    worst = worst
                        .max((least / want - 1.0).abs())
                        .max((most / want - 1.0).abs());
                }
            }
            worst
        };
        for shape in SHAPES {
            let octaves: [Point; MOST] =
                std::array::from_fn(|k| point(31.5 * 2f32.powi(k as i32), shape[k]));
            let halves: [Point; MOST] =
                std::array::from_fn(|k| point(200.0 * 2f32.powf(k as f32 / 2.0), shape[k]));
            let (wide, close) = (strays(&octaves), strays(&halves));
            // Five in a hundred is what an ear can tell.
            assert!(wide < 0.05, "{shape:?}, an octave apart: {wide}");
            assert!(close < 0.03, "{shape:?}, half an octave apart: {close}");
        }
        let hall: [Point; BANDS] =
            std::array::from_fn(|k| point(DECAY_AT[k], [2.4, 2.2, 2.0, 1.5, 0.8][k]));
        let five = strays(&hall);
        assert!(five < 0.05, "the hall at five points: {five}");
        // Two to one and back within four octaves, five times over.
        let up_and_down: [Point; BANDS] =
            std::array::from_fn(|k| point(DECAY_AT[k], [1.0, 2.0, 3.0, 2.0, 1.0][k]));
        let hard = strays(&up_and_down);
        assert!(hard < 0.05, "up and down at five points: {hard}");
    }

    #[test]
    fn points_a_third_of_an_octave_apart_are_each_met_by_every_line() {
        for rate in [44_100.0, 48_000.0, 96_000.0] {
            for shape in SHAPES {
                let points: [Point; MOST] =
                    std::array::from_fn(|k| point(300.0 * 2f32.powf(k as f32 / 3.0), shape[k]));
                for size in [0.25, 1.0, 2.0] {
                    for at in points {
                        let (least, most) = times(rate, size, &points, at.hz);
                        let want = at.secs as f64;
                        assert!(
                            (least / want - 1.0).abs() < 0.02 && (most / want - 1.0).abs() < 0.02,
                            "{rate}, size {size}, {shape:?}: {least} to {most} s at {} Hz",
                            at.hz
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn any_point_can_be_narrow_the_middle_and_the_ends_too() {
        // Two seconds at every pitch but one point, which is one and
        // half an octave wide: an octave either side of it the room
        // is two seconds again, whichever point it is.
        for narrow in 0..BANDS {
            let points: [Point; BANDS] = std::array::from_fn(|k| Point {
                hz: [100.0, 300.0, 1000.0, 3000.0, 9000.0][k],
                secs: if k == narrow { 1.0 } else { 2.0 },
                wide: if k == narrow { 0.5 } else { 0.0 },
            });
            let hz = points[narrow].hz;
            for (at, want, near) in [(hz, 1.0, 0.02), (hz * 0.5, 2.0, 0.1), (hz * 2.0, 2.0, 0.1)] {
                let (least, most) = times(RATE, 1.0, &points, at);
                assert!(
                    (least / want - 1.0).abs() < near && (most / want - 1.0).abs() < near,
                    "point {narrow} narrow: {least} to {most} s at {at} Hz, not {want}"
                );
            }
        }
    }

    #[test]
    fn narrow_bands_of_a_long_tail_fall_alike() {
        // A flat four second room, rung, and heard through sixty
        // narrow bands from 200 Hz to 8 kHz: how far each falls from
        // one half second to another a second and a half on. A loop
        // that rings has bands that fall less than the rest. The
        // spread of the sixty (one standard deviation) is under
        // 1.25 dB at every size, still or wandering, which is where
        // a loop of sixteen lines and a plain mix was (0.54 to 1.24).
        for size in [0.25, 0.5, 1.0, 2.0] {
            for wander in [0.0, 0.5] {
                let (left, _) = rung(
                    RATE,
                    &Room {
                        size,
                        wander,
                        decay: [4.0; BANDS].into(),
                        ..Room::default()
                    },
                    2.5,
                );
                let falls: Vec<f64> = (0..60)
                    .map(|band| {
                        let hz = 200.0 * 40f64.powf(band as f64 / 59.0);
                        let turn = std::f64::consts::TAU * hz / RATE as f64;
                        let alpha = turn.sin() / 60.0;
                        let (b0, a1, a2) = (
                            alpha / (1.0 + alpha),
                            -2.0 * turn.cos() / (1.0 + alpha),
                            (1.0 - alpha) / (1.0 + alpha),
                        );
                        let (mut z, mut early, mut late) = ([0.0f64; 2], 0.0f64, 0.0f64);
                        for (i, x) in left.iter().enumerate() {
                            let y = b0 * *x as f64 + z[0];
                            z[0] = -a1 * y + z[1];
                            z[1] = -b0 * *x as f64 - a2 * y;
                            match i as f32 / RATE {
                                t if (0.5..1.0).contains(&t) => early += y * y,
                                t if (2.0..2.5).contains(&t) => late += y * y,
                                _ => {}
                            }
                        }
                        10.0 * (early / late).log10()
                    })
                    .collect();
                let mean = falls.iter().sum::<f64>() / 60.0;
                let spread = (falls.iter().map(|f| (f - mean).powi(2)).sum::<f64>() / 60.0).sqrt();
                assert!(spread < 1.25, "size {size}, wander {wander}: {spread} dB");
            }
        }
    }

    #[test]
    fn at_any_rate_a_host_may_try_the_room_is_set_and_rings() {
        // clap-validator runs a plugin at 1 kHz and at 768 kHz. At
        // 1 kHz the five pitches have exactly the room they need,
        // and a hair of rounding once left less: found on
        // Stillroom's Windows run on 3 December.
        for rate in [1000.0, 2000.0, 8000.0, 11_025.0, 384_000.0, 768_000.0] {
            for size in [0.25, 2.0] {
                let mut reverb = Reverb::new(rate);
                for decay in [
                    Decay::default(),
                    Decay::at(&[(31.5, 2.0); MOST]),
                    Decay::at(&[(20_000.0, 2.0); MOST]),
                ] {
                    reverb.set(&Room {
                        size,
                        decay,
                        ..Room::default()
                    });
                    for i in 0..2000 {
                        let (l, r) = reverb.next(if i == 0 { 1.0 } else { 0.0 }, 0.0);
                        assert!(l.is_finite() && r.is_finite(), "{rate}, size {size}");
                    }
                }
            }
        }
    }

    #[test]
    fn no_line_of_an_impossible_room_ever_gains() {
        // Every corner of time at five points, a tenth of a second
        // beside thirty, in rooms small to largest: what a line gives
        // is never more than went in, at any pitch, met or not.
        for rate in [44_100.0, 48_000.0, 96_000.0] {
            for corner in 0..32u32 {
                for size in [0.25, 1.0, 2.0] {
                    let decay: [f32; BANDS] =
                        std::array::from_fn(|k| if corner >> k & 1 == 1 { 30.0 } else { 0.1 });
                    let mut reverb = Reverb::new(rate);
                    reverb.set(&Room {
                        size,
                        decay: decay.into(),
                        ..Room::default()
                    });
                    for step in 0..=200 {
                        let hz = 5.0 * 4000f64.powf(step as f64 / 200.0);
                        let turn = turn(hz, reverb.rate);
                        for loss in &reverb.losses {
                            let gives = loss.db_of(turn);
                            assert!(
                                gives < 0.0,
                                "{rate}, size {size}, {decay:?}: {gives} dB at {hz} Hz"
                            );
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn a_room_thrown_between_its_extremes_while_it_rings_stays_a_number() {
        // Found by Kit Room, whose five times are five settings a host
        // may throw anywhere at once: a room full of sound, set from
        // one impossible shape to another, once put out something
        // that was not a number. Every corner of size and time, one
        // after another, with noise going in throughout.
        let mut scatter = Scatter(11);
        for rate in [44_100.0, 48_000.0, 96_000.0] {
            let mut reverb = Reverb::new(rate);
            let mut loudest = 0.0f32;
            for turn in 0..96u32 {
                let end = |bit: u32| {
                    if (turn * 37 + turn / 3) >> bit & 1 == 1 {
                        30.0
                    } else {
                        0.1
                    }
                };
                reverb.set(&Room {
                    size: if turn % 3 == 0 { 2.0 } else { 0.25 },
                    decay: [end(0), end(1), end(2), end(3), end(4)].into(),
                    wander: (turn % 2) as f32,
                    frozen: turn % 7 == 6,
                });
                for _ in 0..2400 {
                    let x = scatter.next() * 2.0 - 1.0;
                    let (l, r) = reverb.next(x, -x);
                    assert!(
                        l.is_finite() && r.is_finite(),
                        "{rate} Hz, turn {turn}: not a number"
                    );
                    loudest = loudest.max(l.abs()).max(r.abs());
                }
            }
            // And never louder than a room can be: what goes in is
            // spread over the lines, and no line gains.
            assert!(loudest < 32.0, "{rate} Hz: as loud as {loudest}");
        }
    }

    // Every rate a host is likely to run at, played and rendered: at
    // the room's own rate, a half of it and a quarter.
    fn rooms() -> impl Iterator<Item = (String, f32, fn(f32) -> Reverb)> {
        [44_100.0, 48_000.0, 88_200.0, 96_000.0, 176_400.0, 192_000.0]
            .into_iter()
            .flat_map(|rate| {
                [
                    ("playing", Reverb::new as fn(f32) -> Reverb),
                    ("rendering", Reverb::whole),
                ]
                .map(|(how, made)| (format!("{rate} {how}"), rate, made))
            })
    }

    fn bits((left, right): (f32, f32)) -> (u32, u32) {
        (left.to_bits(), right.to_bits())
    }

    #[test]
    fn with_no_predelay_the_room_is_the_room_to_the_last_bit() {
        // `begun` is the room with no predelay before it at all. Set,
        // moved, frozen, let go and reset, the room through a predelay
        // of nought gives the very same bits.
        for (name, rate, made) in rooms() {
            let (mut whole, mut bare) = (made(rate), made(rate));
            whole.set_predelay(0.0);
            let mut scatter = Scatter(5);
            let second = rate as usize;
            for i in 0..second {
                if i % 512 == 0 {
                    let share = i as f32 / rate;
                    let room = Room {
                        size: if share > 0.3 { 1.5 } else { 0.7 },
                        frozen: (0.5..0.7).contains(&share),
                        ..Room::default()
                    };
                    whole.set(&room);
                    bare.set(&room);
                    whole.set_predelay(0.0);
                }
                if i == second * 9 / 10 {
                    whole.reset();
                    bare.reset();
                }
                let (x, y) = (scatter.next() - 0.5, scatter.next() - 0.5);
                let (a, b) = (whole.next(x, y), bare.begun(x, y));
                assert_eq!(bits(a), bits(b), "{name}: sample {i}");
            }
        }
    }

    #[test]
    fn the_predelay_holds_the_room_back_by_what_it_says_to_the_sample() {
        // The room as it would be had the sound come that much later,
        // to the last bit, at every rate: the nearest whole sample of
        // the host's, whatever rate the room runs at inside.
        for (name, rate, made) in rooms() {
            for ms in [0.02, 1.0, 20.0, 123.4, PREDELAY_MS] {
                let late = (ms as f64 * 0.001 * rate as f64).round() as usize;
                let (mut set, mut bare) = (made(rate), made(rate));
                set.set_predelay(ms);
                let mut scatter = Scatter(9);
                let sound: Vec<(f32, f32)> = (0..rate as usize / 2)
                    .map(|_| (scatter.next() - 0.5, scatter.next() - 0.5))
                    .collect();
                for (i, (x, y)) in sound.iter().enumerate() {
                    let (l, r) = match i < late {
                        true => (0.0, 0.0),
                        false => sound[i - late],
                    };
                    let (a, b) = (set.next(*x, *y), bare.begun(l, r));
                    assert_eq!(bits(a), bits(b), "{name}, {ms} ms: sample {i}");
                }
            }
        }
    }

    #[test]
    fn a_predelay_out_of_range_or_not_a_number_is_brought_within_it() {
        for (asked, held) in [
            (-5.0, 0.0),
            (1e9, PREDELAY_MS),
            (f32::INFINITY, PREDELAY_MS),
            (f32::NAN, 0.0),
        ] {
            let (mut out, mut within) = (Reverb::new(RATE), Reverb::new(RATE));
            out.set_predelay(asked);
            within.set_predelay(held);
            let mut heard = 0.0f32;
            for i in 0..(RATE * 0.6) as usize {
                let x = if i == 0 { 1.0 } else { 0.0 };
                let (a, b) = (out.next(x, x), within.next(x, x));
                assert_eq!(bits(a), bits(b), "{asked}: sample {i}");
                if i == (RATE * 0.25) as usize {
                    assert_eq!(heard > 0.0, held == 0.0, "{asked}: {heard} by 250 ms");
                }
                heard = heard.max(a.0.abs());
            }
        }
    }

    // How far over 5 kHz a room answers a low note while its predelay
    // is moved by `at`, block by block, as a share of the note: a
    // click is as loud up there as anywhere, and the note is not
    // there at all. The first half second is the note coming in, which
    // is left out.
    fn clicks(rate: f32, made: fn(f32) -> Reverb, at: impl Fn(f32) -> f32) -> f32 {
        let mut reverb = made(rate);
        reverb.set(&Room {
            wander: 0.0,
            ..Room::default()
        });
        reverb.set_predelay(at(0.0));
        let mut highs = [crate::Svf::new(rate); 6];
        highs.iter_mut().for_each(|f| f.set(5_000.0, 0.707));
        let (mut most, mut note) = (0.0f32, 0.0f32);
        for i in 0..(rate * 2.0) as usize {
            let t = i as f32 / rate;
            if i % 64 == 0 {
                reverb.set_predelay(at(t));
            }
            // Eased in, so that its start is no click either.
            let x = (t * 4.0).min(1.0).powi(2)
                * (std::f64::consts::TAU * 233.0 * i as f64 / rate as f64).sin() as f32;
            let (l, _) = reverb.next(x, x);
            let high = highs.iter_mut().fold(l, |x, f| f.next(x).high);
            if t > 0.8 {
                most = most.max(high.abs());
                note = note.max(l.abs());
            }
        }
        20.0 * (most / note).log10()
    }

    #[test]
    fn a_predelay_moved_while_a_note_sounds_does_not_click() {
        type Moves = (&'static str, fn(f32) -> f32);
        let moves: [Moves; 5] = [
            ("up", |t| if t < 1.0 { 0.0 } else { 137.0 }),
            ("down", |t| if t < 1.0 { 137.0 } else { 0.0 }),
            ("a hair", |t| if t < 1.0 { 20.0 } else { 21.3 }),
            // Dragged, and thrown about faster than it can follow.
            ("dragged", |t| 250.0 * (t - 0.9).clamp(0.0, 1.0)),
            ("thrown", |t| ((t * 97.0) as usize * 89 % 251) as f32),
        ];
        for (name, rate, made) in rooms() {
            let still = clicks(rate, made, |_| 60.0);
            for (how, at) in moves {
                let heard = clicks(rate, made, at);
                assert!(
                    heard < -100.0,
                    "{name}, {how}: {heard} dB over 5 kHz, {still} still"
                );
            }
        }
    }

    #[test]
    fn a_predelay_moved_while_a_note_sounds_does_not_bend_its_pitch() {
        // From 20 ms to 180, of a note that comes round every 4 ms: it
        // is the same sample of the note at both, so a move that goes
        // from one straight to the other cannot be told from none. One
        // that slides there reads the note faster or slower on the
        // way, and is far off.
        for (name, rate, made) in rooms() {
            let (mut moved, mut left) = (made(rate), made(rate));
            moved.set_predelay(20.0);
            left.set_predelay(20.0);
            let mut worst = 0.0f32;
            for i in 0..rate as usize {
                if i == rate as usize / 2 {
                    moved.set_predelay(180.0);
                }
                let turn = 250.0 * i as f64 / rate as f64;
                let x = (std::f64::consts::TAU * turn.fract()).sin() as f32;
                let (a, b) = (moved.next(x, x), left.next(x, x));
                worst = worst.max((a.0 - b.0).abs()).max((a.1 - b.1).abs());
            }
            assert!(worst < 2e-3, "{name}: off by up to {worst}");
        }
    }

    #[test]
    fn a_moved_predelay_settles_exactly_where_it_was_sent() {
        // However it was thrown about, a tenth of a second after it is
        // let go it is what it says, to the sample.
        let mut reverb = Reverb::new(RATE);
        let late = (RATE * 0.05) as usize;
        for i in 0..(RATE * 0.5) as usize {
            if i % 64 == 0 {
                reverb.set_predelay((i % 241) as f32);
            }
            reverb.next(0.0, 0.0);
        }
        reverb.set_predelay(50.0);
        let mut bare = Reverb::new(RATE);
        (0..(RATE * 0.5) as usize).for_each(|_| {
            bare.begun(0.0, 0.0);
        });
        let click = (RATE * 0.1) as usize;
        let mut heard = false;
        for i in 0..(RATE * 0.6) as usize {
            let at = |when: usize| if i == when { 1.0 } else { 0.0 };
            let (x, y) = (at(click), at(click + late));
            let (a, b) = (reverb.next(x, x), bare.begun(y, y));
            assert_eq!(bits(a), bits(b), "sample {i}");
            heard |= a.0 != 0.0;
        }
        assert!(heard);
    }

    #[test]
    fn frozen_nothing_that_was_played_waits_in_the_predelay_to_come_in_later() {
        // Loud while the room is frozen, then let go in silence: with
        // 200 ms of predelay the last of it would come in then.
        for (name, rate, made) in rooms() {
            let ring = |loud: f32| {
                let mut reverb = made(rate);
                reverb.set_predelay(200.0);
                let mut scatter = Scatter(13);
                (0..rate as usize)
                    .map(|i| {
                        let t = i as f32 / rate;
                        if i % 480 == 0 {
                            reverb.set(&Room {
                                frozen: (0.4..0.8).contains(&t),
                                ..Room::default()
                            });
                        }
                        let x = scatter.next() - 0.5;
                        let x = match t {
                            t if t < 0.3 => x,
                            t if (0.5..0.7).contains(&t) => x * loud,
                            _ => 0.0,
                        };
                        bits(reverb.next(x, -x))
                    })
                    .collect::<Vec<_>>()
            };
            assert!(ring(0.0) == ring(4.0), "{name}: what was played came in");
        }
    }

    #[test]
    fn a_reset_empties_the_predelay_and_leaves_it_where_it_was_set() {
        for (name, rate, made) in rooms() {
            let (mut used, mut fresh) = (made(rate), made(rate));
            let mut scatter = Scatter(17);
            used.set_predelay(10.0);
            for _ in 0..rate as usize / 2 {
                used.next(scatter.next() - 0.5, scatter.next() - 0.5);
            }
            // Moved, and reset before the move is made.
            used.set_predelay(200.0);
            used.reset();
            fresh.set_predelay(200.0);
            let mut heard = false;
            for i in 0..rate as usize / 2 {
                let x = if i == 100 { 1.0 } else { 0.0 };
                let (a, b) = (used.next(x, x), fresh.next(x, x));
                assert_eq!(bits(a), bits(b), "{name}: sample {i}");
                assert!(i > rate as usize / 5 || a == (0.0, 0.0), "{name}: {i}");
                heard |= a.0 != 0.0;
            }
            assert!(heard, "{name}: nothing came");
        }
    }
}
