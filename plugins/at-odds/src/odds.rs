//! The one idea: two partials that rub against each other are put on
//! opposite sides, and a partial that rubs with nothing stays in the
//! middle.
//!
//! A frame at a time, the partials of the middle are found
//! (`kit_dsp::find_partials`) and every pair of them is weighed by how
//! roughly it beats as an ear hears it: Plomp and Levelt's curve as
//! the kit has it (`kit_dsp::pair`), one at the spacing where two
//! partials rub most, and less as the quieter of the two is quieter.
//! A partial's rub is that of its roughest pair, and From and To say
//! how far out that takes it. Which side it goes to is chosen once,
//! when it leaves the middle, away from whatever it rubs with that has
//! chosen already, so a run of close partials goes left, right, left,
//! and a partial keeps its side for as long as it is out. Each
//! partial is moved by putting its bins on the sides, the more the
//! nearer the bin is to the partial's top, so no gain jumps from one
//! bin to the next.

use kit_dsp::{Frames, Halved, PartialShape, WORST, find_partials, pair};

/// The most partials the page is told of at once.
pub const MOST_SHOWN: usize = 12;
/// How long a frame is, in ms, by the choice of Frame. The second,
/// where it starts, is the length the kit's ear reads roughness in:
/// it parts two partials a semitone apart down to about 150 Hz.
pub const FRAMES_MS: [f32; 2] = [85.0, 170.0];
/// Where Frame starts.
pub const LONG: usize = 1;

// The most partials a frame is read by.
const MOST_PARTIALS: usize = 32;
// Partials are looked for under this, in Hz, as the kit's ear does:
// over it, what rubs is the hiss of cymbals and breath, and the ear's
// band is so wide there that every bright sound would read rough.
const HIGHEST_HZ: f64 = 6_000.0;
const PARTIAL: PartialShape = PartialShape {
    highest_hz: HIGHEST_HZ,
    floor: 0.003,
    silence: 3e-5,
    neighbours: 6.0,
    sidelobe: 8.0,
};
// How far a partial's pitch may move from one frame to the next and
// still be the same partial, in cents.
const SAME_CENTS: f64 = 50.0;
// How many frames running a partial may go unheard and still be
// followed: a frame where the notes change can lose one for a moment.
const GRACE: u32 = 3;
// Under this far out, a partial is in the middle, and may choose its
// side again.
const SETTLED: f64 = 0.02;
// The middle is brought down in rate while what is left stays over
// this, in Hz: nothing over `HIGHEST_HZ` is read or moved, so a frame
// at a high rate would only pay for more of what is left alone. The
// sound itself never goes down: only what is read, and what is put on
// the sides, which is brought back up. 44.1 and 48 kHz are worked
// whole.
const LOWEST_RATE: f32 = 40_000.0;
// Halvings enough for a host's 768 kHz.
const MOST_HALVINGS: usize = 5;

// How many bins either side of a partial's top it reaches: the root
// of a Hann leaves a partial a lobe three bins wide.
const REACH: f64 = 2.5;

/// What the settings ask, in the terms the partials are worked in.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Asked {
    /// How far apart a pair that rubs as much as To is put, 0 to 1.
    pub apart: f64,
    /// How rough a pair must be to start to part, and to part all the
    /// way, as a share of the roughest a pair can be.
    pub from: f64,
    pub to: f64,
    /// How long a partial takes to go out, and to come back, in s.
    pub rise: f64,
    pub fall: f64,
}

/// A partial as the page is told of it.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Shown {
    /// Its pitch, in Hz.
    pub hz: f64,
    /// Where it stands, -1 (left) to 1 (right), before Apart.
    pub place: f64,
    /// How loud it is, as an amplitude.
    pub size: f64,
    /// Which of those shown it rubs with most, where that rubs past
    /// From.
    pub partner: Option<usize>,
}

/// How roughly two partials beat, from nought to one: one is two as
/// loud as each other at the spacing where they rub most. The quieter
/// of the two counts by the root of how much quieter it is, so a soft
/// partial beside a loud one still parts from it, though less. In a
/// frame, a pair counts as well by the root of how loud its louder
/// partial is against the frame's loudest, so the faint upper partials
/// of a bright chord, which crowd together and beat, are not taken for
/// what is sour in it.
pub fn rub_of(f1: f64, a1: f64, f2: f64, a2: f64) -> f64 {
    spaced(f1, f2) * softer(a1, a2)
}

// How roughly two partials as loud as each other beat at `f1` and
// `f2` Hz, nought to one. Two tones of one apiece against their power
// of two read one WORST, so the pair alone reads twice that at its
// top.
fn spaced(f1: f64, f2: f64) -> f64 {
    (pair(f1, 1.0, f2, 1.0) / (2.0 * WORST)).clamp(0.0, 1.0)
}

// What the quieter of two partials of `a1` and `a2` counts for.
fn softer(a1: f64, a2: f64) -> f64 {
    let (least, most) = (a1.min(a2), a1.max(a2));
    match most > 0.0 {
        true => (least / most).sqrt(),
        false => 0.0,
    }
}

/// How far out a rub of `rub` takes a partial, nought to one.
pub fn out_for(rub: f64, from: f64, to: f64) -> f64 {
    if to <= from {
        return if rub >= from && rub > 0.0 { 1.0 } else { 0.0 };
    }
    ((rub - from) / (to - from)).clamp(0.0, 1.0)
}

// A partial followed from frame to frame.
#[derive(Debug, Clone, Copy, Default)]
struct Kept {
    live: bool,
    hz: f64,
    size: f64,
    // Which side it stands on, -1 or 1, and how far out, 0 to 1.
    side: f64,
    out: f64,
    missed: u32,
    // Its partial this frame, if it was heard.
    now: Option<usize>,
}

pub struct Odds {
    // The rate the frames are worked at, and how many halvings of the
    // host's it is; each halving's way down and back up, the first of
    // each pair of samples kept until the second comes, and the second
    // of each pair made kept until it is due.
    rate: f64,
    halvings: usize,
    downs: [Halved; MOST_HALVINGS],
    ups: [Halved; MOST_HALVINGS],
    held: [f32; MOST_HALVINGS],
    second: [bool; MOST_HALVINGS],
    due: [f32; MOST_HALVINGS],
    late: usize,
    frames: Frames,
    // Room to work in, made once so a frame allocates nothing.
    sizes: Vec<f64>,
    peaks: Vec<(f64, f64)>,
    partials: [(f64, f64); MOST_PARTIALS],
    // Each partial's roughest partner and how rough, and its kept slot.
    worst: [(Option<usize>, f64); MOST_PARTIALS],
    // How roughly each pair rubs, worked out once a frame.
    rubs: Box<[[f64; MOST_PARTIALS]; MOST_PARTIALS]>,
    slots: [Option<usize>; MOST_PARTIALS],
    kept: [Kept; MOST_PARTIALS],
    // Each bin's weighted place and weight, and how near it is to a
    // partial that is out.
    placed: Vec<f64>,
    weight: Vec<f64>,
    near: Vec<f64>,
    shown: [Option<Shown>; MOST_SHOWN],
    moved: f64,
}

impl Odds {
    /// Read in frames of `FRAMES_MS[frame]`. Allocates.
    pub fn new(rate: f32, frame: usize) -> Self {
        let ms = FRAMES_MS[frame.min(FRAMES_MS.len() - 1)];
        let halvings = (0..MOST_HALVINGS)
            .take_while(|n| rate / 2f32.powi(*n as i32 + 1) >= LOWEST_RATE)
            .count();
        let rate = rate / 2f32.powi(halvings as i32);
        let frames = Frames::new(Frames::size_for(rate, ms));
        // A sound brought down and back up is late by the filters and
        // by one sample more, as the pair that comes back up is put out
        // from the second sample of the pair that went down, and by
        // twice whatever is late at half the rate.
        let late = (0..halvings).fold(frames.delay(), |late, _| {
            2 * late + Halved::new().delay() + 1
        });
        let bins = frames.size() / 2 + 1;
        let hz = rate as f64 / frames.size() as f64;
        let read = ((HIGHEST_HZ / hz) as usize + 2).min(bins);
        let moved = (read + REACH.ceil() as usize).min(bins);
        Self {
            rate: rate as f64,
            halvings,
            downs: [Halved::new(); MOST_HALVINGS],
            ups: [Halved::new(); MOST_HALVINGS],
            held: [0.0; MOST_HALVINGS],
            second: [false; MOST_HALVINGS],
            due: [0.0; MOST_HALVINGS],
            late,
            frames,
            sizes: vec![0.0; read],
            peaks: Vec::with_capacity(read / 2 + 1),
            partials: [(0.0, 0.0); MOST_PARTIALS],
            worst: [(None, 0.0); MOST_PARTIALS],
            rubs: Box::new([[0.0; MOST_PARTIALS]; MOST_PARTIALS]),
            slots: [None; MOST_PARTIALS],
            kept: [Kept::default(); MOST_PARTIALS],
            placed: vec![0.0; moved],
            weight: vec![0.0; moved],
            near: vec![0.0; moved],
            shown: [None; MOST_SHOWN],
            moved: 0.0,
        }
    }

    pub fn delay(&self) -> usize {
        self.late
    }

    pub fn reset(&mut self) {
        self.frames.reset();
        self.downs.iter_mut().for_each(Halved::reset);
        self.ups.iter_mut().for_each(Halved::reset);
        self.held = [0.0; MOST_HALVINGS];
        self.second = [false; MOST_HALVINGS];
        self.due = [0.0; MOST_HALVINGS];
        self.kept = [Kept::default(); MOST_PARTIALS];
        self.shown = [None; MOST_SHOWN];
        self.moved = 0.0;
    }

    /// The partial `index` of those shown, lowest first.
    pub fn shown(&self, index: usize) -> Option<Shown> {
        self.shown.get(index).copied().flatten()
    }

    /// How much of the middle's power the last frame put on the sides,
    /// nought to one.
    pub fn moved(&self) -> f64 {
        self.moved
    }

    /// The middle in; out, `delay()` late, what is to be added to the
    /// left and taken from the right.
    #[inline]
    pub fn next(&mut self, middle: f32, asked: &Asked) -> f64 {
        // Down a halving at a time: a stage passes a sample on for
        // every second it is given, and gives the second of the pair it
        // last brought up in the meantime.
        let (mut n, mut x) = (0, middle);
        while n < self.halvings {
            if !self.second[n] {
                self.held[n] = x;
                self.second[n] = true;
                break;
            }
            x = self.downs[n].down(self.held[n], x);
            self.second[n] = false;
            n += 1;
        }
        let mut made = match n == self.halvings {
            true => self.frame(x, asked),
            false => self.due[n] as f64,
        };
        while n > 0 {
            n -= 1;
            let (first, second) = self.ups[n].up(made as f32);
            self.due[n] = second;
            made = first as f64;
        }
        made
    }

    // One sample at the frames' own rate.
    #[inline]
    fn frame(&mut self, middle: f32, asked: &Asked) -> f64 {
        let dt = self.frames.step() as f64 / self.rate;
        let hz = self.rate / self.frames.size() as f64;
        let size = self.frames.size() as f64;
        let Self {
            frames,
            sizes,
            peaks,
            partials,
            worst,
            rubs,
            slots,
            kept,
            placed,
            weight,
            near,
            shown,
            moved,
            ..
        } = self;
        frames
            .next(middle, 0.0, |spectra| {
                let (re, im) = spectra.first;
                // The window is the root of a Hann, so a tone of
                // amplitude one stands at the frame's length over pi.
                let scale = std::f64::consts::PI / size;
                for (k, s) in sizes.iter_mut().enumerate() {
                    *s = (re[k] * re[k] + im[k] * im[k]).sqrt() * scale;
                }
                let count = find_partials(sizes, peaks, partials, hz, &PARTIAL);
                let partials = &mut partials[..count];
                partials.sort_unstable_by(|a, b| a.0.total_cmp(&b.0));
                roughest(partials, &mut worst[..count], rubs);
                follow(partials, &mut slots[..count], kept);
                sides(&worst[..count], rubs, &slots[..count], kept);
                ease(&worst[..count], kept, dt, asked);
                show(
                    partials,
                    &worst[..count],
                    &slots[..count],
                    kept,
                    shown,
                    asked,
                );
                // Each bin's place: the places of the partials over it,
                // weighed by how near and how loud each is, a partial in
                // the middle counting for the middle.
                weight.fill(0.0);
                placed.fill(0.0);
                near.fill(0.0);
                for (&(at, tall), slot) in partials.iter().zip(slots.iter()) {
                    let place = slot.map_or(0.0, |n| kept[n].side * kept[n].out);
                    let bin = at / hz;
                    let from = (bin - REACH).ceil().max(0.0) as usize;
                    let to = ((bin + REACH).floor() as usize).min(weight.len() - 1);
                    for k in from..=to {
                        let w = 1.0 - (k as f64 - bin).abs() / REACH;
                        if w <= 0.0 {
                            continue;
                        }
                        // Cubed, so a bin goes nearly whole to the
                        // partial it lies nearest when two lobes meet.
                        let weighed = w * w * w * tall;
                        weight[k] += weighed;
                        placed[k] += weighed * place;
                        if place != 0.0 {
                            near[k] = near[k].max(w.sqrt());
                        }
                    }
                }
                // What is to be added to the left and taken from the
                // right: a place on the left (-1) puts all of it there.
                // Nothing over the highest partial's reach is moved.
                re[weight.len()..].fill(0.0);
                im[weight.len()..].fill(0.0);
                let (mut all, mut put) = (0.0, 0.0);
                for k in 0..weight.len() {
                    let gain = match weight[k] > 0.0 {
                        true => -asked.apart * near[k] * placed[k] / weight[k],
                        false => 0.0,
                    };
                    let power = re[k] * re[k] + im[k] * im[k];
                    all += power;
                    put += power * gain * gain;
                    re[k] *= gain;
                    im[k] *= gain;
                }
                *moved = match all > 0.0 {
                    true => (put / all).clamp(0.0, 1.0),
                    false => 0.0,
                };
            })
            .0
    }
}

// For each partial, in order of pitch, the partial it rubs with most
// and how roughly, and how roughly each pair rubs. Every pair is
// weighed, not only neighbours, since a partial may rub with one two
// places along where the one between is quiet; but past where the
// curve has fallen to nothing, nothing higher can rub either.
fn roughest(
    partials: &[(f64, f64)],
    worst: &mut [(Option<usize>, f64)],
    rubs: &mut [[f64; MOST_PARTIALS]; MOST_PARTIALS],
) {
    worst.fill((None, 0.0));
    let loudest = partials.iter().fold(0.0f64, |m, p| m.max(p.1));
    for row in rubs.iter_mut().take(partials.len()) {
        row[..partials.len()].fill(0.0);
    }
    for i in 0..partials.len() {
        let (f1, a1) = partials[i];
        for j in i + 1..partials.len() {
            let (f2, a2) = partials[j];
            let spacing = spaced(f1, f2);
            if spacing < 1e-2 && f2 - f1 > 1.0 {
                break;
            }
            let rub = spacing * softer(a1, a2) * softer(a1.max(a2), loudest);
            rubs[i][j] = rub;
            rubs[j][i] = rub;
            if rub > worst[i].1 {
                worst[i] = (Some(j), rub);
            }
            if rub > worst[j].1 {
                worst[j] = (Some(i), rub);
            }
        }
    }
}

// Follows this frame's partials on from those kept, loudest first, so
// a loud partial is never taken for a quiet one that drifted; a
// partial not heard for a few frames is let go.
fn follow(partials: &[(f64, f64)], slots: &mut [Option<usize>], kept: &mut [Kept; MOST_PARTIALS]) {
    kept.iter_mut().for_each(|k| k.now = None);
    slots.fill(None);
    let mut order: [usize; MOST_PARTIALS] = std::array::from_fn(|i| i);
    let order = &mut order[..partials.len()];
    order.sort_unstable_by(|a, b| partials[*b].1.total_cmp(&partials[*a].1));
    for &i in order.iter() {
        let (hz, size) = partials[i];
        // As a ratio, to pass over the far ones before a logarithm.
        let widest = (SAME_CENTS / 1200.0).exp2();
        let near = |k: &Kept| k.live && k.now.is_none() && hz < k.hz * widest && hz * widest > k.hz;
        let off = |k: &Kept| (hz / k.hz).ln().abs();
        let same = kept
            .iter()
            .enumerate()
            .filter(|(_, k)| near(k))
            .min_by(|a, b| off(a.1).total_cmp(&off(b.1)))
            .map(|(n, _)| n);
        let slot = same.or_else(|| kept.iter().position(|k| !k.live));
        if let Some(n) = slot {
            let k = &mut kept[n];
            if same.is_none() {
                *k = Kept {
                    live: true,
                    side: -1.0,
                    ..Kept::default()
                };
            }
            k.hz = hz;
            k.size = size;
            k.missed = 0;
            k.now = Some(i);
            slots[i] = Some(n);
        }
    }
    for k in kept.iter_mut().filter(|k| k.live && k.now.is_none()) {
        k.missed += 1;
        if k.missed > GRACE {
            *k = Kept::default();
        }
    }
}

// Chooses a side for each partial in the middle that rubs, roughest
// first: away from the pull of those it rubs with that stand on a
// side already, and with nothing to go by, the lower of a pair to the
// left. One out on a side keeps it.
fn sides(
    worst: &[(Option<usize>, f64)],
    rubs: &[[f64; MOST_PARTIALS]; MOST_PARTIALS],
    slots: &[Option<usize>],
    kept: &mut [Kept; MOST_PARTIALS],
) {
    let mut chosen = [false; MOST_PARTIALS];
    for (i, slot) in slots.iter().enumerate() {
        chosen[i] = slot.is_some_and(|n| kept[n].out >= SETTLED);
    }
    let mut order: [usize; MOST_PARTIALS] = std::array::from_fn(|i| i);
    let order = &mut order[..worst.len()];
    order.sort_unstable_by(|a, b| worst[*b].1.total_cmp(&worst[*a].1));
    for &i in order.iter() {
        let Some(n) = slots[i] else { continue };
        if chosen[i] || worst[i].1 <= 0.0 {
            continue;
        }
        let mut pull = 0.0;
        for (j, rub) in rubs[i][..worst.len()].iter().enumerate() {
            if j != i && chosen[j] && *rub > 0.0 {
                pull += slots[j].map_or(0.0, |m| kept[m].side) * rub;
            }
        }
        kept[n].side = match pull {
            p if p > 0.0 => -1.0,
            p if p < 0.0 => 1.0,
            _ => match worst[i].0 {
                Some(j) if j < i => 1.0,
                _ => -1.0,
            },
        };
        chosen[i] = true;
    }
}

// Takes each partial toward as far out as its rub asks, over Rise on
// the way out and Fall on the way back; one not heard this frame goes
// back to the middle.
fn ease(worst: &[(Option<usize>, f64)], kept: &mut [Kept; MOST_PARTIALS], dt: f64, asked: &Asked) {
    let toward = |seconds: f64| match seconds > 0.0 {
        true => 1.0 - (-dt / seconds).exp(),
        false => 1.0,
    };
    let (rise, fall) = (toward(asked.rise), toward(asked.fall));
    for k in kept.iter_mut().filter(|k| k.live) {
        let aim = k
            .now
            .map_or(0.0, |i| out_for(worst[i].1, asked.from, asked.to));
        let pace = if aim > k.out { rise } else { fall };
        k.out += (aim - k.out) * pace;
    }
}

// The loudest partials heard, lowest first, for the page, each with
// the one of those shown it rubs with most, where that is past From.
fn show(
    partials: &[(f64, f64)],
    worst: &[(Option<usize>, f64)],
    slots: &[Option<usize>],
    kept: &[Kept; MOST_PARTIALS],
    shown: &mut [Option<Shown>; MOST_SHOWN],
    asked: &Asked,
) {
    *shown = [None; MOST_SHOWN];
    let mut order: [usize; MOST_PARTIALS] = std::array::from_fn(|i| i);
    let order = &mut order[..partials.len()];
    order.sort_unstable_by(|a, b| partials[*b].1.total_cmp(&partials[*a].1));
    let many = order.len().min(MOST_SHOWN);
    let picked = &mut order[..many];
    picked.sort_unstable();
    for (at, &i) in picked.iter().enumerate() {
        let place = slots[i].map_or(0.0, |n| kept[n].side * kept[n].out);
        let (with, rub) = worst[i];
        let partner = with
            .filter(|_| rub > 0.0 && rub >= asked.from)
            .and_then(|j| picked.iter().position(|p| *p == j));
        shown[at] = Some(Shown {
            hz: partials[i].0,
            place,
            size: partials[i].1,
            partner,
        });
    }
}
