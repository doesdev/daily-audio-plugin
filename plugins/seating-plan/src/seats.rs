//! The one idea: each note of a chord gets a seat of its own across
//! the field, and takes its overtones with it.
//!
//! A frame at a time, the partials of the middle are found
//! (`kit_dsp::find_partials`) and gathered into notes from the lowest
//! up: a partial no note has claimed starts one, and claims every
//! partial above it that lies within Fit of a whole multiple of it. A
//! note is only one if it has an overtone and has been heard over a
//! few frames running, so the chance peaks of noise and of a hit never
//! sit down anywhere. The loudest notes are seated, ranked by pitch,
//! and each partial of a seated note is moved to its seat by putting
//! its bins on the sides, the more the nearer the bin is to the top of
//! the partial, so a gain never jumps from one bin to the next.

use kit_dsp::{Frames, PartialShape, find_partials};

/// The most notes seated at once.
pub const MOST_SEATS: usize = 8;
/// How long a frame is, in ms, by the choice of Frame: the longer, the
/// closer two notes may lie and still be parted, and the later. The
/// second, where it starts, parts two a tone apart down to 196 Hz and
/// two a third apart down to 92, and each length an octave under the
/// one before.
pub const FRAMES_MS: [f32; 3] = [43.0, 85.0, 170.0];
/// Where Frame starts.
pub const EVEN: usize = 1;

// The most partials a frame is read by, and the most notes it may
// gather them into before the loudest are seated.
const MOST_PARTIALS: usize = 96;
const MOST_NOTES: usize = 24;
// The highest overtone a note claims.
const MOST_OVERTONE: f64 = 32.0;
// No note is started under this, in Hz.
const LOWEST_HZ: f64 = 35.0;
// A partial this far under the loudest, in amplitude, starts no note
// of its own, though it may be claimed by one.
const STARTS: f64 = 0.03;
// How many frames running a note must be heard before it is seated: in
// frames and not in time, as a chance peak lasts as long as the frames
// it is in,
// and how far its pitch may move from one to the next and still be
// the same note, in cents.
const SURE: u32 = 3;
const SAME_CENTS: f64 = 60.0;
// How many frames running a note may go unheard and keep its seat: a
// frame where the notes change can lose one for a moment.
const GRACE: u32 = 4;
// For this many frames after it is seated a note sits straight down
// in whatever seat is its, rather than walking: the notes of a chord
// struck together are heard a frame or two apart, and one heard
// first should not sit alone in the middle and walk out from there.
const SETTLING: u32 = 6;
// How many bins either side of a partial's top it reaches: the root
// of a Hann leaves a partial a lobe three bins wide.
const REACH: f64 = 2.5;

const PARTIAL: PartialShape = PartialShape {
    highest_hz: 10_000.0,
    floor: 0.001,
    silence: 3e-5,
    neighbours: 6.0,
    sidelobe: 8.0,
};

/// The choices of Order.
pub const LOW_TO_HIGH: usize = 0;
pub const HIGH_TO_LOW: usize = 1;
pub const FROM_THE_MIDDLE: usize = 2;

/// What the settings ask, in the terms the seats are worked in.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Asked {
    /// How far the end seats are from the middle, 0 to 1.
    pub spread: f64,
    /// One of the choices of Order.
    pub order: usize,
    /// The most notes seated.
    pub seats: usize,
    /// How long a note takes to walk to a new seat, in s.
    pub glide: f64,
    /// How far an overtone may be from a whole multiple, in cents.
    pub fit: f64,
}

/// A note in its seat.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Seat {
    /// Its pitch, in Hz.
    pub hz: f64,
    /// Where it sits, -1 (left) to 1 (right), before Spread.
    pub place: f64,
    /// How loud it is, as an amplitude.
    pub size: f64,
}

/// Where the note of rank `rank` (the lowest is nought) of `count`
/// sits, from -1 (left) to 1 (right). The page works it out the same
/// way (`ui/plan.js`).
pub fn seat_of(rank: usize, count: usize, order: usize) -> f64 {
    if count < 2 {
        return 0.0;
    }
    let (rank, last) = (rank.min(count - 1) as f64, (count - 1) as f64);
    match order {
        HIGH_TO_LOW => 1.0 - 2.0 * rank / last,
        FROM_THE_MIDDLE => {
            if rank == 0.0 {
                return 0.0;
            }
            // Out to the left and then the right, a step further each
            // pair, the furthest at the end.
            let step = (rank / 2.0).ceil() / (last / 2.0).ceil();
            match rank as usize % 2 {
                1 => -step,
                _ => step,
            }
        }
        _ => -1.0 + 2.0 * rank / last,
    }
}

// A note as it is gathered in a frame.
#[derive(Debug, Clone, Copy, Default)]
struct Found {
    hz: f64,
    power: f64,
    overtones: u32,
}

// A note followed from frame to frame.
#[derive(Debug, Clone, Copy, Default)]
struct Kept {
    hz: f64,
    size: f64,
    // Frames heard running, and unheard since it was last; and where
    // it sits now, once it is seated.
    heard: u32,
    missed: u32,
    place: Option<f64>,
    // Whether it was heard this frame, and its found note's index.
    now: Option<usize>,
}

pub struct Seats {
    rate: f64,
    frames: Frames,
    // Room to work in, made once so a frame allocates nothing.
    sizes: Vec<f64>,
    peaks: Vec<(f64, f64)>,
    partials: [(f64, f64); MOST_PARTIALS],
    owners: [Option<usize>; MOST_PARTIALS],
    found: [Found; MOST_NOTES],
    kept: [Kept; MOST_NOTES],
    // Each bin's weighted place and weight, and how near it is to a
    // partial's top.
    placed: Vec<f64>,
    weight: Vec<f64>,
    near: Vec<f64>,
    // The seated notes, lowest first, for the page.
    shown: [Option<Seat>; MOST_SEATS],
}

impl Seats {
    /// Read in frames of `FRAMES_MS[frame]`. Allocates.
    pub fn new(rate: f32, frame: usize) -> Self {
        let ms = FRAMES_MS[frame.min(FRAMES_MS.len() - 1)];
        let frames = Frames::new(Frames::size_for(rate, ms));
        let bins = frames.size() / 2 + 1;
        let (read, moved) = bins_of(rate as f64 / frames.size() as f64, bins);
        Self {
            rate: rate as f64,
            frames,
            sizes: vec![0.0; read],
            peaks: Vec::with_capacity(read / 2 + 1),
            partials: [(0.0, 0.0); MOST_PARTIALS],
            owners: [None; MOST_PARTIALS],
            found: [Found::default(); MOST_NOTES],
            kept: [Kept::default(); MOST_NOTES],
            placed: vec![0.0; moved],
            weight: vec![0.0; moved],
            near: vec![0.0; moved],
            shown: [None; MOST_SEATS],
        }
    }

    pub fn delay(&self) -> usize {
        self.frames.delay()
    }

    pub fn reset(&mut self) {
        self.frames.reset();
        self.kept = [Kept::default(); MOST_NOTES];
        self.shown = [None; MOST_SEATS];
    }

    /// The seated note `index`, lowest first, as last worked out.
    pub fn seated(&self, index: usize) -> Option<Seat> {
        self.shown.get(index).copied().flatten()
    }

    /// The middle in; out, `delay()` late, what is to be added to the
    /// left and taken from the right.
    #[inline]
    pub fn next(&mut self, middle: f32, asked: &Asked) -> f64 {
        let dt = self.frames.step() as f64 / self.rate;
        let hz = self.rate / self.frames.size() as f64;
        let size = self.frames.size() as f64;
        let Self {
            frames,
            sizes,
            peaks,
            partials,
            owners,
            found,
            kept,
            placed,
            weight,
            near,
            shown,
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
                let notes = gather(partials, &mut owners[..count], found, asked.fit);
                follow(&found[..notes], kept, dt, asked);
                show(kept, shown);
                // Each bin's place: the places of the partials over it,
                // weighed by how near and how loud each is, a partial
                // no seat holds counting for the middle.
                weight.fill(0.0);
                placed.fill(0.0);
                near.fill(0.0);
                for (&(at, tall), owner) in partials.iter().zip(owners.iter()) {
                    let place = owner
                        .and_then(|n| kept.iter().find(|k| k.now == Some(n)))
                        .and_then(|k| k.place)
                        .unwrap_or(0.0);
                    let seated = owner.is_some_and(|n| {
                        kept.iter().any(|k| k.now == Some(n) && k.place.is_some())
                    });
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
                        if seated {
                            near[k] = near[k].max(w);
                        }
                    }
                }
                // What is to be added to the left and taken from the
                // right: a seat on the left (-1) puts all of it there.
                // Nothing above the highest partial's reach is moved.
                re[weight.len()..].fill(0.0);
                im[weight.len()..].fill(0.0);
                for k in 0..weight.len() {
                    let gain = match weight[k] > 0.0 {
                        true => -asked.spread * near[k] * placed[k] / weight[k],
                        false => 0.0,
                    };
                    re[k] *= gain;
                    im[k] *= gain;
                }
            })
            .0
    }
}

// Of a frame's `bins`, `hz` apart, how many partials are looked for in
// and how many one can reach. Notes stop at `PARTIAL.highest_hz`, so at
// a high rate most of a frame is above them, and going over all of it
// was most of what the frame cost.
fn bins_of(hz: f64, bins: usize) -> (usize, usize) {
    let read = (PARTIAL.highest_hz / hz) as usize + 2;
    (read.min(bins), (read + REACH.ceil() as usize).min(bins))
}

// Gathers `partials`, in order of pitch, into notes from the lowest
// up, and says which note owns each; how many notes there are.
fn gather(
    partials: &[(f64, f64)],
    owners: &mut [Option<usize>],
    found: &mut [Found; MOST_NOTES],
    fit: f64,
) -> usize {
    owners.fill(None);
    let loudest = partials.iter().fold(0.0f64, |m, p| m.max(p.1));
    // Fit as a ratio, a hair wide: what is outside it is passed over
    // before its distance in cents is worked out, which costs far more.
    let widest = (fit / 1200.0).exp2() * (1.0 + 1e-9);
    let mut count = 0;
    for i in 0..partials.len() {
        let (root, tall) = partials[i];
        if owners[i].is_some() || tall < loudest * STARTS || root < LOWEST_HZ {
            continue;
        }
        if count == MOST_NOTES {
            break;
        }
        owners[i] = Some(count);
        let mut note = Found {
            hz: root,
            power: tall * tall,
            overtones: 0,
        };
        // The nearest partial to each whole multiple, if it is within
        // Fit and nobody has it.
        let mut best = [None::<(usize, f64)>; MOST_OVERTONE as usize + 1];
        for j in i + 1..partials.len() {
            let ratio = partials[j].0 / root;
            let k = ratio.round();
            if !(2.0..=MOST_OVERTONE).contains(&k) || owners[j].is_some() {
                continue;
            }
            if ratio > k * widest || ratio * widest < k {
                continue;
            }
            let off = (1200.0 * (ratio / k).log2()).abs();
            let slot = &mut best[k as usize];
            if off <= fit && slot.is_none_or(|(_, was)| off < was) {
                *slot = Some((j, off));
            }
        }
        for (j, _) in best.iter().flatten() {
            owners[*j] = Some(count);
            note.power += partials[*j].1 * partials[*j].1;
            note.overtones += 1;
        }
        found[count] = note;
        count += 1;
    }
    // A note with no overtone at all is not one: its partial belongs to
    // nobody.
    for owner in owners.iter_mut() {
        if owner.is_some_and(|n| found[n].overtones == 0) {
            *owner = None;
        }
    }
    count
}

// Follows the notes found this frame on from those kept, and seats the
// loudest of them that have been heard long enough.
fn follow(found: &[Found], kept: &mut [Kept; MOST_NOTES], dt: f64, asked: &Asked) {
    kept.iter_mut().for_each(|k| k.now = None);
    for (n, note) in found.iter().enumerate() {
        if note.overtones == 0 {
            continue;
        }
        let cents = |k: &Kept| (1200.0 * (note.hz / k.hz).log2()).abs();
        let same = kept
            .iter()
            .enumerate()
            .filter(|(_, k)| k.heard > 0 && k.now.is_none() && cents(k) < SAME_CENTS)
            .min_by(|a, b| cents(a.1).total_cmp(&cents(b.1)))
            .map(|(i, _)| i);
        let slot = same.or_else(|| kept.iter().position(|k| k.heard == 0 && k.now.is_none()));
        if let Some(i) = slot {
            let k = &mut kept[i];
            if same.is_none() {
                *k = Kept::default();
            }
            k.hz = note.hz;
            k.size = note.power.sqrt();
            k.heard = k.heard.saturating_add(1);
            k.missed = 0;
            k.now = Some(n);
        }
    }
    // A note not heard for a few frames is let go. Till then it keeps
    // its seat, and its place among the others, with nothing to move.
    for k in kept.iter_mut().filter(|k| k.heard > 0 && k.now.is_none()) {
        k.missed += 1;
        if k.missed > GRACE || k.heard < SURE {
            *k = Kept::default();
        }
    }
    // The loudest of those heard long enough are seated; the rest
    // stand in the middle.
    let mut sure: [Option<usize>; MOST_NOTES] = [None; MOST_NOTES];
    let mut many = 0;
    for (i, k) in kept.iter().enumerate() {
        if k.heard >= SURE {
            sure[many] = Some(i);
            many += 1;
        }
    }
    let sure = &mut sure[..many];
    sure.sort_unstable_by(|a, b| {
        let (a, b) = (&kept[a.unwrap_or(0)], &kept[b.unwrap_or(0)]);
        b.size.total_cmp(&a.size)
    });
    let seats = asked.seats.clamp(1, MOST_SEATS).min(many);
    for i in sure[seats..].iter().flatten() {
        kept[*i].place = None;
    }
    let seated = &mut sure[..seats];
    seated.sort_unstable_by(|a, b| kept[a.unwrap_or(0)].hz.total_cmp(&kept[b.unwrap_or(0)].hz));
    let walks = match asked.glide > 0.0 {
        true => 1.0 - (-dt / asked.glide).exp(),
        false => 1.0,
    };
    for (rank, i) in seated.iter().flatten().enumerate() {
        let target = seat_of(rank, seats, asked.order);
        let k = &mut kept[*i];
        // A note that has just been seated sits straight down; one
        // seated a while walks.
        k.place = Some(match k.place {
            Some(was) if k.heard >= SURE + SETTLING => was + (target - was) * walks,
            _ => target,
        });
    }
}

// The seated notes, lowest first, for the page.
fn show(kept: &[Kept; MOST_NOTES], shown: &mut [Option<Seat>; MOST_SEATS]) {
    *shown = [None; MOST_SEATS];
    let mut n = 0;
    for k in kept.iter().filter(|k| k.place.is_some()) {
        if n == MOST_SEATS {
            break;
        }
        shown[n] = Some(Seat {
            hz: k.hz,
            place: k.place.unwrap_or(0.0),
            size: k.size,
        });
        n += 1;
    }
    shown[..n].sort_unstable_by(|a, b| {
        let (a, b) = (a.unwrap_or_default(), b.unwrap_or_default());
        a.hz.total_cmp(&b.hz)
    });
}
