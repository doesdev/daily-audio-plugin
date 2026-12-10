//! What is going on, carried on: the part of a sound that could have
//! been foretold from what it was doing a moment ago, given at the
//! sample it is foretold for, with no delay.
//!
//! A note that has been sounding goes on sounding, and what it will
//! be in the next few hundredths of a second can be worked out from
//! what it has been. A strike cannot be: nothing before it says it is
//! coming. So the sound less what was foretold is the strike and
//! whatever else is new, with the notes that were already there taken
//! out of it, however loud they are and whatever their pitch.
//!
//! Looking back costs nothing. A split that waits to see what comes
//! next pays for every millisecond it waits; one that foretells from
//! what has been pays none, and may look back as far as it likes.
//!
//! How: the sound is cut into frames half laid over each other, and
//! each frame into bins of pitch. A steady note turns each bin it is
//! in by the same angle from frame to frame, so the bin three frames
//! on is the bin now, turned. How far each bin turns is learned from
//! the frames gone by, as the turn that would best have foretold
//! them. Noise turns by no angle twice, so nothing is learned of it
//! and nothing foretold. The frames foretold are put back together
//! into sound, ready before the samples they are for arrive.

use crate::bands::Fft;
use crate::transient::{TRANSIENT_BANDS, steps};
use std::f64::consts::PI;

// How long the frames are at 44.1 and 48 kHz: 43 ms, which tells
// pitches 23 Hz apart.
const FRAME: usize = 2048;
// How much of the gap what is learned closes at each frame: a sixth
// of a second to learn a note.
const LEARNS: f64 = 1.0 / 8.0;
// Under this a bin's power is nothing.
const NOTHING: f64 = 1e-24;
// How much is added to a frame's strength before the sums are
// solved, as a share of it.
const SURE: f64 = 1e-4;

// How much of a bin's own power the foretelling must account for,
// over what it would by chance, before any of it is used: half.
// Below that, a wrong foretelling does more harm in what is new than
// a right one does good.
const TRUSTS: f64 = 0.5;

// And how much it must account for to be used whole: four fifths.
// A held note accounts for all but a hundredth, and must not lose a
// hundredth of its foretelling for that. Stricter and looser were
// both tried on 23 bands: each gives back in hits what it saves in
// what comes with them, or the other way.
const WHOLLY: f64 = 0.8;

// How many frames in a row a band may strike in with its notes
// carried whole: four, a twelfth of a second, which is longer than a
// strike lasts.
const CARRIES: u32 = 4;

// What a bin's learning and a bin's foretelling cost, counted in the
// steps of a transform, so the work of a frame can be dealt out
// evenly over the samples of the hop that follows it.
const LEARNING: usize = 6;
const TELLING: usize = 12;

// What a reset leaves to be emptied over the hop after it: on each
// side the part of the ring a frame will read before it is heard
// again, and five frames taken and three foretold, each two rows;
// then the seven rows of what is learned.
const SIDE_ROWS: usize = 1 + 2 * 5 + 2 * 3;
const LEARNED_ROWS: usize = 7;

// One frame's bins, from nothing to half the rate.
#[derive(Debug, Clone)]
struct Bins {
    re: Vec<f64>,
    im: Vec<f64>,
}

impl Bins {
    fn new(bins: usize) -> Self {
        Self {
            re: vec![0.0; bins],
            im: vec![0.0; bins],
        }
    }
}

// One sound being carried on: one side of the sound itself, or, in
// the tests, one thing in a mixture, carried on as the mixture is.
#[derive(Debug, Clone)]
struct Side {
    // The last frame and a half of the sound, going round: a frame
    // stays whole in it for the hop it is worked on.
    heard: Vec<f64>,
    // What each of the last five frames was taken to be: the frame
    // itself where nothing struck, and what was foretold for it
    // where something did. The oldest first.
    taken: [Bins; 5],
    // What was foretold for the frame now being heard and for the
    // two after it.
    foretold: [Bins; 3],
    // What comes out over this hop: the later half of one foretold
    // frame and the first half of the next. Then the later half of
    // that one, and both halves of the one being made now.
    tail: Vec<f64>,
    first: Vec<f64>,
    second: Vec<f64>,
    new_first: Vec<f64>,
    new_second: Vec<f64>,
    // Room to work in.
    re: Vec<f64>,
    im: Vec<f64>,
}

// The work of one frame, in the order it is done. Each kind is done
// for every side before the next is begun.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Work {
    // The frame by its window.
    Window,
    // Its bins.
    Forward,
    // How its bins go with the frames before it.
    Learn,
    // What it is taken to be, and the frame three hops on.
    Foretell,
    // That frame as sound.
    Back,
    // And by its window, in two halves.
    Keep,
}

const ORDER: [Work; 6] = [
    Work::Window,
    Work::Forward,
    Work::Learn,
    Work::Foretell,
    Work::Back,
    Work::Keep,
];

/// What of a sound, on each side, was foretold from what it had been.
#[derive(Clone)]
pub(crate) struct Ongoing {
    size: usize,
    hop: usize,
    fft: Fft,
    window: Vec<f64>,
    // Which of the reading's bands each bin is in.
    band_of: Vec<usize>,
    sides: Vec<Side>,
    // How many of the sides the turning of each bin is learned from:
    // the first so many. The rest are carried on by what is learned.
    learners: usize,
    // For each bin, how a frame goes with the frames three and four
    // hops before it, how those two go with each other, and how
    // strong each was. From these a frame is foretold as so much of
    // the one three hops back and so much of the one before that:
    // two, because a bin often holds two notes, or a low note and
    // its own image, turning at different paces, and one frame alone
    // cannot say how both will have turned.
    with: [Vec<(f64, f64)>; 2],
    between: Vec<(f64, f64)>,
    power: [Vec<f64>; 2],
    // And how strong the frames that were learned from were
    // themselves, in each bin: what the foretelling is judged
    // against. Beside it the sum of the squares of what went into
    // that, which says how many frames the sums are really over:
    // the one squared over the other.
    own: Vec<f64>,
    counted: Vec<f64>,
    // How many frames in a row each band has struck in.
    carried: [u32; TRANSIENT_BANDS],
    // Where in the hop the next sample is, where in the ring the
    // frame being worked on starts, and which bands struck in this
    // hop and the last.
    at: usize,
    starts: usize,
    struck: [[bool; TRANSIENT_BANDS]; 2],
    // Which bands struck in the frame being worked on.
    dirty: [bool; TRANSIENT_BANDS],
    // The frame's work: which kind, which side, how far through it,
    // and how much of it a sample does.
    kind: usize,
    side: usize,
    done: usize,
    a_sample: usize,
    // A reset empties nothing at once, which would not fit in a small
    // buffer. How many frames have been begun since, up to three:
    // until two, what comes out was made before it, and is not
    // heard; and how far the emptying of the rest has got, done a
    // little a sample over the first hop, before anything reads it.
    begun: u8,
    wiping: bool,
    wiped: usize,
    wiped_to: usize,
}

impl std::fmt::Debug for Ongoing {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Ongoing")
            .field("size", &self.size)
            .field("sides", &self.sides.len())
            .finish_non_exhaustive()
    }
}

impl Ongoing {
    /// For `sides` sounds, the first `learners` of which are the
    /// sound itself.
    pub(crate) fn new(
        rate: f32,
        centres: &[f32; TRANSIENT_BANDS],
        sides: usize,
        learners: usize,
    ) -> Self {
        let size = FRAME * ((rate as f64 / 46_000.0).round().max(1.0) as usize).next_power_of_two();
        let (hop, bins) = (size / 2, size / 2 + 1);
        // Each bin is in the band whose centre is nearest it, by the
        // reading's own scale.
        let band_of = (0..bins)
            .map(|k| {
                let at = steps(k as f64 * rate as f64 / size as f64);
                (0..TRANSIENT_BANDS)
                    .min_by(|a, b| {
                        let (a, b) = (steps(centres[*a] as f64), steps(centres[*b] as f64));
                        (a - at).abs().total_cmp(&(b - at).abs())
                    })
                    .unwrap_or(0)
            })
            .collect();
        let side = Side {
            heard: vec![0.0; size + hop],
            taken: std::array::from_fn(|_| Bins::new(bins)),
            foretold: std::array::from_fn(|_| Bins::new(bins)),
            tail: vec![0.0; hop],
            first: vec![0.0; hop],
            second: vec![0.0; hop],
            new_first: vec![0.0; hop],
            new_second: vec![0.0; hop],
            re: vec![0.0; size],
            im: vec![0.0; size],
        };
        let fft = Fft::new(size);
        // All of a frame's work, in steps, and enough of it a sample
        // to be done within the hop.
        let all =
            sides * (2 * size + 2 * fft.steps() + bins * TELLING) + learners * bins * LEARNING;
        Self {
            size,
            hop,
            fft,
            // A window whose square, laid over itself half way
            // along, adds up to one: a frame taken apart by it and
            // put together by it again is the frame.
            window: (0..size)
                .map(|n| (PI * (n as f64 + 0.5) / size as f64).sin())
                .collect(),
            band_of,
            sides: vec![side; sides],
            learners,
            with: [vec![(0.0, 0.0); bins], vec![(0.0, 0.0); bins]],
            between: vec![(0.0, 0.0); bins],
            power: [vec![0.0; bins], vec![0.0; bins]],
            own: vec![0.0; bins],
            counted: vec![0.0; bins],
            carried: [0; TRANSIENT_BANDS],
            at: 0,
            starts: hop,
            struck: [[false; TRANSIENT_BANDS]; 2],
            dirty: [false; TRANSIENT_BANDS],
            kind: ORDER.len(),
            side: 0,
            done: 0,
            a_sample: all.div_ceil(hop - 1) + 1,
            begun: 3,
            wiping: false,
            wiped: 0,
            wiped_to: 0,
        }
    }

    /// Forgets all that was heard and learned. Nothing is emptied
    /// here: what comes out is not heard until frames made since have
    /// reached it, and what the frames read is emptied over the hop
    /// that follows, a little a sample, before anything reads it.
    pub(crate) fn reset(&mut self) {
        self.carried = [0; TRANSIENT_BANDS];
        self.at = 0;
        self.starts = self.hop;
        self.struck = [[false; TRANSIENT_BANDS]; 2];
        self.dirty = [false; TRANSIENT_BANDS];
        self.kind = ORDER.len();
        self.side = 0;
        self.done = 0;
        (self.begun, self.wiping, self.wiped, self.wiped_to) = (0, true, 0, 0);
    }

    // Empties as many steps of what a reset left as it is given, a
    // row at a time. Over the first hop after it no frame is worked,
    // and the new sound goes into the ring where no frame will read
    // what was there: the rest of the ring is emptied.
    fn wipe(&mut self, mut steps: usize) {
        let rows = self.sides.len() * SIDE_ROWS + LEARNED_ROWS;
        let (size, hop) = (self.size, self.hop);
        while steps > 0 && self.wiped < rows {
            let (row, from) = (self.wiped, self.wiped_to);
            let length = match row < self.sides.len() * SIDE_ROWS && row % SIDE_ROWS == 0 {
                true => size,
                false => size / 2 + 1,
            };
            let to = length.min(from.saturating_add(steps));
            if row < self.sides.len() * SIDE_ROWS {
                let side = &mut self.sides[row / SIDE_ROWS];
                let bins = match row % SIDE_ROWS {
                    0 => &mut side.heard[hop..],
                    r if r <= 10 => match r % 2 {
                        1 => &mut side.taken[(r - 1) / 2].re[..],
                        _ => &mut side.taken[(r - 1) / 2].im[..],
                    },
                    r => match r % 2 {
                        1 => &mut side.foretold[(r - 11) / 2].re[..],
                        _ => &mut side.foretold[(r - 11) / 2].im[..],
                    },
                };
                bins[from..to].fill(0.0);
            } else {
                match row - self.sides.len() * SIDE_ROWS {
                    0 => self.with[0][from..to].fill((0.0, 0.0)),
                    1 => self.with[1][from..to].fill((0.0, 0.0)),
                    2 => self.between[from..to].fill((0.0, 0.0)),
                    3 => self.power[0][from..to].fill(0.0),
                    4 => self.power[1][from..to].fill(0.0),
                    5 => self.own[from..to].fill(0.0),
                    _ => self.counted[from..to].fill(0.0),
                }
            }
            steps -= to - from;
            (self.wiped, self.wiped_to) = match to == length {
                true => (row + 1, 0),
                false => (row, to),
            };
        }
        self.wiping = self.wiped < rows;
    }

    /// What was foretold for this sample on side `side`: ask before
    /// `next` is given the sample itself.
    #[inline]
    pub(crate) fn foretold(&self, side: usize) -> f64 {
        let side = &self.sides[side];
        // Since a reset, the first half of a frame comes out from the
        // third hop and the later half from the fourth: before then
        // what is there was made before it.
        let tail = if self.begun >= 3 {
            side.tail[self.at]
        } else {
            0.0
        };
        let first = if self.begun >= 2 {
            side.first[self.at]
        } else {
            0.0
        };
        tail + first
    }

    /// The sample that has now come, on every side, and which of the
    /// reading's bands are striking at it.
    pub(crate) fn next(&mut self, sound: &[f32], striking: &[bool; TRANSIENT_BANDS]) {
        // The newest sample goes just past the frame being worked
        // on, so the frame is whole until its work is done.
        let ring = self.size + self.hop;
        let mut slot = self.starts + self.size + self.at;
        if slot >= ring {
            slot -= ring;
        }
        for (side, x) in self.sides.iter_mut().zip(sound) {
            side.heard[slot] = *x as f64;
        }
        for (struck, now) in self.struck[1].iter_mut().zip(striking) {
            *struck |= now;
        }
        if self.wiping {
            self.wipe(self.a_sample);
        }
        self.work(self.a_sample);
        self.at += 1;
        if self.at == self.hop {
            self.at = 0;
            // Whatever is left of the last frame's work, or of the
            // emptying after a reset, which is none unless the counts
            // above are wrong.
            if self.wiping {
                self.wipe(usize::MAX);
            }
            self.work(usize::MAX);
            self.begun = (self.begun + 1).min(3);
            // What was made over this hop is what comes out over
            // the next but one; what comes out next was made a hop
            // ago.
            for side in &mut self.sides {
                std::mem::swap(&mut side.tail, &mut side.second);
                std::mem::swap(&mut side.first, &mut side.new_first);
                std::mem::swap(&mut side.second, &mut side.new_second);
            }
            // A new frame is complete: the last frame's length of
            // sound, ending now.
            self.starts += self.hop;
            if self.starts >= ring {
                self.starts -= ring;
            }
            for b in 0..TRANSIENT_BANDS {
                self.dirty[b] = self.struck[0][b] || self.struck[1][b];
                self.carried[b] = if self.dirty[b] {
                    self.carried[b] + 1
                } else {
                    0
                };
            }
            self.struck[0] = self.struck[1];
            self.struck[1] = [false; TRANSIENT_BANDS];
            (self.kind, self.side, self.done) = (0, 0, 0);
        }
    }

    // How many steps one side's share of a kind of work is.
    fn length(&self, work: Work, side: usize) -> usize {
        let bins = self.size / 2 + 1;
        match work {
            Work::Window | Work::Keep => self.size,
            Work::Forward | Work::Back => self.fft.steps(),
            Work::Learn if side < self.learners => bins * LEARNING,
            Work::Learn => 0,
            Work::Foretell => bins * TELLING,
        }
    }

    // Does as many steps of the frame's work as it is given.
    fn work(&mut self, mut steps: usize) {
        while steps > 0 && self.kind < ORDER.len() {
            let work = ORDER[self.kind];
            let length = self.length(work, self.side);
            let to = length.min(self.done.saturating_add(steps));
            steps -= to - self.done;
            self.some(work, self.side, self.done, to);
            self.done = to;
            if self.done == length {
                self.done = 0;
                self.side += 1;
                if self.side == self.sides.len() {
                    self.side = 0;
                    self.kind += 1;
                }
            }
        }
    }

    // Steps `from` to `to` of one kind of work on one side.
    fn some(&mut self, work: Work, index: usize, from: usize, to: usize) {
        let (size, hop, bins) = (self.size, self.hop, self.size / 2 + 1);
        let side = &mut self.sides[index];
        match work {
            Work::Window => {
                let ring = size + hop;
                for n in from..to {
                    let mut slot = self.starts + n;
                    if slot >= ring {
                        slot -= ring;
                    }
                    side.re[n] = side.heard[slot] * self.window[n];
                    side.im[n] = 0.0;
                }
            }
            Work::Forward => self.fft.part(&mut side.re, &mut side.im, false, from, to),
            Work::Learn => {
                // How this frame goes with what the frames three and
                // four hops back were taken to be, in each bin
                // nothing struck in. That far back the frames share
                // no sound with this one, so noise goes with nothing
                // and only what lasts is learned. The first side
                // lets what was learned fade; the others add to it.
                let fade = if index == 0 { LEARNS } else { 0.0 };
                // Frames one to five hops back are at 4, 3, 2, 1, 0:
                // these are three and four back.
                let (three, four) = (&side.taken[2], &side.taken[1]);
                let lean = |into: &mut (f64, f64), learns: f64, re: f64, im: f64| {
                    into.0 += learns * re - fade * into.0;
                    into.1 += learns * im - fade * into.1;
                };
                // The sum of the squares lasts half as long.
                let lasts = fade * (2.0 - fade);
                for k in from / LEARNING..to / LEARNING {
                    if self.dirty[self.band_of[k]] {
                        continue;
                    }
                    let (re, im) = (side.re[k], side.im[k]);
                    let (a_re, a_im) = (three.re[k], three.im[k]);
                    let (b_re, b_im) = (four.re[k], four.im[k]);
                    let now = re * re + im * im;
                    let (a, b) = (a_re * a_re + a_im * a_im, b_re * b_re + b_im * b_im);
                    // A frame far louder than what it would be
                    // foretold from is something beginning: there
                    // was nothing to foretell it from, and whatever
                    // would fit it is chance. It is learned from
                    // only so far as there was something.
                    let learns = LEARNS * (0.5 * (a + b) / (now + NOTHING)).min(1.0);
                    // Each is the one times the other turned back.
                    lean(
                        &mut self.with[0][k],
                        learns,
                        re * a_re + im * a_im,
                        im * a_re - re * a_im,
                    );
                    lean(
                        &mut self.with[1][k],
                        learns,
                        re * b_re + im * b_im,
                        im * b_re - re * b_im,
                    );
                    lean(
                        &mut self.between[k],
                        learns,
                        a_re * b_re + a_im * b_im,
                        a_im * b_re - a_re * b_im,
                    );
                    self.power[0][k] += learns * a - fade * self.power[0][k];
                    self.power[1][k] += learns * b - fade * self.power[1][k];
                    // How strong the frames learned from were, to
                    // judge the foretelling against, and the sum of
                    // the squares of the same, which says how many
                    // frames the sums are really over.
                    self.own[k] += learns * now - fade * self.own[k];
                    self.counted[k] += (learns * now).powi(2) - lasts * self.counted[k];
                }
            }
            Work::Foretell => {
                if from == 0 {
                    // The oldest frame's room becomes this frame's,
                    // and the oldest foretelling's the new one's.
                    side.taken.rotate_left(1);
                    side.foretold.rotate_left(1);
                }
                for k in from / TELLING..(to / TELLING).min(bins) {
                    // What this frame is taken to be: itself, or
                    // where its band struck, what was foretold for
                    // it, so that a note under a strike is carried
                    // through the strike from what it was before.
                    // What was foretold for it is at the end now,
                    // not yet written over.
                    let band = self.band_of[k];
                    let dirty = self.dirty[band];
                    let (now_re, now_im) = if dirty {
                        // Carried longer than any one strike lasts,
                        // it is foretold from its own foretelling
                        // and nothing else, and is let fade: by half
                        // a frame.
                        let keeps = if self.carried[band] > CARRIES {
                            0.5
                        } else {
                            1.0
                        };
                        (
                            keeps * side.foretold[2].re[k],
                            keeps * side.foretold[2].im[k],
                        )
                    } else {
                        (side.re[k], side.im[k])
                    };
                    side.taken[4].re[k] = now_re;
                    side.taken[4].im[k] = now_im;
                    // So much of this frame and so much of the one
                    // before it as would best have foretold the
                    // frames so far: two sums in two unknowns. A
                    // little is added to each frame's strength
                    // first, so that where the two say the same
                    // thing, or nothing, the answer is small and
                    // not wild.
                    let (p0, p1) = (self.with[0][k], self.with[1][k]);
                    let between = self.between[k];
                    let load = SURE * (self.power[0][k] + self.power[1][k]) + NOTHING;
                    let (r0, r1) = (self.power[0][k] + load, self.power[1][k] + load);
                    let det = r0 * r1 - (between.0 * between.0 + between.1 * between.1);
                    // a = (p0 r1 - p1 between*) / det and
                    // b = (p1 r0 - p0 between) / det, `between`
                    // being the nearer frame times the farther
                    // turned back.
                    let a = (
                        (p0.0 * r1 - (p1.0 * between.0 + p1.1 * between.1)) / det,
                        (p0.1 * r1 - (p1.1 * between.0 - p1.0 * between.1)) / det,
                    );
                    let b = (
                        (p1.0 * r0 - (p0.0 * between.0 - p0.1 * between.1)) / det,
                        (p1.1 * r0 - (p0.0 * between.1 + p0.1 * between.0)) / det,
                    );
                    let (was_re, was_im) = (side.taken[3].re[k], side.taken[3].im[k]);
                    let mut re = a.0 * now_re - a.1 * now_im + b.0 * was_re - b.1 * was_im;
                    let mut im = a.0 * now_im + a.1 * now_re + b.0 * was_im + b.1 * was_re;
                    // A bin is never foretold to be louder than the
                    // two frames it is foretold from were together.
                    let most = now_re.hypot(now_im) + was_re.hypot(was_im);
                    let is = re.hypot(im);
                    if is > most {
                        re *= most / is;
                        im *= most / is;
                    }
                    // How much of the frames learned from the sums
                    // account for. Two unknowns fit two frames
                    // whatever they hold, so two over the number of
                    // frames is chance, and is taken off first.
                    // Where what is over is less than half, nothing
                    // is foretold, and all of it from four fifths
                    // up. Noise, and a note that will not hold
                    // still, are left alone, not foretold a little
                    // and wrongly.
                    let told = a.0 * p0.0 + a.1 * p0.1 + b.0 * p1.0 + b.1 * p1.1;
                    let own = self.own[k] + NOTHING;
                    let chance = 2.0 * self.counted[k] / (own * own);
                    let fair = if chance < 1.0 {
                        ((told / own).min(1.0) - chance) / (1.0 - chance)
                    } else {
                        0.0
                    };
                    let trust = ((fair - TRUSTS) / (WHOLLY - TRUSTS)).clamp(0.0, 1.0);
                    side.foretold[2].re[k] = trust * re;
                    side.foretold[2].im[k] = trust * im;
                }
                if to == bins * TELLING {
                    // The foretold frame's bins, whole, for the way
                    // back to sound.
                    for k in 0..bins {
                        side.re[k] = side.foretold[2].re[k];
                        side.im[k] = side.foretold[2].im[k];
                        if k > 0 && k < size / 2 {
                            side.re[size - k] = side.re[k];
                            side.im[size - k] = -side.im[k];
                        }
                    }
                }
            }
            Work::Back => self.fft.part(&mut side.re, &mut side.im, true, from, to),
            Work::Keep => {
                let scale = 1.0 / size as f64;
                for n in from..to {
                    let x = side.re[n] * self.window[n] * scale;
                    if n < hop {
                        side.new_first[n] = x;
                    } else {
                        side.new_second[n - hop] = x;
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::transient::Transients;
    use crate::transient::made::*;

    fn energy(sound: &[f32]) -> f64 {
        sound.iter().map(|x| (*x as f64).powi(2)).sum()
    }

    fn db(ratio: f64) -> f64 {
        10.0 * ratio.max(1e-30).log10()
    }

    // What is left of a sound once what was foretold is taken off,
    // with nothing ever striking.
    fn left(sound: &[f32]) -> Vec<f32> {
        let reading = Transients::new(RATE);
        let centres: [f32; TRANSIENT_BANDS] = std::array::from_fn(|b| reading.centre(b));
        let mut made = Ongoing::new(RATE, &centres, 1, 1);
        sound
            .iter()
            .map(|x| {
                let over = *x as f64 - made.foretold(0);
                made.next(&[*x], &[false; TRANSIENT_BANDS]);
                over as f32
            })
            .collect()
    }

    // A reset must fit in a small buffer, so it empties nothing large
    // at once; and from then on the reading foretells exactly what
    // one made new would, to the bit, on every side, whether the
    // reset came mid-hop or straight after another.
    #[test]
    fn after_a_reset_it_carries_on_as_one_made_new_having_emptied_nothing_at_once() {
        for rate in [48_000.0f32, 96_000.0] {
            let reading = Transients::new(rate);
            let centres: [f32; TRANSIENT_BANDS] = std::array::from_fn(|b| reading.centre(b));
            let n = rate as usize;
            let tone = sine(440.0, 0.3, 2 * n);
            let mut noise = Noise(9);
            let sound: Vec<[f32; 2]> = (0..2 * n)
                .map(|i| {
                    let hiss = 0.05 * noise.next();
                    [tone[i] + hiss, 0.5 * tone[i] - hiss]
                })
                .collect();
            let striking = |i: usize| -> [bool; TRANSIENT_BANDS] {
                std::array::from_fn(|b| (i / 2_500 + b).is_multiple_of(7))
            };
            for (played, again) in [(n / 2 + 333, 0), (n / 3, 700), (n / 2, 5)] {
                let mut made = Ongoing::new(rate, &centres, 2, 2);
                for (i, x) in sound[..played].iter().enumerate() {
                    made.next(x, &striking(i));
                }
                made.reset();
                // Nothing was emptied: the sound heard before is still
                // there, only no longer counted.
                assert!(made.sides[0].heard.iter().any(|x| *x != 0.0));
                for (i, x) in sound[..again].iter().enumerate() {
                    made.next(x, &striking(i));
                }
                if again > 0 {
                    made.reset();
                }
                let mut fresh = Ongoing::new(rate, &centres, 2, 2);
                for (i, x) in sound[n..].iter().enumerate() {
                    for side in 0..2 {
                        assert_eq!(
                            made.foretold(side).to_bits(),
                            fresh.foretold(side).to_bits(),
                            "{rate} Hz, reset after {played} and {again}: side {side} at {i}"
                        );
                    }
                    made.next(x, &striking(i));
                    fresh.next(x, &striking(i));
                }
            }
        }
    }

    #[test]
    fn a_steady_tone_is_foretold() {
        for hz in [55.0, 110.0, 440.0, 1000.0, 3300.0, 10_000.0] {
            let sound = sine(hz, 0.5, 96_000);
            let over = left(&sound);
            let came = db(energy(&over[48_000..]) / energy(&sound[48_000..]));
            assert!(came <= -40.0, "{hz} Hz: {came} dB of it was not foretold");
        }
    }

    #[test]
    fn a_chord_is_foretold() {
        let sound: Vec<f32> = (0..96_000)
            .map(|i| {
                let t = i as f64 / RATE as f64;
                [220.0, 277.18, 329.63, 880.0]
                    .iter()
                    .map(|hz| 0.08 * (2.0 * PI * hz * t).sin())
                    .sum::<f64>() as f32
            })
            .collect();
        let over = left(&sound);
        let came = db(energy(&over[48_000..]) / energy(&sound[48_000..]));
        assert!(came <= -30.0, "{came} dB of the chord was not foretold");
    }

    #[test]
    fn noise_is_not_foretold_and_nothing_is_made_of_it() {
        let mut noise = Noise(5);
        let sound: Vec<f32> = (0..96_000).map(|_| 0.3 * noise.next()).collect();
        let over = left(&sound);
        // What is left is the noise, and no more than a decibel of
        // anything else.
        let came = db(energy(&over[48_000..]) / energy(&sound[48_000..]));
        assert!((-0.5..=1.0).contains(&came), "{came} dB of noise is left");
    }

    // Noise is foretold as nothing at all, not as a little: what is
    // left of it is the noise to within a fifth of a decibel.
    #[test]
    fn nothing_is_made_of_noise() {
        for seed in [5, 6, 7] {
            let mut noise = Noise(seed);
            let sound: Vec<f32> = (0..96_000).map(|_| 0.3 * noise.next()).collect();
            let over = left(&sound);
            let came = db(energy(&over[48_000..]) / energy(&sound[48_000..]));
            assert!(came.abs() <= 0.2, "{came} dB of noise is left");
        }
    }

    // What has only just begun has nothing to be foretold from, and
    // two unknowns will fit one frame of anything. Once that made
    // 4.5 dB more of a noise in its first tenth of a second, and 5 dB
    // more of a note: a frame far louder than what it would be
    // foretold from is now learned from only so far as there was
    // something, and what a fit by chance would account for is taken
    // off before the foretelling is trusted.
    #[test]
    fn nothing_is_made_of_what_has_only_just_begun() {
        let n = 96_000;
        let began = 30_000;
        let tone = sine(528.0, 0.3, n);
        for (name, of_tone) in [("noise", 0.0f32), ("a note", 1.0)] {
            let mut noise = Noise(5);
            let sound: Vec<f32> = (0..n)
                .map(|i| {
                    // Next to nothing first, as a quiet room is.
                    let hiss = noise.next();
                    if i < began {
                        1e-5 * hiss
                    } else {
                        of_tone * tone[i] + (1.0 - of_tone) * 0.3 * hiss + 1e-5 * hiss
                    }
                })
                .collect();
            let over = left(&sound);
            // In stretches of a thirty-second of a second.
            for from in (began..n - 1_500).step_by(1_500) {
                let came =
                    db(energy(&over[from..from + 1_500]) / energy(&sound[from..from + 1_500]));
                assert!(came <= 0.5, "{name}, {from}: {came} dB is left of it");
            }
            // And a note is foretold a fifth of a second in, as it
            // was.
            if of_tone == 1.0 {
                let came = db(energy(&over[began + 9_600..n]) / energy(&sound[began + 9_600..n]));
                assert!(came <= -25.0, "{came} dB of the note was not foretold");
            }
        }
    }

    // A note carried through a strike is what it was before, since
    // nothing is learned while the strike lasts. Carried on and on,
    // through striking that does not stop, it would be foretold from
    // its own foretelling without end, and once ran away. So what is
    // carried fades once it has been carried longer than any one
    // strike lasts.
    #[test]
    fn a_note_under_striking_that_does_not_stop_fades_and_never_grows() {
        let centres = [440.0f32; TRANSIENT_BANDS];
        let mut made = Ongoing::new(RATE, &centres, 1, 1);
        let sound = sine(440.0, 0.25, 192_000);
        let mut told = Vec::new();
        for (i, x) in sound.iter().enumerate() {
            told.push(made.foretold(0));
            // Everything strikes from the second second on.
            made.next(&[*x], &[i >= 96_000; TRANSIENT_BANDS]);
        }
        let most = |from: usize, to: usize| {
            told[from..to]
                .iter()
                .fold(0.0f64, |most, x| most.max(x.abs()))
        };
        assert!(
            most(96_000, 192_000) <= 0.26,
            "it grew to {}",
            most(96_000, 192_000)
        );
        assert!(
            most(144_000, 192_000) <= 0.03,
            "it was still {}",
            most(144_000, 192_000)
        );
    }

    #[test]
    fn a_click_is_not_foretold() {
        let mut sound = sine(440.0, 0.25, 96_000);
        sound[60_000] += 0.8;
        let over = left(&sound);
        assert!((over[60_000] - 0.8).abs() < 0.01, "{}", over[60_000]);
    }

    #[test]
    fn silence_is_foretold_as_silence() {
        let over = left(&vec![0.0f32; 12_000]);
        assert!(over.iter().all(|x| *x == 0.0));
    }
}
