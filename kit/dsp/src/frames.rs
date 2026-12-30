//! Two sounds taken apart into their spectra a frame at a time,
//! changed there, and put back together: the ground a spectral effect
//! stands on. The frames are a Hann window long and start a quarter
//! of a frame apart, the window's root taken on the way in and again
//! on the way out, so what is left alone comes back as it was, and a
//! gain that jumps from one frame to the next is heard as a fade over
//! one.
//!
//! The two sounds share one transform, one as its real part and the
//! other as its imaginary, so two cost hardly more than one. An effect
//! that is steered by a second sound has both at hand; one that has no
//! second sound gives silence, and may put a second sound out.
//!
//! The work of a frame is done in sixteen pieces over the sixteenth of
//! a frame that follows it, which is the price in lateness, and is
//! what keeps a long transform inside a small buffer's time. A long
//! frame's pieces are sliced again, over the samples until the next,
//! which costs no lateness at all.
//!
//! An effect that only reads its spectra and puts nothing back wants
//! `listening`: the way home is left out, which is the half of the work
//! that nobody would hear, and the dearest single piece of it.

use crate::bands::Fft;
use std::ops::Range;

// The pieces a frame's work is cut into: the window, five of the
// transform, the two sounds told apart, what is done to them, the two
// put together, five of the way home, the window again, and one to
// spare.
const PIECES: usize = 16;
const TURNS: usize = 5;
// A piece is done over the samples there are before the next is due,
// this many between one slice of it and the next: the smallest buffer
// anyone plays through, so that none holds two slices.
const SLICE: usize = 16;
// How many frames lie over each sample.
const OVER: usize = 4;

/// The spectra of the two sounds, to be changed where they stand: bin
/// `k` of each is at `k * rate / size` Hz, from nought to half the
/// rate, as real and imaginary parts.
pub struct Spectra<'a> {
    pub first: (&'a mut [f64], &'a mut [f64]),
    pub second: (&'a mut [f64], &'a mut [f64]),
}

#[derive(Clone)]
pub struct Frames {
    size: usize,
    fft: Fft,
    root: Vec<f64>,
    // What came in, and what is owed, each a ring.
    came: [Vec<f32>; 2],
    owed: [Vec<f64>; 2],
    // The frame in hand.
    re: Vec<f64>,
    im: Vec<f64>,
    // Its two spectra, told apart.
    apart: [Vec<f64>; 4],
    at: usize,
    // Where the frame in hand began to be worked on.
    began: Option<usize>,
    // Samples between one slice of a piece and the next, and whether
    // what is heard is put back together.
    slice: usize,
    home: bool,
    // Whether a second sound is listened to beside the first.
    two: bool,
}

impl Frames {
    /// Frames of `size` samples, a power of two and 256 at least.
    /// Allocates.
    pub fn new(size: usize) -> Self {
        Self::made(size, SLICE, true)
    }

    /// The same, only to be read by `listen`: one sound in and none
    /// out. `halvings` is how many times the sound was halved in rate
    /// on its way here, so that no buffer of the host's holds two
    /// slices. Allocates.
    pub fn listening(size: usize, halvings: usize) -> Self {
        Self::made(size, (SLICE >> halvings).max(1), false)
    }

    /// The same for two sounds, only to be read by `listen_to_two`.
    /// Allocates.
    pub fn listening_to_two(size: usize) -> Self {
        Self {
            two: true,
            ..Self::made(size, SLICE, false)
        }
    }

    fn made(size: usize, slice: usize, home: bool) -> Self {
        let size = size.next_power_of_two().max(256);
        let root = (0..size)
            .map(|i| (std::f64::consts::PI * i as f64 / size as f64).sin())
            .collect();
        Self {
            size,
            fft: Fft::new(size),
            root,
            came: std::array::from_fn(|_| vec![0.0; size]),
            owed: std::array::from_fn(|_| vec![0.0; if home { size * 2 } else { 0 }]),
            re: vec![0.0; size],
            im: vec![0.0; size],
            apart: std::array::from_fn(|_| vec![0.0; size / 2 + 1]),
            at: 0,
            began: None,
            slice,
            home,
            two: false,
        }
    }

    /// The size nearest to `ms` long at `rate`, for `new`.
    pub fn size_for(rate: f32, ms: f32) -> usize {
        let want = (rate * ms * 0.001).max(256.0);
        2usize.pow(want.log2().round() as u32)
    }

    pub fn size(&self) -> usize {
        self.size
    }

    /// How many samples there are from one frame to the next.
    pub fn step(&self) -> usize {
        self.size / OVER
    }

    /// How late what comes out is, in samples: a frame, and the
    /// sixteenth of one its work is spread over.
    pub fn delay(&self) -> usize {
        self.size + self.size / PIECES
    }

    pub fn reset(&mut self) {
        self.came.iter_mut().for_each(|c| c.fill(0.0));
        self.owed.iter_mut().for_each(|o| o.fill(0.0));
        self.at = 0;
        self.began = None;
    }

    /// One sample of each sound in, and of each out, `delay()` late.
    /// `change` is called once a frame, with the two spectra of the
    /// frame that ended a few samples before.
    #[inline]
    pub fn next(&mut self, first: f32, second: f32, change: impl FnOnce(Spectra)) -> (f64, f64) {
        let (size, at) = (self.size, self.at);
        // A power of two, so the rings are wrapped by a mask: a
        // remainder for every sample of a frame is a good part of
        // its work.
        self.came[0][at & (size - 1)] = first;
        self.came[1][at & (size - 1)] = second;
        // What is owed for this sample has had every frame added that
        // lies over it, and its place is free for the next time round.
        let place = (at + 2 * size - self.delay()) & (2 * size - 1);
        let out = (
            std::mem::take(&mut self.owed[0][place]),
            std::mem::take(&mut self.owed[1][place]),
        );
        self.turn(true, change);
        out
    }

    /// One sample of the one sound in, for frames made `listening`.
    /// `change` is called as `next` calls it, on the same sample.
    #[inline]
    pub fn listen(&mut self, x: f32, change: impl FnOnce(Spectra)) {
        let place = self.at & (self.size - 1);
        self.came[0][place] = x;
        self.turn(true, change);
    }

    /// One sample of each sound in, for frames made `listening_to_two`.
    /// `change` is called as `next` calls it, on the same sample, or not
    /// at all from the next frame on while not `on`: the sound is kept, so
    /// the first frame once it is has all of its own.
    #[inline]
    pub fn listen_to_two(
        &mut self,
        first: f32,
        second: f32,
        on: bool,
        change: impl FnOnce(Spectra),
    ) {
        let place = self.at & (self.size - 1);
        self.came[0][place] = first;
        self.came[1][place] = second;
        self.turn(on, change);
    }

    // Counts the sample that came, and does what is due on it.
    #[inline]
    fn turn(&mut self, on: bool, change: impl FnOnce(Spectra)) {
        let size = self.size;
        self.at += 1;
        // Rolled over well before it could not count on, by a whole
        // number of rings.
        if self.at >= 4 * size && self.began.is_none() {
            self.at -= 2 * size;
        }
        if on && self.at.is_multiple_of(self.step()) {
            self.began = Some(self.at);
        }
        if let Some(began) = self.began {
            let gone = self.at - began;
            let apace = size / (PIECES * PIECES);
            let slices = (apace / self.slice).max(1);
            if gone.is_multiple_of(apace / slices) {
                let slice = gone / (apace / slices);
                self.work(began, slice / slices, (slice % slices, slices), change);
            }
        }
    }

    // Slice `slice` of `slices` of piece `piece` of the work on the
    // frame that ended at `end`.
    fn work(
        &mut self,
        end: usize,
        piece: usize,
        (slice, slices): (usize, usize),
        change: impl FnOnce(Spectra),
    ) {
        let size = self.size;
        let steps = self.fft.steps();
        // This slice of something `all` long.
        let of = |all: usize| all * slice / slices..all * (slice + 1) / slices;
        let turn = |turn: usize| {
            let from = steps * turn / TURNS;
            let here = of(steps * (turn + 1) / TURNS - from);
            (from + here.start, from + here.end)
        };
        match piece {
            // The oldest first: its place in the ring is the next to be
            // written over, sixteen samples a slice, and a slice reads
            // far more than that.
            0 if !self.home && !self.two => {
                for i in of(size) {
                    let from = (end + i) & (size - 1);
                    self.re[i] = self.came[0][from] as f64 * self.root[i];
                    self.im[i] = 0.0;
                }
            }
            0 => {
                for i in of(size) {
                    let from = (end + i) & (size - 1);
                    self.re[i] = self.came[0][from] as f64 * self.root[i];
                    self.im[i] = self.came[1][from] as f64 * self.root[i];
                }
            }
            1..=TURNS => {
                let (from, to) = turn(piece - 1);
                self.fft.part(&mut self.re, &mut self.im, false, from, to);
            }
            6 => self.tell_apart(of(size / 2 + 1)),
            // The plugin's own, and whole: it is given the frame once.
            7 if slice > 0 => {}
            7 => {
                let [ar, ai, br, bi] = &mut self.apart;
                change(Spectra {
                    first: (ar, ai),
                    second: (br, bi),
                });
                if !self.home {
                    self.began = None;
                }
            }
            8 => self.put_together(of(size / 2 + 1)),
            9..=13 => {
                let (from, to) = turn(piece - 9);
                self.fft.part(&mut self.re, &mut self.im, true, from, to);
            }
            14 => {
                // The way home is unscaled, and the windows over a
                // sample add up to half as many as there are frames.
                let scale = 2.0 / (OVER * size) as f64;
                for i in of(size) {
                    let to = (end + size + i) & (2 * size - 1);
                    let gain = self.root[i] * scale;
                    self.owed[0][to] += self.re[i] * gain;
                    self.owed[1][to] += self.im[i] * gain;
                }
            }
            _ => self.began = None,
        }
    }

    // Two real sounds in one transform: each is the half of it that
    // mirrors itself the way its own kind does.
    fn tell_apart(&mut self, bins: Range<usize>) {
        let size = self.size;
        let [ar, ai, br, bi] = &mut self.apart;
        for k in bins {
            let j = (size - k) & (size - 1);
            let (r, i, s, t) = (self.re[k], self.im[k], self.re[j], self.im[j]);
            (ar[k], ai[k]) = ((r + s) * 0.5, (i - t) * 0.5);
            (br[k], bi[k]) = ((i + t) * 0.5, (s - r) * 0.5);
        }
    }

    fn put_together(&mut self, bins: Range<usize>) {
        let size = self.size;
        let [ar, ai, br, bi] = &mut self.apart;
        // The two ends have no imaginary part in a real sound.
        for end in [0, size / 2] {
            (ai[end], bi[end]) = (0.0, 0.0);
        }
        for k in bins {
            let j = (size - k) & (size - 1);
            (self.re[j], self.im[j]) = (ar[k] + bi[k], br[k] - ai[k]);
            (self.re[k], self.im[k]) = (ar[k] - bi[k], ai[k] + br[k]);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn noise(seed: u64, n: usize) -> Vec<f32> {
        let mut state = seed;
        (0..n)
            .map(|_| {
                state = state
                    .wrapping_mul(6_364_136_223_846_793_005)
                    .wrapping_add(1_442_695_040_888_963_407);
                ((state >> 40) as f32 / (1u64 << 23) as f32 - 1.0) * 0.5
            })
            .collect()
    }

    fn through(
        frames: &mut Frames,
        a: &[f32],
        b: &[f32],
        mut change: impl FnMut(Spectra),
    ) -> (Vec<f64>, Vec<f64>) {
        a.iter()
            .zip(b)
            .map(|(&a, &b)| frames.next(a, b, &mut change))
            .unzip()
    }

    // How far `out` is from `want`, `late` samples on, past the first
    // frame.
    fn off(out: &[f64], want: &[f32], late: usize) -> f64 {
        (late..out.len())
            .map(|i| (out[i] - want[i - late] as f64).abs())
            .fold(0.0, f64::max)
    }

    #[test]
    fn left_alone_both_sounds_come_back_as_they_were_as_late_as_it_says() {
        for size in [256, 512, 2048, 8192, 16_384] {
            let (a, b) = (noise(1, size * 14), noise(2, size * 14));
            let mut frames = Frames::new(size);
            let (x, y) = through(&mut frames, &a, &b, |_| {});
            let late = frames.delay();
            assert!(off(&x, &a, late) < 1e-9, "{size}: {}", off(&x, &a, late));
            assert!(off(&y, &b, late) < 1e-9, "{size}: {}", off(&y, &b, late));
        }
    }

    #[test]
    fn what_is_done_to_one_sound_is_not_heard_in_the_other() {
        let (a, b) = (noise(3, 16_384), noise(4, 16_384));
        let mut frames = Frames::new(1024);
        let (x, y) = through(&mut frames, &a, &b, |s| {
            s.first.0.fill(0.0);
            s.first.1.fill(0.0);
        });
        assert!(x.iter().all(|x| x.abs() < 1e-12));
        assert!(off(&y, &b, frames.delay()) < 1e-9);
    }

    #[test]
    fn a_bin_is_the_pitch_it_says_and_taking_it_out_takes_the_tone_out() {
        let (rate, size, bin) = (48_000.0, 2048usize, 40usize);
        let hz = bin as f64 * rate / size as f64;
        let tone: Vec<f32> = (0..size * 10)
            .map(|i| (std::f64::consts::TAU * hz * i as f64 / rate).sin() as f32)
            .collect();
        let silence = vec![0.0; tone.len()];
        let mut frames = Frames::new(size);
        let mut most = 0;
        let (x, _) = through(&mut frames, &tone, &silence, |s| {
            let size_of = |k: usize| s.first.0[k].hypot(s.first.1[k]);
            most = (0..s.first.0.len())
                .max_by(|&a, &b| size_of(a).total_cmp(&size_of(b)))
                .unwrap_or(0);
            for k in bin - 8..=bin + 8 {
                (s.first.0[k], s.first.1[k]) = (0.0, 0.0);
            }
        });
        assert_eq!(most, bin);
        // The window's root reaches further to either side than the
        // window does: eight bins is where it is 40 dB down.
        let left = x[size * 4..].iter().fold(0.0f64, |m, x| m.max(x.abs()));
        assert!(left < 0.01, "{left} of the tone is left");
    }

    // The frames start where they start whatever was played before,
    // and a reset is a new start.
    #[test]
    fn after_a_reset_it_is_as_it_was_when_made() {
        let (a, b) = (noise(5, 9000), noise(6, 9000));
        let halve = |s: Spectra| s.first.0.iter_mut().for_each(|r| *r *= 0.5);
        let mut frames = Frames::new(512);
        let first = through(&mut frames, &a, &b, halve);
        frames.reset();
        assert!(first == through(&mut frames, &a, &b, halve));
    }

    #[test]
    fn the_size_is_the_power_of_two_nearest_the_time_asked_for() {
        let cases = [
            (44_100.0, 2048),
            (48_000.0, 2048),
            (96_000.0, 4096),
            (192_000.0, 8192),
            (1_000.0, 256),
        ];
        for (rate, want) in cases {
            assert_eq!(Frames::size_for(rate, 43.0), want, "{rate}");
        }
    }

    // A frame of two long transforms done at once would be most of a
    // buffer of sixteen: no one sample is to carry more than a few
    // pieces of it.
    #[test]
    fn a_frames_work_is_done_in_pieces_before_the_next_is_due() {
        for size in [256, 2048, 8192] {
            let frames = Frames::new(size);
            assert!(size / PIECES < frames.step(), "{size}");
            let (most, steps) = (frames.fft.steps() / TURNS, frames.fft.steps());
            assert!(most * 4 < steps, "{size}: {most} of {steps} in one");
        }
    }

    // Nothing an ear reads may move, by a bit or by a sample, for being
    // read without the half of the work it does not use.
    #[test]
    fn listened_to_it_reads_what_it_would_have_on_the_same_sample() {
        for (size, halvings) in [(256, 0), (2048, 1), (4096, 0), (4096, 2), (16_384, 3)] {
            let sound = noise(9, size * 9 + 77);
            let read = |s: Spectra| (s.first.0.to_vec(), s.first.1.to_vec());
            let (mut whole, mut ear) = (Frames::new(size), Frames::listening(size, halvings));
            let mut frames = 0;
            for (i, &x) in sound.iter().enumerate() {
                let (mut a, mut b) = (None, None);
                whole.next(x, 0.0, |s| a = Some(read(s)));
                ear.listen(x, |s| b = Some(read(s)));
                assert!(a == b, "{size}, {halvings}: sample {i}");
                frames += usize::from(a.is_some());
            }
            assert!(frames > 30, "{size}: {frames} frames");
        }
    }

    // Its rate halved twice, sixteen samples of a host's buffer are four
    // of these: each piece is then done in four.
    #[test]
    fn listened_to_at_a_lower_rate_its_pieces_are_as_much_smaller() {
        for (halvings, slices) in [(0, 1), (1, 2), (2, 4)] {
            let size = 4096;
            let sound = noise(10, size * 3);
            let mut frames = Frames::listening(size, halvings);
            let mut worked = 0;
            for (i, &x) in sound.iter().enumerate() {
                let was = (i >= size * 2 && i < size * 9 / 4).then(|| frames.re.clone());
                frames.listen(x, |_| {});
                worked += usize::from(was.is_some_and(|was| was != frames.re));
            }
            // The window and the way there, and nothing of the way back.
            assert_eq!(worked, (1 + TURNS) * slices, "{halvings} halvings");
        }
    }

    // At 192 kHz a frame is so long that a piece of it done at once is
    // most of a buffer of sixteen, and there are 64 samples to do it in.
    #[test]
    fn a_long_frames_pieces_are_themselves_done_a_part_at_a_time() {
        let size = 16_384;
        let (a, b) = (noise(7, size * 3), noise(8, size * 3));
        let mut frames = Frames::new(size);
        // How many samples of a frame's step the frame in hand is worked
        // on in: twelve of its pieces touch it.
        let mut worked = 0;
        for (i, (&a, &b)) in a.iter().zip(&b).enumerate() {
            let was = (i >= size * 2 && i < size * 9 / 4).then(|| frames.re.clone());
            frames.next(a, b, |_| {});
            worked += usize::from(was.is_some_and(|was| was != frames.re));
        }
        assert!(worked >= 12 * 4, "in {worked} samples");
    }
}
