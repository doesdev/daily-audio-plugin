//! What an effect follows, for one that is worked by a sound and not
//! only by its settings: a compressor's detector, by another name.
//! It takes the pair that is followed (the sound's own or the track
//! routed to the sidechain, which is the plugin's to choose) and
//! gives back the part of it the effect is to listen to: all of it,
//! its middle, its sides, its left or its right, between two pitches.
//!
//! Nothing here touches the sound that goes out. It shapes only what
//! the effect hears, so it adds no delay to anything, and a step in
//! an edge is a step in what is followed and not in what is heard.
//!
//! In front of all of it a person may put bands of the kit's own
//! equaliser, each on the whole pair or a part of it: steeper cuts, a
//! dip where a cymbal is, a lift where a kick is.
//!
//! Each edge is 24 dB an octave, two of `Svf` in a row with the
//! resonances Butterworth gives them, so the edge is flat up to its
//! corner and 3 dB down at it. Their memory is in doubles
//! (`docs/quality.md`, "Doubles"). An edge at its end of the range is
//! not there at all: at rest what comes out is what went in, to the
//! bit.

use crate::{Eq, EqBand, EqPlace, Svf};

/// All of what is followed: each side hears its own.
pub const OF_STEREO: usize = 0;
/// Its middle: both sides hear the same.
pub const OF_MIDDLE: usize = 1;
/// Its sides: what the left has that the right has not.
pub const OF_SIDES: usize = 2;
/// Its left alone, at its own level: both sides hear the same.
pub const OF_LEFT: usize = 3;
/// Its right alone.
pub const OF_RIGHT: usize = 4;

/// The lowest the low edge goes, where it is off.
pub const FOLLOW_FROM: f32 = 20.0;
/// The highest the high edge goes, where it is off.
pub const FOLLOW_TO: f32 = 20_000.0;

// The two resonances of a fourth order Butterworth filter.
const TURNS: [f32; 2] = [0.541_196_1, 1.306_563];

/// How many bands may go in front of what is followed.
pub const FOLLOW_BANDS: usize = 6;

/// The bands in front of what is followed, and which of them the
/// person wants to hear by itself, if any, counted from nought.
#[derive(Debug, Clone, Copy, Default)]
pub struct FollowBands {
    pub bands: [EqBand; FOLLOW_BANDS],
    pub alone: Option<usize>,
}

/// One sample of what is followed.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Followed {
    /// What each side follows. With the middle, the left or the right
    /// chosen they are the same, and with the sides the right is the left upside down:
    /// played, it is that half alone, which is what Hear plays.
    pub left: f32,
    pub right: f32,
    /// For an effect that follows one sound: the middle of the pair,
    /// or the part of it chosen.
    pub one: f32,
    /// `one` before the edges and the bands, for a picture of what there is to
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

// How long bands may still be on their way out once all are off, in
// seconds: the equaliser eases a move in 20 ms.
const LEAVING: f32 = 0.1;

pub struct Follow {
    of: usize,
    cut_low: bool,
    cut_high: bool,
    edges: [Edges; 2],
    bands: Eq,
    // Samples the bands are still wanted for: for good while one is on.
    shaped: Option<u32>,
    leaving: u32,
    // Whether anything has gone through since it was set back.
    begun: bool,
    // One of the bands is heard by itself, and works on one part of the
    // pair only: it is that part that is played, whatever is followed.
    on_a_part: bool,
}

impl Follow {
    pub fn new(rate: f32) -> Self {
        Self {
            of: OF_STEREO,
            cut_low: false,
            cut_high: false,
            edges: [Edges::new(rate); 2],
            bands: Eq::new(rate),
            shaped: Some(0),
            leaving: (rate * LEAVING) as u32,
            begun: false,
            on_a_part: false,
        }
    }

    pub fn reset(&mut self) {
        self.edges.iter_mut().for_each(Edges::reset);
        self.bands.reset();
        self.begun = false;
    }

    /// The bands in front of what is followed. Once a block, with all
    /// of them each time (`kit::Block::followed_bands`). With none on
    /// there is nothing there, and it costs nothing.
    ///
    /// With one to be heard alone, what is followed is the sound after
    /// all of them through a window at that band's pitch, as
    /// `Eq::hear` gives it, on or off, for as long as it is asked for:
    /// what Hear plays, and so what works the effect meanwhile.
    pub fn shape(&mut self, with: &FollowBands) {
        for (n, band) in with.bands.iter().enumerate() {
            self.bands.set(n, band);
        }
        let alone = with.alone.filter(|n| *n < FOLLOW_BANDS);
        self.bands.hear(alone);
        self.on_a_part = alone.is_some_and(|n| with.bands[n].place != EqPlace::Stereo);
        let on = alone.is_some() || with.bands.iter().any(|band| band.on);
        self.shaped = match (on, self.shaped) {
            (true, _) => None,
            (false, None) if self.begun => Some(self.leaving),
            (false, None) => Some(0),
            (false, left) => left,
        };
        // Nothing has been heard yet, so there is nothing to ease from.
        if on && !self.begun {
            self.bands.settle();
        }
    }

    // The pair through the bands, if there are any.
    #[inline]
    fn shaped(&mut self, left: f32, right: f32) -> (f32, f32) {
        self.begun = true;
        match &mut self.shaped {
            Some(0) => return (left, right),
            Some(more) => {
                *more -= 1;
                if *more == 0 {
                    self.bands.reset();
                    return (left, right);
                }
            }
            None => {}
        }
        self.bands.next(left, right)
    }

    /// Which part is followed (`OF_STEREO`, `OF_MIDDLE`, `OF_SIDES`,
    /// `OF_LEFT`, `OF_RIGHT`) and between which pitches. Once a block is often enough. The
    /// high edge is never under the low one.
    pub fn set(&mut self, of: usize, from_hz: f32, to_hz: f32) {
        let of = match self.on_a_part {
            true => OF_STEREO,
            false => of.min(OF_RIGHT),
        };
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
        let halves = |l: f32, r: f32| ((l + r) * 0.5, (l - r) * 0.5);
        let (raw_left, raw_right) = (left, right);
        let (raw_mid, raw_side) = halves(left, right);
        let (left, right) = self.shaped(left, right);
        let (mid, side) = halves(left, right);
        match self.of {
            OF_STEREO => {
                let left = self.edges[0].next(left, low, high);
                let right = self.edges[1].next(right, low, high);
                Followed {
                    left,
                    right,
                    one: (left + right) * 0.5,
                    raw: raw_mid,
                }
            }
            OF_MIDDLE | OF_LEFT | OF_RIGHT => {
                let (x, raw) = match self.of {
                    OF_LEFT => (left, raw_left),
                    OF_RIGHT => (right, raw_right),
                    _ => (mid, raw_mid),
                };
                let one = self.edges[0].next(x, low, high);
                Followed {
                    left: one,
                    right: one,
                    one,
                    raw,
                }
            }
            _ => {
                let one = self.edges[0].next(side, low, high);
                Followed {
                    left: one,
                    right: -one,
                    one,
                    raw: raw_side,
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{EQ_WALL, EqPlace as Place, EqShape as Shape};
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

    fn band(shape: Shape, hz: f32, gain_db: f32) -> EqBand {
        EqBand {
            on: true,
            shape,
            hz,
            gain_db,
            ..EqBand::default()
        }
    }

    fn with(bands: &[EqBand]) -> FollowBands {
        let mut all = FollowBands::default();
        all.bands[..bands.len()].copy_from_slice(bands);
        all
    }

    // How loud a note at `hz` is played on each side with the first of
    // `bands` heard alone and `of` followed, in dB against how it went
    // in: on the left as it is, and on the right `right` times that.
    fn alone(bands: &[EqBand], of: usize, hz: f32, right: f32) -> [f32; 2] {
        let mut follow = Follow::new(RATE);
        let mut power = [0.0f32; 2];
        for i in 0..48_000 {
            if i % 256 == 0 {
                follow.shape(&FollowBands {
                    alone: Some(0),
                    ..with(bands)
                });
                follow.set(of, FOLLOW_FROM, FOLLOW_TO);
            }
            let x = (TAU * (hz * i as f32 / RATE).fract()).sin();
            let heard = follow.next(x, x * right);
            if i > 24_000 {
                power[0] += heard.left.powi(2);
                power[1] += heard.right.powi(2);
            }
        }
        power.map(|p| 10.0 * (p / 12_000.0).max(1e-12).log10())
    }

    #[test]
    fn one_band_heard_alone_is_what_is_at_its_pitch_and_no_more() {
        let bell = EqBand {
            q: 2.0,
            ..band(Shape::Bell, 1000.0, 0.0)
        };
        let off = EqBand { on: false, ..bell };
        for bands in [[bell], [off]] {
            let [at, _] = alone(&bands, OF_STEREO, 1000.0, 1.0);
            let [low, _] = alone(&bands, OF_STEREO, 100.0, 1.0);
            let [high, _] = alone(&bands, OF_STEREO, 10_000.0, 1.0);
            assert!(at.abs() < 0.1, "at its pitch {at:.2} dB");
            assert!(low < -20.0 && high < -20.0, "{low:.1} and {high:.1} dB");
        }
        // With what it does to the sound in it, and what the others do.
        let lifted = [
            EqBand {
                gain_db: 6.0,
                ..bell
            },
            band(Shape::Bell, 1000.0, 3.0),
        ];
        let [at, _] = alone(&lifted, OF_STEREO, 1000.0, 1.0);
        assert!((at - 9.0).abs() < 0.2, "{at:.2} dB");
    }

    #[test]
    fn a_band_on_one_part_is_heard_as_that_part_whatever_is_followed() {
        let on = |place| {
            [EqBand {
                place,
                ..band(Shape::Bell, 1000.0, 0.0)
            }]
        };
        for of in [OF_STEREO, OF_MIDDLE, OF_SIDES, OF_LEFT] {
            // A note on the right alone is all of a band on the right,
            // and nothing of one on the left.
            let mut follow = Follow::new(RATE);
            let mut played = [0.0f32; 2];
            for (n, place) in [EqPlace::Right, EqPlace::Left].into_iter().enumerate() {
                for i in 0..24_000 {
                    if i % 256 == 0 {
                        follow.shape(&FollowBands {
                            alone: Some(0),
                            ..with(&on(place))
                        });
                        follow.set(of, FOLLOW_FROM, FOLLOW_TO);
                    }
                    let x = (TAU * (1000.0 * i as f32 / RATE).fract()).sin();
                    let heard = follow.next(0.0, x);
                    if i > 12_000 {
                        played[n] = played[n].max(heard.left.abs()).max(heard.right.abs());
                    }
                }
            }
            assert!(played[0] > 0.7, "following {of}: {}", played[0]);
            assert!(played[1] < 1e-3, "following {of}: {}", played[1]);
        }
        // One on both sides leaves the part that is followed to be it.
        let [left, right] = alone(&on(EqPlace::Stereo), OF_LEFT, 1000.0, 0.0);
        assert!(left.abs() < 0.1 && right.abs() < 0.1, "{left} and {right}");
    }

    #[test]
    fn a_band_let_go_again_leaves_what_went_in_to_the_bit_and_no_step() {
        let mut follow = Follow::new(RATE);
        let off = EqBand {
            on: false,
            ..band(Shape::Bell, 200.0, 12.0)
        };
        let (mut last, mut step) = (0.0f32, 0.0f32);
        for i in 0..48_000 {
            if i % 256 == 0 {
                follow.shape(&FollowBands {
                    alone: (9_600..24_000).contains(&i).then_some(0),
                    ..with(&[off])
                });
                follow.set(OF_STEREO, FOLLOW_FROM, FOLLOW_TO);
            }
            let x = 0.1 * (TAU * 200.0 * i as f32 / RATE).sin();
            let heard = follow.next(x, x);
            if !(9_600..30_000).contains(&i) {
                assert_eq!(heard.left.to_bits(), x.to_bits(), "at {i}");
            }
            step = step.max((heard.left - last).abs());
            last = heard.left;
        }
        // The note itself moves 0.0026 a sample.
        assert!(step < 0.004, "{step}");
    }

    // How loud a note comes out with `bands` in front, in dB against
    // how it went in, all of it in the middle or all on the sides.
    fn shaped(bands: &[EqBand], of: usize, hz: f32) -> f32 {
        let mut follow = Follow::new(RATE);
        follow.set(of, FOLLOW_FROM, FOLLOW_TO);
        let up = if of == OF_SIDES { -1.0 } else { 1.0 };
        let power = (0..48_000)
            .map(|i| {
                if i % 256 == 0 {
                    follow.shape(&with(bands));
                }
                // In doubles: in singles the note's own turns are out
                // by enough to be heard over what a steep cut leaves.
                let turns = f64::from(hz) * i as f64 / f64::from(RATE);
                let x = (std::f64::consts::TAU * turns.fract()).sin() as f32;
                (i, follow.next(x, x * up))
            })
            .filter(|(i, _)| *i > 24_000)
            .fold(0.0f64, |a, (_, heard)| a + f64::from(heard.one).powi(2));
        // A note as loud as it went in has half its peak squared.
        10.0 * (power / 12_000.0).log10() as f32
    }

    #[test]
    fn bands_in_front_shape_what_is_followed_and_each_its_own_part() {
        let cut = EqBand {
            slope: 96,
            ..band(Shape::LowCut, 400.0, 0.0)
        };
        let lift = band(Shape::Bell, 3000.0, 9.0);
        let sides = EqBand {
            place: Place::Side,
            ..band(Shape::Bell, 3000.0, -12.0)
        };
        let cases = [
            // Four times as steep as an edge.
            (OF_MIDDLE, 200.0, -96.3, 1.5),
            (OF_MIDDLE, 3000.0, 9.0, 0.1),
            (OF_SIDES, 3000.0, -3.0, 0.1),
            // What a bell this wide still lifts two octaves up.
            (OF_MIDDLE, 12_000.0, 1.25, 0.1),
        ];
        for (of, hz, want, off) in cases {
            let heard = shaped(&[cut, lift, sides], of, hz);
            assert!((heard - want).abs() < off, "{of} at {hz} Hz: {heard}");
        }
    }

    #[test]
    fn bands_taken_away_leave_what_went_in_to_the_bit_and_no_step() {
        let mut follow = Follow::new(RATE);
        follow.set(OF_STEREO, FOLLOW_FROM, FOLLOW_TO);
        let on = band(Shape::Bell, 200.0, 12.0);
        let off = EqBand { on: false, ..on };
        let (mut last, mut step) = (0.0f32, 0.0f32);
        for i in 0..48_000 {
            if i % 256 == 0 {
                follow.shape(&with(&[if (9_600..24_000).contains(&i) {
                    on
                } else {
                    off
                }]));
            }
            let x = 0.1 * (TAU * 200.0 * i as f32 / RATE).sin();
            let heard = follow.next(x, x);
            assert_eq!(heard.raw, x, "what there is to choose from is whole");
            if !(9_600..30_000).contains(&i) {
                assert_eq!(heard.left.to_bits(), x.to_bits(), "sample {i}");
            }
            step = step.max((heard.left - last).abs());
            last = heard.left;
        }
        // At four times the level its own steps are 0.0105 at most.
        assert!(step < 0.0125, "{step}");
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
    fn one_side_alone_is_followed_at_its_own_level_and_the_other_does_nothing() {
        for (of, left) in [(OF_LEFT, true), (OF_RIGHT, false)] {
            let (mut one, mut alone) = (Follow::new(RATE), Follow::new(RATE));
            one.set(of, FOLLOW_FROM, FOLLOW_TO);
            alone.set(of, 200.0, 2000.0);
            let mut hushed = alone_with(of);
            for i in 0..4800 {
                let (l, r) = pair(i);
                let x = if left { l } else { r };
                let heard = one.next(l, r);
                // Both sides of the effect hear it, as it came.
                assert_eq!(
                    (heard.left, heard.right, heard.one, heard.raw),
                    (x, x, x, x),
                    "{of} at {i}"
                );
                // Between two edges the other side is still nothing.
                let quiet = if left { (l, 0.0) } else { (0.0, r) };
                assert_eq!(alone.next(l, r).one, hushed.next(quiet.0, quiet.1).one);
            }
        }
    }

    fn alone_with(of: usize) -> Follow {
        let mut follow = Follow::new(RATE);
        follow.set(of, 200.0, 2000.0);
        follow
    }

    #[test]
    fn a_wall_in_front_takes_a_note_three_semitones_past_it_out_of_what_is_followed() {
        let wall = EqBand {
            slope: EQ_WALL,
            ..band(Shape::LowCut, 400.0, 0.0)
        };
        // Three semitones under it, and one over.
        let (gone, kept) = (
            shaped(&[wall], OF_LEFT, 336.4),
            shaped(&[wall], OF_LEFT, 423.8),
        );
        assert!(gone < -90.0 && kept.abs() < 0.05, "{gone} and {kept}");
        // The steepest slope there was lets a good deal of it by.
        let steep = EqBand { slope: 96, ..wall };
        let slope = shaped(&[steep], OF_LEFT, 336.4);
        assert!(slope > -26.0, "{slope}");
    }

    #[test]
    #[ignore = "prints how late a cut is with the news"]
    fn how_late_each_cut_is() {
        for corner in [60.0f32, 120.0, 1000.0] {
            for (name, slope) in [("24", 24), ("96", 96), ("wall", EQ_WALL)] {
                let cut = EqBand {
                    slope,
                    ..band(Shape::LowCut, corner, 0.0)
                };
                let mut line = format!("low cut {corner} Hz, {name}:");
                for semitones in [1.0f32, 4.0, 12.0, 24.0] {
                    let hz = corner * 2f32.powf(semitones / 12.0);
                    let mut follow = Follow::new(RATE);
                    follow.set(OF_LEFT, FOLLOW_FROM, FOLLOW_TO);
                    // A note that starts at once: when what is followed
                    // is first at half its level, by its power over one
                    // turn, against the note itself.
                    let turn = (RATE / hz) as usize;
                    let (mut dry, mut wet) = (Vec::new(), Vec::new());
                    for i in 0..96_000 {
                        if i % 64 == 0 {
                            follow.shape(&with(&[cut]));
                        }
                        let x = (TAU * hz * i as f32 / RATE).sin();
                        dry.push(x * x);
                        wet.push(follow.next(x, 0.0).one.powi(2));
                    }
                    let half = |x: &[f32]| {
                        x.windows(turn)
                            .position(|w| w.iter().sum::<f32>() > 0.125 * turn as f32)
                            .unwrap_or(0) as f32
                    };
                    let late = (half(&wet) - half(&dry)) / RATE * 1000.0;
                    line += &format!(" {late:.1} ms {semitones} over,");
                }
                println!("{line}");
            }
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
