//! The first reflections of a room of a certain shape: what comes
//! back from its walls, floor and ceiling before the rest runs
//! together. Worked out by mirrors, as light would go: a wall stands
//! for a copy of the sound as far behind it as the sound is in front,
//! and a copy counts only where the way from it to the ear really
//! meets the wall between the wall's own ends.
//!
//! Every plan is the same on its left and its right, and the two
//! sides of the sound stand as far from the middle as each other, so
//! left and right are treated alike to the sample.

use crate::walls::{MANY, Off};
use std::f32::consts::PI;

/// The plan a room is built on.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Shape {
    /// A plain room, a little longer than it is wide.
    Box,
    /// Long, narrow and tall, as an old concert hall or a church.
    Long,
    /// Narrow where the sound is and wide behind you.
    Fan,
    /// Ten walls in a ring, that send the sound back together.
    Round,
    /// Hardly wider than you are, and very long.
    Passage,
}

const SOUND: f32 = 343.0;
const CORNERS: usize = 10;
/// The most reflections each ear is given of each side of the sound.
const MOST: usize = 28;
const ORDERS: usize = 3;
// Later than this it is the room's own tail that is heard.
const LATEST_SECS: f32 = 0.2;
const MOVE_MS: f32 = 30.0;
const RINGS_SECS: f32 = 0.15;
// Half the way between the ears, and how far each looks out from
// straight ahead.
const EAR: f32 = 0.09;
const LOOKS_OUT: f32 = 0.9;
// What a wall takes when it is only asked which reflections are the
// loudest, so that which they are does not hang on the decay.
const USUAL: f32 = 0.8;
// The pitches a wall's loss is worked out at.
const LOW_HZ: f32 = 1000.0;
const HIGH_HZ: f32 = 6000.0;
// Walls are not mirrors: from the second one on a reflection is
// spread by two short allpasses.
const SPREAD_MS: [f32; 2] = [3.1, 4.7];
const SPREAD: f32 = 0.5;
// And every one of them comes back a little differently to each ear, or
// a sound in the middle stays there and is heard as more of itself. An
// allpass turned one way on the left and the other on the right is as
// loud at every pitch on both, and at one over the root of three what
// it gives the two has nothing in common, all in all. Below 50 Hz or so
// it leaves them together.
const SCATTER_MS: f32 = 3.1;
const SCATTER: [f32; 2] = [0.577_350_26, -0.577_350_26];
// What comes back sooner than the first of these is heard as the sound
// itself, which is Mix's to give: it is what `likeness` takes a
// recording's own for. From the second on it is all there.
const WITH_IT_SECS: [f32; 2] = [0.0025, 0.0045];

impl Shape {
    pub const ALL: [Self; 5] = [Self::Box, Self::Long, Self::Fan, Self::Round, Self::Passage];

    /// How long and how high it is at a size of one, in metres.
    fn size(self) -> (f32, f32) {
        match self {
            Self::Box => (18.0, 7.0),
            Self::Long => (30.0, 12.0),
            Self::Fan => (22.0, 10.0),
            Self::Round => (18.0, 9.0),
            Self::Passage => (32.0, 3.2),
        }
    }

    // Half of it at its end where the sound is and at the other.
    fn half(self) -> (f32, f32) {
        match self {
            Self::Box => (7.0, 7.0),
            Self::Long => (5.5, 5.5),
            Self::Fan => (4.5, 12.0),
            Self::Round => (0.0, 0.0),
            Self::Passage => (1.5, 1.5),
        }
    }
}

/// Where everything stands in a room of a shape, in metres, for a
/// picture of it. Across is from its middle and along from the wall
/// behind the sound.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Plan {
    corners: [[f32; 2]; CORNERS],
    count: usize,
    pub high: f32,
    /// The left of the sound. The right is as far the other way.
    pub from: [f32; 2],
    /// Where it is heard.
    pub to: [f32; 2],
}

const FROM_HIGH: f32 = 1.5;
const TO_HIGH: f32 = 1.3;
// The lowest a ceiling comes.
const LOWEST: f32 = 1.9;

impl Plan {
    /// Of a room `size` times what it is at one, with the sound
    /// `distance` off, 0 to 1.
    pub fn of(shape: Shape, size: f32, distance: f32) -> Self {
        let (long, high) = shape.size();
        let (first, last) = shape.half();
        let mut corners = [[0.0; 2]; CORNERS];
        let count = match shape {
            Shape::Round => {
                let r = long / 2.0;
                for (k, at) in corners.iter_mut().enumerate() {
                    let turn = 2.0 * PI * (k as f32 + 0.5) / CORNERS as f32;
                    *at = [r * turn.sin(), r - r * turn.cos()];
                }
                CORNERS
            }
            _ => {
                corners[..4].copy_from_slice(&[
                    [first, 0.0],
                    [last, long],
                    [-last, long],
                    [-first, 0.0],
                ]);
                4
            }
        };
        corners.iter_mut().for_each(|at| *at = at.map(|x| x * size));
        let long = long * size;
        let to = 0.75 * long;
        let apart = long * (0.08 + 0.54 * distance);
        let from = to - apart;
        let mut plan = Self {
            corners,
            count,
            // A small room is not as low as it is short.
            high: (high * size.powf(0.6)).max(LOWEST),
            from: [0.0, from],
            to: [0.0, to],
        };
        plan.from[0] = -(0.35 * apart).min(0.6 * plan.half_at(from));
        plan
    }

    /// Its corners, in order round it.
    pub fn corners(&self) -> &[[f32; 2]] {
        &self.corners[..self.count]
    }

    // From the middle to the wall at one place along it.
    fn half_at(&self, along: f32) -> f32 {
        let walls = (0..self.count).map(|k| self.wall(k));
        let across = walls.filter_map(|([ax, ay], [bx, by])| {
            let share = (along - ay) / (by - ay);
            (0.0..=1.0)
                .contains(&share)
                .then(|| (ax + (bx - ax) * share).abs())
        });
        across.fold(f32::MAX, f32::min)
    }

    fn wall(&self, k: usize) -> ([f32; 2], [f32; 2]) {
        (self.corners[k], self.corners[(k + 1) % self.count])
    }

    // How far a sound goes in it between one wall and the next, taken
    // all in all: four times its room over its walls.
    fn between_walls(&self) -> f32 {
        let (mut round, mut twice) = (0.0, 0.0);
        for k in 0..self.count {
            let ([ax, ay], [bx, by]) = self.wall(k);
            round += (bx - ax).hypot(by - ay);
            twice += ax * by - bx * ay;
        }
        let floor = twice.abs() / 2.0;
        4.0 * floor * self.high / (2.0 * floor + round * self.high)
    }

    fn mirrored(&self, k: usize, [x, y]: [f32; 2]) -> [f32; 2] {
        let ([ax, ay], [bx, by]) = self.wall(k);
        let (dx, dy) = (bx - ax, by - ay);
        let off = 2.0 * ((x - ax) * dy - (y - ay) * dx) / (dx * dx + dy * dy);
        [x - off * dy, y + off * dx]
    }

    // Where a straight way from `a` to `b` goes through a wall, if it
    // does between the wall's ends.
    fn met(&self, k: usize, a: [f32; 2], b: [f32; 2]) -> Option<[f32; 2]> {
        let ([px, py], [qx, qy]) = self.wall(k);
        let (ux, uy) = (b[0] - a[0], b[1] - a[1]);
        let (vx, vy) = (qx - px, qy - py);
        let cross = ux * vy - uy * vx;
        if cross.abs() < 1e-9 {
            return None;
        }
        let along = ((px - a[0]) * vy - (py - a[1]) * vx) / cross;
        let on = ((px - a[0]) * uy - (py - a[1]) * ux) / cross;
        let within = (1e-5..=1.0).contains(&along) && (0.0..=1.0).contains(&on);
        within.then(|| [a[0] + ux * along, a[1] + uy * along])
    }

    // Whether the sound really gets from the last of `images` to
    // `ear` by way of these walls, in turn.
    fn is_way(&self, walls: &[usize], images: &[[f32; 2]], ear: [f32; 2]) -> bool {
        let mut at = ear;
        for (wall, image) in walls.iter().zip(images).rev() {
            match self.met(*wall, at, *image) {
                Some(hit) => at = hit,
                None => return false,
            }
        }
        true
    }

    // Gives every way from the left of the sound to `ear` by no more
    // than `ORDERS` walls to `found`: where it seems to come from, and
    // by how many.
    fn ways(&self, ear: [f32; 2], mut found: impl FnMut([f32; 2], usize)) {
        found(self.from, 0);
        // With so many walls the third time round is past counting,
        // and the tail's.
        let most = if self.count > 4 { 2 } else { ORDERS };
        let mut walls = [0usize; ORDERS];
        let mut images = [[0.0; 2]; ORDERS];
        let mut deep = 0;
        loop {
            if walls[deep] == self.count {
                if deep == 0 {
                    return;
                }
                deep -= 1;
                walls[deep] += 1;
                continue;
            }
            if deep > 0 && walls[deep] == walls[deep - 1] {
                walls[deep] += 1;
                continue;
            }
            let before = if deep == 0 {
                self.from
            } else {
                images[deep - 1]
            };
            images[deep] = self.mirrored(walls[deep], before);
            if self.is_way(&walls[..=deep], &images[..=deep], ear) {
                found(images[deep], deep + 1);
            }
            if deep + 1 < most {
                deep += 1;
                walls[deep] = 0;
            } else {
                walls[deep] += 1;
            }
        }
    }
}

/// One reflection: how late it is, how loud against the sound as it
/// comes straight, and how many walls it met.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
struct Tap {
    secs: f32,
    gain: f32,
    walls: usize,
    at: usize,
}

// What each ear is given of the side of the sound nearer to it and of
// the other. The right ear's are the left's, crossed over.
#[derive(Debug, Clone, Copy)]
struct Taps {
    near: [Tap; MOST],
    far: [Tap; MOST],
    count: [usize; 2],
}

impl Taps {
    const NONE: Self = Self {
        near: [Tap {
            secs: 0.0,
            gain: 0.0,
            walls: 1,
            at: 0,
        }; MOST],
        far: [Tap {
            secs: 0.0,
            gain: 0.0,
            walls: 1,
            at: 0,
        }; MOST],
        count: [0; 2],
    };

    fn of(plan: &Plan, rate: f32) -> Self {
        let mut taps = Self::NONE;
        // The left of the sound to the left ear, and to the right one.
        for (ear, side) in [-1.0f32, 1.0].into_iter().enumerate() {
            let list = if ear == 0 {
                &mut taps.near
            } else {
                &mut taps.far
            };
            taps.count[ear] = reflected(plan, side, rate, list);
        }
        taps
    }

    // The same without what comes back along with the sound itself.
    fn after_it(mut self) -> Self {
        let [none, all] = WITH_IT_SECS;
        for tap in self.near.iter_mut().chain(&mut self.far) {
            let share = ((tap.secs - none) / (all - none)).clamp(0.0, 1.0);
            tap.gain *= share * share * (3.0 - 2.0 * share);
        }
        self
    }

    fn lists(&self) -> [&[Tap]; 2] {
        [&self.near[..self.count[0]], &self.far[..self.count[1]]]
    }
}

/// The loudest echoes of a plain box, as many to the left as to the
/// right, for `Walls`: as late as they are against how late they are on
/// average by what they carry, none later than `latest` of that, and all
/// of them together as loud as the sound. What goes left and what goes
/// right come to nought between them.
pub(crate) fn echoes_of_a_box(latest: f64) -> [Off; MANY] {
    // The echoes' times are all that is wanted of a rate here.
    let taps = Taps::of(&Plan::of(Shape::Box, 0.5, 0.5), 48_000.0);
    let mut out = [Off::default(); MANY];
    let half = MANY / 2;
    for (side, list) in taps.lists().into_iter().enumerate() {
        let of = &mut out[side * half..][..half];
        for (off, tap) in of.iter_mut().zip(list) {
            *off = Off {
                late: tap.secs as f64,
                gain: (tap.gain * USUAL.powi(tap.walls as i32)) as f64,
                again: tap.walls > 1,
            };
        }
        let sum: f64 = of.iter().map(|off| off.gain).sum();
        let way = if side == 0 { 1.0 } else { -1.0 };
        of.iter_mut().for_each(|off| off.gain *= way / sum);
    }
    let power: f64 = out.iter().map(|off| off.gain * off.gain).sum();
    let mean = out
        .iter()
        .map(|off| off.late * off.gain * off.gain)
        .sum::<f64>()
        / power;
    for off in &mut out {
        off.late = (off.late / mean).min(latest);
        off.gain /= power.sqrt();
    }
    out
}

// Fills `list` with the loudest ways to one ear, `side` being -1 for
// the left; how many there are.
fn reflected(plan: &Plan, side: f32, rate: f32, list: &mut [Tap; MOST]) -> usize {
    let ear = [plan.to[0] + side * EAR, plan.to[1]];
    let straight = {
        let (x, y) = (plan.from[0] - plan.to[0], plan.from[1] - plan.to[1]);
        x.hypot(y).max(0.1)
    };
    // By the floor, the ceiling, both or neither: how far up or down
    // it seems to come from, and by how many of them.
    let high = plan.high;
    let heights = [
        (FROM_HIGH - TO_HIGH, 0),
        (-FROM_HIGH - TO_HIGH, 1),
        (2.0 * high - FROM_HIGH - TO_HIGH, 1),
        (2.0 * high + FROM_HIGH - TO_HIGH, 2),
        (FROM_HIGH - TO_HIGH - 2.0 * high, 2),
    ];
    let mut count = 0;
    plan.ways(ear, |image, walls| {
        let (x, y) = (image[0] - ear[0], image[1] - ear[1]);
        // The ear is turned out from the way to the sound.
        let turn = x.atan2(-y) - side * LOOKS_OUT;
        let hears = 0.65 + 0.35 * turn.cos();
        for (up, more) in heights {
            let walls = walls + more;
            let far = (x * x + y * y + up * up).sqrt();
            // As late as it is later than the sound straight.
            let secs = (far - straight).max(0.0) / SOUND;
            if walls == 0 || walls > ORDERS || secs > LATEST_SECS {
                continue;
            }
            let tap = Tap {
                secs,
                gain: hears * straight / far,
                walls,
                at: (secs * rate).round() as usize,
            };
            let loud = |tap: &Tap| tap.gain * USUAL.powi(tap.walls as i32);
            let place = list[..count].partition_point(|one| loud(one) >= loud(&tap));
            if place < MOST {
                let last = count.min(MOST - 1);
                list.copy_within(place..last, place + 1);
                list[place] = tap;
                count = (count + 1).min(MOST);
            }
        }
    });
    count
}

// A short allpass, for one channel.
#[derive(Debug, Clone)]
struct Allpass {
    by: f32,
    line: Vec<f32>,
    at: usize,
}

impl Allpass {
    #[inline]
    fn next(&mut self, x: f32) -> f32 {
        let old = self.line[self.at];
        let kept = x - self.by * old;
        self.line[self.at] = kept;
        self.at += 1;
        if self.at == self.line.len() {
            self.at = 0;
        }
        old + self.by * kept
    }
}

/// What gives a room's first reflections, a sample at a time.
#[derive(Debug, Clone)]
pub(crate) struct Early {
    rate: f32,
    line: Vec<[f32; 2]>,
    mask: usize,
    at: usize,
    // How much of the line has been written since it was cleared.
    fresh: usize,
    taps: [Taps; 2],
    // The plan that is heard, the one it is fading to if it is, and
    // the one that was last asked for.
    plan: Option<Plan>,
    to: Option<Plan>,
    asked: Option<Plan>,
    along: f32,
    // For how many samples yet walls that have gone are still heard:
    // what spreads and dulls them has some of the sound left in it.
    rings: usize,
    // What a wall does to a sound: a gain and how much of the last.
    wall: (f32, f32),
    // Each ear's, for each wall in turn.
    lost: [[f32; ORDERS]; 2],
    spread: [[Allpass; 2]; 2],
    scatter: [Allpass; 2],
}

impl Early {
    pub fn new(highest_rate: f32) -> Self {
        let room = ((LATEST_SECS * highest_rate) as usize + 2).next_power_of_two();
        let allpass = |ms: f32, by: f32| Allpass {
            by,
            line: vec![0.0; samples(ms, highest_rate)],
            at: 0,
        };
        Self {
            rate: highest_rate,
            line: vec![[0.0; 2]; room],
            mask: room - 1,
            at: 0,
            fresh: 0,
            taps: [Taps::NONE; 2],
            plan: None,
            to: None,
            asked: None,
            along: 0.0,
            rings: 0,
            wall: (1.0, 0.0),
            lost: [[0.0; ORDERS]; 2],
            spread: std::array::from_fn(|_| SPREAD_MS.map(|ms| allpass(ms, SPREAD))),
            scatter: SCATTER.map(|by| allpass(SCATTER_MS, by)),
        }
    }

    /// Another rate, no higher than it was made for. It forgets what
    /// it has heard.
    pub fn at_rate(&mut self, rate: f32) {
        self.rate = rate;
        // They have the room: `rate` is no higher than the first.
        for one in self.spread.iter_mut() {
            for (one, ms) in one.iter_mut().zip(SPREAD_MS) {
                one.line.resize(samples(ms, rate), 0.0);
            }
        }
        for one in &mut self.scatter {
            one.line.resize(samples(SCATTER_MS, rate), 0.0);
        }
        self.reset();
    }

    pub fn reset(&mut self) {
        self.fresh = 0;
        self.rings = 0;
        self.lost = [[0.0; ORDERS]; 2];
        for one in self.spread.iter_mut().flatten().chain(&mut self.scatter) {
            one.line.fill(0.0);
            one.at = 0;
        }
        self.land();
    }

    fn land(&mut self) {
        (self.plan, self.to, self.along) = (self.asked, self.asked, 0.0);
        self.taps[0] = self.told(self.asked);
    }

    fn told(&self, plan: Option<Plan>) -> Taps {
        plan.map_or(Taps::NONE, |plan| Taps::of(&plan, self.rate).after_it())
    }

    /// The room to be heard from here on, and how long it rings at
    /// `LOW_HZ` and at `HIGH_HZ`, which says what its walls take.
    pub fn set(&mut self, plan: Option<Plan>, time_at: impl Fn(f32) -> f32) {
        if let Some(plan) = &plan {
            let between = plan.between_walls() / SOUND;
            let kept = |hz: f32| 10.0f32.powf(-3.0 * between / time_at(hz).max(0.05));
            self.wall = wall(kept(LOW_HZ), kept(HIGH_HZ), self.rate);
        }
        self.asked = plan;
        if self.fresh == 0 && self.plan != self.asked {
            self.land();
        }
    }

    pub fn is_on(&self) -> bool {
        self.plan.is_some() || self.asked.is_some() || self.rings > 0
    }

    /// Takes a sample of each side in, for later.
    #[inline]
    pub fn hear(&mut self, left: f32, right: f32) {
        self.at = (self.at + 1) & self.mask;
        self.line[self.at] = [left, right];
        self.fresh = (self.fresh + 1).min(self.mask + 1);
    }

    /// A sample of each side in, and what each ear hears of the walls.
    #[inline]
    pub fn next(&mut self, left: f32, right: f32) -> [f32; 2] {
        self.hear(left, right);
        if self.plan == self.to && self.asked != self.to {
            (self.to, self.along) = (self.asked, 0.0);
            self.taps[1] = self.told(self.to);
        }
        self.rings = match self.plan.or(self.to) {
            Some(_) => (RINGS_SECS * self.rate) as usize,
            None => self.rings.saturating_sub(1),
        };
        let mut now = self.heard(0);
        if self.plan != self.to {
            self.along += 1000.0 / (MOVE_MS * self.rate);
            let share = self.along * self.along * (3.0 - 2.0 * self.along);
            let new = self.heard(1);
            for (now, new) in now.iter_mut().flatten().zip(new.iter().flatten()) {
                *now += (new - *now) * share.min(1.0);
            }
            if self.along >= 1.0 {
                self.plan = self.to;
                self.taps[0] = self.taps[1];
            }
        }
        let (gain, last) = self.wall;
        std::array::from_fn(|ear| {
            let mut sum = 0.0;
            for k in (0..ORDERS).rev() {
                let lost = &mut self.lost[ear][k];
                let mut x = now[ear][k] + sum;
                if k == 1 {
                    x = self.spread[ear].iter_mut().fold(x, |x, one| one.next(x));
                }
                *lost = gain * x + last * *lost;
                sum = *lost;
            }
            self.scatter[ear].next(sum)
        })
    }

    // What each ear hears by one list of taps, by how many walls.
    #[inline]
    fn heard(&self, which: usize) -> [[f32; ORDERS]; 2] {
        let mut out = [[0.0; ORDERS]; 2];
        for (cross, list) in self.taps[which].lists().into_iter().enumerate() {
            for tap in list {
                if tap.at >= self.fresh {
                    continue;
                }
                let x = self.line[self.at.wrapping_sub(tap.at) & self.mask];
                let k = tap.walls - 1;
                out[0][k] += x[cross] * tap.gain;
                out[1][k] += x[1 - cross] * tap.gain;
            }
        }
        out
    }
}

fn samples(ms: f32, rate: f32) -> usize {
    (ms * 0.001 * rate).round().max(1.0) as usize
}

// One wall as a filter: what it gives back of the middle and of the
// top.
fn wall(low: f32, high: f32, rate: f32) -> (f32, f32) {
    let least = (high / low).powi(2);
    if least >= 0.999 {
        return (low, 0.0);
    }
    let turn = (2.0 * PI * HIGH_HZ / rate).min(PI);
    let half = 1.0 - least * turn.cos();
    let last = (half - (half * half - (1.0 - least).powi(2)).max(0.0).sqrt()) / (1.0 - least);
    (low * (1.0 - last), last)
}

#[cfg(test)]
mod tests {
    use super::*;

    const RATE: f32 = 48_000.0;

    #[test]
    fn in_a_plain_box_every_reflection_is_where_arithmetic_puts_it() {
        let plan = Plan::of(Shape::Box, 1.0, 0.6);
        let taps = Taps::of(&plan, RATE);
        let ([sx, sy], [ex, ey]) = (plan.from, [plan.to[0] - EAR, plan.to[1]]);
        let straight = (sx - plan.to[0]).hypot(sy - ey);
        let (wide, long) = (14.0, 18.0);
        let mut want = Vec::new();
        for m in -3..=3i32 {
            for n in -3..=3i32 {
                for h in -2..=2i32 {
                    let walls = (m.abs() + n.abs() + h.abs()) as usize;
                    if walls == 0 || walls > ORDERS {
                        continue;
                    }
                    // A copy of the box for every time it is turned over.
                    let over = |k: i32, side: f32, at: f32| match k.rem_euclid(2) {
                        0 => k as f32 * side + at,
                        _ => k as f32 * side + (side - at),
                    };
                    let x = over(m, wide, sx + wide / 2.0) - (ex + wide / 2.0);
                    let y = over(n, long, sy) - ey;
                    let z = over(h, plan.high, FROM_HIGH) - TO_HIGH;
                    let far = (x * x + y * y + z * z).sqrt();
                    want.push(((far - straight) / SOUND, walls));
                }
            }
        }
        let list = taps.lists()[0];
        assert!(list.len() > 20, "{}", list.len());
        for tap in list {
            let near = |(secs, walls): &(f32, usize)| {
                *walls == tap.walls && (secs - tap.secs).abs() < 1e-5
            };
            assert!(want.iter().any(near), "{tap:?} is nowhere");
        }
        // And each wall, the floor and the ceiling are met once alone.
        assert_eq!(list.iter().filter(|tap| tap.walls == 1).count(), 6);
    }

    #[test]
    fn in_every_shape_a_reflection_leaves_a_wall_as_it_met_it() {
        for shape in Shape::ALL {
            for distance in [0.0, 0.5, 1.0] {
                let plan = Plan::of(shape, 1.0, distance);
                let ear = [plan.to[0] - EAR, plan.to[1]];
                let mut met = 0;
                for k in 0..plan.count {
                    let image = plan.mirrored(k, plan.from);
                    let Some(hit) = plan.met(k, ear, image) else {
                        continue;
                    };
                    met += 1;
                    let ([ax, ay], [bx, by]) = plan.wall(k);
                    let long = (bx - ax).hypot(by - ay);
                    let along = |[x, y]: [f32; 2]| {
                        let (x, y) = (x - hit[0], y - hit[1]);
                        (x * (bx - ax) + y * (by - ay)) / long / x.hypot(y)
                    };
                    let turned = along(plan.from) + along(ear);
                    assert!(turned.abs() < 1e-3, "{shape:?} wall {k}: {turned}");
                }
                assert!(met >= 3, "{shape:?} at {distance}: {met} walls");
            }
        }
    }

    #[test]
    fn everyone_is_inside_at_every_size_and_distance() {
        for shape in Shape::ALL {
            for size in [0.25, 1.0, 2.0] {
                for distance in [0.0, 0.5, 1.0] {
                    let plan = Plan::of(shape, size, distance);
                    for [x, y] in [plan.from, plan.to] {
                        assert!(x.abs() < plan.half_at(y), "{shape:?} {size} {distance}");
                    }
                    assert!(plan.high > FROM_HIGH, "{shape:?} {size}");
                    assert!(plan.from[1] < plan.to[1]);
                }
            }
        }
    }

    // What each ear hears of a click on one side.
    fn clicked(shape: Shape, side: usize, secs: f32) -> [Vec<f32>; 2] {
        let mut early = Early::new(RATE);
        early.set(Some(Plan::of(shape, 1.0, 0.5)), |hz| {
            if hz < 2000.0 { 2.0 } else { 1.0 }
        });
        let mut out = [Vec::new(), Vec::new()];
        for i in 0..(secs * RATE) as usize {
            let x = if i == 0 { 1.0 } else { 0.0 };
            let [l, r] = match side {
                0 => early.next(x, 0.0),
                _ => early.next(0.0, x),
            };
            out[0].push(l);
            out[1].push(r);
        }
        out
    }

    fn power(x: &[f32]) -> f64 {
        x.iter().map(|x| (*x as f64).powi(2)).sum()
    }

    #[test]
    fn what_comes_from_the_left_comes_as_loud_and_as_soon_as_from_the_right() {
        for shape in Shape::ALL {
            let [ll, lr] = clicked(shape, 0, 0.3);
            let [rl, rr] = clicked(shape, 1, 0.3);
            for (a, b) in [(&ll, &rr), (&lr, &rl)] {
                let off = 10.0 * (power(a) / power(b)).log10();
                assert!(off.abs() < 0.05, "{shape:?}: {off} dB");
                let begins = |x: &[f32]| x.iter().position(|x| x.abs() > 1e-6);
                assert_eq!(begins(a), begins(b), "{shape:?}");
            }
            assert_ne!(ll, lr, "{shape:?} is one sound in the middle");
        }
    }

    #[test]
    fn what_comes_back_along_with_the_sound_itself_is_left_out() {
        for shape in Shape::ALL {
            for (size, distance) in [(0.25, 1.0), (0.6, 1.0), (1.0, 0.0), (1.0, 1.0), (2.0, 1.0)] {
                let mut early = Early::new(RATE);
                early.set(Some(Plan::of(shape, size, distance)), |_| 1.0);
                let mut out = Vec::new();
                for i in 0..(0.2 * RATE) as usize {
                    let x = if i == 0 { 1.0 } else { 0.0 };
                    out.push(early.next(x, x)[0]);
                }
                let (with, after) = out.split_at((0.0025 * RATE) as usize);
                assert_eq!(power(with), 0.0, "{shape:?} {size} {distance}");
                assert!(power(after) > 0.02, "{shape:?} {size} {distance}");
            }
        }
    }

    // A voice is the same on both sides, and walls that gave it back so
    // were heard as more of the voice and not as a room.
    #[test]
    fn a_sound_in_the_middle_comes_back_unlike_on_the_two_sides() {
        for shape in Shape::ALL {
            for size in [0.4, 1.0, 1.8] {
                let mut early = Early::new(RATE);
                early.set(Some(Plan::of(shape, size, 1.0)), |_| 1.5);
                let (mut both, mut left, mut right) = (0.0f64, 0.0f64, 0.0f64);
                for i in 0..(0.3 * RATE) as usize {
                    let x = if i == 0 { 1.0 } else { 0.0 };
                    let [l, r] = early.next(x, x).map(|x| x as f64);
                    both += l * r;
                    left += l * l;
                    right += r * r;
                }
                let alike = both / (left * right).sqrt();
                assert!(alike.abs() < 0.3, "{shape:?} {size}: alike by {alike}");
                let off = 10.0 * (left / right).log10();
                assert!(off.abs() < 0.05, "{shape:?} {size}: {off} dB");
            }
        }
    }

    #[test]
    fn each_shape_sounds_like_no_other() {
        // The sound by the millisecond, each against each, once the
        // floor has been heard: they all have one.
        let heard = Shape::ALL.map(|shape| {
            let [l, _] = clicked(shape, 0, 0.12);
            let steps: Vec<f32> = l
                .chunks(48)
                .skip(4)
                .map(|ms| ms.iter().map(|x| x * x).sum::<f32>())
                .collect();
            steps
        });
        let dot = |a: &[f32], b: &[f32]| a.iter().zip(b).map(|(a, b)| a * b).sum::<f32>();
        for a in 0..heard.len() {
            for b in 0..a {
                let (x, y) = (&heard[a], &heard[b]);
                let alike = dot(x, y) / (dot(x, x) * dot(y, y)).sqrt();
                assert!(
                    alike < 0.8,
                    "{:?} and {:?}: {alike}",
                    Shape::ALL[a],
                    Shape::ALL[b]
                );
            }
        }
    }

    #[test]
    fn a_wall_takes_what_the_decay_says_of_the_middle_and_the_top() {
        for (low, high) in [(0.9, 0.5), (0.7, 0.65), (0.8, 0.8), (0.5, 0.9)] {
            for rate in [22_050.0, 48_000.0, 192_000.0] {
                let (gain, last) = wall(low, high, rate);
                assert!((0.0..1.0).contains(&last));
                let at = |hz: f32| {
                    let turn = 2.0 * PI * hz / rate;
                    gain / (1.0 - 2.0 * last * turn.cos() + last * last).sqrt()
                };
                assert!((at(0.0) - low).abs() < 1e-3, "{low} {high} {rate}");
                let top = low.min(high);
                assert!(
                    (at(HIGH_HZ) - top).abs() < 0.01,
                    "{low} {high} {rate}: {}",
                    at(HIGH_HZ)
                );
            }
        }
    }

    #[test]
    fn a_moved_wall_does_not_click_and_ends_where_it_was_sent() {
        let time = |_: f32| 2.0;
        let tone = |i: usize| (i as f32 * 2.0 * PI * 200.0 / RATE).sin() * 0.5;
        let worst = |moves: bool| {
            let mut early = Early::new(RATE);
            early.set(Some(Plan::of(Shape::Box, 1.0, 0.5)), time);
            let (mut before, mut worst) = ([0.0f32; 2], 0.0f32);
            for i in 0..48_000 {
                if moves && i > 20_000 && i < 30_000 && i % 64 == 0 {
                    let along = (i - 20_000) as f32 / 10_000.0;
                    early.set(
                        Some(Plan::of(Shape::Fan, 1.0 + along, 0.5 + 0.5 * along)),
                        time,
                    );
                }
                let out = early.next(tone(i), tone(i));
                if i > 15_000 {
                    worst = worst.max((out[0] - before[0]).abs());
                }
                before = out;
            }
            (worst, early)
        };
        let (still, _) = worst(false);
        let (moved, early) = worst(true);
        assert!(moved < 2.5 * still, "{moved} against {still}");
        assert_eq!(early.plan, early.asked);
    }
}
