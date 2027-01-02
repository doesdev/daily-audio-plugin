//! Where the transients are: how strongly each part of the sound's
//! pitch is, at this sample, the start of something rather than the
//! going on of it. This is the kit's first step toward splitting a
//! sound into what strikes and what sustains (`docs/transients.md`),
//! and the part of it a limiter needs first: a signal to steer by,
//! with no delay.

use crate::TINY;

/// How many bands the sound's pitch is watched in.
pub const TRANSIENT_BANDS: usize = 20;

/// How it listens.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TransientShape {
    /// How little of a rise counts, 0 to 1.
    pub sensitivity: f32,
    /// How long a transient is taken to last at 1 kHz, in ms.
    pub length_ms: f32,
    /// How much longer one lasts lower down and shorter higher up:
    /// 0 is the same at every pitch.
    pub tilt: f32,
}

impl Default for TransientShape {
    fn default() -> Self {
        Self {
            sensitivity: 0.5,
            length_ms: 15.0,
            tilt: 0.35,
        }
    }
}

/// What it found at one sample.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Transient {
    /// How much of the sound's power, now, is in bands that are
    /// striking: 0 to 1.
    pub share: f32,
    /// The most any one band is striking: 0 to 1.
    pub most: f32,
}

// How far a band's quick reading must stand over its slow one before
// it starts to count, in decibels, at the least and the most
// sensitive. In between it is a ratio: each step of sensitivity
// asks for the same share less.
const START_DULL_DB: f64 = 24.0;
const START_KEEN_DB: f64 = 1.2;
// From there, as far again and it counts in full.
const FULL_OVER_START: f64 = 2.0;
// How many of a band's own wobbles its quick reading takes in. A
// band of noise wobbles at the pace of its width, and one wobble
// read alone stands 10 dB over the rest often enough to be taken
// for a strike. Three together, with the least rise that counts set
// where it is, gave no false strike in two minutes each of white and
// pink noise; two gave four to eight a minute
// (`docs/transients.md`).
const QUICK_WOBBLES: f64 = 3.0;
// How much longer the slow reading takes than the quick one.
const SLOW_OVER_QUICK: f64 = 8.0;
// What is this far under the whole sound is not a strike however
// far it stands over its own band: a millionth of the power.
pub(crate) const BESIDE_THE_REST: f64 = 1e-6;
// And under this nothing is: 180 dB under full.
pub(crate) const NOTHING: f64 = 1e-18;

// The ear's own scale of pitch (Glasberg and Moore, 1990): how many
// of its bands lie under a pitch, and back.
pub(crate) fn erbs(hz: f64) -> f64 {
    21.4 * (1.0 + 0.00437 * hz).log10()
}

pub(crate) fn hz_of(erbs: f64) -> f64 {
    (10f64.powf(erbs / 21.4) - 1.0) / 0.00437
}

// How wide one of the ear's bands is at a pitch, in hertz.
fn erb_width(hz: f64) -> f64 {
    24.7 * (0.00437 * hz + 1.0)
}

// The ear's bands are 30 Hz wide at the bottom, and a band that
// narrow takes 15 ms to say that anything has happened in it: too
// long to wait for a kick. So under the pitch where the ear's bands
// reach this width, the reading's are this wide and evenly spaced,
// as the mel scale's are, and a strike low down is read twice as
// soon for telling one bass note from the next no better.
const NARROWEST_HZ: f64 = 60.0;

// The pitch the ear's bands are that wide at.
fn evens_under() -> f64 {
    (NARROWEST_HZ / 24.7 - 1.0) / 0.00437
}

// The reading's own scale: the ear's, but even at the bottom.
pub(crate) fn steps(hz: f64) -> f64 {
    let turn = evens_under();
    if hz <= turn {
        hz / NARROWEST_HZ
    } else {
        turn / NARROWEST_HZ + erbs(hz) - erbs(turn)
    }
}

pub(crate) fn hz_at(steps: f64) -> f64 {
    let turn = evens_under();
    if steps <= turn / NARROWEST_HZ {
        steps * NARROWEST_HZ
    } else {
        hz_of(steps - turn / NARROWEST_HZ + erbs(turn))
    }
}

// How wide one step of that scale is at a pitch, in hertz.
fn step_width(hz: f64) -> f64 {
    erb_width(hz).max(NARROWEST_HZ)
}

const LOWEST_HZ: f64 = 40.0;
const HIGHEST_HZ: f64 = 16_000.0;

const N: usize = TRANSIENT_BANDS;

// Each band is two state variable filters in a row, as `Svf` is, on
// each side.
// What the bands hold is kept in rows, one number a band, so the
// sums of a sample run several bands abreast.
#[derive(Debug, Clone)]
pub struct Transients {
    rate: f32,
    hz: [f64; N],
    // The filters' three numbers, their damping, and what brings
    // each one's power back to the level of the sound.
    a1: [f64; N],
    a2: [f64; N],
    a3: [f64; N],
    k: [f64; N],
    even: [f64; N],
    // What each band's first filter holds, by side, and its second.
    ic1: [[f64; N]; 2],
    ic2: [[f64; N]; 2],
    ic3: [[f64; N]; 2],
    ic4: [[f64; N]; 2],
    // How much of the gap each reading closes in a sample.
    quick: [f64; N],
    slow: [f64; N],
    // And of the gap downward the slow reading closes, which is the
    // same unless it is told to forget sooner.
    slow_down: [f64; N],
    // The bands' power, read quickly and slowly.
    now: [f64; N],
    was: [f64; N],
    // How much a strike's reading falls each sample.
    fall: [f32; N],
    strength: [f32; N],
    // Each band's power as it was last heard, and how much of the
    // band is the strike and not what was already there.
    heard: [f64; N],
    part: [f32; N],
    // How open each band is to being a strike at all: its strength,
    // or a striking neighbour's, held near full for most of its
    // length.
    open: [f32; N],
    // What was in each band before it began to strike.
    bed: [f64; N],
    // The whole sound's power at the last sample.
    whole: f64,
    // The ratio a band must pass to start counting, that in
    // decibels, and how many more until it counts in full.
    start: f64,
    start_db: f64,
    over_db: f64,
    // Whether the processor does four doubles at once, asked once.
    abreast: bool,
}

impl Transients {
    pub fn new(rate: f32) -> Self {
        let rate64 = rate as f64;
        // Under 40 kHz the top band comes down to stay a band.
        let top = HIGHEST_HZ.min(rate64 * 0.4);
        let (from, to) = (steps(LOWEST_HZ), steps(top));
        let step = (to - from) / (N - 1) as f64;
        let mut made = Self {
            rate,
            hz: [0.0; N],
            a1: [0.0; N],
            a2: [0.0; N],
            a3: [0.0; N],
            k: [0.0; N],
            even: [0.0; N],
            ic1: [[0.0; N]; 2],
            ic2: [[0.0; N]; 2],
            ic3: [[0.0; N]; 2],
            ic4: [[0.0; N]; 2],
            quick: [0.0; N],
            slow: [0.0; N],
            slow_down: [0.0; N],
            now: [0.0; N],
            was: [0.0; N],
            fall: [0.0; N],
            strength: [0.0; N],
            heard: [0.0; N],
            part: [0.0; N],
            open: [0.0; N],
            bed: [0.0; N],
            whole: 0.0,
            start: 1.0,
            start_db: 0.0,
            over_db: 1.0,
            #[cfg(target_arch = "x86_64")]
            abreast: std::arch::is_x86_feature_detected!("avx2"),
            #[cfg(not(target_arch = "x86_64"))]
            abreast: false,
        };
        for b in 0..N {
            let hz = hz_at(from + step * b as f64);
            // As wide as the step to the next, so neighbours meet
            // half way down.
            let wide = step_width(hz) * step;
            let g = (std::f64::consts::PI * hz / rate64).tan();
            // Two filters in a row are narrower than one: each is
            // made wider by as much, so the pair is as wide as asked.
            let k = wide / hz / 0.6436;
            let a1 = 1.0 / (1.0 + g * (g + k));
            let quick = QUICK_WOBBLES / (2.0 * wide);
            made.hz[b] = hz;
            made.a1[b] = a1;
            made.a2[b] = g * a1;
            made.a3[b] = g * g * a1;
            made.k[b] = k;
            // The filter is loudest by 1/k at its centre.
            made.even[b] = k * k;
            made.quick[b] = 1.0 - (-1.0 / (quick * rate64)).exp();
            made.slow[b] = 1.0 - (-1.0 / (SLOW_OVER_QUICK * quick * rate64)).exp();
            made.slow_down[b] = made.slow[b];
        }
        made.set(&TransientShape::default());
        made
    }

    /// It answers at the sample it is given: no delay to tell a host.
    pub const fn latency(&self) -> usize {
        0
    }

    pub fn reset(&mut self) {
        self.ic1 = [[0.0; N]; 2];
        self.ic2 = [[0.0; N]; 2];
        self.ic3 = [[0.0; N]; 2];
        self.ic4 = [[0.0; N]; 2];
        self.now = [0.0; N];
        self.was = [0.0; N];
        self.strength = [0.0; N];
        self.heard = [0.0; N];
        self.part = [0.0; N];
        self.open = [0.0; N];
        self.bed = [0.0; N];
        self.whole = 0.0;
    }

    pub fn set(&mut self, shape: &TransientShape) {
        let keen = shape.sensitivity.clamp(0.0, 1.0) as f64;
        self.start_db = START_DULL_DB * (START_KEEN_DB / START_DULL_DB).powf(keen);
        self.over_db = self.start_db * (FULL_OVER_START - 1.0);
        self.start = 10f64.powf(self.start_db / 10.0);
        let length = shape.length_ms.clamp(0.1, 1000.0) as f64 * 0.001;
        let tilt = shape.tilt.clamp(0.0, 1.0) as f64;
        for b in 0..N {
            let lasts = length * (1000.0 / self.hz[b]).powf(tilt);
            self.fall[b] = (1.0 / (lasts * self.rate as f64)) as f32;
        }
    }

    /// Has the slow reading fall `times` as fast as it rises: 1 as
    /// it comes, and no more than its quick reading's pace. As it
    /// comes, a band that was loud is deaf to a strike for a while
    /// after it falls quiet, as the ear is, and a wobble in steady
    /// noise is not taken for a strike. A reading of what is left
    /// when the notes are taken out of a sound wants neither: there
    /// a band falls 60 dB as a note is learned, and a strike in it a
    /// moment later is a strike.
    pub fn forgets(&mut self, times: f32) {
        for b in 0..N {
            self.slow_down[b] = (self.slow[b] * times.max(1.0) as f64).min(self.quick[b]);
        }
    }

    /// The pitch band `index` is centred on, in hertz.
    pub fn centre(&self, index: usize) -> f32 {
        self.hz[index] as f32
    }

    /// How strongly band `index` was striking at the last sample.
    pub fn band(&self, index: usize) -> f32 {
        self.strength[index]
    }

    /// The power in band `index` at the last sample, by its quick
    /// reading.
    pub fn power(&self, index: usize) -> f64 {
        self.heard[index]
    }

    /// How much of band `index` is the strike: the share of the
    /// band's power that stands over what was there before it began,
    /// for as long as the band is striking. A strike alone in its
    /// band is all of it; one with twice the power of a note already
    /// sounding there is two thirds.
    pub fn part(&self, index: usize) -> f32 {
        self.part[index]
    }

    // One sample's work. Every band's sums are the same sums, so
    // they are laid in rows for the processor to do several abreast,
    // and what is added across the bands is added in four running
    // totals, in an order that is the same however many it does at
    // once. This one body is built twice, below.
    #[inline(always)]
    fn step(&mut self, left: f32, right: f32) -> Transient {
        // Each band's power on both sides together, so a strike on
        // one side reads as it would in the middle. For a steady
        // tone the band output squared, less the low times the
        // high, is the tone's power with no ripple: the three
        // outputs are a quarter turn apart.
        let mut power = [0.0f64; N];
        for (side, x) in [left as f64, right as f64].into_iter().enumerate() {
            let (ic1, ic2) = (&mut self.ic1[side], &mut self.ic2[side]);
            let (ic3, ic4) = (&mut self.ic3[side], &mut self.ic4[side]);
            for b in 0..N {
                let v3 = x - ic2[b];
                let v1 = self.a1[b] * ic1[b] + self.a2[b] * v3;
                let v2 = ic2[b] + self.a2[b] * ic1[b] + self.a3[b] * v3;
                // The least bit added keeps silence from shrinking
                // these for ever, which is slow on some processors.
                ic1[b] = 2.0 * v1 - ic1[b] + TINY as f64;
                ic2[b] = 2.0 * v2 - ic2[b] + TINY as f64;
                // The band of the first, at the level of the sound,
                // through the second.
                let x = v1 * self.k[b];
                let v3 = x - ic4[b];
                let v1 = self.a1[b] * ic3[b] + self.a2[b] * v3;
                let v2 = ic4[b] + self.a2[b] * ic3[b] + self.a3[b] * v3;
                ic3[b] = 2.0 * v1 - ic3[b] + TINY as f64;
                ic4[b] = 2.0 * v2 - ic4[b] + TINY as f64;
                let high = x - self.k[b] * v1 - v2;
                power[b] += v1 * v1 - v2 * high;
            }
        }
        // What cannot be heard beside the rest, by the last sample's
        // whole: a sample late, and it moves far slower than that.
        let floor = self.whole * BESIDE_THE_REST + NOTHING;
        let mut heard = [0.0f64; N];
        // The slow readings with nothing either side of them, so
        // every band has two neighbours.
        let mut slow = [0.0f64; N + 2];
        // And how much each band has lost of late: what its slow
        // reading still holds that its quick one no longer does.
        let mut lost = [0.0f64; N + 2];
        for b in 0..N {
            self.now[b] += self.quick[b] * (power[b] * self.even[b] - self.now[b]);
            // The slow reading follows the quick one, not the sound:
            // at a strike it has not begun to move when the quick
            // one has, so a strike from nothing reads in full.
            // And it may be told to fall faster than it rises.
            let toward = self.now[b] - self.was[b];
            let pace = if toward < 0.0 {
                self.slow_down[b]
            } else {
                self.slow[b]
            };
            self.was[b] += pace * toward;
            heard[b] = self.now[b].max(0.0);
            slow[b + 1] = self.was[b].max(0.0);
            // Unless it was itself a strike that the band has lost:
            // a click reaches the high bands first and leaves them
            // first, and the bands under it are not catching a note
            // that slid down to them.
            lost[b + 1] = (self.was[b] - self.now[b]).max(0.0) * (1.0 - self.strength[b] as f64);
        }
        // What each band is held against: what it held a moment
        // ago, and what its neighbours have lost since. A note that
        // slides from one band into the next is the same note going
        // on, not a new one starting: the band it arrives in gains
        // what the band it left has lost. A strike beside a steady
        // note is still a strike, since the note has lost nothing,
        // and so is a strike beside a strike.
        let mut held = [0.0f64; N];
        let mut any = false;
        for b in 0..N {
            held[b] = slow[b + 1] + lost[b] + lost[b + 2] + floor;
            self.strength[b] = (self.strength[b] - self.fall[b]).max(0.0);
            any |= heard[b] + floor > held[b] * self.start;
        }
        // Most samples nothing stands over what was, and no
        // logarithm is taken.
        if any {
            for b in 0..N {
                let now = heard[b] + floor;
                if now > held[b] * self.start {
                    let over = 10.0 * (now / held[b]).log10() - self.start_db;
                    let raw = (over / self.over_db).min(1.0) as f32;
                    self.strength[b] = self.strength[b].max(raw);
                }
            }
        }
        self.heard = heard;
        let (mut whole, mut striking, mut most) = ([0.0f64; 4], [0.0f64; 4], [0.0f32; 4]);
        for b in (0..N).step_by(4) {
            for lane in 0..4 {
                let strength = self.strength[b + lane];
                whole[lane] += heard[b + lane];
                striking[lane] += heard[b + lane] * strength as f64;
                most[lane] = most[lane].max(strength);
            }
        }
        let most = most[0].max(most[1]).max(most[2].max(most[3]));
        if most > 0.0 {
            for b in 0..N {
                // A note that slides into a band from a neighbour that
                // is striking is still that strike: the band is as much
                // a strike as the neighbour that holds more.
                let mut strength = self.strength[b];
                if b > 0 && slow[b] > slow[b + 1] {
                    strength = strength.max(self.strength[b - 1]);
                }
                if b + 1 < N && slow[b + 2] > slow[b + 1] {
                    strength = strength.max(self.strength[b + 1]);
                }
                // What was there before a strike is still there under
                // it, so only what stands over that is the strike's. The
                // slow reading cannot say what was there, since it rises
                // with the strike: what it read as the strike began is
                // kept, and let down but not up, until the strike ends.
                if strength > 0.0 {
                    self.bed[b] = self.bed[b].min(held[b]);
                    let over = (1.0 - self.bed[b] / (heard[b] + floor)).max(0.0) as f32;
                    // A strike that dies away into what was there takes
                    // its share down with it, so the strength has only
                    // to say when one that does not die away is over:
                    // it stays near full for most of its length and
                    // then goes quickly.
                    self.open[b] = 1.0 - (1.0 - strength) * (1.0 - strength);
                    self.part[b] = self.open[b] * over;
                } else {
                    self.bed[b] = held[b];
                    self.open[b] = 0.0;
                    self.part[b] = 0.0;
                }
            }
        } else {
            // Nothing is striking, as at most samples: what is in
            // each band is what was there.
            self.bed = held;
            self.open = [0.0; N];
            self.part = [0.0; N];
        }
        let whole = (whole[0] + whole[1]) + (whole[2] + whole[3]);
        let striking = (striking[0] + striking[1]) + (striking[2] + striking[3]);
        self.whole = whole;
        Transient {
            share: (striking / (whole + NOTHING)) as f32,
            most,
        }
    }

    // The same sums for a processor that does four doubles at once.
    // Nothing is fused or reordered, so the numbers are the same to
    // the last bit; a test holds the two together.
    #[cfg(target_arch = "x86_64")]
    #[target_feature(enable = "avx2")]
    fn step_abreast(&mut self, left: f32, right: f32) -> Transient {
        self.step(left, right)
    }

    /// How open band `index` is to being a strike at all, whatever
    /// share of it the strike is: its strength, or that of a
    /// striking neighbour its note slid in from, held near full for
    /// most of a strike's length.
    pub fn open(&self, index: usize) -> f32 {
        self.open[index]
    }

    /// How long band `index`'s quick reading takes to follow the
    /// sound, in seconds.
    pub fn follows_in(&self, index: usize) -> f32 {
        (-1.0 / ((1.0 - self.quick[index]).ln() * self.rate as f64)) as f32
    }

    /// One sample of both sides in, what is striking out.
    #[inline]
    pub fn next(&mut self, left: f32, right: f32) -> Transient {
        #[cfg(target_arch = "x86_64")]
        if self.abreast {
            // SAFETY: `abreast` is only true when the processor
            // said, as this was made, that it has these instructions.
            return unsafe { self.step_abreast(left, right) };
        }
        self.step(left, right)
    }
}

// The sums above are laid out by fours.
const _: () = assert!(N.is_multiple_of(4));

// The sounds the tests are made of, each the same every time: for
// this reading's tests and for the split's.
#[cfg(test)]
pub(crate) mod made {
    use std::f64::consts::PI;

    pub const RATE: f32 = 48_000.0;

    // A source of the same noise every time.
    pub struct Noise(pub u64);
    impl Noise {
        pub fn next(&mut self) -> f32 {
            self.0 = self
                .0
                .wrapping_mul(6_364_136_223_846_793_005)
                .wrapping_add(1_442_695_040_888_963_407);
            ((self.0 >> 40) as f32 / (1u64 << 23) as f32) - 1.0
        }
    }

    pub fn sine(hz: f64, level: f64, n: usize) -> Vec<f32> {
        (0..n)
            .map(|i| (level * (2.0 * PI * hz * i as f64 / RATE as f64).sin()) as f32)
            .collect()
    }

    // Played sound, where there is some: the drums of a recording
    // and the rest of it, from the directory `PLAYED` names.
    pub fn played() -> Option<(Vec<f32>, Vec<f32>)> {
        let dir = std::env::var("PLAYED").ok()?;
        let read = |name: &str| -> Option<Vec<f32>> {
            let bytes = std::fs::read(std::path::Path::new(&dir).join(name)).ok()?;
            Some(
                bytes
                    .as_chunks::<4>()
                    .0
                    .iter()
                    .map(|b| f32::from_le_bytes(*b))
                    .collect(),
            )
        };
        let (drums, rest) = (read("drums.f32")?, read("rest.f32")?);
        let n = drums.len().min(rest.len());
        Some((drums[..n].to_vec(), rest[..n].to_vec()))
    }

    // One more file beside the two, where a recording has it: where
    // the hits are (`hits.f32`), when the drums' part of the mix is
    // not a sound hits can be picked out of, or a key that is not the
    // drums' part itself (`key.f32`), as a tap taken before the mix
    // was finished is not.
    pub fn played_too(name: &str) -> Option<Vec<f32>> {
        let dir = std::env::var("PLAYED").ok()?;
        let bytes = std::fs::read(std::path::Path::new(&dir).join(name)).ok()?;
        Some(
            bytes
                .as_chunks::<4>()
                .0
                .iter()
                .map(|b| f32::from_le_bytes(*b))
                .collect(),
        )
    }

    // Two things as they are in a mix that has been pushed: turned
    // up by `db` and held under full scale by a limiter that gives
    // way at once and lets go over 50 ms. A limiter is one gain on
    // the whole mix, so each thing by that gain is still its share
    // of the mix, and can be followed through whatever comes after.
    // Clipping cannot be shared out this way.
    pub fn pushed(first: &[f32], second: &[f32], db: f64) -> (Vec<f32>, Vec<f32>) {
        let drive = 10f64.powf(db / 20.0);
        let lets_go = (-1.0 / (0.05 * RATE as f64)).exp();
        let mut over = 1.0f64;
        first
            .iter()
            .zip(second)
            .map(|(a, b)| {
                let (a, b) = (drive * *a as f64, drive * *b as f64);
                over = (1.0 + (over - 1.0) * lets_go).max((a + b).abs());
                ((a / over) as f32, (b / over) as f32)
            })
            .unzip()
    }

    // The middle of some numbers.
    pub fn middle(of: &mut [f64]) -> f64 {
        of.sort_by(f64::total_cmp);
        if of.is_empty() {
            f64::NAN
        } else {
            of[of.len() / 2]
        }
    }

    // Where the hits in a sound of drums alone start: where 5 ms of
    // it is 9 dB over the 20 ms before, and loud enough to count.
    pub fn onsets(drums: &[f32]) -> Vec<usize> {
        let power = |from: usize, to: usize| -> f64 {
            drums[from..to]
                .iter()
                .map(|x| (*x as f64).powi(2))
                .sum::<f64>()
                / (to - from) as f64
        };
        let whole = power(0, drums.len());
        let (mut found, mut at) = (Vec::new(), 960);
        while at + 240 < drums.len() {
            let (now, before) = (power(at, at + 240), power(at - 960, at));
            if now > 8.0 * before && now > 0.1 * whole {
                found.push(at);
                at += 2_400;
            } else {
                at += 48;
            }
        }
        found
    }

    // A hit: a burst of noise through a pitch, dying away. `hz` is
    // where it is brightest and `ms` how long it takes to fall to a
    // third.
    pub fn hit(seed: u64, hz: f64, ms: f64, level: f64, n: usize) -> Vec<f32> {
        let mut noise = Noise(seed);
        let (mut ic1, mut ic2) = (0.0f64, 0.0f64);
        let g = (PI * hz / RATE as f64).tan();
        // A wide band pass: an octave and a half.
        let k = 1.0;
        let a1 = 1.0 / (1.0 + g * (g + k));
        (0..n)
            .map(|i| {
                let v3 = noise.next() as f64 - ic2;
                let v1 = a1 * ic1 + g * a1 * v3;
                let v2 = ic2 + g * a1 * ic1 + g * g * a1 * v3;
                ic1 = 2.0 * v1 - ic1;
                ic2 = 2.0 * v2 - ic2;
                let fade = (-(i as f64) / (ms * 0.001 * RATE as f64)).exp();
                (level * v1 * fade) as f32
            })
            .collect()
    }

    // A kick: a tone falling from 160 Hz to 50 as it dies away.
    pub fn kick(level: f64, n: usize) -> Vec<f32> {
        let mut at = 0.0f64;
        (0..n)
            .map(|i| {
                let t = i as f64 / RATE as f64;
                at += 2.0 * PI * (50.0 + 110.0 * (-t / 0.02).exp()) / RATE as f64;
                (level * at.sin() * (-t / 0.06).exp()) as f32
            })
            .collect()
    }

    pub fn mixed(parts: &[(&[f32], usize)], n: usize) -> Vec<f32> {
        let mut out = vec![0.0f32; n];
        for (part, at) in parts {
            for (i, x) in part.iter().enumerate() {
                if at + i < n {
                    out[at + i] += x;
                }
            }
        }
        out
    }

    // A sound of nothing but `hit`, starting at `at`.
    pub fn lone(hit: &[f32], at: usize, n: usize) -> Vec<f32> {
        (0..n)
            .map(|i| {
                if i >= at && i < at + hit.len() {
                    hit[i - at]
                } else {
                    0.0
                }
            })
            .collect()
    }

    // A chord with kicks, snares and hats dropped on it: the chord,
    // the hits, and where each hit starts.
    pub fn chord_and_hits() -> (Vec<f32>, Vec<f32>, Vec<usize>) {
        let n = 4 * RATE as usize;
        let chord: Vec<f32> = (0..n)
            .map(|i| {
                let t = i as f64 / RATE as f64;
                [220.0, 277.18, 329.63, 880.0]
                    .iter()
                    .map(|hz| 0.08 * (2.0 * PI * hz * t).sin())
                    .sum::<f64>() as f32
            })
            .collect();
        let kinds = [
            kick(0.9, 12_000),
            hit(22, 1800.0, 40.0, 0.5, 9_000),
            hit(23, 8000.0, 15.0, 0.25, 4_000),
        ];
        let places: Vec<(&[f32], usize)> = (0..14)
            .map(|k| (kinds[k % 3].as_slice(), 14_000 + k * 12_345))
            .filter(|(_, at)| at + 12_000 < n)
            .collect();
        let starts = places.iter().map(|(_, at)| *at).collect();
        (chord, mixed(&places, n), starts)
    }
}

#[cfg(test)]
mod tests {
    use super::made::*;
    use super::*;
    use std::f64::consts::PI;

    // What it finds, sample by sample, in a sound on both sides.
    fn read(sound: &[f32], shape: &TransientShape) -> Vec<Transient> {
        let mut made = Transients::new(RATE);
        made.set(shape);
        sound.iter().map(|x| made.next(*x, *x)).collect()
    }

    // Where a reading first rises past a half, each time it does,
    // no sooner than 30 ms after the last.
    fn onsets(found: &[Transient]) -> Vec<usize> {
        let gap = (0.03 * RATE) as usize;
        let mut out: Vec<usize> = Vec::new();
        let mut was = false;
        for (i, t) in found.iter().enumerate() {
            let is = t.most > 0.5;
            if is && !was && out.last().is_none_or(|last| i - last > gap) {
                out.push(i);
            }
            was = is;
        }
        out
    }

    #[test]
    fn its_bands_run_low_to_high_as_the_ears_do_and_never_under_a_hundred_hertz_apart() {
        let made = Transients::new(RATE);
        let centres: Vec<f32> = (0..TRANSIENT_BANDS).map(|b| made.centre(b)).collect();
        assert!((centres[0] - 40.0).abs() < 1.0, "{centres:?}");
        assert!((centres[TRANSIENT_BANDS - 1] - 16_000.0).abs() < 50.0);
        // As the ear's own bands are, steps in hertz grow with
        // pitch; but at the bottom, where the ear's are too narrow
        // to be read quickly, they are even.
        let steps: Vec<f32> = centres.windows(2).map(|p| p[1] - p[0]).collect();
        for pair in steps.windows(2) {
            assert!(pair[1] >= pair[0] - 0.01, "{steps:?}");
        }
        assert!(steps[0] >= 100.0, "{steps:?}");
        assert!(steps[18] > 20.0 * steps[0], "{steps:?}");
        assert_eq!(made.latency(), 0);
    }

    #[test]
    fn a_steady_tone_at_any_pitch_and_level_is_not_a_transient() {
        for hz in [50.0, 110.0, 440.0, 1000.0, 3300.0, 10_000.0] {
            for level in [0.01, 0.1, 1.0] {
                let found = read(&sine(hz, level, 24_000), &TransientShape::default());
                // Its start is one. A fifth of a second on, it is not.
                let after = &found[9_600..];
                let most = after.iter().fold(0.0f32, |m, t| m.max(t.most));
                assert_eq!(most, 0.0, "{hz} Hz at {level}");
            }
        }
    }

    #[test]
    fn a_click_on_a_steady_tone_is_found_within_a_millisecond() {
        let mut late = Vec::new();
        for (bed_hz, at) in [(110.0, 20_000usize), (440.0, 20_123), (2000.0, 20_777)] {
            let bed = sine(bed_hz, 0.25, 30_000);
            let click = hit(3, 6000.0, 2.0, 0.6, 2_000);
            let sound = mixed(&[(&bed, 0), (&click, at)], 30_000);
            let found = read(&sound, &TransientShape::default());
            // Nothing is found before it is there.
            assert!(found[12_000..at].iter().all(|t| t.most == 0.0));
            let first = found[at..]
                .iter()
                .position(|t| t.most > 0.5)
                .expect("the click is found");
            late.push(first as f64 * 1000.0 / RATE as f64);
        }
        let mean = late.iter().sum::<f64>() / late.len() as f64;
        let worst = late.iter().fold(0.0f64, |m, x| m.max(*x));
        assert!(mean <= 1.0, "found {late:?} ms late");
        assert!(worst <= 3.0, "found {late:?} ms late");
    }

    #[test]
    fn the_same_sound_forty_decibels_down_reads_the_same() {
        let bed = sine(220.0, 0.3, 48_000);
        let snare = hit(11, 1800.0, 30.0, 0.8, 9_000);
        let sound = mixed(&[(&bed, 0), (&snare, 12_000), (&snare, 30_000)], 48_000);
        let quiet: Vec<f32> = sound.iter().map(|x| x * 0.01).collect();
        let (loud, soft) = (
            read(&sound, &TransientShape::default()),
            read(&quiet, &TransientShape::default()),
        );
        for (i, (a, b)) in loud.iter().zip(&soft).enumerate().skip(4_800) {
            assert!((a.most - b.most).abs() < 0.01, "sample {i}: {a:?}, {b:?}");
            assert!((a.share - b.share).abs() < 0.01, "sample {i}: {a:?}, {b:?}");
        }
    }

    #[test]
    fn vibrato_tremolo_a_sweep_and_two_notes_beating_are_not_transients() {
        let n = 96_000;
        let phase = |f: &dyn Fn(f64) -> f64| -> Vec<f32> {
            let mut at = 0.0f64;
            (0..n)
                .map(|i| {
                    at += 2.0 * PI * f(i as f64 / RATE as f64) / RATE as f64;
                    (0.5 * at.sin()) as f32
                })
                .collect()
        };
        // Six times a second, half a semitone either way.
        let vibrato = phase(&|t| 440.0 * 2f64.powf(0.5 / 12.0 * (2.0 * PI * 6.0 * t).sin()));
        // Six times a second, 6 dB from top to bottom.
        let tremolo: Vec<f32> = sine(440.0, 0.5, n)
            .iter()
            .enumerate()
            .map(|(i, x)| {
                let t = i as f64 / RATE as f64;
                (*x as f64 * 10f64.powf(-3.0 / 20.0 * (1.0 + (2.0 * PI * 6.0 * t).sin()))) as f32
            })
            .collect();
        // Five octaves a second, upward.
        let sweep = phase(&|t| 60.0 * 2f64.powf(5.0 * t.min(1.6)));
        // Two notes a semitone apart, beating.
        let beating: Vec<f32> = sine(440.0, 0.3, n)
            .iter()
            .zip(sine(466.16, 0.3, n))
            .map(|(a, b)| a + b)
            .collect();
        for (name, sound) in [
            ("vibrato", vibrato),
            ("tremolo", tremolo),
            ("a sweep", sweep),
            ("beating", beating),
        ] {
            let found = read(&sound, &TransientShape::default());
            let after = &found[9_600..];
            let most = after.iter().fold(0.0f32, |m, t| m.max(t.most));
            assert!(most < 0.05, "{name} reads {most}");
        }
    }

    #[test]
    fn steady_noise_is_not_a_run_of_transients() {
        let mut noise = Noise(5);
        let sound: Vec<f32> = (0..96_000).map(|_| 0.3 * noise.next()).collect();
        let found = read(&sound, &TransientShape::default());
        let after = &found[9_600..];
        let mean = after.iter().map(|t| t.share as f64).sum::<f64>() / after.len() as f64;
        assert!(mean < 0.02, "noise reads {mean} of itself as striking");
        assert!(onsets(after).len() <= 1, "{:?}", onsets(after));
    }

    // Hits of three kinds dropped at known places on a chord and
    // some hiss, `secs` long: the score, how many were found, how
    // many there were, and how many were claimed.
    fn scored(seed: u64, secs: usize, spread_db: f64) -> (f64, usize, usize, usize) {
        let n = secs * RATE as usize;
        let chord: Vec<f32> = (0..n)
            .map(|i| {
                let t = i as f64 / RATE as f64;
                [220.0, 277.18, 329.63, 880.0]
                    .iter()
                    .map(|hz| 0.08 * (2.0 * PI * hz * t).sin())
                    .sum::<f64>() as f32
            })
            .collect();
        let mut noise = Noise(9);
        let hiss: Vec<f32> = (0..n).map(|_| 0.02 * noise.next()).collect();
        let kinds = [
            kick(0.9, 12_000),
            hit(22, 1800.0, 40.0, 0.5, 9_000),
            hit(23, 8000.0, 15.0, 0.25, 4_000),
        ];
        let mut noise = Noise(seed);
        let mut at = 12_000usize;
        let mut truth = Vec::new();
        let mut quieter: Vec<Vec<f32>> = Vec::new();
        let mut placed = Vec::new();
        let mut k = 0;
        while at < n - 14_000 {
            truth.push(at);
            // Each as much as `spread_db` under its full level.
            let down = 10f64.powf(-spread_db * (noise.next() as f64 + 1.0) / 40.0) as f32;
            quieter.push(kinds[k % 3].iter().map(|x| x * down).collect());
            placed.push(at);
            k += 1;
            // Between an eighth and three eighths of a second apart.
            at += 6_000 + ((noise.next() + 1.0) * 6_000.0) as usize;
        }
        let mut parts: Vec<(&[f32], usize)> = vec![(&chord, 0), (&hiss, 0)];
        parts.extend(quieter.iter().map(|q| q.as_slice()).zip(placed));
        let sound = mixed(&parts, n);
        // The chord's own start is a strike too, and not one of the
        // hits: what is read in the first fifth of a second is left
        // out.
        let found: Vec<usize> = onsets(&read(&sound, &TransientShape::default()))
            .into_iter()
            .filter(|at| *at > 9_600)
            .collect();
        let near = (0.025 * RATE) as usize;
        let hits = truth
            .iter()
            .filter(|t| found.iter().any(|f| f.abs_diff(**t) <= near))
            .count();
        let (precision, recall) = (
            hits as f64 / found.len().max(1) as f64,
            hits as f64 / truth.len() as f64,
        );
        let f = 2.0 * precision * recall / (precision + recall).max(1e-9);
        (f, hits, truth.len(), found.len())
    }

    #[test]
    fn hits_over_a_chord_and_noise_are_found_and_little_else_is() {
        let (f, hits, truth, found) = scored(31, 4, 0.0);
        // Log filtered spectral flux, the best plain detector Böck
        // and others measured online, scores 0.803 on real music.
        assert!(f >= 0.9, "F {f}: {hits} of {truth} found, {found} claimed");
    }

    #[test]
    fn a_hat_is_found_in_its_own_bands_under_a_loud_bass_note() {
        let n = 30_000;
        let bass = sine(55.0, 0.9, n);
        let hat = hit(41, 9000.0, 10.0, 0.05, 3_000);
        let sound = mixed(&[(&bass, 0), (&hat, 20_000)], n);
        let mut made = Transients::new(RATE);
        let (mut high, mut low, mut share) = (0.0f32, 0.0f32, 0.0f32);
        for (i, x) in sound.iter().enumerate() {
            let found = made.next(*x, *x);
            if (20_000..20_480).contains(&i) {
                share = share.max(found.share);
                for b in 0..TRANSIENT_BANDS {
                    match made.centre(b) {
                        hz if hz > 5000.0 => high = high.max(made.band(b)),
                        hz if hz < 200.0 => low = low.max(made.band(b)),
                        _ => {}
                    }
                }
            }
        }
        // 25 dB under the bass, it is all of what its bands hold and
        // next to none of the whole.
        assert!(high > 0.9, "its bands read {high}");
        assert!(low < 0.05, "the bass's bands read {low}");
        assert!(share < 0.1, "of the whole it is {share}");
    }

    #[test]
    fn a_kick_over_a_bass_note_is_found_in_its_own_bands() {
        // The kick 7 dB over the note, and beside it in pitch.
        let bass = sine(55.0, 0.4, 30_000);
        let sound = mixed(&[(&bass, 0), (&kick(0.9, 9_000), 20_000)], 30_000);
        let mut made = Transients::new(RATE);
        let mut low = 0.0f32;
        for (i, x) in sound.iter().enumerate() {
            let found = made.next(*x, *x);
            if (12_000..20_000).contains(&i) {
                assert_eq!(found.most, 0.0, "sample {i}: the note alone");
            }
            if (20_000..21_440).contains(&i) {
                for b in 0..TRANSIENT_BANDS {
                    if made.centre(b) < 300.0 {
                        low = low.max(made.band(b));
                    }
                }
            }
        }
        assert!(low > 0.9, "under 300 Hz it reads {low}");
    }

    #[test]
    fn a_hit_on_one_side_reads_as_the_same_hit_in_the_middle() {
        let bed = sine(330.0, 0.2, 24_000);
        let snare = hit(51, 2000.0, 30.0, 0.7, 6_000);
        let (mut middle, mut left) = (Transients::new(RATE), Transients::new(RATE));
        let half = std::f32::consts::FRAC_1_SQRT_2;
        for i in 0..24_000 {
            let s = if (12_000..18_000).contains(&i) {
                snare[i - 12_000]
            } else {
                0.0
            };
            // The same power, placed two ways.
            let a = middle.next(bed[i] + s * half, bed[i] + s * half);
            let b = left.next(bed[i] + s, bed[i]);
            if i > 4_800 {
                assert!((a.most - b.most).abs() < 0.15, "sample {i}: {a:?}, {b:?}");
            }
        }
    }

    #[test]
    fn a_longer_length_holds_a_transient_longer() {
        let bed = sine(330.0, 0.2, 30_000);
        let click = hit(61, 4000.0, 1.0, 0.8, 1_000);
        let sound = mixed(&[(&bed, 0), (&click, 12_000)], 30_000);
        let held = |length_ms: f32| {
            let shape = TransientShape {
                length_ms,
                ..TransientShape::default()
            };
            read(&sound, &shape)[12_000..]
                .iter()
                .filter(|t| t.most > 0.5)
                .count()
        };
        let (short, long) = (held(5.0), held(40.0));
        assert!(short > 0, "it is found at all");
        assert!(long > 2 * short, "{short} samples, then {long}");
    }

    #[test]
    fn more_sensitive_it_finds_a_smaller_rise() {
        // A tone that steps up 3 dB.
        let sound: Vec<f32> = sine(440.0, 0.3, 30_000)
            .iter()
            .enumerate()
            .map(|(i, x)| if i >= 15_000 { x * 1.41 } else { *x })
            .collect();
        let most = |sensitivity: f32| {
            let shape = TransientShape {
                sensitivity,
                ..TransientShape::default()
            };
            read(&sound, &shape)[15_000..]
                .iter()
                .fold(0.0f32, |m, t| m.max(t.most))
        };
        assert_eq!(most(0.0), 0.0);
        assert!(most(1.0) > 0.5, "at its most sensitive: {}", most(1.0));
    }

    #[test]
    fn silence_reads_nothing_and_what_was_struck_dies_away() {
        let mut made = Transients::new(RATE);
        for _ in 0..4_800 {
            assert_eq!(made.next(0.0, 0.0), Transient::default());
        }
        // Next to nothing is nothing too.
        for i in 0..4_800 {
            let x = 1e-30 * (i as f32 * 0.1).sin();
            assert_eq!(made.next(x, x), Transient::default());
        }
        let snare = hit(71, 2000.0, 20.0, 0.8, 4_800);
        let found: Vec<Transient> = snare.iter().map(|x| made.next(*x, *x)).collect();
        assert!(found.iter().any(|t| t.most > 0.9));
        let mut last = Transient::default();
        for _ in 0..48_000 {
            last = made.next(0.0, 0.0);
            assert!(last.most.is_finite() && last.share.is_finite());
        }
        assert_eq!(last, Transient::default());
    }

    #[test]
    fn reset_it_is_as_new() {
        let snare = hit(81, 2000.0, 20.0, 0.8, 4_800);
        let (mut used, mut fresh) = (Transients::new(RATE), Transients::new(RATE));
        for x in &snare {
            used.next(*x, *x);
        }
        used.reset();
        for x in &snare {
            assert_eq!(used.next(*x, *x), fresh.next(*x, *x));
        }
    }

    #[test]
    fn four_bands_abreast_read_what_one_at_a_time_does_to_the_last_bit() {
        let bed = sine(220.0, 0.3, 24_000);
        let snare = hit(91, 1800.0, 30.0, 0.8, 9_000);
        let sound = mixed(&[(&bed, 0), (&snare, 6_000), (&snare, 15_000)], 24_000);
        let (mut one, mut four) = (Transients::new(RATE), Transients::new(RATE));
        one.abreast = false;
        if !four.abreast {
            // This machine has only the one way: nothing to compare.
            return;
        }
        for (i, x) in sound.iter().enumerate() {
            let (a, b) = (one.next(*x, -x * 0.5), four.next(*x, -x * 0.5));
            assert_eq!(a.share.to_bits(), b.share.to_bits(), "sample {i}");
            assert_eq!(a.most.to_bits(), b.most.to_bits(), "sample {i}");
        }
        assert_eq!(one.now, four.now);
        assert_eq!(one.was, four.was);
    }

    #[test]
    fn it_reads_the_same_at_any_rate() {
        // The same second of sound made at two rates: a click on a
        // tone, half way through.
        let found = |rate: f32| {
            let n = rate as usize;
            let mut made = Transients::new(rate);
            let mut first = None;
            for i in 0..n {
                let t = i as f64 / rate as f64;
                let bed = 0.25 * (2.0 * PI * 330.0 * t).sin();
                // A burst 1 ms long of a 5 kHz tone.
                let burst = if (0.5..0.501).contains(&t) {
                    0.6 * (2.0 * PI * 5000.0 * t).sin()
                } else {
                    0.0
                };
                let read = made.next((bed + burst) as f32, (bed + burst) as f32);
                if read.most > 0.5 && first.is_none() && t >= 0.4 {
                    first = Some(t - 0.5);
                }
            }
            first.expect("the burst is found")
        };
        for rate in [44_100.0, 48_000.0, 96_000.0, 192_000.0] {
            let late = found(rate);
            assert!((0.0..0.001).contains(&late), "at {rate}: {late} s late");
        }
    }
    // What it reads, beyond what the tests hold it to: the table in
    // `docs/transients.md`.
    // `cargo test --release -p kit-dsp what_the_transients_read -- --ignored --nocapture`
    #[test]
    #[ignore]
    fn what_the_transients_read() {
        let shape = TransientShape::default();
        let most_after = |sound: &[f32]| {
            read(sound, &shape)[9_600..]
                .iter()
                .fold(0.0f32, |m, t| m.max(t.most))
        };
        let glide = |f: &dyn Fn(f64) -> f64, n: usize| -> Vec<f32> {
            let mut at = 0.0f64;
            (0..n)
                .map(|i| {
                    at += 2.0 * PI * f(i as f64 / RATE as f64) / RATE as f64;
                    (0.5 * at.sin()) as f32
                })
                .collect()
        };
        println!("a click on a steady tone, by the tone: ms late, share at its most");
        for (bed_hz, at) in [(110.0, 20_000usize), (440.0, 20_123), (2000.0, 20_777)] {
            let bed = sine(bed_hz, 0.25, 30_000);
            let click = hit(3, 6000.0, 2.0, 0.6, 2_000);
            let sound = mixed(&[(&bed, 0), (&click, at)], 30_000);
            let found = read(&sound, &shape);
            let first = found[at..].iter().position(|t| t.most > 0.5);
            let share = found[at..].iter().fold(0.0f32, |m, t| m.max(t.share));
            println!(
                "  {bed_hz:6} Hz: {:.2}, {share:.2}",
                first.map_or(f64::NAN, |n| n as f64 * 1000.0 / RATE as f64)
            );
        }
        println!("sweeps upward from 60 Hz, octaves a second: most");
        for speed in [1.0, 2.0, 5.0, 8.0, 12.0, 20.0, 40.0] {
            // Held at 60 Hz for 0.3 s first, so its start is not
            // what is read.
            let n = (RATE as f64 * (0.4 + 8.1 / speed)) as usize;
            let sweep = glide(
                &|t| (60.0 * 2f64.powf(speed * (t - 0.3).max(0.0))).min(16_000.0),
                n,
            );
            println!("  {speed:5}: {:.3}", most_after(&sweep));
        }
        println!("a note at 1 kHz coming in over a 220 Hz one, by how long it");
        println!("takes to arrive: most, and ms until it reads over a half");
        for ms in [0.0, 1.0, 3.0, 10.0, 20.0, 50.0, 100.0] {
            let sound: Vec<f32> = (0..48_000)
                .map(|i| {
                    let t = i as f64 / RATE as f64;
                    let since = (t - 0.5) * 1000.0;
                    let up = match since {
                        x if x <= 0.0 => 0.0,
                        x if x >= ms => 1.0,
                        x => 0.5 - 0.5 * (PI * x / ms).cos(),
                    };
                    let (bed, note) = (
                        0.2 * (2.0 * PI * 220.0 * t).sin(),
                        0.3 * up * (2.0 * PI * 1000.0 * (t - 0.5)).sin(),
                    );
                    (bed + note) as f32
                })
                .collect();
            let found = read(&sound, &shape);
            let most = found[24_000..].iter().fold(0.0f32, |m, t| m.max(t.most));
            let late = found[24_000..].iter().position(|t| t.most > 0.5);
            let late = late.map_or("not".to_string(), |n| {
                format!("{:.1}", n as f64 * 1000.0 / RATE as f64)
            });
            println!("  {ms:5} ms: {most:.3}, {late}");
        }
        println!("vibrato at 440 Hz, 6 Hz, cents either way: most");
        for cents in [50.0, 100.0, 200.0, 400.0] {
            let v = glide(
                &|t| 440.0 * 2f64.powf(cents / 1200.0 * (2.0 * PI * 6.0 * t).sin()),
                96_000,
            );
            println!("  {cents:5}: {:.3}", most_after(&v));
        }
        println!("tremolo at 440 Hz, depth in dB top to bottom, by pace: most");
        for hz in [3.0, 6.0, 12.0] {
            for depth in [6.0, 12.0, 20.0] {
                let t: Vec<f32> = sine(440.0, 0.5, 96_000)
                    .iter()
                    .enumerate()
                    .map(|(i, x)| {
                        let at = i as f64 / RATE as f64;
                        let down = depth / 2.0 * (1.0 + (2.0 * PI * hz * at).sin());
                        (*x as f64 * 10f64.powf(-down / 20.0)) as f32
                    })
                    .collect();
                println!("  {hz:4} Hz {depth:4} dB: {:.3}", most_after(&t));
            }
        }
        println!("steady noise, 20 s a seed: share on average, onsets a minute");
        for (name, pink) in [("white", false), ("pink", true)] {
            let (mut share, mut count, mut n) = (0.0f64, 0usize, 0usize);
            for seed in 1..=6u64 {
                let mut noise = Noise(seed);
                let mut held = [0.0f32; 3];
                let sound: Vec<f32> = (0..20 * RATE as usize)
                    .map(|_| {
                        let w = noise.next();
                        if !pink {
                            return 0.3 * w;
                        }
                        // Paul Kellet's three poles.
                        held[0] = 0.99765 * held[0] + w * 0.0990460;
                        held[1] = 0.96300 * held[1] + w * 0.2965164;
                        held[2] = 0.57000 * held[2] + w * 1.0526913;
                        0.1 * (held[0] + held[1] + held[2] + w * 0.1848)
                    })
                    .collect();
                let found = read(&sound, &shape);
                let after = &found[9_600..];
                share += after.iter().map(|t| t.share as f64).sum::<f64>();
                n += after.len();
                count += onsets(after).len();
            }
            println!(
                "  {name}: {:.5}, {:.1}",
                share / n as f64,
                count as f64 * 60.0 / (n as f64 / RATE as f64)
            );
        }
        println!("a hit over steady noise at its own pitch, by how far it stands");
        println!("over the bed: found of 40, and ms late at the middle and the worst");
        for hz in [80.0, 250.0, 1000.0, 4000.0, 10_000.0] {
            let mut row = format!("  {hz:6} Hz:");
            for over in [6.0, 10.0, 15.0, 25.0] {
                let mut late: Vec<f64> = Vec::new();
                for trial in 0..40u64 {
                    // The bed is the same kind of noise as the hit,
                    // going on: its level is what a hit holds 0.1 ms
                    // in, near enough.
                    let bed = hit(100 + trial, hz, 1e9, 0.02, 30_000);
                    let level = 0.02 * 10f64.powf(over / 20.0);
                    let strike = hit(500 + trial, hz, 40.0, level, 6_000);
                    let at = 20_000 + (trial as usize * 37) % 480;
                    let sound = mixed(&[(&bed, 0), (&strike, at)], 30_000);
                    let found = read(&sound, &shape);
                    if let Some(n) = found[at..at + 2_400].iter().position(|t| t.most > 0.5) {
                        late.push(n as f64 * 1000.0 / RATE as f64);
                    }
                }
                late.sort_by(|a, b| a.partial_cmp(b).unwrap());
                row += &match late.len() {
                    0 => format!(" | {over:2} dB  0"),
                    n => format!(
                        " | {over:2} dB {n:2} {:4.1} {:4.1}",
                        late[n / 2],
                        late[n - 1]
                    ),
                };
            }
            println!("{row}");
        }
        println!("hits over a chord and hiss, two minutes: F, found, claimed");
        for spread in [0.0, 20.0, 30.0] {
            let (mut hits, mut truth, mut found) = (0, 0, 0);
            for seed in [31u64, 32, 33, 34, 35, 36] {
                let (_, h, t, f) = scored(seed, 20, spread);
                hits += h;
                truth += t;
                found += f;
            }
            let f = 2.0 * hits as f64 / (truth + found) as f64;
            println!("  as much as {spread:2} dB down: {f:.3}, {hits} of {truth}, {found}");
        }
    }

    // `cargo test --release -p kit-dsp what_the_transients_cost -- --ignored --nocapture`
    #[test]
    #[ignore]
    fn what_the_transients_cost() {
        let mut noise = Noise(3);
        let sound: Vec<f32> = (0..RATE as usize).map(|_| 0.3 * noise.next()).collect();
        let snare = hit(11, 1800.0, 30.0, 0.8, 9_000);
        let busy: Vec<f32> = (0..RATE as usize).map(|i| snare[i % 9_000]).collect();
        let cases = [
            ("steady noise", &sound, true),
            ("a hit every 190 ms", &busy, true),
            ("steady noise, one band at a time", &sound, false),
        ];
        for (name, sound, abreast) in cases {
            let mut made = Transients::new(RATE);
            made.abreast &= abreast;
            let mut sum = 0.0f32;
            let mut best = f64::MAX;
            for _ in 0..20 {
                let began = std::time::Instant::now();
                for x in sound.iter() {
                    sum += made.next(*x, -*x * 0.5).share;
                }
                best = best.min(began.elapsed().as_secs_f64());
            }
            println!(
                "{name}: {:.0} ns a sample, {:.2}% of a core at 48 kHz ({sum})",
                best * 1e9 / sound.len() as f64,
                best * 100.0
            );
        }
    }
}
