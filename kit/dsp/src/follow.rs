//! What an effect follows, for one that is worked by a sound and not
//! only by its settings: a compressor's detector, by another name.
//! It takes the pair that is followed (the sound's own or the track
//! routed to the sidechain, which is the plugin's to choose) and
//! gives back the part of it the effect is to listen to: all of it,
//! its middle or its sides, between two pitches.
//!
//! Nothing here touches the sound that goes out. It shapes only what
//! the effect hears, so it adds no delay to anything, and a step in
//! an edge is a step in what is followed and not in what is heard.
//!
//! Each edge is 24 dB an octave, two of `Svf` in a row with the
//! resonances Butterworth gives them, so the edge is flat up to its
//! corner and 3 dB down at it. Their memory is in doubles
//! (`docs/quality.md`, "Doubles"). An edge at its end of the range is
//! not there at all: at rest what comes out is what went in, to the
//! bit.

use crate::Svf;

/// All of what is followed: each side hears its own.
pub const OF_STEREO: usize = 0;
/// Its middle: both sides hear the same.
pub const OF_MIDDLE: usize = 1;
/// Its sides: what the left has that the right has not.
pub const OF_SIDES: usize = 2;

/// The lowest the low edge goes, where it is off.
pub const FOLLOW_FROM: f32 = 20.0;
/// The highest the high edge goes, where it is off.
pub const FOLLOW_TO: f32 = 20_000.0;

// The two resonances of a fourth order Butterworth filter.
const TURNS: [f32; 2] = [0.541_196_1, 1.306_563];

/// One sample of what is followed.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Followed {
    /// What each side follows. With the middle chosen they are the
    /// same, and with the sides the right is the left upside down:
    /// played, it is that half alone, which is what Hear plays.
    pub left: f32,
    pub right: f32,
    /// For an effect that follows one sound: the middle of the pair,
    /// or with the sides chosen, the sides.
    pub one: f32,
    /// `one` before the edges, for a picture of what there is to
    /// choose from.
    pub raw: f32,
}

#[derive(Debug, Clone, Copy)]
struct Edges {
    low: [Svf; 2],
    high: [Svf; 2],
}

impl Edges {
    fn new(rate: f32) -> Self {
        Self {
            low: [Svf::new(rate); 2],
            high: [Svf::new(rate); 2],
        }
    }

    fn reset(&mut self) {
        self.low
            .iter_mut()
            .chain(&mut self.high)
            .for_each(Svf::reset);
    }

    #[inline]
    fn next(&mut self, x: f32, cut_low: bool, cut_high: bool) -> f32 {
        let x = match cut_low {
            true => self.low.iter_mut().fold(x, |x, svf| svf.next(x).high),
            false => x,
        };
        match cut_high {
            true => self.high.iter_mut().fold(x, |x, svf| svf.next(x).low),
            false => x,
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub struct Follow {
    of: usize,
    cut_low: bool,
    cut_high: bool,
    edges: [Edges; 2],
}

impl Follow {
    pub fn new(rate: f32) -> Self {
        Self {
            of: OF_STEREO,
            cut_low: false,
            cut_high: false,
            edges: [Edges::new(rate); 2],
        }
    }

    pub fn reset(&mut self) {
        self.edges.iter_mut().for_each(Edges::reset);
    }

    /// Which part is followed (`OF_STEREO`, `OF_MIDDLE`, `OF_SIDES`)
    /// and between which pitches. Once a block is often enough. The
    /// high edge is never under the low one.
    pub fn set(&mut self, of: usize, from_hz: f32, to_hz: f32) {
        let of = of.min(OF_SIDES);
        let (cut_low, cut_high) = (from_hz > FOLLOW_FROM, to_hz < FOLLOW_TO);
        // An edge that was away comes back with nothing remembered,
        // and so does the second side when it is wanted again.
        if (of == OF_STEREO) != (self.of == OF_STEREO) {
            self.edges[1].reset();
        }
        if cut_low && !self.cut_low {
            self.edges
                .iter_mut()
                .for_each(|e| e.low.iter_mut().for_each(Svf::reset));
        }
        if cut_high && !self.cut_high {
            self.edges
                .iter_mut()
                .for_each(|e| e.high.iter_mut().for_each(Svf::reset));
        }
        (self.of, self.cut_low, self.cut_high) = (of, cut_low, cut_high);
        let to_hz = to_hz.max(from_hz);
        for edges in &mut self.edges {
            for (k, q) in TURNS.iter().enumerate() {
                edges.low[k].set(from_hz, *q);
                edges.high[k].set(to_hz, *q);
            }
        }
    }

    /// One sample of the pair that is followed, in; the part of it
    /// the effect is to listen to, out. Both sides go through the
    /// same edges, so neither is late on the other.
    #[inline]
    pub fn next(&mut self, left: f32, right: f32) -> Followed {
        let (low, high) = (self.cut_low, self.cut_high);
        let (mid, side) = ((left + right) * 0.5, (left - right) * 0.5);
        match self.of {
            OF_STEREO => {
                let left = self.edges[0].next(left, low, high);
                let right = self.edges[1].next(right, low, high);
                Followed {
                    left,
                    right,
                    one: (left + right) * 0.5,
                    raw: mid,
                }
            }
            OF_MIDDLE => {
                let one = self.edges[0].next(mid, low, high);
                Followed {
                    left: one,
                    right: one,
                    one,
                    raw: mid,
                }
            }
            _ => {
                let one = self.edges[0].next(side, low, high);
                Followed {
                    left: one,
                    right: -one,
                    one,
                    raw: side,
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::f32::consts::TAU;

    const RATE: f32 = 48_000.0;

    // A sound with something in both halves that are not alike.
    fn pair(i: usize) -> (f32, f32) {
        let t = i as f32 / RATE;
        (
            0.5 * (TAU * 220.0 * t).sin() + 0.2 * (TAU * 3100.0 * t).sin(),
            0.4 * (TAU * 330.0 * t).sin() - 0.1 * (TAU * 90.0 * t).sin(),
        )
    }

    // How loud a note at `hz` comes out of the edges, in dB against
    // how it went in.
    fn passed(from: f32, to: f32, hz: f32, rate: f32) -> f32 {
        let mut follow = Follow::new(rate);
        follow.set(OF_MIDDLE, from, to);
        let n = rate as usize;
        let peak = (0..n)
            .map(|i| {
                let x = (TAU * hz * i as f32 / rate).sin();
                (i, follow.next(x, x).one.abs())
            })
            .filter(|(i, _)| *i > n / 2)
            .fold(0.0f32, |a, (_, v)| a.max(v));
        20.0 * peak.log10()
    }

    #[test]
    fn at_rest_what_is_followed_is_what_went_in_to_the_bit() {
        let mut follow = Follow::new(RATE);
        follow.set(OF_STEREO, FOLLOW_FROM, FOLLOW_TO);
        for i in 0..4800 {
            let (l, r) = pair(i);
            let heard = follow.next(l, r);
            assert_eq!(
                (heard.left.to_bits(), heard.right.to_bits()),
                (l.to_bits(), r.to_bits())
            );
            assert_eq!(heard.one, (l + r) * 0.5);
        }
    }

    #[test]
    fn the_middle_and_the_sides_are_the_halves_of_the_pair() {
        let (mut middle, mut sides) = (Follow::new(RATE), Follow::new(RATE));
        middle.set(OF_MIDDLE, FOLLOW_FROM, FOLLOW_TO);
        sides.set(OF_SIDES, FOLLOW_FROM, FOLLOW_TO);
        for i in 0..4800 {
            let (l, r) = pair(i);
            let (m, s) = (middle.next(l, r), sides.next(l, r));
            assert_eq!(
                (m.left, m.right, m.one),
                ((l + r) * 0.5, (l + r) * 0.5, (l + r) * 0.5)
            );
            assert_eq!(
                (s.left, s.right, s.one),
                ((l - r) * 0.5, (r - l) * 0.5, (l - r) * 0.5)
            );
            // Played, the two of them are the pair again.
            assert!((m.left + s.left - l).abs() < 1e-6);
            assert!((m.right + s.right - r).abs() < 1e-6);
            assert_eq!((m.raw, s.raw), (m.one, s.one));
        }
    }

    #[test]
    fn each_edge_falls_24_db_an_octave_and_is_flat_up_to_its_corner() {
        for rate in [44_100.0, 48_000.0, 96_000.0] {
            // The low edge at 400 Hz: 3 dB down at it, 24 an octave
            // under, 48 two under, and nothing lost an octave over.
            let low = |hz| passed(400.0, FOLLOW_TO, hz, rate);
            assert!((low(400.0) + 3.0).abs() < 0.2, "{rate}: {}", low(400.0));
            assert!((low(200.0) + 24.1).abs() < 0.5, "{rate}: {}", low(200.0));
            assert!((low(100.0) + 48.2).abs() < 1.0, "{rate}: {}", low(100.0));
            assert!(low(800.0).abs() < 0.3, "{rate}: {}", low(800.0));
            // The high edge at 2 kHz, the same the other way.
            let high = |hz| passed(FOLLOW_FROM, 2000.0, hz, rate);
            assert!((high(2000.0) + 3.0).abs() < 0.2, "{rate}: {}", high(2000.0));
            assert!(
                (high(4000.0) + 24.1).abs() < 1.0,
                "{rate}: {}",
                high(4000.0)
            );
            assert!(high(1000.0).abs() < 0.3, "{rate}: {}", high(1000.0));
        }
    }

    #[test]
    fn between_two_edges_only_what_is_between_them_is_followed() {
        let band = |hz| passed(1000.0, 4000.0, hz, RATE);
        assert!(band(2000.0).abs() < 0.6, "{}", band(2000.0));
        assert!(band(100.0) < -70.0, "{}", band(100.0));
        assert!(band(16_000.0) < -40.0, "{}", band(16_000.0));
    }

    #[test]
    fn both_sides_go_through_the_same_edges() {
        let mut follow = Follow::new(RATE);
        follow.set(OF_STEREO, 300.0, 5000.0);
        for i in 0..9600 {
            let (x, _) = pair(i);
            let heard = follow.next(x, x);
            assert_eq!(heard.left.to_bits(), heard.right.to_bits(), "sample {i}");
        }
    }

    #[test]
    fn a_high_edge_under_the_low_one_is_held_at_it() {
        let mut follow = Follow::new(RATE);
        follow.set(OF_MIDDLE, 2000.0, 200.0);
        let loudest = (0..48_000)
            .map(|i| {
                let x = (TAU * 2000.0 * i as f32 / RATE).sin();
                follow.next(x, x).one.abs()
            })
            .fold(0.0f32, f32::max);
        // Both corners at 2 kHz: 6 dB down there, and finite.
        assert!(
            loudest.is_finite() && loudest > 0.4 && loudest < 0.6,
            "{loudest}"
        );
    }

    #[test]
    fn an_edge_put_back_starts_with_nothing_remembered() {
        let mut follow = Follow::new(RATE);
        follow.set(OF_MIDDLE, 200.0, FOLLOW_TO);
        (0..4800).for_each(|_| {
            follow.next(1.0, 1.0);
        });
        follow.set(OF_MIDDLE, FOLLOW_FROM, FOLLOW_TO);
        follow.set(OF_MIDDLE, 200.0, FOLLOW_TO);
        let mut fresh = Follow::new(RATE);
        fresh.set(OF_MIDDLE, 200.0, FOLLOW_TO);
        for i in 0..480 {
            let (l, r) = pair(i);
            assert_eq!(follow.next(l, r), fresh.next(l, r), "sample {i}");
        }
    }

    #[test]
    fn a_low_edge_at_a_high_rate_adds_no_hiss_to_what_is_followed() {
        // A 40 Hz note through a high edge at 200 Hz at 192 kHz: in
        // singles the edges' memory left hiss 110 dB under the note.
        // The measure itself stops at the curve of the note, so it
        // is held to what the note alone measures.
        let mut follow = Follow::new(192_000.0);
        follow.set(OF_MIDDLE, FOLLOW_FROM, 200.0);
        let under = crate::hiss(192_000.0, 40.0, 0.5, |x| follow.next(x, x).one);
        let alone = crate::hiss(192_000.0, 40.0, 0.5, |x| x);
        assert!(
            alone < -120.0 && under < alone + 0.5,
            "{under} dB, alone {alone}"
        );
    }
}
