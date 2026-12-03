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
    /// Seconds to fall 60 dB: under the low split, between the two,
    /// and over the high one. Each is met at a third of the low
    /// split, midway between the two, and three times the high.
    /// Times more than about four to one apart are met less closely.
    pub decay: [f32; 3],
    /// Where the three meet, in hertz.
    pub split: [f32; 2],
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
            decay: [2.4, 2.0, 1.0],
            split: [250.0, 4000.0],
            wander: 0.5,
            frozen: false,
        }
    }
}

// A delay line whose length can glide and be read between samples.
#[derive(Debug, Clone)]
struct Line {
    buf: Vec<f32>,
    at: usize,
    len: f32,
    want: f32,
}

impl Line {
    fn new(longest: usize) -> Self {
        Self {
            buf: vec![0.0; longest.next_power_of_two().max(8)],
            at: 0,
            len: 1.0,
            want: 1.0,
        }
    }

    fn clear(&mut self) {
        self.buf.fill(0.0);
        self.len = self.want;
    }

    // What went in `back` samples ago. On a whole number it is that
    // sample as it was; between two, a curve through four.
    #[inline]
    fn read(&self, back: f32) -> f32 {
        let mask = self.buf.len() - 1;
        let whole = back as usize;
        let part = back - whole as f32;
        let tap = |k: usize| self.buf[(self.at + self.buf.len() - whole - k) & mask];
        if part == 0.0 {
            return tap(0);
        }
        // A curve through the sample before `whole` and the three
        // from it on.
        let before = self.buf[(self.at + self.buf.len() + 1 - whole) & mask];
        let (y0, y1, y2, y3) = (before, tap(0), tap(1), tap(2));
        let c1 = 0.5 * (y2 - y0);
        let c2 = y0 - 2.5 * y1 + 2.0 * y2 - 0.5 * y3;
        let c3 = 0.5 * (y3 - y0) + 1.5 * (y1 - y2);
        ((c3 * part + c2) * part + c1) * part + y1
    }

    // The length a step nearer to where it is wanted; once it is
    // there it is exactly there, and reads are whole again.
    #[inline]
    fn glide(&mut self) -> f32 {
        let gap = self.want - self.len;
        self.len = match gap.abs() < 0.01 {
            true => self.want,
            false => self.len + gap * GLIDE,
        };
        self.len
    }

    #[inline]
    fn write(&mut self, x: f32) {
        self.at = (self.at + 1) & (self.buf.len() - 1);
        self.buf[self.at] = x;
    }
}

// The loss of one line: a gain for the middle, and a shelf each for
// what is under and over it, second order, memory in doubles.
#[derive(Debug, Clone, Copy, Default)]
struct Loss {
    gain: f64,
    shelves: [[f64; 5]; 2],
    z: [[f64; 2]; 2],
}

// A shelf of `gain` (as a ratio) below or above `turn` (the corner as
// a share of the rate, times two pi), as steep as a shelf goes
// without a bump. Its gain in decibels at any pitch is very nearly
// in proportion to its gain in decibels at the far end, which is
// what lets two lines of unlike length lose alike at every pitch.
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

// How many dB a shelf gives at `turn`.
fn shelf_db(c: &[f64; 5], turn: f64) -> f64 {
    let (re1, im1) = (turn.cos(), -turn.sin());
    let (re2, im2) = ((2.0 * turn).cos(), -(2.0 * turn).sin());
    let top = (c[0] + c[1] * re1 + c[2] * re2, c[1] * im1 + c[2] * im2);
    let under = (1.0 + c[3] * re1 + c[4] * re2, c[3] * im1 + c[4] * im2);
    10.0 * ((top.0 * top.0 + top.1 * top.1) / (under.0 * under.0 + under.1 * under.1)).log10()
}

// Three sums in three unknowns, middle + a low + b high = want, for
// the three pitches a room's times are asked at.
fn solve(a: [f64; 3], b: [f64; 3], want: [f64; 3]) -> [f64; 3] {
    let det = |m: [[f64; 3]; 3]| {
        m[0][0] * (m[1][1] * m[2][2] - m[1][2] * m[2][1])
            - m[0][1] * (m[1][0] * m[2][2] - m[1][2] * m[2][0])
            + m[0][2] * (m[1][0] * m[2][1] - m[1][1] * m[2][0])
    };
    let rows = [[1.0, a[0], b[0]], [1.0, a[1], b[1]], [1.0, a[2], b[2]]];
    let whole = det(rows);
    std::array::from_fn(|k| {
        let mut swapped = rows;
        (0..3).for_each(|j| swapped[j][k] = want[j]);
        det(swapped) / whole
    })
}

// The pitches the three times are asked at: a third of the low
// split, midway between the two, and three times the high one.
fn asked_at(turns: [f64; 2]) -> [f64; 3] {
    [
        turns[0] / 3.0,
        (turns[0] * turns[1]).sqrt(),
        (turns[1] * 3.0).min(3.0),
    ]
}

impl Loss {
    // How many dB the line gives each time round, at `turn`.
    fn db_of(&self, turn: f64) -> f64 {
        20.0 * self.gain.log10()
            + shelf_db(&self.shelves[0], turn)
            + shelf_db(&self.shelves[1], turn)
    }

    // The line's loss each time round, to be `want` dB at the three
    // pitches. A shelf still gives a little at the others' pitches,
    // and how much is not quite in proportion to its gain, so the
    // three gains are found by trying: each try measures how far off
    // the three pitches are and puts that right as if it were.
    fn set(&mut self, want: [f64; 3], turns: [f64; 2], share: &([f64; 3], [f64; 3])) {
        let at = asked_at(turns);
        let mut db = solve(share.0, share.1, want);
        for _ in 0..6 {
            self.gain = 10f64.powf(db[0] / 20.0);
            self.shelves = [
                shelf(10f64.powf(db[1] / 20.0), turns[0], false),
                shelf(10f64.powf(db[2] / 20.0), turns[1], true),
            ];
            let off: [f64; 3] = std::array::from_fn(|j| want[j] - self.db_of(at[j]));
            let more = solve(share.0, share.1, off);
            (0..3).for_each(|k| db[k] += more[k]);
        }
        self.gain = 10f64.powf(db[0] / 20.0);
        self.shelves = [
            shelf(10f64.powf(db[1] / 20.0), turns[0], false),
            shelf(10f64.powf(db[2] / 20.0), turns[1], true),
        ];
    }

    #[inline]
    fn next(&mut self, x: f32) -> f32 {
        let mut x = x as f64 * self.gain;
        for (c, z) in self.shelves.iter().zip(&mut self.z) {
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
    lines: Vec<Line>,
    // Each channel's delay at a size of one, in samples.
    secs: [f32; N],
    from: [usize; N],
    turned: [f32; N],
}

pub struct Reverb {
    rate: f32,
    steps: Vec<Step>,
    lines: Vec<Line>,
    secs: [f32; N],
    losses: [Loss; N],
    // Where each wandering line is in its wander, and its pace.
    turn: [f32; WANDERERS],
    pace: [f32; WANDERERS],
    wander: f32,
    frozen: bool,
    set: Option<Room>,
}

impl Reverb {
    pub fn new(rate: f32) -> Self {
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
                    lines: (0..N).map(|_| Line::new(room(*longest))).collect(),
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
            steps,
            lines: (0..N).map(|_| Line::new(room(LOOP_SECS.1))).collect(),
            secs,
            losses: [Loss::default(); N],
            turn: std::array::from_fn(|i| i as f32 / WANDERERS as f32),
            pace: std::array::from_fn(|i| WANDER_HZ * 1.37f32.powi(i as i32) / rate),
            wander: 0.0,
            frozen: false,
            set: None,
        };
        reverb.set(&Room::default());
        reverb.reset();
        reverb
    }

    /// Silence, with every length where it is wanted.
    pub fn reset(&mut self) {
        self.steps
            .iter_mut()
            .flat_map(|step| &mut step.lines)
            .chain(&mut self.lines)
            .for_each(Line::clear);
        self.losses
            .iter_mut()
            .for_each(|loss| loss.z = [[0.0; 2]; 2]);
    }

    /// The room as it is to be from here on. A change of size glides.
    pub fn set(&mut self, room: &Room) {
        if self.set.as_ref() == Some(room) {
            return;
        }
        self.set = Some(*room);
        let size = room.size.clamp(SIZE.0, SIZE.1);
        for step in &mut self.steps {
            for (line, secs) in step.lines.iter_mut().zip(step.secs) {
                line.want = (secs * size * self.rate).round().max(1.0);
            }
        }
        (self.wander, self.frozen) = (room.wander.clamp(0.0, 1.0), room.frozen);
        let turn = |hz: f32| 2.0 * PI * (hz as f64).min(self.rate as f64 * 0.45) / self.rate as f64;
        let corners = [turn(room.split[0]), turn(room.split[1])];
        // The share of a shelf's whole gain that it gives at each
        // of the three pitches, measured on a small one.
        let probe = 10f64.powf(-1.0 / 20.0);
        let (low, high) = (
            shelf(probe, corners[0], false),
            shelf(probe, corners[1], true),
        );
        let at = asked_at(corners);
        let share = (
            at.map(|turn| -shelf_db(&low, turn)),
            at.map(|turn| -shelf_db(&high, turn)),
        );
        for (i, line) in self.lines.iter_mut().enumerate() {
            line.want = (self.secs[i] * size * self.rate).round().max(4.0);
            // A line loses, each time round, 60 dB times the share
            // its length is of the time asked: so every line falls
            // at the one rate.
            let secs = (line.want / self.rate) as f64;
            let want = room
                .decay
                .map(|decay| -60.0 * secs / (decay as f64).max(0.05));
            self.losses[i].set(want, corners, &share);
        }
    }

    /// One sample of the sound in; one of the room out, and nothing
    /// of the sound itself.
    #[inline]
    pub fn next(&mut self, left: f32, right: f32) -> (f32, f32) {
        // The sound goes into every channel, left and right by turns.
        let (left, right) = match self.frozen {
            true => (0.0, 0.0),
            false => (left, right),
        };
        let mut x: [f32; N] = std::array::from_fn(|i| if i % 2 == 0 { left } else { right });
        for step in &mut self.steps {
            let mut y = [0.0f32; N];
            for (i, line) in step.lines.iter_mut().enumerate() {
                line.write(x[i]);
                let back = line.glide();
                y[i] = line.read(back);
            }
            x = std::array::from_fn(|i| y[step.from[i]] * step.turned[i]);
            hadamard(&mut x);
        }
        // Round the loop: what each line gave a length ago, less its
        // loss, mixed, and back in with the diffused sound.
        let mut back: [f32; N] = [0.0; N];
        for (i, line) in self.lines.iter_mut().enumerate() {
            let mut len = line.glide();
            if i % (N / WANDERERS) == 0 && self.wander > 0.0 {
                let k = i / (N / WANDERERS);
                self.turn[k] += self.pace[k];
                self.turn[k] -= self.turn[k].floor();
                let swing = (self.turn[k] * std::f32::consts::TAU).sin();
                len += (1.0 + swing) * self.wander * WANDER_MS * 0.001 * self.rate;
            }
            let heard = line.read(len - 1.0);
            back[i] = match self.frozen {
                true => heard,
                false => self.losses[i].next(heard),
            };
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
        for (i, line) in self.lines.iter_mut().enumerate() {
            line.write(x[i] + back[i]);
        }
        // What comes out is the loop's lines, half to each side. The
        // diffused sound reaches them at once, so the room starts as
        // the diffuser's spread and carries on as the loop.
        let level = (2.0 / N as f32).sqrt();
        (out_l * level, out_r * level)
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

    #[test]
    fn every_line_falls_at_the_rate_asked_at_the_three_pitches() {
        // The loop loses nothing but what its lines' filters take, so
        // the room falls as they do: each line's loss a second, at
        // the pitch each time is asked at, is that time's to within a
        // hundredth, at every rate and size.
        let rooms = [
            [2.4, 2.0, 1.0],
            [1.0, 1.0, 1.0],
            [0.8, 1.6, 0.5],
            [4.0, 3.0, 1.5],
            [0.8, 3.0, 0.5],
        ];
        for rate in [44_100.0, 48_000.0, 96_000.0, 192_000.0] {
            for decay in rooms {
                for size in [0.25, 1.0, 2.0] {
                    let split = [300.0, 5000.0];
                    let mut reverb = Reverb::new(rate);
                    reverb.set(&Room {
                        decay,
                        split,
                        size,
                        ..Room::default()
                    });
                    let pitches = [100.0, (300.0f64 * 5000.0).sqrt(), 15_000.0];
                    for (line, loss) in reverb.lines.iter().zip(&reverb.losses) {
                        let secs = (line.want / rate) as f64;
                        for (hz, want) in pitches.iter().zip(decay) {
                            let got =
                                -60.0 * secs / loss.db_of(std::f64::consts::TAU * hz / rate as f64);
                            assert!(
                                (got / want as f64 - 1.0).abs() < 0.01,
                                "{rate}, {decay:?}, size {size}: {got} s at {hz} Hz"
                            );
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn between_those_pitches_every_line_still_falls_at_one_rate() {
        // What makes a room ring is one line holding a pitch longer
        // than the rest. At every pitch from 30 Hz to 18 kHz the
        // fastest and the slowest of the sixteen are within a
        // fiftieth of each other for an ordinary room, and within a
        // tenth where the three times are as unlike as four to one,
        // which is where the shelves' shape tells.
        for (decay, within) in [([2.4, 2.0, 1.0], 0.98), ([0.8, 3.0, 0.5], 0.9)] {
            let mut reverb = Reverb::new(RATE);
            reverb.set(&Room {
                decay,
                ..Room::default()
            });
            for step in 0..=60 {
                let hz = 30.0 * 600f64.powf(step as f64 / 60.0);
                let turn = std::f64::consts::TAU * hz / RATE as f64;
                let rates: Vec<f64> = reverb
                    .lines
                    .iter()
                    .zip(&reverb.losses)
                    .map(|(line, loss)| loss.db_of(turn) / line.want as f64)
                    .collect();
                let (least, most) = rates
                    .iter()
                    .fold((f64::MAX, f64::MIN), |(a, b), r| (a.min(*r), b.max(*r)));
                assert!(
                    most / least > within,
                    "{decay:?} at {hz} Hz: {least} to {most}"
                );
            }
        }
    }

    #[test]
    fn the_room_as_heard_falls_in_the_time_asked() {
        // The same, measured from what comes out: an octave round
        // each pitch, both sides. One time for every pitch is met
        // within a twentieth, about what an ear can tell. With three
        // unlike times an octave takes in pitches that fall faster
        // and slower than its middle, so the measure itself is only
        // good to a tenth or so.
        let rooms = [
            ([1.0, 1.0, 1.0], 0.05),
            ([2.5, 2.5, 2.5], 0.05),
            ([2.4, 2.0, 1.0], 0.12),
            ([4.0, 3.0, 1.5], 0.12),
        ];
        for rate in [44_100.0, 48_000.0, 96_000.0] {
            for (decay, within) in rooms {
                let room = Room {
                    decay,
                    split: [300.0, 5000.0],
                    wander: 0.0,
                    ..Room::default()
                };
                let (left, right) = rung(rate, &room, decay[0].max(decay[1]) * 1.6);
                for (hz, want) in [(100.0, decay[0]), (1225.0, decay[1]), (15_000.0, decay[2])] {
                    let got = (t60(&band(&left, rate, hz), rate)
                        + t60(&band(&right, rate, hz), rate))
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
                decay: [2.0, 2.0, 2.0],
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
            decay: [2.0, 2.0, 2.0],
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
            decay: [60.0, 60.0, 60.0],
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
}
