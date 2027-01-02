//! An equaliser: up to twenty-four bands, each a bell, a shelf, a
//! cut, a notch, a band pass, a tilt or an all pass, on both sides
//! or on the left, the right, the middle or the sides alone.
//!
//! Three things make it more than a row of filters, and
//! `docs/eq.md` has the reasons and the measurements for each.
//!
//! The curves keep their shape to the top of hearing. A filter made
//! the usual way (the bilinear transform) is squeezed toward half
//! the sample rate: a bell at 10 kHz comes out narrower than asked
//! and a high shelf falls short. Here each section is fitted to the
//! curve an analog circuit would give, after Martin Vicanek: the
//! poles where the circuit's ring would put them, and the rest
//! solved so that the curve is right at the points that matter.
//!
//! A band can be moved every sample. The fitted curve is not run as
//! the five numbers it is usually written as, which click and can
//! blow up when they are moved, but turned into the same state
//! variable filter as `Svf`, which stays a filter whatever is done
//! to it; and a move is always eased over a few milliseconds.
//!
//! All of it is in doubles: a 20 Hz bell at 192 kHz is exact.

use crate::Svf;
use std::f64::consts::PI;

mod analog;
mod between;
mod channel;
mod coils;
mod desk;
mod finds;
mod lifting;
mod linear;
mod make_up;
mod old;
mod opened;
mod stands;
mod tone;
use analog::AsAnalog;
use between::Rungs;
use finds::Finds;
use linear::Linear;
pub use make_up::{EqAutoGain, EqMakeUp, MAKE_UP_OCTAVES};
pub use old::EqCurve;
pub use stands::{EqResolution, EqStands};

/// The most bands an equaliser has.
pub const MOST_EQ_BANDS: usize = 24;
/// The steepest a cut falls, in dB an octave, and how much of that each
/// pole of a filter is worth. A slope may be any whole number of dB from the
/// one to the other. Those that are no number of sixes are a few filters
/// more in a row, and within a tenth of a dB or two of what they are said to
/// be where they are less than 20 dB down.
pub const STEEPEST: u32 = 96;
pub const SLOPE_STEP: u32 = 6;
/// A cut's slope past all of those: a wall. Everything from under three
/// semitones past its corner on is 96 dB down or more, about 440 dB an
/// octave, and everything short of the corner is left as it was to a
/// hundredth of a dB. It has no ring of its own to set: `EqBand::q` is
/// nothing to it.
pub const EQ_WALL: u32 = u32::MAX;
/// How many samples late an equaliser is whose phase is an analog one's.
pub const EQ_ANALOG_WAIT: usize = analog::WAIT;
/// A tilt's slope past 6 and 12: a straight line. The level goes up by
/// the same at every octave, a fifth of the band's gain, so that five
/// octaves over its pitch it is up by all of it and five under down by as
/// much. It is held level under 10 Hz. Such a tilt is many small steps in
/// a row.
pub const EQ_STRAIGHT: u32 = u32::MAX - 1;
/// A shelf's slope where it is 12 dB an octave and its bend is as wide as
/// its Q says, within `EQ_SHELF_Q`: gentler under `EQ_Q_FLAT`, and over
/// it sharper, with a rise on the one side of the bend and a dip on the
/// other.
pub const EQ_SHAPED: u32 = u32::MAX - 2;
/// A shelf's slope where it is one of an old circuit's (`EqCurve`), which
/// says how steep it is itself. `EqBand::q` is then nothing to it, but for
/// a passive low shelf that lifts: over `EQ_Q_FLAT` it is how far the
/// circuit's cut is turned up with it, all the way at the most a shelf's
/// width can be.
pub const EQ_PASSIVE: u32 = u32::MAX - 3;
pub const EQ_FEEDBACK: u32 = u32::MAX - 4;
/// The same for a console's, which a bell can be as well: `EqBand::q` is
/// nothing to that either, since how narrow it is goes by its pitch and its
/// gain. Its low shelf is two filters in a row. A low cut can be the console's too, and then its slope and
/// how much it rings are the circuit's.
pub const EQ_CONSOLE: u32 = u32::MAX - 5;
/// The same for a later console's, a bell's or a shelf's, one filter each.
/// `EqBand::q` is a bell's own filter's: how narrow it is with its knob all
/// the way round.
pub const EQ_STEADY: u32 = u32::MAX - 6;
pub const EQ_BROAD: u32 = u32::MAX - 7;
/// And for the first tone control's, a shelf's: a low one has its gain at
/// its far end, and a high one at its pitch, and goes on from there.
pub const EQ_SLIDING: u32 = u32::MAX - 8;
/// And for the one that only lifts, a high shelf's or a bell's, neither with
/// a width to set, and the first parametric's, a bell's or a shelf's, which
/// has: `EqBand::q` is its filter's, whatever its gain.
pub const EQ_LIFTING: u32 = u32::MAX - 9;
pub const EQ_OPENED: u32 = u32::MAX - 10;
/// And for the second console's, a bell's, a shelf's or a cut's. A bell's
/// `EqBand::q` is how narrow it is with its knob all the way round, and a
/// shelf's how much of a peak it is.
pub const EQ_CHANNEL: u32 = u32::MAX - 11;
/// A bell's slope where its top is flat: this and how steep its sides are,
/// in dB an octave, of `EQ_FLAT_SLOPES`. It is as wide as the bell with its
/// Q, half its gain at the same two pitches, and level between them. It is
/// as many filters in a row as its slope has sixes, and up to three more
/// between two of them.
///
/// A notch or a band pass can have it too: 3 dB down at the same two pitches
/// as with its Q alone, whose sides are 6 dB an octave, and flat between
/// them or gone for longer. Its slope is then one of the sixes.
pub const EQ_FLAT: u32 = u32::MAX - 128;
/// The gentlest and the steepest sides a flat bell has.
pub const EQ_FLAT_SLOPES: (u32, u32) = (12, 48);
/// A shelf's or a tilt's slope past 12, or between 6 and 12: this and how
/// steep it is, in dB an octave, to `STEEPEST`. It is half its gain at its pitch, as
/// every shelf is, and level sooner either side the steeper it is. It has
/// no width of its own, and is as many filters in a row as its slope has
/// twelves.
pub const EQ_STEEP: u32 = u32::MAX - 256;
/// The widest and the narrowest bend a shelf has.
pub const EQ_SHELF_Q: (f32, f32) = (0.2, 2.0);
/// The furthest a band's gain goes either way, in dB.
pub const EQ_GAIN: f32 = 30.0;
/// The narrowest and the widest a band is, as Q.
pub const EQ_Q: (f32, f32) = (0.1, 40.0);
/// The Q at which a cut is flattest (Butterworth) and a bell an
/// octave and a third wide.
pub const EQ_Q_FLAT: f32 = std::f32::consts::FRAC_1_SQRT_2;

// A 96 dB an octave cut is eight sections of 12, and one to put it right;
// one a little less steep has two more, for what is between the sixes.
const SECTIONS: usize = (STEEPEST / 12) as usize + 3;
// Over this many radians a sample a high cut has one section more,
// to put right what it is out by round its corner, fitted at these
// shares of the corner's pitch.
const CUT_MEND: f64 = 0.6;
const ROUND_CORNER: [f64; 12] = [
    0.3, 0.45, 0.58, 0.68, 0.77, 0.85, 0.91, 0.96, 1.0, 1.05, 1.12, 1.22,
];
// How fast a move is followed, in ms: each number of each section
// goes through two smoothers of this length, one after the other, so
// a move starts gently and ends gently and is nearly all there in 20
// ms. A straight glide starts and stops with a corner, and a corner
// in a level is a small click; and a glide has to be started again
// each time it is asked for something new, which this does not.
const EASE_MS: f64 = 3.0;
// A move is called done after this many times that, when what is
// left of it is 80 dB under the move itself, and the sections are
// made exactly what was asked.
const EASE_OUT: f64 = 12.0;
// Under this many radians a sample the usual way of making a filter
// is already exact to a thousandth of a dB, and the fitted way is
// working with differences of numbers a million times larger than
// what is left. So low sections are made the usual way.
const LOW: f64 = 0.003;
// Under this many radians a sample (210 Hz at 44.1 kHz) a shelf with a
// width of its own is made the usual way, which is out by a hundredth of a
// dB there.
const SHAPED_LOW: f64 = 0.03;
// The same for the sections of a flat bell, 350 Hz at 44.1 kHz.
const FLAT_LOW: f64 = 0.05;
// Over this many radians a sample (350 Hz at 44.1 kHz) a bell is
// fitted on its lower side; under it, at its peak alone. Both are
// exact there.
const SKIRT: f64 = 0.05;
// A dynamic band is made at this many gains across its range, and
// run as whichever two it is between, mixed: every 2 dB at the
// widest range there is and closer for a narrower, which keeps it
// within a few hundredths of a dB of the band it would be made as
// at that gain.
const STEPS: usize = 17;
const TINY: f64 = crate::TINY as f64;

/// What a band does to the pitches round where it is put.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Shape {
    /// Lifts or cuts round a pitch; `q` is how narrowly.
    Bell,
    /// Lifts or cuts everything under a pitch, 6 or 12 dB an octave.
    LowShelf,
    /// Lifts or cuts everything over a pitch, 6 or 12 dB an octave.
    HighShelf,
    /// Takes away everything under a pitch, 6 to 96 dB an octave.
    LowCut,
    /// Takes away everything over a pitch, 6 to 96 dB an octave.
    HighCut,
    /// Takes away one pitch; `q` is how narrowly.
    Notch,
    /// Keeps what is round a pitch and loses the rest.
    BandPass,
    /// Turns the whole sound about a pitch: `gain_db` up at the top
    /// and as much down at the bottom, 6 or 12 dB an octave.
    Tilt,
    /// Changes no level, only when each pitch arrives.
    AllPass,
}

/// Which part of a stereo sound a band works on.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Place {
    Stereo,
    Left,
    Right,
    Mid,
    Side,
}

/// One band as it is set.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct EqBand {
    pub on: bool,
    pub shape: Shape,
    pub hz: f32,
    /// For a bell, a shelf and a tilt. The rest have none.
    pub gain_db: f32,
    /// For a bell, a notch, a band pass and an all pass, how narrow.
    /// For a cut, how much it rings at its corner: `EQ_Q_FLAT` is
    /// flat. A shelf has one only as `EQ_SHAPED`.
    pub q: f32,
    /// dB an octave: 6 to 96 in sixes for a cut, or `EQ_WALL`, and 6
    /// or 12 for a shelf or a tilt, or `EQ_SHAPED` for a shelf and
    /// `EQ_STRAIGHT` for a tilt, or for either `EQ_STEEP` and how steep
    /// it is past those. For a bell with a flat top, and for a notch or a
    /// band pass with steep sides, `EQ_FLAT` and how steep they are. The
    /// rest are what they are.
    pub slope: u32,
    pub place: Place,
    /// For a bell, a shelf or a tilt: how its gain follows how loud
    /// the sound is where it is listening. `None` is a band that
    /// stays as set.
    pub dynamic: Option<EqDynamic>,
    /// For a console's low shelf: the high one on the same amplifier, which
    /// it then leans on as they do there. `eq_lean` finds it.
    pub beside: Option<EqBeside>,
}

/// The pitch and the gain of a console's high shelf, for the low one that
/// leans on it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct EqBeside {
    pub hz: f32,
    pub gain_db: f32,
}

/// Tells a console's low shelf of the high one on the same amplifier: the
/// first of each that is on, on each part of the sound. A desk's two are not
/// two filters in a row. With the low one switched in, turned or not, a high
/// one is up to 2.5 dB further up round 1 kHz than it is alone. The low band
/// has that on it, so that the high one can follow the level still, and it is
/// then as if set where it was. To be called with every band there is each
/// time any is set.
pub fn eq_lean(bands: &mut [EqBand]) {
    for part in PARTS {
        let first = |bands: &[EqBand], shape: Shape| {
            bands.iter().position(|band| {
                band.on
                    && band.place == part
                    && band.shape == shape
                    && band.curve() == EqCurve::Console
            })
        };
        let high = first(bands, Shape::HighShelf).map(|n| EqBeside {
            hz: bands[n].hz,
            gain_db: bands[n].gain_db,
        });
        let low = first(bands, Shape::LowShelf);
        for (n, band) in bands.iter_mut().enumerate() {
            if band.place == part {
                band.beside = high.filter(|_| low == Some(n));
            }
        }
    }
}

/// How a band's gain follows the level of the sound. The band
/// listens to its own part of the spectrum (a bell round its pitch,
/// a shelf on its side of its pitch) or to another, and as the
/// level there passes `threshold_db` its gain moves away from where
/// it was set, by up to `range_db`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct EqDynamic {
    /// The level, in dB against full scale, where the gain starts
    /// to move. With `relative`, in dB against the whole sound
    /// instead: 0 is a band as loud as everything together.
    pub threshold_db: f32,
    /// How far the gain moves at most, in dB, and which way: under
    /// nothing turns the band down as the sound gets louder, over
    /// nothing turns it up.
    pub range_db: f32,
    /// How many dB past the threshold the level is when the gain
    /// has moved all of `range_db`. Small is sudden, large is gentle.
    pub reach_db: f32,
    /// How fast the gain moves away, and how fast it comes back.
    pub attack_ms: f32,
    pub release_ms: f32,
    /// The gain moves as the level falls under the threshold, not
    /// as it rises over it: for bringing up what is quiet, or
    /// closing down what has died away.
    pub below: bool,
    /// The level is taken against the whole sound's, so the band
    /// does the same to a loud take and a quiet one.
    pub relative: bool,
    /// Listens to the key (the second pair given to `next_keyed`)
    /// and not to the sound itself.
    pub keyed: bool,
    /// Listens round this pitch and not the band's own.
    pub listen_hz: Option<f32>,
    /// How narrow what it hears round `listen_hz` is, and not as narrow as
    /// the band is. Nothing without that pitch.
    pub listen_q: Option<f32>,
    /// Listens to this part of the sound, or of the key, and not to the one
    /// the band works on.
    pub listen_place: Option<Place>,
    /// With `relative`, how much of the whole sound's level is taken off
    /// what it hears: at 1 all of it, and at a half a take 10 dB louder is
    /// 5 dB louder to it.
    pub share: f32,
    /// In linear phase, with a long filter of its own
    /// (`Eq::linear_dynamic`): how far ahead of the sound the band
    /// hears, so that its gain has moved by the time the sound
    /// arrives. Up to the latency. Elsewhere it is nothing, since
    /// only a sound that is late can be heard early.
    pub ahead_ms: f32,
    /// In linear phase: whether this band may have one of the long
    /// filters (`Eq::linear_dynamic`) and so be linear too. A band
    /// that may not runs as a filter after, and leaves the filter
    /// for one that may.
    pub linear: bool,
    /// Turns only the pitches in it that stand out from what is round
    /// them, each by its own level, and leaves the rest as it is.
    /// `EqStands` does that, after `Eq`, which plays such a band as it is
    /// set. It goes by what is loud, whatever `below` says.
    pub stands: bool,
    /// How far the turn of one that stands out reaches either side of it,
    /// in octaves: it is half as deep that far off, and a quarter twice as
    /// far. At nought only what stands out is turned.
    pub spread: f32,
    /// Whether the threshold of one that stands out leans with pitch: as
    /// it is set at the band's own pitch, and 3 dB an octave less over it
    /// and more under it, as most music falls.
    pub lean: bool,
    /// The threshold goes on finding itself from what the band hears, so
    /// that the loudest of it moves the band all of its range and what is
    /// usual moves it not at all, and `threshold_db` is not heeded.
    /// `Eq::threshold_db` says where it is.
    pub finds: bool,
    /// How much it goes by how sudden what it hears is, 0 to 1. At nought it
    /// goes by how loud that is; at one only by what has just begun, which
    /// reads as loud as it is, and as next to nothing once it goes on, so
    /// that a hit moves the band and what it rings into does not.
    pub sudden: f32,
}

impl Default for EqDynamic {
    fn default() -> Self {
        Self {
            threshold_db: -30.0,
            range_db: -6.0,
            reach_db: 12.0,
            attack_ms: 10.0,
            release_ms: 120.0,
            below: false,
            relative: false,
            keyed: false,
            listen_hz: None,
            listen_q: None,
            listen_place: None,
            share: 1.0,
            ahead_ms: 0.0,
            linear: true,
            stands: false,
            spread: 0.0,
            lean: false,
            finds: false,
            sudden: 0.0,
        }
    }
}

/// How many settings of a plugin one band is read from.
pub const EQ_BAND_SETTINGS: usize = 17;

// Where a bell that narrows with its gain is as wide as it says, in dB,
// and what makes one that does nothing twice as wide.
const NARROWS_AT: f32 = 6.0;
const NARROWS_FROM: f32 = 2.4;

impl EqBand {
    /// From a plugin's settings, each in its own terms as `at` gives
    /// them: `first` is the band's first, which is whether it is on,
    /// and after it in order come its shape, pitch, gain, width,
    /// slope and part, then whether it follows the level, and the
    /// threshold, range, reach, attack, release, over or under,
    /// against the whole sound, and key of a band that does, and
    /// last whether the band is bypassed: there, with its numbers
    /// kept, and not heard. That is the order `kit::eq_bands` lists
    /// them in. `ahead_ms` is how
    /// far ahead a band that follows the level hears, which a
    /// plugin sets once for all of them.
    pub fn read(at: impl Fn(usize) -> f32, first: usize, ahead_ms: f32) -> Self {
        let which = |k: usize| at(first + k).round().max(0.0) as usize;
        let on = |k: usize| at(first + k) > 0.5;
        const SHAPES: [Shape; 9] = [
            Shape::Bell,
            Shape::LowShelf,
            Shape::HighShelf,
            Shape::LowCut,
            Shape::HighCut,
            Shape::Notch,
            Shape::BandPass,
            Shape::Tilt,
            Shape::AllPass,
        ];
        let shape = SHAPES[which(1).min(SHAPES.len() - 1)];
        let slope = eq_slope(at(first + 5));
        Self {
            on: on(0) && !on(16),
            shape,
            hz: at(first + 2),
            gain_db: at(first + 3).clamp(-EQ_GAIN, EQ_GAIN),
            q: at(first + 4).clamp(EQ_Q.0, EQ_Q.1),
            // A shelf or a tilt is 6 to 12 dB an octave and no more. A
            // bell has no slope until it is made `flat`.
            slope: match shape {
                Shape::LowShelf | Shape::HighShelf | Shape::Tilt if (7..12).contains(&slope) => {
                    EQ_STEEP + slope
                }
                Shape::LowCut | Shape::HighCut | Shape::Bell => slope,
                _ => slope.min(2 * SLOPE_STEP),
            },
            place: PLACES[which(6).min(PLACES.len() - 1)],
            dynamic: on(7).then(|| EqDynamic {
                threshold_db: at(first + 8),
                range_db: at(first + 9),
                reach_db: at(first + 10),
                attack_ms: at(first + 11),
                release_ms: at(first + 12),
                below: on(13),
                relative: on(14),
                keyed: on(15),
                listen_hz: None,
                listen_q: None,
                listen_place: None,
                share: 1.0,
                ahead_ms,
                linear: true,
                stands: false,
                spread: 0.0,
                lean: false,
                finds: false,
                sudden: 0.0,
            }),
            beside: None,
        }
    }
}

// The parts of a sound, in the order the settings for one have them.
const PLACES: [Place; 5] = [
    Place::Stereo,
    Place::Left,
    Place::Right,
    Place::Mid,
    Place::Side,
];

/// The slope a band's setting for it says (`kit::EQ_SLOPES`), in dB an
/// octave.
pub fn eq_slope(setting: f32) -> u32 {
    (setting.round().max(0.0) as u32 + SLOPE_STEP).min(STEEPEST)
}

/// The slope under 6 a band's setting for one says (`kit::EQ_GENTLE`), in
/// dB an octave, or none where it has the one its slope says.
pub fn eq_gentle(setting: f32) -> Option<u32> {
    let by = setting.round().clamp(0.0, 5.0) as u32;
    (by > 0).then(|| SLOPE_STEP - by)
}

impl Default for EqBand {
    fn default() -> Self {
        Self {
            on: false,
            shape: Shape::Bell,
            hz: 1000.0,
            gain_db: 0.0,
            q: EQ_Q_FLAT,
            slope: 12,
            place: Place::Stereo,
            dynamic: None,
            beside: None,
        }
    }
}

impl EqBand {
    fn is_wall(&self) -> bool {
        self.slope == EQ_WALL && matches!(self.shape, Shape::LowCut | Shape::HighCut)
    }

    /// The band with what came to a plugin's bands after the rest, each a
    /// setting of its own: `wall` makes a cut a wall, `straight` a tilt a
    /// straight line, and `shelf_q` is how wide a 12 dB an octave shelf's
    /// bend is, `EQ_Q_FLAT` for the one it always had. What is nothing to
    /// the band's shape is let be.
    pub fn with(self, wall: bool, straight: bool, shelf_q: f32) -> Self {
        let slope = match self.shape {
            Shape::LowCut | Shape::HighCut if wall => EQ_WALL,
            Shape::Tilt if straight => EQ_STRAIGHT,
            Shape::LowShelf | Shape::HighShelf
                if self.slope == 12 && (shelf_q - EQ_Q_FLAT).abs() > 0.005 =>
            {
                return Self {
                    slope: EQ_SHAPED,
                    q: shelf_q,
                    ..self
                };
            }
            _ => self.slope,
        };
        Self { slope, ..self }
    }

    /// The band narrower the further it turns the sound, where it is a
    /// bell: as wide as it says at 6 dB, twice as wide by the time it does
    /// nothing, and 1.4 times as narrow at 12 dB, up or down. One that
    /// follows the level is as wide as it is at the end it goes furthest
    /// to, all the way there. A setting of its own.
    pub fn narrowing(self, narrows: bool) -> Self {
        if !narrows || self.shape != Shape::Bell {
            return self;
        }
        let moves = self.dynamic.filter(|_| swings(&self));
        let ends = [0.0, moves.map_or(0.0, |set| set.range_db)];
        let far = ends.map(|by| (self.gain_db + by).clamp(-EQ_GAIN, EQ_GAIN).abs());
        let far = far[0].max(far[1]);
        // As the fourth root of its square and a little, so that nothing
        // turns a corner as the gain goes by nought.
        let power = |db: f32| db * db + NARROWS_FROM;
        let times = (power(far) / power(NARROWS_AT)).sqrt().sqrt();
        Self {
            q: (self.q * times).clamp(EQ_Q.0, EQ_Q.1),
            ..self
        }
    }

    /// The band as it listens by five settings of `at`, from `first`, in
    /// the order `kit::eq_ears` has them: whether elsewhere than where it
    /// is, at what pitch and how narrowly, on which part of the sound (its
    /// own, or one of `Place`), and what percentage of the whole sound's
    /// level one that is `relative` goes by. Nothing to a band that does
    /// not follow the level.
    pub fn ears(self, at: impl Fn(usize) -> f32, first: usize) -> Self {
        let elsewhere = at(first) > 0.5;
        let part = at(first + 3).round().max(0.0) as usize;
        Self {
            dynamic: self.dynamic.map(|set| EqDynamic {
                listen_hz: elsewhere.then(|| at(first + 1)),
                listen_q: elsewhere.then(|| at(first + 2)),
                listen_place: part.checked_sub(1).and_then(|i| PLACES.get(i).copied()),
                share: at(first + 4) / 100.0,
                ..set
            }),
            ..self
        }
    }

    /// The band with its gain, and how far it moves where it follows the
    /// level, times `by`: at a half half as much of it, at nought nothing
    /// and under that the other way. For every band of an equaliser at once,
    /// before all that goes by how much gain there is.
    pub fn scaled(self, by: f32) -> Self {
        let times = |db: f32| (db * by).clamp(-EQ_GAIN, EQ_GAIN);
        Self {
            gain_db: times(self.gain_db),
            dynamic: self.dynamic.map(|set| EqDynamic {
                range_db: times(set.range_db),
                ..set
            }),
            ..self
        }
    }

    /// The band with a flat top where it is a bell, a notch or a band pass,
    /// its sides as steep as its slope says, within `EQ_FLAT_SLOPES`: a
    /// setting of its own as those of `with` are, and nothing to a band of
    /// another shape. It wants the slope as it was set, which `flat_at`
    /// takes: `read` has a notch's at what it is without.
    pub fn flat(self, flat: bool) -> Self {
        self.flat_at(flat.then_some(self.slope))
    }

    /// The same, as steep as `slope` where there is one.
    pub fn flat_at(self, slope: Option<u32>) -> Self {
        let held = slope.map(|slope| slope.clamp(EQ_FLAT_SLOPES.0, EQ_FLAT_SLOPES.1));
        let slope = match (self.shape, held) {
            (Shape::Bell, Some(slope)) => EQ_FLAT + slope,
            // To the nearest of the sixes.
            (Shape::Notch | Shape::BandPass, Some(slope)) => {
                EQ_FLAT + (slope + SLOPE_STEP / 2) / SLOPE_STEP * SLOPE_STEP
            }
            _ => self.slope,
        };
        Self { slope, ..self }
    }

    /// The band as steep as `slope`, in dB an octave, where that is more
    /// than 12, or between 6 and it, and it is a shelf or a tilt: a setting of its own, since a
    /// shelf was held to 12 before there were steeper. It goes after
    /// `with`, whose width a steep one has not, and a straight line stays
    /// one.
    pub fn steep(self, slope: Option<u32>) -> Self {
        let leans = matches!(self.shape, Shape::LowShelf | Shape::HighShelf | Shape::Tilt);
        match slope {
            Some(slope) if slope != 6 && slope != 12 && leans && !self.is_straight() => Self {
                slope: EQ_STEEP + slope.min(STEEPEST),
                ..self
            },
            _ => self,
        }
    }

    /// The band as gentle as `slope`, in dB an octave, where that is 1 to 5
    /// and it is a cut, a shelf or a tilt: a setting of its own as `steep`
    /// is, since the setting for a slope begins at 6. Such a cut has no
    /// corner to ring.
    pub fn gentle(self, slope: Option<u32>) -> Self {
        let Some(slope) = slope.filter(|slope| (1..SLOPE_STEP).contains(slope)) else {
            return self;
        };
        let slope = match self.shape {
            Shape::LowCut | Shape::HighCut if !self.is_wall() => slope,
            Shape::LowShelf | Shape::HighShelf | Shape::Tilt if !self.is_straight() => {
                EQ_STEEP + slope
            }
            _ => self.slope,
        };
        Self { slope, ..self }
    }

    /// The band as an old circuit has it, where that has one of its shape
    /// (`EqCurve::has`), `shelf_q` being the width `with` takes: a setting of its own, and it goes after all
    /// the rest, since a circuit says its own slope.
    pub fn curved(self, curve: EqCurve, shelf_q: f32) -> Self {
        let slope = match curve {
            EqCurve::Clean => return self,
            EqCurve::Passive => EQ_PASSIVE,
            EqCurve::Feedback => EQ_FEEDBACK,
            EqCurve::Console => EQ_CONSOLE,
            EqCurve::Steady => EQ_STEADY,
            EqCurve::Broad => EQ_BROAD,
            EqCurve::Sliding => EQ_SLIDING,
            EqCurve::Lifting => EQ_LIFTING,
            EqCurve::Opened => EQ_OPENED,
            EqCurve::Channel => EQ_CHANNEL,
        };
        if !curve.has(self.shape) {
            return self;
        }
        if self.shape == Shape::Bell && curve.sets_its_width() {
            return Self { slope, ..self };
        }
        if self.shape == Shape::Bell && curve == EqCurve::Lifting {
            let q = lifting::narrow(self.gain_db as f64) as f32;
            return Self { slope, q, ..self };
        }
        if self.shape == Shape::Bell && curve == EqCurve::Console {
            let q = old::console_q(self.hz as f64, self.gain_db as f64) as f32;
            return Self { slope, q, ..self };
        }
        // Its slope and its ring are the circuit's.
        if matches!(self.shape, Shape::LowCut | Shape::HighCut) {
            let q = EQ_Q_FLAT;
            return Self { slope, q, ..self };
        }
        Self {
            slope,
            q: shelf_q,
            ..self
        }
    }

    // Whether it is a console's low shelf with a high one beside it, which
    // does something with no gain of its own.
    fn leans(&self) -> bool {
        self.beside.is_some() && self.shape == Shape::LowShelf && !old::is_one(self)
    }

    // Which circuit's it is.
    fn curve(&self) -> EqCurve {
        let curve = match self.slope {
            EQ_PASSIVE => EqCurve::Passive,
            EQ_FEEDBACK => EqCurve::Feedback,
            EQ_CONSOLE => EqCurve::Console,
            EQ_STEADY => EqCurve::Steady,
            EQ_BROAD => EqCurve::Broad,
            EQ_SLIDING => EqCurve::Sliding,
            EQ_LIFTING => EqCurve::Lifting,
            EQ_OPENED => EqCurve::Opened,
            EQ_CHANNEL => EqCurve::Channel,
            _ => EqCurve::Clean,
        };
        if curve.has(self.shape) {
            curve
        } else {
            EqCurve::Clean
        }
    }

    // How narrow it is: what it is set to, but for a console's bell, which is
    // as narrow as its gain makes it.
    fn narrow(&self) -> f64 {
        let (q, gain_db) = (self.q as f64, self.gain_db as f64);
        match (self.shape, self.curve()) {
            (Shape::Bell, EqCurve::Passive) => coils::narrow(self.hz as f64, q, gain_db),
            (Shape::Bell, EqCurve::Console) => old::console_q(self.hz as f64, gain_db),
            (Shape::Bell, curve @ (EqCurve::Steady | EqCurve::Broad)) => {
                desk::narrow(curve, q, gain_db)
            }
            (Shape::Bell, EqCurve::Lifting) => lifting::narrow(gain_db),
            (Shape::Bell, EqCurve::Opened) => opened::narrow(q, gain_db),
            (Shape::Bell, EqCurve::Channel) => channel::narrow(q, gain_db),
            _ => q,
        }
    }

    /// Whether the band is one for `EqStands`: it follows the level a
    /// pitch at a time, and is of a shape that can.
    pub fn stands(&self) -> bool {
        self.dynamic.is_some_and(|set| set.stands) && swings(self)
    }

    fn is_straight(&self) -> bool {
        self.slope == EQ_STRAIGHT && self.shape == Shape::Tilt
    }

    // How many dB an octave a flat bell's sides are, or none for any other
    // band.
    fn flatness(&self) -> Option<u32> {
        let steep = self.slope.checked_sub(EQ_FLAT)?;
        let flat = self.shape == Shape::Bell && steep <= EQ_FLAT_SLOPES.1;
        flat.then(|| steep.max(EQ_FLAT_SLOPES.0))
    }

    // How many notches or band passes in a row a steep one is, or none for
    // any other band.
    fn sides(&self) -> Option<usize> {
        let steep = self.slope.checked_sub(EQ_FLAT)?;
        let has = matches!(self.shape, Shape::Notch | Shape::BandPass) && steep <= EQ_FLAT_SLOPES.1;
        has.then(|| (steep.max(EQ_FLAT_SLOPES.0) / SLOPE_STEP) as usize)
    }

    // How many a steep shelf or tilt is, or none for any other band.
    fn steepness(&self) -> Option<u32> {
        let slope = self.slope.checked_sub(EQ_STEEP)?;
        let steep = matches!(self.shape, Shape::LowShelf | Shape::HighShelf | Shape::Tilt)
            && (1..=STEEPEST).contains(&slope)
            && ![SLOPE_STEP, 12].contains(&slope);
        steep.then_some(slope)
    }

    // Its slope in sixes, where that is not a whole number of them.
    fn between(&self) -> Option<f64> {
        let slope = match self.shape {
            Shape::LowCut | Shape::HighCut if !self.is_wall() && self.curve() == EqCurve::Clean => {
                Some(self.slope)
            }
            _ => self.flatness().or(self.steepness()),
        };
        between::order(slope?)
    }

    fn is_shaped(&self) -> bool {
        self.slope == EQ_SHAPED && matches!(self.shape, Shape::LowShelf | Shape::HighShelf)
    }

    /// The band with everything held to what can be: the pitch under
    /// half the rate, the slope one the shape has.
    fn held(mut self, rate: f64) -> Self {
        let top = (0.49 * rate) as f32;
        self.hz = self.hz.clamp(10.0f32.min(top), top);
        self.gain_db = self.gain_db.clamp(-EQ_GAIN, EQ_GAIN);
        self.q = self.q.clamp(EQ_Q.0, EQ_Q.1);
        let sixes = (self.slope / SLOPE_STEP).max(1) * SLOPE_STEP;
        self.slope = match self.shape {
            _ if self.is_wall() => EQ_WALL,
            _ if self.is_straight() => EQ_STRAIGHT,
            _ if self.is_shaped() => {
                self.q = self.q.clamp(EQ_SHELF_Q.0, EQ_SHELF_Q.1);
                EQ_SHAPED
            }
            _ if self.curve() != EqCurve::Clean => self.slope,
            Shape::LowCut | Shape::HighCut => self.slope.clamp(1, STEEPEST),
            _ if self.steepness().is_some() => self.slope,
            Shape::LowShelf | Shape::HighShelf | Shape::Tilt => sixes.min(12),
            _ if self.flatness().is_some() || self.sides().is_some() => self.slope,
            _ => 12,
        };
        self
    }
}

// One section as the state variable filter runs it: how fast (`g`),
// how damped (`k`), and how much of the sound itself, of its band
// output and of its low output make what comes out.
type Coefs = [f64; 5];
const THROUGH: Coefs = [1.0, 2.0, 1.0, 0.0, 0.0];

// One section as it is usually written: b0 + b1/z + b2/z^2 over
// 1 + a1/z + a2/z^2.
#[derive(Debug, Clone, Copy)]
struct Fitted {
    b: [f64; 3],
    a: [f64; 2],
}

impl Fitted {
    // How much it does where `phi` is `p`.
    fn power(&self, p: [f64; 3]) -> f64 {
        let [b0, b1, b2] = self.b;
        let top = [
            (b0 + b1 + b2).powi(2),
            (b0 - b1 + b2).powi(2),
            -4.0 * b0 * b2,
        ];
        dot(top, p) / dot(powers(self.a), p)
    }

    // The same response upside down. What fits a lift, upside down,
    // is the cut that undoes it exactly; every fit here has its
    // zeros inside the circle, so its inverse is a filter.
    fn inverse(self) -> Self {
        let b0 = self.b[0];
        Self {
            b: [1.0 / b0, self.a[0] / b0, self.a[1] / b0],
            a: [self.b[1] / b0, self.b[2] / b0],
        }
    }

    // Two of the first order as one of the second.
    fn then(self, next: Self) -> Self {
        let (one, two) = (self, next);
        Self {
            b: [
                one.b[0] * two.b[0],
                one.b[0] * two.b[1] + one.b[1] * two.b[0],
                one.b[1] * two.b[1],
            ],
            a: [one.a[0] + two.a[0], one.a[0] * two.a[0]],
        }
    }

    fn scaled(mut self, by: f64) -> Self {
        self.b.iter_mut().for_each(|b| *b *= by);
        self
    }

    // The state variable filter with the same response. Any poles
    // inside the circle are some `g` and `k`, and its three outputs
    // span every numerator there is.
    fn svf(self) -> Coefs {
        let (b, a) = (self.b, self.a);
        let low = (1.0 + a[0] + a[1]).max(1e-300);
        let high = (1.0 - a[0] + a[1]).max(1e-300);
        let g = (low / high).sqrt();
        let d = 4.0 / high;
        let k = 2.0 * (1.0 - a[1]) / (g * high);
        let of_high = d * (b[0] - b[1] + b[2]) / 4.0;
        let of_band = d * (b[0] - b[2]) / (2.0 * g);
        let of_low = d * (b[0] + b[1] + b[2]) / (4.0 * g * g);
        [g, k, of_high, of_band - k * of_high, of_low - of_high]
    }
}

// Where an analog pair of poles at `w` radians a sample, as sharp as
// `q`, rings: the same ring, sampled.
fn poles(w: f64, q: f64) -> [f64; 2] {
    let d = 1.0 / (2.0 * q);
    let r = (-d * w).exp();
    let a1 = match d <= 1.0 {
        true => -2.0 * r * ((1.0 - d * d).sqrt() * w).cos(),
        false => -2.0 * r * ((d * d - 1.0).sqrt() * w).cosh(),
    };
    [a1, r * r]
}

// A response's power at any pitch is three numbers against these
// three, top and bottom (Vicanek's form, which keeps its footing at
// low pitches).
fn phi(w: f64) -> [f64; 3] {
    let p1 = (0.5 * w).sin().powi(2);
    [1.0 - p1, p1, 4.0 * (1.0 - p1) * p1]
}

fn powers(a: [f64; 2]) -> [f64; 3] {
    [
        (1.0 + a[0] + a[1]).powi(2),
        (1.0 - a[0] + a[1]).powi(2),
        -4.0 * a[1],
    ]
}

fn dot(a: [f64; 3], b: [f64; 3]) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

// The numerator with that power and its zeros inside the circle.
fn numerator(power: [f64; 3]) -> [f64; 3] {
    let (r0, r1) = (power[0].max(0.0).sqrt(), power[1].max(0.0).sqrt());
    let w = 0.5 * (r0 + r1);
    let b0 = 0.5 * (w + (w * w + power[2]).max(0.0).sqrt());
    [b0, 0.5 * (r0 - r1), -power[2] / (4.0 * b0).max(1e-300)]
}

// ---- each shape, fitted

// A bell `lift` times up (1 or more) at `w`, as narrow as `q`. Low
// down it is right at the bottom, right at its peak, and level
// there (Vicanek's). Higher it is right at the bottom, at its peak
// and half way down its lower side instead: that leaves it out only
// toward the very top, in the one smooth way the mending section
// after the bands puts right, where the other leaves a bell near the
// top out on its lower side as well.
fn bell(w: f64, lift: f64, q: f64) -> Fitted {
    let a = poles(w, q * lift.sqrt());
    let (p, pa) = (phi(w), powers(a));
    let up = lift * lift;
    let b0 = pa[0];
    if w > SKIRT {
        let half = phi(0.5 * w);
        // The analog bell's power half an octave... an octave under
        // its peak: (1 - x^2)^2 + (x r / q)^2 over the same with
        // 1 / r for r, at x of a half.
        let (r, x) = (lift.sqrt(), 0.5f64);
        let power = |d: f64| (1.0 - x * x).powi(2) + (x * d / q).powi(2);
        let asked = power(r) / power(1.0 / r);
        let (at_peak, at_half) = (
            dot(pa, p) * up - b0 * p[0],
            dot(pa, half) * asked - b0 * half[0],
        );
        let det = p[1] * half[2] - p[2] * half[1];
        let b1 = (at_peak * half[2] - p[2] * at_half) / det;
        let b2 = (p[1] * at_half - at_peak * half[1]) / det;
        return Fitted {
            b: numerator([b0, b1, b2]),
            a,
        };
    }
    let r1 = dot(pa, p) * up;
    let r2 = (-pa[0] + pa[1] + 4.0 * (p[0] - p[1]) * pa[2]) * up;
    let b2 = (r1 - r2 * p[1] - b0) / (4.0 * p[1] * p[1]);
    let b1 = r2 + b0 + 4.0 * (p[1] - p[0]) * b2;
    Fitted {
        b: numerator([b0, b1, b2]),
        a,
    }
}

// A high cut section: right at the bottom, at its corner and half
// as high again, which is on its slope. Fitting the very top
// instead leaves the slope out, and a steep cut is eight of these.
fn high_cut(w: f64, q: f64) -> Fitted {
    let a = poles(w, q);
    let (p, pa) = (phi(w), powers(a));
    let x = 1.5f64.min(0.95 * PI / w);
    let third = phi(x * w);
    let on_slope = dot(pa, third) / ((1.0 - x * x).powi(2) + (x / q).powi(2)) - pa[0] * third[0];
    let at_corner = dot(pa, p) * q * q - pa[0] * p[0];
    let det = p[1] * third[2] - p[2] * third[1];
    let b1 = (at_corner * third[2] - p[2] * on_slope) / det;
    let b2 = (p[1] * on_slope - at_corner * third[1]) / det;
    Fitted {
        b: numerator([pa[0], b1, b2]),
        a,
    }
}

// Over this many radians a sample (1.4 kHz at 44.1 kHz) a low cut is
// fitted at more than its corner; under it that is exact.
const LOW_CUT_MEND: f64 = 0.2;

// A low cut section: nothing at the bottom, right at its corner. Low down
// its poles are where the analog ones ring, and nothing more is needed.
// Higher that leaves it a dB or two out all the way down its slope, so
// `rises` is for one that rises from the bottom as its analog self does as
// well, and is right at one pitch more: all of its zeros are at the bottom,
// so it is its poles that are found, from the power that comes to what is
// asked. No one pitch will do for every width, so a few are tried, and the
// nearest is kept.
fn low_cut(w: f64, q: f64, rises: bool) -> Fitted {
    let a = poles(w, q);
    let (p, pa) = (phi(w), powers(a));
    let b0 = dot(pa, p).max(0.0).sqrt() * q / (4.0 * p[1]);
    let rings = Fitted {
        b: [b0, -2.0 * b0, b0],
        a,
    };
    if !rises {
        return rings;
    }
    // One over what is asked, as the poles have it to be.
    let under =
        |x: f64, p: &[f64; 3]| p[1].powi(2) * ((1.0 - x * x).powi(2) + (x / q).powi(2)) / x.powi(4);
    let bottom = w.powi(4) / 16.0;
    let at_corner = under(1.0, &p) - bottom * p[0];
    let through = |x: f64| {
        let r = phi(x * w);
        let there = under(x, &r) - bottom * r[0];
        let det = p[1] * r[2] - p[2] * r[1];
        let power = [
            bottom,
            (at_corner * r[2] - p[2] * there) / det,
            (p[1] * there - at_corner * r[1]) / det,
        ];
        let half = 0.5 * (power[0].sqrt() + power[1].max(0.0).sqrt());
        // One that is the power of no filter at some pitch is no use.
        (power[1] > 0.0 && half * half + power[2] > 0.0).then(|| {
            let a = numerator(power);
            let b0 = 0.25 / a[0];
            Fitted {
                b: [b0, -2.0 * b0, b0],
                a: [a[1] / a[0], a[2] / a[0]],
            }
        })
    };
    let top = 0.95 * PI / w;
    let wide = (0.5 / q).min(0.6);
    let worst = |fit: &Fitted| {
        [
            0.25,
            0.5,
            0.75,
            1.0 - wide,
            1.0 - 0.4 * wide,
            1.0 + 0.4 * wide,
            1.0 + wide,
            1.5,
        ]
        .into_iter()
        .map(|x| {
            let x = f64::min(x, top);
            let p = phi(x * w);
            let is = 16.0 * fit.b[0].powi(2) * under(x, &p) / dot(powers(fit.a), p);
            is.ln().abs()
        })
        .fold(0.0, |all: f64, one| match one.is_finite() {
            true => all.max(one),
            false => f64::INFINITY,
        })
    };
    [1.5, 1.0 + wide, 1.0 - wide]
        .into_iter()
        .filter_map(|x| through(x.min(top)))
        .map(|fit| (worst(&fit), fit))
        .fold((worst(&rings), rings), |best, one| {
            if one.0 < best.0 { one } else { best }
        })
        .1
}

// A section with these poles and that much power at the bottom, right at two
// pitches in radians a sample: `asked` is the power there.
fn through(a: [f64; 2], bottom: f64, at: [f64; 2], asked: [f64; 2]) -> Fitted {
    let pa = powers(a);
    let (one, two) = (phi(at[0]), phi(at[1]));
    let b0 = pa[0] * bottom;
    let need = [
        dot(pa, one) * asked[0] - b0 * one[0],
        dot(pa, two) * asked[1] - b0 * two[0],
    ];
    let det = one[1] * two[2] - one[2] * two[1];
    let b1 = (need[0] * two[2] - one[2] * need[1]) / det;
    let b2 = (one[1] * need[1] - need[0] * two[1]) / det;
    Fitted {
        b: numerator([b0, b1, b2]),
        a,
    }
}

// Part of a band pass over its pitch, as `high_cut` is, for one that may
// ring past what the rate can hold: it is held under that, and asked to be
// right further down.
fn high_part(w: f64, q: f64) -> Fitted {
    if w < 0.6 * PI {
        return high_cut(w, q);
    }
    let at = [0.45 * PI, 0.9 * PI];
    let asked = at.map(|at| {
        let x = at / w;
        1.0 / ((1.0 - x * x).powi(2) + (x / q).powi(2))
    });
    through(poles(w.min(0.95 * PI), q), 1.0, at, asked)
}

// Over this many radians a sample part of a notch may be fitted higher up and
// not where it rings.
const NOTCH_MEND: f64 = 0.9 * PI;

// Part of a notch: nothing at `w`, the notch's own pitch, and right at the
// bottom. Its poles are where the analog ones ring, held under what the rate
// has; or, for one that rings near there or past it, those that make it right
// at two more pitches, whichever comes nearest all the way up.
fn notch_part(w: f64, part: Analog) -> Fitted {
    let [wide, square] = part;
    let ring = square.sqrt();
    let b = [1.0, -2.0 * w.cos(), 1.0];
    let bottom = (b[0] + b[1] + b[2]).powi(2) * square * square;
    // As many times down as its poles are to have it.
    let whole = |a: [f64; 2]| Fitted {
        b: b.map(|b| b * (1.0 + a[0] + a[1]) / bottom.sqrt()),
        a,
    };
    let rings = whole(poles((w * ring).min(0.95 * PI), ring / wide));
    if w * ring < NOTCH_MEND {
        return rings;
    }
    // One over what is asked, over the square of what its zeros leave, and
    // those zeros' power over the same.
    let under = |at: f64| {
        let x = at / w;
        (square - x * x).powi(2) + (wide * x).powi(2)
    };
    let zeros = |at: f64| {
        let left = 2.0 * (at.cos() - w.cos()) / (1.0 - (at / w).powi(2));
        left * left
    };
    let through = |at: [f64; 2]| {
        let [one, two] = at.map(phi);
        let need = [
            zeros(at[0]) * under(at[0]) - bottom * one[0],
            zeros(at[1]) * under(at[1]) - bottom * two[0],
        ];
        let det = one[1] * two[2] - one[2] * two[1];
        let power = [
            bottom,
            (need[0] * two[2] - one[2] * need[1]) / det,
            (one[1] * need[1] - need[0] * two[1]) / det,
        ];
        let half = 0.5 * (power[0].sqrt() + power[1].max(0.0).sqrt());
        // One that is the power of no filter at some pitch is no use.
        (power[1] > 0.0 && half * half + power[2] > 0.0).then(|| {
            let a = numerator(power);
            whole([a[1] / a[0], a[2] / a[0]])
        })
    };
    let worst = |fit: &Fitted| {
        (1..24)
            .map(|k| k as f64 / 24.0 * 0.92 * PI)
            .filter(|at| (at / w - 1.0).abs() > 0.02)
            .map(|at| {
                let is = fit.b[0].powi(2) * zeros(at) * under(at) / dot(powers(fit.a), phi(at));
                is.ln().abs()
            })
            .fold(0.0, |all: f64, one| match one.is_finite() {
                true => all.max(one),
                false => f64::INFINITY,
            })
    };
    [
        [0.5, 0.92],
        [0.7, 0.92],
        [0.8, 0.88],
        [0.3, 0.7],
        [0.6, 0.8],
    ]
    .into_iter()
    .filter_map(|at| through(at.map(|at| at * PI + 1e-3)))
    .map(|fit| (worst(&fit), fit))
    .fold((worst(&rings), rings), |best, one| {
        if one.0 < best.0 { one } else { best }
    })
    .1
}

// The part of one at its pitch: right there, and well up its slope.
fn middle_part(w: f64, q: f64) -> Fitted {
    let far = (4.0 * w).min(0.9 * PI);
    if far < 1.2 * w {
        return band_pass(w, q);
    }
    let x = far / w;
    let slope = (x / q).powi(2);
    let asked = [1.0, slope / ((1.0 - x * x).powi(2) + slope)];
    through(poles(w, q), 0.0, [w, far], asked)
}

// A band pass: nothing at the bottom, all of it at its pitch, and
// level there.
fn band_pass(w: f64, q: f64) -> Fitted {
    let a = poles(w, q);
    let (p, pa) = (phi(w), powers(a));
    let r1 = dot(pa, p);
    let r2 = -pa[0] + pa[1] + 4.0 * (p[0] - p[1]) * pa[2];
    let big2 = (r1 - r2 * p[1]) / (4.0 * p[1] * p[1]);
    let big1 = (r2 + 4.0 * (p[1] - p[0]) * big2).max(0.0);
    let b1 = -0.5 * big1.sqrt();
    let b0 = 0.5 * ((big2 + b1 * b1).max(0.0).sqrt() - b1);
    Fitted {
        b: [b0, b1, -b0 - b1],
        a,
    }
}

// A notch: nothing at its pitch, all of it at the bottom.
fn notch(w: f64, q: f64) -> Fitted {
    let a = poles(w, q);
    let gain = (1.0 + a[0] + a[1]) / (4.0 * (0.5 * w).sin().powi(2));
    Fitted {
        b: [gain, -2.0 * w.cos() * gain, gain],
        a,
    }
}

// A 12 dB an octave high shelf `lift` times up (over 1), its corner
// at `of_top` of half the sample rate: Vicanek's fit, right at the
// bottom, at the top, and at two pitches between that were chosen
// by trying. A corner above the top is still a shelf.
fn high_shelf(of_top: f64, lift: f64) -> Fitted {
    let fc4 = of_top.powi(4);
    let at = |f: f64| {
        let f4 = f.powi(4);
        (
            (fc4 + f4 * lift) / (fc4 + f4 / lift),
            (0.5 * PI * f).sin().powi(2),
        )
    };
    let top = (fc4 + lift) / (fc4 + 1.0 / lift);
    let (h1, p1) = at(of_top / (0.160 + 1.543 * of_top * of_top).sqrt());
    let (h2, p2) = at(of_top / (0.947 + 3.806 * of_top * of_top).sqrt());
    let (d1, d2) = ((h1 - 1.0) * (1.0 - p1), (h2 - 1.0) * (1.0 - p2));
    let (c11, c21) = (-p1 * d1, -p2 * d2);
    let (c12, c22) = (p1 * p1 * (top - h1), p2 * p2 * (top - h2));
    let alpha1 = (c22 * d1 - c12 * d2) / (c11 * c22 - c12 * c21);
    let alpha2 = (d1 - c11 * alpha1) / c12;
    let a = numerator([1.0, alpha2, 0.25 * (alpha1 - alpha2)]);
    let b = numerator([1.0, top * alpha2, 0.25 * (alpha1 - top * alpha2)]);
    Fitted {
        b: [b[0] / a[0], b[1] / a[0], b[2] / a[0]],
        a: [a[1] / a[0], a[2] / a[0]],
    }
}

// A first order section, fitted to the power its analog self has at
// three pitches: the bottom, its corner at `w`, and the top. Pole
// and zero are both found, so it is right at all three.
fn first(w: f64, power_at: impl Fn(f64) -> f64) -> Fitted {
    let p = phi(w);
    let (bottom, corner, top) = (power_at(0.0), power_at(1.0), power_at(PI / w));
    // The bottom's power over the pole's: `a1` is the pole's at the
    // top, with 1 at the bottom.
    let a1 = (p[0] * (corner - bottom) / (p[1] * (top - corner))).max(1e-12);
    let (ra, rb0, rb1) = (a1.sqrt(), bottom.sqrt(), (top * a1).sqrt());
    let a0 = 0.5 * (1.0 + ra);
    Fitted {
        b: [0.5 * (rb0 + rb1) / a0, 0.5 * (rb0 - rb1) / a0, 0.0],
        a: [0.5 * (1.0 - ra) / a0, 0.0],
    }
}

// A 6 dB an octave low cut: nothing at the bottom, rising from it
// as its analog self does, and right at its corner. The top is left
// to the mending section, which a fit at the top instead would leave
// nothing for and be out lower down.
fn low_cut_6(w: f64) -> Fitted {
    let p = phi(w);
    let rise = 4.0 / (w * w);
    let a1 = ((2.0 * rise * p[1] - p[0]) / p[1]).max(1e-12);
    let (ra, rb) = (a1.sqrt(), rise.sqrt());
    let a0 = 0.5 * (1.0 + ra);
    Fitted {
        b: [0.5 * rb / a0, -0.5 * rb / a0, 0.0],
        a: [0.5 * (1.0 - ra) / a0, 0.0],
    }
}

// A 6 dB an octave high shelf `lift` times up (over 1).
fn high_shelf_6(w: f64, lift: f64) -> Fitted {
    let a = lift.sqrt();
    first(w, |x| (1.0 + (a * x).powi(2)) / (1.0 + (x / a).powi(2)))
}

// The power of a 12 dB an octave high shelf `root` to the fourth up in
// power at `x` times its pitch, its bend as wide as `q`.
fn shelf_power(root: f64, q: f64, x: f64) -> f64 {
    let power = |c: [f64; 3]| (c[0] - c[2] * x * x).powi(2) + (c[1] * x).powi(2);
    let bend = root.sqrt() / q;
    root * root * power([1.0, bend, root]) / power([root, bend, 1.0])
}

// A 12 dB an octave high shelf `lift` times up at `w`, its bend as wide
// as `q`: found by least squares as the mending section is, at sixteen
// pitches from well under it to the top and at half the rate, starting
// from the shelf that has no width. There is no one pitch or two that will
// do for every width as there is for that one. The lightest pull toward
// where it started that comes within a twentieth of a dB is the one kept,
// or the nearest there was; there always is one, since held all the way
// back it is where it started. It is one of `row` such in a
// row: what each is out by adds up, so they are to be nearer, and are not
// looked for as long, which comes to the same within a hundredth.
fn shaped_shelf(w: f64, lift: f64, q: f64, row: usize) -> Fitted {
    const AT: usize = 16;
    const NEAR: f64 = 0.05;
    let alone = row == 1;
    let near = if alone { NEAR } else { NEAR / (4 * row) as f64 };
    let (goes, pulls): (usize, &[f64]) = match alone {
        true => (5, &[1e-10, 1e-8, 1e-6, 1e-4, 1e-3, 1e-2, 1e-1]),
        false => (3, &[1e-10, 1e-6, 1e-3, 1e-1]),
    };
    let root = lift.sqrt();
    let start = high_shelf(w / PI, lift);
    let (low, high) = ((w / 6.0).min(PI / 12.0), 0.93 * PI);
    // A bend sharper than a shelf can be set to, as one of a steep one's
    // is, happens between those: every other one is round it instead.
    const ROUND: [f64; AT / 2] = [-1.6, -0.9, -0.5, -0.2, 0.0, 0.3, 0.7, 1.3];
    let sharp = q > EQ_SHELF_Q.1 as f64;
    let turns: [f64; AT + 1] = std::array::from_fn(|k| match k {
        AT => PI,
        _ if sharp && k % 2 == 1 => (w * (ROUND[k / 2] / q).exp()).min(high),
        _ => low * (high / low).powf(k as f64 / (AT - 1) as f64),
    });
    let p = turns.map(phi);
    let want = turns.map(|turn| shelf_power(root, q, turn / w));
    // With one at the bottom of both, as powers, over and under.
    let under = powers(start.a);
    let over = powers([start.b[1] / start.b[0], start.b[2] / start.b[0]]);
    let [over, under] = [over, under].map(|c| [1.0, c[1] / c[0], c[2] / c[0]]);
    let worst = |top: [f64; 3], under: [f64; 3]| {
        (0..AT)
            .map(|k| (dot(top, p[k]) / dot(under, p[k]) / want[k]).ln().abs())
            .fold(0.0, f64::max)
            * (10.0 / std::f64::consts::LN_10)
    };
    // What each has to be for a filter to have it.
    let sound = |c: [f64; 3]| {
        let half = 0.5 * (1.0 + c[1].max(0.0).sqrt());
        c.iter().all(|v| v.is_finite()) && c[1] > 0.0 && half * half + c[2] >= 0.0
    };
    let mut best = (worst(over, under), over, under);
    let rests = [[over[1], over[2], under[1], under[2]], [1.0, 0.0, 1.0, 0.0]];
    'pulls: for (k, rest) in rests.into_iter().enumerate() {
        if !alone && k > 0 && best.0 < NEAR {
            break;
        }
        for pull in pulls {
            let mut bottom = under;
            for _ in 0..goes {
                let mut m = [[0.0; 5]; 4];
                for k in 0..=AT {
                    let heed = if k == AT { 0.3 } else { 1.0 } / (want[k] * dot(bottom, p[k]));
                    let row = [p[k][1], p[k][2], -want[k] * p[k][1], -want[k] * p[k][2]]
                        .map(|v| v * heed);
                    let to = (want[k] - 1.0) * p[k][0] * heed;
                    for i in 0..4 {
                        (0..4).for_each(|j| m[i][j] += row[i] * row[j]);
                        m[i][4] += row[i] * to;
                    }
                }
                for i in 0..4 {
                    let tame = pull * m[i][i];
                    m[i][i] += tame;
                    m[i][4] += tame * rest[i];
                }
                let Some(x) = solved(m) else { break };
                let (top, new) = ([1.0, x[0], x[1]], [1.0, x[2], x[3]]);
                if !sound(top) || !sound(new) {
                    break;
                }
                bottom = new;
                let off = worst(top, new);
                if off < best.0 {
                    best = (off, top, new);
                }
                if off < near {
                    break 'pulls;
                }
            }
        }
    }
    let (b, a) = (numerator(best.1), numerator(best.2));
    Fitted {
        b: b.map(|v| v / a[0]),
        a: [a[1] / a[0], a[2] / a[0]],
    }
}

// How many sections a straight tilt is, two first order steps in each,
// and the pitches the steps are spread over.
const STAIRS: usize = 6;
const STAIR_HZ: (f64, f64) = (4.0, 60_000.0);
// Under this pitch a straight tilt is level.
const STRAIGHT_FROM: f64 = 10.0;

// A straight tilt of `gain_db` over five octaves. A pole and then a zero,
// over and over at even steps of pitch, come to a straight line as steep
// as how far each zero is before its pole, with a ripple in it smaller
// than can be drawn. Each pair is fitted as every first order section
// here is, at the bottom, in the middle and at the top. The whole is put
// at the level asked for at `level`, a pitch in radians a sample and in dB.
fn straight(rate: f64, gain_db: f64, level: (f64, f64)) -> [Coefs; STAIRS] {
    let whole = (STAIR_HZ.1 / STAIR_HZ.0).ln() / (2 * STAIRS) as f64;
    let steep = gain_db.abs() / 5.0 / (20.0 * 2f64.log10());
    let apart = (0.5 * steep * whole).exp();
    let step = |k: usize| {
        let hz = STAIR_HZ.0 * (whole * (k as f64 + 0.5)).exp();
        let middle = hz.min(0.25 * rate);
        let of = |x: f64| {
            let x = x * middle / hz;
            (1.0 + (x * apart).powi(2)) / (1.0 + (x / apart).powi(2))
        };
        first(2.0 * PI * middle / rate, of)
    };
    let mut made: [Coefs; STAIRS] = std::array::from_fn(|k| {
        let both = step(2 * k).then(step(2 * k + 1));
        match gain_db < 0.0 {
            true => both.inverse(),
            false => both,
        }
        .svf()
    });
    let t = (0.5 * level.0).tan();
    let power: f64 = made.iter().map(|c| power_at(c, t)).product();
    let by = 10f64.powf(level.1 / 20.0) / power.sqrt();
    (2..5).for_each(|i| made[0][i] *= by);
    made
}

// One second order top or bottom as an analog circuit has it, s squared and
// then these: how much of s, and how much without.
type Analog = [f64; 2];

// A flat bell is a bell in another measure. With `v` as `q` times the
// pitch less one over the pitch, a bell's power is `v` squared and `root`
// squared over the same with one over `root`; a flat one has `v` to twice
// the `order` for `v` squared. So it is all of its gain at its middle and
// half at the same two pitches as a bell, whatever the order, and leaves
// both later and faster the higher that is.
//
// These are the parts of the top or the bottom of it, `r` being `root` or
// one over it: roots spread round half a circle in `v`, as a Butterworth
// filter's are, each of which is two in pitch, one either side.
fn flat_parts(order: f64, q: f64, r: f64) -> [Analog; SECTIONS] {
    let far = r.powf(1.0 / order) / q;
    let mut out = [[far, 1.0]; SECTIONS];
    for pair in 0..between::pairs(order) {
        let turn = PI * (0.5 + (2 * pair + 1) as f64 / (2.0 * order));
        // Half the root, and the root of its square less one.
        let (re, im) = (0.5 * far * turn.cos(), 0.5 * far * turn.sin());
        let (a, b) = (re * re - im * im - 1.0, 2.0 * re * im);
        let size = a.hypot(b);
        let side = ((size + a) * 0.5).max(0.0).sqrt();
        let up = ((size - a) * 0.5).max(0.0).sqrt().copysign(b);
        let mut two = [(re + side, im + up), (re - side, im - up)]
            .map(|(re, im)| [-2.0 * re, re * re + im * im]);
        if two[0][1] < two[1][1] {
            two.swap(0, 1);
        }
        out[2 * pair..2 * pair + 2].copy_from_slice(&two);
    }
    out
}

// All the tops and the bottoms of one `slope` dB an octave, and how many. A
// step of what is between the sixes is a root with no turn to it.
fn flat_whole(slope: u32, q: f64, root: f64, rungs: &Rungs) -> ([[Analog; SECTIONS]; 2], usize) {
    let order = slope as f64 / SLOPE_STEP as f64;
    let mut parts = [root, 1.0 / root].map(|r| flat_parts(order, q, r));
    if between::order(slope).is_none() {
        return (parts, order as usize);
    }
    let mut count = 2 * between::pairs(order);
    // They are a shelf's, and a bell is all there where a shelf is not.
    for [pole, zero] in rungs.iter() {
        (parts[0][count], parts[1][count]) = ([pole / q, 1.0], [zero / q, 1.0]);
        count += 1;
    }
    (parts, count)
}

// The power of one over another at `x` times the band's pitch.
fn parts_power(top: &Analog, under: &Analog, x: f64) -> f64 {
    let of = |c: &Analog| (c[1] - x * x).powi(2) + (c[0] * x).powi(2);
    of(top) / of(under)
}

// One section of a flat bell, with its poles where the analog ones ring.
// Its top is right at the bottom of hearing and at two pitches more, the
// ring and half way down to it. High up, where a ring may be past what the
// rate can hold, no two will do for every one, so a few are tried and the
// nearest round the ring is kept.
fn flat_section(w: f64, top: &Analog, under: &Analog, rate: f64) -> Fitted {
    // As shares of the ring, those of `BY` in how wide it is.
    const ROUND: [f64; 10] = [-1.4, -0.8, -0.4, -0.2, -0.1, 0.0, 0.1, 0.2, 0.4, 0.8];
    const BY: [(f64, f64); 6] = [
        (-0.5, 0.0),
        (-0.25, 0.0),
        (-0.25, 0.25),
        (0.0, 0.25),
        (0.0, 0.5),
        (-0.5, 0.5),
    ];
    const TRIES: [(f64, f64); 6] = [
        (0.5, 1.0),
        (0.7, 1.0),
        (1.0, 1.5),
        (1.0, 9.0),
        (0.8, 9.0),
        (0.5, 9.0),
    ];
    let ring = under[1].sqrt();
    let at = (w * ring).min(0.95 * PI);
    let heard = (2.0 * PI * TOP_HZ / rate).min(0.95 * PI);
    let wide = (under[0] / ring).min(1.0);
    let a = poles(at, ring / under[0]);
    let pa = powers(a);
    let asked = |turn: f64| parts_power(top, under, turn / w);
    let none = pa[0] * asked(0.0);
    let fit = |(low, high): (f64, f64)| {
        let (one, two) = (low * at, (high * at).min(0.98 * PI));
        let (p, r) = (phi(one), phi(two));
        let to = |turn: f64, p: &[f64; 3]| dot(pa, *p) * asked(turn) - none * p[0];
        let (up, over) = (to(one, &p), to(two, &r));
        let det = p[1] * r[2] - p[2] * r[1];
        let power = [
            none,
            (up * r[2] - p[2] * over) / det,
            (p[1] * over - up * r[1]) / det,
        ];
        // One that is the power of no filter at some pitch is no use.
        let half = 0.5 * (power[0].max(0.0).sqrt() + power[1].max(0.0).sqrt());
        (power[1] > 1e-9 * none && half * half + power[2] > 0.0).then(|| numerator(power))
    };
    let first = fit(TRIES[0]);
    if let (true, Some(b)) = (at < CUT_MEND, first) {
        return Fitted { b, a };
    }
    let worst = |b: [f64; 3]| {
        let over = [
            (b[0] + b[1] + b[2]).powi(2),
            (b[0] - b[1] + b[2]).powi(2),
            -4.0 * b[0] * b[2],
        ];
        let off = |share: f64| {
            let turn = ((1.0 + share * wide) * at).clamp(0.2 * at, heard);
            let p = phi(turn);
            (dot(over, p) / dot(pa, p) / asked(turn)).ln().abs()
        };
        // One that is not a number is as far off as can be.
        ROUND
            .into_iter()
            .map(off)
            .fold(0.0, |all: f64, one| match one.is_finite() {
                true => all.max(one),
                false => f64::INFINITY,
            })
    };
    // What there always is: its zeros where the analog ones are, as its
    // poles are, and right at the bottom.
    let own = top[1].sqrt();
    let z = poles((w * own).min(0.95 * PI), own / top[0]);
    let up = (none / powers(z)[0]).sqrt();
    let plain = [up, up * z[0], up * z[1]];
    let mut best = (worst(plain), plain);
    let near = BY.map(|(low, high)| (1.0 + low * wide, 1.0 + high * wide));
    for b in TRIES.iter().chain(&near).filter_map(|tried| fit(*tried)) {
        let off = worst(b);
        if off < best.0 {
            best = (off, b);
        }
    }
    Fitted { b: best.1, a }
}

// One second order top over one bottom as a section, both in the band's
// pitches and that at `w`, turned over where it is a cut: fitted, or low
// down made the usual way.
fn second(w: f64, top: &Analog, under: &Analog, cut: bool, rate: f64) -> Coefs {
    if w * under[1].sqrt() >= FLAT_LOW {
        let fit = flat_section(w, top, under, rate);
        return if cut { fit.inverse() } else { fit }.svf();
    }
    let (top, under) = if cut { (under, top) } else { (top, under) };
    let ring = under[1].sqrt();
    let k = under[0] / ring;
    [
        (0.5 * w * ring).tan(),
        k,
        1.0,
        top[0] / ring - k,
        top[1] / under[1] - 1.0,
    ]
}

// A flat bell's sections, as a lift: turned over for a cut, so that a cut
// is exactly what undoes it.
fn flat_bell(w: f64, lift: f64, band: &EqBand, rate: f64) -> ([Coefs; SECTIONS], usize) {
    let (slope, cut) = (band.flatness().unwrap_or(0), band.gain_db < 0.0);
    let ([tops, unders], count) = flat_whole(slope, band.q as f64, lift.sqrt(), &Rungs::of(band));
    let made = std::array::from_fn(|k| {
        let (top, under) = (&tops[k], &unders[k]);
        if k >= count {
            return THROUGH;
        }
        second(w, top, under, cut, rate)
    });
    (made, count)
}

// A notch or a band pass with steep sides: `order` of them in a row, tuned
// either side of its pitch and each as wide as a Butterworth filter's, in the
// measure `flat_parts` has. What they come to is `v` to twice the order, or
// one, over the two together.
//
// A band pass's go in twos, one that rings over the pitch and one as far
// under it: those are a high cut and a low cut for the same sum, and each of
// them is right on its slope up to the top, where a band pass is not.
fn steep_sides(w: f64, q: f64, (order, passes): (usize, bool), rate: f64) -> [Coefs; SECTIONS] {
    let unders = flat_parts(order as f64, q, 1.0);
    let mut made = std::array::from_fn(|k| {
        let [wide, square] = unders[k];
        let ring = square.sqrt();
        if k >= order {
            return THROUGH;
        }
        let narrow = ring / wide;
        let at = (w * ring).min(0.95 * PI);
        if passes && k < order / 2 * 2 {
            let over = k % 2 == 0;
            let mut c = match (w * ring < LOW, over) {
                (true, true) => plain(at, narrow, [0.0, 0.0, 1.0]),
                (true, false) => plain(at, narrow, [1.0, -1.0 / narrow, -1.0]),
                (false, true) => high_part(w * ring, narrow).svf(),
                (false, false) => low_cut(at, narrow, true).svf(),
            };
            if over {
                c[2..].iter_mut().for_each(|one| *one /= q * q * square);
            }
            return c;
        }
        if w * ring < LOW {
            let g = (0.5 * w * ring).tan();
            return match passes {
                true => [g, 1.0 / narrow, 0.0, 1.0 / (q * ring), 0.0],
                false => [g, 1.0 / narrow, 1.0, -1.0 / narrow, 1.0 / square - 1.0],
            };
        }
        // The one in the middle of an odd few, at the band's own pitch.
        if passes {
            return middle_part(at, narrow).svf();
        }
        notch_part(w, unders[k]).svf()
    });
    if passes {
        // Whole at its pitch, whatever each is out by there.
        let t = (0.5 * w.min(2.0 * PI * TOP_HZ / rate)).tan();
        let power: f64 = made[..order].iter().map(|c| power_at(c, t)).product();
        let asked = |x: f64| 1.0 / (1.0 + (q * (x - 1.0 / x)).powi(2 * order as i32));
        let x = w.min(2.0 * PI * TOP_HZ / rate) / w;
        let by = (asked(x) / power).sqrt();
        made[0][2..].iter_mut().for_each(|one| *one *= by);
    }
    made
}

// ---- each shape the usual way, for the lowest pitches

fn plain(w: f64, q: f64, mix: [f64; 3]) -> Coefs {
    [(0.5 * w).tan(), 1.0 / q, mix[0], mix[1], mix[2]]
}

// ---- a band as its sections

// The Q of each pair of poles of a Butterworth cut of `order`, the
// sharpest first.
fn butterworth(order: f64, pair: usize) -> f64 {
    1.0 / (2.0 * ((2 * pair + 1) as f64 * PI / (2.0 * order)).sin())
}

// A low cut's section at `w` with one of its two zeros at `zero` times its
// pitch and not at nothing, as loud at the pitch as an analog one is. What
// it was gives how much of it is high, and what it now has of its band
// output is that one zero.
fn with_zero(low_cut: Coefs, w: f64, zero: f64) -> Coefs {
    let [g, k, up, ..] = low_cut;
    let t = (0.5 * w).tan();
    let made = |z: f64| [g, k, up, up * (z - k), -up];
    // As far up from its corner as the zero is.
    let c = made(zero * t / g);
    let by = (1.0 + zero * zero) * power_at(&low_cut, t) / power_at(&c, t);
    let by = by.sqrt();
    [g, k, c[2] * by, c[3] * by, c[4] * by]
}

// The steps between two sixes as sections after the `count` there are, two
// to each: of a high cut or a high shelf that lifts at `w`, or of a `low`
// cut, or `undone`, what takes a shelf back.
fn add_rungs(
    out: &mut [Coefs; SECTIONS],
    count: usize,
    (w, rungs): (f64, &Rungs),
    (low, undone): (bool, bool),
) -> usize {
    let mut steps = rungs.iter();
    // Whole at the end that is kept.
    let one = |[pole, zero]: [f64; 2]| {
        let middle = (w * (pole * zero).sqrt()).min(0.5 * PI);
        let up = if low { 1.0 } else { (pole / zero).powi(2) };
        let of = |x: f64| {
            let x = (x * middle / w).powi(2);
            up * (x + zero * zero) / (x + pole * pole)
        };
        first(middle, of)
    };
    let mut count = count;
    while let Some(step) = steps.next() {
        let next = steps.next();
        let two = [step, next.unwrap_or([step[0]; 2])];
        out[count] = match two.iter().flatten().all(|at| w * at < FLAT_LOW) {
            true => {
                let [[p1, z1], [p2, z2]] = match undone {
                    true => two.map(|[pole, zero]| [zero, pole]),
                    false => two,
                };
                let ring = (p1 * p2).sqrt();
                let up = if low { 1.0 } else { p1 * p2 / (z1 * z2) };
                let k = (p1 + p2) / ring;
                let mix = [1.0, (z1 + z2) / ring - k, z1 * z2 / (p1 * p2) - 1.0];
                let mix = mix.map(|by| by * up);
                [(0.5 * w * ring).tan(), k, mix[0], mix[1], mix[2]]
            }
            false => {
                let fit = match next {
                    Some(next) => one(step).then(one(next)),
                    None => one(step),
                };
                if undone { fit.inverse() } else { fit }.svf()
            }
        };
        count += 1;
    }
    count
}

// A wall, as six pairs of poles each with a pair of zeros past the
// corner: where the poles ring, how sharply, and where the zeros are,
// each pitch against the corner and as a high cut has them. A low cut
// is the same turned over. It is an elliptic filter of the twelfth
// order, 0.01 dB of ripple and 96 dB down past it, put so that it is 3
// dB down at its corner as every other cut is. The page draws it from
// the same numbers (`WALL` in `kit/ui/kit.js`).
//
// Steeper can be had: sixteen poles do the same in 0.7 of a semitone,
// and ring four times as long (`docs/eq.md`, "A wall"), which is late
// news to a compressor.
const WALL: [[f64; 3]; 6] = [
    [0.996_747_316, 25.733_308_045, 1.167_641_035],
    [0.969_269_508, 7.521_872_418, 1.213_662_970],
    [0.906_118_468, 3.532_631_435, 1.333_335_881],
    [0.793_269_558, 1.809_181_312, 1.616_004_625],
    [0.624_819_184, 0.952_025_605, 2.401_390_739],
    [0.454_504_258, 0.553_038_879, 6.751_763_967],
];

// Its sections at `w`. Made the usual way: what that squeezes at the
// top is how soon past its corner a wall is down, which is sooner.
fn wall(w: f64, low: bool) -> [Coefs; WALL.len()] {
    WALL.map(|[ring, q, zero]| {
        let (ring, zero) = match low {
            true => (1.0 / ring, 1.0 / zero),
            false => (ring, zero),
        };
        let k = 1.0 / q;
        let far = (zero / ring).powi(2);
        // Whole on the side that is kept: far over the corner for a low
        // cut, far under it for a high one.
        let up = if low { 1.0 } else { 1.0 / far };
        let g = (0.5 * w).tan() * ring;
        [g, k, up, -k * up, (far - 1.0) * up]
    })
}

// A steep high shelf `lift` times up, or turned over for a cut. As a power
// it is a Butterworth filter's: one and `root` squared times the pitch to
// twice the `order`, over one and the same over `root` squared. That is so
// many 12 dB an octave shelves at the same pitch, each with an even share
// of the gain and a bend as wide as one of the filter's pairs of poles,
// and where the order is odd one of 6 as well with half a share. Between
// two orders what is left over is in steps (`between`).
fn steep_shelf(w: f64, lift: f64, band: &EqBand, cut: bool) -> ([Coefs; SECTIONS], usize) {
    let slope = band.steepness().unwrap_or(0);
    let order = slope as f64 / SLOPE_STEP as f64;
    let share = lift.powf(2.0 / order);
    let pairs = between::pairs(order);
    let whole = between::order(slope).is_none();
    let count = pairs + usize::from(whole && slope / SLOPE_STEP % 2 == 1);
    let mut made = std::array::from_fn(|pair| {
        if pair >= count {
            return THROUGH;
        }
        let odd = pair == pairs;
        let q = if odd { 1.0 } else { butterworth(order, pair) };
        if !odd && w < SHAPED_LOW {
            let gain = if cut { 1.0 / share } else { share };
            return low_made_shelf(w, q, gain.sqrt());
        }
        let fit = match odd {
            true => high_shelf_6(w, share.sqrt()),
            false => shaped_shelf(w, share, q, count + 1),
        };
        if cut { fit.inverse() } else { fit }.svf()
    });
    let rungs = Rungs::of(band);
    let count = add_rungs(&mut made, count, (w, &rungs), (false, cut));
    let up = if cut { 1.0 / rungs.up() } else { rungs.up() };
    made[0][2..].iter_mut().for_each(|by| *by *= up);
    (made, count)
}

// A 12 dB an octave high shelf `root` squared times up, made the usual way.
fn low_made_shelf(w: f64, q: f64, root: f64) -> Coefs {
    let mix = [root * root, (1.0 - root) * root / q, 1.0 - root * root];
    let mut c = plain(w, q, mix);
    c[0] *= root.sqrt();
    c
}

// A cut that is no wall as its sections, and how many: the first `rising` of
// a low one's pairs are as `low_cut` has those that rise.
fn plain_cut(band: &EqBand, w: f64, rising: usize) -> ([Coefs; SECTIONS], usize) {
    let mut out = [THROUGH; SECTIONS];
    let order = band.slope as f64 / SLOPE_STEP as f64;
    let low = band.shape == Shape::LowCut;
    let pairs = between::pairs(order);
    for (pair, section) in out.iter_mut().enumerate().take(pairs) {
        // The sharpest pair is the one that rings at the
        // corner, and the one Q is the handle of.
        let q = match pair {
            0 => butterworth(order, 0) * band.q as f64 / EQ_Q_FLAT as f64,
            _ => butterworth(order, pair),
        };
        *section = match (w < LOW, low) {
            (true, true) => plain(w, q, [1.0, -1.0 / q, -1.0]),
            (true, false) => plain(w, q, [0.0, 0.0, 1.0]),
            (false, true) => low_cut(w, q, pair < rising).svf(),
            (false, false) => high_cut(w, q).svf(),
        };
    }
    if band.between().is_none() {
        if order % 2.0 == 1.0 {
            out[pairs] = match low {
                true => low_cut_6(w),
                false => first(w, |x| 1.0 / (1.0 + x * x)),
            }
            .svf();
        }
        return (out, pairs + (order % 2.0) as usize);
    }
    let mut rungs = Rungs::of(band);
    if low {
        let zero;
        (rungs, zero) = rungs.low();
        if let Some(zero) = zero {
            out[0] = with_zero(out[0], w, zero);
        }
    }
    let count = add_rungs(&mut out, pairs, (w, &rungs), (low, false));
    out[0][2..].iter_mut().for_each(|by| *by *= rungs.up());
    (out, count)
}

// The sections a band is, and how many.
fn sections(band: &EqBand, rate: f64) -> ([Coefs; SECTIONS], usize) {
    let mut out = [THROUGH; SECTIONS];
    if !band.on {
        return (out, 0);
    }
    let band = band.held(rate);
    let w = 2.0 * PI * band.hz as f64 / rate;
    // At each step of one that follows the level as well.
    let q = band.narrow();
    let gain = 10f64.powf(band.gain_db as f64 / 20.0);
    let (lift, cut) = (gain.max(1.0 / gain), gain < 1.0);
    let level = (lift - 1.0).abs() < 1e-9 && !band.leans();
    // Up or down, a fit is made as a lift and turned over for a cut,
    // so that a cut is exactly what undoes the lift.
    let turned = |fit: Fitted| match cut {
        true => fit.inverse(),
        false => fit,
    };
    let shelf = |slope: u32| match slope {
        6 => turned(high_shelf_6(w, lift)),
        EQ_SHAPED => turned(shaped_shelf(w, lift, q, 1)),
        _ => turned(high_shelf(w / PI, lift)),
    };
    // How wide the bend of a 12 dB an octave shelf is, and whether it is
    // low enough to be made the usual way.
    let (bend, usual) = match band.is_shaped() {
        true => (q, w < SHAPED_LOW),
        false => (EQ_Q_FLAT as f64, w < LOW && band.slope == 12),
    };
    let root = 10f64.powf(band.gain_db as f64 / 40.0);
    let count = match band.shape {
        Shape::Bell | Shape::LowShelf | Shape::HighShelf | Shape::Tilt if level => 0,
        Shape::LowShelf | Shape::HighShelf if band.curve() != EqCurve::Clean => {
            let (made, count) = old::sections(&band, w, rate);
            out[..count].copy_from_slice(&made[..count]);
            count
        }
        Shape::LowCut | Shape::HighCut if band.curve() != EqCurve::Clean => {
            out[..2].copy_from_slice(&old::cut_sections(&band, w));
            2
        }
        Shape::Bell if band.flatness().is_some() => {
            let count;
            (out, count) = flat_bell(w, lift, &band, rate);
            count
        }
        // A low shelf is a high one the other way up and lifted whole, and
        // a tilt one with the whole brought down by half.
        Shape::LowShelf | Shape::HighShelf | Shape::Tilt if band.steepness().is_some() => {
            let low = band.shape == Shape::LowShelf;
            let count;
            (out, count) = steep_shelf(w, lift, &band, cut != low);
            let whole = match band.shape {
                Shape::LowShelf => gain,
                Shape::Tilt => 1.0 / root,
                _ => 1.0,
            };
            let each = whole.powf(1.0 / count as f64);
            out[..count]
                .iter_mut()
                .for_each(|c| c[2..].iter_mut().for_each(|by| *by *= each));
            count
        }
        Shape::Bell => {
            out[0] = match w < LOW {
                true => plain(w, q * root, [1.0, (root * root - 1.0) / (q * root), 0.0]),
                false => turned(bell(w, lift, q)).svf(),
            };
            1
        }
        Shape::HighShelf => {
            out[0] = match usual {
                true => low_made_shelf(w, bend, root),
                false => shelf(band.slope).svf(),
            };
            1
        }
        // A low shelf is a high shelf the other way up, lifted
        // whole by as much.
        Shape::LowShelf => {
            out[0] = match usual {
                true => {
                    let mut c = plain(w, bend, [1.0, (root - 1.0) / bend, root * root - 1.0]);
                    c[0] /= root.sqrt();
                    c
                }
                false => shelf(band.slope).inverse().scaled(gain).svf(),
            };
            1
        }
        Shape::Tilt if band.is_straight() => {
            let at = (band.hz as f64).clamp(20.0, 0.4 * rate);
            let level = (2.0 * PI * at / rate, analog_db(&band, at));
            let made = straight(rate, band.gain_db as f64, level);
            out[..made.len()].copy_from_slice(&made);
            made.len()
        }
        // A tilt is a high shelf with the whole brought down by half
        // of what it lifts.
        Shape::Tilt => {
            out[0] = match w < LOW && band.slope == 12 {
                true => {
                    let mut c = low_made_shelf(w, EQ_Q_FLAT as f64, root);
                    (2..5).for_each(|i| c[i] /= root);
                    c
                }
                false => shelf(band.slope).scaled(1.0 / root).svf(),
            };
            1
        }
        Shape::LowCut | Shape::HighCut if band.is_wall() => {
            let made = wall(w, band.shape == Shape::LowCut);
            out[..made.len()].copy_from_slice(&made);
            made.len()
        }
        Shape::LowCut | Shape::HighCut => {
            let low = band.shape == Shape::LowCut;
            let mut count;
            (out, count) = plain_cut(&band, w, 0);
            if low && band.slope > SLOPE_STEP && w >= LOW_CUT_MEND {
                // The sections of a steep one are out by turns, one way and
                // the other, and come to less than any alone. So which way
                // they are made, all of them or the one its Q is for, is by
                // what they come to up to the corner, where it is not too
                // far down to hear: nothing after them puts that right.
                let off = |made: &[Coefs]| {
                    [0.12, 0.25, 0.4, 0.6, 0.8, 0.9, 1.0]
                        .map(|x| {
                            let t = (0.5 * x * w).tan();
                            let is: f64 = made.iter().map(|c| power_at(c, t)).product();
                            let asked = analog_db(&band, x * band.hz as f64);
                            let heard = ((asked + 60.0) / 20.0).clamp(0.0, 1.0);
                            (10.0 * is.max(1e-30).log10() - asked).abs() * heard
                        })
                        .into_iter()
                        .fold(0.0, f64::max)
                };
                let mut least = off(&out[..count]);
                for rising in [1, SECTIONS] {
                    let (made, many) = plain_cut(&band, w, rising);
                    let is = off(&made[..many]);
                    if is < least {
                        (out, count, least) = (made, many, is);
                    }
                }
            }
            if !low && band.slope > SLOPE_STEP && w > CUT_MEND {
                // A high cut put high is out round its corner, where
                // its sharpest sections ring: one more section,
                // fitted to what all of them together are out by
                // there, and kept only if they are then nearer.
                let top = 2.0 * PI * TOP_HZ.min(0.45 * rate) / rate;
                // What the sections are out by at a pitch, in dB,
                // counted less the further down the cut is there.
                let short = |turn: f64| {
                    let analog = analog_db(&band, turn * rate / (2.0 * PI));
                    let t = (0.5 * turn).tan();
                    let fitted: f64 = out[..count].iter().map(|c| power_at(c, t)).product();
                    let off = analog - 10.0 * fitted.max(1e-30).log10();
                    (off * ((analog + 40.0) / 20.0).clamp(0.0, 1.0)).clamp(-6.0, 6.0)
                };
                // The fit's twelve pitches and twelve between them.
                let turns: [f64; 2 * MENDS] = std::array::from_fn(|i| {
                    let (k, between) = (i / 2, i % 2 == 1);
                    let next = ROUND_CORNER[(k + 1).min(MENDS - 1)];
                    let share = match between {
                        true => 0.5 * (ROUND_CORNER[k] + next),
                        false => ROUND_CORNER[k],
                    };
                    (w * share).min(top)
                });
                let out_by = turns.map(short);
                let at: [f64; MENDS] = std::array::from_fn(|k| turns[2 * k]);
                let db: [f64; MENDS] = std::array::from_fn(|k| out_by[2 * k]);
                if let Some(section) = mending(db, &at) {
                    let worst = |with: bool| {
                        turns
                            .iter()
                            .zip(&out_by)
                            .map(|(turn, off)| match with {
                                true => {
                                    let mended = power_at(&section, (0.5 * turn).tan());
                                    (off - 10.0 * mended.max(1e-30).log10()).abs()
                                }
                                false => off.abs(),
                            })
                            .fold(0.0, f64::max)
                    };
                    if worst(true) < 0.8 * worst(false) {
                        out[count] = section;
                        count += 1;
                    }
                }
            }
            count
        }
        Shape::Notch | Shape::BandPass if band.sides().is_some() => {
            let order = band.sides().unwrap_or(1);
            out = steep_sides(w, q, (order, band.shape == Shape::BandPass), rate);
            order
        }
        Shape::Notch => {
            out[0] = match w < LOW {
                true => plain(w, q, [1.0, -1.0 / q, 0.0]),
                false => notch(w, q).svf(),
            };
            1
        }
        Shape::BandPass => {
            out[0] = match w < LOW {
                true => plain(w, q, [0.0, 1.0 / q, 0.0]),
                false => band_pass(w, q).svf(),
            };
            1
        }
        // An all pass has no level to fit: it is made the usual way,
        // and what is squeezed toward the top is when, not how much.
        Shape::AllPass => {
            out[0] = plain(w, q, [1.0, -2.0 / q, 0.0]);
            1
        }
    };
    (out, count)
}

// What an analog circuit of the band's kind does at `hz`, in dB:
// what every band is fitted to and held against.
fn analog_db(band: &EqBand, hz: f64) -> f64 {
    10.0 * analog_power(band, hz).max(1e-30).log10()
}

// The same as a ratio of powers.
fn analog_power(band: &EqBand, hz: f64) -> f64 {
    let x = hz / band.hz as f64;
    let q = band.q as f64;
    let root = 10f64.powf(band.gain_db as f64 / 40.0);
    // Powers of second order tops and bottoms, as (1, s, s^2).
    let power = |c: [f64; 3]| (c[0] - c[2] * x * x).powi(2) + (c[1] * x).powi(2);
    let flat = EQ_Q_FLAT as f64;
    // To twice the order, of a slope in dB an octave.
    let raised = |v: f64, slope: u32| match slope % 3 {
        0 => v.powi((slope / 3) as i32),
        _ => v.powf(slope as f64 / 3.0),
    };
    if let Some(ratio) = old::ratio(band) {
        return old::power(&ratio, x);
    }
    if let Some(slope) = band.flatness() {
        // Far off either way it is nothing, and not a number no more.
        let v = raised((q * (x - 1.0 / x)).abs().min(1e9), slope);
        return (v + root * root) / (v + 1.0 / (root * root));
    }
    if let Some(order) = band.sides() {
        // The same measure, gone where it is little or where it is much.
        let v = (q * (x - 1.0 / x)).abs().clamp(1e-9, 1e9);
        let v = v.powi(2 * order as i32);
        return match band.shape {
            Shape::Notch => v / (1.0 + v),
            _ => 1.0 / (1.0 + v),
        };
    }
    if let Some(slope) = band.steepness() {
        let x = if band.shape == Shape::LowShelf {
            1.0 / x
        } else {
            x
        };
        // The same far off, where it is all of its gain.
        let v = raised(x.clamp(1e-9, 1e9), slope);
        let up = (1.0 + root * root * v) / (1.0 + v / (root * root));
        let tilt = if band.shape == Shape::Tilt {
            root * root
        } else {
            1.0
        };
        return up / tilt;
    }
    match band.shape {
        Shape::Bell => power([1.0, root / q, 1.0]) / power([1.0, 1.0 / (root * q), 1.0]),
        Shape::HighShelf if band.is_shaped() => shelf_power(root, q, x),
        // Lifted whole, less a high shelf by as much.
        Shape::LowShelf if band.is_shaped() => root.powi(4) / shelf_power(root, q, x),
        Shape::Tilt if band.is_straight() => {
            let octaves = (hz.max(STRAIGHT_FROM) / band.hz as f64).log2();
            10f64.powf(band.gain_db as f64 * octaves / 50.0)
        }
        Shape::HighShelf | Shape::Tilt if band.slope == 12 => {
            root.powi(2) * power([1.0, root.sqrt() / flat, root])
                / power([root, root.sqrt() / flat, 1.0])
                / if band.shape == Shape::Tilt {
                    root * root
                } else {
                    1.0
                }
        }
        Shape::HighShelf | Shape::Tilt => {
            (1.0 + (root * x).powi(2))
                / (1.0 + (x / root).powi(2))
                / if band.shape == Shape::Tilt {
                    root * root
                } else {
                    1.0
                }
        }
        Shape::LowShelf if band.slope == 12 => {
            root.powi(2) * power([root, root.sqrt() / flat, 1.0])
                / power([1.0, root.sqrt() / flat, root])
        }
        Shape::LowShelf => (root.powi(2) + x * x) / (1.0 / root.powi(2) + x * x),
        Shape::LowCut | Shape::HighCut if band.is_wall() => {
            // A low cut is a high cut with the pitches turned over.
            let x = if band.shape == Shape::LowCut {
                1.0 / x
            } else {
                x
            };
            WALL.iter()
                .map(|[ring, q, zero]| {
                    let y = x / ring;
                    (1.0 - (x / zero).powi(2)).powi(2) / ((1.0 - y * y).powi(2) + (y / q).powi(2))
                })
                .product()
        }
        // Between two sixes, by what they all are: one over one and `x` to
        // twice the order, and its sharpest pair as much sharper as asked.
        Shape::LowCut | Shape::HighCut if band.between().is_some() => {
            let past = if band.shape == Shape::LowCut {
                1.0 / x
            } else {
                x
            };
            // One gentler than a six has no pair to be sharp.
            let (own, q) = match band.slope < SLOPE_STEP {
                true => (flat, flat),
                false => (butterworth(band.slope as f64 / SLOPE_STEP as f64, 0), q),
            };
            power([1.0, 1.0 / own, 1.0])
                / power([1.0, flat / (own * q), 1.0])
                / (1.0 + raised(past.clamp(1e-9, 1e9), band.slope))
        }
        Shape::LowCut | Shape::HighCut => {
            let order = (band.slope / SLOPE_STEP) as usize;
            let of = |pair| butterworth(order as f64, pair);
            let low = band.shape == Shape::LowCut;
            let mut all = 1.0;
            for pair in 0..order / 2 {
                let q = match pair {
                    0 => of(0) * q / flat,
                    _ => of(pair),
                };
                let top = if low { x.powi(4) } else { 1.0 };
                all *= top / power([1.0, 1.0 / q, 1.0]);
            }
            if order % 2 == 1 {
                all *= if low { x * x } else { 1.0 } / (1.0 + x * x);
            }
            all
        }
        Shape::Notch => power([1.0, 0.0, 1.0]) / power([1.0, 1.0 / q, 1.0]),
        Shape::BandPass => (x / q).powi(2) / power([1.0, 1.0 / q, 1.0]),
        Shape::AllPass => 1.0,
    }
}

/// What an analog equaliser's band of this kind does at `hz`, in dB:
/// the curve that was asked for.
pub fn eq_analog_db(band: &EqBand, rate: f32, hz: f32) -> f32 {
    match band.on {
        true => analog_db(&band.held(rate as f64), hz as f64) as f32,
        false => 0.0,
    }
}

// How far a band, fitted, still is from its analog self at each of
// the pitches the top is put right at, in dB. Where the analog
// curve is far down (a cut's slope) the difference is not counted:
// nobody hears it, and putting it right would bend what is heard.
fn short(band: &EqBand, rate: f64, at: &[f64; MENDS]) -> [f64; MENDS] {
    // A wall has nothing to put right: it is flat, and then it is down.
    if !band.on || band.shape == Shape::AllPass || band.is_wall() {
        return [0.0; MENDS];
    }
    let band = band.held(rate);
    let (made, count) = sections(&band, rate);
    let out_by = |w: f64| {
        let analog = analog_db(&band, w * rate / (2.0 * PI));
        let t = (0.5 * w).tan();
        let fitted: f64 = made[..count].iter().map(|c| power_at(c, t)).product();
        let off = analog - 10.0 * fitted.max(1e-30).log10();
        (off * ((analog + 40.0) / 20.0).clamp(0.0, 1.0)).clamp(-6.0, 6.0)
    };
    let all = at.map(out_by);
    if band.steepness().is_none() {
        return all;
    }
    // What a steep shelf put high is out by can be a ripple, and a section
    // made to follow a few pitches of one is further out between them: it
    // is put right only where that is nearer by itself.
    let Some(section) = mending(all, at) else {
        return all;
    };
    const LOOKS: usize = 32;
    let worst = (0..LOOKS).fold((0.0f64, 0.0f64), |worst, k| {
        let w = at[MENDS - 1] * (0.2 + 0.8 * k as f64 / (LOOKS - 1) as f64);
        let off = out_by(w);
        let mended = off - 10.0 * power_at(&section, (0.5 * w).tan()).max(1e-30).log10();
        (worst.0.max(off.abs()), worst.1.max(mended.abs()))
    });
    match worst.1 < worst.0 {
        true => all,
        false => [0.0; MENDS],
    }
}

// The second order section that is level at the bottom and as near
// as can be to `db` up at each of the pitches the top is put right
// at. Its power is (p0 + b1 p1 + b2 p2) over (p0 + a1 p1 + a2 p2),
// which is a straight sum in the four unknowns once both sides are
// multiplied through, so they are found by least squares; and since
// multiplying through weighs each pitch by what is not yet known,
// it is done a few times, each weighing by the last (Sanathanan and
// Koerner's way). A pitch at half the rate, guessed from the last
// two, keeps the fit from running wild above hearing, and a small
// pull toward doing nothing keeps it tame: the lightest pull that
// gives a section that is one is the one kept.
fn mending(db: [f64; MENDS], at: &[f64; MENDS]) -> Option<Coefs> {
    if db.iter().all(|d| d.abs() < 0.002) {
        return None;
    }
    let mut p = [[0.0, 1.0, 0.0]; MENDS + 1];
    let mut want = [0.0; MENDS + 1];
    for k in 0..MENDS {
        (p[k], want[k]) = (phi(at[k]), 10f64.powf(db[k] / 10.0));
    }
    let beyond = db[MENDS - 1] + 0.5 * (db[MENDS - 1] - db[MENDS - 2]);
    want[MENDS] = 10f64.powf(beyond / 10.0);
    [1e-4, 1e-3, 1e-2]
        .into_iter()
        .find_map(|pull| mended(&p, &want, pull))
}

fn mended(p: &[[f64; 3]; MENDS + 1], want: &[f64; MENDS + 1], pull: f64) -> Option<Coefs> {
    // Both top and bottom have to be the power of something at
    // every pitch, not only where they were fitted.
    let sound = |c: [f64; 3]| {
        c.iter().all(|v| v.is_finite())
            && (0..=32).all(|i| {
                let p1 = i as f64 / 32.0;
                let power = c[0] * (1.0 - p1) + c[1] * p1 + c[2] * 4.0 * p1 * (1.0 - p1);
                (0.01..50.0).contains(&power)
            })
    };
    let mut bottom = [1.0, 1.0, 0.0];
    let mut best = None;
    for _ in 0..5 {
        let mut m = [[0.0; 5]; 4];
        for k in 0..=MENDS {
            let heed = if k == MENDS { 0.5 } else { 1.0 } / (want[k] * dot(bottom, p[k]));
            let row = [p[k][1], p[k][2], -want[k] * p[k][1], -want[k] * p[k][2]].map(|v| v * heed);
            let to = (want[k] - 1.0) * p[k][0] * heed;
            for i in 0..4 {
                (0..4).for_each(|j| m[i][j] += row[i] * row[j]);
                m[i][4] += row[i] * to;
            }
        }
        let tame = pull * (m[0][0] + m[1][1] + m[2][2] + m[3][3]) / 4.0;
        for (i, rest) in [1.0, 0.0, 1.0, 0.0].into_iter().enumerate() {
            m[i][i] += tame;
            m[i][4] += tame * rest;
        }
        let Some(x) = solved(m) else { break };
        let (top, under) = ([1.0, x[0], x[1]], [1.0, x[2], x[3]]);
        if !sound(top) || !sound(under) {
            break;
        }
        (bottom, best) = (under, Some((top, under)));
    }
    best.map(|(top, under)| {
        let (b, a) = (numerator(top), numerator(under));
        Fitted {
            b: b.map(|v| v / a[0]),
            a: [a[1] / a[0], a[2] / a[0]],
        }
        .svf()
    })
}

// Four sums in four unknowns, by elimination.
fn solved(mut m: [[f64; 5]; 4]) -> Option<[f64; 4]> {
    for col in 0..4 {
        let pivot = (col..4)
            .max_by(|a, b| m[*a][col].abs().total_cmp(&m[*b][col].abs()))
            .unwrap_or(col);
        m.swap(col, pivot);
        let lead = m[col][col];
        if lead.abs() < 1e-300 {
            return None;
        }
        for row in 0..4 {
            if row != col {
                let by = m[row][col] / lead;
                let from = m[col];
                (col..5).for_each(|k| m[row][k] -= by * from[k]);
            }
        }
    }
    Some(std::array::from_fn(|k| m[k][4] / m[k][k]))
}

// How much one section does where the tangent of half the turn a
// sample is `t`, as a ratio of powers: the quick way, for when many
// are wanted and how far round is not.
fn power_at(c: &Coefs, t: f64) -> f64 {
    let [g, k, m0, m1, m2] = *c;
    let (dr, di) = (g * g - t * t, g * k * t);
    let (nr, ni) = (m0 * dr + m2 * g * g, m0 * di + m1 * g * t);
    (nr * nr + ni * ni) / (dr * dr + di * di)
}

// What one section does at `w` radians a sample: how much, as a
// ratio, and how far round, in radians.
fn section_at(c: &Coefs, w: f64) -> (f64, f64) {
    let [g, k, m0, m1, m2] = *c;
    let t = (0.5 * w).tan();
    let (dr, di) = (g * g - t * t, g * k * t);
    let (nr, ni) = (m0 * dr + m2 * g * g, m0 * di + m1 * g * t);
    let size = ((nr * nr + ni * ni) / (dr * dr + di * di)).sqrt();
    (size, ni.atan2(nr) - di.atan2(dr))
}

/// What one band does at `hz`, in dB, once it has been eased to:
/// for drawing a band's own curve.
pub fn eq_band_db(band: &EqBand, rate: f32, hz: f32) -> f32 {
    let (made, count) = sections(band, rate as f64);
    let w = 2.0 * PI * hz as f64 / rate as f64;
    made[..count]
        .iter()
        .map(|c| 20.0 * section_at(c, w).0.max(1e-12).log10())
        .sum::<f64>() as f32
}

// ---- the equaliser

#[derive(Debug, Clone, Copy)]
struct Section {
    now: Coefs,
    // Half way there: the first smoother's, which the second follows.
    mid: Coefs,
    to: Coefs,
    // What `now` comes to in the filter's own sums.
    sums: [f64; 3],
    // What it remembers, for each of two sides.
    held: [[f64; 2]; 2],
    // Whether each side has yet to be given its first sample.
    cold: [bool; 2],
}

impl Section {
    const fn new() -> Self {
        Self {
            now: THROUGH,
            mid: THROUGH,
            to: THROUGH,
            sums: [0.0; 3],
            held: [[0.0; 2]; 2],
            cold: [true; 2],
        }
    }

    fn sum(&mut self) {
        let (g, k) = (self.now[0], self.now[1]);
        let a = 1.0 / (1.0 + g * (g + k));
        self.sums = [a, g * a, g * g * a];
    }

    #[inline(always)]
    fn next(&mut self, side: usize, x: f64) -> f64 {
        // A section that comes in while a sound is going starts as
        // if that sound had always been at the level it is at now.
        // Started empty, it would take the sound as a sudden step
        // and ring at its own pitch, and that ring would be heard
        // as it is eased in.
        if self.cold[side] {
            (self.cold[side], self.held[side]) = (false, [0.0, x]);
        }
        let [s1, s2] = self.held[side];
        let v3 = x - s2;
        let v1 = self.sums[0] * s1 + self.sums[1] * v3;
        let v2 = s2 + self.sums[1] * s1 + self.sums[2] * v3;
        self.held[side] = [2.0 * v1 - s1 + TINY, 2.0 * v2 - s2 + TINY];
        self.now[2] * x + self.now[3] * v1 + self.now[4] * v2
    }
}

// What a band takes for hearing nothing, as a power: 100 dB down.
const HEARD_LEAST: f64 = 1e-10;

// Where the pole more stands of a band that listens to what is under its
// pitch, in Hz, and of one that listens to what is over, against a quarter
// of the rate.
const UNDER_ALL: f64 = 12.0;
const OVER_ALL: f64 = 20.0;

// How far the level that stands still may be from the plain one, as power.
// They are the same but for rumble under hearing with a note over it, which
// can take the first to nothing.
const APART: f64 = 4.0;

// Power as it stands still under a note, held near the plain square of the
// same, both smoothed.
#[inline(always)]
fn held_near(still: f64, plain: f64) -> f64 {
    still.min(APART * plain).max(plain / APART)
}

// The most of its coming back that a band waits before it begins, as a share
// of the time it takes, and in ms.
const WAITS: f64 = 0.4;
const WAITS_MS: f64 = 40.0;

// What goes on is taken in slowly and forgotten sooner, in ms, so that each of
// a run of hits begins again; and a hit is four times as loud as that, 6 dB,
// which steady noise in a band hardly ever is over itself.
const GOES_ON_MS: [f64; 2] = [150.0, 60.0];
const WAVERS: f64 = 4.0;

// The most of the last while. Two notes beat, and a gain that rides the
// beat adds notes of its own to them; the most of a while as long as a
// beat is the same all the way through it. Kept in `PARTS_HELD` parts, so
// that it costs a comparison a sample.
const PARTS_HELD: usize = 16;

#[derive(Debug, Clone, Copy)]
struct Most {
    parts: [f64; PARTS_HELD],
    at: usize,
    // How many samples a part is, and how many are left of this one.
    each: u32,
    left: u32,
    // The most of the parts that are done, and of this one.
    done: f64,
    now: f64,
}

impl Most {
    const fn new() -> Self {
        Self {
            parts: [0.0; PARTS_HELD],
            at: 0,
            each: 1,
            left: 1,
            done: 0.0,
            now: 0.0,
        }
    }

    fn over(&mut self, samples: f64) {
        self.each = ((samples / PARTS_HELD as f64).ceil() as u32).max(1);
        self.left = self.left.min(self.each);
    }

    #[inline(always)]
    fn next(&mut self, depth: f64) -> f64 {
        self.now = self.now.max(depth);
        let most = self.now.max(self.done);
        self.left -= 1;
        if self.left == 0 {
            self.parts[self.at] = self.now;
            self.at = (self.at + 1) % PARTS_HELD;
            self.done = self.parts.iter().fold(0.0, |most, part| most.max(*part));
            (self.now, self.left) = (0.0, self.each);
        }
        most
    }
}

// How loud everything is, read as a band reads what it hears
// (`Swing::hear`): through a pole under hearing and one over it, for three
// outputs in a row.
#[derive(Debug, Clone, Copy)]
struct Whole {
    // A quarter turn at 1 kHz, which the poles stand against, and them.
    g: f64,
    ends: [f64; 2],
    held: [[f64; 2]; 2],
    smooth: [[f64; 2]; 2],
}

impl Whole {
    fn new(rate: f64) -> Self {
        let g = (PI * 1000.0 / rate).tan();
        Self {
            g,
            ends: [(PI * UNDER_ALL / rate).tan() / g, OVER_ALL / g],
            held: [[0.0; 2]; 2],
            smooth: [[0.0; 2]; 2],
        }
    }

    #[inline(always)]
    fn hear(&mut self, side: usize, x: f64) -> [f64; 2] {
        let (g, [under, over]) = (self.g, self.ends);
        let [first, second] = &mut self.held[side];
        let low = (*first + g * x) / (1.0 + g * under);
        *first = 2.0 * low - *first + TINY;
        let before = (*second + g * low) / (1.0 + g * over);
        *second = 2.0 * before - *second + TINY;
        let now = low - over * before;
        let after = x - under * low - over * now;
        [0.5 * over * over * (now * now - before * after), x * x]
    }

    #[inline(always)]
    fn next(&mut self, left: f64, right: f64, by: f64) {
        let (left, right) = (self.hear(0, left), self.hear(1, right));
        for (i, [first, second]) in self.smooth.iter_mut().enumerate() {
            *first += by * (left[i].max(right[i]) - *first);
            *second += by * (*first - *second);
        }
    }

    #[inline(always)]
    fn power(&self) -> f64 {
        held_near(self.smooth[0][1], self.smooth[1][1])
    }
}

// Every filter of a dynamic band's at each of `STEPS` gains across its range.
type Steps = [[Coefs; STEPS]; SECTIONS];

// All of them wires, on the heap from the first: they are seven thousand
// bytes, four times a band, and a plugin is made on whatever stack it is
// given.
fn wires() -> Box<Steps> {
    match vec![[THROUGH; STEPS]; SECTIONS].try_into() {
        Ok(steps) => steps,
        Err(_) => unreachable!("as many were made as were asked for"),
    }
}

// What a dynamic band keeps: itself at each of `STEPS` gains across
// its range, what it listens through, and how far its gain has
// moved.
#[derive(Debug, Clone)]
struct Swing {
    on: bool,
    // Whether it is still to be dynamic once the move now going is
    // done.
    stay: bool,
    set: EqDynamic,
    now: Box<Steps>,
    mid: Box<Steps>,
    to: Box<Steps>,
    // The filter it listens through: 0 a band round a pitch, 1 what
    // is under it, 2 what is over it.
    kind: usize,
    g: f64,
    k: f64,
    // One over (1 + g (g + k)), which every step of it wants.
    a: f64,
    // Two filters in a row for each side: one alone lets a loud
    // sound far from the band through at only 6 dB an octave down.
    held: [[[f64; 2]; 2]; 2],
    // What one more pole keeps for each side, for one that listens to a
    // side of a pitch.
    still: [f64; 2],
    end: f64,
    // How loud what it hears is, as power: read so that it stands still
    // under a note, and as the plain square, each through two smoothers.
    // Then what is made of the two; how fast they are smoothed; and how far
    // the gain has moved, 0 to 1.
    smooth: [[f64; 2]; 2],
    power: f64,
    // The same over the last tenth of a second or so, which is what goes on
    // and not what begins, and how fast it is smoothed.
    went_on: f64,
    going_on: [f64; 2],
    quick: f64,
    // How far the gain would have moved with nothing held, and the most of
    // that lately, which is what it comes back from.
    near: f64,
    most: Most,
    depth: f64,
    attack: f64,
    back: f64,
    release: f64,
    // The square root of the gain it adds at the end of its range, and
    // `BETWEEN` of the way there.
    roots: [f64; 2],
    tilts: bool,
    top: Top,
    // The whole sound's level when that was last heard, in dB.
    whole: f64,
    // What it has heard, for one that finds its own threshold.
    finds: Option<Finds>,
}

// How many gains along its range what puts a moved band's top right is made
// at, past the one it is set to.
const TOPS: usize = 4;

// What puts the top right for a band that follows the level by as much as
// it is further out where it has moved to than where it is set, which is
// put right with every other band's (`Eq::mend`). One section, made at
// `TOPS` gains and run between two of them, so it is there the moment the
// gain is. Making them takes a while, so it is one a turn.
#[derive(Debug, Clone, Copy)]
struct Top {
    now: [Coefs; TOPS],
    to: [Coefs; TOPS],
    section: Section,
    // Whether there is anything to put right, how many are still to be
    // made, how far it is out as set, and how many samples are left of
    // easing to what was made.
    on: bool,
    owed: usize,
    set: [f64; MENDS],
    left: u32,
}

impl Top {
    const fn new() -> Self {
        Self {
            now: [THROUGH; TOPS],
            to: [THROUGH; TOPS],
            section: Section::new(),
            on: false,
            owed: 0,
            set: [0.0; MENDS],
            left: 0,
        }
    }

    // Makes the next one that is owed for `band`.
    fn make(&mut self, band: &EqBand, rate: f64, at: &[f64; MENDS], over: u32) {
        let Some(set) = band.dynamic else {
            self.owed = 0;
            return;
        };
        if self.owed == TOPS {
            self.set = short(&moved_to(band, band.gain_db), rate, at);
        }
        let i = TOPS - self.owed;
        let range = set.range_db.clamp(-EQ_GAIN, EQ_GAIN);
        let there = moved_to(band, band.gain_db + range * (i + 1) as f32 / TOPS as f32);
        let out_by = short(&there, rate, at);
        let more = std::array::from_fn(|k| out_by[k] - self.set[k]);
        self.to[i] = mending(more, at).unwrap_or(THROUGH);
        self.owed -= 1;
        self.left = over.max(1);
        self.on |= self.to[i] != THROUGH;
        if !self.on {
            self.left = 0;
        }
    }

    #[inline]
    fn ease(&mut self, by: f64) {
        self.left -= 1;
        for (now, to) in self.now.iter_mut().zip(&self.to) {
            for (now, to) in now.iter_mut().zip(to) {
                *now += by * (to - *now);
            }
        }
        if self.left == 0 {
            self.now = self.to;
            self.on = self.owed > 0 || self.now.iter().any(|c| *c != THROUGH);
        }
    }

    // Moved to where the gain is, `depth` of the way along the range.
    #[inline(always)]
    fn aim(&mut self, depth: f64) {
        let along = depth.clamp(0.0, 1.0) * TOPS as f64;
        let i = (along as usize).min(TOPS - 1);
        let (part, to) = (along - i as f64, self.now[i]);
        // As set there is nothing to put right, tuned as the first is.
        let from = match i {
            0 => [to[0], to[1], 1.0, 0.0, 0.0],
            _ => self.now[i - 1],
        };
        self.section.now = std::array::from_fn(|k| from[k] + part * (to[k] - from[k]));
        self.section.sum();
    }
}

// Where along its range the second of a linear band's two long filters
// is made. A little short of half way leaves the least error for a range
// of 12 dB and over.
const BETWEEN: f64 = 0.45;

// The square root of a gain given in dB.
fn root_gain(db: f64) -> f64 {
    10f64.powf(db / 40.0)
}

impl Swing {
    fn new() -> Self {
        Self {
            on: false,
            stay: false,
            set: EqDynamic {
                threshold_db: -30.0,
                range_db: -6.0,
                reach_db: 12.0,
                attack_ms: 10.0,
                release_ms: 120.0,
                below: false,
                relative: false,
                keyed: false,
                listen_hz: None,
                listen_q: None,
                listen_place: None,
                share: 1.0,
                ahead_ms: 0.0,
                linear: true,
                stands: false,
                spread: 0.0,
                lean: false,
                finds: false,
                sudden: 0.0,
            },
            now: wires(),
            mid: wires(),
            to: wires(),
            kind: 0,
            g: 0.1,
            k: 1.0,
            a: 1.0,
            held: [[[0.0; 2]; 2]; 2],
            still: [0.0; 2],
            end: 0.0,
            smooth: [[0.0; 2]; 2],
            power: 0.0,
            went_on: 0.0,
            going_on: [0.001; 2],
            quick: 0.01,
            most: Most::new(),
            near: 0.0,
            depth: 0.0,
            attack: 0.01,
            back: 0.01,
            release: 0.001,
            roots: [1.0; 2],
            tilts: false,
            top: Top::new(),
            whole: 0.0,
            finds: None,
        }
    }

    // One sample of one side of what it listens to, through its
    // filter, as power, and as its plain square.
    //
    // A wave squared swings twice a cycle, and a gain that goes by it
    // swings with it, which is heard as harmonics of the note. So the power
    // is not the square. Of a filter's outputs each is the one before it
    // turned a quarter and made larger by the pitch: for a steady tone the
    // middle one of any three in a row, squared, less the product of the
    // two either side of it, is the tone's power at every sample.
    #[inline(always)]
    fn hear(&mut self, side: usize, x: f64) -> [f64; 2] {
        let (a, g, k, kind, end) = (self.a, self.g, self.k, self.kind, self.end);
        let mut last = [0.0; 3];
        let y = self.held[side].iter_mut().fold(x, |x, held| {
            let [s1, s2] = *held;
            let v3 = x - s2;
            let v1 = a * s1 + g * a * v3;
            let v2 = s2 + g * a * s1 + g * g * a * v3;
            *held = [2.0 * v1 - s1 + TINY, 2.0 * v2 - s2 + TINY];
            last = [v2, v1, x - k * v1 - v2];
            match kind {
                0 => k * v1,
                1 => v2,
                _ => last[2],
            }
        });
        let [low, band, high] = last;
        let still = &mut self.still[side];
        // What is under a pitch has nothing before it in the row and what
        // is over one nothing after, so each has a pole more, far enough
        // off to change nothing else.
        let power = match kind {
            0 => k * k * (band * band - low * high),
            1 => {
                let before = (*still + g * low) / (1.0 + end * g);
                *still = 2.0 * before - *still + TINY;
                let now = low - end * before;
                now * now - before * (band - end * now)
            }
            _ => {
                let now = (*still + g * high) / (1.0 + end * g);
                *still = 2.0 * now - *still + TINY;
                let before = (band - now) / end;
                end * end * (now * now - before * (high - end * now))
            }
        };
        // Half, as a square has on the whole.
        [0.5 * power, y * y]
    }

    // How loud what it hears is, as its threshold has it.
    #[inline(always)]
    fn level(&self) -> f64 {
        let level = 10.0 * (2.0 * self.power + 1e-30).log10();
        let level = match self.set.sudden > 0.0 {
            true => level + self.set.sudden as f64 * self.begun(),
            false => level,
        };
        match self.set.relative {
            true => level - self.set.share as f64 * self.whole,
            false => level,
        }
    }

    // How far under what it hears the part of it is that has just begun, in
    // dB: what is well over what goes on, so that what only wavers begins
    // nothing.
    fn begun(&self) -> f64 {
        let on = WAVERS * self.went_on / (self.power + 1e-30);
        10.0 * (1.0 - on).max(1e-4).log10()
    }

    // The same for who looks: nothing where it hears nothing, which
    // against a whole sound that is nothing too would read as loud.
    fn heard(&self) -> Option<f32> {
        (2.0 * self.power > HEARD_LEAST).then(|| self.level() as f32)
    }

    // Takes how loud what it heard was and moves the gain: `whole`
    // is the whole sound's level in dB, for a band that is relative.
    #[inline(always)]
    fn follow(&mut self, heard: [f64; 2], whole: f64) {
        self.whole = whole;
        for ([first, second], heard) in self.smooth.iter_mut().zip(heard) {
            *first += self.quick * (heard - *first);
            *second += self.quick * (*first - *second);
        }
        let [[_, still], [_, plain]] = self.smooth;
        self.power = held_near(still, plain);
        let [rises, falls] = self.going_on;
        let by = match self.power > self.went_on {
            true => rises,
            false => falls,
        };
        self.went_on += by * (self.power - self.went_on);
        // Twice the power, so that a steady tone reads its peak: a
        // tone that just reaches full scale is 0 dB.
        let level = self.level();
        let reach = (self.set.reach_db as f64).max(0.1);
        let threshold = match &mut self.finds {
            Some(finds) if self.set.finds => {
                let heard = (2.0 * self.power > HEARD_LEAST).then_some(level);
                finds.next(heard, reach, self.set.below)
            }
            _ => self.set.threshold_db as f64,
        };
        let over = (level - threshold) / reach;
        let x = match self.set.below {
            true => -over,
            false => over,
        }
        .clamp(0.0, 1.0);
        // Eased in and out of its range, so there is no corner at
        // the threshold or at the end.
        let want = x * x * (3.0 - 2.0 * x);
        let by = match want > self.near {
            true => self.attack,
            false => self.back,
        };
        self.near += by * (want - self.near);
        let most = self.most.next(self.near);
        self.depth = match most > self.depth {
            true => most,
            false => self.depth + self.release * (most - self.depth),
        };
    }

    // Forgets what it has heard and where its gain had got to.
    fn forget(&mut self) {
        (self.depth, self.near, self.power) = (0.0, 0.0, 0.0);
        self.went_on = 0.0;
        self.held = [[[0.0; 2]; 2]; 2];
        self.still = [0.0; 2];
        self.smooth = [[0.0; 2]; 2];
        let each = self.most.each;
        self.most = Most {
            each,
            ..Most::new()
        };
        if let Some(finds) = &mut self.finds {
            finds.forget();
        }
    }

    // Set to listen as `band` asks.
    fn tune(&mut self, band: &EqBand, rate: f64) {
        let Some(set) = band.dynamic else {
            return;
        };
        let held = band.held(rate);
        let hz = (set.listen_hz.unwrap_or(held.hz) as f64).clamp(10.0, 0.45 * rate);
        // What it heard is worth nothing where it now hears another sound,
        // or takes the same one against something else.
        let to = |of: &EqDynamic| (of.keyed, of.relative, of.share, of.listen_place);
        let other = |was: &EqDynamic| to(was) != to(&set);
        if set.finds && (!self.set.finds || other(&self.set)) {
            self.finds.get_or_insert_with(|| Finds::new(rate)).forget();
        }
        self.set = set;
        self.kind = match (set.listen_hz, held.shape) {
            (None, Shape::LowShelf) => 1,
            (None, Shape::HighShelf | Shape::Tilt) => 2,
            _ => 0,
        };
        self.g = (PI * hz / rate).tan();
        // Two in a row are narrower than one, so each is made wider
        // by as much: together they are as wide as the band. On a
        // shelf's side, two that together are flat to the corner.
        self.k = match self.kind {
            0 => {
                let own = set.listen_q.filter(|_| set.listen_hz.is_some());
                let q = own.map_or(held.narrow(), |q| q.clamp(EQ_Q.0, EQ_Q.1) as f64);
                1.0 / (0.644 * q).max(0.3)
            }
            _ => 2.0,
        };
        self.a = 1.0 / (1.0 + self.g * (self.g + self.k));
        self.end = match self.kind {
            1 => (PI * UNDER_ALL / rate).tan() / self.g,
            _ => OVER_ALL / self.g,
        };
        let per = |ms: f64| 1.0 - (-1.0 / (ms.max(0.01) * 0.001 * rate)).exp();
        // What it hears is smoothed over a cycle or so of the pitch
        // it listens at, so that a low band follows the sound's
        // level and not each beat of two notes near each other. Two
        // smoothers of half the time each take as long as one of the whole
        // and keep out more of what is far faster.
        let slow = 0.5 * (0.5 + 900.0 / hz);
        self.quick = per(slow);
        self.going_on = GOES_ON_MS.map(|ms| per(ms + 2.0 * slow));
        // Coming back takes three things in a row, which together take as
        // long as was asked: letting go as fast as it took hold, waiting,
        // and the rest of the way.
        let (attack, release) = (set.attack_ms as f64, set.release_ms as f64);
        let wait = (WAITS * release).clamp(0.0, WAITS_MS);
        self.most.over(wait * 0.001 * rate);
        self.attack = per(attack);
        self.back = per(attack.min(WAITS * release));
        self.release = per((release - wait - attack).max(0.25 * release));
        self.tilts = band.shape == Shape::Tilt;
        self.roots = [1.0, BETWEEN].map(|part| root_gain(part * self.range()));
    }

    // One sample of listening on a part of the sound, and the gain
    // moved for it.
    #[inline(always)]
    fn listen(&mut self, place: Place, heard: (f64, f64), whole: f64) {
        let place = self.set.listen_place.unwrap_or(place);
        let (mid, side) = (0.5 * (heard.0 + heard.1), 0.5 * (heard.0 - heard.1));
        let power = match place {
            Place::Stereo => {
                let (left, right) = (self.hear(0, heard.0), self.hear(1, heard.1));
                std::array::from_fn(|i| left[i].max(right[i]))
            }
            Place::Left => self.hear(0, heard.0),
            Place::Right => self.hear(1, heard.1),
            Place::Mid => self.hear(0, mid),
            Place::Side => self.hear(1, side),
        };
        self.follow(power, whole);
    }

    fn depth(&self) -> f64 {
        self.depth
    }

    #[cfg(test)]
    fn pin(&mut self, depth: f64) {
        (self.depth, self.near) = (depth, depth);
    }

    fn range(&self) -> f64 {
        self.set.range_db as f64
    }

    fn keyed(&self) -> bool {
        self.set.keyed
    }

    // How many samples ahead of the sound it is to hear.
    fn ahead(&self, rate: f64) -> usize {
        (self.set.ahead_ms.max(0.0) as f64 * 0.001 * rate) as usize
    }

    // How much it adds now of what it adds at the end of its range, and of
    // what it adds `BETWEEN` of the way there: its two long filters.
    //
    // It is a curve through nothing and those two, along the
    // square root of its gain: that is what a bell or a shelf comes to
    // where it has half its gain in dB, and its own pitch is the square
    // of it, so both are met however far it has moved. A tilt's two ends
    // are that root and one over it, which the same curve divided by it
    // meets. Elsewhere it is near (`docs/eq.md`).
    #[inline(always)]
    fn shares(&self) -> [f64; 2] {
        let (range, [end, near]) = (self.range(), self.roots);
        if range.abs() < 1e-6 {
            return [0.0; 2];
        }
        let now = root_gain(self.depth * range);
        let over = |met: f64| if self.tilts { met / now } else { 1.0 };
        let through = |met: f64, other: f64| {
            over(met) * (now - 1.0) * (now - other) / ((met - 1.0) * (met - other))
        };
        [through(end, near), through(near, end)]
    }

    // The band at the gain it has moved to: each of its filters between
    // two of its steps, mixed.
    #[inline(always)]
    fn at(&self, filters: &mut [Section]) {
        let along = self.depth.clamp(0.0, 1.0) * (STEPS - 1) as f64;
        let i = (along as usize).min(STEPS - 2);
        let part = along - i as f64;
        for (filter, steps) in filters.iter_mut().zip(&self.now) {
            let (from, to) = (&steps[i], &steps[i + 1]);
            filter.now = std::array::from_fn(|k| from[k] + part * (to[k] - from[k]));
            filter.sum();
        }
    }
}

// Whether a band of this shape can be dynamic: those with a gain.
fn swings(band: &EqBand) -> bool {
    band.dynamic.is_some()
        && matches!(
            band.shape,
            Shape::Bell | Shape::LowShelf | Shape::HighShelf | Shape::Tilt
        )
}

// A dynamic band where it stands at `gain_db`, with as far still to go to the
// furthest from nought it gets: made of as many filters there as anywhere.
fn moved_to(band: &EqBand, gain_db: f32) -> EqBand {
    let held = |db: f32| db.clamp(-EQ_GAIN, EQ_GAIN);
    let gain_db = held(gain_db);
    let dynamic = band.dynamic.map(|set| {
        let end = held(band.gain_db + set.range_db);
        let far = match end.abs() > band.gain_db.abs() {
            true => end,
            false => band.gain_db,
        };
        EqDynamic {
            range_db: far - gain_db,
            ..set
        }
    });
    EqBand {
        on: true,
        gain_db,
        dynamic,
        ..*band
    }
}

// Each of a dynamic band's filters at each step of its range, and how many
// it is. A step that comes to no gain at all is made with a hair of gain, so
// that it is still tuned as its neighbours are.
fn steps(band: &EqBand, rate: f64) -> (Steps, usize) {
    let mut out = [[THROUGH; STEPS]; SECTIONS];
    if band.dynamic.is_none_or(|set| set.range_db == 0.0) {
        // It goes nowhere, and is the one band at every step.
        let (made, count) = step(band, 0, rate);
        for (steps, made) in out.iter_mut().zip(made) {
            *steps = [made; STEPS];
        }
        return (out, count);
    }
    let mut most = 0;
    for i in 0..STEPS {
        let (made, count) = step(band, i, rate);
        most = most.max(count);
        for (steps, made) in out.iter_mut().zip(made) {
            steps[i] = made;
        }
    }
    (out, most)
}

// The same at the one step.
fn step(band: &EqBand, i: usize, rate: f64) -> ([Coefs; SECTIONS], usize) {
    let range = band
        .dynamic
        .map_or(0.0, |d| d.range_db.clamp(-EQ_GAIN, EQ_GAIN));
    let gain = band.gain_db + range * i as f32 / (STEPS - 1) as f32;
    let gain = match gain.abs() < 1e-3 {
        true => 1e-3,
        false => gain,
    };
    sections(&moved_to(band, gain), rate)
}

// Whether a band that moves takes so long to make at all its steps that it
// is made one at a time as the sound goes on: up to half a millisecond, and
// every band of an equaliser may be changed at once.
fn is_slow(band: &EqBand) -> bool {
    band.flatness().is_some() || band.steepness().is_some() || band.curve() != EqCurve::Clean
}

// A slow band being made: which, how far it has got, and one asked for since
// that is made after it.
#[derive(Debug, Clone)]
struct Making {
    band: Option<EqBand>,
    next: Option<EqBand>,
    at: usize,
    many: usize,
    made: Box<Steps>,
}

impl Making {
    fn new() -> Self {
        Self {
            band: None,
            next: None,
            at: 0,
            many: 0,
            made: wires(),
        }
    }

    // Nothing to be made, and nothing let go of or taken: it is the audio
    // thread that asks.
    fn stop(&mut self) {
        (self.band, self.next) = (None, None);
        (self.at, self.many) = (0, 0);
    }
}

#[derive(Debug, Clone)]
struct Lane {
    // The band as it was last asked for; the band its sections are
    // or were last eased to; and one waiting for those to be eased
    // out so that it can come in.
    asked: EqBand,
    // The band as the filters in a row were last told to run it:
    // in linear phase, off for a band done there.
    ran: EqBand,
    running: EqBand,
    waiting: Option<EqBand>,
    place: Place,
    sections: [Section; SECTIONS],
    // How many sections are running, and how many there will be
    // when the move is done.
    live: usize,
    count: usize,
    // Samples of the move still to go.
    left: u32,
    // How much of what the sections do there is, now, half way to the
    // smoother of it and where it is going: a band comes in and goes out as
    // a whole. Each section by itself eased in from nothing let through what
    // another was there to take away, and where some lift a long way and one
    // cuts (a cut between two slopes) that came out eighteen times too loud.
    part: [f64; 3],
    // How far the band as asked is from its analog self at the two
    // pitches near the top, in dB.
    short: [f64; MENDS],
    // Whether that has yet to be worked out for the band as asked.
    stale: bool,
    // Whether there is a band to go on making (`Making`).
    busy: bool,
    swing: Swing,
    making: Making,
}

impl Lane {
    fn new() -> Self {
        Self {
            asked: EqBand {
                on: false,
                shape: Shape::Bell,
                hz: 1000.0,
                gain_db: 0.0,
                q: EQ_Q_FLAT,
                slope: 12,
                place: Place::Stereo,
                dynamic: None,
                beside: None,
            },
            ran: EqBand {
                on: false,
                shape: Shape::Bell,
                hz: 1000.0,
                gain_db: 0.0,
                q: EQ_Q_FLAT,
                slope: 12,
                place: Place::Stereo,
                dynamic: None,
                beside: None,
            },
            running: EqBand {
                on: false,
                shape: Shape::Bell,
                hz: 1000.0,
                gain_db: 0.0,
                q: EQ_Q_FLAT,
                slope: 12,
                place: Place::Stereo,
                dynamic: None,
                beside: None,
            },
            waiting: None,
            place: Place::Stereo,
            sections: [Section::new(); SECTIONS],
            live: 0,
            count: 0,
            left: 0,
            part: [0.0; 3],
            short: [0.0; MENDS],
            stale: false,
            busy: false,
            swing: Swing::new(),
            making: Making::new(),
        }
    }

    // Told to run `band` from here on: eased to, or eased out and
    // in if it is too far to glide.
    fn steer(&mut self, band: &EqBand, rate: f64, over: u32) {
        (self.ran, self.stale) = (*band, true);
        let off = EqBand {
            on: false,
            ..self.running
        };
        if !band.on {
            // Off is eased out where it stands, whatever was waiting.
            (self.waiting, self.running) = (None, off);
            self.aim(&off, rate, over);
        } else if self.waiting.is_some() {
            // Already on its way out for another: this one comes in
            // in that one's place.
            self.waiting = Some(*band);
        } else if self.live > 0 && far(&self.running.held(rate), &band.held(rate)) {
            (self.waiting, self.running) = (Some(*band), off);
            self.aim(&off, rate, over);
        } else {
            (self.place, self.running) = (band.place, *band);
            self.aim(band, rate, over);
        }
    }

    // Starts easing to `band`. One that was not there comes in as it will
    // be, more and more of it, and one that is going goes as it is. A
    // section more or less while it stays comes in as a wire tuned as it
    // will be and its mix eased in, or is eased to a wire and then dropped.
    // So a band turned on or off, or changed in kind or slope, glides.
    fn aim(&mut self, band: &EqBand, rate: f64, over: u32) {
        let moving = band.on && swings(band);
        if moving && is_slow(band) {
            // It goes on as it is until this is made, and by its new
            // threshold and times at once.
            self.swing.tune(band, rate);
            match self.making.band {
                Some(_) => self.making.next = Some(*band),
                None => self.making.band = Some(*band),
            }
            self.busy = true;
            return;
        }
        if self.busy {
            self.busy = false;
            self.making.stop();
        }
        if moving || (self.swing.on && band.on) {
            return self.aim_steps(band, &steps(band, rate), rate, over);
        }
        let (made, count) = sections(band, rate);
        self.rest(false, over);
        self.aim_at(&made, count, over);
    }

    // Makes the next step of a band that is made one at a time, and once
    // that is the last starts easing to it.
    fn make(&mut self, rate: f64, over: u32) {
        let making = &mut self.making;
        let Some(band) = making.band else {
            self.busy = false;
            return;
        };
        let (made, count) = step(&band, making.at, rate);
        making.many = making.many.max(count);
        for (steps, made) in making.made.iter_mut().zip(made) {
            steps[making.at] = made;
        }
        making.at += 1;
        if making.at < STEPS {
            return;
        }
        let ready = (*making.made, making.many);
        making.band = making.next.take();
        (making.at, making.many) = (0, 0);
        self.busy = making.band.is_some();
        self.aim_steps(&band, &ready, rate, over);
    }

    // The same to a band at every step of its range.
    fn aim_steps(&mut self, band: &EqBand, steps: &(Steps, usize), rate: f64, over: u32) {
        let moving = swings(band);
        let (made, count) = {
            // A dynamic band is there even where it is set to no
            // gain, and one that has just stopped being dynamic
            // glides to the band it is set as.
            let (made_at, many) = (&steps.0, steps.1);
            let was = self.live > 0 && self.swing.on;
            let wire = |c: Coefs| [c[0], c[1], 1.0, 0.0, 0.0];
            for (k, steps) in made_at.iter().enumerate().take(many.max(self.live)) {
                let there = k < self.live;
                for (i, step) in steps.iter().enumerate() {
                    // One more filter than it was comes in as a wire tuned
                    // as it will be, and one it has no more use for goes
                    // as one tuned as it was.
                    let stands = self.sections[k].now;
                    self.swing.to[k][i] = match k < many {
                        true => *step,
                        false => wire(stands),
                    };
                    let from = match (self.live > 0, there) {
                        (true, true) if was => continue,
                        // A band that was not dynamic starts every
                        // step from where it stands.
                        (true, true) => stands,
                        (true, false) => wire(*step),
                        (false, _) => *step,
                    };
                    (self.swing.now[k][i], self.swing.mid[k][i]) = (from, from);
                }
            }
            if !was {
                self.swing.forget();
                self.swing.top = Top::new();
            }
            self.swing.on = true;
            (made_at.map(|steps| steps[0]), many)
        };
        self.rest(moving, over);
        if moving && !is_slow(band) {
            self.swing.tune(band, rate);
        }
        self.aim_at(&made, count, over);
    }

    // What puts its top right as it moves is to be made anew, or, on its way
    // to standing still, is wanted no more.
    fn rest(&mut self, moving: bool, over: u32) {
        self.swing.stay = moving;
        self.swing.top.owed = if moving { TOPS } else { 0 };
        if !moving && self.swing.on {
            self.swing.top.to = [THROUGH; TOPS];
            self.swing.top.left = over.max(1);
        }
    }

    fn aim_at(&mut self, made: &[Coefs; SECTIONS], count: usize, over: u32) {
        self.left = over.max(1);
        self.part[2] = if count > 0 { 1.0 } else { 0.0 };
        self.count = count;
        if count == 0 {
            // Going out, as it stands.
            return;
        }
        let new = self.live == 0;
        for (i, section) in self.sections.iter_mut().enumerate() {
            let staying = i < count;
            if !staying && i >= self.live {
                continue;
            }
            if i >= self.live {
                *section = Section::new();
                section.now = match new {
                    true => made[i],
                    false => [made[i][0], made[i][1], 1.0, 0.0, 0.0],
                };
                section.mid = section.now;
            }
            section.to = match staying {
                true => made[i],
                false => [section.now[0], section.now[1], 1.0, 0.0, 0.0],
            };
        }
        self.live = self.live.max(count);
    }

    // One sample of the move. At its end the sections are exactly
    // what was asked, and a band waiting to change sides does.
    #[inline]
    fn ease(&mut self, rate: f64, by: f64, over: u32) {
        self.left -= 1;
        let done = self.left == 0;
        let [now, mid, to] = &mut self.part;
        *mid += by * (*to - *mid);
        *now += by * (*mid - *now);
        if done {
            (*now, *mid) = (*to, *to);
        }
        for section in &mut self.sections[..self.live] {
            for k in 0..5 {
                section.mid[k] += by * (section.to[k] - section.mid[k]);
                section.now[k] += by * (section.mid[k] - section.now[k]);
            }
            if done {
                (section.now, section.mid) = (section.to, section.to);
            }
            section.sum();
        }
        if self.swing.on {
            let Swing { now, mid, to, .. } = &mut self.swing;
            let all = now.iter_mut().zip(mid.iter_mut()).zip(to.iter());
            for ((now, mid), to) in all.take(self.live) {
                for i in 0..STEPS {
                    for k in 0..5 {
                        mid[i][k] += by * (to[i][k] - mid[i][k]);
                        now[i][k] += by * (mid[i][k] - now[i][k]);
                    }
                }
                if done {
                    (*now, *mid) = (*to, *to);
                }
            }
            if done && !self.swing.stay {
                self.swing.on = false;
                self.swing.top = Top::new();
            }
        }
        if done {
            self.live = self.count;
            if let Some(band) = self.waiting.take() {
                (self.place, self.running) = (band.place, band);
                self.aim(&band, rate, over);
            }
        }
    }

    #[inline(always)]
    fn through(&mut self, side: usize, x: f64) -> f64 {
        let all = self.sections[..self.live]
            .iter_mut()
            .fold(x, |x, section| section.next(side, x));
        let all = match self.swing.on && self.swing.top.on {
            true => self.swing.top.section.next(side, all),
            false => all,
        };
        match self.left {
            0 => all,
            _ => x + self.part[0] * (all - x),
        }
    }

    // One sample of a dynamic band's listening: what it hears on
    // the part of the sound it works on, and its gain moved for it.
    #[inline]
    fn listen(&mut self, heard: (f64, f64), whole: f64) {
        self.swing.listen(self.place, heard, whole);
        self.turn();
    }

    // Or its gain moved as far as another's, which heard for it.
    #[inline]
    fn follow(&mut self, depth: f64) {
        self.swing.depth = depth;
        self.turn();
    }

    #[inline]
    fn turn(&mut self) {
        self.swing.at(&mut self.sections[..self.live]);
        if self.swing.top.on {
            self.swing.top.aim(self.swing.depth);
        }
    }

    #[inline]
    fn next(&mut self, left: f64, right: f64) -> (f64, f64) {
        match self.place {
            Place::Stereo => (self.through(0, left), self.through(1, right)),
            Place::Left => (self.through(0, left), right),
            Place::Right => (left, self.through(1, right)),
            Place::Mid => {
                let (mid, side) = (0.5 * (left + right), 0.5 * (left - right));
                let mid = self.through(0, mid);
                (mid + side, mid - side)
            }
            Place::Side => {
                let (mid, side) = (0.5 * (left + right), 0.5 * (left - right));
                let side = self.through(1, side);
                (mid + side, mid - side)
            }
        }
    }
}

// Whether one band is too far from another to glide to. A filter
// that rings, swept a long way in a moment, carries its ringing up
// or down with it and is heard as a chirp; and one kind of filter
// has no half way to another. So a band moved over an octave at
// once, or changed in kind, slope or side, is eased out to nothing
// where it stands and eased in where it is going: 20 ms each. A
// band dragged or automated moves a little at a time, and glides.
fn far(from: &EqBand, to: &EqBand) -> bool {
    // A shelf's width is a thing to glide, from the one it has without.
    let slope = |band: &EqBand| match band.slope {
        EQ_SHAPED => 12,
        // Nothing to a bell that is not flat.
        _ if band.shape == Shape::Bell && band.flatness().is_none() => 12,
        other => other,
    };
    from.shape != to.shape
        || slope(from) != slope(to)
        || from.place != to.place
        || (to.hz / from.hz).log2().abs() > 1.0
}

/// The equaliser. Made once; `set` and `next` never allocate.
#[derive(Debug, Clone)]
pub struct Eq {
    rate: f64,
    // How much of the way each smoother goes a sample, and how many
    // samples a move is given.
    by: f64,
    over: u32,
    // Kept off the stack: twenty-four bands are over a hundred
    // thousand bytes, and a plugin with two equalisers made on a
    // host's thread would be more than a small stack holds.
    lanes: Box<[Lane; MOST_EQ_BANDS]>,
    // One past the last lane that is doing anything.
    top: usize,
    // Whether none of them is: no band on, nor on its way in or out. Only a
    // band that is steered ends it.
    resting: bool,
    // Whether it has been given a sample since it was made or emptied.
    begun: bool,
    // What puts the top right, one for each part of the sound: a
    // single first order section each, after the bands.
    mends: Box<[Lane; PARTS.len()]>,
    // The pitches it is put right at, in radians a sample.
    at: [f64; MENDS],
    // Whether a band has been set since the top was last put right,
    // and how many samples ago that was.
    stale: bool,
    since: u32,
    // Whether a band that follows the level may be owed what puts it right
    // where it moves to, and whose turn it is.
    owing: bool,
    turn: u32,
    // How often a slow band has a step more made, in samples, and which
    // was the last to.
    every: u32,
    maker: usize,
    // How loud the whole sound and the whole key are, as power,
    // smoothed: what a relative band's level is taken against.
    whole: [Whole; 2],
    slow: f64,
    // In linear phase: what runs the bands that stay as set.
    linear: Option<Box<Linear>>,
    // Where the phase is an analog one's: what puts right all that the
    // bands are still out by, in place of `mends`.
    analog: Option<Box<AsAnalog>>,
    // Listening to one band alone: which, the window it is heard
    // through, one filter a side, and how far in the window is.
    heard: Option<usize>,
    window: [Svf; 2],
    passes: Passes,
    part: Place,
    hearing: f64,
    // Listening not to the sound round the band but to what the band
    // adds or takes away: asked for, and how far in it is.
    change: bool,
    // Or to what the band goes by, where it follows the level.
    ear: bool,
    // Or to the sound as it came in, before any band: asked for, and how
    // far in it is.
    raw: bool,
    rawness: f64,
    changing: f64,
    // Where bands that follow the level hear ahead as filters.
    lead: Option<Box<Lead>>,
    // Whether this is only the ears of another, and nothing it makes is
    // heard.
    only_ears: bool,
    // What such ones go by for how loud the whole sound is, where what they
    // are given has been through other bands already.
    came: Option<(f64, f64)>,
}

// An equaliser's ears, where they are ahead of it: the same bands over the
// sound as it comes in, which that one plays later, each turned as far as the
// one here has turned by then. So a band hears what those before it have made
// of the sound, as it does with nothing ahead, and turns just as it would.
#[derive(Debug, Clone)]
struct Lead {
    ears: Eq,
    // In linear phase: the bands done there, as filters, since the ones that
    // are filters come after them and hear what they made.
    linear: Option<Eq>,
    // Whether any band hears anything.
    hears: bool,
    // What came in, the key after the sound: as long as it is ahead, or in
    // linear phase as much longer as the sound is late than that.
    waits: Vec<[f32; 4]>,
    at: usize,
}

impl Lead {
    // Puts in a sample of each and gives back what is to be played now.
    #[inline]
    fn next(&mut self, came: [f32; 4]) -> [f32; 4] {
        let Some(kept) = self.waits.get_mut(self.at) else {
            self.listen(came);
            return came;
        };
        let now = std::mem::replace(kept, came);
        self.at += 1;
        if self.at == self.waits.len() {
            self.at = 0;
        }
        self.listen(if self.linear.is_some() { now } else { came });
        now
    }

    #[inline]
    fn listen(&mut self, [l, r, a, b]: [f32; 4]) {
        if !self.hears {
            return;
        }
        let (x, y) = match &mut self.linear {
            Some(linear) => {
                self.ears.came = Some((l as f64, r as f64));
                linear.next_keyed(l, r, a, b)
            }
            None => (l, r),
        };
        self.ears.next_keyed(x, y, a, b);
    }

    // The bands as they are now, each with whether it is run as a filter.
    // Past the last that hears anything there is nothing to do for whoever
    // only listens.
    fn set(&mut self, bands: impl DoubleEndedIterator<Item = (EqBand, bool)> + ExactSizeIterator) {
        self.hears = false;
        for (i, (band, filter)) in bands.enumerate().rev() {
            self.hears |= filter && band.on && band.dynamic.is_some();
            let on = filter && band.on && self.hears;
            self.ears.set(i, &EqBand { on, ..band });
            if let Some(linear) = &mut self.linear {
                let on = !filter && band.on;
                linear.set(i, &EqBand { on, ..band });
            }
        }
    }

    fn settle(&mut self) {
        self.ears.settle();
        if let Some(linear) = &mut self.linear {
            linear.settle();
        }
    }

    fn reset(&mut self) {
        self.ears.reset();
        if let Some(linear) = &mut self.linear {
            linear.reset();
        }
        self.waits.fill([0.0; 4]);
    }
}

// What a window lets through: round a pitch, under it or over it.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Passes {
    Round(f64),
    Under,
    Over,
}

// The narrowest and the widest a window is, as Q: a band wider than
// this is the whole sound, and one narrower rings longer than it
// tells anything.
const WINDOW_Q: (f32, f32) = (0.4, 12.0);

// `N` lanes made where they will stay, each as `make` has it, and
// never all at once on the stack.
fn lanes<const N: usize>(make: impl Fn(usize) -> Lane) -> Box<[Lane; N]> {
    let all: Box<[Lane]> = (0..N).map(make).collect();
    match all.try_into() {
        Ok(lanes) => lanes,
        Err(_) => unreachable!("as many were made as were asked for"),
    }
}

// The bands as they are, each with whether it is one of the filters in a row.
fn led(lanes: &[Lane]) -> impl DoubleEndedIterator<Item = (EqBand, bool)> + ExactSizeIterator {
    let is_filter = |lane: &Lane| lane.ran.on || !lane.asked.on;
    lanes.iter().map(move |lane| (lane.asked, is_filter(lane)))
}

// A band as the filters in a row are to run it: in linear phase the
// bands done there are not run by them at all.
fn in_a_row(linear: Option<&Linear>, index: usize, band: &EqBand) -> EqBand {
    EqBand {
        on: band.on && !linear.is_some_and(|linear| linear.takes(index, band)),
        ..*band
    }
}

const PARTS: [Place; 5] = [
    Place::Stereo,
    Place::Left,
    Place::Right,
    Place::Mid,
    Place::Side,
];
// The pitches the top is put right at: the top of hearing, and
// these shares of the way to it.
const TOP_HZ: f64 = 20_000.0;
const MENDS: usize = 12;
const UNDER_TOP: [f64; MENDS] = [
    0.05, 0.1, 0.2, 0.3, 0.4, 0.5, 0.6, 0.7, 0.78, 0.86, 0.93, 1.0,
];
// The top is put right again at most this often, in samples: a band
// set every sample would otherwise have it worked out every sample,
// which costs more than the band, and it is eased to in any case.
const MEND_EVERY: u32 = 64;

impl Eq {
    pub fn new(rate: f32) -> Self {
        let rate = (rate as f64).max(1.0);
        Self {
            rate,
            by: 1.0 - (-1.0 / (EASE_MS * 0.001 * rate)).exp(),
            over: ((EASE_OUT * EASE_MS * 0.001 * rate) as u32).max(1),
            lanes: lanes(|_| Lane::new()),
            top: 0,
            mends: lanes(|k| Lane {
                place: PARTS[k],
                ..Lane::new()
            }),
            stale: false,
            since: MEND_EVERY,
            resting: false,
            begun: false,
            owing: false,
            turn: 0,
            every: ((rate / 3000.0) as u32).max(1),
            maker: 0,
            whole: [Whole::new(rate); 2],
            // Two in a row, of half of 50 ms each.
            slow: 1.0 - (-1.0 / (0.025 * rate)).exp(),
            linear: None,
            analog: None,
            heard: None,
            window: [Svf::new(rate as f32); 2],
            passes: Passes::Under,
            part: Place::Stereo,
            hearing: 0.0,
            change: false,
            ear: false,
            raw: false,
            rawness: 0.0,
            changing: 0.0,
            lead: None,
            only_ears: false,
            came: None,
            at: UNDER_TOP.map(|share| 2.0 * PI * share * TOP_HZ.min(0.45 * rate) / rate),
        }
    }

    /// The equaliser in linear phase: every pitch comes out equally
    /// late, by `latency()` samples, which is `ms` thousandths of a
    /// second. Longer tells low pitches apart better
    /// (`docs/eq.md`). Bands that follow the level, and all passes,
    /// still run as filters, after the rest. Allocates.
    pub fn linear(rate: f32, ms: u32) -> Self {
        Self::linear_dynamic(rate, ms, 0)
    }

    /// The same, with long filters more for each of `slots` bands
    /// that follow the level, two that share their work: those are then in linear phase too, no
    /// later than the rest, and can hear the sound ahead
    /// (`EqDynamic::ahead_ms`). A band on both sides can have one if
    /// no band is on a part alone, and one on the middle or sides if
    /// none is on the left or right alone; the lowest bands get them
    /// and the rest run as filters after. Allocates.
    pub fn linear_dynamic(rate: f32, ms: u32, slots: usize) -> Self {
        let mut eq = Self::new(rate);
        eq.linear = Some(Box::new(Linear::new(eq.rate, ms, slots)));
        eq
    }

    /// The same with only the bands from `from_hz` up linear: one an octave
    /// under it or more turns each pitch as far round as the circuit it is
    /// drawn from, so nothing of it is heard before the sound that made it,
    /// and one between is some of each. It is no later than `linear` for the
    /// same `ms`, and a low band is as right as at 340. A band that follows
    /// the level is linear only from `from_hz` up, and is a filter after the
    /// rest under it. `linear_from` moves the pitch. Allocates.
    pub fn mixed(rate: f32, ms: u32, from_hz: f32, slots: usize) -> Self {
        let mut eq = Self::new(rate);
        let from = Some(from_hz as f64);
        eq.linear = Some(Box::new(Linear::mixed(eq.rate, ms, from, slots)));
        eq
    }

    /// Has the bands of one made by `mixed` linear from another pitch up.
    /// Crossed to as any change is, and nothing to any other.
    pub fn linear_from(&mut self, hz: f32) {
        if let Some(linear) = &mut self.linear {
            linear.linear_from(hz as f64);
        }
    }

    /// The equaliser with its phase an analog one's: every band turns each
    /// pitch as far round as the circuit it is drawn from, and is as loud,
    /// to 20 kHz, `EQ_ANALOG_WAIT` samples late. Bands that follow the level
    /// are put right for where they were set. A wall stays as it is made.
    /// Allocates.
    pub fn analog(rate: f32) -> Self {
        let mut eq = Self::new(rate);
        eq.analog = Some(Box::new(AsAnalog::new(eq.rate)));
        eq
    }

    /// The same with its bands that follow the level hearing the sound
    /// `samples` before it is played, all it is late by in the end. A band
    /// turns as it would with nothing ahead, sooner, so with an attack as
    /// short as that it has turned by the time a hit is heard. It costs
    /// about a third more, as only the ears of a band and the bands before
    /// it are run twice. In linear phase it is no later than it was, may
    /// hear ahead by no more than that, and is for the bands that are
    /// filters after it: one that is linear itself has this for nothing
    /// (`EqDynamic::ahead_ms`). Allocates.
    pub fn hearing_ahead(mut self, samples: usize) -> Self {
        let late = self.latency();
        let waits = match self.linear.is_some() {
            true => late - samples.min(late),
            false => samples.saturating_sub(late),
        };
        if samples == 0 || (self.linear.is_none() && waits == 0) {
            return self;
        }
        let ears = Self {
            only_ears: true,
            ..Self::new(self.rate as f32)
        };
        let mut lead = Lead {
            ears,
            linear: self.linear.as_ref().map(|_| Self::new(self.rate as f32)),
            hears: false,
            waits: vec![[0.0; 4]; waits],
            at: 0,
        };
        lead.set(led(&self.lanes[..self.top]));
        self.lead = Some(Box::new(lead));
        self
    }

    /// How late the sound comes out, in samples: nothing, unless in
    /// linear phase, with an analog one's or with bands that hear ahead.
    pub fn latency(&self) -> usize {
        let lead = self.lead.as_ref().map_or(0, |lead| lead.waits.len());
        self.linear.as_ref().map_or(lead, |linear| linear.latency())
            + if self.analog.is_some() {
                EQ_ANALOG_WAIT
            } else {
                0
            }
    }

    /// Forgets the sound that was in it. The bands stay as set.
    pub fn reset(&mut self) {
        if let Some(linear) = &mut self.linear {
            linear.reset();
        }
        if let Some(analog) = &mut self.analog {
            analog.reset();
        }
        if let Some(lead) = &mut self.lead {
            lead.reset();
        }
        for lane in self.lanes.iter_mut().chain(self.mends.iter_mut()) {
            // And what a band that follows the level had heard, or it would
            // begin turned for a sound that is gone.
            lane.swing.forget();
            let top = &mut lane.swing.top.section;
            for section in lane.sections.iter_mut().chain([top]) {
                (section.held, section.cold) = ([[0.0; 2]; 2], [true; 2]);
            }
        }
        self.whole = [Whole::new(self.rate); 2];
        self.begun = false;
    }

    // Before the first sample there was silence, so the bands that are there
    // begin empty, where one that comes in later begins as if the sound had
    // always been at its level (`Section::next`). Begun so, a hit on the
    // first sample of a render was taken for what had gone on for ever, and
    // a lift in the bass gave it back as a thump.
    #[cold]
    fn begin(&mut self) {
        self.begun = true;
        for lane in self.lanes.iter_mut().chain(self.mends.iter_mut()) {
            let running = &mut lane.sections[..lane.live];
            running.iter_mut().for_each(|one| one.cold = [false; 2]);
            if lane.swing.top.on {
                lane.swing.top.section.cold = [false; 2];
            }
        }
    }

    /// Listens to band `index` alone, or with `None` to the whole
    /// sound again: what comes out is the sound after every band has
    /// changed it, through a window at that band's pitch and as wide
    /// as it is, or for a shelf or a cut the side of its pitch it
    /// works on, and of the part of the sound it works on alone. A
    /// band that is off or bypassed can be listened to all the same.
    /// It is eased in and out, so it can be called at any time; and
    /// it is for an editor, never a setting, so nothing saved can
    /// come back listening to one band.
    pub fn hear(&mut self, index: Option<usize>) {
        self.hear_how(index, false);
    }

    /// Listens to band `index` alone as `hear` does, or with `change`
    /// to only what that band adds or takes away: the whole sound
    /// less the sound without it, every other band still in it. A
    /// band that is off or bypassed changes nothing, and is silence.
    /// In linear phase a band is not apart from the rest to be heard
    /// so, and this is the sound round it, as `hear` gives.
    pub fn hear_how(&mut self, index: Option<usize>, change: bool) {
        self.change = change && self.linear.is_none();
        self.raw = false;
        self.hear_at(index, false);
    }

    /// Listens to band `index` alone as `hear` does, but to the sound as it
    /// came in, before any band has changed it: what there is there to work
    /// on, and for a cut what it is taking away. In linear phase that is
    /// sooner than the sound is played.
    pub fn hear_in(&mut self, index: Option<usize>) {
        (self.change, self.raw) = (false, true);
        self.hear_at(index, false);
    }

    /// Listens to what band `index` goes by, where it follows the level: the
    /// sound, or the key for one that is `keyed`, as it came in, at the
    /// pitch, the width and on the part it listens to. For one that goes by
    /// nothing it is the sound round it, as `hear` gives.
    pub fn hear_ear(&mut self, index: Option<usize>) {
        (self.change, self.raw) = (false, false);
        self.hear_at(index, true);
    }

    fn hear_at(&mut self, index: Option<usize>, ear: bool) {
        let index = index.filter(|i| *i < MOST_EQ_BANDS);
        if (index, ear) == (self.heard, self.ear) {
            return;
        }
        self.ear = ear;
        if self.heard.is_none() && self.hearing == 0.0 {
            self.window.iter_mut().for_each(Svf::reset);
        }
        self.heard = index;
        self.aim_window();
    }

    /// The band being listened to alone, if one is.
    pub fn hearing(&self) -> Option<usize> {
        self.heard
    }

    // Puts the window where the band listened to is now.
    fn aim_window(&mut self) {
        let Some(band) = self.heard.map(|i| self.lanes[i].asked) else {
            return;
        };
        let ear = band.dynamic.filter(|_| self.ear);
        let own = ear.and_then(|set| set.listen_hz.and(set.listen_q));
        let narrow = own.unwrap_or(band.narrow() as f32);
        let q = narrow.clamp(WINDOW_Q.0, WINDOW_Q.1);
        let elsewhere = ear.and_then(|set| set.listen_hz);
        let (passes, q) = match band.shape {
            _ if elsewhere.is_some() => (Passes::Round(1.0 / q as f64), q),
            Shape::LowShelf | Shape::LowCut => (Passes::Under, EQ_Q_FLAT),
            Shape::HighShelf | Shape::HighCut => (Passes::Over, EQ_Q_FLAT),
            // One of these hears what is over its pitch.
            Shape::Tilt if ear.is_some() => (Passes::Over, EQ_Q_FLAT),
            // The band output of the filter is one over this at its
            // pitch, so it is scaled back to nothing gained.
            _ => (Passes::Round(1.0 / q as f64), q),
        };
        let place = ear.and_then(|set| set.listen_place);
        (self.passes, self.part) = (passes, place.unwrap_or(band.place));
        let hz = elsewhere.unwrap_or(band.hz);
        self.window.iter_mut().for_each(|w| w.set(hz, q));
    }

    // The sound through the window, by as much as it is in: what has been
    // made of it by then, or what a band goes by, `came` being the sound and
    // the key as they came in.
    #[inline]
    fn windowed(&mut self, l: f64, r: f64, came: [(f64, f64); 2]) -> (f64, f64) {
        // Listening to what a band changes, there is no window.
        let want = match self.heard.is_some() && !self.change {
            true => 1.0,
            false => 0.0,
        };
        self.hearing += self.by * (want - self.hearing);
        if want == 0.0 && self.hearing < 1e-5 {
            self.hearing = 0.0;
            return (l, r);
        }
        let goes_by = self.heard.filter(|_| self.ear);
        let goes_by = goes_by.and_then(|i| self.lanes[i].asked.dynamic);
        // Put in from nothing it is one or the other at once; changed while
        // it is heard, one goes over into the other.
        let raw = if self.raw { 1.0 } else { 0.0 };
        self.rawness = match self.hearing < 1e-3 {
            true => raw,
            false => self.rawness + self.by * (raw - self.rawness),
        };
        let own = |made: f64, came: f64| made + self.rawness * (came - made);
        let own = (own(l, came[0].0), own(r, came[0].1));
        let (x, y) = goes_by.map_or(own, |set| came[set.keyed as usize]);
        let (a, b) = match self.part {
            Place::Stereo => (x, y),
            Place::Left => (x, 0.0),
            Place::Right => (0.0, y),
            Place::Mid => (0.5 * (x + y), 0.5 * (x + y)),
            Place::Side => (0.5 * (x - y), 0.5 * (x - y)),
        };
        let passes = self.passes;
        let mut through = |side: usize, x: f64| {
            let out = self.window[side].next(x as f32);
            match passes {
                Passes::Round(k) => out.band as f64 * k,
                Passes::Under => out.low as f64,
                Passes::Over => out.high as f64,
            }
        };
        let (a, b) = (through(0, a), through(1, b));
        (l + self.hearing * (a - l), r + self.hearing * (b - r))
    }

    /// Band `index` as it is to be from here on. It is eased to in
    /// about 20 ms, so this can be called every sample or once a block
    /// alike; asked for what it already is, it does nothing.
    pub fn set(&mut self, index: usize, band: &EqBand) {
        let Some(lane) = self.lanes.get_mut(index) else {
            return;
        };
        // One that goes by what stands out is here only as it was set.
        let still = EqBand {
            dynamic: None,
            ..*band
        };
        let band = if band.stands() { &still } else { band };
        if lane.asked == *band {
            return;
        }
        lane.asked = *band;
        self.top = self.top.max(index + 1);
        self.stale = true;
        self.owing = true;
        if let Some(linear) = &mut self.linear {
            linear.stale = true;
            let asked = self.lanes[..self.top].iter().enumerate();
            linear.assign(asked.map(|(i, lane)| (i, lane.asked)));
        }
        if let Some(analog) = &mut self.analog {
            analog.stale = true;
        }
        // In linear phase one band set can change which others are
        // done there, so every band is looked at.
        for (i, lane) in self.lanes[..self.top].iter_mut().enumerate() {
            let run = in_a_row(self.linear.as_deref(), i, &lane.asked);
            if run != lane.ran {
                lane.steer(&run, self.rate, self.over);
                self.resting = false;
            }
        }
        if let Some(lead) = &mut self.lead {
            lead.set(led(&self.lanes[..self.top]));
        }
        // A band moved while it is listened to takes its window with it.
        if self.heard == Some(index) {
            self.aim_window();
        }
    }

    // Puts the top right for the bands as they are now asked. A
    // fitted band is right at the bottom, at its own pitch and
    // nearly everywhere, and a little out toward half the rate,
    // where no second order section can follow an analog curve.
    // What it is out by is smooth and much the same shape for every
    // band, so what all the bands on one part of the sound are out
    // by together is put right by one more section after them.
    fn mend(&mut self) {
        (self.stale, self.since) = (false, 0);
        for lane in &mut self.lanes[..self.top] {
            if lane.stale {
                lane.stale = false;
                lane.short = short(&lane.ran, self.rate, &self.at);
            }
        }
        for mend in self.mends.iter_mut() {
            let mut all = [0.0; MENDS];
            for lane in &self.lanes[..self.top] {
                if lane.asked.on && lane.asked.place == mend.place {
                    (0..MENDS).for_each(|k| all[k] += lane.short[k]);
                }
            }
            if all == mend.short {
                continue;
            }
            mend.short = all;
            let mut made = [THROUGH; SECTIONS];
            let count = match mending(all, &self.at) {
                Some(section) => {
                    made[0] = section;
                    1
                }
                None => 0,
            };
            mend.aim_at(&made, count, self.over);
        }
    }

    // Makes one more step of a band that is slow to make: each of those there
    // are in turn, so that one that is always being moved keeps none waiting.
    fn make_one(&mut self) {
        let lanes = &mut self.lanes[..self.top];
        let next = (1..=lanes.len())
            .map(|k| (self.maker + k) % lanes.len())
            .find(|k| lanes[*k].busy);
        if let Some(next) = next {
            lanes[next].make(self.rate, self.over);
            self.maker = next;
            self.owing = true;
        }
    }

    // Makes one more of what puts right the tops of bands that follow the
    // level, for the first that is owed one.
    fn mend_moved(&mut self) {
        let lanes = &mut self.lanes[..self.top];
        let Some(lane) = lanes.iter_mut().find(|lane| lane.swing.top.owed > 0) else {
            self.owing = false;
            return;
        };
        let band = lane.running;
        lane.swing.top.make(&band, self.rate, &self.at, self.over);
    }

    // What puts the top right for one part of the sound with the
    // bands as asked, worked out afresh: for the curve.
    fn mend_of(&self, part: Place) -> Option<Coefs> {
        let mut all = [0.0; MENDS];
        for lane in &self.lanes[..self.top] {
            if lane.asked.on && lane.asked.place == part {
                let short = short(&lane.ran, self.rate, &self.at);
                (0..MENDS).for_each(|k| all[k] += short[k]);
            }
        }
        mending(all, &self.at)
    }

    // Begins what puts right all the bands are out by, if it is time to:
    // the section after them, or the filter an analog one's phase needs.
    fn put_right(&mut self) {
        let Some(analog) = &mut self.analog else {
            return self.mend();
        };
        if analog.stale && analog.idle() {
            let asked = self.lanes[..self.top].iter().enumerate();
            analog.begin(asked.map(|(i, lane)| (i, lane.ran)));
        }
    }

    /// Ends every move now: the bands are exactly as asked. For when
    /// the sound has not started, so a render begins as it goes on.
    pub fn settle(&mut self) {
        if let Some(linear) = &mut self.linear {
            if linear.stale {
                let asked = self.lanes[..self.top].iter().enumerate();
                linear.begin(asked.map(|(i, lane)| (i, lane.asked)));
            }
            linear.settle();
        }
        if let Some(lead) = &mut self.lead {
            lead.settle();
        }
        self.put_right();
        if let Some(analog) = &mut self.analog {
            analog.settle();
            // One was still on its way for the bands as they were.
            self.put_right();
        }
        if let Some(analog) = &mut self.analog {
            analog.settle();
        }
        for lane in self.lanes[..self.top]
            .iter_mut()
            .chain(self.mends.iter_mut())
        {
            while lane.left > 0 || lane.busy {
                if lane.busy {
                    lane.make(self.rate, 1);
                }
                if lane.left > 0 {
                    lane.left = 1;
                    lane.ease(self.rate, 1.0, 1);
                }
            }
            while lane.swing.top.owed > 0 {
                let band = lane.running;
                lane.swing.top.make(&band, self.rate, &self.at, 1);
            }
            if lane.swing.top.left > 0 {
                lane.swing.top.left = 1;
                lane.swing.top.ease(1.0);
            }
        }
    }

    /// One sample in, one out.
    #[inline]
    pub fn next(&mut self, left: f32, right: f32) -> (f32, f32) {
        self.next_keyed(left, right, left, right)
    }

    /// One sample in, one out, with a key: a second sound that
    /// dynamic bands set to `keyed` listen to in place of this one.
    #[inline]
    pub fn next_keyed(
        &mut self,
        left: f32,
        right: f32,
        key_left: f32,
        key_right: f32,
    ) -> (f32, f32) {
        if !self.begun {
            self.begin();
        }
        let mut now = [left, right, key_left, key_right];
        if let Some(lead) = &mut self.lead {
            let waited = lead.next(now);
            // In linear phase the sound waits there.
            if self.linear.is_none() {
                now = waited;
            }
        }
        let [left, right, key_left, key_right] = now;
        let (mut l, mut r) = (left as f64, right as f64);
        let mut key = (key_left as f64, key_right as f64);
        let mut given = self.came.take().unwrap_or((l, r));
        if let Some(linear) = &mut self.linear {
            if linear.stale && linear.idle() {
                let asked = self.lanes[..self.top].iter().enumerate();
                linear.begin(asked.map(|(i, lane)| (i, lane.asked)));
            }
            // How loud the whole sound and key were a sample ago, for
            // the bands done there that are relative.
            let whole = self
                .whole
                .each_ref()
                .map(|whole| 10.0 * (2.0 * whole.power() + 1e-30).log10());
            // What went in comes back as late as the sound, and the
            // key with it, so that a band listening to it after hears
            // the two together.
            let ((a, b), late) = linear.next((left, right), (key_left, key_right), whole);
            (l, r) = (a as f64, b as f64);
            let [a, b, c, d] = late.map(f64::from);
            (given, key) = ((a, b), (c, d));
        }
        self.since = self.since.saturating_add(1);
        self.turn = self.turn.wrapping_add(1);
        // At a moment of its own, away from the rest being put right.
        if self.owing && self.turn % MEND_EVERY == MEND_EVERY / 2 {
            self.mend_moved();
        }
        if self.stale && self.since >= MEND_EVERY {
            self.put_right();
            self.stale = self.analog.as_ref().is_some_and(|analog| analog.stale);
        }
        // The whole sound's level and the key's, over 50 ms, in dB, from
        // before any band has moved it: one that heard itself turn the
        // whole down would turn it down further.
        let mut whole = [0.0; 2];
        for (i, (a, b)) in [given, key].into_iter().enumerate() {
            self.whole[i].next(a, b, self.slow);
            whole[i] = self.whole[i].power();
        }
        let mut in_db = [None; 2];
        // Listening to what one band changes: at that band the sound
        // gives way to what the band did to it, and every band after
        // works on that. Filters in a row can be taken in any order,
        // so this is the whole sound less the sound without the band.
        let alone = match self.change {
            true => self.heard,
            false => None,
        };
        let want = if alone.is_some() { 1.0 } else { 0.0 };
        self.changing += self.by * (want - self.changing);
        if alone.is_none() && self.changing < 1e-5 {
            self.changing = 0.0;
        }
        if !self.resting
            && self.turn.is_multiple_of(self.every)
            && self.lanes[..self.top].iter().any(|lane| lane.busy)
        {
            self.make_one();
        }
        let (changed, less) = (self.heard.filter(|i| *i >= self.top), self.changing);
        if less > 0.0 && changed.is_some() {
            // A band past the last one in use changes nothing.
            (l, r) = (l * (1.0 - less), r * (1.0 - less));
        }
        let lanes = match self.resting && less == 0.0 {
            true => 0,
            false => self.top,
        };
        let mut resting = true;
        for (index, lane) in self.lanes[..lanes].iter_mut().enumerate() {
            resting &= lane.left == 0 && lane.live == 0 && !lane.busy;
            let before = (l, r);
            if lane.left > 0 {
                lane.ease(self.rate, self.by, self.over);
            }
            if lane.live > 0 {
                if lane.swing.on {
                    if lane.swing.top.left > 0 {
                        lane.swing.top.ease(self.by);
                    }
                    if let Some(lead) = &self.lead {
                        lane.follow(lead.ears.lanes[index].swing.depth);
                        (l, r) = lane.next(l, r);
                        if less > 0.0 && self.heard == Some(index) {
                            (l, r) = (l - less * before.0, r - less * before.1);
                        }
                        continue;
                    }
                    let keyed = lane.swing.set.keyed as usize;
                    // Worked out once a sample, and only if a band
                    // asks.
                    let against = match lane.swing.set.relative {
                        true => *in_db[keyed]
                            .get_or_insert_with(|| 10.0 * (2.0 * whole[keyed] + 1e-30).log10()),
                        false => 0.0,
                    };
                    lane.listen(if keyed == 1 { key } else { (l, r) }, against);
                }
                (l, r) = lane.next(l, r);
            }
            if less > 0.0 && self.heard == Some(index) {
                (l, r) = (l - less * before.0, r - less * before.1);
            }
        }
        self.resting = resting;
        if self.only_ears {
            return (0.0, 0.0);
        }
        for lane in self.mends.iter_mut() {
            if lane.left > 0 {
                lane.ease(self.rate, self.by, self.over);
            }
            if lane.live > 0 {
                (l, r) = lane.next(l, r);
            }
        }
        if let Some(analog) = &mut self.analog {
            (l, r) = analog.next(l, r);
        }
        if self.heard.is_some() || self.hearing > 0.0 {
            (l, r) = self.windowed(l, r, [given, key]);
        }
        (l as f32, r as f32)
    }

    /// How far band `index`'s gain has moved just now, in dB: for a
    /// meter, or to draw the band where it is and not where it was
    /// set. Nothing for a band that is not dynamic.
    pub fn moved_db(&self, index: usize) -> f32 {
        if let Some(moved) = self.linear.as_ref().and_then(|l| l.moved_db(index)) {
            return moved;
        }
        self.lanes
            .get(index)
            .map_or(0.0, |lane| match lane.swing.on {
                true => (lane.swing.depth * lane.swing.set.range_db as f64) as f32,
                false => 0.0,
            })
    }

    /// How loud what band `index` listens to is just now, in dB as its
    /// threshold is: against the whole sound for one that is relative.
    /// `None` for a band that is not dynamic and for one that hears
    /// nothing, 100 dB down or more. For a mark beside the threshold,
    /// and to find one from the sound.
    pub fn heard_db(&self, index: usize) -> Option<f32> {
        if let Some(heard) = self.linear.as_ref().and_then(|l| l.heard_db(index)) {
            return heard;
        }
        if let Some(lead) = &self.lead {
            return lead.ears.heard_db(index);
        }
        let lane = self.lanes.get(index)?;
        lane.swing.on.then(|| lane.swing.heard())?
    }

    /// Where the threshold of band `index` has got to, for one that finds
    /// its own (`EqDynamic::finds`), in dB as a threshold is. `None` for
    /// any other, and for one that has not heard half a second yet.
    pub fn threshold_db(&self, index: usize) -> Option<f32> {
        let linear = self.linear.as_ref().and_then(|l| l.swing_of(index));
        let ears = self.lead.as_ref().map_or(self, |lead| &lead.ears);
        let lane = || ears.lanes.get(index).map(|lane| &lane.swing);
        let swing = linear.or_else(|| lane().filter(|swing| swing.on))?;
        let finds = swing.finds.as_ref().filter(|_| swing.set.finds)?;
        finds.at().map(|db| db as f32)
    }

    /// What the whole equaliser does at `hz` to one part of the
    /// sound, in dB and in radians, once every move is done and
    /// with every dynamic band where it was set (in linear phase,
    /// the filters as last worked out, and no turn but theirs): for
    /// drawing the curve, which is then the sound. A band on both
    /// sides counts for every part; one on a part counts for that
    /// part alone.
    pub fn response(&self, hz: f32, part: Place) -> (f32, f32) {
        let w = 2.0 * PI * hz as f64 / self.rate;
        let (mut db, mut turn) = (0.0, 0.0);
        if let Some(linear) = &self.linear {
            let level = linear.response(hz as f64, part, false);
            db += 20.0 * level.abs().max(1e-12).log10();
        }
        for lane in &self.lanes[..self.top] {
            let band = lane.ran;
            if band.place != Place::Stereo && band.place != part {
                continue;
            }
            let (made, count) = sections(&band, self.rate);
            for c in &made[..count] {
                let (size, by) = section_at(c, w);
                db += 20.0 * size.max(1e-12).log10();
                turn += by;
            }
        }
        if let Some(analog) = &self.analog {
            // Both sides alone, with others on a part, is as it is meant.
            let (size, by) = analog.response(w, part).unwrap_or_else(|| {
                let all = self.lanes[..self.top].iter().map(|lane| lane.ran);
                analog.meant(w, all.filter(|band| band.place == part))
            });
            db += 20.0 * size.max(1e-12).log10();
            return (db as f32, (turn + by) as f32);
        }
        for place in [Place::Stereo, part] {
            if let Some(section) = self.mend_of(place) {
                let (size, by) = section_at(&section, w);
                db += 20.0 * size.max(1e-12).log10();
                turn += by;
            }
            if part == Place::Stereo {
                break;
            }
        }
        (db as f32, turn as f32)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_equaliser_is_small_to_hand_about_whatever_it_holds() {
        // Its bands live on the heap. A plugin with two of them was
        // 245,000 bytes made on a host's thread, which a Windows
        // thread's megabyte of stack did not survive being moved
        // about in: both validators crashed on it.
        assert!(std::mem::size_of::<Eq>() < 1024);
    }

    #[test]
    fn the_analog_curve_is_the_one_the_page_draws() {
        // The same bands and the same figures as the page's own test
        // of its curve (kit/ui/test.js): what is drawn is what the
        // filters are fitted to.
        let cases: [(Shape, f32, f32, f32, u32, f32, f32); 122] = [
            (Shape::Bell, 2400.0, 6.0, 1.2, 12, 2400.0, 6.0),
            (Shape::Bell, 2400.0, 6.0, 1.2, 12, 1200.0, 1.4593),
            (Shape::Bell, 220.0, -4.0, 1.4, 12, 300.0, -2.2446),
            (Shape::LowShelf, 120.0, 5.0, 0.71, 12, 60.0, 4.6923),
            (Shape::LowShelf, 120.0, 5.0, 0.71, 6, 120.0, 2.5),
            (Shape::HighShelf, 11000.0, 4.0, 0.71, 12, 14000.0, 2.8837),
            (Shape::HighShelf, 8000.0, -6.0, 0.71, 6, 4000.0, -1.2448),
            (Shape::LowCut, 45.0, 0.0, 0.71, 24, 30.0, -14.2373),
            (Shape::LowCut, 80.0, 0.0, 1.5, 18, 80.0, 3.5218),
            (Shape::HighCut, 9000.0, 0.0, 0.71, 96, 10000.0, -14.7726),
            (Shape::Notch, 1000.0, 0.0, 4.0, 12, 1100.0, -4.3375),
            (Shape::Tilt, 1000.0, 3.0, 0.71, 6, 4000.0, 1.3206),
            (Shape::BandPass, 500.0, 0.0, 2.0, 12, 1000.0, -10.0),
            // A wall, whatever its Q: at its corner, under two
            // semitones past it, under one, and an octave.
            (Shape::HighCut, 1000.0, 0.0, 0.71, EQ_WALL, 1000.0, -3.0103),
            (Shape::HighCut, 1000.0, 0.0, 9.0, EQ_WALL, 1100.0, -50.8842),
            (
                Shape::LowCut,
                1000.0,
                0.0,
                0.71,
                EQ_WALL,
                1000.0 / 1.05,
                -27.6394,
            ),
            (Shape::LowCut, 1000.0, 0.0, 0.71, EQ_WALL, 500.0, -96.7309),
            // A straight tilt, two octaves up and four down.
            (Shape::Tilt, 1000.0, 3.0, 0.71, EQ_STRAIGHT, 4000.0, 1.2),
            (Shape::Tilt, 1000.0, -5.0, 0.71, EQ_STRAIGHT, 62.5, 4.0),
            // Shelves wide and narrow, and one that is the usual one.
            (
                Shape::HighShelf,
                1000.0,
                9.0,
                0.3,
                EQ_SHAPED,
                4000.0,
                7.3349,
            ),
            (
                Shape::HighShelf,
                1000.0,
                9.0,
                1.6,
                EQ_SHAPED,
                700.0,
                -2.4167,
            ),
            (Shape::LowShelf, 200.0, -6.0, 1.6, EQ_SHAPED, 140.0, -7.8731),
            (
                Shape::HighShelf,
                1000.0,
                9.0,
                EQ_Q_FLAT,
                EQ_SHAPED,
                1000.0,
                4.5,
            ),
            // Bells with a flat top.
            (Shape::Bell, 1000.0, 6.0, 1.0, EQ_FLAT + 12, 1500.0, 4.0127),
            (Shape::Bell, 1000.0, 6.0, 1.0, EQ_FLAT + 24, 2400.0, 0.027),
            (
                Shape::Bell,
                3000.0,
                -9.0,
                0.71,
                EQ_FLAT + 48,
                1500.0,
                -2.5438,
            ),
            // Shelves and a tilt steeper than 12.
            (
                Shape::HighShelf,
                1000.0,
                6.0,
                0.71,
                EQ_STEEP + 24,
                1200.0,
                4.8233,
            ),
            (
                Shape::HighShelf,
                3000.0,
                -9.0,
                0.71,
                EQ_STEEP + 48,
                2400.0,
                -0.2884,
            ),
            (
                Shape::LowShelf,
                200.0,
                12.0,
                0.71,
                EQ_STEEP + 96,
                210.0,
                2.4144,
            ),
            (
                Shape::Tilt,
                1000.0,
                5.0,
                0.71,
                EQ_STEEP + 18,
                2000.0,
                2.4190,
            ),
            // Between the sixes: cuts, one that rings, shelves, and a flat
            // bell on both sides of its middle.
            (Shape::LowCut, 1000.0, 0.0, EQ_Q_FLAT, 9, 500.0, -9.5424),
            (Shape::HighCut, 1000.0, 0.0, EQ_Q_FLAT, 27, 1100.0, -5.2607),
            (Shape::HighCut, 1000.0, 0.0, 2.0, 27, 1100.0, 1.9924),
            (Shape::LowCut, 1000.0, 0.0, 2.0, 27, 900.0, 1.4257),
            (
                Shape::HighShelf,
                1000.0,
                6.0,
                0.71,
                EQ_STEEP + 9,
                1200.0,
                3.7722,
            ),
            (
                Shape::LowShelf,
                200.0,
                12.0,
                0.71,
                EQ_STEEP + 29,
                210.0,
                4.7886,
            ),
            (Shape::Bell, 1000.0, 6.0, 1.0, EQ_FLAT + 16, 1500.0, 4.3121),
            (Shape::Bell, 1000.0, 6.0, 1.0, EQ_FLAT + 16, 600.0, 2.5076),
            // Shelves of old circuits.
            (Shape::LowShelf, 60.0, 6.0, 0.71, EQ_PASSIVE, 200.0, 4.9967),
            (Shape::LowShelf, 60.0, 12.0, 1.4, EQ_PASSIVE, 600.0, -3.9791),
            (Shape::LowShelf, 100.0, 24.0, 2.0, EQ_PASSIVE, 300.0, 4.7905),
            (Shape::LowShelf, 60.0, -9.0, 2.0, EQ_PASSIVE, 500.0, -5.8780),
            (
                Shape::HighShelf,
                10000.0,
                6.0,
                0.71,
                EQ_PASSIVE,
                4000.0,
                4.1044,
            ),
            (
                Shape::HighShelf,
                10000.0,
                -26.0,
                0.71,
                EQ_PASSIVE,
                8000.0,
                -15.2657,
            ),
            (
                Shape::LowShelf,
                200.0,
                12.0,
                0.71,
                EQ_FEEDBACK,
                200.0,
                4.8594,
            ),
            (
                Shape::LowShelf,
                200.0,
                -4.0,
                0.71,
                EQ_FEEDBACK,
                90.0,
                -3.2833,
            ),
            (
                Shape::HighShelf,
                2000.0,
                9.0,
                0.71,
                EQ_FEEDBACK,
                5000.0,
                6.9876,
            ),
            (
                Shape::HighShelf,
                2000.0,
                -15.0,
                0.71,
                EQ_FEEDBACK,
                1500.0,
                -2.9806,
            ),
            (Shape::LowShelf, 60.0, 10.0, 0.71, EQ_CONSOLE, 40.0, 10.8848),
            (
                Shape::LowShelf,
                60.0,
                10.0,
                0.71,
                EQ_CONSOLE,
                640.0,
                -1.3017,
            ),
            (
                Shape::LowShelf,
                150.0,
                -6.0,
                0.71,
                EQ_CONSOLE,
                300.0,
                -3.7956,
            ),
            (
                Shape::LowShelf,
                500.0,
                24.0,
                0.71,
                EQ_CONSOLE,
                900.0,
                12.9941,
            ),
            (
                Shape::HighShelf,
                12000.0,
                15.0,
                0.71,
                EQ_CONSOLE,
                8000.0,
                12.8194,
            ),
            (
                Shape::HighShelf,
                12000.0,
                15.0,
                0.71,
                EQ_CONSOLE,
                600.0,
                -1.4904,
            ),
            (
                Shape::HighShelf,
                3000.0,
                -26.0,
                0.71,
                EQ_CONSOLE,
                2500.0,
                -17.9393,
            ),
            (Shape::Bell, 4800.0, 9.0, 0.71, EQ_CONSOLE, 3000.0, 7.2292),
            (
                Shape::Bell,
                1000.0,
                -16.0,
                0.71,
                EQ_CONSOLE,
                1500.0,
                -13.2414,
            ),
            (Shape::Bell, 200.0, 24.0, 0.71, EQ_CONSOLE, 300.0, 20.0337),
            (Shape::LowCut, 80.0, 0.0, 0.71, EQ_CONSOLE, 60.0, -4.4784),
            (Shape::LowCut, 300.0, 0.0, 0.71, EQ_CONSOLE, 400.0, 0.2629),
            (Shape::LowCut, 30.0, 0.0, 0.71, EQ_CONSOLE, 20.0, -5.5655),
            (
                Shape::LowCut,
                2000.0,
                0.0,
                0.71,
                EQ_CONSOLE,
                700.0,
                -28.4929,
            ),
            (Shape::LowCut, 120.0, 0.0, 0.71, EQ_CONSOLE, 90.0, -5.3449),
            (Shape::Bell, 5000.0, 6.0, 1.0, EQ_PASSIVE, 8000.0, 3.7379),
            (Shape::Bell, 5000.0, 1.0, 0.8, EQ_PASSIVE, 7000.0, 0.5053),
            (Shape::Bell, 16000.0, 19.0, 0.6, EQ_PASSIVE, 9000.0, 14.5754),
            (Shape::Bell, 500.0, 3.0, 1.2, EQ_PASSIVE, 700.0, 1.2512),
            (Shape::Bell, 200.0, 26.0, 0.4, EQ_PASSIVE, 500.0, 22.3981),
            (Shape::Bell, 1700.0, 9.0, 2.0, EQ_PASSIVE, 2300.0, 4.2616),
            (Shape::Bell, 700.0, -4.0, 0.9, EQ_PASSIVE, 1000.0, -3.3873),
            (Shape::Bell, 3000.0, -18.0, 1.5, EQ_PASSIVE, 2500.0, -8.2676),
            (Shape::Bell, 12000.0, 28.0, 3.0, EQ_PASSIVE, 9000.0, 13.6858),
            (Shape::Bell, 1000.0, 9.0, 2.5, EQ_STEADY, 1500.0, 5.6424),
            (Shape::Bell, 1000.0, -14.0, 1.2, EQ_STEADY, 600.0, -11.491),
            (Shape::Bell, 300.0, 28.0, 0.7, EQ_STEADY, 900.0, 21.5068),
            (Shape::Bell, 1000.0, 6.0, 2.5, EQ_BROAD, 1500.0, 5.3258),
            (Shape::Bell, 4000.0, -18.0, 2.5, EQ_BROAD, 2500.0, -12.2841),
            (Shape::LowShelf, 200.0, 8.0, 0.71, EQ_STEADY, 150.0, 7.2552),
            (
                Shape::HighShelf,
                3000.0,
                -20.0,
                0.71,
                EQ_STEADY,
                2000.0,
                -15.0031,
            ),
            (Shape::LowShelf, 200.0, 12.0, 0.71, EQ_BROAD, 500.0, 2.2456),
            (
                Shape::HighShelf,
                5000.0,
                15.0,
                0.71,
                EQ_BROAD,
                900.0,
                -0.7315,
            ),
            (
                Shape::HighShelf,
                1200.0,
                -26.0,
                0.71,
                EQ_BROAD,
                4000.0,
                -24.7025,
            ),
            (
                Shape::LowShelf,
                112.0,
                20.83,
                0.71,
                EQ_SLIDING,
                60.0,
                14.7533,
            ),
            (
                Shape::LowShelf,
                112.0,
                13.0,
                0.71,
                EQ_SLIDING,
                400.0,
                -0.8518,
            ),
            (
                Shape::LowShelf,
                200.0,
                -6.0,
                0.71,
                EQ_SLIDING,
                500.0,
                0.3975,
            ),
            (Shape::LowShelf, 60.0, 28.0, 0.71, EQ_SLIDING, 250.0, 3.8761),
            (
                Shape::HighShelf,
                15300.0,
                20.0,
                0.71,
                EQ_SLIDING,
                4000.0,
                8.9522,
            ),
            (
                Shape::HighShelf,
                15300.0,
                6.0,
                0.71,
                EQ_SLIDING,
                7000.0,
                2.3081,
            ),
            (
                Shape::HighShelf,
                8000.0,
                -3.0,
                0.71,
                EQ_SLIDING,
                15000.0,
                -6.0002,
            ),
            (
                Shape::HighShelf,
                5000.0,
                28.0,
                0.71,
                EQ_SLIDING,
                1500.0,
                17.6471,
            ),
            (
                Shape::HighShelf,
                1200.0,
                -12.0,
                0.71,
                EQ_SLIDING,
                300.0,
                -3.6405,
            ),
            (
                Shape::HighShelf,
                20000.0,
                9.0,
                0.71,
                EQ_LIFTING,
                5000.0,
                2.2271,
            ),
            (
                Shape::HighShelf,
                2500.0,
                17.0,
                0.71,
                EQ_LIFTING,
                900.0,
                9.9587,
            ),
            (
                Shape::HighShelf,
                10000.0,
                -8.0,
                0.71,
                EQ_LIFTING,
                6000.0,
                -3.7675,
            ),
            (Shape::HighShelf, 40.0, 28.0, 0.71, EQ_LIFTING, 30.0, 24.91),
            (Shape::Bell, 160.0, 9.0, 1.0, EQ_LIFTING, 500.0, 5.3189),
            (Shape::Bell, 1000.0, -14.0, 1.0, EQ_LIFTING, 700.0, -8.2871),
            (Shape::LowShelf, 40.0, 12.0, 0.71, EQ_OPENED, 15.0, 11.9999),
            (Shape::LowShelf, 300.0, 6.0, 0.71, EQ_OPENED, 900.0, 1.3689),
            (
                Shape::LowShelf,
                2000.0,
                -20.0,
                0.71,
                EQ_OPENED,
                6000.0,
                -11.2223,
            ),
            (
                Shape::HighShelf,
                8000.0,
                12.0,
                0.71,
                EQ_OPENED,
                20000.0,
                11.7387,
            ),
            (
                Shape::HighShelf,
                900.0,
                -5.0,
                0.71,
                EQ_OPENED,
                500.0,
                -2.5339,
            ),
            (Shape::HighShelf, 60.0, 26.0, 0.71, EQ_OPENED, 40.0, 22.5393),
            (Shape::Bell, 1000.0, 9.0, 2.5, EQ_OPENED, 1500.0, 3.6176),
            (Shape::Bell, 300.0, -12.0, 0.8, EQ_OPENED, 500.0, -9.8192),
            (
                Shape::LowShelf,
                100.0,
                12.0,
                0.71,
                EQ_CHANNEL,
                60.0,
                11.1201,
            ),
            (Shape::LowShelf, 56.0, 6.0, 2.0, EQ_CHANNEL, 40.0, 5.2545),
            (
                Shape::LowShelf,
                200.0,
                -9.0,
                1.2,
                EQ_CHANNEL,
                500.0,
                -3.5008,
            ),
            (Shape::LowShelf, 330.0, 28.0, 2.0, EQ_CHANNEL, 90.0, 9.5805),
            (
                Shape::HighShelf,
                10000.0,
                12.0,
                0.71,
                EQ_CHANNEL,
                6000.0,
                10.5298,
            ),
            (
                Shape::HighShelf,
                15000.0,
                8.0,
                2.0,
                EQ_CHANNEL,
                12000.0,
                7.6972,
            ),
            (
                Shape::HighShelf,
                4000.0,
                -15.0,
                1.4,
                EQ_CHANNEL,
                9000.0,
                -14.7853,
            ),
            (
                Shape::HighShelf,
                2000.0,
                26.0,
                0.71,
                EQ_CHANNEL,
                500.0,
                7.6485,
            ),
            (Shape::Bell, 1000.0, 9.0, 0.8, EQ_CHANNEL, 1500.0, 7.3723),
            (Shape::Bell, 300.0, -15.0, 0.4, EQ_CHANNEL, 500.0, -10.7143),
            (Shape::Bell, 5000.0, 4.0, 3.0, EQ_CHANNEL, 4000.0, 2.4753),
            (Shape::LowCut, 47.0, 0.0, 0.71, EQ_CHANNEL, 40.0, -5.3369),
            (Shape::LowCut, 120.0, 0.0, 0.71, EQ_CHANNEL, 150.0, -1.6341),
            (Shape::LowCut, 300.0, 0.0, 0.71, EQ_CHANNEL, 100.0, -25.8697),
            (
                Shape::HighCut,
                3900.0,
                0.0,
                0.71,
                EQ_CHANNEL,
                5000.0,
                -6.4802,
            ),
            (
                Shape::HighCut,
                10000.0,
                0.0,
                0.71,
                EQ_CHANNEL,
                9000.0,
                -1.6821,
            ),
            (
                Shape::HighCut,
                18000.0,
                0.0,
                0.71,
                EQ_CHANNEL,
                15000.0,
                -0.9848,
            ),
        ];
        for (shape, hz, gain_db, q, slope, at, db) in cases {
            let band = EqBand {
                on: true,
                shape,
                hz,
                gain_db,
                q,
                slope,
                ..EqBand::default()
            };
            let got = eq_analog_db(&band, 48_000.0, at);
            assert!((got - db).abs() < 0.001, "{shape:?} at {at}: {got}");
        }
    }

    #[test]
    fn a_band_is_read_from_a_plugins_settings_in_the_order_the_kit_lists_them() {
        let rows = [
            1.0, 3.0, 45.0, 0.0, 0.71, 18.0, 4.0, 0.0, -30.0, -6.0, 12.0, 10.0, 120.0, 0.0, 0.0,
            0.0, 0.0, // The second band: a bell that follows the level.
            1.0, 0.0, 6200.0, -3.0, 3.0, 54.0, 3.0, 1.0, -24.0, -9.0, 8.0, 5.0, 200.0, 1.0, 1.0,
            1.0, 0.0,
        ];
        let cut = EqBand::read(|i| rows[i], 0, 0.0);
        assert_eq!(
            cut,
            EqBand {
                on: true,
                shape: Shape::LowCut,
                hz: 45.0,
                gain_db: 0.0,
                q: 0.71,
                slope: 24,
                place: Place::Side,
                dynamic: None,
                beside: None,
            }
        );
        let bell = EqBand::read(|i| rows[i], EQ_BAND_SETTINGS, 10.0);
        // A bell has no slope to speak of until it is flat, when it is as
        // steep as it can be that is asked.
        assert_eq!(
            (bell.shape, bell.slope, bell.place),
            (Shape::Bell, 60, Place::Mid)
        );
        let other = EqBand { slope: 12, ..bell };
        assert_eq!(bell.held(48_000.0), other.held(48_000.0));
        assert!(!far(&bell, &other) && far(&bell, &bell.flat(true)));
        assert_eq!(bell.flat(true).slope, EQ_FLAT + 48);
        assert_eq!(
            bell.dynamic,
            Some(EqDynamic {
                threshold_db: -24.0,
                range_db: -9.0,
                reach_db: 8.0,
                attack_ms: 5.0,
                release_ms: 200.0,
                below: true,
                relative: true,
                keyed: true,
                listen_hz: None,
                listen_q: None,
                listen_place: None,
                share: 1.0,
                ahead_ms: 10.0,
                linear: true,
                stands: false,
                spread: 0.0,
                lean: false,
                finds: false,
                sudden: 0.0,
            })
        );
        // Off, it is a band that is not there, whatever else it says.
        let off = EqBand::read(|i| if i == 0 { 0.0 } else { rows[i] }, 0, 0.0);
        assert!(!off.on);
    }

    #[test]
    fn a_long_filter_goes_to_a_band_that_may_be_linear_and_not_to_one_that_may_not() {
        let moving = |hz: f32, linear: bool| EqBand {
            dynamic: Some(EqDynamic {
                linear,
                ..EqDynamic::default()
            }),
            ..band(Shape::Bell, hz, 0.0, 2.0, 12)
        };
        let taken = |eq: &Eq, index: usize, band: &EqBand| {
            eq.linear.as_ref().is_some_and(|l| l.takes(index, band))
        };
        // One long filter and two bands that follow the level: the
        // lower would have it, but it is told to run as a filter.
        let mut eq = Eq::linear_dynamic(48_000.0, 40, 1);
        let (low, high) = (moving(200.0, false), moving(3000.0, true));
        eq.set(0, &low);
        eq.set(1, &high);
        assert!(!taken(&eq, 0, &low) && taken(&eq, 1, &high));
        // Both allowed, the lower has it, as before.
        let mut eq = Eq::linear_dynamic(48_000.0, 40, 1);
        let low = moving(200.0, true);
        eq.set(0, &low);
        eq.set(1, &high);
        assert!(taken(&eq, 0, &low) && !taken(&eq, 1, &high));
        // Told it may no longer, it gives the filter up to the other.
        let low = moving(200.0, false);
        eq.set(0, &low);
        assert!(!taken(&eq, 0, &low) && taken(&eq, 1, &high));
    }

    #[test]
    fn a_band_bypassed_is_not_heard_and_keeps_every_number() {
        let rows = [
            1.0, 0.0, 2400.0, 6.0, 1.2, 1.0, 0.0, 0.0, -30.0, -6.0, 12.0, 10.0, 120.0, 0.0, 0.0,
            0.0, 0.0,
        ];
        let set = EqBand::read(|i| rows[i], 0, 0.0);
        let bypassed = EqBand::read(|i| if i == 16 { 1.0 } else { rows[i] }, 0, 0.0);
        assert!(set.on && !bypassed.on);
        assert_eq!(
            EqBand {
                on: true,
                ..bypassed
            },
            set
        );
        // In the sound: bypassed it is the sound as it came, and
        // switched back it is the band again, eased both ways.
        let mut eq = Eq::new(48_000.0);
        eq.set(0, &set);
        eq.settle();
        let x = tone(48_000.0, 2400.0, 0.25, 48_000);
        let run = |eq: &mut Eq| -> Vec<f32> { x.iter().map(|v| eq.next(*v, *v).0).collect() };
        let lifted = level_at(&run(&mut eq)[24_000..], 48_000.0, 2400.0);
        eq.set(0, &bypassed);
        let plain = level_at(&run(&mut eq)[24_000..], 48_000.0, 2400.0);
        eq.set(0, &set);
        let again = level_at(&run(&mut eq)[24_000..], 48_000.0, 2400.0);
        assert!((20.0 * (lifted / 0.25).log10() - 6.0).abs() < 0.05);
        assert!((20.0 * (plain / 0.25).log10()).abs() < 0.01);
        assert!((again - lifted).abs() < 1e-4);
    }

    // How loud a tone of `hz` comes out of `eq`, in dB against how
    // loud it went in, on the left and on the right, once settled.
    fn comes_out(eq: &mut Eq, hz: f64, (left, right): (f64, f64)) -> (f64, f64) {
        let x = tone(48_000.0, hz, 0.25, 48_000);
        let (mut l, mut r) = (Vec::new(), Vec::new());
        for v in &x {
            let out = eq.next(*v * left as f32, *v * right as f32);
            l.push(out.0);
            r.push(out.1);
        }
        let db = |y: &[f32]| 20.0 * (level_at(&y[24_000..], 48_000.0, hz) / 0.25 + 1e-12).log10();
        (db(&l), db(&r))
    }

    #[test]
    fn listening_to_a_band_lets_through_the_sound_round_its_pitch_and_little_else() {
        let mut eq = Eq::new(48_000.0);
        eq.set(0, &band(Shape::Bell, 1000.0, 0.0, 2.0, 12));
        eq.settle();
        eq.hear(Some(0));
        assert!(comes_out(&mut eq, 1000.0, (1.0, 1.0)).0.abs() < 0.1);
        // A decade either side, a window of that width is 26 dB down.
        assert!(comes_out(&mut eq, 100.0, (1.0, 1.0)).0 < -24.0);
        assert!(comes_out(&mut eq, 10_000.0, (1.0, 1.0)).0 < -24.0);
        // A narrower band is a narrower window.
        eq.set(0, &band(Shape::Bell, 1000.0, 0.0, 8.0, 12));
        assert!(comes_out(&mut eq, 500.0, (1.0, 1.0)).0 < -20.0);
    }

    #[test]
    fn what_is_heard_is_the_band_after_every_band_has_changed_it() {
        let mut eq = Eq::new(48_000.0);
        eq.set(0, &band(Shape::Bell, 1000.0, 6.0, 2.0, 12));
        eq.set(1, &band(Shape::Bell, 1400.0, -9.0, 0.7, 12));
        eq.settle();
        let whole = comes_out(&mut eq, 1000.0, (1.0, 1.0)).0;
        eq.hear(Some(0));
        let alone = comes_out(&mut eq, 1000.0, (1.0, 1.0)).0;
        // Its own lift and the other band's cut are both in it.
        assert!(whole < 1.0 && whole > -4.0, "{whole}");
        assert!((alone - whole).abs() < 0.1, "{alone} against {whole}");
    }

    #[test]
    fn a_band_can_be_heard_as_the_sound_was_before_any_band_changed_it() {
        for linear in [false, true] {
            let mut eq = match linear {
                true => Eq::linear(48_000.0, 40),
                false => Eq::new(48_000.0),
            };
            eq.set(0, &band(Shape::Bell, 1000.0, -12.0, 2.0, 12));
            eq.set(1, &band(Shape::LowCut, 200.0, 0.0, EQ_Q_FLAT, 48));
            eq.settle();
            eq.hear_in(Some(0));
            let at = |eq: &mut Eq, hz: f64| comes_out(eq, hz, (1.0, 1.0)).0;
            let there = at(&mut eq, 1000.0);
            assert!(there.abs() < 0.1, "{linear}: {there}");
            assert!(at(&mut eq, 100.0) < -24.0);
            // For a cut it is what the cut takes away.
            eq.hear_in(Some(1));
            let cut = at(&mut eq, 50.0);
            assert!(cut.abs() < 1.0, "{linear}: {cut}");
            assert!(at(&mut eq, 2000.0) < -25.0);
            // And after the bands again, there is next to nothing of it.
            eq.hear(Some(1));
            assert!(at(&mut eq, 50.0) < -40.0, "{linear}");
        }
    }

    #[test]
    fn going_from_what_came_in_to_what_was_made_of_it_makes_no_step() {
        let mut eq = Eq::new(48_000.0);
        eq.set(0, &band(Shape::HighShelf, 300.0, -18.0, EQ_Q_FLAT, 12));
        eq.settle();
        let turn = std::f64::consts::TAU * 400.0 / 48_000.0;
        let mut most = 0.0f32;
        let mut was = 0.0;
        for i in 0..48_000 {
            match (i / 6000) % 2 {
                0 => eq.hear(Some(0)),
                _ => eq.hear_in(Some(0)),
            }
            let x = (0.5 * (turn * i as f64).sin()) as f32;
            let y = eq.next(x, x).0;
            if i > 0 {
                most = most.max((y - was).abs());
            }
            was = y;
        }
        // A 400 Hz sine at a half moves by 0.026 a sample at most.
        assert!(most < 0.035, "{most}");
    }

    #[test]
    fn listening_to_a_shelf_or_a_cut_lets_through_the_side_it_works_on() {
        for (shape, kept, lost) in [
            (Shape::LowShelf, 40.0, 2000.0),
            (Shape::LowCut, 40.0, 2000.0),
            (Shape::HighShelf, 4000.0, 20.0),
            (Shape::HighCut, 4000.0, 20.0),
        ] {
            let mut eq = Eq::new(48_000.0);
            let hz = if kept < lost { 200.0 } else { 400.0 };
            // Bypassed, so that the tones are told apart by the
            // window alone: a band that is not heard can still be
            // listened to, which is how its place is found.
            let mut it = band(shape, hz, 0.0, EQ_Q_FLAT, 12);
            it.on = false;
            eq.set(0, &it);
            eq.settle();
            eq.hear(Some(0));
            let near = comes_out(&mut eq, kept, (1.0, 1.0)).0;
            let far = comes_out(&mut eq, lost, (1.0, 1.0)).0;
            assert!(near.abs() < 1.0, "{shape:?}: {near} dB on its side");
            assert!(far < -25.0, "{shape:?}: {far} dB on the other");
        }
    }

    #[test]
    fn listening_to_a_band_on_one_part_plays_that_part_alone() {
        let hear = |place: Place, sides: (f64, f64)| {
            let mut eq = Eq::new(48_000.0);
            eq.set(
                0,
                &EqBand {
                    place,
                    ..band(Shape::Bell, 1000.0, 0.0, 1.0, 12)
                },
            );
            eq.settle();
            eq.hear(Some(0));
            comes_out(&mut eq, 1000.0, sides)
        };
        // The left alone: the right is silent, whatever is on it.
        let (l, r) = hear(Place::Left, (1.0, 1.0));
        assert!(l.abs() < 0.1 && r < -100.0, "{l} {r}");
        let (l, r) = hear(Place::Right, (1.0, 1.0));
        assert!(r.abs() < 0.1 && l < -100.0, "{l} {r}");
        // What the sides share, on both; a sound on one side is half
        // on each.
        let (l, r) = hear(Place::Mid, (1.0, 0.0));
        assert!((l + 6.02).abs() < 0.1 && (r + 6.02).abs() < 0.1, "{l} {r}");
        // What differs between them: nothing, of a sound in the
        // middle.
        let (l, r) = hear(Place::Side, (1.0, 1.0));
        assert!(l < -100.0 && r < -100.0, "{l} {r}");
        let (l, r) = hear(Place::Side, (1.0, 0.0));
        assert!((l + 6.02).abs() < 0.1 && (r + 6.02).abs() < 0.1, "{l} {r}");
    }

    #[test]
    fn listening_to_what_a_band_goes_by_is_what_moves_it() {
        // A band on the middle at 3 kHz that goes by the sides of the key at
        // 200 Hz: of the sound there is nothing, of the key what is there.
        let set = EqDynamic {
            keyed: true,
            listen_hz: Some(200.0),
            listen_q: Some(2.0),
            listen_place: Some(Place::Side),
            ..EqDynamic::default()
        };
        let of = EqBand {
            place: Place::Mid,
            dynamic: Some(set),
            ..band(Shape::Bell, 3000.0, 0.0, 1.0, 12)
        };
        for linear in [false, true] {
            let comes = |sound: (f32, f64), key: (f32, f64)| {
                let mut eq = match linear {
                    true => Eq::linear(48_000.0, 40),
                    false => Eq::new(48_000.0),
                };
                eq.set(0, &of);
                eq.settle();
                eq.hear_ear(Some(0));
                let of = |hz: f64| tone(48_000.0, hz, 0.5, 48_000);
                let (a, b) = (of(sound.1), of(key.1));
                let out: Vec<f32> = (a.iter().zip(&b))
                    .map(|(x, k)| eq.next_keyed(*x, sound.0 * x, *k, key.0 * k).0)
                    .collect();
                20.0 * (level_at(&out[24_000..], 48_000.0, key.1) / 0.5).log10()
            };
            // The sides of the key at 200 Hz, as loud as they are.
            let there = comes((1.0, 3000.0), (-1.0, 200.0));
            assert!(there.abs() < 0.1, "{linear}: {there}");
            // Its middle, and another pitch of it, and the sound itself.
            assert!(comes((1.0, 3000.0), (1.0, 200.0)) < -80.0);
            assert!(comes((1.0, 3000.0), (-1.0, 2000.0)) < -15.0);
            assert!(comes((-1.0, 200.0), (-1.0, 900.0)) < -10.0);
        }
        // One that goes by nothing is heard as it is without.
        let mut one = Eq::new(48_000.0);
        let still = EqBand {
            dynamic: None,
            ..of
        };
        one.set(0, &still);
        let mut two = one.clone();
        one.hear(Some(0));
        two.hear_ear(Some(0));
        for x in tone(48_000.0, 700.0, 0.5, 4800) {
            assert_eq!(one.next(x, x), two.next(x, x));
        }
    }

    #[test]
    fn what_a_band_changes_is_the_whole_sound_less_the_sound_without_it() {
        let bands = [
            band(Shape::LowShelf, 200.0, 5.0, EQ_Q_FLAT, 12),
            band(Shape::Bell, 1000.0, 6.0, 2.0, 12),
            band(Shape::Bell, 1400.0, -9.0, 0.7, 12),
        ];
        let (mut whole, mut without, mut eq) =
            (Eq::new(48_000.0), Eq::new(48_000.0), Eq::new(48_000.0));
        for (i, b) in bands.iter().enumerate() {
            whole.set(i, b);
            eq.set(i, b);
            if i != 1 {
                without.set(i, b);
            }
        }
        [&mut whole, &mut without, &mut eq]
            .into_iter()
            .for_each(Eq::settle);
        eq.hear_how(Some(1), true);
        let mut dice = Dice(5);
        let (mut most, mut loud) = (0.0f32, 0.0f32);
        for i in 0..48_000 {
            let x = 0.25 * dice.next();
            let want = whole.next(x, -x).0 - without.next(x, -x).0;
            let got = eq.next(x, -x).0;
            // Once it has eased in.
            if i > 9600 {
                most = most.max((want - got).abs());
                loud = loud.max(want.abs());
            }
        }
        assert!(loud > 0.01, "the band changes something: {loud}");
        assert!(most < 1e-4, "{most} from the whole less the rest");

        // A band that is off changes nothing: silence.
        let mut off = bands[1];
        off.on = false;
        eq.set(1, &off);
        let quiet = (0..48_000).fold(0.0f32, |most, i| {
            let y = eq.next(0.25 * dice.next(), 0.0).0;
            if i > 24_000 { most.max(y.abs()) } else { most }
        });
        assert!(quiet < 1e-5, "{quiet}");
        // Stopped, the whole sound is back.
        eq.set(1, &bands[1]);
        eq.hear(None);
        for i in 0..48_000 {
            let x = 0.25 * dice.next();
            let (want, got) = (whole.next(x, x).0, eq.next(x, x).0);
            if i > 24_000 {
                assert!((want - got).abs() < 1e-5, "sample {i}: {want} {got}");
            }
        }
    }

    #[test]
    fn in_linear_phase_what_a_band_changes_is_heard_as_the_sound_round_it() {
        let lift = band(Shape::Bell, 1000.0, 6.0, 2.0, 12);
        let (mut round, mut change) = (Eq::linear(48_000.0, 40), Eq::linear(48_000.0, 40));
        round.set(0, &lift);
        change.set(0, &lift);
        round.settle();
        change.settle();
        round.hear(Some(0));
        change.hear_how(Some(0), true);
        let mut dice = Dice(9);
        for i in 0..24_000 {
            let x = 0.25 * dice.next();
            assert_eq!(round.next(x, x), change.next(x, x), "sample {i}");
        }
    }

    #[test]
    fn stopping_listening_gives_the_whole_sound_back_with_no_step() {
        let bands = [
            band(Shape::Bell, 1000.0, 6.0, 2.0, 12),
            band(Shape::HighShelf, 6000.0, -4.0, EQ_Q_FLAT, 12),
        ];
        let (mut plain, mut eq) = (Eq::new(48_000.0), Eq::new(48_000.0));
        for (i, b) in bands.iter().enumerate() {
            plain.set(i, b);
            eq.set(i, b);
        }
        plain.settle();
        eq.settle();
        let mut dice = Dice(11);
        let (mut last, mut step) = (0.0f32, 0.0f32);
        for i in 0..48_000 {
            if i == 4800 {
                eq.hear(Some(0));
            }
            if i == 24_000 {
                eq.hear(None);
            }
            // A slow tone under noise far quieter: a step would stand
            // out of it.
            let x = 0.5 * (TAU * 50.0 * i as f64 / 48_000.0).sin() as f32 + 1e-4 * dice.next();
            let (want, got) = (plain.next(x, x).0, eq.next(x, x).0);
            step = step.max((got - last).abs());
            last = got;
            if i > 30_000 {
                assert!((want - got).abs() < 1e-6, "sample {i}: {want} {got}");
            }
        }
        // The tone alone moves 0.0033 a sample at its steepest.
        assert!(step < 0.01, "a step of {step}");
        // Listening to a band that is not there is listening to
        // nothing: the sound is whole.
        eq.hear(Some(30));
        assert_eq!(eq.hearing(), None);
    }

    const TAU: f64 = std::f64::consts::TAU;

    fn band(shape: Shape, hz: f32, gain_db: f32, q: f32, slope: u32) -> EqBand {
        EqBand {
            on: true,
            shape,
            hz,
            gain_db,
            q,
            slope,
            place: Place::Stereo,
            dynamic: None,
            beside: None,
        }
    }

    // The furthest a band strays from its analog self, in dB, at any
    // pitch up to 20 kHz where the analog one is above 40 dB down:
    // further down than that the two differ by more and nobody can
    // hear either.
    fn strays(band: &EqBand, rate: f32) -> f64 {
        let mut eq = Eq::new(rate);
        eq.set(0, band);
        (0..600)
            .map(|i| 10.0 * 2000f64.powf(i as f64 / 599.0))
            .filter(|hz| analog_db(band, *hz) > -40.0)
            // A notch is nothing at one pitch: a hair either side of
            // it the two are far apart in dB and alike to the ear.
            .filter(|hz| band.shape != Shape::Notch || (hz / band.hz as f64).log2().abs() > 0.05)
            .map(|hz| (eq.response(hz as f32, Place::Left).0 as f64 - analog_db(band, hz)).abs())
            .fold(0.0, f64::max)
    }

    // The same bell made the usual way, for what the fitting buys.
    fn usual_bell_db(band: &EqBand, rate: f64, hz: f64) -> f64 {
        let root = 10f64.powf(band.gain_db as f64 / 40.0);
        let q = band.q as f64;
        let c = plain(
            TAU * band.hz as f64 / rate,
            q * root,
            [1.0, (root * root - 1.0) / (q * root), 0.0],
        );
        20.0 * section_at(&c, TAU * hz / rate).0.log10()
    }

    // A tone of `hz` as loud as `size`, `n` samples.
    fn tone(rate: f64, hz: f64, size: f64, n: usize) -> Vec<f32> {
        (0..n)
            .map(|i| (size * (TAU * hz * i as f64 / rate).sin()) as f32)
            .collect()
    }

    // How loud `x` is at `hz`, by a sum against a tone of that pitch.
    fn level_at(x: &[f32], rate: f64, hz: f64) -> f64 {
        let (mut re, mut im) = (0.0, 0.0);
        for (i, v) in x.iter().enumerate() {
            let turn = TAU * hz * i as f64 / rate;
            re += *v as f64 * turn.cos();
            im += *v as f64 * turn.sin();
        }
        2.0 * (re * re + im * im).sqrt() / x.len() as f64
    }

    struct Dice(u32);
    impl Dice {
        fn next(&mut self) -> f32 {
            self.0 ^= self.0 << 13;
            self.0 ^= self.0 >> 17;
            self.0 ^= self.0 << 5;
            (self.0 >> 8) as f32 / (1u32 << 24) as f32
        }
    }

    #[test]
    fn with_no_band_on_the_sound_is_untouched() {
        let mut eq = Eq::new(48_000.0);
        eq.set(3, &EqBand::default());
        let mut dice = Dice(5);
        for _ in 0..1000 {
            let (l, r) = (dice.next() - 0.5, dice.next() - 0.5);
            assert_eq!(eq.next(l, r), (l, r));
        }
    }

    #[test]
    fn a_bell_keeps_its_shape_to_the_top_of_hearing_where_the_usual_one_is_squeezed() {
        // A bell at 10 kHz, 12 dB up, at 44.1 kHz. The usual one is
        // narrower than asked on its upper side, and by 16 kHz it is
        // dB short. The fitted one, with the top put right, is
        // within a tenth of a dB all the way to 20 kHz.
        let b = band(Shape::Bell, 10_000.0, 12.0, 1.0, 12);
        let rate = 44_100.0;
        let usual = (0..200)
            .map(|i| 1000.0 + 95.0 * i as f64)
            .map(|hz| (usual_bell_db(&b, rate, hz) - analog_db(&b, hz)).abs())
            .fold(0.0, f64::max);
        let fitted = strays(&b, rate as f32);
        println!("EQ bell at 10k: usual {usual:.2} dB, fitted {fitted:.2} dB");
        assert!(usual > 3.5, "the usual bell strays {usual} dB");
        assert!(fitted < 0.1, "the fitted bell strays {fitted} dB");
    }

    #[test]
    fn every_shape_keeps_near_its_analog_self_at_every_pitch() {
        // The furthest any setting strays, in dB, by where the band
        // is put: under 1 kHz, to 5 kHz, to 10 kHz, and to 16 kHz;
        // over 18 dB of gain either way, widths from Q 0.3 to 10 and
        // every slope, with the top put right. These are what was
        // measured, with a little room (`docs/eq.md` has the table
        // and what it means): nobody publishes theirs. What is left
        // over a quarter of a dB is far down the slopes of cuts and
        // band passes, and bands put above 10 kHz.
        let edges = [1000.0f32, 5000.0, 10_000.0, 16_000.0];
        let pitches = [
            20.0f32, 30.0, 100.0, 300.0, 1000.0, 2000.0, 3000.0, 5000.0, 7000.0, 10_000.0,
            13_000.0, 16_000.0,
        ];
        // Each kind, and the most it may stray in each of the four
        // ranges at 44.1 and 48 kHz, then at 96 kHz and over, where
        // half the rate is far above anything heard.
        let kinds: [(&str, Shape, u32, [f64; 4], f64); 9] = [
            ("bell", Shape::Bell, 12, [0.03, 0.08, 0.09, 0.27], 0.02),
            (
                "high shelf 12",
                Shape::HighShelf,
                12,
                [0.01, 0.03, 0.15, 0.27],
                0.06,
            ),
            (
                "low shelf 12",
                Shape::LowShelf,
                12,
                [0.01, 0.03, 0.15, 0.27],
                0.06,
            ),
            (
                "high shelf 6",
                Shape::HighShelf,
                6,
                [0.03, 0.11, 0.3, 0.4],
                0.18,
            ),
            ("tilt 6", Shape::Tilt, 6, [0.03, 0.11, 0.3, 0.4], 0.18),
            ("high cut", Shape::HighCut, 0, [0.8, 1.4, 2.1, 0.9], 0.38),
            ("low cut", Shape::LowCut, 0, [0.01, 0.02, 0.08, 0.33], 0.03),
            (
                "band pass",
                Shape::BandPass,
                12,
                [1.2, 1.5, 0.7, 1.05],
                0.33,
            ),
            ("notch", Shape::Notch, 12, [0.01, 0.05, 0.28, 1.0], 0.06),
        ];
        let mut failed = Vec::new();
        for rate in [44_100.0f32, 48_000.0, 96_000.0, 192_000.0] {
            for (name, shape, slope, low_rate, high_rate) in kinds {
                let ceilings = match rate < 90_000.0 {
                    true => low_rate,
                    false => [high_rate; 4],
                };
                let mut worst = [0.0f64; 4];
                for hz in pitches {
                    let at = edges.iter().position(|e| hz <= *e).unwrap_or(3);
                    let gains: &[f32] = match shape {
                        Shape::Bell | Shape::HighShelf | Shape::LowShelf | Shape::Tilt => {
                            &[-18.0, -6.0, 6.0, 18.0]
                        }
                        _ => &[0.0],
                    };
                    let slopes: &[u32] = match slope {
                        0 => &[6, 12, 18, 24, 48, 96],
                        _ => &[slope],
                    };
                    for q in [0.3f32, EQ_Q_FLAT, 2.0, 10.0] {
                        let cut = matches!(shape, Shape::LowCut | Shape::HighCut);
                        if cut && q != EQ_Q_FLAT {
                            continue;
                        }
                        for (gain, slope) in gains
                            .iter()
                            .flat_map(|g| slopes.iter().map(move |s| (*g, *s)))
                        {
                            let off = strays(&band(shape, hz, gain, q, slope), rate);
                            worst[at] = worst[at].max(off);
                        }
                    }
                }
                println!("EQ {rate} {name:14} {worst:.2?}");
                for (at, (off, ceiling)) in worst.iter().zip(ceilings).enumerate() {
                    if *off > ceiling {
                        failed.push(format!("{name} at {rate}: {off:.2} dB to {} Hz", edges[at]));
                    }
                }
            }
        }
        assert!(failed.is_empty(), "{failed:#?}");
    }

    // What comes out of `eq` for one sample on either side, taken at each
    // pitch as how loud and how far round, less its own lateness.
    fn answers(
        eq: &mut Eq,
        (left, right): (f32, f32),
        rate: f64,
        hz: &[f64],
    ) -> Vec<[(f64, f64); 2]> {
        let late = eq.latency() as f64;
        // A section takes the first sample it is given for a level that was
        // always there, so silence comes first.
        (0..256).for_each(|_| {
            eq.next(0.0, 0.0);
        });
        let rings: Vec<(f32, f32)> = (0..rate as usize / 4)
            .map(|i| match i {
                0 => eq.next(left, right),
                _ => eq.next(0.0, 0.0),
            })
            .collect();
        let at = |hz: f64, side: fn(&(f32, f32)) -> f32| {
            let turn = 2.0 * PI * hz / rate;
            let (re, im) = rings
                .iter()
                .enumerate()
                .fold((0.0, 0.0), |(re, im), (n, x)| {
                    let (sin, cos) = (turn * (n as f64 - late)).sin_cos();
                    let x = f64::from(side(x));
                    (re + x * cos, im - x * sin)
                });
            (20.0 * f64::hypot(re, im).max(1e-12).log10(), im.atan2(re))
        };
        hz.iter()
            .map(|hz| [at(*hz, |x| x.0), at(*hz, |x| x.1)])
            .collect()
    }

    fn analog_turn(band: &EqBand, hz: f64) -> f64 {
        analog::analog_turn(band, &Rungs::of(band), hz)
    }

    // The short way round, in degrees.
    fn apart(a: f64, b: f64) -> f64 {
        (a - b).sin().atan2((a - b).cos()).to_degrees().abs()
    }

    #[test]
    fn how_far_an_analog_band_turns_is_how_far_a_fitted_one_does_low_down() {
        // The two are written apart, and far under half the rate there is
        // nothing between them.
        let rate = 192_000.0;
        let at = |shape, slope| band(shape, 300.0, 9.0, 1.1, slope);
        let mut all = vec![
            at(Shape::Bell, 12),
            at(Shape::Notch, 12),
            at(Shape::BandPass, 12),
            at(Shape::AllPass, 12),
            at(Shape::Bell, EQ_CONSOLE),
            at(Shape::LowCut, EQ_CONSOLE),
            at(Shape::Bell, EQ_CHANNEL),
            at(Shape::LowCut, EQ_CHANNEL),
            at(Shape::HighCut, EQ_CHANNEL),
            flat(300.0, -9.0, 1.1, 36),
            flat(300.0, 9.0, 1.1, 21),
            at(Shape::Notch, 12).flat_at(Some(18)),
            at(Shape::Notch, 12).flat_at(Some(48)),
            at(Shape::BandPass, 12).flat_at(Some(12)),
            at(Shape::BandPass, 12).flat_at(Some(30)),
        ];
        for slope in [
            6,
            12,
            EQ_SHAPED,
            EQ_STEEP + 9,
            EQ_STEEP + 18,
            EQ_STEEP + 27,
            EQ_STEEP + 48,
            EQ_STEEP + 91,
            EQ_PASSIVE,
            EQ_FEEDBACK,
            EQ_CONSOLE,
            EQ_CHANNEL,
        ] {
            all.extend(
                [Shape::LowShelf, Shape::HighShelf, Shape::Tilt].map(|shape| at(shape, slope)),
            );
        }
        for slope in [6, 8, 18, 27, 48, 91, 96, EQ_WALL] {
            all.extend([Shape::LowCut, Shape::HighCut].map(|shape| at(shape, slope)));
        }
        for band in all {
            let band = band.held(rate);
            let (made, count) = sections(&band, rate);
            for hz in [40.0, 100.0, 150.0, 230.0] {
                let turned: f64 = made[..count]
                    .iter()
                    .map(|c| section_at(c, 2.0 * PI * hz / rate).1)
                    .sum();
                let off = apart(turned, analog_turn(&band, hz));
                // A cut of eight sections is out by eight times one.
                assert!(off < 3.0, "{band:?} at {hz}: {off:.2} degrees");
            }
        }
    }

    #[test]
    fn with_an_analog_phase_every_band_turns_and_lifts_as_its_analog_self_does() {
        // The most any is out by to 20 kHz, in degrees and in dB, where it
        // is less than 30 dB down: one shape at a time, put anywhere.
        let mut failed = Vec::new();
        let hz: Vec<f64> = (1..=40).map(|k| 500.0 * f64::from(k)).collect();
        for (rate, most) in [
            (44_100.0f32, (2.0, 0.25)),
            (48_000.0, (2.0, 0.25)),
            (96_000.0, (2.0, 0.2)),
        ] {
            let mut worst = (0.0f64, 0.0f64, String::new(), String::new());
            for at in [200.0f32, 1000.0, 5000.0, 12_000.0, 17_000.0] {
                let one = |shape, gain, q, slope| band(shape, at, gain, q, slope);
                let mut all = vec![
                    one(Shape::Bell, 12.0, 0.5, 12),
                    one(Shape::Bell, -12.0, 4.0, 12),
                    one(Shape::HighShelf, 12.0, 0.7, 12),
                    one(Shape::LowShelf, -12.0, 0.7, 6),
                    one(Shape::HighShelf, -12.0, 0.7, EQ_STEEP + 48),
                    one(Shape::Tilt, 9.0, 0.7, 12),
                    one(Shape::BandPass, 0.0, 1.0, 12),
                    one(Shape::AllPass, 0.0, 1.0, 12),
                    one(Shape::Notch, 0.0, 1.0, 12),
                    flat(at, 12.0, 1.0, 36),
                    flat(at, 12.0, 1.0, 21),
                    one(Shape::LowShelf, 12.0, 0.7, EQ_STEEP + 9),
                ];
                for slope in [9, 12, 24, 29, 96] {
                    all.push(one(Shape::HighCut, 0.0, EQ_Q_FLAT, slope));
                    all.push(one(Shape::LowCut, 0.0, EQ_Q_FLAT, slope));
                }
                for band in all {
                    let mut eq = Eq::analog(rate);
                    eq.set(0, &band);
                    eq.settle();
                    let came = answers(&mut eq, (1.0, 0.0), f64::from(rate), &hz);
                    for (hz, [(db, turn), _]) in hz.iter().zip(came) {
                        let want = analog_db(&band, *hz);
                        if want < -30.0 {
                            continue;
                        }
                        let off = (apart(turn, analog_turn(&band, *hz)), (db - want).abs());
                        let says =
                            || format!("{:?} {} at {at} heard at {hz}", band.shape, band.slope);
                        if off.0 > worst.0 {
                            (worst.0, worst.2) = (off.0, says());
                        }
                        if off.1 > worst.1 {
                            (worst.1, worst.3) = (off.1, says());
                        }
                    }
                }
            }
            println!("{rate}: {worst:?}");
            if worst.0 > most.0 || worst.1 > most.1 {
                failed.push(format!("{rate}: {worst:?}"));
            }
        }
        assert!(failed.is_empty(), "{failed:#?}");
    }

    #[test]
    fn with_an_analog_phase_and_no_band_the_sound_is_only_later() {
        let mut eq = Eq::analog(48_000.0);
        assert_eq!(eq.latency(), EQ_ANALOG_WAIT);
        eq.settle();
        let sound = tone(48_000.0, 997.0, 0.5, 4800);
        let out: Vec<(f32, f32)> = sound.iter().map(|x| eq.next(*x, -*x)).collect();
        for (n, x) in sound.iter().enumerate().take(4800 - EQ_ANALOG_WAIT) {
            assert_eq!(out[n + EQ_ANALOG_WAIT], (*x, -*x), "at {n}");
        }
    }

    #[test]
    fn with_an_analog_phase_bands_on_every_part_are_put_right_together() {
        let rate = 44_100.0f32;
        let hz = [300.0, 3000.0, 9000.0, 15_000.0, 18_000.0];
        let on = |place, band: EqBand| EqBand { place, ..band };
        let bell = |hz, gain| band(Shape::Bell, hz, gain, 1.0, 12);
        let cut = band(Shape::HighCut, 14_000.0, 0.0, EQ_Q_FLAT, 48);
        // On both sides and on two parts, each heard on its own.
        for (parts, bands) in [
            (
                [Place::Left, Place::Right],
                vec![
                    bell(12_000.0, 9.0),
                    on(Place::Left, cut),
                    on(Place::Right, bell(16_000.0, -9.0)),
                ],
            ),
            (
                [Place::Mid, Place::Side],
                vec![
                    bell(12_000.0, 9.0),
                    on(Place::Mid, cut),
                    on(Place::Side, bell(16_000.0, -9.0)),
                ],
            ),
        ] {
            let mut eq = Eq::analog(rate);
            bands
                .iter()
                .enumerate()
                .for_each(|(n, band)| eq.set(n, band));
            eq.settle();
            for (part, given) in parts.into_iter().zip(match parts[0] {
                Place::Left => [(1.0, 0.0), (0.0, 1.0)],
                _ => [(1.0, 1.0), (1.0, -1.0)],
            }) {
                eq.reset();
                let came = answers(&mut eq, given, f64::from(rate), &hz);
                for (hz, sides) in hz.iter().zip(came) {
                    let (db, turn) = sides[if part == Place::Right { 1 } else { 0 }];
                    let mine = || {
                        bands
                            .iter()
                            .filter(|b| [Place::Stereo, part].contains(&b.place))
                    };
                    let want: f64 = mine().map(|b| analog_db(b, *hz)).sum();
                    let round: f64 = mine().map(|b| analog_turn(b, *hz)).sum();
                    assert!(
                        (db - want).abs() < 0.1,
                        "{part:?} at {hz}: {db:.2} for {want:.2}"
                    );
                    let off = apart(turn, round);
                    assert!(off < 1.5, "{part:?} at {hz}: {off:.2} degrees");
                    let (said, by) = eq.response(*hz as f32, part);
                    assert!(
                        (f64::from(said) - db).abs() < 0.02,
                        "{part:?} at {hz} says {said}"
                    );
                    assert!(
                        apart(f64::from(by), turn) < 0.2,
                        "{part:?} at {hz} says {by}"
                    );
                }
            }
        }
    }

    #[test]
    fn with_an_analog_phase_many_bands_together_turn_as_near_as_one() {
        // Eight of any kind thrown anywhere, on both sides alone and then on
        // any part. A band on a side and one on the middle, both near the
        // top, are put right as if the first came first.
        let rate = 44_100.0f32;
        let hz: Vec<f64> = (1..=20).map(|k| 990.0 * f64::from(k)).collect();
        for (places, most) in [(1, (1.5, 0.15)), (3, (1.5, 0.15)), (5, (25.0, 2.0))] {
            let mut dice = Dice(808);
            let mut all: Vec<(f64, f64)> = Vec::new();
            for _ in 0..40 {
                let mut eq = Eq::analog(rate);
                let shapes = [
                    Shape::Bell,
                    Shape::Bell,
                    Shape::HighShelf,
                    Shape::LowShelf,
                    Shape::Tilt,
                ];
                let parts = [
                    Place::Stereo,
                    Place::Mid,
                    Place::Side,
                    Place::Left,
                    Place::Right,
                ];
                let bands: Vec<EqBand> = (0..8)
                    .map(|_| EqBand {
                        place: parts[(dice.next() * places as f32) as usize % places],
                        ..band(
                            shapes[(dice.next() * 5.0) as usize % 5],
                            40.0 * 400f32.powf(dice.next()),
                            24.0 * dice.next() - 12.0,
                            0.4 * 20f32.powf(dice.next()),
                            12,
                        )
                    })
                    .collect();
                bands
                    .iter()
                    .enumerate()
                    .for_each(|(n, band)| eq.set(n, band));
                eq.settle();
                let came = answers(&mut eq, (1.0, 0.0), f64::from(rate), &hz);
                let mut worst = (0.0f64, 0.0f64);
                for (hz, sides) in hz.iter().zip(came) {
                    // The left alone, through every band in turn as its
                    // analog self.
                    let (mut l, mut r) = ((1.0, 0.0), (0.0, 0.0));
                    for band in &bands {
                        let size = 10f64.powf(analog_db(band, *hz) / 20.0);
                        let (sin, cos) = analog_turn(band, *hz).sin_cos();
                        let by = |x: (f64, f64)| {
                            let (re, im) = (size * cos, size * sin);
                            (x.0 * re - x.1 * im, x.0 * im + x.1 * re)
                        };
                        let half = |s: f64| (0.5 * (l.0 + s * r.0), 0.5 * (l.1 + s * r.1));
                        let (mid, side) = (half(1.0), half(-1.0));
                        let (mid, side) = match band.place {
                            Place::Mid => (by(mid), side),
                            Place::Side => (mid, by(side)),
                            _ => (mid, side),
                        };
                        match band.place {
                            Place::Stereo => (l, r) = (by(l), by(r)),
                            Place::Left => l = by(l),
                            Place::Right => r = by(r),
                            _ => {
                                l = (mid.0 + side.0, mid.1 + side.1);
                                r = (mid.0 - side.0, mid.1 - side.1);
                            }
                        }
                    }
                    let db = 20.0 * l.0.hypot(l.1).log10();
                    // Not where the two parts have all but taken the left
                    // away between them.
                    if db > -25.0 {
                        worst.0 = worst.0.max(apart(sides[0].1, l.1.atan2(l.0)));
                        worst.1 = worst.1.max((sides[0].0 - db).abs());
                    }
                }
                all.push(worst);
            }
            let of = |by: fn(&(f64, f64)) -> f64| {
                let mut one: Vec<f64> = all.iter().map(by).collect();
                one.sort_by(f64::total_cmp);
                (one[39], one[35], one[20])
            };
            let (turn, db) = (of(|x| x.0), of(|x| x.1));
            println!("EQ analog, eight bands on {places} parts: {turn:.2?} degrees, {db:.3?} dB");
            assert!(
                turn.0 < most.0 && db.0 < most.1,
                "{places}: {turn:.2?} {db:.3?}"
            );
        }
    }

    // Not a check: what an analog phase costs over filters alone, and the
    // longest block of 64 while bands move.
    // `DAP_MEASURE=1 cargo test --release -p kit-dsp what_an_analog -- --ignored --nocapture`
    #[test]
    #[ignore]
    fn what_an_analog_phase_costs() {
        if std::env::var_os("DAP_MEASURE").is_none() {
            return;
        }
        for rate in [48_000.0f32, 96_000.0] {
            for (says, make) in [
                ("filters", Eq::new as fn(f32) -> Eq),
                ("analog", Eq::analog),
            ] {
                for (count, moves, slope, places) in [
                    (1, false, 12, 1),
                    (24, false, 12, 1),
                    (24, false, 12, 3),
                    (1, true, 12, 1),
                    (24, true, 12, 1),
                    (4, true, 96, 1),
                ] {
                    let mut eq = make(rate);
                    let parts = [Place::Stereo, Place::Mid, Place::Side];
                    let one = |n: usize, by: f32| EqBand {
                        place: parts[n % places],
                        ..band(
                            if slope > 12 {
                                Shape::HighCut
                            } else {
                                Shape::Bell
                            },
                            500.0 * (n + 1) as f32 + by,
                            6.0,
                            1.0,
                            slope,
                        )
                    };
                    (0..count).for_each(|n| eq.set(n, &one(n, 0.0)));
                    eq.settle();
                    let mut dice = Dice(5);
                    let sound: Vec<f32> =
                        (0..rate as usize * 4).map(|_| dice.next() - 0.5).collect();
                    let (mut took, mut sum) = (Vec::new(), 0.0);
                    for (i, block) in sound.chunks(64).enumerate() {
                        let began = std::time::Instant::now();
                        if moves {
                            (0..count).for_each(|n| eq.set(n, &one(n, (i % 400) as f32)));
                        }
                        sum += block.iter().map(|x| eq.next(*x, -*x).0).sum::<f32>();
                        took.push(began.elapsed().as_secs_f64());
                    }
                    let all: f64 = took.iter().sum();
                    took.sort_by(f64::total_cmp);
                    let worst = took[took.len() * 999 / 1000];
                    println!(
                        "EQ {rate} {says}: {count} of {slope} dB, moved {moves}, {places} parts: {:.2}% of a core, a block of 64 {:.1}% of its time at most ({sum:.1})",
                        100.0 * all / 4.0,
                        100.0 * worst * f64::from(rate) / 64.0
                    );
                }
            }
        }
    }

    #[test]
    fn with_an_analog_phase_a_moved_band_arrives_where_one_put_there_is() {
        // On both sides and then on the middle alone, and back: the filter
        // after the bands goes from one to four and to one again.
        let rate = 48_000.0;
        let cut = |hz, place| EqBand {
            place,
            ..band(Shape::HighCut, hz, 0.0, EQ_Q_FLAT, 48)
        };
        let mut moved = Eq::analog(rate);
        moved.set(0, &cut(6000.0, Place::Stereo));
        moved.settle();
        for to in [
            cut(12_000.0, Place::Stereo),
            cut(12_000.0, Place::Mid),
            cut(9000.0, Place::Stereo),
        ] {
            moved.set(0, &to);
            (0..9600).for_each(|_| {
                moved.next(0.0, 0.0);
            });
            let mut put = Eq::analog(rate);
            put.set(0, &to);
            put.settle();
            (0..256).for_each(|_| {
                put.next(0.0, 0.0);
            });
            for i in 0..400 {
                let x = if i == 0 { 1.0 } else { 0.0 };
                let (a, b) = (moved.next(x, 0.3 * x), put.next(x, 0.3 * x));
                assert!(
                    (a.0 - b.0).abs() < 1e-5 && (a.1 - b.1).abs() < 1e-5,
                    "{to:?} at {i}: {a:?} {b:?}"
                );
            }
            (0..4800).for_each(|_| {
                moved.next(0.0, 0.0);
            });
        }
    }

    // How far, in degrees, a bell or a 12 dB shelf turns each pitch from
    // how its analog self does: the most up to 10 kHz, and up to 20 kHz.
    fn turns(band: &EqBand, rate: f32) -> [f64; 2] {
        let mut eq = Eq::new(rate);
        eq.set(0, band);
        for _ in 0..rate as usize / 10 {
            eq.next(0.0, 0.0);
        }
        let rings: Vec<f64> = (0..4096)
            .map(|i| f64::from(eq.next(if i == 0 { 1.0 } else { 0.0 }, 0.0).0))
            .collect();
        let root = 10f64.powf(f64::from(band.gain_db) / 40.0);
        let (q, flat) = (f64::from(band.q), root.sqrt() / f64::from(EQ_Q_FLAT));
        let (top, bottom) = match band.shape {
            Shape::Bell => ([1.0, root / q, 1.0], [1.0, 1.0 / (root * q), 1.0]),
            Shape::HighShelf => ([1.0, flat, root], [root, flat, 1.0]),
            _ => ([root, flat, 1.0], [1.0, flat, root]),
        };
        let mut most = [0.0f64; 2];
        for hz in (1..=10).map(|k| 2000.0 * f64::from(k)) {
            let turn = 2.0 * PI * hz / f64::from(rate);
            let (re, im) = rings
                .iter()
                .enumerate()
                .fold((0.0, 0.0), |(re, im), (n, x)| {
                    let at = turn * n as f64;
                    (re + x * at.cos(), im - x * at.sin())
                });
            let x = hz / f64::from(band.hz);
            let angle = |c: [f64; 3]| (c[1] * x).atan2(c[0] - c[2] * x * x);
            let off = im.atan2(re) - angle(top) + angle(bottom);
            // The short way round.
            let off = off.sin().atan2(off.cos()).to_degrees().abs();
            for (most, to) in most.iter_mut().zip([10_000.0, 20_000.0]) {
                *most = if hz <= to { most.max(off) } else { *most };
            }
        }
        most
    }

    #[test]
    fn a_band_turns_each_pitch_nearly_as_its_analog_self_does() {
        // With no latency and nothing told to match in it: the curve is
        // fitted by its level alone. The most any strays in degrees, up to
        // 10 kHz and up to 20, over 12 dB either way (`docs/eq.md`). At
        // twice the rate, where a render at Best has a 44.1 kHz song, it
        // is about a third of that.
        for (rate, ceilings) in [(44_100.0f32, [17.0, 39.0]), (88_200.0, [7.0, 14.0])] {
            let mut worst = [(0.0f64, String::new()), (0.0, String::new())];
            for hz in [300.0f32, 1000.0, 3000.0, 10_000.0, 16_000.0] {
                for gain in [-12.0f32, -6.0, 6.0, 12.0] {
                    let bells = [0.4f32, 0.71, 1.5, 4.0].map(|q| (Shape::Bell, q));
                    let shelves = [Shape::LowShelf, Shape::HighShelf].map(|s| (s, EQ_Q_FLAT));
                    for (shape, q) in bells.into_iter().chain(shelves) {
                        let off = turns(&band(shape, hz, gain, q, 12), rate);
                        for (worst, off) in worst.iter_mut().zip(off) {
                            if off > worst.0 {
                                *worst = (off, format!("{shape:?} {hz} {gain} {q}"));
                            }
                        }
                    }
                }
            }
            println!("EQ {rate} turns {worst:.1?}");
            for ((off, which), ceiling) in worst.iter().zip(ceilings) {
                assert!(*off < ceiling, "{rate}: {off:.1} degrees, {which}");
            }
        }
    }

    #[test]
    fn a_shelf_of_any_width_keeps_near_its_analog_self() {
        // The furthest any strays, in dB, by where it is put, over 18 dB
        // either way.
        let edges = [1000.0f32, 5000.0, 16_000.0];
        for (rate, ceilings) in [
            (44_100.0f32, [0.08, 0.34, 0.4]),
            (48_000.0, [0.08, 0.3, 0.32]),
            (96_000.0, [0.03, 0.09, 0.2]),
            (192_000.0, [0.02, 0.06, 0.16]),
        ] {
            let mut worst = [
                (0.0f64, String::new()),
                (0.0, String::new()),
                (0.0, String::new()),
            ];
            for hz in [
                20.0f32, 60.0, 190.0, 230.0, 1000.0, 3000.0, 5000.0, 8000.0, 12_000.0, 16_000.0,
            ] {
                let at = edges.iter().position(|e| hz <= *e).unwrap();
                for shape in [Shape::HighShelf, Shape::LowShelf] {
                    for gain in [-18.0f32, -6.0, 2.0, 9.0, 18.0] {
                        for q in [0.2f32, 0.35, 0.5, 0.62, 0.75, 1.0, 1.4, 2.0] {
                            let b = band(shape, hz, gain, q, EQ_SHAPED);
                            let off = strays(&b, rate);
                            if off > worst[at].0 {
                                worst[at] = (off, format!("{shape:?} {hz} {gain} {q}"));
                            }
                        }
                    }
                }
            }
            println!("EQ {rate} shaped shelf {worst:.2?}");
            for ((off, which), ceiling) in worst.iter().zip(ceilings) {
                assert!(*off < ceiling, "{which} at {rate}: {off} dB");
            }
        }
    }

    #[test]
    fn a_shelf_with_the_usual_width_is_the_usual_shelf_to_the_bit() {
        for shape in [Shape::HighShelf, Shape::LowShelf] {
            for hz in [15.0f32, 300.0, 9000.0] {
                let b = band(shape, hz, 5.0, 9.0, 12);
                assert_eq!(b.with(true, true, 0.71), b);
                let shaped = b.with(false, false, 1.2);
                assert_eq!((shaped.slope, shaped.q), (EQ_SHAPED, 1.2));
            }
        }
        // And what is nothing to a shape is let be.
        let cases = [
            (Shape::LowCut, 24, EQ_WALL),
            (Shape::Tilt, 6, EQ_STRAIGHT),
            (Shape::Bell, 12, 12),
            (Shape::HighShelf, 6, 6),
        ];
        for (shape, slope, want) in cases {
            let b = band(shape, 900.0, 3.0, 2.0, slope);
            assert_eq!(b.with(false, false, 0.71), b);
            let with = b.with(true, true, 1.5);
            assert_eq!((with.slope, with.q), (want, 2.0), "{shape:?}");
        }
    }

    #[test]
    fn a_straight_tilt_is_a_straight_line() {
        // From 20 Hz to 20 kHz, in dB off the line, for the gains people
        // use and for the most there is.
        for rate in [44_100.0f32, 48_000.0, 96_000.0, 192_000.0] {
            for (gain, ceiling) in [(3.0f32, 0.05), (-10.0, 0.15), (30.0, 0.45)] {
                let mut worst = (0.0f64, 0.0);
                for hz in [40.0f32, 1000.0, 9000.0] {
                    let mut eq = Eq::new(rate);
                    eq.set(0, &band(Shape::Tilt, hz, gain, 0.71, EQ_STRAIGHT));
                    for i in 0..400 {
                        let at = 20.0 * 1000f64.powf(i as f64 / 399.0);
                        let line = gain as f64 / 5.0 * (at / hz as f64).log2();
                        let off = eq.response(at as f32, Place::Left).0 as f64 - line;
                        if off.abs() > worst.0 {
                            worst = (off.abs(), at);
                        }
                    }
                }
                println!("EQ {rate} straight tilt {gain}: {worst:.3?}");
                assert!(worst.0 < ceiling, "{gain} at {rate}: {worst:?}");
            }
        }
    }

    fn flat(hz: f32, gain_db: f32, q: f32, slope: u32) -> EqBand {
        band(Shape::Bell, hz, gain_db, q, slope).flat(true)
    }

    #[test]
    fn a_notch_and_a_band_pass_can_have_steep_sides() {
        let one = |shape, q, slope| band(shape, 1000.0, 0.0, q, 12).flat_at(Some(slope));
        for q in [0.5f32, 1.0, 4.0] {
            // The two pitches one with no slope is 3 dB down at, and an
            // octave outside the upper.
            let half = 0.5 / q as f64;
            let edge = 1000.0 * (half + (1.0 + half * half).sqrt());
            for slope in [12u32, 18, 24, 36, 48] {
                let (notch, pass) = (one(Shape::Notch, q, slope), one(Shape::BandPass, q, slope));
                for hz in [edge, 1e6 / edge] {
                    for b in [&notch, &pass] {
                        assert!((analog_db(b, hz) + 3.01).abs() < 0.01, "{b:?} at {hz}");
                    }
                }
                // Where it is `v` of its half widths off. Far off a band pass
                // falls by its slope each time that doubles, and near its
                // pitch a notch rises by it.
                let at = |v: f64| {
                    let half = 0.5 * v / q as f64;
                    1000.0 * (half + (1.0 + half * half).sqrt())
                };
                let want = slope as f64 / 6.0 * 20.0 * 2f64.log10();
                for each in [
                    analog_db(&pass, at(8.0)) - analog_db(&pass, at(16.0)),
                    analog_db(&notch, at(0.125)) - analog_db(&notch, at(0.0625)),
                ] {
                    assert!((each - want).abs() < 0.01, "{slope}: {each}");
                }
                assert!(analog_db(&pass, 1000.0).abs() < 1e-9);
                assert!(analog_db(&notch, 1000.0) < -200.0);
            }
        }
        // Held to what there is, to the nearest six, and nothing to others.
        for (shape, asked, want) in [
            (Shape::Notch, 6, EQ_FLAT + 12),
            (Shape::Notch, 20, EQ_FLAT + 18),
            (Shape::BandPass, 21, EQ_FLAT + 24),
            (Shape::BandPass, 96, EQ_FLAT + 48),
            (Shape::AllPass, 24, 12),
            (Shape::HighShelf, 24, 12),
        ] {
            let b = one(shape, 1.0, asked);
            assert_eq!(b.slope, want, "{shape:?} {asked}");
            assert_eq!(b.held(48_000.0).slope, want, "{shape:?} {asked}");
        }
        let plain = band(Shape::Notch, 900.0, 0.0, 2.0, 12);
        assert_eq!(plain.flat_at(None), plain);
        // From a plugin's settings, as every other slope is.
        let mut settings = [0.0; 17];
        (settings[0], settings[1], settings[2], settings[5]) = (1.0, 5.0, 500.0, 18.0);
        let read = EqBand::read(|k| settings[k], 0, 0.0);
        assert_eq!(read.slope, 12);
        assert_eq!(read.flat_at(Some(eq_slope(18.0))).slope, EQ_FLAT + 24);
    }

    // The worst there is anywhere down to 40 dB under, by where the band is:
    // up to 1, 5, 10 and 16 kHz. A band pass is out only deep on its slope; a
    // notch only where a wide one's upper side is past what the rate can hold.
    #[test]
    fn steep_sides_keep_near_their_analog_self() {
        let edges = [1000.0f32, 5000.0, 10_000.0, 16_000.0];
        for (rate, notch, pass) in [
            (
                44_100.0f32,
                [0.01f64, 0.08, 1.6, 8.5],
                [1.0f64, 2.6, 2.6, 3.8],
            ),
            (48_000.0, [0.01, 0.05, 1.6, 6.0], [0.6, 1.6, 1.3, 1.3]),
            (96_000.0, [0.01, 0.01, 0.02, 0.35], [0.03, 0.06, 0.1, 0.3]),
        ] {
            for (shape, most) in [(Shape::Notch, notch), (Shape::BandPass, pass)] {
                let mut worst = [(0.0f64, 0.0f32, 0.0f32, 0u32); 4];
                for hz in [
                    20.0f32, 30.0, 100.0, 300.0, 1000.0, 3000.0, 5000.0, 7000.0, 10_000.0,
                    13_000.0, 16_000.0,
                ] {
                    let at = edges.iter().position(|e| hz <= *e).unwrap_or(3);
                    for q in [0.3f32, EQ_Q_FLAT, 2.0, 10.0] {
                        for slope in [12, 18, 24, 48] {
                            let b = band(shape, hz, 0.0, q, 12).flat_at(Some(slope));
                            let off = strays(&b, rate);
                            if off > worst[at].0 {
                                worst[at] = (off, hz, q, slope);
                            }
                        }
                    }
                }
                println!("EQ {rate} steep {shape:?} {worst:.2?}");
                for (got, most) in worst.iter().zip(most) {
                    assert!(got.0 < most, "{shape:?} at {rate}: {got:?}");
                }
            }
        }
    }

    #[test]
    fn every_bands_gain_can_be_scaled_at_once() {
        let of = |gain: f32, range: Option<f32>| EqBand {
            dynamic: range.map(|range_db| EqDynamic {
                range_db,
                ..EqDynamic::default()
            }),
            ..band(Shape::Bell, 1000.0, gain, 1.0, 12)
        };
        for (by, gain, range, want) in [
            (1.0f32, 6.0f32, Some(-9.0f32), (6.0f32, Some(-9.0f32))),
            (0.5, 6.0, Some(-9.0), (3.0, Some(-4.5))),
            (0.0, 6.0, None, (0.0, None)),
            (-1.0, 6.0, Some(-9.0), (-6.0, Some(9.0))),
            (2.0, 20.0, None, (30.0, None)),
        ] {
            assert_eq!(of(gain, range).scaled(by), of(want.0, want.1), "{by}");
        }
        // What has no gain is as it was, and the width goes by what it
        // comes to.
        let cut = band(Shape::LowCut, 80.0, 0.0, 1.0, 24);
        assert_eq!(cut.scaled(0.5), cut);
        assert_eq!(
            of(12.0, None).scaled(0.5).narrowing(true),
            of(6.0, None).narrowing(true)
        );
    }

    #[test]
    fn a_bell_can_narrow_with_its_gain() {
        // The figures are the page's as well (`eqNarrowed` in
        // kit/ui/test.js).
        for (gain, range, want) in [
            (0.0f32, None, 0.5f32),
            (3.0, None, 0.7381),
            (-6.0, None, 1.0),
            (12.0, None, 1.3973),
            (30.0, None, 2.2017),
            // One that follows the level goes by where it goes furthest.
            (0.0, Some(-12.0), 1.3973),
            (6.0, Some(-6.0), 1.0),
        ] {
            let set = EqBand {
                dynamic: range.map(|range_db| EqDynamic {
                    range_db,
                    ..EqDynamic::default()
                }),
                ..band(Shape::Bell, 1000.0, gain, 1.0, 12)
            };
            let got = set.narrowing(true);
            assert!((got.q - want).abs() < 0.0005, "{gain} {range:?}: {}", got.q);
            assert_eq!(EqBand { q: 1.0, ..got }, set);
            assert_eq!(set.narrowing(false), set);
        }
        // A flat one by as much.
        let flat = EqBand {
            dynamic: Some(EqDynamic {
                range_db: -30.0,
                ..EqDynamic::default()
            }),
            ..band(Shape::Bell, 1000.0, 6.0, 1.0, 12)
        };
        assert_eq!(flat.flat(true).narrowing(true).q, flat.narrowing(true).q);
        // Nothing to another shape, and no further than a width can go.
        let shelf = band(Shape::HighShelf, 1000.0, 12.0, 0.71, 12);
        assert_eq!(shelf.narrowing(true), shelf);
        let most = band(Shape::Bell, 1000.0, 30.0, EQ_Q.1, 12);
        assert_eq!(most.narrowing(true).q, EQ_Q.1);
    }

    fn steep(shape: Shape, hz: f32, gain: f32, slope: u32) -> EqBand {
        band(shape, hz, gain, EQ_Q_FLAT, 12).steep(Some(slope))
    }

    #[test]
    fn a_steep_shelf_is_half_way_at_its_pitch_and_level_sooner_either_side() {
        for shape in [Shape::HighShelf, Shape::LowShelf] {
            for gain in [12.0f32, -6.0, 30.0] {
                // From the side it lifts: how much of its gain is there an
                // octave and a half either way.
                let ends = |b: &EqBand| {
                    let (on, off) = match shape {
                        Shape::HighShelf => (2828.4, 353.55),
                        _ => (353.55, 2828.4),
                    };
                    [on, off].map(|hz| analog_db(b, hz) / gain as f64)
                };
                let mut was = ends(&band(shape, 1000.0, gain, EQ_Q_FLAT, 12));
                for slope in [18, 24, 48, 96] {
                    let b = steep(shape, 1000.0, gain, slope);
                    assert!((analog_db(&b, 1000.0) / gain as f64 - 0.5).abs() < 1e-6);
                    let is = ends(&b);
                    assert!(is[0] > was[0] && is[1] < was[1], "{b:?}: {is:?}");
                    was = is;
                }
                assert!(was[0] > 0.999 && was[1] < 0.001, "{was:?}");
            }
        }
        // As steep as it can be and no more, no width, a straight line
        // still one, and nothing to what is no shelf or no steeper than 12.
        let shaped = band(Shape::LowShelf, 90.0, 3.0, 2.0, 12).with(false, false, 1.4);
        assert_eq!(shaped.steep(Some(30)).slope, EQ_STEEP + 30);
        let cases = [
            (Shape::HighShelf, 12, Some(1000), EQ_STEEP + STEEPEST),
            (Shape::Tilt, 6, Some(18), EQ_STEEP + 18),
            (Shape::Tilt, EQ_STRAIGHT, Some(18), EQ_STRAIGHT),
            (Shape::HighShelf, 6, Some(12), 6),
            (Shape::HighShelf, 12, None, 12),
            (Shape::HighCut, 24, Some(48), 24),
            (Shape::Bell, 12, Some(48), 12),
        ];
        for (shape, slope, asked, want) in cases {
            let b = band(shape, 900.0, 3.0, 2.0, slope).steep(asked);
            assert_eq!(b.slope, want, "{shape:?} {asked:?}");
            assert_eq!(b.held(48_000.0).slope, want, "{shape:?} {asked:?}");
        }
    }

    #[test]
    fn a_steep_shelf_keeps_near_its_analog_self() {
        // The furthest any strays, in dB, by where it is put, at up to 12
        // dB either way and then at 30.
        let edges = [1000.0f32, 5000.0, 12_000.0, 18_000.0];
        for (rate, usual, most) in [
            (44_100.0f32, [0.05, 0.1, 0.2, 0.25], [0.05, 0.2, 0.5, 0.5]),
            (48_000.0, [0.05, 0.1, 0.2, 0.25], [0.05, 0.2, 0.3, 0.5]),
            (96_000.0, [0.05, 0.05, 0.1, 0.1], [0.05, 0.1, 0.2, 0.2]),
        ] {
            let mut worst = vec![(0.0f64, String::new()); 8];
            for hz in [
                20.0f32, 190.0, 1000.0, 3000.0, 5000.0, 9000.0, 12_000.0, 18_000.0,
            ] {
                let at = edges.iter().position(|e| hz <= *e).unwrap();
                for shape in [Shape::HighShelf, Shape::LowShelf, Shape::Tilt] {
                    for gain in [-12.0f32, 2.0, 30.0] {
                        for slope in [18, 24, 30, 48, 96] {
                            let off = strays(&steep(shape, hz, gain, slope), rate);
                            let k = at + if gain.abs() > 12.0 { 4 } else { 0 };
                            if off > worst[k].0 {
                                worst[k] = (off, format!("{shape:?} {hz} {gain} {slope}"));
                            }
                        }
                    }
                }
            }
            println!("EQ {rate} steep shelf {worst:.3?}");
            for ((off, which), ceiling) in worst.iter().zip(usual.iter().chain(&most)) {
                assert!(off < ceiling, "{which} at {rate}: {off} dB");
            }
        }
    }

    #[test]
    fn a_steep_shelf_cut_undoes_the_lift_and_follows_the_level() {
        for shape in [Shape::HighShelf, Shape::LowShelf, Shape::Tilt] {
            for hz in [30.0f32, 700.0, 6000.0, 17_000.0] {
                let (up, down) = (steep(shape, hz, 9.0, 30), steep(shape, hz, -9.0, 30));
                for at in [30.0f32, 500.0, 5000.0, 16_000.0] {
                    let both = eq_band_db(&up, 48_000.0, at) + eq_band_db(&down, 48_000.0, at);
                    assert!(both.abs() < 1e-3, "{shape:?} {hz}: {both} dB at {at}");
                }
            }
        }
        // It follows, and is still a filter thrown about as it does.
        let mut eq = Eq::new(48_000.0);
        let follows = EqBand {
            dynamic: Some(EqDynamic::default()),
            ..steep(Shape::HighShelf, 1000.0, 5.0, 24)
        };
        eq.set(0, &follows);
        let most = (0..96_000).fold(0.0f32, |most, i| {
            if i > 48_000 && i % 480 == 0 {
                let k = i / 480 % 4;
                let shape = [
                    Shape::HighShelf,
                    Shape::LowShelf,
                    Shape::Tilt,
                    Shape::LowShelf,
                ][k];
                let hz = [20.0, 300.0, 19_000.0, 45.0][k];
                let gain = [9.0, -20.0, 3.0, 15.0][k];
                eq.set(
                    0,
                    &EqBand {
                        dynamic: follows.dynamic,
                        ..steep(shape, hz, gain, [18, 96, 24, 48][k])
                    },
                );
            }
            if i == 48_000 {
                assert!(eq.moved_db(0) < -3.0, "{}", eq.moved_db(0));
            }
            let x = (i as f32 * 0.37).sin() * 0.5;
            most.max(eq.next(x, -x).0.abs())
        });
        assert!(most < 16.0, "{most}");
    }

    // Every slope there is no band for in sixes, by a few of each kind.
    const BETWEEN: [u32; 14] = [1, 3, 5, 7, 9, 10, 15, 20, 29, 41, 55, 79, 91, 95];

    #[test]
    fn a_slope_gentler_than_six_falls_by_so_much_an_octave() {
        for slope in 1..6 {
            let gentle = |shape, gain| band(shape, 1000.0, gain, 4.0, 12).gentle(Some(slope));
            // Three dB down at its pitch however sharp it is set, and far
            // past it so much more down for each octave.
            for (shape, way) in [(Shape::LowCut, 0.5f64), (Shape::HighCut, 2.0)] {
                let cut = gentle(shape, 0.0);
                let at = |octaves: i32| analog_db(&cut, 1000.0 * way.powi(octaves));
                assert!((at(0) + 3.01).abs() < 0.01, "{slope}: {}", at(0));
                let each = (at(29) - at(28)).abs();
                assert!((each - slope as f64).abs() < 0.05, "{slope}: {each}");
            }
            // Half its gain at its pitch, and at the most its slope.
            let shelf = gentle(Shape::HighShelf, 24.0);
            let at = |octaves: f64| analog_db(&shelf, 1000.0 * 2f64.powf(octaves));
            assert!((at(0.0) - 12.0).abs() < 0.01, "{slope}");
            let each = at(0.5) - at(-0.5);
            assert!(
                each < slope as f64 && each > 0.8 * slope as f64,
                "{slope}: {each}"
            );
        }
        // It is nothing to a bell, a wall or a straight line.
        let bell = band(Shape::Bell, 1000.0, 6.0, 1.0, 12);
        assert_eq!(bell.gentle(Some(3)), bell);
        let wall = band(Shape::LowCut, 1000.0, 0.0, 1.0, EQ_WALL);
        assert_eq!(wall.gentle(Some(3)), wall);
        let line = band(Shape::Tilt, 1000.0, 5.0, 1.0, EQ_STRAIGHT);
        assert_eq!(line.gentle(Some(3)), line);
        let cut = band(Shape::LowCut, 1000.0, 0.0, 1.0, 12);
        assert_eq!(cut.gentle(None), cut);
        assert_eq!(cut.gentle(Some(6)), cut);
    }

    #[test]
    fn a_slope_between_the_sixes_is_between_them() {
        let hz = [250.0f64, 700.0, 930.0, 1100.0, 1600.0, 4000.0];
        for slope in (7..96).filter(|s| s % 6 != 0) {
            let (low, high) = (slope / 6 * 6, slope / 6 * 6 + 6);
            let kinds: [&dyn Fn(u32) -> EqBand; 5] = [
                &|s| band(Shape::LowCut, 1000.0, 0.0, EQ_Q_FLAT, s),
                &|s| band(Shape::HighCut, 1000.0, 0.0, EQ_Q_FLAT, s),
                &|s| band(Shape::LowShelf, 1000.0, -9.0, EQ_Q_FLAT, 6).steep(Some(s)),
                &|s| band(Shape::Tilt, 1000.0, 15.0, EQ_Q_FLAT, 6).steep(Some(s)),
                &|s| flat(1000.0, 12.0, 0.9, s),
            ];
            for (n, kind) in kinds.iter().enumerate() {
                let held = kind(slope).held(48_000.0);
                assert_eq!(held.slope, kind(slope).slope);
                // Where six is no slope of a shelf's that is made `steep`,
                // and a flat bell has none under 12 or over 48.
                let ends = [low, high].map(|s| match (n, s) {
                    (2 | 3, 6 | 12) => EqBand {
                        slope: s,
                        ..kind(18)
                    },
                    _ => kind(s),
                });
                if n == 4 && !(12..=48).contains(&slope) {
                    continue;
                }
                for hz in hz {
                    let [one, two] = ends.map(|b| analog_db(&b, hz));
                    let is = analog_db(&held, hz);
                    assert!(
                        is > one.min(two) - 1e-6 && is < one.max(two) + 1e-6,
                        "{:?} {slope} at {hz}: {one:.3} {is:.3} {two:.3}",
                        held.shape
                    );
                }
            }
        }
        // It rings as one of the sixes does, and a shelf can be one with no
        // more said than its slope.
        let ring = |s| analog_db(&band(Shape::HighCut, 1000.0, 0.0, 2.8, s), 1000.0);
        assert!((ring(27) - ring(24)).abs() < 0.01, "{}", ring(27));
        let mut settings = [0.0; 17];
        (settings[0], settings[1], settings[2]) = (1.0, 1.0, 500.0);
        for (setting, want) in [(0.0, 6), (3.0, EQ_STEEP + 9), (6.0, 12), (40.0, 12)] {
            settings[5] = setting;
            assert_eq!(EqBand::read(|k| settings[k], 0, 0.0).slope, want);
        }
        settings[1] = 3.0;
        for (setting, want) in [(0.0, 6), (6.0, 12), (7.0, 13), (90.0, 96), (200.0, 96)] {
            settings[5] = setting;
            assert_eq!(EqBand::read(|k| settings[k], 0, 0.0).slope, want);
        }
    }

    #[test]
    fn a_slope_between_the_sixes_keeps_near_its_analog_self() {
        let edges = [1000.0f32, 5000.0, 12_000.0, 18_000.0];
        for (rate, most) in [
            (44_100.0f32, [0.2, 0.25, 0.4, 0.8]),
            (48_000.0, [0.2, 0.25, 0.4, 0.8]),
            (96_000.0, [0.2, 0.2, 0.2, 0.25]),
            (192_000.0, [0.2, 0.2, 0.2, 0.2]),
        ] {
            let mut failed = Vec::new();
            for kind in 0..6 {
                let mut worst = vec![(0.0f64, 0, 0.0f32, 0.0f32); 4];
                for hz in [20.0f32, 190.0, 1000.0, 3000.0, 5000.0, 12_000.0, 18_000.0] {
                    let at = edges.iter().position(|e| hz <= *e).unwrap();
                    for slope in BETWEEN {
                        for amount in [-12.0f32, 3.0, 12.0] {
                            let b = match kind {
                                // How much a cut rings.
                                0 | 1 => {
                                    let shape = [Shape::LowCut, Shape::HighCut][kind];
                                    let q = [0.5, EQ_Q_FLAT, 2.0]
                                        [usize::from(amount > 0.0) + usize::from(amount > 5.0)];
                                    band(shape, hz, 0.0, q, slope)
                                }
                                2..=4 => {
                                    let shape =
                                        [Shape::LowShelf, Shape::HighShelf, Shape::Tilt][kind - 2];
                                    steep(shape, hz, amount, slope)
                                }
                                _ if !(12..=48).contains(&slope) => continue,
                                _ => flat(hz, amount, 0.9, slope),
                            };
                            // Past 20 dB down the ear is no judge of it.
                            let mut eq = Eq::new(rate);
                            eq.set(0, &b);
                            let off = (0..300)
                                .map(|i| 10.0 * 2000f64.powf(i as f64 / 299.0))
                                .filter(|hz| analog_db(&b, *hz) > -20.0)
                                .map(|hz| {
                                    let is = eq.response(hz as f32, Place::Left).0;
                                    (f64::from(is) - analog_db(&b, hz)).abs()
                                })
                                .fold(0.0, f64::max);
                            if off > worst[at].0 || off.is_nan() {
                                worst[at] = (off, slope, hz, amount);
                            }
                        }
                    }
                }
                println!("EQ {rate} between, kind {kind}: {worst:.3?}");
                for (one, ceiling) in worst.iter().zip(most) {
                    if one.0.is_nan() || one.0 > ceiling {
                        failed.push((kind, *one));
                    }
                }
            }
            assert!(failed.is_empty(), "{rate}: {failed:.3?}");
        }
    }

    #[test]
    fn a_slope_between_the_sixes_is_a_filter_however_it_is_thrown_about() {
        for slope in BETWEEN {
            for hz in [30.0f32, 700.0, 6000.0, 17_000.0] {
                let (up, down) = (
                    steep(Shape::LowShelf, hz, 9.0, slope),
                    steep(Shape::LowShelf, hz, -9.0, slope),
                );
                for at in [30.0f32, 500.0, 5000.0, 16_000.0] {
                    let both = eq_band_db(&up, 48_000.0, at) + eq_band_db(&down, 48_000.0, at);
                    assert!(both.abs() < 1e-3, "{slope} {hz}: {both} dB at {at}");
                }
            }
        }
        // Turned through every slope there is, from one end to the other and
        // back, over a low note: never louder than it is.
        for shape in [Shape::LowCut, Shape::HighCut, Shape::LowShelf] {
            let mut eq = Eq::new(44_100.0);
            let mut most = 0.0f32;
            for i in 0..88_200usize {
                if i % 441 == 0 {
                    let k = (i / 441 % 190) as u32;
                    let slope = 1 + if k < 95 { k } else { 190 - k };
                    let hz = [20.0, 300.0, 17_000.0, 45.0][i / 11_025 % 4];
                    let b = match shape {
                        Shape::LowShelf => steep(shape, hz, -12.0, slope),
                        _ => band(shape, hz, 0.0, EQ_Q_FLAT, slope),
                    };
                    eq.set(0, &b);
                }
                let x = 0.5 * (i as f32 * 0.02).sin();
                most = most.max(eq.next(x, -x).0.abs());
            }
            assert!(most < 1.5, "{shape:?}: {most}");
        }
    }

    // How loud and how far round a tone of `hz` comes out of `eq`, its
    // lateness taken off.
    fn turned_by(eq: &mut Eq, hz: f64, rate: f64) -> (f64, f64) {
        let w = 2.0 * PI * hz / rate;
        let late = eq.latency() as f64;
        let settle = (0.9 * rate) as usize;
        let count = ((8000.0 * hz / rate).ceil() * rate / hz).round() as usize;
        eq.reset();
        let (mut re, mut im) = (0.0, 0.0);
        for k in 0..settle + count {
            let x = (w * k as f64).sin() as f32;
            let y = eq.next(x, x).0 as f64;
            if k >= settle {
                let (sin, cos) = (w * (k as f64 - late)).sin_cos();
                (re, im) = (re + y * sin, im + y * cos);
            }
        }
        let by = 2.0 / count as f64;
        ((re * by).hypot(im * by), im.atan2(re))
    }

    #[test]
    fn in_a_mixed_phase_low_bands_turn_as_a_circuit_and_high_ones_not_at_all() {
        const RATE: f64 = 48_000.0;
        let low = [
            band(Shape::Bell, 60.0, 9.0, 4.0, 12),
            band(Shape::LowCut, 40.0, 0.0, 0.71, 24),
            band(Shape::LowShelf, 120.0, -8.0, 0.71, 6),
            band(Shape::LowCut, 100.0, 0.0, 0.71, 12).gentle(Some(3)),
        ];
        let high = [
            band(Shape::Bell, 3000.0, 9.0, 2.0, 12),
            band(Shape::HighCut, 9000.0, 0.0, 0.71, 24),
            band(Shape::Bell, 500.0, -9.0, 1.0, 12),
        ];
        for (bands, turns) in [(&low[..], 1.0), (&high[..], 0.0)] {
            for b in bands {
                let mut eq = Eq::mixed(RATE as f32, 40, 500.0, 0);
                eq.set(0, b);
                eq.settle();
                assert_eq!(eq.latency(), 1920);
                for hz in [45.0, 60.0, 130.0, 700.0, 3100.0, 8000.0] {
                    let (much, round) = turned_by(&mut eq, hz, RATE);
                    let was = 10f64.powf(eq_analog_db(b, RATE as f32, hz as f32) as f64 / 20.0);
                    let off = 20.0 * (much / was).log10();
                    let shape = b.shape;
                    assert!(
                        off.abs() < 0.02,
                        "{shape:?} at {}, {hz} Hz: {off} dB out",
                        b.hz
                    );
                    let want = turns * analog_turn(b, hz);
                    let out = (round - want).sin().atan2((round - want).cos()).abs();
                    assert!(out < 0.002, "{shape:?} at {}, {hz} Hz: {out} round", b.hz);
                }
            }
        }
    }

    #[test]
    fn a_mixed_phase_has_low_bands_right_however_short_it_is() {
        // The furthest a bell of 12 dB and Q 4 is from its analog self, in
        // dB, linear from 1 kHz up, as `docs/eq.md` has it.
        for (ms, rows) in [
            (
                40,
                [
                    (30.0f32, 0.4),
                    (60.0, 0.03),
                    (125.0, 0.005),
                    (250.0, 0.005),
                    (500.0, 0.005),
                    (1000.0, 0.07),
                ],
            ),
            (
                85,
                [
                    (30.0, 0.4),
                    (60.0, 0.03),
                    (125.0, 0.005),
                    (250.0, 0.005),
                    (500.0, 0.005),
                    (1000.0, 0.07),
                ],
            ),
        ] {
            for (hz, limit) in rows {
                let b = band(Shape::Bell, hz, 12.0, 4.0, 12);
                let mut eq = Eq::mixed(48_000.0, ms, 1000.0, 0);
                eq.set(0, &b);
                eq.settle();
                let worst = (-60..=60)
                    .map(|k| hz * 2f32.powf(k as f32 / 30.0))
                    .map(|at| {
                        (eq.response(at, Place::Stereo).0 - eq_analog_db(&b, 48_000.0, at)).abs()
                    })
                    .fold(0.0f32, f32::max);
                assert!(worst < limit, "{ms} ms, {hz} Hz: {worst}");
            }
        }
    }

    #[test]
    fn in_a_mixed_phase_nothing_of_a_low_band_is_heard_before_its_sound() {
        // How loud what comes before a click is against the click, in dB.
        let early = |make: &dyn Fn() -> Eq, b: &EqBand| {
            let mut eq = make();
            eq.set(0, b);
            eq.settle();
            eq.reset();
            let late = eq.latency();
            let out: Vec<f64> = (0..late)
                .map(|k| eq.next(if k == 0 { 1.0 } else { 0.0 }, 0.0).0 as f64)
                .collect();
            let most = out[..late - 24].iter().fold(0.0f64, |m, y| m.max(y.abs()));
            20.0 * most.max(1e-12).log10()
        };
        let mixed = || Eq::mixed(48_000.0, 85, 500.0, 0);
        let linear = || Eq::linear(48_000.0, 85);
        for b in [
            band(Shape::LowCut, 60.0, 0.0, 0.71, 48),
            band(Shape::Bell, 100.0, 12.0, 4.0, 12),
            band(Shape::LowShelf, 200.0, 9.0, 0.71, 12),
        ] {
            let shape = b.shape;
            let (was, is) = (early(&linear, &b), early(&mixed, &b));
            assert!(was > -60.0, "{shape:?}: linear only {was}");
            assert!(is < -90.0, "{shape:?}: {is} before, {was} linear");
        }
    }

    #[test]
    fn a_mixed_phase_is_as_drawn_on_every_part_between_and_as_it_is_moved() {
        const RATE: f32 = 48_000.0;
        let on = |b: EqBand, place| EqBand { place, ..b };
        let mut eq = Eq::mixed(RATE, 85, 1000.0, 0);
        let bands = [
            on(band(Shape::Bell, 80.0, 8.0, 2.0, 12), Place::Mid),
            on(band(Shape::LowCut, 150.0, 0.0, 0.71, 24), Place::Side),
            on(band(Shape::Bell, 700.0, -9.0, 1.5, 12), Place::Left),
            on(band(Shape::HighShelf, 6000.0, 6.0, 0.71, 12), Place::Right),
            band(Shape::Bell, 3000.0, 5.0, 1.0, 12),
        ];
        bands.iter().enumerate().for_each(|(n, b)| eq.set(n, b));
        eq.settle();
        // A tone on one side and nothing on the other, against each band as
        // a number of its own that turns, in its order.
        let check = |eq: &mut Eq, from: f64| {
            let share = |b: &EqBand| {
                let under = (from / b.hz as f64).log2().clamp(0.0, 1.0);
                under * under * (3.0 - 2.0 * under)
            };
            for hz in [70.0, 200.0, 690.0, 2500.0, 9000.0] {
                let mut out = [(1.0, 0.0), (0.0, 0.0)];
                let by =
                    |a: (f64, f64), g: (f64, f64)| (a.0 * g.0 - a.1 * g.1, a.0 * g.1 + a.1 * g.0);
                for b in &bands {
                    let much = 10f64.powf(eq_analog_db(b, RATE, hz as f32) as f64 / 20.0);
                    let turn = share(b) * analog_turn(b, hz);
                    let g = (much * turn.cos(), much * turn.sin());
                    let [l, r] = out;
                    let half = |a: (f64, f64), b: (f64, f64), way: f64| {
                        (0.5 * (a.0 + way * b.0), 0.5 * (a.1 + way * b.1))
                    };
                    let (mid, side) = (half(l, r, 1.0), half(l, r, -1.0));
                    let back = |m: (f64, f64), s: (f64, f64)| {
                        [(m.0 + s.0, m.1 + s.1), (m.0 - s.0, m.1 - s.1)]
                    };
                    out = match b.place {
                        Place::Stereo => [by(l, g), by(r, g)],
                        Place::Left => [by(l, g), r],
                        Place::Right => [l, by(r, g)],
                        Place::Mid => back(by(mid, g), side),
                        Place::Side => back(mid, by(side, g)),
                    };
                }
                let w = 2.0 * PI * hz / RATE as f64;
                let late = eq.latency() as f64;
                let mut is = [(0.0, 0.0); 2];
                for k in 0..86_400 {
                    let (l, r) = eq.next((w * k as f64).sin() as f32, 0.0);
                    if k >= 38_400 {
                        let (sin, cos) = (w * (k as f64 - late)).sin_cos();
                        for (to, y) in is.iter_mut().zip([l as f64, r as f64]) {
                            *to = (to.0 + y * sin / 24_000.0, to.1 + y * cos / 24_000.0);
                        }
                    }
                }
                for (is, want) in is.iter().zip(out) {
                    let off = (is.0 - want.0).hypot(is.1 - want.1);
                    assert!(off < 0.01, "{hz} Hz from {from}: {off} out of {want:?}");
                }
            }
        };
        check(&mut eq, 1000.0);
        // Moved while it plays, it is as if it had been made there.
        eq.linear_from(250.0);
        (0..96_000).for_each(|_| {
            eq.next(0.0, 0.0);
        });
        check(&mut eq, 250.0);
    }

    // `DAP_MEASURE=1 cargo test --release -p kit-dsp what_finding -- --ignored --nocapture`
    #[test]
    #[ignore = "a measurement, not a check"]
    fn what_finding_a_threshold_costs() {
        if std::env::var("DAP_MEASURE").is_err() {
            return;
        }
        for rate in [48_000.0f32, 96_000.0] {
            let sound: Vec<f32> = (0..rate as usize)
                .map(|i| (i as f32 * 0.03).sin() * (i as f32 / 900.0).sin())
                .collect();
            for finds in [false, true] {
                let mut eq = Eq::new(rate);
                for n in 0..24 {
                    let hz = 40.0 * 1.3f32.powi(n as i32);
                    let dynamic = EqDynamic {
                        finds,
                        range_db: -6.0,
                        threshold_db: -30.0,
                        ..EqDynamic::default()
                    };
                    eq.set(
                        n,
                        &EqBand {
                            dynamic: Some(dynamic),
                            ..band(Shape::Bell, hz, 0.0, 1.5, 12)
                        },
                    );
                }
                let (mut mean, mut worst) = (f64::MAX, f64::MAX);
                for _ in 0..7 {
                    let (mut most, start) = (0.0f64, std::time::Instant::now());
                    for block in sound.chunks_exact(16) {
                        let one = std::time::Instant::now();
                        for x in block {
                            std::hint::black_box(eq.next(*x, *x));
                        }
                        most = most.max(one.elapsed().as_secs_f64());
                    }
                    mean = mean.min(100.0 * start.elapsed().as_secs_f64());
                    worst = worst.min(100.0 * most * rate as f64 / 16.0);
                }
                println!("{rate} Hz, finds {finds}: {mean:.2}% (worst {worst:.1}%)");
            }
        }
    }

    // `DAP_MEASURE=1 cargo test --release -p kit-dsp what_a_mixed -- --ignored --nocapture`
    #[test]
    #[ignore = "a measurement, not a check"]
    fn what_a_mixed_phase_costs() {
        if std::env::var("DAP_MEASURE").is_err() {
            return;
        }
        for rate in [48_000.0f32, 96_000.0] {
            for ms in [340, 680, 1500] {
                for (from, slots) in [(None, 0), (Some(500.0), 0), (None, 4)] {
                    // The same six times over, and of every block its best:
                    // the slowest of those is ours and not the machine's.
                    let cost = |moving: bool| {
                        let blocks = 3 * rate as usize / 16;
                        let mut best = vec![f64::MAX; blocks];
                        for _ in 0..6 {
                            let mut eq = match from {
                                None => Eq::linear_dynamic(rate, ms, slots),
                                Some(hz) => Eq::mixed(rate, ms, hz, slots),
                            };
                            let follows = |n: i32| (n as usize) < slots;
                            let bands: Vec<EqBand> = (0..8)
                                .map(|n| EqBand {
                                    dynamic: follows(n).then(EqDynamic::default),
                                    ..band(Shape::Bell, 60.0 * 2f32.powi(n), 4.0, 1.5, 12)
                                })
                                .collect();
                            bands.iter().enumerate().for_each(|(n, b)| eq.set(n, b));
                            eq.settle();
                            for (k, best) in best.iter_mut().enumerate() {
                                let one = std::time::Instant::now();
                                if moving && k % 64 == 0 {
                                    let gain_db = 4.0 + (k / 64 % 3) as f32;
                                    eq.set(
                                        0,
                                        &EqBand {
                                            gain_db,
                                            ..bands[0]
                                        },
                                    );
                                }
                                for n in 0..16 {
                                    std::hint::black_box(eq.next((n as f32 * 0.3).sin(), 0.1));
                                }
                                *best = best.min(one.elapsed().as_secs_f64());
                            }
                        }
                        let mean = 100.0 * best.iter().sum::<f64>() / 3.0;
                        let worst = best.iter().fold(0.0f64, |a, b| a.max(*b));
                        (mean, 100.0 * worst * rate as f64 / 16.0)
                    };
                    let (still, moved) = (cost(false), cost(true));
                    println!(
                        "{rate} Hz, {ms} ms, {from:?}, {slots} following: {:.2}% ({:.0}%), moved {:.2}% ({:.0}%)",
                        still.0, still.1, moved.0, moved.1
                    );
                }
            }
        }
    }

    #[test]
    fn in_a_mixed_phase_a_band_that_follows_is_linear_only_over_the_pitch() {
        let moving = |hz: f32| EqBand {
            dynamic: Some(EqDynamic {
                linear: true,
                threshold_db: -40.0,
                range_db: -9.0,
                ..EqDynamic::default()
            }),
            ..band(Shape::Bell, hz, 0.0, 1.0, 12)
        };
        for (hz, linear) in [(200.0, false), (2000.0, true)] {
            let b = moving(hz);
            let mut eq = Eq::mixed(48_000.0, 85, 1000.0, 1);
            eq.set(0, &b);
            eq.settle();
            assert_eq!(eq.linear.as_ref().is_some_and(|l| l.takes(0, &b)), linear);
            // It turns the sound down as far either way.
            let mut most = 0.0f64;
            for k in 0..96_000 {
                let x = (2.0 * PI * hz as f64 * k as f64 / 48_000.0).sin() as f32;
                let y = eq.next(x, x).0 as f64;
                if k > 72_000 {
                    most = most.max(y.abs());
                }
            }
            let db = 20.0 * most.log10();
            assert!((db + 9.0).abs() < 0.3, "{hz} Hz: {db}");
        }
    }

    #[test]
    fn a_gentle_slope_is_the_same_in_every_phase() {
        const RATE: f32 = 48_000.0;
        let gentle = |shape, gain, slope| band(shape, 800.0, gain, 0.71, 12).gentle(Some(slope));
        for (name, make) in [
            ("as filters", (|| Eq::new(RATE)) as fn() -> Eq),
            ("with an analog phase", || Eq::analog(RATE)),
            ("in linear phase", || Eq::linear(RATE, 170)),
        ] {
            for b in [
                gentle(Shape::LowCut, 0.0, 2),
                gentle(Shape::HighCut, 0.0, 5),
                gentle(Shape::LowShelf, 9.0, 3),
                gentle(Shape::Tilt, -12.0, 4),
            ] {
                let mut eq = make();
                eq.set(0, &b);
                eq.settle();
                eq.reset();
                for hz in [100.0f32, 800.0, 3000.0, 15_000.0] {
                    let (mut came, mut went) = (0.0f64, 0.0f64);
                    for k in 0..72_000 {
                        let x = (2.0 * PI * hz as f64 * k as f64 / RATE as f64).sin();
                        let y = eq.next(x as f32, x as f32).0 as f64;
                        if k >= 24_000 {
                            (came, went) = (came + x * x, went + y * y);
                        }
                    }
                    let is = 10.0 * (went / came).log10();
                    let was = eq_analog_db(&b, RATE, hz) as f64;
                    let shape = b.shape;
                    assert!(
                        (is - was).abs() < 0.15,
                        "{name}, {shape:?}, {hz} Hz: {is}, was {was}"
                    );
                }
            }
        }
    }

    #[test]
    fn a_band_of_many_filters_comes_in_and_goes_without_swelling() {
        // Each of its filters faded by itself, one of 7 dB an octave let a
        // low note through eighteen times too loud for a moment.
        let peak = |b: EqBand, comes: bool, tone: f32, phase: f32| {
            let mut eq = Eq::new(44_100.0);
            let off = EqBand { on: false, ..b };
            let (first, then) = if comes { (off, b) } else { (b, off) };
            eq.set(0, &first);
            eq.settle();
            let mut most = 0.0f32;
            for i in 0..5000usize {
                if i == 2000 {
                    eq.set(0, &then);
                }
                let at = 2.0 * std::f32::consts::PI * (tone * i as f32 / 44_100.0 + phase);
                let y = eq.next(at.sin(), at.sin()).0.abs();
                most = most.max(if i >= 2000 { y } else { 0.0 });
            }
            most
        };
        for slope in [1, 5, 7, 8, 13, 17, 19, 24, 31, 48, 65, 90, 96] {
            for hz in [20.0f32, 100.0, 2000.0] {
                let kinds = [
                    band(Shape::LowCut, hz, 0.0, EQ_Q_FLAT, slope),
                    band(Shape::HighCut, hz, 0.0, EQ_Q_FLAT, slope),
                    steep(Shape::LowShelf, hz, -12.0, slope),
                ];
                for (b, tone) in kinds.iter().flat_map(|b| [(b, 60.0), (b, 500.0)]) {
                    for (comes, phase) in [(true, 0.0), (true, 0.2), (false, 0.0), (false, 0.2)] {
                        let most = peak(*b, comes, tone, phase);
                        assert!(
                            most < 1.4,
                            "{:?} {slope} at {hz}, a tone at {tone}, comes {comes}: {most}",
                            b.shape
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn a_flat_bell_is_as_wide_as_a_bell_and_level_between() {
        for gain in [12.0f32, -6.0, 30.0] {
            for q in [0.4f32, 0.71, 3.0] {
                let round = band(Shape::Bell, 1000.0, gain, q, 12);
                let db = |b: &EqBand, hz: f64| analog_db(b, hz) / gain as f64;
                // Where a bell is at half its gain, and half way there
                // from its middle.
                let half = 0.5 / q as f64;
                let edge = 1000.0 * (half + (half * half + 1.0).sqrt());
                assert!((db(&round, edge) - 0.5).abs() < 1e-6);
                let within = 1000.0 * (edge / 1000.0).sqrt();
                let mut was = [
                    db(&round, within),
                    db(&round, 1000.0 * (edge / 1000.0).powi(3)),
                ];
                for slope in [12, 24, 36, 48] {
                    let b = flat(1000.0, gain, q, slope);
                    assert!((db(&b, 1000.0) - 1.0).abs() < 1e-6);
                    for at in [edge, 1e6 / edge] {
                        assert!((db(&b, at) - 0.5).abs() < 1e-6, "{gain} {q} {slope}");
                    }
                    let is = [db(&b, within), db(&b, 1000.0 * (edge / 1000.0).powi(3))];
                    assert!(
                        is[0] > was[0] && is[1] < was[1],
                        "{gain} {q} {slope}: {is:?}"
                    );
                    was = is;
                }
                assert!(was[0] > 0.98 && was[1] < 0.02, "{gain} {q}: {was:?}");
            }
        }
        // Its slope is held to what it can be, and what is no bell is let be.
        for (shape, slope, want) in [
            (Shape::Bell, 6, EQ_FLAT + 12),
            (Shape::Bell, 96, EQ_FLAT + 48),
            (Shape::HighCut, 24, 24),
        ] {
            assert_eq!(band(shape, 900.0, 3.0, 2.0, slope).flat(true).slope, want);
            assert_eq!(band(shape, 900.0, 3.0, 2.0, slope).flat(false).slope, slope);
        }
    }

    #[test]
    fn a_flat_bell_keeps_near_its_analog_self() {
        // The furthest any strays, in dB, by where it is put, 12 dB up and
        // then 30. A cut is what undoes a lift.
        let edges = [1000.0f32, 5000.0, 12_000.0, 18_000.0];
        for (rate, usual, most) in [
            (44_100.0f32, [0.1, 0.2, 0.3, 0.55], [0.15, 0.4, 1.1, 1.7]),
            (48_000.0, [0.05, 0.1, 0.2, 0.3], [0.1, 0.2, 0.5, 1.7]),
            (96_000.0, [0.05, 0.05, 0.05, 0.05], [0.1, 0.1, 0.1, 0.1]),
        ] {
            let mut worst = vec![(0.0f64, String::new()); 8];
            for hz in [20.0f32, 300.0, 1000.0, 3000.0, 5000.0, 12_000.0, 18_000.0] {
                let at = edges.iter().position(|e| hz <= *e).unwrap();
                for gain in [12.0f32, 30.0] {
                    for q in [0.1f32, 0.3, 0.71, 1.5, 4.0, 12.0] {
                        for slope in [12, 18, 48] {
                            let off = strays(&flat(hz, gain, q, slope), rate);
                            let k = at + if gain.abs() > 12.0 { 4 } else { 0 };
                            if off > worst[k].0 {
                                worst[k] = (off, format!("{hz} {gain} {q} {slope}"));
                            }
                        }
                    }
                }
            }
            println!("EQ {rate} flat bell {worst:.2?}");
            for ((off, which), ceiling) in worst.iter().zip(usual.iter().chain(&most)) {
                assert!(off < ceiling, "{which} at {rate}: {off} dB");
            }
        }
    }

    #[test]
    fn a_flat_bell_cut_undoes_the_lift_and_follows_the_level() {
        for hz in [30.0f32, 700.0, 6000.0, 17_000.0] {
            let (up, down) = (flat(hz, 9.0, 0.9, 30), flat(hz, -9.0, 0.9, 30));
            for at in [30.0f32, 500.0, 5000.0, 16_000.0] {
                let both = eq_band_db(&up, 48_000.0, at) + eq_band_db(&down, 48_000.0, at);
                assert!(both.abs() < 1e-3, "{hz}: {both} dB at {at}");
            }
        }
        // It follows, and is still a filter thrown about as it does.
        let mut eq = Eq::new(48_000.0);
        let follows = EqBand {
            dynamic: Some(EqDynamic::default()),
            ..flat(1000.0, 5.0, 0.71, 24)
        };
        eq.set(0, &follows);
        let most = (0..96_000).fold(0.0f32, |most, i| {
            if i > 48_000 && i % 480 == 0 {
                let k = i / 480 % 4;
                let slope = [12, 48, 18, 36][k];
                let hz = [20.0, 300.0, 19_000.0, 45.0][k];
                let q = [0.1, 40.0, 2.0, 0.7][k];
                eq.set(
                    0,
                    &EqBand {
                        dynamic: follows.dynamic,
                        ..flat(hz, [9.0, -20.0, 3.0, 15.0][k], q, slope)
                    },
                );
            }
            if i == 48_000 {
                assert!(eq.moved_db(0) < -3.0, "{}", eq.moved_db(0));
            }
            let x = (i as f32 * 0.37).sin() * 0.5;
            most.max(eq.next(x, -x).0.abs())
        });
        assert!(most < 16.0, "{most}");
    }

    #[test]
    fn a_straight_tilt_follows_the_level_and_is_a_filter_thrown_about() {
        let mut eq = Eq::new(48_000.0);
        let follows = EqBand {
            dynamic: Some(EqDynamic::default()),
            ..band(Shape::Tilt, 1000.0, 5.0, 0.71, EQ_STRAIGHT)
        };
        eq.set(0, &follows);
        let most = (0..96_000).fold(0.0f32, |most, i| {
            if i > 48_000 && i % 480 == 0 {
                let k = i / 480 % 4;
                eq.set(
                    0,
                    &EqBand {
                        hz: [20.0, 300.0, 19_000.0, 45.0][k],
                        gain_db: [9.0, -20.0, 3.0, 15.0][k],
                        ..follows
                    },
                );
            }
            if i == 48_000 {
                assert!(eq.moved_db(0) < -3.0, "{}", eq.moved_db(0));
            }
            let x = (i as f32 * 0.37).sin() * 0.5;
            most.max(eq.next(x, -x).0.abs())
        });
        assert!(most < 16.0, "{most}");
    }

    #[test]
    fn many_bands_together_are_as_near_as_one() {
        // The top is put right for all the bands on a part at once,
        // by one section. Eight bells, shelves and tilts thrown
        // anywhere at 44.1 kHz, forty times: together they are within
        // 0.15 dB of their analog selves added up at every pitch to
        // 20 kHz, and nine times in ten within a tenth.
        let mut dice = Dice(404);
        let shapes = [
            Shape::Bell,
            Shape::Bell,
            Shape::Bell,
            Shape::HighShelf,
            Shape::LowShelf,
            Shape::Tilt,
        ];
        let mut all = Vec::new();
        for _ in 0..40 {
            let mut eq = Eq::new(44_100.0);
            let bands: Vec<EqBand> = (0..8)
                .map(|_| EqBand {
                    on: true,
                    shape: shapes[(dice.next() * 6.0) as usize % 6],
                    hz: 40.0 * 400f32.powf(dice.next()),
                    gain_db: 24.0 * dice.next() - 12.0,
                    q: 0.4 * 20f32.powf(dice.next()),
                    slope: 12,
                    place: Place::Stereo,
                    dynamic: None,
                    beside: None,
                })
                .collect();
            bands.iter().enumerate().for_each(|(i, b)| eq.set(i, b));
            let off = (0..300)
                .map(|i| 20.0 * 1000f64.powf(i as f64 / 299.0))
                .map(|hz| {
                    let asked: f64 = bands.iter().map(|b| analog_db(b, hz)).sum();
                    (eq.response(hz as f32, Place::Left).0 as f64 - asked).abs()
                })
                .fold(0.0, f64::max);
            all.push(off);
        }
        all.sort_by(f64::total_cmp);
        println!(
            "EQ eight bands: worst {:.2} dB, nine in ten {:.2}",
            all[39], all[35]
        );
        assert!(all[39] < 0.15 && all[35] < 0.1, "{all:.2?}");
    }

    #[test]
    fn a_high_cut_put_high_is_near_its_analog_self_round_its_corner() {
        // The cut people put at the top to take the air off. In its
        // first 20 dB, at 44.1 kHz, put anywhere from 8 to 18 kHz: a
        // quarter of a dB at 24 dB an octave, 0.3 at 48, and half a
        // dB at 96, where it was 1.45 before it had a section more
        // to put its corner right.
        for (slope, ceiling) in [(24u32, 0.25), (48, 0.3), (96, 0.55)] {
            let mut worst = 0.0f64;
            for hz in [8000.0f32, 10_000.0, 12_000.0, 14_000.0, 16_000.0, 18_000.0] {
                let b = band(Shape::HighCut, hz, 0.0, EQ_Q_FLAT, slope);
                let mut eq = Eq::new(44_100.0);
                eq.set(0, &b);
                for i in 0..400 {
                    let at = 1000.0 * 20f64.powf(i as f64 / 399.0);
                    let asked = analog_db(&b, at);
                    if asked > -20.0 {
                        let got = eq.response(at as f32, Place::Left).0 as f64;
                        worst = worst.max((got - asked).abs());
                    }
                }
            }
            println!("EQ high cut {slope} dB put high: {worst:.2} dB in its first 20");
            assert!(worst < ceiling, "{slope} dB an octave: {worst}");
        }
    }

    #[test]
    fn a_cut_is_exactly_what_undoes_the_lift() {
        for shape in [Shape::Bell, Shape::HighShelf, Shape::LowShelf] {
            for slope in [6, 12] {
                for hz in [200.0f32, 3000.0, 14_000.0] {
                    let up = band(shape, hz, 9.0, 1.4, slope);
                    let down = EqBand {
                        gain_db: -9.0,
                        ..up
                    };
                    for at in [50.0f32, 500.0, 2000.0, 8000.0, 19_000.0] {
                        let both = eq_band_db(&up, 48_000.0, at) + eq_band_db(&down, 48_000.0, at);
                        assert!(
                            both.abs() < 1e-4,
                            "{shape:?} {slope} {hz}: {both} dB at {at}"
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn a_cut_falls_as_steeply_as_it_is_asked() {
        // An octave past its corner a cut of N dB an octave is N dB
        // down, give or take what the corner rounds off, and at its
        // corner it is 3 dB down whatever the slope.
        for slope in (6..=96).step_by(6) {
            for (shape, octave) in [(Shape::LowCut, 250.0), (Shape::HighCut, 4000.0)] {
                let b = band(shape, 1000.0, 0.0, EQ_Q_FLAT, slope);
                let corner = eq_band_db(&b, 48_000.0, 1000.0);
                let past = eq_band_db(&b, 48_000.0, octave) as f64;
                assert!((corner + 3.01).abs() < 0.05, "{shape:?} {slope}: {corner}");
                let want = -2.0 * slope as f64;
                assert!(
                    (past - want).abs() < 1.5,
                    "{shape:?} {slope}: {past} dB two octaves past, for {want}"
                );
            }
        }
    }

    #[test]
    fn a_wall_leaves_what_is_short_of_it_and_takes_all_that_is_past_it() {
        for rate in [44_100.0f32, 48_000.0, 96_000.0, 192_000.0] {
            for corner in [40.0f32, 250.0, 2000.0, 9000.0] {
                for (shape, way) in [(Shape::LowCut, -1.0f32), (Shape::HighCut, 1.0)] {
                    let b = band(shape, corner, 0.0, EQ_Q_FLAT, EQ_WALL);
                    // `x` semitones past the corner, or short of it.
                    let at = |x: f32| eq_band_db(&b, rate, corner * 2f32.powf(way * x / 12.0));
                    let said = format!("{shape:?} {corner} at {rate}");
                    assert!((at(0.0) + 3.01).abs() < 0.05, "{said}: {}", at(0.0));
                    for past in [2.7, 3.5, 5.0, 9.0, 12.0] {
                        assert!(at(past) < -95.9, "{said}, {past} past: {}", at(past));
                    }
                    for short in [0.8, 1.0, 2.0, 5.0, 12.0, 36.0] {
                        assert!(at(-short).abs() < 0.02, "{said}, {short}: {}", at(-short));
                    }
                }
            }
        }
    }

    #[test]
    fn a_wall_is_heard_as_it_is_drawn_and_stays_a_filter_thrown_about() {
        // A note a fourth under a wall at 400 Hz, by what comes out.
        let mut eq = Eq::new(48_000.0);
        eq.set(0, &band(Shape::LowCut, 400.0, 0.0, 0.71, EQ_WALL));
        let out: Vec<f32> = tone(48_000.0, 300.0, 0.5, 96_000)
            .iter()
            .map(|x| eq.next(*x, *x).0)
            .collect();
        let down = 20.0 * (level_at(&out[48_000..], 48_000.0, 300.0) / 0.5).log10();
        assert!(down < -95.0, "{down}");
        // Swept end to end every ten milliseconds it never runs off.
        let most = (0..192_000).fold(0.0f32, |most, i| {
            if i % 480 == 0 {
                let hz = [20.0, 300.0, 19_000.0, 45.0, 6000.0][i / 480 % 5];
                eq.set(0, &band(Shape::HighCut, hz, 0.0, 0.71, EQ_WALL));
            }
            let x = (i as f32 * 0.37).sin() * 0.5;
            most.max(eq.next(x, -x).0.abs())
        });
        assert!(most < 4.0, "{most}");
    }

    #[test]
    fn the_curve_drawn_is_the_sound() {
        // Tones through a busy equaliser come out as loud as the
        // curve says, to a hundredth of a dB.
        let rate = 48_000.0;
        let mut eq = Eq::new(rate as f32);
        eq.set(0, &band(Shape::LowCut, 60.0, 0.0, 1.0, 24));
        eq.set(1, &band(Shape::Bell, 250.0, -6.0, 2.0, 12));
        eq.set(2, &band(Shape::Bell, 3000.0, 9.0, 0.8, 12));
        eq.set(3, &band(Shape::HighShelf, 9000.0, 5.0, 0.7, 12));
        eq.set(4, &band(Shape::Notch, 6000.0, 0.0, 8.0, 12));
        eq.set(5, &band(Shape::Tilt, 1000.0, 3.0, 0.7, 6));
        eq.set(6, &band(Shape::HighCut, 17_000.0, 0.0, 0.7, 48));
        eq.settle();
        for hz in [
            40.0, 100.0, 250.0, 1000.0, 3000.0, 5500.0, 9000.0, 15_000.0, 18_000.0,
        ] {
            let mut eq = eq.clone();
            let input = tone(rate, hz, 0.25, 96_000);
            let out: Vec<f32> = input.iter().map(|x| eq.next(*x, *x).0).collect();
            let heard = 20.0 * (level_at(&out[48_000..], rate, hz) / 0.25).log10();
            let drawn = eq.response(hz as f32, Place::Left).0 as f64;
            assert!(
                (heard - drawn).abs() < 0.01,
                "{hz} Hz: heard {heard} dB, drawn {drawn}"
            );
        }
    }

    #[test]
    fn a_low_bell_at_a_high_rate_is_exact() {
        // 20 Hz, 12 dB up, Q 4, at 192 kHz: where filters kept in
        // single numbers go wrong. Three tones go through; what
        // comes out, less what the curve says should, is 140 dB
        // under the tones.
        let rate = 192_000.0;
        let mut eq = Eq::new(rate as f32);
        eq.set(0, &band(Shape::Bell, 20.0, 12.0, 4.0, 12));
        eq.settle();
        let n = 6 * 192_000;
        let tones = [20.0, 31.0, 1000.0];
        let mut wrong = 0.0f64;
        let mut out = vec![0.0f64; n];
        // In doubles end to end, as the bands themselves are: a
        // sample going out in singles can hold no more than 150 dB.
        let lane = &mut eq.lanes[0];
        for (i, y) in out.iter_mut().enumerate() {
            let x: f64 = tones
                .iter()
                .map(|hz| 0.1 * (TAU * hz * i as f64 / rate).sin())
                .sum();
            *y = lane.next(x, x).0;
        }
        for (i, y) in out.iter().enumerate().skip(4 * 192_000) {
            let should: f64 = tones
                .iter()
                .map(|hz| {
                    let (size, by) = section_at(&lane.sections[0].to, TAU * hz / rate);
                    0.1 * size * (TAU * hz * i as f64 / rate + by).sin()
                })
                .sum();
            wrong = wrong.max((y - should).abs());
        }
        let under = 20.0 * (wrong / 0.1).log10();
        assert!(under < -140.0, "{under} dB");
    }

    #[test]
    fn a_band_on_one_part_leaves_the_other_alone() {
        let mut dice = Dice(9);
        let input: Vec<(f32, f32)> = (0..4000)
            .map(|_| (dice.next() - 0.5, dice.next() - 0.5))
            .collect();
        let b = band(Shape::Bell, 2000.0, 12.0, 1.0, 12);
        let through = |place: Place| {
            let mut eq = Eq::new(48_000.0);
            eq.set(0, &EqBand { place, ..b });
            eq.settle();
            input
                .iter()
                .map(|(l, r)| eq.next(*l, *r))
                .collect::<Vec<_>>()
        };
        let left = through(Place::Left);
        let right = through(Place::Right);
        let mid = through(Place::Mid);
        let side = through(Place::Side);
        for (i, (l, r)) in input.iter().enumerate() {
            assert_eq!(left[i].1, *r);
            assert_eq!(right[i].0, *l);
            // The sides of a band on the middle are the sides that
            // came in, and the other way about.
            let (m, s) = (0.5 * (l + r), 0.5 * (l - r));
            assert!((0.5 * (mid[i].0 - mid[i].1) - s).abs() < 1e-6);
            assert!((0.5 * (side[i].0 + side[i].1) - m).abs() < 1e-6);
        }
        assert!(
            left.iter()
                .zip(&input)
                .any(|(a, b)| (a.0 - b.0).abs() > 0.01)
        );
        assert!(
            mid.iter()
                .zip(&input)
                .any(|(a, b)| (a.0 - b.0).abs() > 0.01)
        );
        assert!(
            side.iter()
                .zip(&input)
                .any(|(a, b)| (a.0 - b.0).abs() > 0.01)
        );
    }

    // How loud the top of `x` is (over 8 kHz or so), in dB against
    // full scale, at its loudest moment: where a click shows.
    fn click_db(x: &[f32]) -> f64 {
        let (mut a, mut b) = (0.0f64, 0.0f64);
        let mut worst = 0.0f64;
        // Not the first samples, where the note itself starts.
        for pair in x[100..].windows(3) {
            // Twice differenced, twice smoothed.
            let d = pair[2] as f64 - 2.0 * pair[1] as f64 + pair[0] as f64;
            a += 0.5 * (d - a);
            b += 0.5 * (a - b);
            worst = worst.max(b.abs());
        }
        20.0 * worst.max(1e-12).log10()
    }

    #[test]
    fn a_band_thrown_about_while_a_low_note_sounds_never_clicks() {
        // A 60 Hz note has nothing near the top. Every 50 ms every
        // setting of four bands is thrown somewhere else: pitch,
        // gain, width, kind, slope, side, on and off, and whether
        // it follows the level. A click would
        // put a spike at the top. What is there is 45 dB down or
        // more, and it is the note itself changing level by tens of
        // dB in a few ms, four bands at once, which is what was
        // asked for; one band thrown alone leaves it 56 dB down or
        // more. The same throws with nothing eased put the top at
        // full scale.
        let rate = 48_000.0;
        let input = tone(rate, 60.0, 0.5, 20 * 48_000);
        let shapes = [
            Shape::Bell,
            Shape::LowShelf,
            Shape::HighShelf,
            Shape::LowCut,
            Shape::HighCut,
            Shape::Notch,
            Shape::Tilt,
            Shape::AllPass,
        ];
        let places = [
            Place::Stereo,
            Place::Left,
            Place::Mid,
            Place::Side,
            Place::Right,
        ];
        let run = |make: fn(f32) -> Eq, eased: bool| {
            let mut eq = make(rate as f32);
            let mut dice = Dice(77);
            let mut out = Vec::with_capacity(input.len());
            for (i, x) in input.iter().enumerate() {
                if i % 2400 == 0 {
                    for index in 0..4 {
                        let shape = shapes[(dice.next() * 8.0) as usize % 8];
                        eq.set(
                            index,
                            &EqBand {
                                on: dice.next() > 0.15,
                                shape,
                                // Cuts and notches kept off the note
                                // itself, whose own level would
                                // otherwise be the thing thrown.
                                hz: 20.0 * 1000f32.powf(dice.next()),
                                gain_db: 48.0 * dice.next() - 24.0,
                                q: 0.3 * 60f32.powf(dice.next()),
                                slope: 6 * (1 + (dice.next() * 16.0) as u32),
                                place: places[(dice.next() * 5.0) as usize % 5],
                                // Three in ten of them dynamic,
                                // and working on the note.
                                dynamic: (dice.next() > 0.7).then_some(EqDynamic {
                                    threshold_db: -40.0,
                                    range_db: 12.0 * dice.next() - 6.0,
                                    ..EqDynamic::default()
                                }),
                                beside: None,
                            },
                        );
                    }
                    if !eased {
                        eq.settle();
                    }
                }
                let (l, r) = eq.next(*x, *x);
                assert!(
                    l.is_finite() && r.is_finite() && l.abs() < 100.0,
                    "{i}: {l}"
                );
                out.push(l);
            }
            click_db(&out)
        };
        let (eased, thrown) = (run(Eq::new, true), run(Eq::new, false));
        println!("EQ clicks: eased {eased:.1} dB, thrown {thrown:.1} dB");
        assert!(eased < -45.0, "eased: {eased} dB at the top");
        assert!(thrown > eased + 45.0, "thrown {thrown} dB, eased {eased}");
        // And with an analog phase, whose filter after them follows.
        let eased = run(Eq::analog, true);
        println!("EQ clicks, analog: eased {eased:.1} dB");
        assert!(eased < -45.0, "analog, eased: {eased} dB at the top");
    }

    // A bell at `hz` with no gain of its own that follows the level.
    fn follower(hz: f32, q: f32, set: EqDynamic) -> EqBand {
        EqBand {
            dynamic: Some(set),
            ..band(Shape::Bell, hz, 0.0, q, 12)
        }
    }

    // How much louder a tone of `hz` at `db` comes out of `eq` than
    // it went in, in dB, once things have settled; and how far the
    // first band's gain has then moved.
    fn settled(eq: &mut Eq, rate: f64, hz: f64, db: f64) -> (f64, f64) {
        let size = 10f64.powf(db / 20.0);
        let input = tone(rate, hz, size, 96_000);
        let out: Vec<f32> = input.iter().map(|x| eq.next(*x, *x).0).collect();
        (
            20.0 * (level_at(&out[72_000..], rate, hz) / size).log10(),
            eq.moved_db(0) as f64,
        )
    }

    #[test]
    fn a_band_says_how_loud_what_it_hears_is_as_its_threshold_has_it() {
        // Half way through its reach the gain is half way: so a band
        // whose threshold is put under what it said by half the reach
        // has to move by half its range.
        for relative in [false, true] {
            for long in [false, true] {
                let make = |threshold_db: f32| {
                    let mut eq = match long {
                        true => Eq::linear_dynamic(48_000.0, 40, 1),
                        false => Eq::new(48_000.0),
                    };
                    let set = EqDynamic {
                        threshold_db,
                        range_db: -12.0,
                        reach_db: 10.0,
                        relative,
                        ..EqDynamic::default()
                    };
                    eq.set(0, &follower(1000.0, 2.0, set));
                    eq.settle();
                    eq
                };
                let mut eq = make(-30.0);
                assert_eq!(eq.heard_db(0), None, "before there is any sound");
                assert_eq!(eq.heard_db(1), None, "no band");
                settled(&mut eq, 48_000.0, 1000.0, -25.0);
                let said = eq.heard_db(0).unwrap();
                let want = if relative { 0.0 } else { -25.0 };
                assert!((said - want).abs() < 0.3, "{relative} {long}: {said}");
                let mut moved = make(said - 5.0);
                let (_, by) = settled(&mut moved, 48_000.0, 1000.0, -25.0);
                assert!((by + 6.0).abs() < 0.3, "{relative} {long}: {by}");
                // And silence is nothing, not as loud as everything.
                for _ in 0..96_000 {
                    eq.next(0.0, 0.0);
                }
                assert_eq!(eq.heard_db(0), None, "{relative} {long}");
            }
        }
    }

    #[test]
    fn a_dynamic_band_moves_only_for_what_is_past_its_threshold() {
        // Set to turn down 12 dB over the 10 dB above -30. A tone
        // 20 dB under the threshold is left alone; one half way up
        // the 10 dB is half way down; one well over is all 12 down.
        let set = EqDynamic {
            threshold_db: -30.0,
            range_db: -12.0,
            reach_db: 10.0,
            attack_ms: 5.0,
            release_ms: 50.0,
            ..EqDynamic::default()
        };
        for (db, want) in [(-50.0, 0.0), (-25.0, -6.0), (-10.0, -12.0)] {
            let mut eq = Eq::new(48_000.0);
            eq.set(0, &follower(1000.0, 2.0, set));
            eq.settle();
            let (change, moved) = settled(&mut eq, 48_000.0, 1000.0, db);
            assert!(
                (change - want).abs() < 0.3,
                "{db} dB in: {change} dB, for {want}"
            );
            assert!((moved - want).abs() < 0.3, "{db} dB in: moved {moved}");
        }
    }

    #[test]
    fn a_dynamic_band_hears_only_its_own_part_of_the_sound() {
        let set = EqDynamic {
            threshold_db: -40.0,
            range_db: -12.0,
            ..EqDynamic::default()
        };
        // A bell at 3 kHz is moved by a loud tone at 3 kHz and not
        // by one at 100 Hz, however loud.
        for (hz, moves) in [(3000.0, true), (100.0, false)] {
            let mut eq = Eq::new(48_000.0);
            eq.set(0, &follower(3000.0, 2.0, set));
            eq.settle();
            let moved = settled(&mut eq, 48_000.0, hz, -3.0).1;
            assert_eq!(moved < -11.0, moves, "{hz} Hz: {moved}");
            assert!(moves || moved > -0.5, "{hz} Hz: {moved}");
        }
        // A high shelf at 4 kHz hears what is over it, a low shelf
        // what is under.
        for (shape, hz, moves) in [
            (Shape::HighShelf, 12_000.0, true),
            (Shape::HighShelf, 300.0, false),
            (Shape::LowShelf, 300.0, true),
            (Shape::LowShelf, 12_000.0, false),
        ] {
            let mut eq = Eq::new(48_000.0);
            eq.set(
                0,
                &EqBand {
                    dynamic: Some(set),
                    ..band(shape, 4000.0, 0.0, 0.7, 12)
                },
            );
            eq.settle();
            let moved = settled(&mut eq, 48_000.0, hz, -3.0).1;
            assert_eq!(moved < -11.0, moves, "{shape:?} {hz} Hz: {moved}");
        }
        // Told to listen elsewhere, it does.
        let mut eq = Eq::new(48_000.0);
        eq.set(
            0,
            &follower(
                3000.0,
                2.0,
                EqDynamic {
                    listen_hz: Some(100.0),
                    ..set
                },
            ),
        );
        eq.settle();
        assert!(settled(&mut eq, 48_000.0, 100.0, -3.0).1 < -11.0);
    }

    #[test]
    fn a_band_listens_as_narrowly_as_it_is_told_wherever_it_is() {
        // A wide band at 3 kHz that listens at 200 Hz: how far a tone two
        // thirds of an octave off is down by is how narrow it listens, and
        // not how narrow it is.
        let set = EqDynamic {
            threshold_db: -40.0,
            range_db: -20.0,
            reach_db: 40.0,
            listen_hz: Some(200.0),
            ..EqDynamic::default()
        };
        for linear in [false, true] {
            let heard = |listen_q: Option<f32>, q: f32, hz: f64| {
                let mut eq = match linear {
                    true => Eq::linear_dynamic(48_000.0, 85, 1),
                    false => Eq::new(48_000.0),
                };
                eq.set(0, &follower(3000.0, q, EqDynamic { listen_q, ..set }));
                eq.settle();
                settled(&mut eq, 48_000.0, hz, -12.0);
                eq.heard_db(0).expect("it hears a tone")
            };
            let mut last = 0.0;
            for q in [0.7, 2.0, 8.0] {
                let (at, off) = (heard(Some(q), 0.5, 200.0), heard(Some(q), 0.5, 320.0));
                assert!((at + 12.0).abs() < 0.3, "{linear} {q}: {at}");
                assert!(off - at < last - 1.0, "{linear} {q}: {off}");
                last = off - at;
                let of_a_narrow_one = heard(Some(q), 20.0, 320.0);
                assert!((of_a_narrow_one - off).abs() < 0.01, "{linear} {q}");
            }
            // Told only where, it is as narrow as the band.
            let own = heard(None, 2.0, 320.0) - heard(Some(2.0), 0.5, 320.0);
            assert!(own.abs() < 0.01, "{linear}: {own}");
        }
    }

    #[test]
    fn a_band_can_listen_to_another_part_than_it_works_on() {
        // A tone in the sides alone moves a band on the middle that listens
        // to them, and one on the left moves a band on the right.
        let set = EqDynamic {
            threshold_db: -40.0,
            range_db: -12.0,
            ..EqDynamic::default()
        };
        for linear in [false, true] {
            for (sound, works, listens, moves) in [
                ((1.0f32, -1.0f32), Place::Mid, None, false),
                ((1.0, -1.0), Place::Mid, Some(Place::Side), true),
                ((1.0, -1.0), Place::Side, Some(Place::Mid), false),
                ((1.0, 0.0), Place::Right, None, false),
                ((1.0, 0.0), Place::Right, Some(Place::Left), true),
                ((1.0, 0.0), Place::Right, Some(Place::Stereo), true),
                ((1.0, 0.0), Place::Stereo, Some(Place::Right), false),
            ] {
                let mut eq = match linear {
                    true => Eq::linear_dynamic(48_000.0, 85, 1),
                    false => Eq::new(48_000.0),
                };
                let to = EqDynamic {
                    listen_place: listens,
                    ..set
                };
                let of = follower(1000.0, 2.0, to);
                eq.set(0, &EqBand { place: works, ..of });
                eq.settle();
                for x in tone(48_000.0, 1000.0, 0.5, 48_000) {
                    eq.next(sound.0 * x, sound.1 * x);
                }
                let moved = eq.moved_db(0);
                let by = if moves { -12.0 } else { 0.0 };
                assert!(
                    (moved - by).abs() < 0.2,
                    "{linear} {works:?} by {listens:?}: {moved}"
                );
            }
        }
    }

    #[test]
    fn a_dynamic_band_moves_as_fast_as_it_is_told() {
        // A loud tone starts: the gain is 63% of the way in about
        // the attack. It stops: the gain is 63% of the way back in
        // about the release. Each within a half and twice, since
        // hearing the level takes a moment of its own.
        let rate = 48_000.0;
        for (attack, release) in [(2.0f32, 40.0f32), (20.0, 200.0), (80.0, 800.0)] {
            let mut eq = Eq::new(rate as f32);
            eq.set(
                0,
                &follower(
                    2000.0,
                    2.0,
                    EqDynamic {
                        threshold_db: -40.0,
                        range_db: -10.0,
                        reach_db: 6.0,
                        attack_ms: attack,
                        release_ms: release,
                        ..EqDynamic::default()
                    },
                ),
            );
            eq.settle();
            let on = (rate * 2.0) as usize;
            let mut took = [0.0f32; 2];
            for i in 0..3 * on {
                let x = if i < on {
                    (0.5 * (TAU * 2000.0 * i as f64 / rate).sin()) as f32
                } else {
                    0.0
                };
                eq.next(x, x);
                let moved = eq.moved_db(0);
                if took[0] == 0.0 && moved < -6.3 {
                    took[0] = i as f32 / rate as f32 * 1000.0;
                }
                if i > on && took[1] == 0.0 && moved > -3.7 {
                    took[1] = (i - on) as f32 / rate as f32 * 1000.0;
                }
            }
            assert!(
                (0.5 * attack..2.0 * attack + 2.0).contains(&took[0]),
                "attack {attack} ms took {} ms",
                took[0]
            );
            assert!(
                (0.5 * release..2.0 * release).contains(&took[1]),
                "release {release} ms took {} ms",
                took[1]
            );
        }
    }

    #[test]
    fn a_band_can_move_for_what_falls_under_its_threshold() {
        // Up 6 dB as the level falls under -40: a quiet tone is
        // brought up and a loud one left alone.
        let set = EqDynamic {
            threshold_db: -40.0,
            range_db: 6.0,
            reach_db: 10.0,
            below: true,
            ..EqDynamic::default()
        };
        for (db, want) in [(-60.0, 6.0), (-20.0, 0.0)] {
            let mut eq = Eq::new(48_000.0);
            eq.set(0, &follower(1000.0, 2.0, set));
            eq.settle();
            let change = settled(&mut eq, 48_000.0, 1000.0, db).0;
            assert!((change - want).abs() < 0.3, "{db} dB in: {change} dB");
        }
    }

    #[test]
    fn a_relative_band_does_the_same_to_a_loud_take_and_a_quiet_one() {
        // A 6 kHz tone on top of a louder 300 Hz one: the band at
        // 6 kHz is set against the whole sound. Turned down 30 dB,
        // the take is treated exactly the same; a band that is not
        // relative stops moving at all.
        let rate = 48_000.0;
        let moved = |relative: bool, down: f64| {
            let mut eq = Eq::new(rate as f32);
            eq.set(
                0,
                &follower(
                    6000.0,
                    2.0,
                    EqDynamic {
                        threshold_db: if relative { -20.0 } else { -26.0 },
                        range_db: -12.0,
                        reach_db: 12.0,
                        relative,
                        ..EqDynamic::default()
                    },
                ),
            );
            eq.settle();
            let size = 10f64.powf(down / 20.0);
            for i in 0..96_000 {
                let t = i as f64 / rate;
                let x = size * (0.5 * (TAU * 300.0 * t).sin() + 0.1 * (TAU * 6000.0 * t).sin());
                eq.next(x as f32, x as f32);
            }
            eq.moved_db(0) as f64
        };
        let (loud, quiet) = (moved(true, 0.0), moved(true, -30.0));
        assert!(loud < -3.0 && loud > -9.0, "{loud}");
        assert!((loud - quiet).abs() < 0.2, "loud {loud}, quiet {quiet}");
        assert!(moved(false, 0.0) < -3.0 && moved(false, -30.0) > -0.2);
    }

    #[test]
    fn a_band_goes_by_as_much_of_the_whole_sound_as_it_is_told() {
        // The same take 20 dB down is heard as so much less of 20 dB as the
        // band goes by the whole of it.
        for share in [0.0f32, 0.25, 0.5, 1.0] {
            let heard = |down: f64| {
                let mut eq = Eq::new(48_000.0);
                let set = EqDynamic {
                    relative: true,
                    share,
                    ..EqDynamic::default()
                };
                eq.set(0, &follower(6000.0, 2.0, set));
                eq.settle();
                let size = 10f64.powf(down / 20.0);
                for i in 0..48_000 {
                    let t = i as f64 / 48_000.0;
                    let low = 0.5 * (TAU * 300.0 * t).sin();
                    let x = (size * (low + 0.1 * (TAU * 6000.0 * t).sin())) as f32;
                    eq.next(x, x);
                }
                eq.heard_db(0).expect("it hears a tone")
            };
            let less = heard(0.0) - heard(-20.0);
            let want = 20.0 * (1.0 - share);
            assert!((less - want).abs() < 0.1, "{share}: {less}, not {want}");
        }
    }

    // A tone that is 20 dB louder a tenth of the time, `secs` of it, and
    // how far the first band's gain moved at the most and as is usual over
    // the last four seconds.
    fn hits(eq: &mut Eq, rate: f64, db: f64, secs: usize) -> (f64, f64) {
        let size = 10f64.powf(db / 20.0);
        let all = secs * rate as usize;
        let mut by = Vec::new();
        for i in 0..all {
            let t = i as f64 / rate;
            let loud = if t % 1.0 < 0.1 { 1.0 } else { 0.1 };
            let x = (size * loud * (TAU * 1000.0 * t).sin()) as f32;
            eq.next(x, x);
            if i > all - 4 * rate as usize && i % 480 == 0 {
                by.push(eq.moved_db(0) as f64);
            }
        }
        by.sort_by(f64::total_cmp);
        (by[0], by[by.len() / 2])
    }

    #[test]
    fn a_band_that_goes_by_hits_moves_for_each_and_not_for_what_goes_on() {
        // Under it all a held note, as loud as the threshold is 18 dB under;
        // over that, from the first second, a hit twice a second as loud
        // again and more.
        let mut noise = 7u64;
        let mut hiss = || {
            noise = noise
                .wrapping_mul(6_364_136_223_846_793_005)
                .wrapping_add(1);
            (noise >> 33) as f64 / (1u64 << 30) as f64 - 1.0
        };
        for (name, hz) in [("low", 60.0), ("mid", 800.0), ("top", 8000.0)] {
            for held in ["note", "noise"] {
                let made = |sudden: f32| {
                    let mut eq = Eq::new(48_000.0);
                    let set = EqDynamic {
                        threshold_db: -30.0,
                        range_db: 9.0,
                        reach_db: 12.0,
                        attack_ms: 1.0,
                        release_ms: 60.0,
                        sudden,
                        ..EqDynamic::default()
                    };
                    let bell = band(Shape::Bell, hz as f32, 0.0, 1.0, 12);
                    eq.set(
                        0,
                        &EqBand {
                            dynamic: Some(set),
                            ..bell
                        },
                    );
                    eq.settle();
                    eq
                };
                let (mut loud, mut hits) = (made(0.0), made(1.0));
                // The most and the least it is moved: before there is a hit,
                // on each, and between them.
                let (mut before, mut least, mut between) = (0.0f32, 99.0f32, 0.0f32);
                let (mut most, mut still) = (0.0f32, 99.0f32);
                for i in 0..4 * 48_000 {
                    let t = i as f64 / 48_000.0;
                    let tone = (std::f64::consts::TAU * hz * t).sin();
                    let on = match held {
                        "note" => 0.12 * tone,
                        _ => 0.5 * hiss(),
                    };
                    let since = t % 0.5;
                    let hit = if t < 1.0 {
                        0.0
                    } else {
                        (-since / 0.05).exp() * tone
                    };
                    let x = (on + hit) as f32;
                    hits.next(x, x);
                    loud.next(x, x);
                    let by = hits.moved_db(0);
                    if t > 0.6 {
                        still = still.min(loud.moved_db(0));
                    }
                    match t {
                        _ if t < 0.6 => (),
                        _ if t < 1.0 => before = before.max(by),
                        _ if since < 0.1 => most = most.max(by),
                        _ => {
                            if most > 0.0 {
                                (least, most) = (least.min(most), 0.0);
                            }
                            if since > 0.4 {
                                between = between.max(by);
                            }
                        }
                    }
                }
                // As far as loudness has it on each hit, and none of the way
                // for what goes on. Noise moves it a little now and then.
                assert!(
                    before < 0.5 && between < 0.5 && least > 7.0,
                    "{name} {held}"
                );
                assert!(held == "noise" || still > 8.9, "{name}: {still}");
                println!(
                    "HITS {name} on a held {held}: {before:.1} before, {least:.1} on each, \
                     {between:.1} between; by loudness {still:.1} at least"
                );
            }
        }
    }

    #[test]
    fn a_threshold_that_finds_itself_follows_a_take_turned_down_and_one_that_is_set_does_not() {
        for (long, rate) in [(false, 48_000.0), (false, 96_000.0), (true, 48_000.0)] {
            let make = |finds: bool| {
                let mut eq = match long {
                    true => Eq::linear_dynamic(rate as f32, 40, 1),
                    false => Eq::new(rate as f32),
                };
                let set = EqDynamic {
                    threshold_db: -26.0,
                    range_db: -6.0,
                    reach_db: 10.0,
                    attack_ms: 2.0,
                    finds,
                    ..EqDynamic::default()
                };
                eq.set(0, &follower(1000.0, 2.0, set));
                eq.settle();
                eq
            };
            let mut found = make(true);
            assert_eq!(found.threshold_db(0), None, "before there is any sound");
            let (most, usual) = hits(&mut found, rate, -10.0, 8);
            assert!(
                most < -5.0 && usual > -0.3,
                "{long} {rate}: {most}, {usual}"
            );
            let at = found.threshold_db(0).unwrap();
            assert!((-31.0..=-18.0).contains(&at), "{long} {rate}: {at}");
            // Down 24 dB the hits are the loudest there is still.
            let (most, usual) = hits(&mut found, rate, -34.0, 40);
            assert!(
                most < -5.0 && usual > -0.3,
                "{long} {rate}: {most}, {usual}"
            );
            let lower = found.threshold_db(0).unwrap();
            assert!(
                (at - 24.0 - lower).abs() < 2.0,
                "{long} {rate}: {at}, {lower}"
            );

            let mut set = make(false);
            assert_eq!(set.threshold_db(0), None, "one that is set says nothing");
            assert!(hits(&mut set, rate, -10.0, 8).0 < -5.0, "{long} {rate}");
            assert!(hits(&mut set, rate, -34.0, 8).0 > -0.3, "{long} {rate}");
        }
    }

    #[test]
    fn a_threshold_found_is_kept_while_its_band_is_moved_and_not_for_another_sound() {
        let set = EqDynamic {
            finds: true,
            ..EqDynamic::default()
        };
        let mut eq = Eq::new(48_000.0);
        eq.set(0, &follower(1000.0, 2.0, set));
        eq.settle();
        hits(&mut eq, 48_000.0, -10.0, 5);
        let at = eq.threshold_db(0).unwrap();
        let moved = EqDynamic {
            range_db: -3.0,
            attack_ms: 40.0,
            ..set
        };
        eq.set(0, &follower(1100.0, 1.0, moved));
        assert_eq!(eq.threshold_db(0), Some(at));
        for other in [
            EqDynamic {
                keyed: true,
                ..moved
            },
            EqDynamic {
                relative: true,
                ..moved
            },
            EqDynamic {
                finds: false,
                sudden: 0.0,
                ..moved
            },
        ] {
            let mut eq = eq.clone();
            eq.set(0, &follower(1100.0, 1.0, other));
            assert_eq!(eq.threshold_db(0), None, "{other:?}");
        }
    }

    #[test]
    fn a_keyed_band_moves_for_the_key_and_not_the_sound() {
        let rate = 48_000.0;
        let mut eq = Eq::new(rate as f32);
        eq.set(
            0,
            &follower(
                200.0,
                1.5,
                EqDynamic {
                    threshold_db: -30.0,
                    range_db: -9.0,
                    keyed: true,
                    ..EqDynamic::default()
                },
            ),
        );
        eq.settle();
        let (sound, key) = (
            tone(rate, 200.0, 0.5, 96_000),
            tone(rate, 200.0, 0.5, 48_000),
        );
        // A loud sound and a silent key: nothing. Then the key.
        for x in &sound[..48_000] {
            eq.next_keyed(*x, *x, 0.0, 0.0);
        }
        assert!(eq.moved_db(0) > -0.2, "{}", eq.moved_db(0));
        for k in &key {
            eq.next_keyed(0.0, 0.0, *k, *k);
        }
        assert!(eq.moved_db(0) < -8.5, "{}", eq.moved_db(0));
    }

    #[test]
    fn wherever_its_gain_has_moved_to_a_dynamic_band_is_the_band_made_at_that_gain() {
        // A dynamic band is not made anew every sample: it is made
        // at seventeen gains across its range and run between two of
        // them. Held anywhere in its range, it is within 0.06 dB of
        // the same band set to that gain outright, at every pitch. One of
        // many filters is as near where its slope is a six, and a tenth where
        // it is between two or a straight line.
        let mut worst = [0.0f64; 2];
        for (shape, hz, q, slope) in [
            (Shape::Bell, 300.0, 0.5, 12),
            (Shape::Bell, 3000.0, 4.0, 12),
            (Shape::Bell, 9000.0, 1.0, 12),
            (Shape::HighShelf, 6000.0, 0.7, 12),
            (Shape::LowShelf, 150.0, 0.7, 12),
            (Shape::Bell, 200.0, 1.0, EQ_FLAT + 24),
            (Shape::Bell, 2500.0, 2.0, EQ_FLAT + 48),
            (Shape::Bell, 1000.0, 0.7, EQ_FLAT + 15),
            (Shape::LowShelf, 120.0, 0.7, EQ_STEEP + 96),
            (Shape::HighShelf, 5000.0, 0.7, EQ_STEEP + 30),
            (Shape::HighShelf, 1000.0, 0.7, EQ_STEEP + 4),
            (Shape::LowShelf, 300.0, 0.7, EQ_STEEP + 9),
            (Shape::Tilt, 700.0, 0.7, EQ_STEEP + 24),
            (Shape::Tilt, 1000.0, 0.7, EQ_STRAIGHT),
        ] {
            for (gain, range) in [(0.0f32, -24.0f32), (6.0, 18.0), (-12.0, 30.0), (3.0, -6.0)] {
                let b = EqBand {
                    dynamic: Some(EqDynamic {
                        range_db: range,
                        ..EqDynamic::default()
                    }),
                    ..band(shape, hz, gain, q, slope)
                };
                let mut eq = Eq::new(48_000.0);
                eq.set(0, &b);
                eq.settle();
                let mut here = 0.0f64;
                for step in 0..=32 {
                    let depth = step as f64 / 32.0;
                    eq.lanes[0].swing.pin(depth);
                    let lane = &mut eq.lanes[0];
                    let live = lane.live;
                    lane.swing.at(&mut lane.sections[..live]);
                    let now = lane.sections.map(|section| section.now);
                    let outright = EqBand {
                        gain_db: gain + range * depth as f32,
                        dynamic: None,
                        ..b
                    };
                    for i in 0..120 {
                        let at = 20.0 * 1000f64.powf(i as f64 / 119.0);
                        let through = |c| section_at(c, TAU * at / 48_000.0).0;
                        let ours = 20.0 * now[..live].iter().map(through).product::<f64>().log10();
                        let off = ours - eq_band_db(&outright, 48_000.0, at as f32) as f64;
                        here = here.max(off.abs());
                    }
                }
                println!("EQ steps: {shape:?} {slope} {gain} by {range}: {here:.3} dB");
                let between = slope == EQ_STRAIGHT || b.between().is_some();
                let worst = &mut worst[usize::from(between)];
                *worst = worst.max(here);
            }
        }
        println!("EQ dynamic band between its steps: {worst:.3?} dB");
        assert!(worst[0] < 0.06 && worst[1] < 0.12, "{worst:?}");
    }

    #[test]
    fn an_equaliser_is_made_and_runs_on_a_small_stack() {
        // A host makes a plugin on whatever thread it likes, and a build for
        // finding faults takes the most: each band stands in a few
        // kilobytes, what it moves by being elsewhere.
        assert!(size_of::<Lane>() < 8192, "{}", size_of::<Lane>());
        let runs = || {
            let mut eq = Eq::new(48_000.0);
            for n in 0..MOST_EQ_BANDS {
                let slope = [12, EQ_STEEP + 95][n % 2];
                let mut set = band(Shape::LowShelf, 90.0, 6.0, 0.7, slope);
                set.dynamic = Some(EqDynamic::default());
                eq.set(n, &set);
            }
            eq.settle();
            eq.next(0.1, 0.1)
        };
        let small = std::thread::Builder::new().stack_size(256 * 1024);
        let out = small.spawn(runs).unwrap().join().unwrap();
        assert!(out.0.is_finite());
    }

    #[test]
    fn bands_that_are_slow_to_make_get_there_with_none_kept_waiting() {
        // Every band of an equaliser steep, following and moved at once, and
        // the first of them moved again each block, as a hand on it or a lane
        // of a host's would: each is what it is asked to be within a quarter
        // of a second, and the first once it is let go.
        let slopes = [EQ_STEEP + 96, EQ_STEEP + 27, EQ_STEEP + 48];
        let asked = |n: usize, gain: f32| EqBand {
            dynamic: Some(EqDynamic::default()),
            ..band(
                Shape::HighShelf,
                60.0 * 1.25f32.powi(n as i32),
                gain,
                0.7,
                slopes[n % 3],
            )
        };
        let (mut eq, mut there) = (Eq::new(48_000.0), Eq::new(48_000.0));
        for n in 0..MOST_EQ_BANDS {
            eq.set(n, &asked(n, 2.0));
            there.set(n, &asked(n, -4.0));
        }
        eq.settle();
        for n in 0..MOST_EQ_BANDS {
            eq.set(n, &asked(n, -4.0));
        }
        there.settle();
        let same = |eq: &Eq, n: usize| {
            let at = |eq: &Eq| (eq.lanes[n].live, *eq.lanes[n].swing.now);
            at(eq) == at(&there)
        };
        for block in 0..188 {
            eq.set(0, &asked(0, -4.0 + block as f32 * 0.01));
            (0..64).for_each(|_| {
                eq.next(0.0, 0.0);
            });
        }
        assert!((1..MOST_EQ_BANDS).all(|n| same(&eq, n)));
        assert!(!same(&eq, 0));
        eq.set(0, &asked(0, -4.0));
        (0..4800).for_each(|_| {
            eq.next(0.0, 0.0);
        });
        assert!(same(&eq, 0) && eq.lanes.iter().all(|lane| !lane.busy));
        // One switched off while it is being made does not come back.
        eq.set(3, &asked(3, 5.0));
        eq.set(
            3,
            &EqBand {
                on: false,
                ..asked(3, 5.0)
            },
        );
        (0..9600).for_each(|_| {
            eq.next(0.0, 0.0);
        });
        assert_eq!(eq.lanes[3].live, 0);
    }

    #[test]
    fn a_dynamic_band_working_hard_on_a_low_note_adds_no_grit() {
        // A 100 Hz note swelling and dying four times a second
        // through a band that turns it down 12 dB as it swells,
        // with a 1 ms attack: the gain is moving all the time. What
        // reaches the top of the spectrum is 70 dB down.
        let rate = 48_000.0;
        let mut eq = Eq::new(rate as f32);
        eq.set(
            0,
            &follower(
                100.0,
                1.0,
                EqDynamic {
                    threshold_db: -24.0,
                    range_db: -12.0,
                    reach_db: 12.0,
                    attack_ms: 1.0,
                    release_ms: 30.0,
                    ..EqDynamic::default()
                },
            ),
        );
        eq.settle();
        let mut out = Vec::new();
        let mut least = 0.0f32;
        for i in 0..4 * 48_000 {
            let t = i as f64 / rate;
            let swell = 0.5 - 0.45 * (TAU * 4.0 * t).cos();
            let x = (swell * (TAU * 100.0 * t).sin()) as f32;
            out.push(eq.next(x, x).0);
            least = least.min(eq.moved_db(0));
        }
        assert!(least < -9.0, "it only moved {least} dB");
        let top = click_db(&out);
        println!("EQ dynamic band on a low note: {top:.1} dB at the top");
        assert!(top < -70.0, "{top} dB");
    }

    // How far under a steady tone what a following band adds to it is, in
    // dB, with the band holding it part way down, and how far it is held.
    fn added_to_a_tone(mut eq: Eq, shape: Shape, at: f32, hz: f64, relative: bool) -> (f64, f64) {
        let loud = 0.3;
        let rate = 48_000.0;
        let set = EqDynamic {
            range_db: -12.0,
            reach_db: 20.0,
            attack_ms: 10.0,
            release_ms: 100.0,
            // A note by itself is as loud as everything.
            threshold_db: if relative { -20.0 } else { -26.0 },
            relative,
            ..EqDynamic::default()
        };
        eq.set(
            0,
            &EqBand {
                shape,
                ..follower(at, 1.0, set)
            },
        );
        eq.settle();
        let tone = |i: usize| (loud * (TAU * hz * i as f64 / rate).sin()) as f32;
        let out: Vec<f64> = (0..3 * 48_000)
            .map(|i| eq.next(tone(i), tone(i)).0 as f64)
            .collect();
        // A second of it, a whole number of cycles, less the tone itself.
        let last = &out[2 * 48_000..];
        let (mut s, mut c) = (0.0, 0.0);
        for (i, x) in last.iter().enumerate() {
            let turn = TAU * hz * i as f64 / rate;
            s += x * turn.sin();
            c += x * turn.cos();
        }
        let (s, c) = (s / 24_000.0, c / 24_000.0);
        let left: f64 = last
            .iter()
            .enumerate()
            .map(|(i, x)| {
                let turn = TAU * hz * i as f64 / rate;
                (x - s * turn.sin() - c * turn.cos()).powi(2)
            })
            .sum();
        let own = 24_000.0 * (s * s + c * c);
        (10.0 * (left / own).log10(), eq.moved_db(0) as f64)
    }

    #[test]
    fn a_band_that_has_moved_keeps_its_shape_to_the_top_of_hearing() {
        // Held part way and all the way along its range, put high: against
        // the analog curve of the gain it has moved to.
        let mut worst = [0.0f64; 3];
        for rate in [44_100.0f64, 48_000.0] {
            for (way, start) in [("filters", 0), ("analog", 1)] {
                for (shape, hz, slope) in [
                    (Shape::Bell, 6000.0, 12),
                    (Shape::Bell, 10_000.0, 12),
                    (Shape::Bell, 14_000.0, 12),
                    (Shape::HighShelf, 8000.0, 12),
                    (Shape::Bell, 6000.0, EQ_FLAT + 24),
                    (Shape::HighShelf, 8000.0, EQ_STEEP + 48),
                    (Shape::LowShelf, 5000.0, EQ_STEEP + 24),
                    (Shape::Tilt, 1000.0, EQ_STRAIGHT),
                ] {
                    for (gain, range, depth) in [
                        (0.0f32, -12.0f32, 0.5),
                        (0.0, -12.0, 1.0),
                        (0.0, 12.0, 0.3),
                        (6.0, -12.0, 0.8),
                        (3.0, -6.0, 0.5),
                        (0.0, -24.0, 0.6),
                    ] {
                        let b = EqBand {
                            shape,
                            slope,
                            gain_db: gain,
                            ..follower(
                                hz,
                                1.0,
                                EqDynamic {
                                    range_db: range,
                                    // It stays where it is put.
                                    attack_ms: 1e9,
                                    release_ms: 1e9,
                                    ..EqDynamic::default()
                                },
                            )
                        };
                        let mut eq = match start {
                            0 => Eq::new(rate as f32),
                            _ => Eq::analog(rate as f32),
                        };
                        eq.set(0, &b);
                        eq.settle();
                        (0..4096).for_each(|_| {
                            eq.next(0.0, 0.0);
                        });
                        eq.lanes[0].swing.pin(depth);
                        let out: Vec<f64> = (0..4096)
                            .map(|i| eq.next(if i == 0 { 1.0 } else { 0.0 }, 0.0).0 as f64)
                            .collect();
                        let there = EqBand {
                            gain_db: gain + range * depth as f32,
                            dynamic: None,
                            ..b
                        };
                        let mut most = (0.0f64, 0.0);
                        for i in 0..60 {
                            let at = 1000.0 * 20f64.powf(i as f64 / 59.0);
                            let (mut c, mut s) = (0.0, 0.0);
                            for (n, x) in out.iter().enumerate() {
                                let turn = TAU * at * n as f64 / rate;
                                (c, s) = (c + x * turn.cos(), s + x * turn.sin());
                            }
                            let db = 10.0 * (c * c + s * s).log10();
                            let off =
                                (db - eq_analog_db(&there, rate as f32, at as f32) as f64).abs();
                            if off > most.0 {
                                most = (off, at);
                            }
                        }
                        println!(
                            "EQ moved, {way} {rate}: {shape:?} {slope} at {hz}, {gain} by {range} to {depth}: {:.3} dB at {:.0}",
                            most.0, most.1
                        );
                        let which = if slope == EQ_STRAIGHT { 2 } else { start };
                        worst[which] = worst[which].max(most.0);
                    }
                }
            }
        }
        println!("EQ moved, the worst: {worst:.3?}");
        assert!(worst[0] < 0.15 && worst[1] < 0.15, "{worst:?}");
        // A straight tilt is as near but for a long way moved.
        assert!(worst[2] < 0.2, "{worst:?}");
    }

    #[test]
    fn a_band_that_holds_a_steady_note_adds_nothing_to_it() {
        // Its level is read from three outputs of one filter at once, which
        // together do not swing as the wave does, so the gain stands still.
        for (shape, at, hz) in [
            (Shape::Bell, 40.0, 40.0),
            (Shape::Bell, 60.0, 60.0),
            (Shape::Bell, 80.0, 60.0),
            (Shape::Bell, 120.0, 120.0),
            (Shape::Bell, 400.0, 400.0),
            (Shape::Bell, 1000.0, 700.0),
            (Shape::LowShelf, 100.0, 40.0),
            (Shape::LowShelf, 200.0, 150.0),
            (Shape::HighShelf, 100.0, 150.0),
            (Shape::HighShelf, 4000.0, 9000.0),
            (Shape::Tilt, 300.0, 1000.0),
        ] {
            for (way, linear, relative) in [
                ("filters", false, false),
                ("linear", true, false),
                ("filters, against the whole", false, true),
                ("linear, against the whole", true, true),
            ] {
                let eq = match linear {
                    true => Eq::linear_dynamic(48_000.0, 85, 1),
                    false => Eq::new(48_000.0),
                };
                let (added, moved) = added_to_a_tone(eq, shape, at, hz, relative);
                println!("EQ {shape:?} at {at}, a note at {hz}, {way}: {added:.0} dB, {moved:.1}");
                assert!(moved < -1.0, "{shape:?} {hz} {way}: it only moved {moved}");
                assert!(added < -100.0, "{shape:?} {hz} {way}: {added} dB");
            }
        }
    }

    #[test]
    fn a_band_that_holds_a_chord_does_not_ride_its_beats() {
        // Three low notes, and two higher, each lot beating: what the band
        // adds is all of the output that is not the notes.
        for (at, notes, most) in [
            (100.0f32, &[100.0f64, 125.0, 150.0][..], -100.0f64),
            (60.0, &[60.0, 90.0], -100.0),
            (400.0, &[400.0, 600.0], -100.0),
            (1000.0, &[1000.0, 1200.0, 1500.0], -100.0),
        ] {
            let set = EqDynamic {
                threshold_db: -26.0,
                range_db: -12.0,
                reach_db: 20.0,
                attack_ms: 10.0,
                release_ms: 100.0,
                ..EqDynamic::default()
            };
            let mut eq = Eq::new(48_000.0);
            eq.set(0, &follower(at, 1.0, set));
            eq.settle();
            let sound = |i: usize| -> f64 {
                let t = i as f64 / 48_000.0;
                notes.iter().map(|hz| 0.15 * (TAU * hz * t).sin()).sum()
            };
            let out: Vec<f64> = (0..3 * 48_000)
                .map(|i| eq.next(sound(i) as f32, sound(i) as f32).0 as f64)
                .collect();
            // The notes are at whole numbers of Hz, so over a second they
            // stand apart and each can be taken away by itself.
            let mut last = out[2 * 48_000..].to_vec();
            let all: f64 = last.iter().map(|x| x * x).sum();
            for hz in notes {
                let turn = |i: usize| TAU * hz * i as f64 / 48_000.0;
                let (mut s, mut c) = (0.0, 0.0);
                for (i, x) in last.iter().enumerate() {
                    (s, c) = (s + x * turn(i).sin(), c + x * turn(i).cos());
                }
                let (s, c) = (s / 24_000.0, c / 24_000.0);
                for (i, x) in last.iter_mut().enumerate() {
                    *x -= s * turn(i).sin() + c * turn(i).cos();
                }
            }
            let left: f64 = last.iter().map(|x| x * x).sum();
            let added = 10.0 * (left / all).log10();
            println!(
                "EQ a chord at {at}: {added:.0} dB added, {:.1} moved",
                eq.moved_db(0)
            );
            assert!(eq.moved_db(0) < -3.0);
            assert!(added < most, "{at}: {added}");
        }
    }

    #[test]
    fn rumble_under_hearing_does_not_stop_a_band_hearing_the_note_over_it() {
        // A shelf holding a 60 Hz note down, with 4 Hz as loud under it: the
        // level that stands still under one note does not under these two,
        // and is held to the plain one.
        for rumble in [0.0f64, 0.3, 1.0] {
            let mut eq = Eq::new(48_000.0);
            eq.set(
                0,
                &EqBand {
                    shape: Shape::LowShelf,
                    ..follower(
                        200.0,
                        0.7,
                        EqDynamic {
                            threshold_db: -40.0,
                            range_db: -9.0,
                            reach_db: 12.0,
                            ..EqDynamic::default()
                        },
                    )
                },
            );
            eq.settle();
            let mut least = f32::MIN;
            for i in 0..3 * 48_000 {
                let t = i as f64 / 48_000.0;
                let x = 0.3 * (TAU * 60.0 * t).sin() + rumble * (TAU * 4.0 * t).sin();
                eq.next(x as f32, x as f32);
                if i > 48_000 {
                    least = least.max(eq.moved_db(0));
                }
            }
            assert!(least < -8.9, "with {rumble} under it: {least}");
        }
    }

    #[test]
    fn in_linear_phase_every_pitch_is_equally_late() {
        // A click through three bands comes out the same shape
        // forwards and backwards about the moment it is due, which
        // is what every pitch being equally late means.
        let mut eq = Eq::linear(48_000.0, 40);
        assert_eq!((eq.latency(), Eq::new(48_000.0).latency()), (1920, 0));
        eq.set(0, &band(Shape::Bell, 1000.0, 9.0, 1.0, 12));
        eq.set(1, &band(Shape::HighShelf, 6000.0, -6.0, 0.7, 12));
        eq.set(2, &band(Shape::LowCut, 120.0, 0.0, 0.7, 24));
        eq.settle();
        let late = eq.latency();
        let out: Vec<f32> = (0..2 * late + 1)
            .map(|i| eq.next(if i == 0 { 1.0 } else { 0.0 }, 0.0).0)
            .collect();
        let peak = out.iter().map(|x| x.abs()).fold(0.0, f32::max);
        assert_eq!(out[late].abs(), peak);
        for k in 1..late {
            let off = (out[late + k] - out[late - k]).abs();
            assert!(off < 1e-6, "{k} either side: {off}");
        }
    }

    #[test]
    fn in_linear_phase_the_curve_is_the_analog_one_and_the_sound_is_the_curve() {
        // Nothing is squeezed toward the top and nothing put right:
        // at 44.1 kHz, bands up to 16 kHz are within 0.05 dB of
        // their analog selves at every pitch from 150 Hz to 20 kHz,
        // and tones come out as loud as the curve says.
        let rate = 44_100.0;
        let bands = [
            band(Shape::Bell, 1000.0, 6.0, 1.0, 12),
            band(Shape::Bell, 12_000.0, 9.0, 2.0, 12),
            band(Shape::Bell, 16_000.0, -12.0, 0.7, 12),
            band(Shape::HighShelf, 8000.0, 4.0, 0.7, 12),
            band(Shape::Tilt, 700.0, 3.0, 0.7, 6),
        ];
        let mut eq = Eq::linear(rate as f32, 85);
        bands.iter().enumerate().for_each(|(i, b)| eq.set(i, b));
        eq.settle();
        let mut worst = 0.0f64;
        for i in 0..300 {
            let hz = 150.0 * (20_000.0f64 / 150.0).powf(i as f64 / 299.0);
            let asked: f64 = bands.iter().map(|b| analog_db(b, hz)).sum();
            worst = worst.max((eq.response(hz as f32, Place::Left).0 as f64 - asked).abs());
        }
        println!("EQ linear phase, 85 ms at 44.1 kHz: {worst:.3} dB from analog");
        assert!(worst < 0.05, "{worst} dB");
        for hz in [300.0, 1000.0, 5000.0, 12_000.0, 19_000.0] {
            let mut eq = eq.clone();
            let input = tone(rate, hz, 0.25, 44_100);
            let out: Vec<f32> = input.iter().map(|x| eq.next(*x, *x).0).collect();
            let heard = 20.0 * (level_at(&out[22_050..], rate, hz) / 0.25).log10();
            let drawn = eq.response(hz as f32, Place::Left).0 as f64;
            assert!(
                (heard - drawn).abs() < 0.01,
                "{hz} Hz: heard {heard}, drawn {drawn}"
            );
        }
    }

    #[test]
    fn the_longer_the_latency_the_lower_a_narrow_band_is_right() {
        // A filter that is the same both ways can only tell pitches
        // apart that are further apart than it is long. A bell 12 dB
        // up at Q 4, by how far it strays from analog at its worst
        // pitch, for each length and where the bell is put. These
        // are what `docs/eq.md` gives for choosing a length.
        let lengths = [20u32, 40, 85, 170, 340, 680, 1500];
        // The lowest such a bell is right within half a dB.
        let lowest = [1000.0f32, 500.0, 250.0, 125.0, 60.0, 30.0, 20.0];
        for (ms, least) in lengths.into_iter().zip(lowest) {
            let mut line = Vec::new();
            for hz in [20.0f32, 30.0, 60.0, 125.0, 250.0, 500.0, 1000.0] {
                let b = band(Shape::Bell, hz, 12.0, 4.0, 12);
                let mut eq = Eq::linear(48_000.0, ms);
                eq.set(0, &b);
                eq.settle();
                let off = (0..200)
                    .map(|i| hz as f64 * 4f64.powf(i as f64 / 199.0 - 0.5))
                    .map(|at| {
                        (eq.response(at as f32, Place::Left).0 as f64 - analog_db(&b, at)).abs()
                    })
                    .fold(0.0, f64::max);
                line.push(off);
                assert!(hz < least || off < 0.5, "{ms} ms, {hz} Hz: {off} dB");
            }
            println!("EQ linear {ms} ms: {line:.2?}");
        }
    }

    #[test]
    fn in_linear_phase_a_wall_is_as_steep_as_the_length_has_room_for() {
        // How far down a low cut that is a wall is three semitones past
        // its corner, and how much it takes two semitones short of it,
        // for each length and corner. What `docs/eq.md` gives.
        let lengths = [20u32, 40, 85, 170, 340, 680];
        // The lowest corner a wall is 80 dB down past, by length.
        let lowest = [1000.0f32, 500.0, 250.0, 125.0, 60.0, 60.0];
        for (ms, least) in lengths.into_iter().zip(lowest) {
            let mut line = Vec::new();
            for hz in [60.0f32, 125.0, 250.0, 500.0, 1000.0, 2000.0, 4000.0] {
                let cut = band(Shape::LowCut, hz, 0.0, 0.71, EQ_WALL);
                let mut eq = Eq::linear(48_000.0, ms);
                eq.set(0, &cut);
                eq.settle();
                let at = |semis: f32| eq.response(hz * 2f32.powf(semis / 12.0), Place::Left).0;
                let (past, short) = (at(-3.0), at(2.0));
                line.push(format!("{hz}: {past:.0}, {short:.2}"));
                if hz >= least {
                    assert!(past < -80.0 && short.abs() < 0.1, "{ms} ms, {hz} Hz");
                }
            }
            println!("EQ wall in linear phase, {ms} ms: {}", line.join("; "));
        }
    }

    #[test]
    fn in_linear_phase_bands_on_every_part_share_one_latency() {
        // A band on the middle, one on the left and one on the sides
        // together. What comes out on each side for a tone on the
        // left alone is what the three do in turn, worked out here
        // by hand from their analog levels, and it is all one pass:
        // the latency is the same as for one band on both sides.
        let rate = 48_000.0;
        let mid = EqBand {
            place: Place::Mid,
            ..band(Shape::Bell, 1000.0, 6.0, 1.0, 12)
        };
        let left = EqBand {
            place: Place::Left,
            ..band(Shape::HighShelf, 3000.0, -4.0, 0.7, 12)
        };
        let side = EqBand {
            place: Place::Side,
            ..band(Shape::LowCut, 300.0, 0.0, 0.7, 12)
        };
        let mut eq = Eq::linear(rate as f32, 85);
        eq.set(0, &mid);
        eq.set(1, &left);
        eq.set(2, &side);
        eq.settle();
        assert_eq!(eq.latency(), 4080);
        for hz in [200.0, 1000.0, 5000.0] {
            let g = |b: &EqBand| 10f64.powf(analog_db(b, hz) / 20.0);
            // A tone on the left alone is half middle, half sides.
            let m = 0.5 * g(&mid);
            let s = 0.5;
            let (l, r) = (m + s, m - s);
            let l = l * g(&left);
            let (m, s) = (0.5 * (l + r), 0.5 * (l - r) * g(&side));
            let want = [m + s, m - s];
            let mut eq = eq.clone();
            let input = tone(rate, hz, 0.5, 48_000);
            let (mut out_l, mut out_r) = (Vec::new(), Vec::new());
            for x in &input {
                let (a, b) = eq.next(*x, 0.0);
                out_l.push(a);
                out_r.push(b);
            }
            for (out, want) in [out_l, out_r].iter().zip(want) {
                let got = level_at(&out[24_000..], rate, hz) / 0.5;
                assert!(
                    (got - want.abs()).abs() < 0.003,
                    "{hz} Hz: {got} for {want}"
                );
            }
        }
    }

    #[test]
    fn in_linear_phase_only_the_long_filters_that_are_wanted_run() {
        // Bands on both sides alike are one long filter. A band on
        // the middle wants a second, which starts when it is set
        // and stops again some while after it is taken away; and
        // while it runs the sound is what the band says.
        let rate = 48_000.0;
        let mid = EqBand {
            place: Place::Mid,
            ..band(Shape::Bell, 1000.0, 12.0, 1.0, 12)
        };
        let mut eq = Eq::linear(rate as f32, 40);
        eq.set(0, &band(Shape::HighShelf, 8000.0, 3.0, 0.7, 12));
        eq.settle();
        let running = |eq: &Eq| eq.linear.as_ref().map_or(0, |linear| linear.running());
        assert_eq!(running(&eq), 1);
        eq.set(1, &mid);
        let input = tone(rate, 1000.0, 0.5, 48_000);
        let out: Vec<(f32, f32)> = input.iter().map(|x| eq.next(*x, 0.0)).collect();
        assert_eq!(running(&eq), 2);
        // A tone on the left alone: half of it is middle, 12 dB up.
        let g = 10f64.powf(analog_db(&mid, 1000.0) / 20.0);
        let left: Vec<f32> = out[24_000..].iter().map(|o| o.0).collect();
        let right: Vec<f32> = out[24_000..].iter().map(|o| o.1).collect();
        for (side, want) in [(left, 0.5 * (g + 1.0)), (right, 0.5 * (g - 1.0))] {
            let got = level_at(&side, rate, 1000.0) / 0.5;
            assert!((got - want).abs() < 0.003, "{got} for {want}");
        }
        eq.set(1, &EqBand { on: false, ..mid });
        input.iter().for_each(|x| {
            eq.next(*x, 0.0);
        });
        assert_eq!(running(&eq), 1);
    }

    #[test]
    fn in_linear_phase_a_change_is_crossed_to_and_arrives() {
        // A band set while a low note sounds: nothing steps, and
        // within a quarter of a second the equaliser is the new one.
        let rate = 48_000.0;
        let mut eq = Eq::linear(rate as f32, 85);
        eq.set(0, &band(Shape::Bell, 2000.0, 6.0, 1.0, 12));
        eq.settle();
        let input = tone(rate, 60.0, 0.5, 96_000);
        let mut out = Vec::new();
        for (i, x) in input.iter().enumerate() {
            if i == 24_000 {
                eq.set(0, &band(Shape::Bell, 2000.0, -12.0, 1.0, 12));
                eq.set(1, &band(Shape::LowShelf, 200.0, 9.0, 0.7, 12));
            }
            if i == 36_000 {
                let at = eq.response(2000.0, Place::Left).0;
                assert!((at + 12.0).abs() < 0.1, "a quarter of a second on: {at} dB");
            }
            out.push(eq.next(*x, *x).0);
        }
        // The long filter engine crosses in a straight line over
        // 20 ms, whose two corners are what is left at the top.
        let top = click_db(&out[8000..]);
        assert!(top < -65.0, "{top} dB at the top");
        // And the note is 9 dB up, as the shelf says.
        let heard = 20.0 * (level_at(&out[72_000..], rate, 60.0) / 0.5).log10();
        assert!((heard - eq.response(60.0, Place::Left).0 as f64).abs() < 0.02);
        assert!(heard > 8.0, "{heard}");
    }

    #[test]
    fn in_linear_phase_a_band_that_follows_the_level_still_does() {
        let rate = 48_000.0;
        let mut eq = Eq::linear(rate as f32, 40);
        eq.set(0, &band(Shape::HighShelf, 5000.0, 3.0, 0.7, 12));
        eq.set(
            1,
            &follower(
                1000.0,
                2.0,
                EqDynamic {
                    threshold_db: -30.0,
                    range_db: -9.0,
                    ..EqDynamic::default()
                },
            ),
        );
        eq.settle();
        let input = tone(rate, 1000.0, 0.5, 96_000);
        let out: Vec<f32> = input.iter().map(|x| eq.next(*x, *x).0).collect();
        assert!(eq.moved_db(1) < -8.5, "{}", eq.moved_db(1));
        let heard = 20.0 * (level_at(&out[72_000..], rate, 1000.0) / 0.5).log10();
        let shelf = analog_db(&band(Shape::HighShelf, 5000.0, 3.0, 0.7, 12), 1000.0);
        assert!((heard - (shelf - 9.0)).abs() < 0.3, "{heard} dB");
    }

    // How far round a tone of `hz` comes out of `out` from where it
    // went in `late` samples before, in radians.
    fn turned(out: &[f32], rate: f64, hz: f64, late: usize) -> f64 {
        let (mut re, mut im) = (0.0, 0.0);
        for (i, v) in out.iter().enumerate().skip(out.len() / 2) {
            let turn = TAU * hz * (i as f64 - late as f64) / rate;
            re += *v as f64 * turn.sin();
            im += *v as f64 * turn.cos();
        }
        im.atan2(re)
    }

    #[test]
    fn in_linear_phase_a_band_that_follows_the_level_can_be_linear_too() {
        // Given a long filter of its own, a dynamic bell is not a
        // filter after the rest: it turns the sound down as far as
        // it is set to, the tone comes out exactly as late as
        // everything else and not turned at all, and no filter in
        // the row is running. Without one, the same band turns the
        // tone it is working on.
        let rate = 48_000.0;
        let set = EqDynamic {
            threshold_db: -30.0,
            range_db: -9.0,
            ..EqDynamic::default()
        };
        let through = |slots: usize| {
            let mut eq = Eq::linear_dynamic(rate as f32, 40, slots);
            eq.set(0, &band(Shape::HighShelf, 5000.0, 3.0, 0.7, 12));
            eq.set(1, &follower(1000.0, 2.0, set));
            eq.settle();
            // A little off the bell's own pitch, where a filter turns.
            let input = tone(rate, 1150.0, 0.5, 96_000);
            let out: Vec<f32> = input.iter().map(|x| eq.next(*x, *x).0).collect();
            let turn = turned(&out, rate, 1150.0, eq.latency());
            (eq.moved_db(1), turn, eq.lanes[1].live)
        };
        let (moved, turn, live) = through(2);
        assert!(moved < -7.0, "{moved}");
        assert!(turn.abs() < 1e-3, "turned {turn}");
        assert_eq!(live, 0);
        let (moved, turn, live) = through(0);
        assert!(
            moved < -7.0 && turn.abs() > 0.05 && live == 1,
            "{moved} {turn}"
        );
    }

    #[test]
    fn in_linear_phase_a_moved_band_is_near_the_band_set_there() {
        // What a band adds as it moves is a long filter turned up and
        // down, or two, and that is not quite the band made at each gain:
        // it is right at the band's own pitch and at both ends of its
        // range, and a little out on its sides between, far less with
        // two. How far, by range, for `docs/eq.md`: bells and shelves, a
        // tilt, those of many filters, and a straight tilt, which is the
        // furthest.
        let rate = 48_000.0f32;
        let furthest = |range: f32| {
            let mut worst = [0.0f64; 4];
            for (shape, hz, q, slope) in [
                (Shape::Bell, 2000.0, 1.0, 12),
                (Shape::Bell, 6000.0, 4.0, 12),
                (Shape::HighShelf, 4000.0, 0.7, 12),
                (Shape::LowShelf, 1000.0, 0.7, 12),
                (Shape::Tilt, 1500.0, 0.7, 12),
                (Shape::Bell, 2000.0, 1.0, EQ_FLAT + 48),
                (Shape::Bell, 3000.0, 1.0, EQ_FLAT + 15),
                (Shape::HighShelf, 4000.0, 0.7, EQ_STEEP + 96),
                (Shape::LowShelf, 1000.0, 0.7, EQ_STEEP + 27),
                (Shape::HighShelf, 1500.0, 0.7, EQ_STEEP + 3),
                (Shape::Tilt, 1500.0, 0.7, EQ_STEEP + 48),
                (Shape::Tilt, 1500.0, 0.7, EQ_STRAIGHT),
            ] {
                let b = EqBand {
                    dynamic: Some(EqDynamic {
                        range_db: range,
                        ..EqDynamic::default()
                    }),
                    ..band(shape, hz, 3.0, q, slope)
                };
                let other = band(Shape::LowShelf, 300.0, -4.0, 0.7, 12);
                let mut eq = Eq::linear_dynamic(rate, 85, 1);
                eq.set(0, &other);
                eq.set(1, &b);
                eq.settle();
                for step in 0..=8 {
                    let depth = step as f64 / 8.0;
                    let linear = eq.linear.as_mut().expect("linear");
                    assert!(linear.pin(1, depth));
                    let there = EqBand {
                        gain_db: 3.0 + range * depth as f32,
                        dynamic: None,
                        ..b
                    };
                    for i in 0..60 {
                        let at = 400.0 * 50f64.powf(i as f64 / 59.0);
                        let got = 20.0 * linear.response(at, Place::Stereo, true).abs().log10();
                        let want = analog_db(&there, at) + analog_db(&other, at);
                        let which = if slope == EQ_STRAIGHT {
                            3
                        } else if slope != 12 {
                            2
                        } else {
                            usize::from(shape == Shape::Tilt)
                        };
                        let worst = &mut worst[which];
                        *worst = worst.max((got - want).abs());
                    }
                }
            }
            worst
        };
        for (range, most) in [
            (6.0f32, 0.01),
            (-6.0, 0.01),
            (12.0, 0.05),
            (-12.0, 0.05),
            (24.0, 0.3),
            (-24.0, 0.3),
        ] {
            let off = furthest(range);
            println!("EQ linear band moving {range} dB: {off:.3?} dB from the band set there");
            assert!(
                off[..3].iter().all(|off| *off < most) && off[3] < 2.5 * most,
                "range {range}: {off:?}"
            );
        }
    }

    #[test]
    fn a_linear_band_plays_as_the_band_it_has_moved_to() {
        // A tone on the skirt of a bell that has moved part of its way,
        // on each part of the sound: out of the engine it is as loud as
        // the bell set at that gain has it, no later than with no such band.
        let rate = 48_000.0f64;
        for (place, right) in [
            (Place::Stereo, 0.5f32),
            (Place::Mid, 1.0),
            (Place::Side, -1.0),
        ] {
            let mut eq = Eq::linear_dynamic(rate as f32, 85, 1);
            assert_eq!(eq.latency(), Eq::linear(rate as f32, 85).latency());
            let set = EqDynamic {
                threshold_db: -16.0,
                range_db: -12.0,
                reach_db: 16.0,
                ..EqDynamic::default()
            };
            let b = EqBand {
                place,
                ..follower(1000.0, 1.0, set)
            };
            eq.set(0, &b);
            eq.settle();
            let input = tone(rate, 1500.0, 0.5, 96_000);
            let out: Vec<f32> = input.iter().map(|x| eq.next(*x, x * right).0).collect();
            let moved = eq.moved_db(0);
            assert!((-9.0..-3.0).contains(&moved), "{place:?}: {moved} dB");
            let there = EqBand {
                gain_db: moved,
                dynamic: None,
                ..b
            };
            let heard = 20.0 * (level_at(&out[72_000..], rate, 1500.0) / 0.5).log10();
            let want = analog_db(&there, 1500.0);
            assert!(
                (heard - want).abs() < 0.05,
                "{place:?}: {heard}, not {want}"
            );
        }
    }

    #[test]
    fn in_linear_phase_a_band_can_hear_the_sound_before_it_arrives() {
        // A tone starts from nothing. As its first sample comes out,
        // a band told to hear 20 ms ahead with a 5 ms attack has
        // already turned down nearly all the way; one that hears
        // nothing ahead has not begun.
        let rate = 48_000.0;
        let moved_on_arrival = |ahead_ms: f32| {
            let mut eq = Eq::linear_dynamic(rate as f32, 40, 1);
            eq.set(
                0,
                &follower(
                    1000.0,
                    2.0,
                    EqDynamic {
                        threshold_db: -30.0,
                        range_db: -12.0,
                        reach_db: 6.0,
                        attack_ms: 5.0,
                        ahead_ms,
                        ..EqDynamic::default()
                    },
                ),
            );
            eq.settle();
            let late = eq.latency();
            for _ in 0..4800 {
                eq.next(0.0, 0.0);
            }
            let burst = tone(rate, 1000.0, 0.5, late + 1);
            for x in &burst {
                eq.next(*x, *x);
            }
            eq.moved_db(0)
        };
        let (ahead, level) = (moved_on_arrival(20.0), moved_on_arrival(0.0));
        assert!(ahead < -10.0, "hearing ahead: {ahead} dB");
        assert!(level > -1.0, "hearing level: {level} dB");
    }

    #[test]
    fn as_filters_a_band_can_hear_the_sound_before_it_arrives() {
        // One steady band before it, one that moves, a steep one that moves
        // for the key and a cut after them, over hits and something held.
        let rate = 48_000.0;
        let moves = |hz: f32, keyed: bool| EqDynamic {
            threshold_db: -30.0,
            range_db: if keyed { 8.0 } else { -12.0 },
            reach_db: 6.0,
            attack_ms: 2.0,
            release_ms: 40.0,
            keyed,
            listen_hz: keyed.then_some(hz),
            ..EqDynamic::default()
        };
        let bands = [
            band(Shape::Bell, 3000.0, 6.0, 1.0, 12),
            follower(1000.0, 1.0, moves(1000.0, false)),
            EqBand {
                dynamic: Some(moves(200.0, true)),
                ..band(Shape::HighShelf, 4000.0, 0.0, 0.7, 24)
            },
            band(Shape::LowCut, 40.0, 0.0, 0.7, 24),
        ];
        for analog in [false, true] {
            let made = |ahead: usize| {
                let eq = match analog {
                    true => Eq::analog(rate as f32),
                    false => Eq::new(rate as f32),
                };
                let mut eq = eq.hearing_ahead(ahead);
                bands.iter().enumerate().for_each(|(n, b)| eq.set(n, b));
                eq.settle();
                eq
            };
            let (mut plain, mut ahead) = (made(0), made(480));
            let own = plain.latency();
            assert_eq!(ahead.latency(), 480);
            // As a hit comes out, and what the bands had come to when it
            // went in.
            let lead = 480 - own;
            let mut was = std::collections::VecDeque::new();
            let mut most = 0.0f32;
            let mut arrived = [0.0f32; 2];
            for i in 0..48_000usize {
                let t = i as f64 / rate;
                let since = t % 0.25;
                let hit = (-since / 0.03).exp() * (since * 6283.0).sin();
                let x = (0.02 * (t * 2513.0).sin() + 0.8 * hit) as f32;
                let key = (0.5 * (-since / 0.05).exp() * (t * 1256.0).sin()) as f32;
                plain.next_keyed(x, -0.5 * x, key, key);
                ahead.next_keyed(x, -0.5 * x, key, key);
                // It turns to the bit as it would have, at once.
                for n in 0..4 {
                    assert_eq!(ahead.moved_db(n), plain.moved_db(n), "band {n} at {i}");
                    assert_eq!(ahead.heard_db(n), plain.heard_db(n), "band {n} at {i}");
                }
                was.push_back(plain.moved_db(1));
                most = most.min(plain.moved_db(1));
                // The third hit begins at half a second.
                if i == 24_000 + 96 {
                    arrived[0] = plain.moved_db(1);
                }
                if i == 24_000 + 96 + lead {
                    arrived[1] = ahead.moved_db(1);
                }
            }
            assert!(most < -11.0, "{most}");
            // 2 ms into a hit it has hardly begun, and ahead it is there.
            assert!(arrived[0] > -7.0, "analog {analog}: {arrived:?}");
            assert!(arrived[1] < -10.5, "analog {analog}: {arrived:?}");
        }
    }

    // `DAP_MEASURE=1 cargo test --release -p kit-dsp what_hearing_ahead -- --nocapture`
    #[test]
    fn what_hearing_ahead_costs() {
        if std::env::var("DAP_MEASURE").is_err() {
            return;
        }
        let rate = 48_000.0f32;
        let sound: Vec<f32> = (0..rate as usize)
            .map(|i| (i as f32 * 0.03).sin() * (i as f32 / 900.0).sin())
            .collect();
        for (bands, following) in [(8, 1), (8, 4), (24, 24)] {
            for ahead in [0, 480] {
                let mut eq = Eq::new(rate).hearing_ahead(ahead);
                for n in 0..bands {
                    let hz = 50.0 * 1.28f32.powi(n);
                    let moves = EqDynamic {
                        range_db: -6.0,
                        ..EqDynamic::default()
                    };
                    let still = band(Shape::Bell, hz, 3.0, 1.5, 12);
                    let one = match n < following {
                        true => follower(hz, 1.5, moves),
                        false => still,
                    };
                    eq.set(n as usize, &one);
                }
                eq.settle();
                let mut least = f64::MAX;
                for _ in 0..9 {
                    let start = std::time::Instant::now();
                    for x in &sound {
                        std::hint::black_box(eq.next(*x, *x));
                    }
                    least = least.min(100.0 * start.elapsed().as_secs_f64());
                }
                println!("{bands} bands, {following} following, ahead {ahead}: {least:.2}%");
            }
        }
    }

    #[test]
    fn a_filter_after_linear_phase_can_hear_the_sound_before_it_arrives_too() {
        // One linear as it moves, one that stays as set and lifts what the
        // next hears, that one a filter, moving by how loud it is against
        // the whole or outright, and a last that stays, past it.
        let rate = 48_000.0;
        let moves = |linear: bool, relative: bool| EqDynamic {
            threshold_db: if relative { -8.0 } else { -30.0 },
            range_db: -12.0,
            reach_db: 6.0,
            attack_ms: 2.0,
            release_ms: 40.0,
            linear,
            relative,
            ..EqDynamic::default()
        };
        for relative in [false, true] {
            let made = |ahead: usize| {
                let mut eq = Eq::linear_dynamic(rate as f32, 40, 1).hearing_ahead(ahead);
                eq.set(0, &follower(6000.0, 1.0, moves(true, false)));
                eq.set(1, &follower(1000.0, 1.0, moves(false, relative)));
                eq.set(2, &band(Shape::Bell, 1000.0, 4.0, 1.0, 12));
                eq.set(3, &band(Shape::HighShelf, 9000.0, 3.0, 0.7, 12));
                eq.settle();
                eq
            };
            let (mut plain, mut ahead) = (made(0), made(480));
            assert_eq!(ahead.latency(), plain.latency());
            let sound = |i: usize| {
                let t = i as f64 / rate;
                let since = t % 0.25;
                let hit = (-since / 0.03).exp() * (since * 6283.0).sin();
                (0.02 * (t * 2513.0).sin() + 0.5 * hit) as f32
            };
            let mut early = std::collections::VecDeque::new();
            let (mut most, mut apart) = (0.0f32, 0.0f32);
            for i in 0..48_000 {
                let (x, y) = (sound(i), -0.5 * sound(i));
                plain.next(x, y);
                ahead.next(x, y);
                early.push_back(ahead.moved_db(1));
                if early.len() > 480 {
                    // What it is now, the other had come to 10 ms ago: as
                    // near as filters are to the same in linear phase.
                    let had = early.pop_front().unwrap_or(0.0);
                    most = most.min(had);
                    if i > 12_000 {
                        apart = apart.max((had - plain.moved_db(1)).abs());
                    }
                }
                // One that is linear is as it was, whichever hears ahead.
                assert_eq!(ahead.moved_db(0), plain.moved_db(0));
            }
            assert!(most < -10.0, "relative {relative}: {most}");
            assert!(apart < 1.3, "relative {relative}: {apart} dB apart");
        }
    }

    #[test]
    fn emptied_a_band_that_follows_the_level_begins_as_a_new_one_does() {
        let made = || {
            let mut eq = Eq::new(48_000.0);
            let moves = |relative: bool| EqDynamic {
                threshold_db: if relative { -12.0 } else { -40.0 },
                range_db: -12.0,
                release_ms: 800.0,
                relative,
                ..EqDynamic::default()
            };
            eq.set(0, &follower(1000.0, 1.0, moves(false)));
            eq.set(1, &follower(9000.0, 1.0, moves(true)));
            eq.settle();
            eq
        };
        let sound = tone(48_000.0, 1000.0, 0.5, 9600);
        let (mut fresh, mut used) = (made(), made());
        sound.iter().for_each(|x| {
            used.next(*x, -*x);
        });
        assert!(used.moved_db(0) < -6.0);
        used.reset();
        for (i, x) in sound.iter().enumerate() {
            assert_eq!(used.next(*x, *x), fresh.next(*x, *x), "at {i}");
        }
    }

    #[test]
    fn a_hit_on_the_very_first_sample_is_turned_as_any_later_one_is() {
        let band = |shape, hz, gain_db, place| EqBand {
            on: true,
            shape,
            hz,
            gain_db,
            slope: 24,
            place,
            ..EqBand::read(|_| 0.0, 0, 0.0)
        };
        let cases = [
            vec![band(Shape::LowShelf, 2376.0, 24.0, Place::Stereo)],
            vec![band(Shape::LowCut, 120.0, 0.0, Place::Mid)],
            vec![band(Shape::Bell, 80.0, 18.0, Place::Side)],
            vec![
                band(Shape::AllPass, 460.0, 0.0, Place::Stereo),
                band(Shape::LowShelf, 200.0, 12.0, Place::Left),
            ],
        ];
        const LATE: usize = 4800;
        for bands in cases {
            let made = || {
                let mut eq = Eq::new(48_000.0);
                bands.iter().enumerate().for_each(|(i, b)| eq.set(i, b));
                eq.settle();
                eq
            };
            let hit = |eq: &mut Eq, at: usize| -> Vec<(f32, f32)> {
                let out = (0..at + 4800).map(|i| match i == at {
                    true => eq.next(1.0, -0.25),
                    false => eq.next(0.0, 0.0),
                });
                out.collect::<Vec<_>>().split_off(at)
            };
            let want = hit(&mut made(), LATE);
            let mut used = made();
            (0..9600).for_each(|i| {
                used.next((i as f32 * 0.02).sin(), 0.3);
            });
            used.reset();
            for (what, mut eq) in [("new", made()), ("emptied", used)] {
                for (i, (a, b)) in hit(&mut eq, 0).into_iter().zip(&want).enumerate() {
                    let off = (a.0 - b.0).abs().max((a.1 - b.1).abs());
                    assert!(
                        off < 1e-5,
                        "{what}, {:?}: off by {off} at {i}",
                        bands[0].shape
                    );
                }
            }
        }
    }

    #[test]
    fn hearing_ahead_with_nothing_moving_is_the_same_sound_later() {
        let sound = |i: usize| (((i * 7919) % 1000) as f32 / 1000.0 - 0.5) * 0.02;
        let made = |ahead: usize| {
            let mut eq = Eq::new(48_000.0).hearing_ahead(ahead);
            eq.set(0, &band(Shape::Bell, 900.0, 5.0, 1.0, 12));
            // Far under its threshold.
            eq.set(
                1,
                &follower(
                    2000.0,
                    1.0,
                    EqDynamic {
                        threshold_db: 0.0,
                        ..EqDynamic::default()
                    },
                ),
            );
            eq.set(2, &band(Shape::HighCut, 9000.0, 0.0, 0.7, 24));
            eq.settle();
            eq
        };
        // A filter takes the first it is given for how it always was, so both
        // begin with the same silence.
        let (mut plain, mut ahead) = (made(0), made(240));
        for i in 0..9600usize {
            let late = i.checked_sub(240).map_or(0.0, sound);
            let want = plain.next(late, -late);
            assert_eq!(ahead.next(sound(i), -sound(i)), want, "at {i}");
        }
        // Emptied, it holds nothing of what it had.
        ahead.reset();
        assert!((0..240).all(|_| ahead.next(0.0, 0.0).0.abs() < 1e-15));
    }

    #[test]
    fn in_linear_phase_the_long_filters_go_to_the_bands_that_can_use_them() {
        let set = EqDynamic {
            threshold_db: -40.0,
            range_db: -6.0,
            ..EqDynamic::default()
        };
        let has = |eq: &mut Eq, index: usize| eq.linear.as_mut().expect("linear").pin(index, 0.0);
        // Two bands that follow the level and one long filter: the
        // lower has it, and the other runs as a filter after.
        let mut eq = Eq::linear_dynamic(48_000.0, 40, 1);
        eq.set(2, &follower(500.0, 1.0, set));
        eq.set(5, &follower(4000.0, 1.0, set));
        assert!(has(&mut eq, 2) && !has(&mut eq, 5));
        assert_eq!((eq.lanes[2].ran.on, eq.lanes[5].ran.on), (false, true));
        // The lower turned off, the other takes it.
        eq.set(
            2,
            &EqBand {
                on: false,
                ..follower(500.0, 1.0, set)
            },
        );
        assert!(has(&mut eq, 5) && !eq.lanes[5].ran.on);
        // A band on the left alone: what a band on both sides adds
        // is no longer one filter, so it goes back to the row.
        eq.set(
            0,
            &EqBand {
                place: Place::Left,
                ..band(Shape::Bell, 900.0, 3.0, 1.0, 12)
            },
        );
        assert!(!has(&mut eq, 5) && eq.lanes[5].ran.on);
        // A band on the middle keeps its long filter beside one on
        // the sides, and loses it beside one on the left.
        let mut eq = Eq::linear_dynamic(48_000.0, 40, 1);
        eq.set(
            0,
            &EqBand {
                place: Place::Side,
                ..band(Shape::LowCut, 200.0, 0.0, 0.7, 12)
            },
        );
        eq.set(
            1,
            &EqBand {
                place: Place::Mid,
                ..follower(2000.0, 1.0, set)
            },
        );
        assert!(has(&mut eq, 1));
        // And it does what it says: a tone on the left alone is half
        // middle, which is turned down 6 dB.
        eq.settle();
        let input = tone(48_000.0, 2000.0, 0.5, 96_000);
        let out: Vec<(f32, f32)> = input.iter().map(|x| eq.next(*x, 0.0)).collect();
        let g = 10f64.powf(-6.0 / 20.0);
        let left: Vec<f32> = out[72_000..].iter().map(|o| o.0).collect();
        let right: Vec<f32> = out[72_000..].iter().map(|o| o.1).collect();
        for (side, want) in [(left, 0.5 * (g + 1.0)), (right, 0.5 * (1.0 - g))] {
            let got = level_at(&side, 48_000.0, 2000.0) / 0.5;
            assert!((got - want).abs() < 0.01, "{got} for {want}");
        }
    }

    #[test]
    fn a_band_swept_every_sample_stays_a_filter() {
        // A sharp, tall bell swept from the bottom to the top and
        // back twenty times a second, set anew every sample, with
        // noise going in. It stays bounded by what a 24 dB bell can
        // give, and at rest again it is the band it was.
        for rate in [44_100.0f32, 96_000.0] {
            let mut eq = Eq::new(rate);
            let mut dice = Dice(3);
            let mut loudest = 0.0f32;
            for i in 0..(2.0 * rate) as usize {
                let turn = (TAU * 20.0 * i as f64 / rate as f64).sin() as f32;
                eq.set(
                    0,
                    &band(
                        Shape::Bell,
                        20.0 * 1000f32.powf(0.5 + 0.5 * turn),
                        24.0 * turn,
                        20.0,
                        12,
                    ),
                );
                let x = dice.next() - 0.5;
                let (l, r) = eq.next(x, -x);
                assert!(l.is_finite() && r.is_finite());
                loudest = loudest.max(l.abs()).max(r.abs());
            }
            assert!(loudest < 16.0, "{rate}: {loudest}");
        }
    }

    #[test]
    fn one_with_no_band_on_rests_and_wakes_to_the_same_sound() {
        // `watched` is never let rest. Eight bands, all off, then one on,
        // moved, heard alone, and off again.
        let band = |on, hz| EqBand {
            on,
            hz,
            gain_db: 9.0,
            ..EqBand::default()
        };
        let (mut eq, mut watched) = (Eq::new(48_000.0), Eq::new(48_000.0));
        let mut rested = 0;
        for i in 0..60_000usize {
            for eq in [&mut eq, &mut watched] {
                match i {
                    0 => (0..8).for_each(|n| eq.set(n, &band(false, 200.0 * (n + 1) as f32))),
                    10_000 => eq.set(5, &band(true, 900.0)),
                    20_000 => eq.set(5, &band(true, 3_000.0)),
                    25_000 => eq.hear_how(Some(5), true),
                    30_000 => eq.hear_how(None, true),
                    35_000 => eq.set(5, &band(false, 3_000.0)),
                    45_000 => eq.hear_how(Some(2), true),
                    50_000 => eq.hear_how(None, true),
                    _ => {}
                }
            }
            watched.resting = false;
            let x = (i as f32 * 0.31).sin() * (i as f32 * 0.0017).cos();
            let (is, was) = (eq.next(x, -0.5 * x), watched.next(x, -0.5 * x));
            assert_eq!(is.0.to_bits(), was.0.to_bits(), "{i}");
            assert_eq!(is.1.to_bits(), was.1.to_bits(), "{i}");
            rested += eq.resting as usize;
        }
        assert!((25_000..46_000).contains(&rested), "{rested}");
    }

    #[test]
    fn at_any_rate_and_any_setting_a_band_is_a_filter() {
        // Every corner of every setting, at rates down to ones only
        // a validator asks for: the sections are numbers and what
        // comes out is bounded.
        let shapes = [
            Shape::Bell,
            Shape::LowShelf,
            Shape::HighShelf,
            Shape::LowCut,
            Shape::HighCut,
            Shape::Notch,
            Shape::BandPass,
            Shape::Tilt,
            Shape::AllPass,
        ];
        for rate in [1000.0f32, 8000.0, 44_100.0, 192_000.0, 768_000.0] {
            for shape in shapes {
                for hz in [0.0f32, 10.0, 137.0, 20_000.0, 1e9] {
                    for gain in [-100.0f32, -30.0, 0.0, 30.0, 100.0] {
                        for q in [0.0f32, 0.1, 40.0, 1e6] {
                            for slope in [
                                0,
                                6,
                                12,
                                96,
                                1000,
                                EQ_STRAIGHT,
                                EQ_SHAPED,
                                EQ_STEEP + 90,
                                EQ_STEEP + 96,
                                EQ_PASSIVE,
                                EQ_FEEDBACK,
                                EQ_CONSOLE,
                                EQ_CHANNEL,
                            ] {
                                let b = band(shape, hz, gain, q, slope);
                                let (made, count) = sections(&b, rate as f64);
                                for c in &made[..count] {
                                    assert!(
                                        c.iter().all(|v| v.is_finite()) && c[0] > 0.0 && c[1] > 0.0,
                                        "{rate} {b:?}: {c:?}"
                                    );
                                }
                                let mut eq = Eq::new(rate);
                                eq.set(0, &b);
                                eq.settle();
                                let mut loudest = 0.0f32;
                                for i in 0..400 {
                                    let x = if i == 0 { 1.0 } else { 0.0 };
                                    loudest = loudest.max(eq.next(x, x).0.abs());
                                }
                                // A straight tilt put past the top, at the most it
                                // can be, has the bottom eighty dB up: that is what
                                // it was asked for.
                                let most = if b.is_straight() { 1e5 } else { 1e4 };
                                assert!(loudest.is_finite() && loudest < most, "{rate} {b:?}");
                            }
                        }
                    }
                }
            }
        }
    }
}
