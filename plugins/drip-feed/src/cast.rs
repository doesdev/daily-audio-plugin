//! A drop made of a sound someone brought in, in place of water. Rung,
//! it is a body with every mode found in the sound (`kit_dsp::Body`),
//! struck once on the key. Sliced, it is a piece of the sound itself,
//! read at the key's pitch, from later in it the bigger the drop.

use kit_dsp::Mode;
use kit_sound::{RATE, Sound};
use std::f64::consts::{FRAC_1_SQRT_2, TAU};

const MODES: usize = kit_dsp::BODY_MODES;
// Modes are turned this many at a time.
const WIDE: usize = 8;
const SETS: usize = MODES / WIDE;
/// How many samples a drop is worked out at a time: one drop's modes
/// stay in the processor for all of them, where sixty four drops a
/// sample at a time are out to memory and back for each. The climb is
/// moved on, and what has died away let go, between one lot and the
/// next.
pub const LOT: usize = 16;
/// The latest a slice starts, as a share of the sound.
const LATEST: f64 = 0.8;
/// Where along that the slices' loudness is read.
const PLACES: usize = 65;
/// How finely the outline is drawn, as the page has it.
const SHAPE: usize = 160;
/// How much of a slice its loudness is read from.
const READ_S: f64 = 0.02;
/// The most a slice is turned up, 24 dB: a silence is not made loud.
const LIFT: f64 = 16.0;
/// A mode under this is done, 80 dB down, as water is.
const GONE: f64 = 1e-4;
const HIGHEST_HZ: f64 = 20_000.0;
/// The longest any mode rings, which is the longest Ring there is.
const LONGEST_S: f64 = 2.0;

/// Where in a sound the slice for a drop of `size` starts, as a share
/// of the whole, where slices reach as far as `reach`: `size` is
/// against the usual drop at its Unrest. The smallest that fall are 0.4
/// of it and the biggest 1.8.
pub fn place_of(size: f64, reach: f64) -> f64 {
    reach * ((size - 0.4) / 1.4).clamp(0.0, 1.0)
}

/// How far into a sound slices are taken from, for its outline
/// (`Sound::shape`): to where it has fallen to an eighth, and never
/// its last fifth. Past that there is little left to play.
pub fn reach_of(shape: &[f32]) -> f64 {
    let last = shape.iter().rposition(|x| *x > 0.125).unwrap_or(0);
    (last as f64 / shape.len().max(1) as f64).min(LATEST)
}

// How long a mode is heard for, over how long the body rings.
fn lasts(m: &Mode) -> f64 {
    m.ring * (m.gain / GONE).ln().max(0.0) / 6.907_755
}

/// A sound made ready to drip. Built off the audio thread.
pub struct Mine {
    sound: Sound,
    // What a slice from each place is turned up by, so that one from
    // the end of a sound that falls is as loud as one from its start.
    lift: Vec<f64>,
    reach: f64,
}

impl Mine {
    pub fn of(mut sound: Sound) -> Self {
        // The last to go first, so that what is gone is at the end.
        let modes = &mut sound.body.modes;
        modes.sort_by(|a, b| lasts(b).total_cmp(&lasts(a)));
        let reach = reach_of(&sound.shape(SHAPE));
        let x = &sound.samples;
        let long = (READ_S * RATE) as usize;
        let lift = (0..PLACES)
            .map(|i| {
                let share = reach * i as f64 / (PLACES - 1) as f64;
                let run = &x[(share * x.len() as f64) as usize..];
                let run = &run[..long.min(run.len())];
                let sum: f64 = run.iter().map(|x| f64::from(*x).powi(2)).sum();
                let loud = (sum / run.len().max(1) as f64).sqrt();
                // As loud as a sine of one, which water is.
                (FRAC_1_SQRT_2 / loud.max(1e-9)).min(LIFT)
            })
            .collect();
        Self { sound, lift, reach }
    }

    // The sound's own hit, `at` samples into it.
    fn hit(&self, at: f64) -> f64 {
        let i = at as usize;
        let get = |i: usize| self.sound.body.hit.get(i).copied().unwrap_or(0.0);
        get(i) + (get(i + 1) - get(i)) * at.fract()
    }

    fn lift(&self, place: f64) -> f64 {
        let at = place / self.reach.max(1e-9) * (PLACES - 1) as f64;
        let i = (at as usize).min(PLACES - 2);
        self.lift[i] + (self.lift[i + 1] - self.lift[i]) * (at - i as f64)
    }
}

/// How each drop of a sound goes, worked out once a block.
#[derive(Clone, Copy)]
pub struct Way {
    pub rate: f64,
    pub ring_s: f64,
    /// What the ring loses in a sample and in a lot, and the rise
    /// still to come in each.
    pub ring_fall: f64,
    pub ring_lot: f64,
    pub rise_fall: f64,
    pub rise_lot: f64,
    /// The Rise as a power of e.
    pub rise: f64,
    /// How much of its own hit a rung drop lands with.
    pub hit: f64,
    pub fade_step: f64,
}

#[derive(Clone, Copy, PartialEq)]
enum Kind {
    Rung,
    Sliced,
}

/// One drop of a sound as it plays.
#[derive(Clone, Copy)]
pub struct Cast {
    pub on: bool,
    kind: Kind,
    // The modes as phasors: where each stands, and the turn it takes a
    // sample with what it loses in it.
    re: [f32; MODES],
    im: [f32; MODES],
    turn_re: [f32; MODES],
    turn_im: [f32; MODES],
    gain: [f32; MODES],
    angle: [f32; MODES],
    // How many sets are still heard, and the sample each is gone by.
    sets: usize,
    gone: [usize; SETS],
    bend: f64,
    rise: f64,
    pub ring: f64,
    pub loud: f64,
    fade: f64,
    age: usize,
    // Where in the sound a slice is, how fast it is read and how far
    // it is turned up.
    at: f64,
    pace: f64,
    lift: f64,
    // What it last gave, and how much of that was read from the sound.
    last: f64,
    read: f64,
}

impl Cast {
    pub const NONE: Self = Self {
        on: false,
        kind: Kind::Rung,
        re: [0.0; MODES],
        im: [0.0; MODES],
        turn_re: [0.0; MODES],
        turn_im: [0.0; MODES],
        gain: [0.0; MODES],
        angle: [0.0; MODES],
        sets: 0,
        gone: [0; SETS],
        bend: 1.0,
        rise: 1.0,
        ring: 1.0,
        loud: 0.0,
        fade: 0.0,
        age: 0,
        at: 0.0,
        pace: 1.0,
        lift: 1.0,
        last: 0.0,
        read: 0.0,
    };

    /// A drop at `hz` that rings as the sound does.
    pub fn rung(mine: &Mine, way: &Way, hz: f64, loud: f64) -> Self {
        let mut me = Self {
            on: true,
            loud,
            ..Self::NONE
        };
        let mut k = 0;
        for m in &mine.sound.body.modes {
            let hz = hz * m.ratio;
            // One over the top of the rate would fold back down, and
            // one over what anyone hears is work for nothing.
            if hz >= (0.45 * way.rate).min(HIGHEST_HZ) {
                continue;
            }
            let ring_s = (way.ring_s * m.ring).min(LONGEST_S);
            let fall = (-6.907_755 / (ring_s * way.rate)).exp();
            let angle = TAU * hz / way.rate;
            me.angle[k] = angle as f32;
            me.turn_re[k] = (fall * angle.cos()) as f32;
            me.turn_im[k] = (fall * angle.sin()) as f32;
            me.gain[k] = m.gain as f32;
            // Struck: each starts at the top of its turn, a sine.
            me.re[k] = 1.0;
            let gone = lasts(m) * ring_s / m.ring * way.rate;
            me.gone[k / WIDE] = me.gone[k / WIDE].max(gone as usize);
            k += 1;
        }
        me.sets = k.div_ceil(WIDE);
        me
    }

    /// A drop of `size` at `hz` that is a piece of the sound.
    pub fn sliced(mine: &Mine, way: &Way, hz: f64, size: f64, loud: f64) -> Self {
        let place = place_of(size, mine.reach);
        Self {
            on: true,
            kind: Kind::Sliced,
            at: place * mine.sound.long(),
            pace: hz / mine.sound.body.root_hz * RATE / way.rate,
            lift: mine.lift(place),
            loud,
            ..Self::NONE
        }
    }

    // Its modes, a lot or less. Every mode for one sample and then the
    // next, not one mode for all of them: each sample of a mode waits
    // for the one before, and while one waits the others are worked
    // out. Measured at two and a half times as quick.
    fn turn(&mut self, into: &mut [f32]) {
        match self.sets {
            0 => into.fill(0.0),
            1 => self.turned::<WIDE>(into),
            2 => self.turned::<{ 2 * WIDE }>(into),
            _ => self.turned::<MODES>(into),
        }
    }

    // A loop for each thing it does: the compiler does many of one
    // thing at once, and many of three one by one.
    #[inline]
    fn turned<const N: usize>(&mut self, into: &mut [f32]) {
        let first = |x: &[f32; MODES]| *x.first_chunk::<N>().expect("no more than there are");
        let (mut r, mut i) = (first(&self.re), first(&self.im));
        let (tr, ti) = (first(&self.turn_re), first(&self.turn_im));
        let g = first(&self.gain);
        for into in into {
            let was = r;
            let mut lanes = [0.0f32; WIDE];
            for (g, i) in g.as_chunks::<WIDE>().0.iter().zip(i.as_chunks::<WIDE>().0) {
                for j in 0..WIDE {
                    lanes[j] += g[j] * i[j];
                }
            }
            for j in 0..N {
                r[j] = was[j] * tr[j] - i[j] * ti[j];
            }
            for j in 0..N {
                i[j] = i[j] * tr[j] + was[j] * ti[j];
            }
            *into = lanes.iter().sum();
        }
        self.re[..N].copy_from_slice(&r);
        self.im[..N].copy_from_slice(&i);
    }

    // Moves the climb on: each turn goes round by the little more it
    // is, by its series, which costs a tenth of a sine.
    fn climb(&mut self, way: &Way, many: usize) {
        self.rise *= match many {
            LOT => way.rise_lot,
            _ => way.rise_fall.powi(many as i32),
        };
        let to = (way.rise * (1.0 - self.rise)).exp();
        let by = (to - self.bend) as f32;
        self.bend = to;
        for k in 0..self.sets * WIDE {
            let d = self.angle[k] * by;
            let d2 = d * d;
            let c = 1.0 - d2 * (0.5 - d2 * (1.0 / 24.0));
            let s = d * (1.0 - d2 * (1.0 / 6.0 - d2 * (1.0 / 120.0)));
            let (r, i) = (self.turn_re[k], self.turn_im[k]);
            self.turn_re[k] = r * c - i * s;
            self.turn_im[k] = i * c + r * s;
        }
    }

    /// Adds the next of it to `into`, a lot or less, `mine` the sound
    /// there is now.
    pub fn add(&mut self, into: &mut [f64], mine: Option<&Mine>, way: &Way) {
        let many = into.len().min(LOT);
        match (self.kind, mine) {
            (Kind::Rung, _) => {
                let mut made = [0.0f32; LOT];
                let made = &mut made[..many];
                self.turn(made);
                let loud = self.loud as f32;
                made.iter_mut().for_each(|x| *x *= loud);
                if self.fade < 1.0 {
                    for x in made.iter_mut() {
                        *x *= self.fade as f32;
                        self.fade = (self.fade + way.fade_step).min(1.0);
                    }
                }
                self.read = 0.0;
                if let Some(mine) = mine.filter(|mine| self.hits(mine, way)) {
                    for (k, x) in made.iter_mut().enumerate() {
                        self.read = self.loud * way.hit * mine.hit(self.within(way, k));
                        *x += self.read as f32;
                    }
                }
                self.last = made.last().map_or(0.0, |x| f64::from(*x));
                for (into, x) in into.iter_mut().zip(made) {
                    *into += f64::from(*x);
                }
                self.ring *= match many {
                    LOT => way.ring_lot,
                    _ => way.ring_fall.powi(many as i32),
                };
                self.age += many;
            }
            (Kind::Sliced, Some(mine)) => {
                let step = self.pace * self.bend;
                for into in into {
                    let x = f64::from(mine.sound.at(self.at, step));
                    self.read = self.loud * x * self.lift * self.fade * self.ring;
                    self.last = self.read;
                    *into += self.last;
                    self.at += step;
                    self.fade = (self.fade + way.fade_step).min(1.0);
                    self.ring *= way.ring_fall;
                }
            }
            (Kind::Sliced, None) => self.on = false,
        }
        if way.rise > 0.0 && self.rise > 1e-3 {
            self.climb(way, many);
        }
        self.on = self.on && self.lasts(mine, way);
    }

    // Whether there is any of it left.
    fn lasts(&mut self, mine: Option<&Mine>, way: &Way) -> bool {
        if self.kind == Kind::Sliced {
            return self.ring >= 1e-4 && mine.is_some_and(|m| self.at < m.sound.long());
        }
        while self.sets > 0 && self.gone[self.sets - 1] <= self.age {
            self.sets -= 1;
        }
        self.sets > 0 || mine.is_some_and(|mine| self.hits(mine, way))
    }

    // How far into the hit it is `on` samples from now, in the hit's
    // own samples.
    fn within(&self, way: &Way, on: usize) -> f64 {
        (self.age + on) as f64 * RATE / way.rate
    }

    // Whether there is still some of the hit to come.
    fn hits(&self, mine: &Mine, way: &Way) -> bool {
        way.hit > 0.0 && self.within(way, 0) < mine.sound.body.hit.len() as f64
    }

    /// The sound it was made of has gone or been changed for another.
    /// What was read from it stops here, and is given back to be let
    /// down gently. Its modes are its own, and ring on.
    pub fn parted(&mut self) -> f64 {
        if !self.on {
            return 0.0;
        }
        self.on = self.kind == Kind::Rung;
        std::mem::take(&mut self.read)
    }

    /// Stops it, for another to have its place, and gives back where
    /// it stood.
    pub fn stopped(&mut self) -> f64 {
        if !std::mem::take(&mut self.on) {
            return 0.0;
        }
        self.last
    }
}
